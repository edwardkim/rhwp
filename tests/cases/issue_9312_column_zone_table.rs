//! 단일 단의 자리차지 높이와 새 다단 영역의 간격을 독립 한컴 2020 PDF와 대조한다.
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
fn new_column_zone_uses_section_spacing_and_drops_old_exclusion() {
    for (name, mark_y, left_table_y) in [
        ("zone_tnb_table", 478.2, 503.3),
        ("zone_tnb_table_tac", 486.2, 511.3),
        ("gap1000", 486.2, 511.3),
        ("space2000", 497.7, 522.9),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("samples/issue9312/{name}.hwpx"));
        let doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(doc.page_count(), 2, "{name}");
        let root = doc.build_page_render_tree(0).unwrap().root;
        let mark = find(&root, &|n| {
            matches!(&n.node_type, RenderNodeType::TextRun(run)
            if run.text == "MARK")
        })
        .unwrap();
        let table = find(&root, &|n| {
            matches!(&n.node_type, RenderNodeType::Table(t)
            if t.para_index == Some(3))
        })
        .unwrap();
        assert!(
            (mark.bbox.y - mark_y).abs() <= 0.5,
            "{name}: {:?}",
            mark.bbox
        );
        assert!(
            (table.bbox.y - left_table_y).abs() <= 0.5,
            "{name}: {:?}",
            table.bbox
        );
    }
}
