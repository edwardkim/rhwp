//! 관계형 검사 — 재조판 전후의 행 높이, 표와 후속 본문 사이 간격 및 반복 전환을 확인한다.
//! 주석 갱신 2026-12-16 23:52 KST. 2026-12-16 96 DPI 2px 실루엣 raw, 표본 18738733.
//! 한컴 2024 인쇄 1쪽 및 전쪽 최저 Native 99.98%, fresh WASM 99.99%.
//! 한컴 2020 인쇄(2022 호환) 1쪽 및 전쪽 최저 Native 100.00%, fresh WASM 100.00%.
//! 근거: mydocs/pr/assets/nowon-cell-reflow/ (2024·2022 각 Native 및 WASM TSV와 비교 PNG).
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};

fn flatten(n: &RenderNode) -> Vec<&RenderNode> {
    let mut all = vec![n];
    for child in &n.children {
        all.extend(flatten(child));
    }
    all
}
fn sample(doc: &mut DocumentCore, modern: bool) -> (usize, f64, f64, f64) {
    doc.set_hangul2024_compat(modern);
    let tree = doc.build_page_render_tree(0).unwrap();
    let all = flatten(&tree.root);
    let tables: Vec<_> = all
        .iter()
        .copied()
        .filter(|n| matches!(&n.node_type,Kind::Table(t) if t.para_index==Some(7)))
        .collect();
    let [table] = tables.as_slice() else {
        panic!("expected one consent table")
    };
    let cells: Vec<_> = table
        .children
        .iter()
        .filter(|n| matches!(n.node_type, Kind::TableCell(_)))
        .collect();
    assert_eq!(cells.len(), 6);
    let label = cells
        .iter()
        .find(|n| matches!(&n.node_type,Kind::TableCell(c) if c.row==0 && c.col==0))
        .unwrap();
    let nodes = flatten(label);
    let text: String = nodes
        .iter()
        .filter_map(|n| match &n.node_type {
            Kind::TextRun(r) => Some(r.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "개인정보수집 이용의 범위");
    let lines = nodes
        .iter()
        .filter(|n| matches!(n.node_type, Kind::TextLine(_)))
        .count();
    for c in &cells {
        for line in flatten(c)
            .iter()
            .filter(|n| matches!(n.node_type, Kind::TextLine(_)))
        {
            assert!(
                line.bbox.y >= c.bbox.y
                    && line.bbox.y + line.bbox.height <= c.bbox.y + c.bbox.height + 1e-4
            );
        }
    }
    let end = table.bbox.y + table.bbox.height;
    let names: Vec<_> = all
        .iter()
        .filter(|n| matches!(&n.node_type,Kind::TextRun(r) if r.text.contains("노원구청장")))
        .collect();
    assert_eq!(names.len(), 1);
    assert!(names[0].bbox.y > end);
    (
        lines,
        label.bbox.height,
        table.bbox.height,
        names[0].bbox.y - end,
    )
}
#[test]
fn consent_table_reflow_moves_following_text_and_resets_on_switch() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/nowon-cell-reflow/nowon.hwp"))
            .unwrap();
    let [old, new, again, last] = [false, true, false, true].map(|m| sample(&mut doc, m));
    assert_eq!(old, again);
    assert_eq!(new, last);
    assert_eq!((old.0, new.0), (2, 1));
    assert!(old.1 > new.1 && old.2 > new.2);
    assert!((old.3 - new.3).abs() < 1e-4);
}
