//! 관계형·고정형 회귀. 자리차지 표의 마지막 행과 새 쪽의 인라인 제목 표를 구분한다.
//! 주석 갱신 2026-12-30 09:45:54 KST. 신규 파일.
//! #11077의 마지막 두 쪽을 독립적인 2쪽 HWPX로 구성했다. 첫 표의 29행과
//! 마지막 두 행에 걸친 병합 칸, 다음 제목 표의 저장 줄 되감기를 보존한다.
//! 페이지 원점은 첫 쪽과 둘째 쪽의 제목 표로 비교한다.
//! 측정일 2026-12-30. 한글 2020 Hancom PDF, 96dpi, Visual Sweep raw 실루엣(2px 이웃).
//! last-row-inline-heading.hwpx 전쪽 순서(%) Native 100.00, 100.00 / fresh WASM 100.00, 100.00.
//! 전쪽 최저 100.00% / 100.00%.
//! 근거 mydocs/pr/assets/oldest3_20261230/reproductions/11077/pages.tsv.
//! 기준 pdf/issue11077/last-row-inline-heading-2020.pdf. 직접 만든 재현본을 같은 버전으로 인쇄했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn table(node: &RenderNode, host: usize) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(host)) {
        return Some(node);
    }
    node.children.iter().find_map(|child| table(child, host))
}

fn has_text(node: &RenderNode, text: &str) -> bool {
    matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(text))
        || node.children.iter().any(|child| has_text(child, text))
}

#[test]
fn last_row_keeps_its_contact_and_next_table_starts_on_a_new_page() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue11077/last-row-inline-heading.hwpx"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 2);
    let first = core.build_page_render_tree(0).unwrap();
    let second = core.build_page_render_tree(1).unwrap();
    let body = table(&first.root, 1).unwrap();
    let mut rows = std::collections::BTreeSet::new();
    for node in &body.children {
        if let RenderNodeType::TableCell(cell) = &node.node_type {
            rows.insert(cell.row);
        }
    }
    assert_eq!(rows, (0..29).collect());
    assert!(has_text(body, "마지막항목"));
    assert!(table(&first.root, 2).is_none());
    assert!(table(&second.root, 1).is_none());
    assert!(!has_text(&second.root, "마지막항목"));
    let previous = table(&first.root, 0).unwrap();
    let next = table(&second.root, 2).unwrap();
    assert!(has_text(next, "다음묶음"));
    assert!(
        (next.bbox.y - previous.bbox.y).abs() < 1.0,
        "두 쪽 제목 표의 위쪽 기준이 같아야 한다"
    );
}
