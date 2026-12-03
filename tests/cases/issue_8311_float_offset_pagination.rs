//! 검사 유형: 관계형·고정형(독립 Print 쪽수).
//! 주석 갱신: 2026-12-03T03:09:25+09:00.
//! 직전 파일 변경: 2026-12-03T02:13:03+09:00 d9b90198090649a2ad4b8d1cd919cf89a1a2001b.
//! 2026-12-01 측정 raw(96 DPI, PDFium, 색상 경계 보정 전 2px).
//! 쪽별 수치는 Native / fresh WASM 순서다.
//! stack.hwp (3쪽) 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%, 3쪽 100.00% / 100.00%.
//! 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! stack.hwpx (3쪽) 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%, 3쪽 100.00% / 100.00%.
//! 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! 근거: mydocs/pr/assets/issue8311/README.md.
//!
//! #8312 2026-12-01 측정:
//! order.hwp (3쪽) 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%, 3쪽 100.00% / 100.00%.
//! 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! order.hwpx (3쪽) 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%, 3쪽 100.00% / 100.00%.
//! 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! 근거: mydocs/pr/assets/issue8312/README.md.
//! order-bookmark.hwpx(3쪽), 2026-12-03, 같은 96 DPI raw 측정.
//! 1~3쪽 각각 Native / fresh WASM 100.00% / 100.00%, 전쪽 최저 100.00% / 100.00%.
//! 근거: mydocs/pr/assets/integration-9734-9736/README.md.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const EPSILON: f64 = 1e-6;

fn tables_within_columns<'a>(
    node: &'a RenderNode,
    column: Option<&'a RenderNode>,
    tables: &mut Vec<(&'a RenderNode, &'a RenderNode)>,
) {
    let column = if matches!(node.node_type, RenderNodeType::Column(_)) {
        Some(node)
    } else {
        column
    };
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        tables.push((node, column.expect("the body column owns the table")));
    }
    for child in &node.children {
        tables_within_columns(child, column, tables);
    }
}

fn cells_in_table<'a>(node: &'a RenderNode, cells: &mut Vec<&'a RenderNode>) {
    if matches!(node.node_type, RenderNodeType::TableCell(_)) {
        cells.push(node);
        return;
    }
    for child in &node.children {
        cells_in_table(child, cells);
    }
}

fn text(node: &RenderNode, output: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        output.push_str(run.display_or_text());
    }
    for child in &node.children {
        text(child, output);
    }
}

fn assert_contains(container: BoundingBox, inner: BoundingBox) {
    assert!(inner.width > 0.0 && inner.height > 0.0);
    assert!(BoundingBox::new(
        container.x - EPSILON,
        container.y - EPSILON,
        container.width + 2.0 * EPSILON,
        container.height + 2.0 * EPSILON,
    )
    .contains(&inner));
}

fn assert_table_pages(document: &DocumentCore) {
    assert_eq!(document.page_count(), 3);
    let mut offsets = [0.0; 3];
    for (index, offset) in offsets.iter_mut().enumerate() {
        let page = document.build_page_render_tree(index as u32).unwrap();
        let mut tables = Vec::new();
        tables_within_columns(&page.root, None, &mut tables);
        let [(table, column)] = tables.as_slice() else {
            panic!("page {} should contain exactly one table", index + 1);
        };
        assert_contains(column.bbox, table.bbox);
        *offset = table.bbox.y - column.bbox.y;

        let mut cells = Vec::new();
        cells_in_table(table, &mut cells);
        assert_eq!(cells.len(), 10, "page {} row count", index + 1);
        let mut bottom = table.bbox.y;
        for (row, cell) in cells.into_iter().enumerate() {
            assert_contains(table.bbox, cell.bbox);
            assert!(
                cell.bbox.y >= bottom - EPSILON,
                "rows stay ordered and disjoint"
            );
            bottom = cell.bbox.y + cell.bbox.height;
            let mut actual = String::new();
            text(cell, &mut actual);
            actual.retain(|ch| !ch.is_whitespace());
            assert_eq!(actual, format!("표{}행{}", index + 1, row + 1));
        }
    }
    // The independent prints place the later tables at the body top plus
    // the source's 141 HWPUNIT outer margin, without repeating the anchor offset.
    const OUTER_TOP_MARGIN_PX: f64 = 141.0 * 96.0 / 7200.0;
    assert!(offsets[0] > offsets[1]);
    for offset in &offsets[1..] {
        assert!(
            (*offset - OUTER_TOP_MARGIN_PX).abs() <= 0.5,
            "table top inset: {offset}"
        );
    }
}

#[test]
fn paragraph_anchor_offsets_do_not_restart_on_subsequent_pages() {
    for source in [
        &include_bytes!("../../samples/issue8311/stack.hwp")[..],
        &include_bytes!("../../samples/issue8311/stack.hwpx")[..],
    ] {
        let mut document = DocumentCore::from_bytes(source).unwrap();
        assert_table_pages(&document);

        // An edit to the title must keep the following table paragraph's anchor.
        document.insert_text_native(0, 0, 0, "Edit: ").unwrap();
        assert!(document.document().sections[0].paragraphs[0]
            .text
            .starts_with("Edit: "));
        assert_table_pages(&document);
    }
}

#[test]
fn coanchored_tables_keep_their_document_order_on_separate_pages() {
    for source in [
        &include_bytes!("../../samples/issue8312/order.hwp")[..],
        &include_bytes!("../../samples/issue8312/order.hwpx")[..],
        &include_bytes!("../../samples/issue8312/order-bookmark.hwpx")[..],
    ] {
        let document = DocumentCore::from_bytes(source).unwrap();
        assert_table_pages(&document);
    }
}
