//! 관계형. 본문·중첩 셀의 네이티브 위치와 사각형을 같은 입력의 공개 JSON과 비교한다.
//! 주석 갱신 2026-12-13. 합성 편집 문서에서 좌표의 소수 첫째 자리와 경로만 대조한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeInteractionError, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::{control::Control, paragraph::Paragraph, table::Table};
use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

fn blank() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc
}

fn path(position: &NativeTextPosition) -> Value {
    Value::Array(position.cell_path.iter().map(|entry| json!({
        "controlIndex": entry.control, "cellIndex": entry.cell, "cellParaIndex": entry.paragraph,
    })).collect())
}

fn compare_hit(doc: &HwpDocument, position: &NativeTextPosition) {
    let cursor = doc.native_caret_rect(position).unwrap();
    let x = cursor.x + 0.01;
    let y = cursor.y + cursor.height / 2.0;
    let legacy: Value =
        serde_json::from_str(&doc.hit_test_native(cursor.page, x, y).unwrap()).unwrap();
    let hit = doc.native_hit_test(cursor.page, x, y).unwrap();
    assert_eq!(legacy["sectionIndex"], hit.position.section);
    assert_eq!(legacy["charOffset"], hit.position.scalar_offset);
    if position.cell_path.is_empty() {
        assert_eq!(legacy["paragraphIndex"], hit.position.paragraph);
        assert!(hit.position.cell_path.is_empty());
    } else {
        assert_eq!(legacy["parentParaIndex"], hit.position.paragraph);
        assert_eq!(legacy["cellPath"], path(&hit.position));
        assert_eq!(hit.position.cell_path, position.cell_path);
    }
    let caret = hit.caret.unwrap();
    let expected = &legacy["cursorRect"];
    assert_eq!(expected["pageIndex"], caret.page);
    assert_eq!(expected["x"].as_f64(), Some(caret.x));
    assert_eq!(expected["y"].as_f64(), Some(caret.y));
    assert_eq!(expected["height"].as_f64(), Some(caret.height));
}

fn compare_selection(
    doc: &HwpDocument,
    start: NativeTextPosition,
    end: NativeTextPosition,
    legacy: String,
) {
    let rects = doc
        .native_selection_rects(&NativeTextSelection {
            anchor: end,
            focus: start,
        })
        .unwrap();
    assert!(!rects.is_empty());
    let expected: Vec<Value> = serde_json::from_str(&legacy).unwrap();
    assert_eq!(expected.len(), rects.len());
    for (item, rect) in expected.iter().zip(&rects) {
        assert_eq!(item["pageIndex"], rect.page);
        assert_eq!(item["x"].as_f64(), Some(rect.bounds.x));
        assert_eq!(item["y"].as_f64(), Some(rect.bounds.y));
        assert_eq!(item["width"].as_f64(), Some(rect.bounds.width));
        assert_eq!(item["height"].as_f64(), Some(rect.bounds.height));
    }
}

#[test]
fn scalar_hits_and_backward_selection_match_the_public_body_geometry() {
    let mut doc = blank();
    doc.insert_text_native(0, 0, 0, "가A😀나second").unwrap();
    doc.split_paragraph_native(0, 0, 4, None).unwrap();
    let position = |paragraph, scalar_offset| NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset,
        cell_path: vec![],
        inline_affinity: 0,
    };
    for offset in 0..=4 {
        compare_hit(&doc, &position(0, offset));
    }
    compare_selection(
        &doc,
        position(0, 1),
        position(1, 3),
        doc.get_selection_rects(0, 0, 1, 1, 3).unwrap(),
    );
    assert!(matches!(
        doc.native_hit_test(0, f64::NAN, 0.0),
        Err(NativeInteractionError::InvalidInput(_))
    ));
}

fn first_table(paragraphs: &[Paragraph]) -> (u32, u32, &Table) {
    for (p, paragraph) in paragraphs.iter().enumerate() {
        for (c, control) in paragraph.controls.iter().enumerate() {
            if let Control::Table(table) = control {
                return (p as u32, c as u32, table);
            }
        }
    }
    panic!("missing table");
}

#[test]
fn nested_cell_geometry_preserves_the_entire_path_and_leaf_paragraph() {
    let mut doc = blank();
    doc.paste_html_native(0, 0, 0,
        "<table><tr><td><p>outer</p><table><tr><td><p>가😀나</p><p>second</p></td><td><p>sibling</p></td></tr></table></td></tr></table>"
    ).unwrap();
    let (parent, outer, table) = first_table(&doc.document().sections[0].paragraphs);
    let (nested, inner, _) = first_table(&table.cells[0].paragraphs);
    let position = |paragraph, scalar_offset| NativeTextPosition {
        section: 0,
        paragraph: parent,
        scalar_offset,
        cell_path: vec![
            NativeCellPathEntry {
                control: outer,
                cell: 0,
                paragraph: nested,
            },
            NativeCellPathEntry {
                control: inner,
                cell: 0,
                paragraph,
            },
        ],
        inline_affinity: 0,
    };
    let start = position(0, 0);
    compare_hit(&doc, &start);
    let legacy = doc
        .get_selection_rects_in_cell_by_path(0, parent, &path(&start).to_string(), 0, 0, 1, 2)
        .unwrap();
    compare_selection(&doc, start, position(1, 2), legacy);
}
