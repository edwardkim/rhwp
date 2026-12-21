//! #7625: a body-anchored seal and paper-anchored tables share their z-order.

use rhwp::document_core::DocumentCore;
use rhwp::model::shape::TextWrap;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SOURCE: &[u8] =
    include_bytes!("../../samples/issue7625/behind_text_seal_over_paper_tables.hwpx");

fn is_seal(node: &RenderNode) -> bool {
    matches!(&node.node_type, RenderNodeType::Image(image)
        if image.para_index == Some(62) && image.control_index == Some(0))
}

fn count_seals(node: &RenderNode) -> usize {
    usize::from(is_seal(node)) + node.children.iter().map(count_seals).sum::<usize>()
}

#[test]
fn body_seal_paints_after_lower_z_paper_tables_without_losing_its_source_owner() {
    let doc = DocumentCore::from_bytes(SOURCE).unwrap();
    assert_eq!(doc.page_count(), 2);
    let page = doc.build_page_render_tree(1).unwrap();
    assert_eq!(count_seals(&page.root), 1);
    let seal_index = page
        .root
        .children
        .iter()
        .position(is_seal)
        .expect("page-level paint ownership for the body seal");
    let seal = &page.root.children[seal_index];
    let layer = seal.layer.unwrap();
    assert_eq!(layer.text_wrap, Some(TextWrap::BehindText));
    assert_eq!(layer.z_order, 6);
    let lower_tables: Vec<_> = page
        .root
        .children
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            matches!(node.node_type, RenderNodeType::Table(_))
                && node.layer.is_some_and(|layer| {
                    layer.text_wrap == Some(TextWrap::BehindText) && layer.z_order < 6
                })
        })
        .collect();
    assert!(!lower_tables.is_empty());
    assert!(lower_tables.iter().all(|(index, _)| *index < seal_index));
    assert!(seal.paint_clip.is_some(), "retain the body paint clip");
    let first_page = doc.build_page_render_tree(0).unwrap();
    assert_eq!(count_seals(&first_page.root), 0);
}
