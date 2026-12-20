//! Paper-relative inline tables retain the source grid while rendering the full paper width.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::{
    model::control::Control,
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
fn paper_relative_width_and_continued_page_origin_are_preserved() {
    for (bytes, pages, declared) in [
        (
            include_bytes!("../../samples/issue8733/original.hwp").as_slice(),
            1,
            41953,
        ),
        (
            include_bytes!("../../samples/issue8733/original.hwpx").as_slice(),
            2,
            41953,
        ),
        (
            include_bytes!("../../samples/issue8733/relative-width.hwpx").as_slice(),
            1,
            5000,
        ),
    ] {
        let core = DocumentCore::from_bytes(bytes).unwrap();
        assert_eq!(core.page_count(), pages);
        let source = core.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|p| &p.controls)
            .find_map(|c| match c {
                Control::Table(t) => Some(t),
                _ => None,
            })
            .unwrap();
        assert_eq!(source.common.width, declared);
        assert_eq!(source.cells[0].width, 41953);
        let page = core.build_page_render_tree(0).unwrap();
        let bbox = table(&page.root).unwrap().bbox;
        assert!((bbox.width - 595.36 * 96.0 / 72.0).abs() <= 1.0, "{bbox:?}");
        if pages == 2 {
            let page = core.build_page_render_tree(1).unwrap();
            let bbox = table(&page.root).unwrap().bbox;
            assert!((bbox.y - 105.604 * 96.0 / 72.0).abs() <= 1.0, "{bbox:?}");
        }
        let saved = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        assert_eq!(saved.page_count(), pages);
    }
}
