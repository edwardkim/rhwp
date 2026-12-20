//! An external edit must not leave a terminal TAC table in the stale host row.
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
fn stale_stored_table_line_is_rebuilt_and_prefix_stays_on_its_page() {
    let original =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue8801/original.hwpx")).unwrap();
    assert_eq!(original.page_count(), 1);
    for (bytes, table_on_page_one) in [
        (
            include_bytes!("../../samples/issue8801/prefix-10.hwpx").as_slice(),
            true,
        ),
        (
            include_bytes!("../../samples/issue8801/prefix-30.hwpx").as_slice(),
            false,
        ),
        (
            include_bytes!("../../samples/issue8801/prefix-10.hwp").as_slice(),
            true,
        ),
        (
            include_bytes!("../../samples/issue8801/prefix-30.hwp").as_slice(),
            false,
        ),
    ] {
        let doc = DocumentCore::from_bytes(bytes).unwrap();
        assert_eq!(doc.page_count(), 2);
        let first = doc.get_page_text_layout_native(0).unwrap();
        let second = doc.get_page_text_layout_native(1).unwrap();
        assert!(first.contains("편집시험자료"));
        assert_eq!(first.contains("창업진흥원"), table_on_page_one);
        assert!(second.contains("본 경력기술서는"));
        if !table_on_page_one {
            let tree = doc.build_page_render_tree(1).unwrap();
            let x = table(&tree.root).unwrap().bbox.x;
            assert!((x - 108.26).abs() <= 1.0, "continued table x: {x}");
        }
        for output in [
            doc.export_hwp_native().unwrap(),
            doc.export_hwpx_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&output).unwrap();
            assert_eq!(reopened.page_count(), 2);
            assert!(reopened
                .get_page_text_layout_native(0)
                .unwrap()
                .contains("편집시험자료"));
        }
    }
}
