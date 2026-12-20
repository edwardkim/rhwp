//! Hancom 2024 Print: outer top margin on an automatic-height HWPX table.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        return Some(node);
    }
    node.children.iter().find_map(table)
}

#[test]
fn stored_float_with_zero_declared_height_uses_each_outer_margin_once() {
    let cases: [(&[u8], f64, f64); 5] = [
        (
            include_bytes!("../../samples/issue8407/top0.hwpx"),
            79.4,
            118.2,
        ),
        (
            include_bytes!("../../samples/issue8407/top283.hwpx"),
            79.4,
            122.0,
        ),
        (
            include_bytes!("../../samples/issue8407/top3000.hwpx"),
            79.4,
            158.2,
        ),
        (
            include_bytes!("../../samples/issue8407/left3000.hwpx"),
            115.6,
            122.0,
        ),
        (
            include_bytes!("../../samples/issue8407/top283-successor.hwpx"),
            79.4,
            122.0,
        ),
    ];
    for (bytes, x, y) in cases {
        let doc = DocumentCore::from_bytes(bytes).unwrap();
        assert_eq!(doc.page_count(), 1);
        let tree = doc.build_page_render_tree(0).unwrap();
        let bbox = &table(&tree.root).unwrap().bbox;
        assert!((bbox.x - x).abs() <= 1.0, "{bbox:?}");
        assert!((bbox.y - y).abs() <= 1.0, "{bbox:?}");
        assert!((bbox.height - 136.5).abs() <= 1.0, "{bbox:?}");
    }
}
