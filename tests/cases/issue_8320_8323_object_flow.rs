//! Independent Hancom 2024 Print source geometry for #8320, #8322 and #8323.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn find<'a>(
    node: &'a RenderNode,
    predicate: &impl Fn(&RenderNode) -> bool,
) -> Option<&'a RenderNode> {
    if predicate(node) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find(child, predicate))
}

#[test]
fn affects_spacing_uses_tac_table_occupied_frame() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8320/hancom-affect-spacing-135.hwpx"
    ))
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let table = find(&tree.root, &|n| {
        matches!(n.node_type, RenderNodeType::Table(_))
    })
    .unwrap();
    let after = find(&tree.root, &|n| matches!(&n.node_type, RenderNodeType::TextRun(run) if run.text.contains("표 다음 본문입니다"))).unwrap();
    assert!(
        (table.bbox.x - 113.39).abs() <= 1.0,
        "table {:?}",
        table.bbox
    );
    assert!(
        (table.bbox.y - 133.60).abs() <= 1.0,
        "table {:?}",
        table.bbox
    );
    let spacing = after.bbox.y - table.bbox.y - table.bbox.height - 200.0 / 75.0;
    assert!((spacing - 3172.0 / 75.0).abs() <= 1.0, "spacing {spacing}");
}

#[test]
fn floating_nested_table_precedes_visible_host_text() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8322/cell-floating-table.hwpx"
    ))
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let child = find(&tree.root, &|n| {
        matches!(n.node_type, RenderNodeType::Table(_)) && n.bbox.width < 500.0
    })
    .unwrap();
    let host = find(&tree.root, &|n| matches!(&n.node_type, RenderNodeType::TextRun(run) if run.text.contains("칸 안 문단"))).unwrap();
    assert!(
        (child.bbox.x - 256.34).abs() <= 1.0,
        "child {:?}",
        child.bbox
    );
    assert!(
        (child.bbox.y - 133.93).abs() <= 1.0,
        "child {:?}",
        child.bbox
    );
    assert!(
        (host.bbox.y - child.bbox.y - child.bbox.height - 141.0 / 75.0).abs() <= 1.0,
        "host {:?}, child {:?}",
        host.bbox,
        child.bbox
    );
}

#[test]
fn distant_nested_group_does_not_expand_enclosing_textbox() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8323/nested-group-textbox.hwpx"
    ))
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let group = find(&tree.root, &|n| {
        matches!(n.node_type, RenderNodeType::Group(_))
    })
    .unwrap();
    let rect = find(group, &|n| {
        matches!(n.node_type, RenderNodeType::Rectangle(_))
    })
    .unwrap();
    assert!(
        rect.bbox.y + rect.bbox.height <= group.bbox.y + group.bbox.height + 1.0,
        "rect {:?}, group {:?}",
        rect.bbox,
        group.bbox
    );
    assert!(find(rect, &|n| matches!(n.node_type, RenderNodeType::Group(_))).is_none());
}
