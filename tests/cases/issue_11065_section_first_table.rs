//! 관계형·고정형 회귀. 구역 맨 앞 두 표와 다음 제목의 흐름을 검사한다.
//! 주석 갱신 2026-12-30 03:51 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! 156650467 1~2쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/11065/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/11065.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

#[test]
fn issue_11065_page_number_does_not_remove_the_first_table_band() {
    fn collect(node: &RenderNode, spans: &mut Vec<(f64, f64)>) {
        if matches!(&node.node_type, RenderNodeType::Table(_)) {
            spans.push((node.bbox.y, node.bbox.y + node.bbox.height));
            return;
        }
        for child in &node.children {
            collect(child, spans);
        }
    }
    let bytes = std::fs::read("samples/issue11065/156650467.hwpx").unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(doc.page_count(), 2);
    let mut spans = Vec::new();
    collect(&doc.build_page_render_tree(0).unwrap().root, &mut spans);
    assert_eq!(spans.len(), 3);
    for (span, top) in spans.iter().zip([98.2, 149.5, 185.8]) {
        assert!((span.0 - top).abs() <= 1.0, "{spans:?}");
    }
    assert!(spans.windows(2).all(|w| w[0].1 < w[1].0));
}
