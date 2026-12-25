//! 관계형 — 표 칸 안 오른쪽 정렬 끝 줄은 말미 전각 공백을 빼고 가시 글자의 끝을 맞춘다.
//! 주석 갱신: 2026-12-25 16:44 KST (UTC+09:00).
//! 측정일 2026-12-25, `scripts/visual_sweep.py --silhouette-only`의 색상 경계 보정 전 2px 실루엣 일치율, 96 DPI.
//! 18쪽 Native 99.98% / fresh WASM 99.96%, 28쪽 Native 99.90% / fresh WASM 99.89%.
//! 전체 32쪽(기준 PDF와 같음) 최저 Native 97.34% / fresh WASM 97.21%, 둘 다 1쪽(제목 글꼴 차이).
//! 근거: `mydocs/pr/assets/right-aligned-ideographic-tail/README.md`.
//!
//! 입력: 공개 보도자료(고용노동부 「2022년 상반기 직종별사업체노동력조사 결과」)
//! `samples/issue9213/labor-survey-2022h1-caption-ladder.hwpx`.
//! 기준: 한컴 2024 Print PDF `pdf/issue9213/labor-survey-2022h1-caption-ladder-2024.pdf`.
//! 18쪽과 28쪽 통계표의 빈 값은 오른쪽 정렬 문단 `-　`(하이픈 + U+3000)이다. 한컴은 하이픈을
//! 칸 오른쪽에 맞추고 전각 공백은 그 밖에 둔다. 전각 공백까지 줄 폭으로 재면 하이픈이
//! 18쪽에서 10.3pt, 28쪽에서 7.5pt 왼쪽으로 밀린다.
//! 가운데 정렬의 같은 규칙은 `issue_9833_report_table_host_frames.rs`가 보호한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/issue9213/labor-survey-2022h1-caption-ladder.hwpx";
const IDEOGRAPHIC_SPACE: char = '\u{3000}';

/// 하이픈과 전각 공백만 있는 줄의 (하이픈 왼쪽에서 줄 오른쪽까지의 거리, 글자 크기).
fn dash_lines(node: &RenderNode, out: &mut Vec<(f64, f64)>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let runs: Vec<_> = node
            .children
            .iter()
            .filter_map(|child| match &child.node_type {
                RenderNodeType::TextRun(run) => Some((child, run)),
                _ => None,
            })
            .collect();
        let text: String = runs.iter().map(|(_, run)| run.text.as_str()).collect();
        if text == format!("-{IDEOGRAPHIC_SPACE}") {
            let (child, run) = runs[0];
            let line_right = node.bbox.x + node.bbox.width;
            out.push((line_right - child.bbox.x, run.style.font_size));
        }
    }
    for child in &node.children {
        dash_lines(child, out);
    }
}

#[test]
fn right_aligned_cell_line_ends_at_its_last_visible_glyph() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("시험 문서")).expect("열기");
    for page in [18, 28] {
        let tree = core.build_page_render_tree(page - 1).expect("쪽 조판");
        let mut lines = Vec::new();
        dash_lines(&tree.root, &mut lines);
        assert!(lines.len() >= 5, "{page}쪽 하이픈 칸 {}개", lines.len());
        // 하이픈은 1em보다 좁다. 전각 공백이 줄 폭에 남으면 거리가 1em을 넘는다.
        for (distance, em) in lines {
            assert!(
                distance > 0.0 && distance < em,
                "{page}쪽: 하이픈에서 줄 오른쪽까지 {distance:.2}px, 글자 크기 {em:.2}px"
            );
        }
    }
}
