//! Paragraph-relative pictures alongside text occupy one row band on each fragment.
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

fn end(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "END") {
        return Some(node);
    }
    node.children.iter().find_map(end)
}

#[test]
fn text_and_parallel_pictures_preserve_the_opening_and_closing_rows() {
    for (bytes, first_height, second_height) in [
        (
            include_bytes!("../../samples/issue8698/opening.hwp").as_slice(),
            884.2,
            320.0,
        ),
        (
            include_bytes!("../../samples/issue8698/continuation.hwp").as_slice(),
            880.0,
            324.2,
        ),
    ] {
        let doc = DocumentCore::from_bytes(bytes).unwrap();
        assert_eq!(doc.page_count(), 2);
        let first = doc.build_page_render_tree(0).unwrap();
        let second = doc.build_page_render_tree(1).unwrap();
        let opening = &table(&first.root).unwrap().bbox;
        let closing = &table(&second.root).unwrap().bbox;
        assert!((opening.height - first_height).abs() <= 1.0, "{opening:?}");
        assert!((closing.height - second_height).abs() <= 1.0, "{closing:?}");
        let after = end(&second.root).unwrap().bbox.y;
        assert!(
            (after - closing.y - closing.height).abs() <= 6.0,
            "END {after}, table {closing:?}"
        );
    }
}
