//! 도형 묶기에서는 쪽이 다른 선택을 거절하고 같은 쪽의 선택은 유지한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::{
    control::Control,
    image::Picture,
    shape::{ChartShape, ShapeObject},
};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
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

fn chart_in(node: &RenderNode) -> bool {
    matches!(&node.node_type, RenderNodeType::Placeholder(p) if p.label == "차트 (Chart)")
        || node.children.iter().any(chart_in)
}

// HWP 5 저장·재열기로 이미지 없는 그림과 legacy 차트가 보존되는 입력을 만든다.
fn reopen_with_placeholder(
    mut doc: DocumentCore,
    (paragraph, control): Target,
    chart: bool,
) -> DocumentCore {
    let mut model = doc.document().clone();
    let target = &mut model.sections[0].paragraphs[paragraph].controls[control];
    let Control::Shape(shape) = target else {
        panic!("원본 사각형을 찾을 수 없습니다");
    };
    let ShapeObject::Rectangle(rectangle) = shape.as_ref() else {
        panic!("원본 개체가 사각형이어야 합니다");
    };
    *target = if chart {
        Control::Shape(Box::new(ShapeObject::Chart(Box::new(ChartShape {
            common: rectangle.common.clone(),
            drawing: rectangle.drawing.clone(),
            raw_chart_data: vec![1, 2, 3, 4, 5],
            ..ChartShape::default()
        }))))
    } else {
        let mut common = rectangle.common.clone();
        common.treat_as_char = false;
        Control::Picture(Box::new(Picture {
            common,
            shape_attr: rectangle.drawing.shape_attr.clone(),
            ..Picture::default()
        }))
    };
    doc.set_document(model);
    DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap()
}

#[test]
fn group_shapes_rejects_cross_page_placeholders_without_editing() {
    for chart in [false, true] {
        let mut doc = DocumentCore::new_empty();
        doc.create_blank_document_native().unwrap();
        doc.insert_text_native(0, 0, 0, "First page").unwrap();
        let page_break: Value =
            serde_json::from_str(&doc.insert_page_break_native(0, 0, 10).unwrap()).unwrap();
        let paragraph = page_break["paraIdx"].as_u64().unwrap() as usize;
        doc.insert_text_native(0, paragraph, 0, "Second page")
            .unwrap();
        let first = add_shape(&mut doc, 0, 0, "rectangle");
        let second = add_shape(&mut doc, paragraph, 0, "rectangle");
        let mut doc = reopen_with_placeholder(doc, second, chart);
        assert_eq!(doc.page_count(), 2);
        assert!(placed_on(&doc, 0, first));
        if chart {
            assert!(!chart_in(&doc.build_page_render_tree(0).unwrap().root));
            assert!(chart_in(&doc.build_page_render_tree(1).unwrap().root));
        } else {
            let layout: Value =
                serde_json::from_str(&doc.get_page_control_layout_native(1).unwrap()).unwrap();
            assert!(layout["controls"].as_array().unwrap().iter().any(|entry| {
                entry["missing"] == true
                    && entry["paraIdx"].as_u64() == Some(paragraph as u64)
                    && entry["controlIdx"].as_u64() == Some(second.1 as u64)
            }));
        }
        let before = doc.export_hwp_native().unwrap();
        let placements: Vec<_> = (0..2)
            .map(|page| doc.get_page_control_layout_native(page).unwrap())
            .collect();

        for targets in [[first, second], [second, first]] {
            let error = doc.group_shapes_native(0, &targets).unwrap_err();
            let expected = if chart {
                "배치된 쪽을 확인"
            } else {
                "같은 쪽"
            };
            assert!(error.to_string().contains(expected));
            assert_eq!(doc.export_hwp_native().unwrap(), before);
            assert_eq!(doc.page_count(), 2);
            for (page, layout) in placements.iter().enumerate() {
                assert_eq!(
                    &doc.get_page_control_layout_native(page as u32).unwrap(),
                    layout
                );
            }
            assert_eq!(
                chart_in(&doc.build_page_render_tree(1).unwrap().root),
                chart
            );
        }
    }
}

#[test]
fn group_shapes_keeps_missing_picture_after_same_page_group_and_reopen() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Two objects").unwrap();
    let first = add_shape(&mut doc, 0, 0, "rectangle");
    let second = add_shape(&mut doc, 0, 1, "rectangle");
    let mut doc = reopen_with_placeholder(doc, second, false);
    let response: Value =
        serde_json::from_str(&doc.group_shapes_native(0, &[first, second]).unwrap()).unwrap();
    let address = response["controlIdx"].as_u64().unwrap() as usize;
    let reopened = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    assert_eq!(reopened.page_count(), 1);
    assert!(placed_on(&reopened, 0, (0, address)));
    let Control::Shape(shape) = &reopened.document().sections[0].paragraphs[0].controls[address]
    else {
        panic!("묶음이 저장되지 않았습니다");
    };
    let ShapeObject::Group(group) = shape.as_ref() else {
        panic!("묶음이 저장되지 않았습니다");
    };
    assert!(matches!(
        group.children.as_slice(),
        [ShapeObject::Rectangle(_), ShapeObject::Picture(_)]
    ));
}

#[test]
fn group_shapes_does_not_remove_chart_or_shape_on_the_same_page() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Two objects").unwrap();
    let first = add_shape(&mut doc, 0, 0, "rectangle");
    let second = add_shape(&mut doc, 0, 1, "rectangle");
    let mut doc = reopen_with_placeholder(doc, second, true);
    assert!(chart_in(&doc.build_page_render_tree(0).unwrap().root));
    assert!(placed_on(&doc, 0, first));
    let before = doc.export_hwp_native().unwrap();
    let error = doc.group_shapes_native(0, &[first, second]).unwrap_err();
    assert!(error.to_string().contains("배치된 쪽을 확인"));
    assert_eq!(doc.export_hwp_native().unwrap(), before);
    assert!(placed_on(&doc, 0, first));
    assert!(chart_in(&doc.build_page_render_tree(0).unwrap().root));
}

#[test]
fn group_shapes_keeps_the_first_anchor_in_a_multi_page_paragraph() {
    let mut source = DocumentCore::new_empty();
    source.create_blank_document_native().unwrap();
    source
        .set_page_def_native(0, r#"{"height":9000,"marginTop":1000,"marginBottom":1000}"#)
        .unwrap();
    let body = "가 나 다 라 마 바 사 아 자 차 카 타 파 하 ".repeat(100);
    source.insert_text_native(0, 0, 0, &body).unwrap();
    let make = |doc: &mut DocumentCore, anchor, kind| {
        let result: Value = serde_json::from_str(
            &doc.create_shape_control_native(
                0,
                0,
                anchor,
                2000,
                1600,
                0,
                0,
                false,
                "Square",
                kind,
                false,
                false,
                &[],
            )
            .unwrap(),
        )
        .unwrap();
        (0, result["controlIdx"].as_u64().unwrap() as usize)
    };
    let first = make(&mut source, 1409, "rectangle");
    let second = make(&mut source, 1411, "ellipse");
    let formats = [
        DocumentCore::export_hwp_native,
        DocumentCore::export_hwpx_native,
    ];
    for input in formats {
        let mut doc = DocumentCore::from_bytes(&input(&source).unwrap()).unwrap();
        let original_page = (0..doc.page_count())
            .find(|&page| placed_on(&doc, page, first))
            .expect("첫 도형이 배치된 쪽");
        assert!(original_page > 0);
        assert!(placed_on(&doc, original_page, second));
        let anchor = doc.document().sections[0].paragraphs[0].control_text_positions()[first.1];
        assert!(anchor > 0 && anchor < body.chars().count());
        let result: Value =
            serde_json::from_str(&doc.group_shapes_native(0, &[second, first]).unwrap()).unwrap();
        let group = (
            result["paraIdx"].as_u64().unwrap() as usize,
            result["controlIdx"].as_u64().unwrap() as usize,
        );
        assert_eq!(group, first);
        let verify = |doc: &DocumentCore| {
            let para = &doc.document().sections[0].paragraphs[0];
            assert_eq!(para.text, body);
            assert_eq!(para.control_text_positions()[group.1], anchor);
            assert!(placed_on(doc, original_page, group));
            assert!(matches!(
                &para.controls[group.1],
                Control::Shape(shape) if matches!(
                    shape.as_ref(),
                    ShapeObject::Group(group) if group.children.len() == 2
                )
            ));
        };
        verify(&doc);
        for output in formats {
            verify(&DocumentCore::from_bytes(&output(&doc).unwrap()).unwrap());
        }
    }
}
