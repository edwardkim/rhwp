//! The nested tables inside a textbox cell must participate in page rendering.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn find_table(node: &RenderNode, cols: u16) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::Table(table) if table.col_count == cols) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_table(child, cols))
}

#[test]
fn textbox_cell_renders_both_nested_tables_and_their_text() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8329/meal-table-anonymous.hwpx"
    ))
    .unwrap();
    assert_eq!(doc.page_count(), 2);
    let tree = doc.build_page_render_tree(1).unwrap();
    let origin_table = find_table(&tree.root, 13).expect("origin table");
    let period_table = find_table(&tree.root, 7).expect("contract table");
    assert!((origin_table.bbox.y - 935.14).abs() <= 2.0);
    assert!((period_table.bbox.y - 996.51).abs() <= 2.0);
    assert!(origin_table.bbox.y + origin_table.bbox.height < period_table.bbox.y);
    let text = doc.get_page_text_layout_native(1).unwrap();
    assert!(text.contains("국내산"));
    assert!(text.contains("계약기간"));
}
