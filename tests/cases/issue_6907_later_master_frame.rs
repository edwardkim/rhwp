//! 고정형 — #6907 둘째 쪽 바탕쪽 표의 인쇄 좌표.
//! 주석 갱신: 2026-12-18T07:47:00+09:00 (새 파일).
//! 기준: `pdf/issue6907/grouped-later-master-2024.pdf`, 한컴 2024 Hancom PDF Print.
//! Native/fresh WASM 1·2쪽 raw 100.00%; 96 DPI PDF 괘선 중심 ±2px.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

fn table_bounds(node: &RenderNode) -> Option<&BoundingBox> {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        return Some(&node.bbox);
    }
    node.children.iter().find_map(table_bounds)
}

#[test]
fn later_section_master_frame_matches_independent_print() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue6907/grouped-later-master.hwpx"
    ))
    .unwrap();
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 2);
    let first = core.build_page_render_tree(0).unwrap();
    assert!(table_bounds(&first.root).is_none());
    let second = core.build_page_render_tree(1).unwrap();
    let table = table_bounds(&second.root).expect("둘째 쪽 바탕쪽 표");
    for (actual, expected) in [
        (table.x, 98.0),
        (table.x + table.width, 364.0),
        (table.y, 1047.5),
        (table.y + table.height, 1067.5),
    ] {
        assert!((actual - expected).abs() <= 2.0, "{actual} vs {expected}");
    }
}
