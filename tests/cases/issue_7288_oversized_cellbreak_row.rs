//! 고정형: 쪽 소속과 실제 행 원점·둘째 행 하단 ±1px. 관계형: 원본 줄 저장 및 다른 분할 모드 보존.
//! 주석 갱신: 2026-12-18T11:42:04+09:00 (신규 파일).
//! Native/fresh WASM 모두 6종 14쪽 전쪽 raw 100.00% (96dpi, 동일 한컴 2020 진단 Print).
//! 증적: mydocs/pr/assets/issue7288-oversized-cell/{native,wasm}/oversize-mode1/silhouette.tsv.
//! #7288: 첫 셀이 새 쪽보다 높은 2행 1열 표의 CellBreak 원자 행 경계.
//! 독립 한컴 2020 Print에서 물리 1쪽은 빈 쪽, 2쪽 첫 행, 3쪽 둘째 행이다.
//! 한컴 Print의 실제 용지 경계에서 첫 셀의 보이지 않는 나머지 줄은 저장 데이터에 보존된다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const HOST: usize = 28;

fn create_saved_table(page_break: u8, line_count: usize) -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().expect("빈 문서");
    for _ in 0..HOST {
        doc.insert_paragraph_native(0, 0).expect("빈 문단");
    }
    doc.create_table_native(0, HOST, 0, 2, 1)
        .expect("2행 1열 표");
    for cell in 0..2 {
        doc.set_cell_properties_native(0, HOST, 0, cell, r#"{"height":1875}"#)
            .expect("셀 높이");
    }
    doc.set_table_properties_native(0, HOST, 0, &format!(r#"{{"pageBreak":{page_break}}}"#))
        .expect("쪽 경계에서 나눔");
    for i in (1..=line_count).rev() {
        doc.insert_text_in_cell_native(
            0,
            HOST,
            0,
            0,
            0,
            0,
            &format!("줄{i} 한글 본문 내용입니다 길게 씁니다.\r"),
        )
        .expect("첫 셀의 독립 글줄");
    }
    let bytes = doc.export_hwpx_native().expect("HWPX 저장");
    DocumentCore::from_bytes(&bytes).expect("HWPX 다시 열기")
}

struct CellFrame {
    row: u16,
    x: f64,
    y: f64,
    bottom: f64,
}

fn collect_cells(node: &RenderNode, rows: &mut Vec<CellFrame>) {
    if let RenderNodeType::TableCell(cell) = &node.node_type {
        rows.push(CellFrame {
            row: cell.row,
            x: node.bbox.x,
            y: node.bbox.y,
            bottom: node.bbox.y + node.bbox.height,
        });
    }
    for child in &node.children {
        collect_cells(child, rows);
    }
}

fn page_cells(doc: &DocumentCore) -> Vec<Vec<CellFrame>> {
    (0..doc.page_count())
        .map(|page| {
            let tree = doc.build_page_render_tree(page).expect("쪽 렌더 트리");
            let mut rows = Vec::new();
            collect_cells(&tree.root, &mut rows);
            rows
        })
        .collect()
}

#[test]
fn oversized_cellbreak_moves_the_first_row_once_and_keeps_the_next_row() {
    let doc = create_saved_table(1, 60);
    assert_eq!(doc.page_count(), 3);
    let pages = page_cells(&doc);
    let rows: Vec<Vec<u16>> = pages
        .iter()
        .map(|cells| cells.iter().map(|cell| cell.row).collect())
        .collect();
    assert_eq!(rows, vec![vec![], vec![0], vec![1]]);
    // Print 각 행 왼쪽 117.217px, 위 136.011px, 둘째 행 하단 160.944px.
    for cell in [&pages[1][0], &pages[2][0]] {
        assert!((cell.x - 117.217).abs() <= 1.0, "행 x={}", cell.x);
        assert!((cell.y - 136.011).abs() <= 1.0, "행 y={}", cell.y);
    }
    assert!(
        (pages[2][0].bottom - 160.944).abs() <= 1.0,
        "둘째 행 하단={}",
        pages[2][0].bottom
    );
    let source = &doc.document().sections[0].paragraphs[HOST].controls[0];
    let Control::Table(table) = source else {
        panic!("원본 표 없음")
    };
    let text: String = table.cells[0]
        .paragraphs
        .iter()
        .map(|p| p.text.as_str())
        .collect();
    for line in 1..=60 {
        assert!(
            text.contains(&format!("줄{line} 한글")),
            "저장된 {line}번 줄 누락"
        );
    }
}

#[test]
fn oversized_rowbreak_still_splits_the_first_row() {
    let pages = page_cells(&create_saved_table(2, 60));
    let rows: Vec<Vec<u16>> = pages
        .iter()
        .map(|cells| cells.iter().map(|cell| cell.row).collect())
        .collect();
    assert!(rows.iter().filter(|row| row.contains(&0)).count() > 1);
    assert_eq!(rows.iter().filter(|row| row.contains(&1)).count(), 1);
}
