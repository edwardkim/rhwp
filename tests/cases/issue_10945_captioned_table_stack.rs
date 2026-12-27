//! 관계형·고정형. 위 캡션이 있는 빈 앵커 자리차지 표 뒤에 이어지는 표의 자리(#10945).
//! 주석 갱신: 2026-12-27 14:53 KST (새 파일)
//! 측정: 2026-12-27, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 2쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: 100.00 / 100.00 (수정 전 Native 69.33)
//! - 1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00
//!
//! 증거: `mydocs/pr/assets/issue_10945/{native,wasm,base}/`.
//!
//! 견본은 공공 연구보고서(1741000-202000012)의 두 번째 구역만 남기고 글을 중립 문자로, 그림을
//! 단색으로 바꾼 것이다. 저장 줄과 표·캡션 속성은 그대로다. 기준 PDF는 한/글
//! 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::document::Document;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10945/negative-offset-captioned-table-stack.hwp";
/// 두 표의 바깥 위·아래 여백과 뒤 표의 세로 오프셋(HWPUNIT, 원본 저장값).
const OUTER_MARGIN: f64 = 283.0;
const SECOND_OFFSET: f64 = 42.0;

fn open(sample: &str) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱")
}

fn edited(change: impl FnOnce(&mut Document)) -> HwpDocument {
    let mut doc = open(SAMPLE);
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

/// 쪽(1부터)의 본문 표마다 (문단 번호, 위끝, 아래끝)과, 표 밖 글줄의 위끝.
fn page_boxes(doc: &HwpDocument, page: u32) -> (Vec<(u64, f64, f64)>, Vec<f64>) {
    fn walk(node: &Value, tables: &mut Vec<(u64, f64, f64)>, lines: &mut Vec<f64>) {
        let top = node["bbox"]["y"].as_f64().unwrap_or_default();
        match node["type"].as_str() {
            Some("Header" | "Footer") => return,
            Some("Table") => {
                let height = node["bbox"]["h"].as_f64().expect("표 높이");
                tables.push((node["pi"].as_u64().expect("표 문단"), top, top + height));
                return;
            }
            Some("TextLine") => lines.push(top),
            _ => {}
        }
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, tables, lines);
        }
    }
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    let (mut tables, mut lines) = (Vec::new(), Vec::new());
    walk(
        &serde_json::from_str(&tree).expect("JSON"),
        &mut tables,
        &mut lines,
    );
    (tables, lines)
}

/// 앞 표의 아래끝에서 뒤 표 캡션 첫 줄까지의 거리(px).
fn gap_to_second_caption(doc: &HwpDocument) -> f64 {
    let (tables, lines) = page_boxes(doc, 1);
    let first_bottom = tables.iter().find(|table| table.0 == 0).expect("앞 표").2;
    let caption = lines
        .into_iter()
        .filter(|top| *top > first_bottom)
        .fold(f64::INFINITY, f64::min);
    caption - first_bottom
}

/// 뒤 표의 상자는 앞 표의 바깥 상자 아래끝에서 시작하고 줄 간격과 문단 뒤 간격은 더하지 않는다.
#[test]
fn second_table_starts_at_the_first_outer_box_end() {
    let doc = edited(|_| {});
    let gap = gap_to_second_caption(&doc);
    let expected = (OUTER_MARGIN + SECOND_OFFSET + OUTER_MARGIN) / 75.0;
    assert!((gap - expected).abs() <= 0.5, "{gap:.2} / {expected:.2}");
}

/// 표의 행이 밀리지 않아 한/글과 같은 두 쪽에서 끝난다.
#[test]
fn table_ends_on_the_page_hancom_prints_it() {
    let doc = edited(|_| {});
    assert_eq!(doc.page_count(), 2, "한/글 2020 Print 전체 쪽수");
    let body_bottom = (59528.0 - 1417.0 - 2835.0) / 75.0;
    for page in 1..=2 {
        let (tables, _) = page_boxes(&doc, page);
        let (_, _, bottom) = tables.last().expect("쪽마다 표");
        assert!(*bottom <= body_bottom, "{page}쪽 {bottom:.1}");
    }
}

/// 반례: 저장 줄이 바깥 상자 아래끝과 다르면 줄 간격과 문단 뒤 간격이 그대로 남는다.
#[test]
fn a_ladder_that_misses_the_box_end_keeps_the_line_gap() {
    let closed = gap_to_second_caption(&edited(|_| {}));
    let open = gap_to_second_caption(&edited(|document| {
        document.sections[0].paragraphs[1].line_segs[0].vertical_pos += 600;
    }));
    assert!(
        open > closed + 976.0 / 75.0 - 0.5,
        "{open:.2} / {closed:.2}"
    );
}

/// 대조군: 뒤 문단에 앞 간격이 있어도 표는 저장 줄 + 바깥 위 여백에 놓인다(앞 간격을 두 번 세지
/// 않는다). 한글문서파일형식 32쪽 문단 189: 저장 줄 56233, 바깥 위 여백 566, 한/글 2024 Print와 같은 자리.
#[test]
fn successor_spacing_before_is_not_counted_twice() {
    let doc = open("samples/hwpspec.hwp");
    let (tables, _) = page_boxes(&doc, 32);
    let top = tables
        .iter()
        .find(|table| table.0 == 189)
        .expect("표 189")
        .1;
    let body_top = 103.6;
    let expected = body_top + (56233.0 + 566.0) / 75.0;
    assert!((top - expected).abs() <= 1.0, "{top:.2} / {expected:.2}");
}
