//! 관계형 회귀. 빈 문단의 TAC 표 세 개에서 일부 저장 줄이 누락되어도 물리 가로 원점이 같다.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

fn tables(core: &DocumentCore) -> Vec<(u32, BoundingBox)> {
    fn collect(node: &RenderNode, page: u32, tables: &mut Vec<(u32, BoundingBox)>) {
        if matches!(&node.node_type, RenderNodeType::Table(_)) {
            tables.push((page, node.bbox));
        }
        for child in &node.children {
            collect(child, page, tables);
        }
    }
    let mut out = Vec::new();
    for page in 0..core.page_count() {
        collect(
            &core.build_page_render_tree(page).unwrap().root,
            page,
            &mut out,
        );
    }
    out
}

#[test]
fn tables_keep_physical_row_origin_when_saved_row_is_overfull() {
    let complete = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9389/three-tac-tables-three-stored-lines.hwpx"
    ))
    .unwrap();
    let missing = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9389/three-tac-tables-one-stored-line.hwpx"
    ))
    .unwrap();
    let expected = tables(&complete);
    let actual = tables(&missing);
    assert_eq!(expected.len(), 3);
    assert_eq!(actual.len(), 3);
    for ((page, b), (expected_page, reference)) in actual.iter().zip(expected.iter()) {
        assert_eq!(page, expected_page);
        assert!(
            (b.x - reference.x).abs() <= 1.0,
            "physical table row x: {b:?} / {reference:?}"
        );
        assert!(
            (b.y - reference.y).abs() <= 1.0,
            "physical table row y: {b:?} / {reference:?}"
        );
        assert!((b.width - reference.width).abs() <= 1.0);
    }
}
