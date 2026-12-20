//! #9432: a column-relative right-hand square table retains its left text lane.
use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn find_text<'a>(node: &'a RenderNode, text: &str) -> Option<&'a RenderNode> {
    if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == text) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_text(child, text))
}

fn find_table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        return Some(node);
    }
    node.children.iter().find_map(find_table)
}

#[test]
fn column_relative_square_table_keeps_following_text_beside_it() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9432/right-square-table-left-lane.hwpx"
    ))
    .unwrap();
    assert_eq!(doc.page_count(), 1);
    let tree = doc.build_page_render_tree(0).unwrap();
    let table = find_table(&tree.root).expect("square table");
    let title = find_text(&tree.root, "TITLE").expect("title");
    // Body y=9920 HU, declared paragraph-relative offset=1700 HU,
    // outside top margin=283 HU. Hancom Print's visible table top includes it.
    assert!((table.bbox.y - (9920.0 + 1700.0 + 283.0) / 75.0).abs() < 0.2);
    let first = find_text(&tree.root, "LEFT LINE 1").expect("left line 1");
    let second = find_text(&tree.root, "LEFT LINE 2").expect("left line 2");
    let third = find_text(&tree.root, "LEFT LINE 3").expect("left line 3");
    let after = find_text(&tree.root, "AFTER TABLE").expect("after table");
    for line in [first, second, third] {
        assert!(line.bbox.x + line.bbox.width < table.bbox.x);
        assert!(
            line.bbox.y + line.bbox.height > table.bbox.y
                && line.bbox.y < table.bbox.y + table.bbox.height,
            "{} vs {}..{}",
            line.bbox.y,
            table.bbox.y,
            table.bbox.y + table.bbox.height
        );
    }
    let advance = first.bbox.y - title.bbox.y;
    assert!((second.bbox.y - first.bbox.y - advance).abs() < 1.0);
    assert!((third.bbox.y - second.bbox.y - advance).abs() < 1.0);
    assert!(after.bbox.y >= table.bbox.y + table.bbox.height - 1.0);
}
