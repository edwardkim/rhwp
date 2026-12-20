//! 관계형: 저장 위쪽 정렬점이 확인된 셀의 글자 기준선과 원본 어센트의 관계를 검사한다.
//! 주석 갱신: 2026-12-09T01:05:00+09:00.
//! 치유농업 시행계획 전 37쪽, 96 DPI·2px raw. 34쪽 Native 99.99%, fresh WASM 99.99%.
//! 전쪽 최저 Native 93.87%·fresh WASM 93.83%. 독립 기준은 한컴 2020 Hancom PDF Print이다.
//! 실제 운영 웹폰트나 사용자 글꼴 설치에 의존하지 않는 상대 기준선 검사다.
//! 검증 소스: `aff1bd75091aeafc91b7952a9f30e031abfc51a7`.
//! 근거: mydocs/pr/assets/integration_20261208_gtk_canvas_ci/10069/p034-baseline-cause.md.

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType, TextRunNode};
use rhwp::DocumentCore;

fn find_text_run<'a>(node: &'a RenderNode, text: &str) -> Option<&'a TextRunNode> {
    match &node.node_type {
        RenderNodeType::TextRun(run) if run.text.starts_with(text) => Some(run),
        _ => node
            .children
            .iter()
            .find_map(|child| find_text_run(child, text)),
    }
}

#[test]
fn top_aligned_cell_text_uses_source_ascent_and_preserves_the_neighbor() {
    let input =
        include_bytes!("../../samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx");
    let mut core = DocumentCore::from_bytes(input).expect("원본 HWPX");
    core.set_dpi(96.0);
    let page = core.build_page_render_tree(33).expect("과제 목록 34쪽");

    for title in [
        "치유농업 콘텐츠 효과평가",
        "농장동물(토끼, 닭)을 이용한 동물교감",
    ] {
        let run = find_text_run(&page.root, title).expect("위쪽 정렬된 제목");
        assert!(run.cell_context.is_some() && run.style.bold);
        let source_ascent_em = 2229.0 / 2048.0;
        assert!((run.baseline / run.style.font_size - source_ascent_em).abs() < 1e-6);
    }
    let neighbor = find_text_run(&page.root, "치유농업 표준프로그램 운영 기준설정")
        .expect("저장 기준선이 850인 인접 줄");
    assert!((neighbor.baseline / neighbor.style.font_size - 0.85).abs() < 1e-6);
}
