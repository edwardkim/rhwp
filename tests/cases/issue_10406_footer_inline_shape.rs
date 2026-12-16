//! 관계형 · #10406 꼬리말의 인라인 도형과 뒤따르는 빈 문단의 줄 배치
//! 주석 갱신 2026-12-16 12:55:15 KST
//! 2026-12-16 한컴 2020 인쇄본과 96dpi 2px 보정 전 실루엣 비교(silhouette_raw_match_percent).
//! 전체 2쪽. 1·2쪽 각각 Native 100.00%, fresh WASM 100.00%. 전쪽 최저 100.00% / 100.00%.
//! 근거 mydocs/pr/assets/issue_10406/README.md, native.tsv, wasm.tsv.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::RenderNodeType;
use std::path::Path;

#[test]
fn footer_rule_occupies_its_line_before_both_empty_paragraphs() {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue10406/firefighter_support.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(file).unwrap()).unwrap();
    for page in 0..2 {
        let tree = core.build_page_render_tree(page).unwrap();
        let footer = tree
            .root
            .children
            .iter()
            .find(|n| matches!(n.node_type, RenderNodeType::Footer))
            .unwrap();
        let rules: Vec<_> = footer
            .children
            .iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::Line(_)))
            .collect();
        let [rule] = rules.as_slice() else {
            panic!("page {}: expected one footer rule", page + 1)
        };

        // 한컴 인쇄본의 가로선은 첫 줄 안에 있고 쪽번호와 떨어져 있다.
        // 원본의 세 줄은 높이가 같고 각각 900 + 452 HWPUNIT 간격으로 시작한다.
        let lines: Vec<_> = footer
            .children
            .iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::TextLine(_)))
            .collect();
        let number = format!("- {} -", page + 1);
        let (numbers, empty): (Vec<_>, Vec<_>) = lines.into_iter().partition(|line| {
            line.children.iter().any(|n| matches!(&n.node_type, RenderNodeType::TextRun(run) if run.text.trim() == number))
        });
        let [number_line] = numbers.as_slice() else {
            panic!("missing or duplicate page number {number}")
        };
        let [first, second, third] = empty.as_slice() else {
            panic!("expected three footer paragraphs on {number}")
        };
        assert!(
            first.bbox.y <= rule.bbox.y
                && rule.bbox.y + rule.bbox.height <= first.bbox.y + first.bbox.height
        );
        assert!(first.bbox.y + first.bbox.height < second.bbox.y);
        assert!(second.bbox.y + second.bbox.height < third.bbox.y);
        assert!(rule.bbox.y + rule.bbox.height < number_line.bbox.y);
    }
}
