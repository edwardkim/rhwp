//! 관계형 — #7444 기존 제보 첨부와 SHA가 같은 3×3 셀 fixture의 논리 캐럿 계약.
//! 주석 갱신: 2026-12-18T09:37:00+09:00 (새 파일).
//! 선택·문자·개체 소속 및 재저장 관계를 검사한다. 인쇄 좌표를 고정하는 검사는 아니다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::{control::Control, paragraph::Paragraph};
use rhwp::wasm_api::HwpDocument;

const PATH: &str = r#"[{"controlIndex":0,"cellIndex":4,"cellParaIndex":0}]"#;
const PNG: [u8; 68] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, 0x49, 0x48, 0x44, 0x52, 0, 0, 0,
    1, 0, 0, 0, 1, 8, 4, 0, 0, 0, 0xb5, 0x1c, 0x0c, 2, 0, 0, 0, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78,
    0xda, 0x63, 0xfc, 0xff, 0x1f, 0, 3, 3, 2, 0, 0xef, 0x9a, 0x4b, 0x57, 0, 0, 0, 0, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

fn cell(doc: &HwpDocument) -> &Paragraph {
    let Control::Table(table) = &doc.document().sections[0].paragraphs[1].controls[0] else {
        panic!("제보 표");
    };
    &table.cells[4].paragraphs[0]
}

fn document() -> HwpDocument {
    let mut doc =
        HwpDocument::from_bytes(include_bytes!("../fixtures/issue_9146/edge_t3x3.hwpx")).unwrap();
    assert_eq!(cell(&doc).text, "30");
    let result = doc
        .insert_picture_in_cell(
            0,
            1,
            1,
            PATH,
            &PNG,
            1134,
            567,
            1,
            1,
            "png",
            "original-cell-caret",
            None,
            None,
        )
        .unwrap();
    let result: serde_json::Value = serde_json::from_str(&result).unwrap();
    doc.set_cell_picture_properties_by_path(
        0,
        1,
        PATH,
        result["controlIdx"].as_u64().unwrap() as u32,
        r#"{"treatAsChar":true}"#,
    )
    .unwrap();
    assert_eq!(doc.get_cell_logical_length_by_path(0, 1, PATH).unwrap(), 3);
    assert_eq!(
        doc.get_cell_paragraph_length_by_path(0, 1, PATH).unwrap(),
        2
    );
    doc
}

fn assert_cell(doc: &HwpDocument, text: &str, picture: Option<usize>) {
    let paragraph = cell(doc);
    assert_eq!(paragraph.text, text);
    let positions = paragraph.logical_control_positions();
    let actual: Vec<_> = paragraph
        .controls
        .iter()
        .enumerate()
        .filter_map(|(ci, c)| matches!(c, Control::Picture(_)).then_some(positions[ci]))
        .collect();
    assert_eq!(actual, picture.into_iter().collect::<Vec<_>>());
}

#[test]
fn logical_selection_deletes_exact_cell_slots_and_preserves_other_objects() {
    for (from, to, text, picture) in [
        (0, 1, "0", Some(0)),
        (1, 2, "30", None),
        (2, 3, "3", Some(1)),
        (0, 3, "", None),
        (1, 1, "30", Some(1)),
    ] {
        let mut doc = document();
        doc.delete_range_in_cell_by_path_logical(0, 1, PATH, 0, from, 0, to)
            .unwrap();
        assert_cell(&doc, text, picture);
        let reopened = HwpDocument::from_bytes(&doc.export_hwpx().unwrap()).unwrap();
        assert_cell(&reopened, text, picture);
    }
}

#[test]
fn cell_logical_selection_rejects_invalid_ranges_before_mutation() {
    let mut doc = document();
    for (from, to) in [(1, 0), (0, 4)] {
        assert!(doc
            .delete_range_in_cell_by_path_logical_native(0, 1, &[(0, 4, 0)], 0, from, 0, to)
            .is_err());
        assert_cell(&doc, "30", Some(1));
    }
}

#[test]
fn insertion_and_copy_after_picture_keep_the_other_logical_slots() {
    let mut doc = document();
    doc.replace_text_at_cell_caret_by_path(0, 1, PATH, 2, 0, "X")
        .unwrap();
    assert_cell(&doc, "3X0", Some(1));
    let copied = doc
        .copy_selection_in_cell_by_path_logical(0, 1, PATH, 0, 2, 0, 4)
        .unwrap();
    let copied: serde_json::Value = serde_json::from_str(&copied).unwrap();
    assert_eq!(copied["text"], "X0");
    doc.delete_range_in_cell_by_path_logical(0, 1, PATH, 0, 2, 0, 4)
        .unwrap();
    assert_cell(&doc, "3", Some(1));
}

#[test]
fn scalar_only_cells_keep_the_existing_floating_picture_boundary_contract() {
    let mut doc = document();
    doc.set_cell_picture_properties_by_path(0, 1, PATH, 0, r#"{"treatAsChar":false}"#)
        .unwrap();
    assert_eq!(doc.get_cell_logical_length_by_path(0, 1, PATH).unwrap(), 2);
    doc.delete_range_in_cell_by_path_logical(0, 1, PATH, 0, 0, 0, 2)
        .unwrap();
    assert_cell(&doc, "", None);
}

fn rect_for_node<'a>(
    node: &'a serde_json::Value,
    kind: &str,
    text: Option<&str>,
) -> Option<&'a serde_json::Value> {
    if node["type"] == kind && text.is_none_or(|text| node["text"] == text) {
        return Some(&node["bbox"]);
    }
    node["children"]
        .as_array()?
        .iter()
        .find_map(|child| rect_for_node(child, kind, text))
}

fn assert_rect_matches(rect: &serde_json::Value, bbox: &serde_json::Value) {
    for (rect_key, bbox_key) in [("x", "x"), ("y", "y"), ("width", "w"), ("height", "h")] {
        let actual = rect[rect_key].as_f64().unwrap();
        let expected = bbox[bbox_key].as_f64().unwrap();
        assert!(
            (actual - expected).abs() <= 0.2,
            "{rect_key}: {actual} vs {expected}"
        );
    }
}

#[test]
fn body_inline_table_selection_owns_its_box_and_following_text() {
    let mut doc =
        HwpDocument::from_bytes(include_bytes!("../fixtures/issue_9146/edge_tac.hwpx")).unwrap();
    doc.insert_text_logical(0, 1, 0, "앞글").unwrap();
    doc.insert_text_logical(0, 1, 3, "뒤글").unwrap();
    let tree: serde_json::Value =
        serde_json::from_str(&doc.get_page_render_tree(0).unwrap()).unwrap();
    let table = rect_for_node(&tree, "Table", None).unwrap();
    let text = rect_for_node(&tree, "TextRun", Some("뒤글")).unwrap();
    for (from, to, bbox) in [(2, 3, table), (3, 5, text)] {
        let rects: serde_json::Value =
            serde_json::from_str(&doc.get_selection_rects(0, 1, from, 1, to).unwrap()).unwrap();
        let rects = rects.as_array().unwrap();
        assert_eq!(rects.len(), 1, "{rects:?}");
        assert_rect_matches(&rects[0], bbox);
    }
    let rects: serde_json::Value =
        serde_json::from_str(&doc.get_selection_rects(0, 1, 0, 1, 5).unwrap()).unwrap();
    assert!(rects
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["y"] == table["y"] && r["height"] == table["h"]));
    doc.copy_selection_logical(0, 1, 3, 1, 5).unwrap();
    let html = doc.get_clipboard_html();
    assert!(html.contains("뒤글") && !html.contains("앞글") && !html.contains("<table"));
    doc.copy_selection_logical(0, 1, 2, 1, 3).unwrap();
    assert!(doc.get_clipboard_html().contains("<table"));
}

#[test]
fn cell_inline_picture_selection_owns_picture_box_and_clipboard() {
    let mut doc = document();
    let tree: serde_json::Value =
        serde_json::from_str(&doc.get_page_render_tree(0).unwrap()).unwrap();
    let bbox = rect_for_node(&tree, "Image", None).unwrap();
    let rects: serde_json::Value = serde_json::from_str(
        &doc.get_selection_rects_in_cell_by_path(0, 1, PATH, 0, 1, 0, 2)
            .unwrap(),
    )
    .unwrap();
    let rects = rects.as_array().unwrap();
    assert_eq!(rects.len(), 1, "{rects:?}");
    assert_rect_matches(&rects[0], bbox);
    doc.copy_selection_in_cell_by_path_logical(0, 1, PATH, 0, 2, 0, 3)
        .unwrap();
    let html = doc.get_clipboard_html();
    assert!(html.contains(">0</span>") && !html.contains("<img"));
    doc.copy_selection_in_cell_by_path_logical(0, 1, PATH, 0, 1, 0, 2)
        .unwrap();
    assert!(doc.get_clipboard_html().contains("<img"));
}
