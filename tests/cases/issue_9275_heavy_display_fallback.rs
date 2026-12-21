//! HY견고딕이 없는 환경에서도 대체 글꼴이 제목의 굵기를 표시한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType, TextRunNode};

fn title_run(node: &RenderNode) -> Option<&TextRunNode> {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.text.contains("개방형직위") {
            return Some(run);
        }
    }
    node.children.iter().find_map(title_run)
}

#[test]
fn heavy_display_face_keeps_weight_when_replaced_with_malgun() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9275/position-info.hwp");
    let mut doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let original = doc.build_page_render_tree(0).unwrap();
    let original_title = title_run(&original.root).unwrap();
    assert!(original_title.style.is_visually_bold());
    let env = FontEnvironment::from_json(r#"{"id":"issue9275","substitutions":{"HY견고딕":"Malgun Gothic","HYGothic-Extra":"Malgun Gothic","HY헤드라인M":"Malgun Gothic"},"preserveSourceMetrics":true}"#).unwrap();
    doc.set_font_environment(Some(env)).unwrap();
    let fallback = doc.build_page_render_tree(0).unwrap();
    let fallback_title = title_run(&fallback.root).unwrap();
    assert_eq!(fallback_title.style.font_family, "Malgun Gothic");
    assert!(fallback_title.style.is_visually_bold());
    assert_eq!(fallback_title.style.bold, original_title.style.bold);
    assert_eq!(doc.page_count(), 9);
}
