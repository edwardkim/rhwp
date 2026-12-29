//! 관계형·고정형 회귀. 표지 제목의 축소 글자와 음영이 차지하는 줄 상자를 대조한다.
//! 주석 갱신 2026-12-30 03:51 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! public-report 1~6쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/10889/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/10889.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

#[test]
fn issue_10889_shading_fills_the_title_lines_without_enlarging_the_glyphs() {
    let bytes = std::fs::read("samples/issue10889/public-report.hwp").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(core.page_count(), 6);
    let tree = core.build_page_render_tree(0).unwrap();
    fn check(node: &RenderNode, found: &mut Vec<String>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            for (index, child) in node.children.iter().enumerate() {
                let RenderNodeType::TextRun(run) = &child.node_type else {
                    continue;
                };
                if !matches!(run.text.as_str(), "리포트의 제목" | "두 줄로 작성") {
                    continue;
                }
                found.push(run.text.clone());
                assert!(run.style.font_size < node.bbox.height);
                assert!(rhwp::model::color::char_shade(run.style.shade_color).is_none());
                let mut backgrounds = node.children[..index].iter().filter(|n|
                    matches!(&n.node_type, RenderNodeType::Rectangle(rect) if rect.style.fill_color == Some(0x00C0C0C0))
                );
                let bg = &backgrounds
                    .next()
                    .expect("제목 글자보다 먼저 그린 음영")
                    .bbox;
                assert!(backgrounds.next().is_none());
                assert!((bg.y - node.bbox.y).abs() < 0.01);
                assert!((bg.height - node.bbox.height).abs() < 0.01);
                assert!((bg.x - child.bbox.x).abs() < 0.01);
                assert!((bg.width - child.bbox.width).abs() < 0.01);
            }
        }
        for child in &node.children {
            check(child, found);
        }
    }
    let mut titles = Vec::new();
    check(&tree.root, &mut titles);
    assert_eq!(titles, ["리포트의 제목", "두 줄로 작성"]);
}
