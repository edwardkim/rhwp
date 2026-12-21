//! 한/글 2020의 다단 본문에서 문단 마지막 줄 앵커 그림 위에 제목이 들어간다.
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
fn trailing_picture_reserves_band_after_following_heading() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue7282/kgs-paper-template-dummy_no_scripts.hwp");
    let doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(doc.page_count(), 3);
    let root = doc.build_page_render_tree(1).unwrap().root;
    let picture = find(&root, &|n| {
        matches!(&n.node_type, RenderNodeType::Image(img)
        if img.para_index == Some(58) && img.control_index == Some(0))
    })
    .unwrap();
    let heading = find(&root, &|n| {
        matches!(&n.node_type, RenderNodeType::TextRun(run)
        if run.para_index == Some(60) && run.text.contains("2.3.4"))
    })
    .unwrap();
    let following = find(&root, &|n| {
        matches!(&n.node_type, RenderNodeType::TextRun(run)
        if run.para_index == Some(61) && !run.text.trim().is_empty())
    })
    .unwrap();
    assert!((heading.bbox.y - 447.6).abs() <= 0.5);
    assert!(heading.bbox.y + heading.bbox.height <= picture.bbox.y + 0.5);
    assert!((following.bbox.y - 589.0).abs() <= 0.5);
    assert!(following.bbox.y >= picture.bbox.y + picture.bbox.height - 0.5);
}
