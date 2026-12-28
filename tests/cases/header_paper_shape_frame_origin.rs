//! 머리말 안 용지 기준(`PAPER`) 도형은 머리말 틀의 원점에서 오프셋을 잰다.
//!
//! 한/글은 머리말·꼬리말 안 개체의 오프셋을 그 틀의 원점에서 잰다 — 그림은 #6608 에서
//! 맞췄는데 도형은 물리 용지 (0, 0) 에서 재어, 음수 세로 오프셋 사각형이 용지 위로 잘렸다
//! (국토부 보도자료 머리말 표지: `vertOffset=-1678` HU, 한/글 미리보기에서는 머리말 틀
//! 왼쪽 위에 온전히 보인다).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::bin_data::{BinDataBytes, BinDataContent};
use rhwp::model::control::Control;
use rhwp::model::shape::{HorzRelTo, RectangleShape, ShapeObject, VertRelTo};
use rhwp::model::style::{FillType, ImageFill, ImageFillMode};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wasm_api::HwpDocument;
use std::io::Cursor;

const OFFSET_Y_HU: i32 = -1000;

fn header_rect(node: &RenderNode, in_header: bool) -> Option<&RenderNode> {
    let in_header = in_header || matches!(node.node_type, RenderNodeType::Header);
    if in_header && matches!(node.node_type, RenderNodeType::Rectangle(_)) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| header_rect(child, in_header))
}

fn document_with_header_rect(
    shape_kind: &str,
    configure: impl FnOnce(&mut RectangleShape),
) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.create_header_footer_native(0, true, 0).unwrap();
    // 본문에 만든 사각형을 머리말 문단에 복사한다.
    doc.create_shape_control_native(
        0,
        0,
        0,
        8000,
        3000,
        0,
        0,
        false,
        "InFrontOfText",
        shape_kind,
        false,
        false,
        &[],
    )
    .unwrap();
    let mut model = doc.document().clone();
    let body = &mut model.sections[0].paragraphs[0];
    let mut shape = body
        .controls
        .iter()
        .find_map(|c| match c {
            Control::Shape(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap();
    let ShapeObject::Rectangle(rect) = shape.as_mut() else {
        panic!("사각형 도형")
    };
    configure(rect);
    let header = body
        .controls
        .iter_mut()
        .find_map(|c| match c {
            Control::Header(h) => Some(h),
            _ => None,
        })
        .unwrap();
    header.paragraphs[0].controls.push(Control::Shape(shape));
    doc.set_document(model);
    doc
}

#[test]
fn header_paper_relative_rect_measures_its_offset_from_the_header_frame() {
    let doc = document_with_header_rect("rectangle", |rect| {
        let common = &mut rect.common;
        common.horz_rel_to = HorzRelTo::Paper;
        common.vert_rel_to = VertRelTo::Paper;
        common.horizontal_offset = 0;
        common.vertical_offset = OFFSET_Y_HU as u32;
    });
    let tree = doc.build_page_render_tree(0).unwrap();
    let rect = header_rect(&tree.root, false).expect("머리말 사각형").bbox;
    // 빈 문서: 왼쪽 여백 30mm, 위쪽 여백 20mm 에서 머리말 틀이 시작한다.
    let mm = |v: f64| v * 96.0 / 25.4;
    let expected_y = mm(20.0) + f64::from(OFFSET_Y_HU) * 96.0 / 7200.0;
    assert!(
        (rect.x - mm(30.0)).abs() < 0.5 && (rect.y - expected_y).abs() < 0.5,
        "사각형은 머리말 틀 ({:.1}, {expected_y:.1}) 기준이어야 한다: {rect:?}",
        mm(30.0)
    );
}

#[test]
fn reflected_header_text_stays_upright_while_image_fill_keeps_shape_transform() {
    let mut doc = document_with_header_rect("textbox", |rect| {
        rect.drawing.shape_attr.horz_flip = true;
        rect.drawing.shape_attr.current_width = 7200;
        rect.drawing.fill.fill_type = FillType::Image;
        rect.drawing.fill.image = Some(ImageFill {
            fill_mode: ImageFillMode::Total,
            bin_data_id: 1,
            ..Default::default()
        });
        rect.drawing.text_box.as_mut().expect("글상자").paragraphs[0].insert_text_at(0, "RIGHT");
    });
    let mut data = Cursor::new(Vec::new());
    image::RgbImage::from_raw(2, 1, vec![247, 166, 130, 139, 205, 249])
        .unwrap()
        .write_to(&mut data, image::ImageFormat::Png)
        .unwrap();
    let mut model = doc.document().clone();
    model.bin_data_content.push(BinDataContent {
        id: 1,
        data: BinDataBytes::from_shared(data.into_inner()),
        extension: "png".into(),
    });
    doc.set_document(model);

    let tree = doc.build_page_render_tree(0).unwrap();
    let node = header_rect(&tree.root, false).expect("머리말 사각형");
    let RenderNodeType::Rectangle(rect) = &node.node_type else {
        panic!("사각형 렌더 노드")
    };
    assert!(rect.transform.horz_flip);
    assert!(node
        .children
        .iter()
        .any(|child| matches!(child.node_type, RenderNodeType::TextBox)));
    // 반전된 원본의 현재 폭 7200 HU는 96 dpi에서 96 px다.
    assert!((node.bbox.width - 96.0).abs() < 0.01, "{:?}", node.bbox);

    for svg in [
        doc.render_page_svg_layer_native(0).unwrap(),
        doc.render_page_svg_legacy_native(0).unwrap(),
    ] {
        let xml = roxmltree::Document::parse(&svg).unwrap();
        let mut text = String::new();
        for run in xml.descendants().filter(|node| node.has_tag_name("text")) {
            text.extend(
                run.descendants()
                    .filter(|child| child.is_text())
                    .filter_map(|node| node.text()),
            );
            assert!(!is_reflected(run));
        }
        assert_eq!(text, "RIGHT");
        let fill = xml
            .descendants()
            .find(|node| node.has_tag_name("image"))
            .expect("이미지 채우기");
        assert!(is_reflected(fill));
    }
}

fn is_reflected(node: roxmltree::Node<'_, '_>) -> bool {
    node.ancestors()
        .filter_map(|element| element.attribute("transform"))
        .filter(|value| {
            value.contains("scale(-1,1)")
                || value
                    .strip_prefix("matrix(")
                    .and_then(|params| params.split([',', ' ']).next())
                    .and_then(|scale| scale.parse::<f64>().ok())
                    .is_some_and(|scale| scale < 0.0)
        })
        .count()
        % 2
        != 0
}

#[test]
fn reflected_header_shape_without_text_box_keeps_its_transform() {
    let doc = document_with_header_rect("rectangle", |rect| {
        rect.drawing.shape_attr.horz_flip = true;
    });
    let tree = doc.build_page_render_tree(0).unwrap();
    let node = header_rect(&tree.root, false).expect("머리말 사각형");
    let RenderNodeType::Rectangle(rect) = &node.node_type else {
        panic!("사각형 렌더 노드")
    };
    assert!(rect.transform.horz_flip);
}
