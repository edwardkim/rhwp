//! 관계형·고정형. 빈 쪽이 하나 더 생기던 세 배치의 쪽 소속(#10970, #10971, #10972).
//! 주석 갱신: 2026-12-27 22:44 KST (새 파일)
//! 측정: 2026-12-27, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `picture-line-over-control-line.hwp`(전체 1쪽) 최저 100.00 / 100.00 (수정 전 Native 13.43): 1쪽 100.00 / 100.00
//! - `oversized-table-after-zero-height-line.hwp`(전체 1쪽) 최저 100.00 / 100.00 (수정 전 Native 0.00): 1쪽 100.00 / 100.00
//! - `overlap-allowed-shape-behind-table.hwp`(전체 3쪽) 최저 100.00 / 99.99 (수정 전 Native 99.87): 1쪽 100.00 / 99.99, 2쪽 100.00 / 100.00, 3쪽 100.00 / 100.00
//!
//! 증거: `mydocs/pr/assets/issue_10970/{native,wasm,base}/`.
//!
//! 견본은 공공 자료(156109541, 10400771, 156558107)의 글을 중립 문자로, 그림을 단색으로 바꾼
//! 것이다. 앞의 둘은 문제가 난 구역만 남겼다. 저장 줄과 개체 속성은 그대로다. 기준 PDF는
//! 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

/// 조판 부호만 있는 줄(vpos 0)과 쪽 전체 그림 줄(vpos 2000). 두 줄의 줄 높이는 모두 78776HU 다.
const PICTURE: &str = "picture-line-over-control-line";
/// 줄 전진이 0 인 문단 뒤의 본문보다 큰 표.
const TABLE: &str = "oversized-table-after-zero-height-line";
/// 한 문단의 자리차지 표와 겹침 허용 도형, 그 뒤의 로고 줄.
const OVERLAP: &str = "overlap-allowed-shape-behind-table";
const HOST: usize = 27;
const LOGO: usize = 28;

fn edited(name: &str, change: impl FnOnce(&mut Document)) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10970")
        .join(format!("{name}.hwp"));
    let mut doc =
        HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

/// 쪽(1부터)에서 이 문단이 소유한 이 종류 노드들의 (위끝, 아래끝). 문서 순서다.
fn boxes(doc: &HwpDocument, page: u32, kind: &str, para: usize) -> Vec<(f64, f64)> {
    fn collect(node: &Value, kind: &str, para: usize, found: &mut Vec<(f64, f64)>) {
        if node["type"] == kind && node["pi"] == para {
            let top = node["bbox"]["y"].as_f64().expect("위끝");
            found.push((top, top + node["bbox"]["h"].as_f64().expect("높이")));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            collect(child, kind, para, found);
        }
    }
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    let mut found = Vec::new();
    let tree = serde_json::from_str(&tree).expect("JSON");
    collect(&tree, kind, para, &mut found);
    found
}

fn picture_line_at(vertical_pos: i32) -> HwpDocument {
    edited(PICTURE, |document| {
        document.sections[0].paragraphs[0].line_segs[1].vertical_pos = vertical_pos;
    })
}

/// 그림 줄이 앞 줄의 줄 상자 안에서 시작하므로 두 줄은 한 쪽에 있고, 그림은 자기 줄에 실린다.
#[test]
fn picture_line_starting_inside_the_control_line_shares_its_page() {
    let doc = edited(PICTURE, |_| {});
    assert_eq!(doc.page_count(), 1, "한/글 2020 Print 전체 쪽수");
    let lines = boxes(&doc, 1, "TextLine", 0);
    let pictures = boxes(&doc, 1, "Image", 0);
    assert_eq!((lines.len(), pictures.len()), (2, 1));
    assert!(lines[0].1 <= pictures[0].0, "{lines:?} {pictures:?}");
    assert!((lines[1].0 - pictures[0].0).abs() < 1.0);
}

/// 반례: 쪽 맨 위로 되감긴 전면 그림 줄은 다음 쪽에 놓인다(#2006).
#[test]
fn picture_line_restarting_at_the_page_top_opens_a_page() {
    assert_eq!(picture_line_at(0).page_count(), 2);
}

/// 반례: 앞 줄의 줄 상자가 끝난 뒤 시작하는 전면 그림 줄도 다음 쪽에 놓인다.
#[test]
fn picture_line_below_the_preceding_line_box_opens_a_page() {
    assert_eq!(picture_line_at(78776 + 1000).page_count(), 2);
}

/// 새 쪽도 높이가 같으므로, 흐름을 쓰지 않은 쪽에서 본문보다 큰 표를 넘기지 않는다.
#[test]
fn oversized_table_stays_on_a_page_that_spent_no_height() {
    let doc = edited(TABLE, |_| {});
    assert_eq!(doc.page_count(), 1, "한/글 2020 Print 전체 쪽수");
    assert_eq!(boxes(&doc, 1, "Table", 1).len(), 1);
}

/// 반례: 앞 문단이 높이를 쓰면 표는 다음 쪽에서 시작한다.
#[test]
fn oversized_table_leaves_a_page_that_spent_height() {
    let doc = edited(TABLE, |document| {
        document.sections[0].paragraphs[0].line_segs[0].line_spacing = 0;
    });
    assert_eq!(doc.page_count(), 2);
    assert!(boxes(&doc, 1, "Table", 1).is_empty());
    assert_eq!(boxes(&doc, 2, "Table", 1).len(), 1);
}

fn with_overlap(allowed: bool) -> HwpDocument {
    edited(OVERLAP, |document| {
        let control = &mut document.sections[0].paragraphs[HOST].controls[1];
        let Control::Shape(shape) = control else {
            panic!("표 뒤 도형");
        };
        assert!(shape.common().allow_overlap);
        shape.common_mut().allow_overlap = allowed;
    })
}

/// 겹침 허용 도형은 표를 피해 내려가지 않으므로, 로고 줄은 표와 같은 쪽에 남는다.
#[test]
fn overlap_allowed_shape_does_not_push_the_text_below_the_table() {
    let doc = with_overlap(true);
    assert_eq!(doc.page_count(), 3, "한/글 2020 Print 전체 쪽수");
    let table = boxes(&doc, 3, "Table", HOST)[0];
    let logo = boxes(&doc, 3, "TextLine", LOGO)[0];
    let body_bottom = (84188.0 - 4252.0 - 2835.0) / 75.0;
    assert!(
        table.1 <= logo.0 && logo.1 <= body_bottom,
        "{table:?} {logo:?}"
    );
}

/// 반례: 겹침을 허용하지 않은 도형은 표 아래에 놓이고 로고 줄은 다음 쪽으로 밀린다.
#[test]
fn shape_without_overlap_still_takes_its_own_band() {
    let doc = with_overlap(false);
    assert!(boxes(&doc, 3, "TextLine", LOGO).is_empty());
    assert_eq!(boxes(&doc, 4, "TextLine", LOGO).len(), 1);
}
