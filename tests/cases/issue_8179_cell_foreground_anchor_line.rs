//! #8179: 칸 안 문단 기준 글 앞으로 표는 저장된 조절 부호가 있는 줄에 놓인다.
//! LH의 2026-10-22 공개 빈 입주자 모집 공고 HWPX 14쪽과 한컴 2020 Print PDF.
//! 근거: mydocs/pr/assets/issues-oldest-batch21-20261223/8179/analysis.md.
//! 저장 좌표 차이 2560 HU, 첫 글줄과 마지막 글줄 및 중첩 표 위치를 공개 렌더 트리에서 확인한다.
//! 문서 전체의 Native/fresh WASM 점수는 같은 검토 기록의 실제 산출표에서 관리한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        collect(child, nodes);
    }
}

fn table_at<'a>(nodes: &[&'a RenderNode], paragraph: usize) -> &'a RenderNode {
    nodes
        .iter()
        .copied()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.para_index == Some(paragraph))
        })
        .expect("표")
}

fn assert_nested_anchor(
    root: &RenderNode,
    outer_paragraph: usize,
    host_paragraph: usize,
    line_count: usize,
    pdf_table_top: f64,
) {
    let mut nodes = Vec::new();
    collect(root, &mut nodes);
    let outer = table_at(&nodes, outer_paragraph);
    let mut children = Vec::new();
    collect(outer, &mut children);
    let nested = table_at(&children, host_paragraph);
    let mut lines = Vec::new();
    for cell in &outer.children {
        if matches!(&cell.node_type, RenderNodeType::TableCell(_)) {
            for node in &cell.children {
                if matches!(&node.node_type, RenderNodeType::TextLine(line)
                    if line.para_index == Some(host_paragraph))
                {
                    lines.push(node.bbox.y);
                }
            }
        }
    }
    assert_eq!(lines.len(), line_count);
    let anchor = *lines.last().expect("저장 앵커 줄");
    assert!(
        (nested.bbox.y - pdf_table_top).abs() <= 2.0,
        "중첩 표 상단 {}, 한컴 Print 상단 {}",
        nested.bbox.y,
        pdf_table_top,
    );
    if line_count > 1 {
        assert!(
            (nested.bbox.y - anchor).abs() <= 2.0,
            "중첩 표 상단 {}, 저장 호스트 마지막 줄 {}",
            nested.bbox.y,
            anchor,
        );
        assert!(
            (anchor - lines[0] - 2560.0 * 96.0 / 7200.0).abs() <= 1.0,
            "세 저장 줄의 상대 위치 보존"
        );
    }
}

#[test]
fn issue8179_foreground_table_follows_last_stored_cell_line() {
    let input = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue8179/incheon-rental-recruitment-20261022.hwpx"),
    )
    .unwrap();
    let mut core = DocumentCore::from_bytes(&input).unwrap();
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), 15);
    let tree = core.build_page_render_tree(13).unwrap();
    assert_nested_anchor(&tree.root, 145, 5, 3, 680.38);
    assert_nested_anchor(&tree.root, 149, 4, 1, 1017.93);
}
