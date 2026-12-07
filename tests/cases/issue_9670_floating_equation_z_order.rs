//! 관계형 회귀: 공개 API로 작성한 수식과 사각형의 저장 순위 및 SVG 그리기 순서를 대조한다.
//! 비식별 합성 입력을 사용하며 실제 문서의 절대 좌표를 고정하지 않는다.

use rhwp::document_core::DocumentCore;
use serde_json::{json, Value};

fn floating_objects(wrap: &str, rectangle_rank: i32, reverse: bool) -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Order specimen").unwrap();
    let add_equation = |doc: &mut DocumentCore| {
        let equation: Value = serde_json::from_str(
            &doc.insert_equation_native(0, 0, 0, "x+y", 1000, 0x563412)
                .unwrap(),
        )
        .unwrap();
        doc.set_equation_properties_native(
            0,
            0,
            equation["controlIdx"].as_u64().unwrap() as usize,
            None,
            None,
            &json!({"treatAsChar":false,"textWrap":wrap}).to_string(),
        )
        .unwrap();
    };
    let add_rectangle = |doc: &mut DocumentCore| {
        let rectangle: Value = serde_json::from_str(
            &doc.create_shape_control_native(
                0,
                0,
                0,
                3000,
                3000,
                0,
                0,
                false,
                wrap,
                "rectangle",
                false,
                false,
                &[],
            )
            .unwrap(),
        )
        .unwrap();
        let rectangle = rectangle["controlIdx"].as_u64().unwrap() as usize;
        doc.set_shape_properties_native(
            0,
            0,
            rectangle,
            r#"{"fillType":"solid","fillBgColor":10053171}"#,
        )
        .unwrap();
        doc.apply_shape_z_order_pairs_native(
            0,
            &json!([{"ppi":0,"ci":rectangle,"z":rectangle_rank}]).to_string(),
        )
        .unwrap();
    };
    if reverse {
        add_rectangle(&mut doc);
        add_equation(&mut doc);
    } else {
        add_equation(&mut doc);
        add_rectangle(&mut doc);
    }
    doc
}

fn assert_drawing(
    doc: &DocumentCore,
    expected_plane: i64,
    rectangle_rank: i32,
    reverse: bool,
    label: &str,
) {
    let layout: Value =
        serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
    let controls = layout["controls"].as_array().unwrap();
    let equation = controls
        .iter()
        .find(|node| node["type"] == "equation")
        .expect("equation layout");
    let rect = controls
        .iter()
        .find(|node| node["type"] == "shape")
        .expect("rectangle layout");
    assert_eq!(equation["zOrder"], 0, "{label}: equation rank");
    assert_eq!(rect["zOrder"], rectangle_rank, "{label}: rectangle rank");
    assert_eq!(rect["plane"], expected_plane, "{label}: rectangle plane");
    assert_eq!(equation["plane"], expected_plane, "{label}: equation plane");
    let equation_precedes_rectangle =
        equation["controlIdx"].as_u64().unwrap() < rect["controlIdx"].as_u64().unwrap();
    assert_eq!(
        equation_precedes_rectangle, !reverse,
        "{label}: stored control order"
    );
    let svg = doc.render_page_svg_native(0).unwrap().to_ascii_lowercase();
    let equation = svg.find("#123456").expect("SVG equation");
    let rect = svg.find("#336699").expect("SVG rectangle");
    assert_eq!(
        equation < rect,
        rectangle_rank > 0 || (rectangle_rank == 0 && equation_precedes_rectangle),
        "{label}: rendered order"
    );
}

fn verify(wrap: &str, plane: i64, rank: i32, hwpx: bool, reverse: bool) {
    let source = floating_objects(wrap, rank, reverse);
    let bytes = if hwpx {
        source.export_hwpx_native()
    } else {
        source.export_hwp_with_adapter_snapshot()
    }
    .unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    assert_drawing(
        &doc,
        plane,
        rank,
        reverse,
        if hwpx {
            "HWPX reopened"
        } else {
            "HWP reopened"
        },
    );
}

macro_rules! order_case {
    ($name:ident, $wrap:literal, $plane:literal, $rank:expr, $hwpx:expr) => {
        #[test]
        fn $name() {
            verify($wrap, $plane, $rank, $hwpx, false);
        }
    };
}

order_case!(hwp_square_lower, "Square", 2, -1, false);
order_case!(hwp_square_higher, "Square", 2, 1, false);
order_case!(hwpx_square_lower, "Square", 2, -1, true);
order_case!(hwpx_square_higher, "Square", 2, 1, true);
order_case!(hwp_behind_lower, "BehindText", 1, -1, false);
order_case!(hwp_behind_higher, "BehindText", 1, 1, false);
order_case!(hwpx_behind_lower, "BehindText", 1, -1, true);
order_case!(hwpx_behind_higher, "BehindText", 1, 1, true);
order_case!(hwp_front_lower, "InFrontOfText", 3, -1, false);
order_case!(hwp_front_higher, "InFrontOfText", 3, 1, false);
order_case!(hwpx_front_lower, "InFrontOfText", 3, -1, true);
order_case!(hwpx_front_higher, "InFrontOfText", 3, 1, true);

#[test]
fn hwp_equal_rank_respects_both_control_orders() {
    for reverse in [true, false] {
        verify("Square", 2, 0, false, reverse);
    }
}

#[test]
fn hwpx_equal_rank_respects_both_control_orders() {
    for reverse in [true, false] {
        verify("Square", 2, 0, true, reverse);
    }
}

fn paint_order_page(
    ordered: [(u32, usize, i32); 3],
) -> rhwp::renderer::render_tree::PageRenderTree {
    use rhwp::model::shape::TextWrap;
    use rhwp::renderer::render_tree::{
        BoundingBox, PageRenderTree, RectangleNode, RenderLayerInfo, RenderNode, RenderNodeType,
    };
    use rhwp::renderer::ShapeStyle;

    let bounds = BoundingBox::new(0.0, 0.0, 100.0, 80.0);
    let body_clip = BoundingBox::new(10.0, 12.0, 60.0, 50.0);
    let rectangle = |(id, paragraph, rank): (u32, usize, i32)| {
        let mut rectangle = RectangleNode::new(0.0, ShapeStyle::default(), None);
        rectangle.section_index = Some(0);
        rectangle.para_index = Some(paragraph);
        rectangle.control_index = Some(0);
        RenderNode::new(id, RenderNodeType::Rectangle(rectangle), bounds)
            .with_layer(RenderLayerInfo::new(Some(TextWrap::Square), rank, u32::MAX))
    };

    let mut column = RenderNode::new(2, RenderNodeType::Column(0), bounds);
    // This unrelated drawing stays in the column while the two Square children move.
    column.children.push(RenderNode::new(
        3,
        RenderNodeType::Rectangle(RectangleNode::new(0.0, ShapeStyle::default(), None)),
        bounds,
    ));
    column.children.push(rectangle(ordered[0]));
    column.children.push(rectangle(ordered[2]));
    let mut body = RenderNode::new(
        1,
        RenderNodeType::Body {
            clip_rect: Some(body_clip),
        },
        bounds,
    );
    body.children.push(column);
    let mut page = PageRenderTree::new(0, bounds.width, bounds.height);
    page.root.children.push(body);
    page.root.children.push(rectangle(ordered[1]));
    page
}

#[test]
fn public_paint_tree_keeps_column_clips_and_large_document_addresses() {
    use rhwp::paint::layer_tree::{ClipKind, LayerNodeKind};
    use rhwp::paint::{LayerBuilder, RenderProfile};

    let expected = [4, 5, 6];
    for orders in [
        [(4, 0, -10), (5, 1, 0), (6, 2, 30)],
        [(4, 65_536, 8), (5, 65_537, 8), (6, 65_538, 8)],
    ] {
        let tree = LayerBuilder::new(RenderProfile::Screen).build(&paint_order_page(orders));
        let LayerNodeKind::Group { children, .. } = &tree.root.kind else {
            panic!("page layer group");
        };
        assert_eq!(children.len(), 4);
        let LayerNodeKind::ClipRect { child: body, .. } = &children[0].kind else {
            panic!("original body clip");
        };
        let LayerNodeKind::Group {
            children: columns, ..
        } = &body.kind
        else {
            panic!("body layer group");
        };
        let LayerNodeKind::Group {
            children: column, ..
        } = &columns[0].kind
        else {
            panic!("column layer group");
        };
        assert_eq!(column.len(), 1);
        assert_eq!(column[0].source_node_id, Some(3));
        for (index, id) in expected.into_iter().enumerate() {
            let layer = &children[index + 1];
            if index == 1 {
                assert_eq!(layer.source_node_id, Some(id));
                continue;
            }
            let LayerNodeKind::ClipRect {
                clip,
                child,
                clip_kind: ClipKind::Body,
            } = &layer.kind
            else {
                panic!("promoted drawing retains its body clip");
            };
            assert_eq!(
                (clip.x, clip.y, clip.width, clip.height),
                (10.0, 12.0, 60.0, 50.0)
            );
            assert_eq!(child.source_node_id, Some(id));
        }
    }
}

#[test]
fn public_paint_tree_keeps_a_picture_with_its_border_and_caption() {
    use rhwp::model::shape::TextWrap;
    use rhwp::paint::layer_tree::{ClipKind, LayerNodeKind};
    use rhwp::paint::{LayerBuilder, RenderProfile};
    use rhwp::renderer::render_tree::{
        CaptionControlKind, CaptionOwner, ImageNode, RectangleNode, RenderLayerInfo, RenderNode,
        RenderNodeType, TextLineNode,
    };
    use rhwp::renderer::ShapeStyle;

    let mut page = paint_order_page([(4, 65_536, 8), (7, 65_538, 8), (6, 65_537, 8)]);
    let bounds = page.root.bbox;
    let column = &mut page.root.children[0].children[0];
    column.children.truncate(1);

    let preview = RenderLayerInfo::new(Some(TextWrap::Square), 8, u32::MAX);
    let mut image = ImageNode::new(1, None);
    image.section_index = Some(0);
    image.para_index = Some(65_537);
    image.control_index = Some(2);
    let mut border = RectangleNode::new(0.0, ShapeStyle::default(), None);
    border.picture_border = true;
    border.image_frame_owner = Some(4);
    let mut caption = TextLineNode::new(12.0, 9.0);
    caption.caption_owner =
        CaptionOwner::new(Some(0), Some(65_537), Some(2), CaptionControlKind::Image);
    for (id, kind) in [
        (4, RenderNodeType::Image(image)),
        (5, RenderNodeType::Rectangle(border)),
        (6, RenderNodeType::TextLine(caption)),
    ] {
        column
            .children
            .push(RenderNode::new(id, kind, bounds).with_layer(preview));
    }

    let tree = LayerBuilder::new(RenderProfile::Screen).build(&page);
    let LayerNodeKind::Group { children, .. } = &tree.root.kind else {
        panic!("page layer group");
    };
    assert_eq!(children.len(), 5);
    for (layer, id) in children[1..4].iter().zip(4..=6) {
        let LayerNodeKind::ClipRect {
            child,
            clip_kind: ClipKind::Body,
            ..
        } = &layer.kind
        else {
            panic!("picture component keeps the column body clip");
        };
        assert_eq!(child.source_node_id, Some(id));
    }
    assert_eq!(children[4].source_node_id, Some(7));
}

#[test]
fn square_equation_does_not_disable_coanchored_rectangle_text_wrap() {
    for (format, bytes) in [
        (
            "HWP",
            &include_bytes!("../../samples/issue9670/equation-square.hwp")[..],
        ),
        (
            "HWPX",
            &include_bytes!("../../samples/issue9670/equation-square.hwpx")[..],
        ),
    ] {
        let doc = DocumentCore::from_bytes(bytes).unwrap();
        let layout: Value =
            serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
        let first_run = &layout["runs"][0];
        assert_eq!(first_run["text"], "Equation order", "{format}");
        let controls: Value =
            serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
        let controls = controls["controls"].as_array().unwrap();
        let equation = controls
            .iter()
            .find(|control| control["type"] == "equation")
            .expect("equation layout");
        let shape = controls
            .iter()
            .find(|control| control["type"] == "shape")
            .expect("rectangle layout");
        assert_eq!(equation["plane"], shape["plane"], "{format}");
        let rectangle_end = shape["x"].as_f64().unwrap() + shape["w"].as_f64().unwrap();
        assert!(
            first_run["x"].as_f64().unwrap() >= rectangle_end - 0.2,
            "{format}: text starts inside the Square rectangle"
        );
    }
}
