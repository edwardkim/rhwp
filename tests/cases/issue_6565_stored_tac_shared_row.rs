//! 고정형 — [#6565] 같은 저장 줄의 표 3개와 다음 줄의 넓은 표를 한 쪽에 배치한다.
//! 주석 갱신: 2026-12-18T02:53:28+09:00(새 파일). 제품 소스 0f99837de0.
//! 기준: `pdf/issue6565/four-inline-tables-2020.pdf`, 한컴 2020 Hancom PDF Print 1쪽.
//! Native 100.00%, fresh WASM 100.00% (96 DPI, 보정 전 2px raw). 독립 PDF 확대 판독 완료.
//! 독립 Print의 채움 사각형 및 테두리 중심 좌표를 96 DPI로 환산하고 ±2px로 검사한다.
//! `mydocs/pr/assets/issue6565/`에 전체 TSV와 review/overlay, 인쇄 영수증을 보존한다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

fn collect_tables(node: &RenderNode, tables: &mut Vec<BoundingBox>) {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        tables.push(node.bbox.clone());
    }
    for child in &node.children {
        collect_tables(child, tables);
    }
}

#[test]
fn stored_inline_tables_share_a_row_before_wider_table() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue6565/four-inline-tables.hwpx"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 1);
    let tree = core.build_page_render_tree(0).unwrap();
    let mut tables = Vec::new();
    collect_tables(&tree.root, &mut tables);
    assert_eq!(tables.len(), 4);
    // 첫 세 표의 y가 동등하고 x 순서대로 배열된 뒤 네 번째 표가 다음 줄에 놓인다.
    assert!((tables[1].y - tables[0].y).abs() <= 0.5);
    assert!((tables[2].y - tables[0].y).abs() <= 0.5);
    assert!(tables[0].x + tables[0].width <= tables[1].x);
    assert!(tables[1].x + tables[1].width <= tables[2].x);
    assert!(tables[2].y + tables[2].height <= tables[3].y);
    let expected = [
        [76.048, 96.375, 328.476, 158.867],
        [332.309, 96.375, 573.393, 158.867],
        [577.069, 96.375, 791.793, 158.867],
        [71.735, 180.283, 796.267, 712.980],
    ];
    for (index, (table, expected)) in tables.iter().zip(expected).enumerate() {
        let edges = [
            table.x,
            table.y,
            table.x + table.width,
            table.y + table.height,
        ];
        for (actual, expected) in edges.into_iter().zip(expected) {
            assert!(
                (actual - expected).abs() <= 2.0,
                "{}번째 표 좌표 {actual:.3} vs {expected:.3}",
                index + 1
            );
        }
    }
}
