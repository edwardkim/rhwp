//! 관계형 — [#9756] 양쪽 정렬 문단의 넘치는 탭 줄도 공백·글자 압축으로 단 오른쪽 끝 안에
//! 놓이고, 넘치지 않는 줄은 반각 공백을 그대로 쓴다. 줄 오른쪽 끝과 단 오른쪽 끝, 공백 전진과
//! 글자 크기의 관계를 검사한다.
//! 주석 갱신: 2026-12-07 16:28 KST(+0900) (새 파일)
//!
//! 입력: `samples/issue9756/tab_line_overflow_compress.hwp` — 공개 문서 「제21대 대통령선거
//! 경선후보자 및 그 후원회의 정치자금 회계실무 [별지서식]」(HWP 5.1.0.1, 한/글 2018 저장)의
//! `rhwp extract-pages --from 55 --to 55` 발췌본. 저장 레코드는 그대로다. 맨 아래 「주」
//! 문단 셋(문단 9~11, 양쪽 정렬, KoPub돋움체 Light 10pt)은 「주⇥1. …」·「⇥2. …」처럼 탭으로
//! 시작하고, 저장 줄 나눔은 KoPub 폭으로 정해져 있다.
//!
//! 기준: `pdf/issue9756/tab_line_overflow_compress-2020.pdf` — 위 입력의 한/글 2020(11.0.0.9172)
//! Hancom PDF Print, 1쪽. 출력 환경에는 KoPub 이 없어 한컴바탕(HBATANG.TTF)으로 그리므로 탭 줄이
//! 넘치고, 한/글은 그 줄을 오른쪽 여백(530.1pt)에서 끝낸다. 넘치지 않는 문단 끝 줄의 공백은
//! 5.04pt(반각)다. 검사는 같은 글꼴 환경(KoPub·대체 선언 글꼴 → Haansoft Batang, 원본 폭 보존
//! 안 함)을 세션에 지정한다.
//!
//! 측정: 2026-12-07, `scripts/visual_sweep.py --silhouette-only --font-environment`(같은 환경, 색상 경계
//! 보정 전 2px 이웃 raw 실루엣, 96 DPI), 글꼴 `~/Library/Fonts`. 전체 1쪽(한/글 2020 Print 1쪽과 같음).
//! - Native(head `30f3a81b85`): 100.00% / fresh WASM(같은 head): 100.00% — 전쪽 최저 두 경로 모두 100.00%
//! - 수정 전 Native(base `eada9623a7`): 94.40%(넘친 「주」 탭 줄이 오른쪽 여백 밖)
//!
//! 증거: `mydocs/pr/assets/issue_9756/{native,wasm,base-native}/tab_line_overflow_compress_silhouette.tsv`
//! 와 같은 폴더의 review·overlay PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const FIXTURE: &str = "samples/issue9756/tab_line_overflow_compress.hwp";
const TOLERANCE_PX: f64 = 0.5;
/// 기준 PDF 출력 환경: 원 글꼴이 없어 한컴바탕으로 그리고 대체 글꼴 자체 폭으로 배치한다.
const HANCOM_PRINT_ENVIRONMENT: &str = r#"{
  "id": "hancom2020-print-without-kopub",
  "preserveSourceMetrics": false,
  "substitutions": {
    "KoPub돋움체 Bold": "Haansoft Batang",
    "KoPub돋움체 Light": "Haansoft Batang",
    "KoPub돋움체 Medium": "Haansoft Batang",
    "KoPub바탕체 Light": "Haansoft Batang",
    "KoPub바탕체 Bold": "Haansoft Batang",
    "여기어때 잘난체 고딕": "Haansoft Batang",
    "페이퍼로지 7 Bold": "Haansoft Batang",
    "페이퍼로지 3 Light": "Haansoft Batang",
    "배찌체": "Haansoft Batang",
    "-윤고딕120": "Haansoft Batang",
    "-윤고딕120-90%": "Haansoft Batang",
    "-윤고딕320": "Haansoft Batang"
  }
}"#;

fn page() -> RenderNode {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    let mut core = DocumentCore::from_bytes(&bytes).expect("fixture 를 연다");
    core.set_font_environment(Some(
        FontEnvironment::from_json(HANCOM_PRINT_ENVIRONMENT).expect("글꼴 환경"),
    ))
    .expect("글꼴 환경 적용");
    core.build_page_render_tree(0).expect("1쪽").root
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn column(root: &RenderNode) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Column(_)))
        .expect("단")
        .bbox
}

/// 「주」 문단(9~11)의 글줄과 그 글자 런.
fn note_lines(root: &RenderNode) -> Vec<(String, Vec<(BoundingBox, TextRunNode)>)> {
    nodes(root)
        .into_iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
        .filter_map(|line| {
            let runs: Vec<_> = line
                .children
                .iter()
                .filter_map(|child| match &child.node_type {
                    RenderNodeType::TextRun(run) if matches!(run.para_index, Some(9..=11)) => {
                        Some((child.bbox, run.clone()))
                    }
                    _ => None,
                })
                .collect();
            (!runs.is_empty()).then(|| {
                (
                    runs.iter().map(|(_, run)| run.text.as_str()).collect(),
                    runs,
                )
            })
        })
        .collect()
}

#[test]
fn overflowing_tab_lines_end_inside_column() {
    let root = page();
    let right = column(&root).x + column(&root).width;
    let lines = note_lines(&root);
    assert!(lines.len() >= 5, "「주」 문단 셋의 글줄: {}", lines.len());
    let tab_lines: Vec<_> = lines
        .iter()
        .filter(|(text, _)| text.contains('\t'))
        .collect();
    assert_eq!(tab_lines.len(), 3, "탭으로 시작하는 줄 셋");
    for (text, runs) in &tab_lines {
        // 줄 끝 공백은 여백 밖에 매달리므로 마지막 보이는 글자의 끝을 잰다.
        let end = runs
            .iter()
            .filter_map(|(bbox, run)| {
                let visible = run.text.trim_end().chars().count();
                (visible > 0).then(|| {
                    let positions =
                        EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
                    bbox.x + positions[visible]
                })
            })
            .fold(f64::MIN, f64::max);
        assert!(
            end <= right + TOLERANCE_PX,
            "넘치는 탭 줄은 단 오른쪽 끝({right:.2}px) 안에서 끝난다: {end:.2}px 「{}」",
            text.chars().take(16).collect::<String>()
        );
    }
}

#[test]
fn fitting_last_line_keeps_half_width_space() {
    let root = page();
    let (_, runs) = note_lines(&root)
        .into_iter()
        .find(|(text, _)| text.starts_with("별도로 부여하여야"))
        .expect("문단 10 의 끝 줄");
    let (_, run) = &runs[0];
    let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
    // 「별 도 로 ␣ 부」: 공백은 네 번째 글자다.
    let space = positions[4] - positions[3];
    assert!(
        (space / run.style.font_size - 0.5).abs() <= 0.01,
        "넘치지 않는 줄의 공백은 반각 그대로다: {:.3}em",
        space / run.style.font_size
    );
}
