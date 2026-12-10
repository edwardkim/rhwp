//! [#8485] 관계형·고정형 회귀 — 쪽을 넘어 나뉜 표와 그 host 줄을 저장 줄 사다리가 증언한 쪽·자리에 둔다.
//!
//! 주석 갱신: 2026-12-11 08:41 KST, 새 파일.
//!
//! 입력: `samples/issue8485_police_university_plan.hwp` — 공개 연구보고서 「치안환경 변화에 따른
//! 경찰대학 미래발전방안 연구」(HWP 5, 한컴오피스 2010 8.5.8.1256 저장, 원본 그대로). 검사 문단은
//! 모두 구역 3 이다.
//! - 문단 134·141: 문단 기준 어울림(Square) 표. host 저장 줄이 앞 문단보다 위로 되감기고 표 바깥
//!   여백보다 아래에 있다 = 표가 앞 쪽에서 시작해 다음 쪽으로 이어지고 host 줄은 끝 조각 아래.
//! - 문단 163: 같은 형상. 앞 문단 25260, host 20646 = 끝 조각 20363 + 아래 여백 283, 다음 문단
//!   23346 = 20646 + 줄 1100 + 줄간격 1100 + 문단 뒤 500.
//! - 문단 234: 개체 높이 1516 < 첫 행 2148. 한/글은 나뉜 표의 개체 높이에 첫 조각 높이를 저장한다.
//! - 문단 267: 마지막 행 칸의 두 문단이 모두 vpos 0(칸 사다리 되감김), 행 3016, 개체 높이 51325
//!   = 0~9행 49322 + 10행의 앞 2003. 다음 문단 268 의 저장 vpos 1356.
//! - 문단 276·277: 빈 host 자리차지 표. host 줄 44040(70쪽), 다음 문단 48728(71쪽) — host 줄과
//!   문단 뒤 간격(400HU)은 표가 시작한 쪽에서 끝났다.
//!
//! 독립 기준: `pdf/issue8485/issue8485_police_university_plan-2020.pdf` — 한/글 2020 11.0.0.9172
//! Print(Hancom PDF 드라이버), 118쪽. 96dpi 괘선 행:
//! - 53쪽 표 10(문단 201) 위 괘선 304px, 68쪽 문단 267 끝 조각 209~223px·문단 268 표 위 227px,
//!   71쪽 문단 276 끝 조각 아래 854px·문단 277 표 위 857px.
//!
//! 측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source = 이 파일을 추가한 커밋의
//! 작업트리(base 0e3468cf6d + 수정), 전체 118쪽 = PDF 118쪽.
//! - Native 전쪽 최저 98.66(65쪽), fresh WASM 전쪽 최저 98.45(65쪽). Native 는 원 프로그램이 없는
//!   `한양견명조` 를 fresh WASM 과 같은 굵은 명조로 그리도록
//!   `mydocs/pr/assets/issue_8485/police-hwp2020-print-environment.json` 을 `--font-environment` 로 준다.
//! - 검사 쪽 Native / fresh WASM: 36쪽 99.99/99.98, 37쪽 99.86/99.86, 38쪽 99.98/99.97, 39쪽
//!   99.97/99.92, 45쪽 100.00/99.96, 53쪽 99.99/99.89, 58쪽 100.00/99.97, 59쪽 99.98/99.99, 67쪽
//!   99.99/100.00, 68쪽 99.99/99.96, 71쪽 100.00/100.00.
//! - 수정 전(devel 0e3468cf6d) Native: 98% 미만 18쪽(36쪽 38.95, 43쪽 7.30, 45쪽 71.56, 53쪽 79.31,
//!   58쪽 88.59, 68쪽 97.41, 71쪽 91.59 등).
//! - 증거: `mydocs/pr/assets/issue_8485/` (Native·fresh WASM·base TSV, 대표 review·overlay).
//! - 53·68쪽은 양쪽 raw 98% 이상·직접 판독 완료라 표 위끝을 독립 PDF 좌표 ±2px 로 함께 고정한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use serde_json::Value;

const SAMPLE: &str = "samples/issue8485_police_university_plan.hwp";
const HANCOM_PAGES: u32 = 118;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

#[derive(Clone, Copy, Debug)]
struct Span {
    top: f64,
    bottom: f64,
}

/// `page`(1부터) 본문의 칸 밖 표 조각 또는 글줄 가운데 문단 `para` 의 첫 위끝과 마지막 아래끝.
fn spans(core: &DocumentCore, page: u32, kind: &str, para: u64) -> Option<Span> {
    fn walk(node: &Value, kind: &str, para: u64, out: &mut Option<Span>) {
        let ty = node["type"].as_str().unwrap_or("");
        if ty == "Header" || ty == "Footer" || ty == "TableCell" {
            return;
        }
        if ty == kind && node["pi"].as_u64() == Some(para) {
            let top = node["bbox"]["y"].as_f64().unwrap();
            let bottom = top + node["bbox"]["h"].as_f64().unwrap();
            *out = Some(match *out {
                Some(span) => Span {
                    top: span.top.min(top),
                    bottom: span.bottom.max(bottom),
                },
                None => Span { top, bottom },
            });
        }
        if let Some(children) = node["children"].as_array() {
            for child in children {
                walk(child, kind, para, out);
            }
        }
    }
    let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
    let json: Value = serde_json::from_str(&tree.root.to_json()).expect("렌더 트리 JSON");
    let mut out = None;
    walk(&json, kind, para, &mut out);
    out
}

fn table(core: &DocumentCore, page: u32, para: u64) -> Span {
    spans(core, page, "Table", para).unwrap_or_else(|| panic!("{page}쪽 표 pi={para}"))
}

fn lines(core: &DocumentCore, page: u32, para: u64) -> Span {
    spans(core, page, "TextLine", para).unwrap_or_else(|| panic!("{page}쪽 글줄 pi={para}"))
}

#[test]
fn page_count_matches_hancom_print() {
    assert_eq!(core().page_count(), HANCOM_PAGES, "한/글 2020 Print 쪽수");
}

/// 어울림 표가 앞 쪽에서 시작해 다음 쪽으로 이어지고, host 줄과 뒤 문단은 끝 조각 아래에 온다.
#[test]
fn split_square_tables_start_on_the_previous_page() {
    let core = core();
    for (para, head, tail) in [(134u64, 36u32, 37u32), (141, 38, 39)] {
        table(&core, head, para);
        let end = table(&core, tail, para);
        assert!(
            spans(&core, head, "TextLine", para + 1).is_none(),
            "pi={} 은 표가 끝난 {tail}쪽에 있어야 한다",
            para + 1
        );
        let next = lines(&core, tail, para + 1);
        assert!(
            next.top >= end.bottom,
            "{tail}쪽 pi={} 글줄 {:.1} 이 끝 조각 아래끝 {:.1} 보다 위다",
            para + 1,
            next.top,
            end.bottom
        );
    }
    // 문단 141 의 host 글줄은 끝 조각과 같은 쪽에 있다.
    assert!(
        spans(&core, 38, "TextLine", 141).is_none(),
        "host 줄은 39쪽"
    );
    let end = table(&core, 39, 141);
    let host = lines(&core, 39, 141);
    assert!(host.top >= end.bottom - 0.5, "host 줄은 끝 조각 아래");
    // 뒤 문단이 한 쪽에 모인다.
    for (para, page) in [(137u64, 37u32), (158, 43)] {
        assert!(spans(&core, page - 1, "TextLine", para).is_none());
        assert!(spans(&core, page + 1, "TextLine", para).is_none());
        lines(&core, page, para);
    }
}

/// 끝 조각 아래의 host 줄 뒤에 다음 문단이 온다: 끝 조각 아래 여백 283 + 줄 1100 + 줄간격 1100
/// + 문단 뒤 500(저장 20646 → 23346).
#[test]
fn successor_follows_the_host_line_below_the_tail_fragment() {
    let core = core();
    let end = table(&core, 45, 163);
    let next = lines(&core, 45, 164);
    let expected = end.bottom + hu(283.0 + 1100.0 + 1100.0 + 500.0);
    assert!(
        (next.top - expected).abs() <= 1.0,
        "pi=164 첫 줄 {:.2} ≠ 끝 조각 {:.2} + 2983HU = {expected:.2}",
        next.top,
        end.bottom
    );
}

/// 개체 높이가 첫 행보다 작게 저장된 표는 줄인 첫 행만 앞 쪽에 두고 다음 쪽에서 잇는다.
#[test]
fn stored_head_fragment_shorter_than_the_first_row_splits_the_table() {
    let core = core();
    let head = table(&core, 58, 234);
    let tail = table(&core, 59, 234);
    assert!(
        (head.bottom - head.top - hu(1516.0)).abs() <= 1.0,
        "첫 조각 높이 {:.2} ≠ 저장 개체 높이 1516HU",
        head.bottom - head.top
    );
    assert!(
        tail.bottom - tail.top > head.bottom - head.top,
        "나머지 행은 59쪽"
    );
}

/// 마지막 행 칸의 저장 사다리가 되감긴 표는 그 행에서 나뉜다. 끝 조각은 다음 쪽 맨 위, 다음
/// 문단의 표는 그 아래다.
#[test]
fn last_row_with_rewound_cell_ladder_continues_on_the_next_page() {
    let core = core();
    let head = table(&core, 67, 267);
    let tail = table(&core, 68, 267);
    let next = table(&core, 68, 268);
    assert!(head.bottom > head.top && tail.bottom > tail.top);
    assert!(
        tail.bottom <= next.top + 0.5,
        "끝 조각 {:.1} 이 다음 표 {:.1} 과 겹친다",
        tail.bottom,
        next.top
    );
    // 68쪽 Native·fresh WASM raw 98% 이상·직접 판독 완료: PDF 끝 조각 209~223px, 다음 표 227px.
    assert!(
        (tail.top - 209.5).abs() <= 2.0,
        "끝 조각 위 {:.2}",
        tail.top
    );
    assert!(
        (tail.bottom - 223.5).abs() <= 2.0,
        "끝 조각 아래 {:.2}",
        tail.bottom
    );
    assert!(
        (next.top - 227.5).abs() <= 2.0,
        "다음 표 위 {:.2}",
        next.top
    );
}

/// host 줄이 표가 시작한 쪽에 남은 빈 host 는 문단 뒤 간격도 그 쪽에서 끝난다. 끝 조각 뒤의 다음
/// 표는 두 바깥 여백(140 + 140HU)만 두고 시작한다.
#[test]
fn next_table_follows_the_tail_fragment_without_host_spacing_after() {
    let core = core();
    let end = table(&core, 71, 276);
    let next = table(&core, 71, 277);
    let gap = next.top - end.bottom;
    assert!(
        gap > 0.0 && (gap - hu(280.0)).abs() <= 1.0,
        "문단 277 표 위 {:.2} − 문단 276 끝 조각 아래 {:.2} = {gap:.2}px, 저장 여백 280HU",
        next.top,
        end.bottom
    );
}

/// 53쪽 Native·fresh WASM raw 98% 이상·직접 판독 완료: 표 10(문단 201) 위 괘선 PDF 304px.
#[test]
fn offset_table_top_matches_hancom_print() {
    let core = core();
    let top = table(&core, 53, 201).top;
    assert!((top - 304.5).abs() <= 2.0, "표 10 위 {top:.2}, PDF 304px");
}
