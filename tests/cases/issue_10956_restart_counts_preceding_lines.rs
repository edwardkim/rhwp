//! 관계형·고정형. 되감긴 저장 위치가 앞 줄들을 세고 있을 때의 쪽 소속(#10956)과 꼬리말 표의 아래 여백(#10957).
//! 주석 갱신: 2026-12-27 18:41 KST (새 파일)
//! 측정: 2026-12-27, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 6쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: 99.44 / 99.17 (수정 전 Native 96.48)
//! - 1쪽 99.70 / 99.68, 2쪽 99.68 / 99.56, 3쪽 99.66 / 99.52, 4쪽 99.47 / 99.50, 5쪽 99.70 / 99.52, 6쪽 99.44 / 99.17
//!
//! 증거: `mydocs/pr/assets/issue_10956/{native,wasm,base}/`.
//!
//! 견본은 공공 속기 자료(156242702)의 글을 중립 문자로 바꾼 것이다. 저장 줄과 문단 속성은
//! 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10956/restart-counts-preceding-lines.hwp";
/// 저장 위치가 62400, 64800, 4800 으로 이어지는 마지막 세 문단 가운데 끝 두 문단.
const BLANK: usize = 71;
const LAST: usize = 72;

fn edited(change: impl FnOnce(&mut Document)) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let mut doc =
        HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

/// 쪽(1부터) 본문에서 이 문단의 글줄 위끝과 아래끝.
fn line(doc: &HwpDocument, page: u32, para: usize) -> Option<(f64, f64)> {
    fn find(node: &Value, para: usize) -> Option<(f64, f64)> {
        if node["type"] == "TextLine" && node["pi"] == para {
            let top = node["bbox"]["y"].as_f64()?;
            return Some((top, top + node["bbox"]["h"].as_f64()?));
        }
        let skip = ["Table", "Header", "Footer"];
        let children = node["children"].as_array().into_iter().flatten();
        children
            .filter(|child| !skip.iter().any(|kind| child["type"] == *kind))
            .find_map(|child| find(child, para))
    }
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    find(&serde_json::from_str(&tree).expect("JSON"), para)
}

fn restarted_at(vertical_pos: i32) -> HwpDocument {
    edited(|document| {
        document.sections[0].paragraphs[LAST].line_segs[0].vertical_pos = vertical_pos;
    })
}

/// 4800 은 앞 두 줄의 전진 2400 × 2 다. 마지막 줄은 앞 줄 바로 아래, 같은 쪽에 놓인다.
#[test]
fn line_counting_the_preceding_lines_stays_on_their_page() {
    let doc = edited(|_| {});
    assert_eq!(doc.page_count(), 6, "한/글 2020 Print 전체 쪽수");
    let (_, above) = line(&doc, 6, BLANK).expect("6쪽의 빈 줄");
    let (top, bottom) = line(&doc, 6, LAST).expect("6쪽의 마지막 줄");
    let body_bottom = (84188.0 - 4252.0 * 2.0) / 75.0;
    assert!(
        above <= top && bottom <= body_bottom,
        "{above} {top} {bottom}"
    );
}

/// 반례: 쪽 맨 위로 되감긴 줄은 새 쪽을 연다.
#[test]
fn line_restarting_at_the_page_top_opens_a_page() {
    let doc = restarted_at(0);
    assert!(line(&doc, 6, LAST).is_none());
    assert!(line(&doc, 7, LAST).is_some());
}

/// 반례: 되감긴 위치가 앞 줄들의 전진 합과 다르면 기존처럼 저장된 쪽 경계로 읽는다.
#[test]
fn line_restarting_between_the_counted_lines_opens_a_page() {
    let doc = restarted_at(4800 - 600);
    assert!(line(&doc, 6, LAST).is_none());
    assert!(line(&doc, 7, LAST).is_some());
}

/// 6쪽 꼬리말 표의 위끝과 아래끝.
fn footer_table(doc: &HwpDocument) -> (f64, f64) {
    fn find<'a>(node: &'a Value, kind: &str) -> Option<&'a Value> {
        if node["type"] == kind {
            return Some(node);
        }
        let children = node["children"].as_array()?;
        children.iter().find_map(|child| find(child, kind))
    }
    let tree: Value =
        serde_json::from_str(&doc.get_page_render_tree(5).expect("렌더 트리")).expect("JSON");
    let table = find(&tree, "Footer").and_then(|footer| find(footer, "Table"));
    let bbox = &table.expect("꼬리말 표")["bbox"];
    let top = bbox["y"].as_f64().expect("위끝");
    (top, top + bbox["h"].as_f64().expect("높이"))
}

fn with_footer_margin(margin: Option<i16>) -> HwpDocument {
    edited(|document| {
        let paragraphs = &mut document.sections[0].paragraphs;
        for control in paragraphs.iter_mut().flat_map(|para| &mut para.controls) {
            let Control::Footer(footer) = control else {
                continue;
            };
            for inner in footer.paragraphs.iter_mut().flat_map(|p| &mut p.controls) {
                if let (Control::Table(table), Some(margin)) = (inner, margin) {
                    table.outer_margin_bottom = margin;
                }
            }
        }
    })
}

/// 꼬리말 아래끝은 아래쪽 용지 여백 선이다. 아래 정렬한 표는 자기 아래 여백만큼 그 위에서 끝난다.
#[test]
fn bottom_aligned_footer_table_keeps_its_bottom_margin() {
    let band_bottom = (84188.0 - 4252.0) / 75.0;
    let (top, bottom) = footer_table(&with_footer_margin(None));
    assert!(
        (band_bottom - bottom - 283.0 / 75.0).abs() < 0.1,
        "{bottom}"
    );
    // 한/글 2020 Print의 이중 괘선은 1027.5~1030.3px 이다.
    assert!((top - 1029.8).abs() <= 2.0, "{top}");
}

/// 반례: 아래 여백이 없으면 표 테두리가 꼬리말 아래끝에 닿는다.
#[test]
fn footer_table_without_bottom_margin_reaches_the_band_end() {
    let band_bottom = (84188.0 - 4252.0) / 75.0;
    let (_, bottom) = footer_table(&with_footer_margin(Some(0)));
    assert!((band_bottom - bottom).abs() < 0.1, "{bottom}");
}
