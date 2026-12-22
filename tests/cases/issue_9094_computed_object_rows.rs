//! 저장 LINE_SEG를 제거한 기부·답례품 보고서의 페이지 수와 개체 줄 소유권.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn find<'a>(node: &'a RenderNode, pred: &dyn Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pred(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, pred))
}

#[test]
fn computed_object_rows_own_their_page_and_advance() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue9094/stripped.hwpx");
    let doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc.page_count(), 30);
    let eighth = doc.build_page_render_tree(7).unwrap().root;
    let first_image = find(&eighth, &|n| {
        matches!(&n.node_type, RenderNodeType::Image(img)
        if img.para_index == Some(57) && img.control_index == Some(1))
    })
    .unwrap();
    let next_table = find(&eighth, &|n| {
        matches!(&n.node_type, RenderNodeType::Table(t)
        if t.para_index == Some(59))
    })
    .unwrap();
    assert!((first_image.bbox.y - 94.5).abs() <= 0.5);
    assert!(next_table.bbox.y >= first_image.bbox.y + first_image.bbox.height);
    let last = doc.build_page_render_tree(29).unwrap().root;
    let image = find(&last, &|n| {
        matches!(&n.node_type, RenderNodeType::Image(img)
        if img.para_index == Some(247) && img.control_index == Some(1))
    })
    .unwrap();
    let table_before = find(&last, &|n| {
        matches!(&n.node_type, RenderNodeType::Table(t)
        if t.para_index == Some(247))
    })
    .unwrap();
    let table_after = find(&last, &|n| {
        matches!(&n.node_type, RenderNodeType::Table(t)
        if t.para_index == Some(249))
    })
    .unwrap();
    assert!(image.bbox.y >= table_before.bbox.y + table_before.bbox.height);
    assert!(table_after.bbox.y >= image.bbox.y + image.bbox.height);
}
