//! 도형 묶기에서는 쪽이 다른 선택을 거절하고 같은 쪽의 선택은 유지한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::{control::Control, shape::ShapeObject};
use serde_json::Value;

type Target = (usize, usize);

fn add_shape(doc: &mut DocumentCore, paragraph: usize, character: usize, kind: &str) -> Target {
    let result = doc
        .create_shape_control_native(
            0,
            paragraph,
            character,
            3000,
            2000,
            0,
            1500,
            true,
            "Square",
            kind,
            false,
            false,
            &[],
        )
        .unwrap();
    let result: Value = serde_json::from_str(&result).unwrap();
    (paragraph, result["controlIdx"].as_u64().unwrap() as usize)
}

fn placed_on(doc: &DocumentCore, page: u32, (paragraph, control): Target) -> bool {
    let layout: Value =
        serde_json::from_str(&doc.get_page_control_layout_native(page).unwrap()).unwrap();
    layout["controls"].as_array().unwrap().iter().any(|entry| {
        entry["secIdx"].as_u64() == Some(0)
            && entry["paraIdx"].as_u64() == Some(paragraph as u64)
            && entry["controlIdx"].as_u64() == Some(control as u64)
    })
}

#[test]
fn group_shapes_rejects_cross_page_selection_without_editing() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "First page").unwrap();
    let result = doc.insert_page_break_native(0, 0, 10).unwrap();
    let result: Value = serde_json::from_str(&result).unwrap();
    let second_page = result["paraIdx"].as_u64().unwrap() as usize;
    doc.insert_text_native(0, second_page, 0, "Second page")
        .unwrap();
    let first = add_shape(&mut doc, 0, 0, "rectangle");
    let second = add_shape(&mut doc, second_page, 0, "line");
    let neighbor = add_shape(&mut doc, second_page, 1, "rectangle");

    assert_eq!(doc.page_count(), 2);
    assert!(placed_on(&doc, 0, first));
    assert!(placed_on(&doc, 1, second));
    assert!(placed_on(&doc, 1, neighbor));
    let before = doc.export_hwp_native().unwrap();
    let pages_before: Vec<_> = (0..2)
        .map(|page| doc.get_page_control_layout_native(page).unwrap())
        .collect();

    for targets in [[first, second], [second, first]] {
        let error = doc.group_shapes_native(0, &targets).unwrap_err();
        assert!(error.to_string().contains("같은 쪽"));
        assert_eq!(doc.export_hwp_native().unwrap(), before);
        assert_eq!(doc.page_count(), 2);
        for (page, layout) in pages_before.iter().enumerate() {
            assert_eq!(
                &doc.get_page_control_layout_native(page as u32).unwrap(),
                layout
            );
        }
    }
}

fn assert_group_on_second_page(doc: &DocumentCore, (paragraph, control): Target) {
    assert_eq!(doc.page_count(), 2);
    assert!(placed_on(doc, 1, (paragraph, control)));
    let Control::Shape(shape) = &doc.document().sections[0].paragraphs[paragraph].controls[control]
    else {
        panic!("그룹 컨트롤이 없습니다");
    };
    let ShapeObject::Group(group) = shape.as_ref() else {
        panic!("그룹 도형이 없습니다");
    };
    assert!(matches!(
        group.children.as_slice(),
        [ShapeObject::Rectangle(_), ShapeObject::Line(_)]
    ));
}

#[test]
fn group_shapes_keeps_same_page_selection_across_save_and_reopen() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "First page").unwrap();
    let page_break: Value =
        serde_json::from_str(&doc.insert_page_break_native(0, 0, 10).unwrap()).unwrap();
    let paragraph = page_break["paraIdx"].as_u64().unwrap() as usize;
    doc.insert_text_native(0, paragraph, 0, "Two shapes")
        .unwrap();
    let first = add_shape(&mut doc, paragraph, 0, "rectangle");
    let second = add_shape(&mut doc, paragraph, 1, "line");
    assert!(placed_on(&doc, 1, first));
    assert!(placed_on(&doc, 1, second));

    let result: Value =
        serde_json::from_str(&doc.group_shapes_native(0, &[first, second]).unwrap()).unwrap();
    let control = result["controlIdx"].as_u64().unwrap() as usize;
    assert_eq!(result["paraIdx"].as_u64(), Some(paragraph as u64));
    let group = (paragraph, control);
    assert_group_on_second_page(&doc, group);
    for export in [
        DocumentCore::export_hwp_native,
        DocumentCore::export_hwpx_native,
    ] {
        let source = export(&doc).unwrap();
        let reopened = DocumentCore::from_bytes(&source).unwrap();
        assert_group_on_second_page(&reopened, group);
        let resaved = export(&reopened).unwrap();
        assert_group_on_second_page(&DocumentCore::from_bytes(&resaved).unwrap(), group);
    }
}
