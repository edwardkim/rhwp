//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: d614e603b6 2026-12-20T16:46:31+09:00.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9431, Native 1쪽 최저 100.00%, fresh WASM 1쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00%.
//! WASM 쪽별 점수: 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9431/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9431/wasm/silhouette.tsv.
//!
//! #9431: the opening table spans two columns and owns the original header-band origin.
use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn collect<'a>(
    node: &'a RenderNode,
    tables: &mut Vec<&'a RenderNode>,
    runs: &mut Vec<&'a RenderNode>,
) {
    match &node.node_type {
        RenderNodeType::Table(_) => tables.push(node),
        RenderNodeType::TextRun(_) => runs.push(node),
        _ => {}
    }
    for child in &node.children {
        collect(child, tables, runs);
    }
}

#[test]
fn opening_table_preserves_its_negative_offset_and_column_start() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9431/head-table-negative-offset.hwp"
    ))
    .unwrap();
    assert_eq!(doc.page_count(), 1);
    let tree = doc.build_page_render_tree(0).unwrap();
    let mut tables = Vec::new();
    let mut runs = Vec::new();
    collect(&tree.root, &mut tables, &mut runs);
    let header = tables
        .into_iter()
        .find(|table| table.bbox.width > 890.0)
        .expect("body-wide table");
    // Page body top 9920 HU; original signed offset -2968 HU, 5244 HU
    // height and 1417 HU outer bottom. The independently printed first body
    // line in both columns starts at the same reserved end.
    let body_top = 9920.0 / 75.0;
    let top = body_top - 2968.0 / 75.0;
    let reserve_end = body_top + 3693.0 / 75.0;
    assert!(
        (header.bbox.y - top).abs() < 0.5,
        "actual {} expected {}",
        header.bbox.y,
        top
    );
    for column in [0, 1] {
        let start = runs
            .iter()
            .filter(|node| {
                node.bbox.y >= header.bbox.y + header.bbox.height - 0.5
                    && if column == 0 {
                        node.bbox.x < 550.0
                    } else {
                        node.bbox.x >= 550.0
                    }
            })
            .map(|node| node.bbox.y)
            .fold(f64::INFINITY, f64::min);
        assert!(
            (start - reserve_end).abs() < 1.0,
            "column {column}: {start} vs {reserve_end}"
        );
    }
}

#[test]
fn saved_terminal_left_tab_does_not_acquire_a_dotted_leader() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9431/head-table-negative-offset.hwp"
    ))
    .unwrap();
    let para = &doc.document().sections[0].paragraphs[12];
    assert_eq!(para.tab_extended.len(), 2);
    assert_eq!(para.tab_extended[1][..3], [44, 0, 0x0100]);
    let tree = doc.build_page_render_tree(0).unwrap();
    let mut tables = Vec::new();
    let mut runs = Vec::new();
    collect(&tree.root, &mut tables, &mut runs);
    let terminal = runs
        .iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run.para_index == Some(12)
                    && run.cell_context.is_none()
                    && run.text.ends_with('\t') =>
            {
                Some(run)
            }
            _ => None,
        })
        .expect("saved terminal tab");
    assert!(terminal.style.tab_leaders.is_empty());
}
