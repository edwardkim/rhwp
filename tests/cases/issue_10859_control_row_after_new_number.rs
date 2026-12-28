//! 관계형·고정형 회귀. 새 번호와 그림 뒤에 있는 묶음의 저장 줄로 전진한다.
//! 주석 갱신 2026-12-30 07:22:40 KST. 신규 파일.
//! 2026-12-30 한컴 2020 Hancom PDF 인쇄본과 96 DPI Visual Sweep raw 실루엣(2px 이웃).
//! 각 입력의 쪽 순서로 Native / fresh WASM 일치율(%)을 기록했다.
//! title-band-hwp.hwp 전체 2쪽 100.00, 98.13 / 100.00, 98.12.
//! 전쪽 최저 98.13 / 98.12.
//! 근거 mydocs/pr/assets/oldest3_20261230/10859/title-band-hwp/{native,wasm}/silhouette.tsv.
//! title-band-hwpx.hwpx 전체 2쪽 100.00, 98.13 / 100.00, 98.12.
//! 전쪽 최저 98.13 / 98.12.
//! 근거 mydocs/pr/assets/oldest3_20261230/10859/title-band-hwpx/{native,wasm}/silhouette.tsv.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn find(node: &RenderNode, cond: fn(&RenderNodeType) -> bool) -> Option<&RenderNode> {
    if cond(&node.node_type) {
        return Some(node);
    }
    node.children.iter().find_map(|n| find(n, cond))
}

fn check(input: &[u8]) {
    let core = DocumentCore::from_bytes(input).unwrap();
    assert_eq!(core.page_count(), 2);
    let first = core.build_page_render_tree(0).unwrap();
    let second = core.build_page_render_tree(1).unwrap();
    assert!(find(&first.root, |n| matches!(n, RenderNodeType::Image(_))).is_some());
    let group = find(&second.root, |n| matches!(n, RenderNodeType::Group(_))).unwrap();
    let after = find(
        &second.root,
        |n| matches!(n,RenderNodeType::TextRun(r) if r.text=="After band 1"),
    )
    .unwrap();
    let lines = &core.document().sections[0].paragraphs[27].line_segs;
    assert_eq!(lines.len(), 3);
    let band = &lines[2];
    assert_eq!(band.text_start, 16);
    let advance = f64::from(band.line_height + band.line_spacing) * 96.0 / 7200.0;
    assert!(after.bbox.y >= group.bbox.y + group.bbox.height);
    assert!(
        (after.bbox.y - group.bbox.y - advance).abs() < 1.0,
        "묶음 줄의 전진량으로 뒤 문단을 배치해야 한다"
    );
}
#[test]
fn hwp_uses_the_row_of_the_group_after_a_number_and_a_picture() {
    check(include_bytes!(
        "../../samples/issue10859/title-band-hwp.hwp"
    ));
}
#[test]
fn hwpx_uses_the_row_of_the_group_after_a_number_and_a_picture() {
    check(include_bytes!(
        "../../samples/issue10859/title-band-hwpx.hwpx"
    ));
}
