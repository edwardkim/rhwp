//! A mixed equation/rectangle row must lay out both controls in source order and center them.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn find(node: &RenderNode, para: usize, equation: bool) -> Option<BoundingBox> {
    let matches = match &node.node_type {
        RenderNodeType::Equation(eq) => equation && eq.para_index == Some(para),
        RenderNodeType::Rectangle(rect) => {
            !equation && rect.para_index == Some(para) && rect.control_index.is_some()
        }
        _ => false,
    };
    if matches {
        return Some(node.bbox);
    }
    node.children
        .iter()
        .find_map(|child| find(child, para, equation))
}

#[test]
fn equation_then_inline_rectangle_share_source_row_and_center() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10075/10075-mixed-inline.hwpx"
    ))
    .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    for para in 0..2 {
        let eq = find(&page.root, para, true).unwrap();
        let rect = find(&page.root, para, false).unwrap();
        assert!(rect.x >= eq.x + eq.width - 1.0, "{eq:?}, {rect:?}");
        assert!(
            (eq.y + eq.height * 0.5 - rect.y - rect.height * 0.5).abs() <= 1.0,
            "{eq:?}, {rect:?}"
        );
    }
}

#[test]
fn unstored_centered_shape_and_text_share_the_saved_print_row() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10075/10075-mixed-inline.hwpx"
    ))
    .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let rect = find(&page.root, 2, false).unwrap();
    // Hancom 2020 re-save: third host vpos 5660 HU, row height 1560 HU,
    // with the original 35mm body origin. Print rectangle top is 207.73px.
    assert!((rect.y - 207.733333).abs() <= 1.0, "{rect:?}");
}
