//! #7206: preserve a complete nested row at the stored page boundary and
//! the common anchor of the mixed diagram on page 2. The same twelve-page
//! input was compared to the independent Hancom Print already in issue3637.
//! Native page 2/4/8/10: 99.76/100.00/99.99/100.00 on the repaired renderer.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const INPUT: &[u8] =
    include_bytes!("../../samples/issue3637/press_release_split_cell_nested_table.hwpx");

fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        collect(child, nodes);
    }
}

#[test]
fn closing_nested_box_keeps_its_last_line_on_page_ten() {
    let doc = DocumentCore::from_bytes(INPUT).unwrap();
    assert_eq!(doc.page_count(), 12);
    let tail = "에서보증공급이보다정교해질것으로기대";
    let mut owners = Vec::new();
    for page in 0..doc.page_count() {
        let text: String = doc
            .extract_page_text_native(page)
            .unwrap()
            .split_whitespace()
            .collect();
        for _ in text.match_indices(tail) {
            owners.push(page + 1);
        }
    }
    assert_eq!(owners, [10]);
}

#[test]
fn diagram_picture_shares_the_banner_paragraph_origin() {
    let doc = DocumentCore::from_bytes(INPUT).unwrap();
    let page = doc.build_page_render_tree(1).unwrap();
    let mut nodes = Vec::new();
    collect(&page.root, &mut nodes);
    let image = nodes
        .iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::Image(image) if image.bin_data_id == 14))
        .expect("arrow picture");
    let banner = nodes
        .iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::Rectangle(rect) if rect.style.fill_color == Some(0x00ffff)))
        .expect("yellow banner rectangle");
    assert!(image.bbox.y >= banner.bbox.y);
    assert!(
        (image.bbox.y - (banner.bbox.y + banner.bbox.height)).abs() <= 2.0,
        "the arrow starts at the lower edge of its sibling banner"
    );
}
