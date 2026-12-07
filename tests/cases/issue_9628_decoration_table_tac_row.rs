//! 관계형 — #9628의 같은 줄 표 배치와 #9629의 회전 중첩 묶음 자식 범위를 검사한다. 쪽수는 고정형이다.
//! 주석 갱신: 2026-11-30 23:02 KST (처음 작성).
//! 입력: `samples/issue9628/{tac-decorations,nested-affine-group}.hwpx`, 직접 만든 독립 재현본.
//! 기준: `pdf/issue9628/{tac-decorations,nested-affine-group}-2020.pdf`, 한/글 2020 11.0.0.9172 Print.
//! 측정: 2026-11-30 KST, `scripts/visual_sweep.py --silhouette-only`, 96 DPI,
//! 색상 경계 보정 전 2px `silhouette_raw_match_percent`. 두 입력 모두 전체 1쪽으로 Print와 일치했다.
//! 후보 d48364cfd3: 두 입력 각각 1쪽 Native 100.00%, fresh WASM 100.00%. 각 경로 전쪽 최저도 100.00%.
//! 기준 623fdeafe9: 표 Native 36.15% / WASM 36.23%, 묶음 Native 46.26% / WASM 46.35%.
//! 증거: `mydocs/pr/assets/issue_9628/maintainer/`의 백엔드별 전쪽 TSV와 1쪽 review·overlay PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

fn open(fixture: &str) -> DocumentCore {
    let bytes = std::fs::read(fixture).expect("독립 재현본 읽기");
    let core = DocumentCore::from_bytes(&bytes).expect("재현본 열기");
    assert_eq!(core.page_count(), 1, "한/글 Print의 전체 쪽수");
    core
}

fn collect<'a>(root: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(root);
    for child in &root.children {
        collect(child, nodes);
    }
}

fn table_box(nodes: &[&RenderNode], control: usize) -> BoundingBox {
    let tables: Vec<_> = nodes
        .iter()
        .filter(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.section_index == Some(0)
                    && table.para_index == Some(1)
                    && table.control_index == Some(control)
                    && table.cell_context.is_none())
        })
        .collect();
    assert_eq!(tables.len(), 1, "문단 1의 표 {control}은 한 번만 그린다");
    tables[0].bbox
}

#[test]
fn inline_tables_stay_on_one_line_beside_both_decorations() {
    let core = open("samples/issue9628/tac-decorations.hwpx");
    let page = core.build_page_render_tree(0).expect("쪽 배치");
    let mut nodes = Vec::new();
    collect(&page.root, &mut nodes);
    let first = table_box(&nodes, 2);
    let second = table_box(&nodes, 3);
    assert!(
        (first.y - second.y).abs() < 0.25,
        "같은 저장 줄의 두 표가 다른 높이에서 시작했다: {first:?}, {second:?}"
    );
    assert!(second.x >= first.x + first.width - 0.25);

    let row_top = first.y.min(second.y);
    let row_bottom = (first.y + first.height).max(second.y + second.height);
    for control in [0, 1] {
        let decoration = table_box(&nodes, control);
        assert!(
            decoration.y < row_bottom && decoration.y + decoration.height > row_top,
            "장식 표 {control}이 같은 줄의 세로 범위를 벗어났다: {decoration:?}"
        );
    }
    let following: Vec<_> = nodes
        .iter()
        .filter(|node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run)
                if run.text == "Following paragraph")
        })
        .collect();
    assert_eq!(following.len(), 1, "뒤 문단은 같은 쪽에 한 번만 그린다");
    assert!(following[0].bbox.y >= row_bottom, "뒤 문단이 표와 겹친다");
}

#[test]
fn rotated_group_keeps_its_children_inside_the_outer_group() {
    let core = open("samples/issue9628/nested-affine-group.hwpx");
    let page = core.build_page_render_tree(0).expect("쪽 배치");
    let mut nodes = Vec::new();
    collect(&page.root, &mut nodes);

    let groups: Vec<_> = nodes
        .into_iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::Group(_)))
        .collect();
    let [outer, inner] = groups.as_slice() else {
        panic!("최상위 묶음 하나와 중첩 묶음 하나가 필요하다");
    };
    let [nested, sibling] = outer.children.as_slice() else {
        panic!("최상위 묶음은 중첩 묶음과 사각형을 소유한다");
    };
    assert!(std::ptr::eq(nested, *inner));
    assert!(matches!(sibling.node_type, RenderNodeType::Rectangle(_)));

    let [rectangle, ellipse] = inner.children.as_slice() else {
        panic!("중첩 묶음은 사각형과 타원을 하나씩 소유한다");
    };
    assert!(matches!(rectangle.node_type, RenderNodeType::Rectangle(_)));
    assert!(matches!(ellipse.node_type, RenderNodeType::Ellipse(_)));
    let frame = outer.bbox;
    for child in [rectangle, ellipse] {
        let shape = child.bbox;
        assert!(
            shape.x >= frame.x - 0.25
                && shape.y >= frame.y - 0.25
                && shape.x + shape.width <= frame.x + frame.width + 0.25
                && shape.y + shape.height <= frame.y + frame.height + 0.25,
            "중첩 도형 {shape:?}이 최상위 묶음 {frame:?}을 벗어났다"
        );
    }
    assert!(rectangle.bbox.x + rectangle.bbox.width < ellipse.bbox.x);
}
