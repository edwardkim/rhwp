//! 관계형·고정형 — 국민권익위원회 예규 제54호 개정안의 글줄 경계와 전체 쪽수.
//! 주석 갱신 2026-12-17 18:47 KST (UTC+09:00).
//! 2026-12-17, 한글 2024 Print, 96 dpi Visual Sweep, 색상 보정 전 2px 실루엣.
//! samples/docs1095/10607.hwp 및 pdf/docs1095/10607-2024.pdf.
//! 최초 측정 9f7ba480e7, Native / fresh WASM 각 40쪽, 최저 98.93 / 98.27%.
//! 6쪽 99.99 / 99.99%, 33쪽 99.36 / 99.22%.
//! https://github.com/planet6897/rhwp-issue-docs/issues/1095#issuecomment-7798990919
//! 통합 후 재측정 근거는 mydocs/pr/assets/acrc10607/ 참조.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};

fn core() -> DocumentCore {
    let bytes = include_bytes!("../../samples/docs1095/10607.hwp");
    let mut doc = DocumentCore::from_bytes(bytes).unwrap();
    doc.set_hangul2024_compat(true);
    assert_eq!(doc.page_count(), 40);
    doc
}
fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        collect(child, nodes);
    }
}
fn lines(page: u32) -> Vec<String> {
    let doc = core();
    let tree = doc.build_page_render_tree(page - 1).unwrap();
    let mut nodes = vec![];
    collect(&tree.root, &mut nodes);
    nodes
        .iter()
        .filter(|n| matches!(n.node_type, Kind::TextLine(_)))
        .map(|n| {
            let mut contents = vec![];
            collect(n, &mut contents);
            let mut text = String::new();
            for child in contents {
                if let Kind::TextRun(run) = &child.node_type {
                    text.push_str(run.display_or_text());
                }
            }
            text.retain(|c| !c.is_whitespace());
            text
        })
        .collect()
}
fn boundary(rows: &[String], end: &str, start: &str, expected: usize) {
    assert_eq!(
        rows.windows(2)
            .filter(|pair| pair[0].ends_with(end) && pair[1].starts_with(start))
            .count(),
        expected,
        "{end} / {start}: {rows:?}"
    );
}
#[test]
fn mixed_human_myeongjo_preserves_manual_break() {
    let rows = lines(6);
    boundary(&rows, "1년을초과", "하여근무한경우", 1);
    boundary(&rows, "인사교류자의", "교류경력에대하여는", 2);
}
#[test]
fn gulimche_leader_keeps_evaluation_lines() {
    let rows = lines(33);
    boundary(&rows, "자신의입장을", "설득한다.", 1);
    boundary(&rows, "행위를하", "지않는다.", 1);
    boundary(&rows, "공무원)가", "원하는바를", 1);
    boundary(&rows, "충족하도록배", "려하는능력", 1);
}
