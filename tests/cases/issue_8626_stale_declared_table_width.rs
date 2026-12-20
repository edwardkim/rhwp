//! Hancom 2024 retains a consensus stored row grid even if it exceeds the object width.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    model::table::{Cell, Table},
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn find<'a>(node: &'a RenderNode, pred: &impl Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pred(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, pred))
}

#[test]
fn all_complete_rows_define_the_physical_width() {
    let doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue8626/all-rows-wide.hwpx"))
            .unwrap();
    assert_eq!(doc.page_count(), 1);
    let tree = doc.build_page_render_tree(0).unwrap();
    let table = find(&tree.root, &|n| {
        matches!(n.node_type, RenderNodeType::Table(_))
    })
    .unwrap();
    assert!((table.bbox.width - 576.0).abs() <= 1.0, "{:?}", table.bbox);
    let cell = find(
        table,
        &|n| matches!(&n.node_type,RenderNodeType::TableCell(c) if c.row==0 && c.col==0),
    )
    .unwrap();
    assert!((cell.bbox.width - 288.0).abs() <= 1.0, "{:?}", cell.bbox);
}

#[test]
fn a_matching_declared_row_prevents_rejecting_the_document_width() {
    let mut table = Table {
        row_count: 3,
        col_count: 2,
        ..Table::default()
    };
    table.common.width = 42520;
    table.cells = vec![
        Cell {
            row: 0,
            col: 0,
            row_span: 1,
            col_span: 1,
            width: 21600,
            ..Cell::default()
        },
        Cell {
            row: 0,
            col: 1,
            row_span: 1,
            col_span: 1,
            width: 21600,
            ..Cell::default()
        },
        Cell {
            row: 1,
            col: 0,
            row_span: 1,
            col_span: 2,
            width: 43200,
            ..Cell::default()
        },
        Cell {
            row: 2,
            col: 0,
            row_span: 1,
            col_span: 2,
            width: 42520,
            ..Cell::default()
        },
    ];
    assert_eq!(
        table.invalid_declared_width_rows(),
        [0, 1].into_iter().collect()
    );
    table.cells.pop();
    table.row_count = 2;
    assert!(table.invalid_declared_width_rows().is_empty());
}

#[test]
fn former_blank_prefix_does_not_shift_the_second_page() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8626/stale-table-width-pushed-boundary.hwpx"
    ))
    .unwrap();
    assert_eq!(doc.page_count(), 2);
    let tree = doc.build_page_render_tree(1).unwrap();
    let title = find(
        &tree.root,
        &|n| matches!(&n.node_type, RenderNodeType::TextRun(r) if r.text == "가가가가 가 가가가가"),
    )
    .unwrap();
    assert!((title.bbox.y - 108.47).abs() <= 1.0, "{:?}", title.bbox);
}
