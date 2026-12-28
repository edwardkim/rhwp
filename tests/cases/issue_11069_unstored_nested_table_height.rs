//! [#11069] 관계형·고정형 회귀. 저장 줄이 없는 빈 문단에서 자리차지 표의 마지막 행을 보존한다.
//! 주석 갱신 2026-12-30 09:45:54 KST. 신규 파일.
//! 빈 문서에서 만든 samples/issue11069/nested-table.hwp의 둘째 쪽에 아래 정렬 표가 있다.
//! 첫 칸의 배경 표는 흐름에 쌓지 않고, 자리차지 표의 위쪽 거리와 실제 높이, 양쪽 여백은
//! 다음 칸 앞에 확보한다. 안쪽 표의 마지막 행 두 칸과 다음 행의 위치를 함께 확인한다.
//! 분석은 mydocs/tech/investigations/oldest3_20261230/11069.md에 있다.
//! 측정일 2026-12-30. 한글 2020 Hancom PDF, 96dpi, Visual Sweep raw 실루엣(2px 이웃).
//! nested-table.hwp 전쪽 순서(%) Native 100.00, 100.00 / fresh WASM 100.00, 100.00.
//! 전쪽 최저 100.00% / 100.00%.
//! 근거 mydocs/pr/assets/oldest3_20261230/reproductions/11069/pages.tsv.
//! 기준 pdf/issue11069/nested-table-2020.pdf. 직접 만든 재현본을 같은 버전으로 인쇄했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn table(root: &RenderNode, rows: u16, cols: u16) -> Option<&RenderNode> {
    if matches!(&root.node_type, RenderNodeType::Table(t) if (t.row_count, t.col_count) == (rows, cols))
    {
        return Some(root);
    }
    root.children
        .iter()
        .find_map(|child| table(child, rows, cols))
}

fn append_text(node: &RenderNode, target: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        target.push_str(&run.text);
    }
    for child in &node.children {
        append_text(child, target);
    }
}

#[test]
fn unstored_float_table_retains_the_final_row_above_the_next_cell() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11069/nested-table.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(core.page_count(), 2, "첫 쪽과 표가 있는 둘째 쪽");
    let Control::Table(parent) = &core.document().sections[0].paragraphs[2].controls[0] else {
        panic!("둘째 쪽 아래 정렬 표");
    };
    assert_eq!((parent.row_count, parent.col_count), (2, 1));
    let cell = &parent.cells[0];
    assert_eq!(cell.paragraphs.len(), 1);
    let host = &cell.paragraphs[0];
    let Control::Table(child) = &host.controls[0] else {
        panic!("첫 칸의 안쪽 표");
    };
    assert_eq!((child.row_count, child.col_count), (10, 2));
    assert_eq!(child.common.vertical_offset, 3000);
    assert_eq!(
        child.common.text_wrap,
        rhwp::model::shape::TextWrap::TopAndBottom
    );
    assert!(host.controls.iter().any(|c| matches!(c, Control::Table(t) if t.common.text_wrap == rhwp::model::shape::TextWrap::BehindText)));
    let padding = cell.effective_padding(&parent.padding);
    let page = core.build_page_render_tree(1).unwrap();
    let outer = table(&page.root, parent.row_count, parent.col_count).unwrap();
    let row = |idx| {
        outer
            .children
            .iter()
            .find(|n| matches!(&n.node_type, RenderNodeType::TableCell(c) if c.row == idx))
            .unwrap()
    };
    let first = row(0);
    let rendered = table(first, child.row_count, child.col_count).unwrap();
    let px = |hu: i32| f64::from(hu) * 96.0 / 7200.0;
    let lead = i32::from(padding.top)
        + child.common.vertical_offset as i32
        + i32::from(child.outer_margin_top);
    assert!((rendered.bbox.y - first.bbox.y - px(lead)).abs() <= 1.0);
    let mut rows = std::collections::BTreeSet::new();
    let mut last_row = String::new();
    for node in &rendered.children {
        if let RenderNodeType::TableCell(item) = &node.node_type {
            rows.insert(item.row);
            if item.row + 1 == child.row_count {
                append_text(node, &mut last_row);
            }
        }
    }
    assert_eq!(rows, (0..child.row_count).collect());
    assert_eq!(last_row.matches("LastA").count(), 1);
    assert_eq!(last_row.matches("LastB").count(), 1);
    let trailing = i32::from(padding.bottom) + i32::from(child.outer_margin_bottom);
    let end = rendered.bbox.y + rendered.bbox.height + px(trailing);
    assert!(
        (row(1).bbox.y - end).abs() <= 1.0,
        "배경 표를 별도로 쌓거나 마지막 행을 자르지 않는다"
    );
}
