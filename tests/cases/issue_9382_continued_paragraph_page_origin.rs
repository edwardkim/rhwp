//! 편집 후 저장한 연속 줄 vpos와 한컴 2020의 물리 쪽 경계.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn first_run_y(node: &RenderNode, para: usize) -> Option<f64> {
    if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.para_index == Some(para)
        && !run.text.trim().is_empty())
    {
        return Some(node.bbox.y);
    }
    node.children
        .iter()
        .find_map(|child| first_run_y(child, para))
}

#[test]
fn saved_continuation_uses_actual_first_line_and_reflows_stale_reset() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9382/issue_reopen_underfilled_page.hwpx");
    let doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc.page_count(), 4);
    let page2 = doc.build_page_render_tree(1).unwrap().root;
    let page3 = doc.build_page_render_tree(2).unwrap().root;
    let page4 = doc.build_page_render_tree(3).unwrap().root;
    assert!(first_run_y(&page2, 25).is_some());
    assert!(first_run_y(&page2, 26).is_some());
    assert!((first_run_y(&page3, 26).unwrap() - 94.5).abs() <= 0.5);
    assert!((first_run_y(&page3, 48).unwrap() - 969.1).abs() <= 0.5);
    assert!((first_run_y(&page4, 48).unwrap() - 94.5).abs() <= 0.5);
}
