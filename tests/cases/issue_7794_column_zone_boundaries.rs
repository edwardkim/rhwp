//! 관계형: 단 경계의 표·안내·본문 소속과 원본 단 간격을 검사한다.
//! 주석 갱신: 2026-11-29T23:02:00+09:00 (Asia/Seoul). 새 파일.
//! 한컴 2024 Print(13.0.0.4225, 한 장씩 인쇄)와 96 DPI·2px raw 실루엣으로 두 입력의 전쪽을 측정했다.
//! samples/issue7794/multicol-heading-{behind,topbottom}.hwpx 각각 1쪽. 두 입력 모두 Native 99.88%, fresh WASM 99.96%.
//! 독립 Print PDF: pdf/issue7794/multicol-heading-{behind,topbottom}-2024.pdf. 전쪽 수치와 확대 판독: mydocs/pr/assets/issue7794-7797/.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn visible_text_y(column: &RenderNode, text: &str) -> f64 {
    let matches: Vec<_> = column
        .children
        .iter()
        .flat_map(|line| line.children.iter())
        .filter(|node| {
            node.visible
                && !node.editor_only
                && matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == text)
        })
        .collect();
    assert_eq!(matches.len(), 1, "{text}는 한 번만 해당 단에 배치된다");
    matches[0].bbox.y
}

#[test]
fn stored_inline_heading_and_notice_occupy_one_zone_each() {
    for input in [
        include_bytes!("../../samples/issue7794/multicol-heading-behind.hwpx").as_slice(),
        include_bytes!("../../samples/issue7794/multicol-heading-topbottom.hwpx").as_slice(),
    ] {
        let mut core = DocumentCore::from_bytes(input).expect("다단 재현 문서 열기");
        core.set_hangul2024_compat(true);
        assert_eq!(core.page_count(), 1, "안내와 본문이 같은 쪽에 남는다");
        let tree = core.build_page_render_tree(0).expect("첫 쪽 조판");
        let body = tree
            .root
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
            .expect("본문");
        let columns: Vec<_> = body
            .children
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::Column(_)))
            .collect();
        assert_eq!(
            columns.len(),
            3,
            "머리표·안내·본문이 독립 단 영역을 차지한다"
        );
        let table = columns[0]
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
            .expect("머리표는 첫 다단 영역에 속한다");
        assert!(columns[1].bbox.width > columns[0].bbox.width);
        assert_eq!(columns[2].bbox.width, columns[0].bbox.width);
        let notice = visible_text_y(columns[1], "OneColumnNotice");
        let notice_end = visible_text_y(columns[1], "OneColumnNoticeEnd");
        let body_start = visible_text_y(columns[2], "TwoColumnBody");
        // 원본 구역의 단 사이 간격은 1,134 HWPUNIT이다.
        let section_gap = 1134.0 / 75.0;
        assert!((notice - (table.bbox.y + table.bbox.height) - section_gap).abs() < 0.02);
        assert!(notice < notice_end && notice_end < body_start);
    }
}
