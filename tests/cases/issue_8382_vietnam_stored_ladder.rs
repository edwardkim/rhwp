//! 관계형·고정형 회귀. 저장 줄의 배치와 설문 표 안의 중첩 표·뒤 글줄 이월 (#8382).
//! 주석 갱신 일시 2026-12-12T23:24:25+09:00
//! 직전 파일 변경 커밋 2026-12-12T19:26:32+09:00 (bedce3c1591c6e2cef4115fcd0acc8f9ed8efda8)
//! 측정일: 2026-12-12 (KST, 쪽별 TSV 생성일). 측정 소스: `58bc193ce9d776950e8f5b64164ac78b3ea78b7a`.
//! 독립 한컴오피스 2020 Print PDF와 `scripts/visual_sweep.py --silhouette-only`로 비교했다.
//! 인쇄 프로필, `--compat 2022`, PDFium 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`).
//! 각 수치는 Native Skia / fresh WASM 순서이며 두 출력과 기준 PDF의 전체 쪽수가 일치한다.
//! - 베트남 노동 보고서 HWP `vietnam` 총 123쪽, 전쪽 최저 98.54%/98.53%.
//!   51쪽 99.98%/99.98%, 64쪽 99.79%/99.81%, 72쪽 99.99%/99.99%,
//!   73쪽 99.97%/99.97%, 77쪽 99.95%/99.95%, 78쪽 99.87%/99.88%,
//!   79쪽 99.97%/99.96%, 80쪽 99.98%/99.97%, 81쪽 99.97%/99.97%,
//!   109쪽 99.69%/99.73%, 110쪽 99.92%/99.92%, 111쪽 99.73%/99.74%,
//!   112쪽 99.83%/99.94%, 113쪽 99.71%/99.79%, 114쪽 99.87%/99.92%,
//!   115쪽 99.81%/99.89%, 116쪽 99.86%/99.89%, 117쪽 99.78%/99.83%,
//!   118쪽 99.83%/99.91%, 119쪽 99.87%/99.91%, 120쪽 99.86%/99.92%,
//!   121쪽 99.80%/99.95%, 122쪽 99.73%/99.76%, 123쪽 99.78%/99.85%.
//! - rhwp 저장 HWPX `vietnam_rhwp_hwpx` 총 123쪽, 전쪽 최저 98.54%/98.53%.
//!   110쪽 99.92%/99.92%, 123쪽 99.90%/99.85%.
//! - 중첩 표 뒤 B 추가 HWPX `after-table-1` 총 123쪽, 전쪽 최저 98.54%/98.53%.
//!   110쪽 99.91%/99.92%, 111쪽 99.74%/99.74%, 112쪽 99.96%/99.91%,
//!   113쪽 99.84%/99.83%, 114쪽 99.97%/99.93%, 115쪽 99.91%/99.89%,
//!   123쪽 99.90%/99.85%.
//! - 한컴 재저장 HWP `normalized-after-table-1` 총 123쪽, 전쪽 최저 98.98%/98.94%.
//!   110쪽 99.90%/99.91%, 111쪽 99.73%/99.75%, 112쪽 99.79%/99.91%,
//!   113쪽 99.68%/99.84%, 114쪽 99.84%/99.94%, 115쪽 99.82%/99.89%,
//!   123쪽 99.79%/99.85%.
//!
//! 근거: [쪽별 수치와 PNG 해시](../../mydocs/pr/assets/planet6897-20261212/maintainer/pages.tsv),
//! [입력·독립 인쇄와 비교 조건](../../mydocs/pr/assets/planet6897-20261212/maintainer/README.md).
//! 기존 고정 좌표는 한컴 인쇄의 64·109·123쪽을 기준으로 ±2px 이내에서 검사한다.
//!
//! 입력: `samples/issue5714/1490000-200800034_vietnam_labor_report.hwp` — 공개 연구보고서(HWP 5.0.0.6,
//! 원본 그대로). 검사 문단은 모두 구역 1 이다.
//! - 문단 911·951·975: 한 문단에 문단 기준 자리차지 표와 그림이 함께 있다. 표와 그림은 세로로 쌓이고
//!   host 줄은 묶음 아래다(951: 줄 64160·66320 이 같은 쪽, 다음 문단 952 는 다음 쪽 머리).
//! - 문단 984·985·986: 빈 host 의 자리차지 표(8400 + 28400 + 바깥 여백 282 = 37082) 다음 문단의
//!   그림(37082 + 23999 = 61081), 그 다음 문단 986 의 줄 61081·63241·65401 과 되감긴 줄 0.
//! - 문단 790: 줄 머리의 단독 U+20DE(결합 네모)는 전진하지 않는다.
//! - 문단 1363(109쪽): 일반 굵기 기울임 HCI Poppy 영문 세 줄. 끝 줄은 왼쪽 정렬이다.
//! - 문단 631 표의 (5,0) 칸: 두 줄의 저장 전진 910 이 첫 줄 높이+줄간격(950+340)보다 작다.
//! - 문단 1366: 1×1 표의 칸 문단 351개. 칸 사다리가 0 으로 되감기는 문단 18·46·67·94·117·145·174·
//!   207·232·260·281·300·330 이 한/글이 조각을 새로 시작한 자리다. 칸 문단 0→2 는 10160, 0→17 은
//!   62657 전진한다. 마지막 빈 문단 350 은 앞 문단 슬롯 54291 + 1400 + 840 = 56531 에 놓인다.
//!
//! 독립 기준: `pdf/issue8382/1490000-200800034_vietnam_labor_report-2020.pdf` — 한/글 2020 Print
//! (Hancom PDF 드라이버), 123쪽. 96dpi `pdftotext -bbox`:
//! - 64쪽 문단 790: 네모 105.76~105.76(폭 0), 끝 마침표 시작 593.76px.
//! - 109쪽 끝 줄: 낱말 시작 간격 `Development` 95.84px(일반체 표 96.00px), 마침표 시작 472.80px.
//! - 123쪽 첫 글줄 위끝 122.59px(칸 위 괘선 120.9 + 안 여백 1.88).
//! - 쪽별 본문: 78쪽 머리 「그러나 품질면에서는」(문단 952), 79쪽 「5) 경영현지화」(976), 80쪽
//!   「특히 노무관리면에서」(981).
//!
//! - 수정 전(792e0a4fc7): 124쪽. 951 의 그림이 78쪽으로 밀리고 985 의 그림이 984 의 표를 덮었다.
//!   51쪽 (5,0) 칸의 줄 전진 17.2px(저장 12.13px), 설문 표 마지막 조각의 첫 글줄 130.8px.
//! - 증거: `mydocs/pr/assets/issue_8382/` (Native·fresh WASM·base TSV, 대표 review·overlay).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::Value;

const SAMPLE: &str = "samples/issue5714/1490000-200800034_vietnam_labor_report.hwp";
const HANCOM_PAGES: u32 = 123;
const SAVED_HWPX: &str = "samples/issue8382/1490000-200800034_vietnam_labor_report-rhwp.hwpx";
const SURVEY: usize = 1366;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

fn page(core: &DocumentCore, page: u32) -> Value {
    let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
    serde_json::from_str(&tree.root.to_json()).expect("렌더 트리 JSON")
}

#[derive(Clone, Debug)]
struct Item {
    kind: String,
    para: u64,
    /// 감싼 표의 깊이. 본문은 0.
    depth: usize,
    /// 깊이 1 일 때 소유 칸 (행, 열).
    cell: Option<(u64, u64)>,
    /// 가장 바깥 표의 문단.
    table: Option<u64>,
    x: f64,
    top: f64,
    bottom: f64,
    text: String,
}

/// 머리말·꼬리말을 뺀 쪽의 표·칸·글줄·글 조각·그림을 문서 순서로 모은다.
fn items(root: &Value) -> Vec<Item> {
    fn walk(
        node: &Value,
        depth: usize,
        table: Option<u64>,
        cell: Option<(u64, u64)>,
        line: Option<u64>,
        out: &mut Vec<Item>,
    ) {
        let kind = node["type"].as_str().unwrap_or("");
        if kind == "Header" || kind == "Footer" {
            return;
        }
        let (mut depth, mut table, mut cell, mut line) = (depth, table, cell, line);
        if kind == "Cell" && depth == 1 {
            cell = Some((node["row"].as_u64().unwrap(), node["col"].as_u64().unwrap()));
        }
        if matches!(kind, "Table" | "Cell" | "TextLine" | "TextRun" | "Image") {
            let top = node["bbox"]["y"].as_f64().unwrap();
            out.push(Item {
                kind: kind.to_string(),
                para: node["pi"].as_u64().or(line).unwrap_or(u64::MAX),
                depth,
                cell,
                table,
                x: node["bbox"]["x"].as_f64().unwrap(),
                top,
                bottom: top + node["bbox"]["h"].as_f64().unwrap(),
                text: node["text"].as_str().unwrap_or("").to_string(),
            });
        }
        match kind {
            "Table" => {
                table = table.or(node["pi"].as_u64());
                depth += 1;
            }
            "TextLine" => line = node["pi"].as_u64(),
            _ => {}
        }
        if let Some(children) = node["children"].as_array() {
            for child in children {
                walk(child, depth, table, cell, line, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, 0, None, None, None, &mut out);
    out
}

fn body<'a>(items: &'a [Item], kind: &str, para: u64) -> Vec<&'a Item> {
    items
        .iter()
        .filter(|item| item.depth == 0 && item.kind == kind && item.para == para)
        .collect()
}

fn one<'a>(items: &'a [Item], page: u32, kind: &str, para: u64) -> &'a Item {
    let found = body(items, kind, para);
    assert_eq!(found.len(), 1, "{page}쪽 본문 {kind} pi={para} 개수");
    found[0]
}

/// 설문 표(문단 1366) 칸 바로 아래의 글줄.
fn survey_lines(items: &[Item]) -> Vec<&Item> {
    items
        .iter()
        .filter(|item| item.kind == "TextLine" && item.depth == 1 && item.table == Some(1366))
        .collect()
}

#[test]
fn page_count_matches_hancom_print() {
    assert_eq!(core().page_count(), HANCOM_PAGES, "한/글 2020 Print 쪽수");
}

/// rhwp 가 같은 원본을 저장한 HWPX 도 그 저장본의 한/글 2020 Print 와 같은 123쪽이다.
#[test]
fn rhwp_saved_hwpx_page_count_matches_its_hancom_print() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAVED_HWPX);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core =
        DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAVED_HWPX}: {e:?}"));
    assert_eq!(
        core.page_count(),
        HANCOM_PAGES,
        "저장본 한/글 2020 Print 쪽수"
    );
}

/// 한 문단의 자리차지 표와 그림은 세로로 쌓이고 host 줄은 그 아래에 온다.
#[test]
fn sibling_table_and_picture_stack_above_the_host_line() {
    let core = core();
    for (page_no, table_para, picture_para, host_para) in [
        (72u32, 911u64, 911u64, 911u64),
        (77, 951, 951, 951),
        (79, 975, 975, 975),
        (80, 984, 985, 986),
    ] {
        let items = items(&page(&core, page_no));
        let table = one(&items, page_no, "Table", table_para);
        let picture = one(&items, page_no, "Image", picture_para);
        assert!(
            picture.top >= table.bottom - 0.5,
            "{page_no}쪽 그림 위끝 {:.1} 이 표 아래끝 {:.1} 보다 위다",
            picture.top,
            table.bottom
        );
        let host = body(&items, "TextLine", host_para);
        assert!(!host.is_empty(), "{page_no}쪽 host 줄 pi={host_para}");
        assert!(
            host[0].top >= picture.bottom - 0.5,
            "{page_no}쪽 host 줄 {:.1} 이 그림 아래끝 {:.1} 보다 위다",
            host[0].top,
            picture.bottom
        );
    }
}

/// 묶음 뒤 문단이 한/글과 같은 쪽에서 시작한다(78쪽 머리 952, 79쪽 976, 80쪽 981).
#[test]
fn successors_start_on_the_hancom_pages() {
    let core = core();
    for (para, page_no) in [(952u64, 78u32), (976, 79), (981, 80)] {
        assert!(
            body(&items(&page(&core, page_no - 1)), "TextLine", para).is_empty(),
            "pi={para} 이 {}쪽에 있다",
            page_no - 1
        );
        assert!(
            !body(&items(&page(&core, page_no)), "TextLine", para).is_empty(),
            "pi={para} 은 {page_no}쪽"
        );
    }
    // 문단 986 은 저장 줄 0~2(61081·63241·65401)를 80쪽에, 되감긴 줄 3(0)을 81쪽에 둔다.
    assert_eq!(body(&items(&page(&core, 80)), "TextLine", 986).len(), 3);
    assert_eq!(body(&items(&page(&core, 81)), "TextLine", 986).len(), 1);
}

/// 줄 머리의 단독 결합 네모는 전진하지 않는다: 왼쪽 정렬 한 줄 문단의 끝 마침표가 PDF 자리에 온다.
#[test]
fn standalone_enclosing_square_does_not_advance() {
    let core = core();
    let items = items(&page(&core, 64));
    let runs: Vec<_> = items
        .iter()
        .filter(|item| item.kind == "TextRun" && item.depth == 0 && item.para == 790)
        .collect();
    assert!(runs[0].text.starts_with("\u{20DE} "), "{:?}", runs[0].text);
    let period = runs.last().unwrap();
    assert_eq!(period.text, ".");
    // 독립 기준: 2020 Print 64쪽 「나타남.」의 마침표 시작 593.76px(96dpi).
    assert!(
        (period.x - 593.76).abs() <= 2.0,
        "마침표 시작 {:.2}px",
        period.x
    );
}

/// 일반 굵기 기울임 HCI Poppy 는 일반체 전진을 쓴다: 왼쪽 정렬 끝 줄의 마침표가 PDF 자리에 온다.
#[test]
fn italic_hci_poppy_keeps_the_regular_advances() {
    let core = core();
    let items = items(&page(&core, 109));
    let index = items
        .iter()
        .position(|item| item.kind == "TextRun" && item.text.starts_with("Governance for"))
        .expect("109쪽 기울임 끝 줄");
    let period = &items[index + 1];
    assert_eq!(
        (period.kind.as_str(), period.text.as_str()),
        ("TextRun", ".")
    );
    // 독립 기준: 2020 Print 109쪽 `Development` 뒤 마침표 시작 472.80px(96dpi).
    assert!(
        (period.x - 472.8).abs() <= 2.0,
        "마침표 시작 {:.2}px",
        period.x
    );
}

/// 저장 전진이 줄 상자보다 작은 겹친 두 줄은 저장 전진만큼만 떨어지고 행을 키우지 않는다.
#[test]
fn overlapped_stored_lines_keep_the_stored_advance() {
    let core = core();
    let items = items(&page(&core, 51));
    let cell = |row: u64| {
        items
            .iter()
            .find(|item| {
                item.kind == "Cell" && item.table == Some(631) && item.cell == Some((row, 0))
            })
            .unwrap_or_else(|| panic!("51쪽 표 631 의 ({row},0) 칸"))
    };
    let lines: Vec<_> = items
        .iter()
        .filter(|item| {
            item.kind == "TextLine" && item.table == Some(631) && item.cell == Some((5, 0))
        })
        .collect();
    assert_eq!(lines.len(), 2, "(5,0) 칸의 줄");
    let advance = lines[1].top - lines[0].top;
    assert!(
        (advance - hu(910.0)).abs() <= 0.5,
        "저장 전진 910HU = 12.13px, 실제 {advance:.2}px"
    );
    // 같은 두 줄 구성(전진 910)인 (7,0) 칸과 행 높이가 같다.
    let (five, seven) = (cell(5), cell(7));
    assert!(
        ((five.bottom - five.top) - (seven.bottom - seven.top)).abs() <= 0.5,
        "5행 {:.1}px, 7행 {:.1}px",
        five.bottom - five.top,
        seven.bottom - seven.top
    );
}

/// 칸 사다리가 0 으로 되감기는 문단이 설문 표의 이어받기 조각을 연다.
#[test]
fn survey_cell_fragments_start_at_the_stored_rewinds() {
    let core = core();
    let Control::Table(table) = &core.document().sections[1].paragraphs[SURVEY].controls[0] else {
        panic!("문단 {SURVEY} 의 표");
    };
    let paragraphs = &table.cells[0].paragraphs;
    let rewinds: Vec<u64> = paragraphs
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, para)| {
            para.line_segs
                .first()
                .is_some_and(|line| line.vertical_pos == 0)
        })
        .map(|(index, _)| index as u64)
        .collect();
    assert_eq!(rewinds.len(), 13, "저장 되감김 {rewinds:?}");
    let mut seen = Vec::new();
    for (offset, rewind) in rewinds.iter().enumerate() {
        let page_no = 111 + offset as u32;
        let items = items(&page(&core, page_no));
        let lines = survey_lines(&items);
        assert_eq!(
            lines.first().map(|line| line.para),
            Some(*rewind),
            "{page_no}쪽 조각의 첫 문단"
        );
        seen.extend(lines.iter().map(|line| line.para));
    }
    // 이어받기 조각에서 칸 문단이 순서대로, 빠짐없이 이어진다.
    assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]), "문단 순서");
    seen.dedup();
    let with_lines: Vec<u64> = (rewinds[0]..paragraphs.len() as u64)
        .filter(|&index| {
            let para = &paragraphs[index as usize];
            // 표만 품은(공백뿐인) 문단은 글줄 노드가 없다.
            !(para.text.trim().is_empty() && !para.controls.is_empty())
        })
        .collect();
    assert_eq!(seen, with_lines, "111~123쪽 조각의 칸 문단");
}

/// 첫 조각: 빈 앵커 줄의 제목 표와 글 뒤 표 줄이 저장 사다리만큼만 전진한다.
#[test]
fn survey_first_fragment_follows_the_stored_ladder() {
    let core = core();
    let items = items(&page(&core, 110));
    let lines = survey_lines(&items);
    let top = |para: u64| {
        lines
            .iter()
            .find(|line| line.para == para)
            .unwrap_or_else(|| panic!("110쪽 칸 문단 {para}"))
            .top
    };
    for (para, stored) in [(2u64, 10160.0), (17, 62657.0)] {
        let advance = top(para) - top(0);
        assert!(
            (advance - hu(stored)).abs() <= 1.0,
            "칸 문단 0→{para}: 저장 {:.1}px, 실제 {advance:.1}px",
            hu(stored)
        );
    }
    assert_eq!(lines.last().map(|line| line.para), Some(17), "첫 조각의 끝");
}

/// 마지막 조각: 칸 끝 빈 줄까지 조각 내용이라 가운데 정렬이 내용을 밀지 않는다.
#[test]
fn survey_last_fragment_keeps_the_closing_empty_line() {
    let core = core();
    let items = items(&page(&core, 123));
    let cell = items
        .iter()
        .find(|item| item.kind == "Cell" && item.depth == 1 && item.table == Some(1366))
        .expect("123쪽 설문 표 칸");
    let lines = survey_lines(&items);
    assert_eq!(lines.last().map(|line| line.para), Some(350), "칸 끝 빈 줄");
    // 독립 기준: 2020 Print 123쪽 첫 글줄 위끝 122.59px(96dpi), 칸 위 괘선에서 안 여백 1.88px.
    assert!(
        (lines[0].top - 122.59).abs() <= 2.0,
        "첫 글줄 위끝 {:.2}px",
        lines[0].top
    );
    assert!(lines[0].top - cell.top <= hu(141.0) + 1.0, "칸 위 여백");
}

// tests/cases/issue_8382_vietnam_stored_ladder.rs의 items·page를 함께 쓴다.
// #10227 파생 경계. 한컴 2020 인쇄에서 같은 문단에 표 뒤 첫 글줄을 붙여도
// 설문 표의 첫 조각에 중첩 표와 B가 각각 한 번 나타난다. 뒤 네 조각의 첫 줄은
// 원래 칸의 저장 되감김보다 한 문단씩 앞서고 다섯 번째부터 원래 위치를 회복한다.
#[test]
fn survey_inline_table_and_following_lines_flow_once_across_cell_fragments() {
    use rhwp::model::control::CTRL_CHAR_CODE_UNITS;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAVED_HWPX);
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let is_host =
        |item: &&Item| item.depth == 1 && item.table == Some(SURVEY as u64) && item.para == 16;
    let original = items(&page(&core, 110));
    let reference = original
        .iter()
        .filter(is_host)
        .find(|item| item.kind == "Table")
        .expect("뒤 줄을 추가하기 전 첫 조각의 중첩 표");
    let mut document = core.document().clone();
    let Control::Table(survey) = &mut document.sections[1].paragraphs[SURVEY].controls[0] else {
        panic!("설문 표");
    };
    // 공개 저장본의 표 전용 줄 바로 뒤에 같은 문단의 글줄을 하나 둔다.
    // 두 줄은 가시 글자 위치가 같지만 원시 제어 슬롯의 양쪽에 있다.
    let host = &mut survey.cells[0].paragraphs[16];
    let [before, table_line] = host.line_segs.as_slice() else {
        panic!("설명과 글자처럼 취급한 표가 별도 저장 줄이어야 한다");
    };
    let mut after = before.clone();
    after.text_start = table_line.text_start + CTRL_CHAR_CODE_UNITS;
    after.vertical_pos = table_line.vertical_pos + table_line.line_height + table_line.line_spacing;
    host.text.push('B');
    host.char_count += 1;
    host.char_offsets.push(after.text_start);
    host.line_segs.push(after);
    // 문단별 글줄과 글자를 재조판 이전 입력에서 확정한다. 표만 든 문단에는
    // 독립 글줄이 없고, 빈 문단이나 공백 문단에는 그 자체의 글줄이 있다.
    let source = &survey.cells[0].paragraphs;
    let expected: Vec<_> = source[16..=117]
        .iter()
        .map(|para| {
            let count = if para.text.trim().is_empty() && !para.controls.is_empty() {
                0
            } else {
                para.line_segs.len()
            };
            (count, para.text.clone())
        })
        .collect();
    core.set_document(document);

    let first = items(&page(&core, 110));
    let mut tables = first
        .iter()
        .filter(is_host)
        .filter(|item| item.kind == "Table");
    let nested = tables.next().expect("첫 조각에 있는 중첩 표");
    assert!(tables.next().is_none(), "같은 조각에 중첩 표가 중복됐다");
    assert_eq!(nested.cell, reference.cell, "중첩 표의 소유 칸이 바뀌었다");
    assert!(
        (nested.x - reference.x).abs() < 0.5,
        "바로 뒤 글줄 때문에 중첩 표의 가로 원점이 움직였다"
    );
    let mut letters = first
        .iter()
        .filter(is_host)
        .filter(|item| item.kind == "TextRun" && item.text == "B");
    let letter = letters.next().expect("중첩 표 바로 뒤 글자");
    assert!(letters.next().is_none(), "같은 조각에 뒤 글자가 중복됐다");
    assert!(nested.bottom <= letter.top, "중첩 표와 뒤 글줄이 겹친다");

    // 한컴 2020 인쇄 대조. 111·112·114쪽 첫 빈 줄도 독립 줄이며
    // 113쪽은 7번 문항의 '1순위 지역' 줄로 시작한다. 115쪽은 '<금융 조달>'.
    // 110쪽은 표를 품은 문단부터, 115쪽은 복귀한 첫 문단까지만 비교한다.
    let cuts = [16_usize, 17, 45, 66, 93, 117, 118];
    for (page_no, range) in (110_u32..).zip(cuts.windows(2)) {
        let (start, end) = (range[0], range[1]);
        let fragment = items(&page(&core, page_no));
        if page_no != 110 {
            assert!(
                !fragment
                    .iter()
                    .filter(is_host)
                    .any(|item| matches!(item.kind.as_str(), "Table" | "TextLine" | "TextRun")),
                "{page_no}쪽에 첫 조각의 표나 글줄이 다시 나타났다"
            );
        }
        let lines = survey_lines(&fragment);
        let ids: Vec<_> = lines
            .iter()
            .map(|line| line.para)
            .filter(|pi| (16..=117).contains(pi))
            .collect();
        let wanted: Vec<_> = (start..end)
            .flat_map(|pi| std::iter::repeat_n(pi as u64, expected[pi - 16].0))
            .collect();
        assert_eq!(ids, wanted, "{page_no}쪽 글줄 소유·순서·누락·중복");
        if page_no > 110 {
            assert_eq!(
                lines.first().map(|line| line.para),
                Some(start as u64),
                "{page_no}쪽 첫 문단"
            );
            // 칸의 세로 가운데 정렬은 이 조각이 실제로 소유한 빈 줄까지 포함한다.
            // 저장 원점이 어긋나고 다음 저장 시작에 복귀할 때까지도 같은 계약이다.
            let cell = fragment
                .iter()
                .find(|item| {
                    item.kind == "Cell"
                        && item.depth == 1
                        && item.table == Some(SURVEY as u64)
                        && item.cell == Some((0, 0))
                })
                .expect("설문 표의 이어받기 칸");
            let above = lines.first().expect("첫 글줄").top - cell.top;
            let below = cell.bottom - lines.last().expect("끝 글줄").bottom;
            assert!(
                above >= 0.0 && below >= 0.0 && (above - below).abs() < 0.5,
                "{page_no}쪽의 칸 위·아래 여백 {above} / {below}"
            );
        }

        // 글꼴에 따라 나뉘는 TextRun 경계는 무시하되 공백까지 원문과 대조한다.
        // 표 안의 다른 문항도 동일한 문구가 있어 쪽과 문단을 묶어 확인한다.
        let mut runs = fragment
            .iter()
            .filter(|item| {
                item.table == Some(SURVEY as u64)
                    && item.depth == 1
                    && item.kind == "TextRun"
                    && (16..=117).contains(&item.para)
            })
            .peekable();
        for pi in start..end {
            let mut actual = String::new();
            while let Some(run) = runs.next_if(|item| item.para == pi as u64) {
                actual.push_str(&run.text);
            }
            assert_eq!(actual, expected[pi - 16].1, "{page_no}쪽 문단 {pi} 원문");
        }
        assert!(
            runs.next().is_none(),
            "{page_no}쪽에 중복되거나 순서가 바뀐 글자가 있다"
        );
    }
}
