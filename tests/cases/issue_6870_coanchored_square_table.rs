//! 고정형 — [#6870] 한 문단의 두 부동 표와 뒤 저장 글줄의 3쪽 소유권.
//! 주석 갱신: 2026-12-18T05:48:44+09:00(새 파일). 제품 소스 24dbe0e0b7.
//! 기준: `pdf/issue6870/repro_floating_table-2020.pdf`, 한컴 2020 Hancom PDF Print.
//! Native 전3쪽 100.00%, 99.94%, 99.97%; fresh WASM 전3쪽 100.00%, 99.94%, 99.97% (96 DPI, 2px raw).
//! 독립 Print의 표 괘선 중심과 본문 글리프 기준선을 96 DPI ±2px로 확인한다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

fn collect<'a>(node: &'a RenderNode, result: &mut Vec<&'a RenderNode>) {
    result.push(node);
    for child in &node.children {
        collect(child, result);
    }
}

fn assert_near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 2.0,
        "{actual:.3} vs {expected:.3}"
    );
}

fn assert_table(bbox: &BoundingBox, top: f64, bottom: f64) {
    assert_near(bbox.y, top);
    assert_near(bbox.y + bbox.height, bottom);
}

#[test]
fn coanchored_square_table_uses_physical_fragments_and_one_host_tail() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue6870/repro_floating_table.hwpx"
    ))
    .unwrap();
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), 3);
    let expected = [(267.2, 994.8), (132.2, 1008.0), (132.2, 714.7)];
    for (page, (top, bottom)) in expected.into_iter().enumerate() {
        let tree = core.build_page_render_tree(page as u32).unwrap();
        let mut nodes = Vec::new();
        collect(&tree.root, &mut nodes);
        let tables: Vec<_> = nodes
            .iter()
            .filter(|node| matches!(&node.node_type, RenderNodeType::Table(t)
                if t.para_index == Some(2) && t.control_index == Some(1) && t.cell_context.is_none()))
            .collect();
        assert_eq!(tables.len(), 1, "{}쪽 큰 표", page + 1);
        assert_table(&tables[0].bbox, top, bottom);
        let body_runs: Vec<_> = nodes
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run)
                    if run.para_index == Some(2)
                        && run.cell_context.is_none()
                        && !run.text.trim().is_empty() =>
                {
                    Some((node.bbox.y + run.baseline, run.text.as_str()))
                }
                _ => None,
            })
            .collect();
        if page < 2 {
            assert!(body_runs.is_empty(), "뒤 문단은 3쪽에만 출력");
        } else {
            assert_eq!(body_runs.len(), 2);
            assert_near(body_runs[0].0, 732.64);
            assert_near(body_runs[1].0, 756.96);
            assert!(body_runs[0].1.starts_with("가나다라"));
            assert!(body_runs[1].1.starts_with("나다라"));
        }
        if page == 1 {
            for row in [38, 41] {
                let cell = nodes
                    .iter()
                    .find(|node| {
                        matches!(&node.node_type,
                    RenderNodeType::TableCell(cell) if cell.row == row && cell.col == 2)
                    })
                    .unwrap();
                let mut cell_nodes = Vec::new();
                collect(cell, &mut cell_nodes);
                let lines: Vec<_> = cell_nodes
                    .iter()
                    .filter(|node| matches!(&node.node_type, RenderNodeType::TextLine(_)))
                    .collect();
                assert_eq!(lines.len(), 2);
                assert!(lines[1].children.iter().any(
                    |node| matches!(&node.node_type, RenderNodeType::TextRun(run)
                        if run.text.starts_with("가나다"))
                ));
            }
        }
    }
}
