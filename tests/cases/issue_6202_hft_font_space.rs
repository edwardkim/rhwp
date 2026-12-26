//! 검사 유형 관계형·고정형. 같은 줄의 글자 시작점 차이를 인쇄본의 공백 폭과 마침표 전진값에 대조한다.
//! 주석 갱신 2026-12-26T23:28:34+09:00.
//! 직전 파일 변경 2026-12-26T19:20:32+09:00 (`525025bf70e11dea8e56ce5425d04d2297a2d745`).
//! 2026-12-26 측정. 96 DPI, PDFium, 색상 경계 보정 전 2px 이웃 raw 실루엣 일치율.
//! 원본 `samples/issue6202/156483689-turmeric-industry-standardization.hwp`.
//! 독립 인쇄본 `pdf/docs1264/turmeric_industry_standardization-2020.pdf`.
//! 8쪽 Native 99.96% / fresh WASM 99.97%.
//! 전체 8쪽 최저 Native 98.41%(1쪽) / fresh WASM 98.40%(1쪽).
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/tur/native/silhouette.tsv`.
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/tur/wasm/silhouette.tsv`.
//!
//! 한양신명조 HFT의 글꼴 공백과 같은 줄에서 따로 지정한 반각 공백을 비교한다.
//! 한컴 2020 Print의 8쪽 15pt 본문에서 자간 0과 -1%를 함께 검사한다.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn runs<'a>(node: &'a RenderNode, out: &mut Vec<(&'a str, f64, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.cell_context.is_none() {
            out.push((&run.text, node.bbox.x, node.bbox.width));
        }
    }
    for child in &node.children {
        runs(child, out);
    }
}

#[test]
fn hft_font_space_preserves_the_marker_and_final_period_advances() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/issue6202/156483689-turmeric-industry-standardization.hwp"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let page = core.build_page_render_tree(7).unwrap();
    let mut lines = Vec::new();
    runs(&page.root, &mut lines);

    // 같은 문단의 첫 공백은 글꼴 폭, 기호 뒤 공백은 일반 반각이다.
    let lead = lines
        .windows(3)
        .find(|w| w[0].0 == " ○" && w[1].0 == " " && w[2].0.starts_with("동의보감"))
        .expect("공백 서식이 다른 문단");
    let em = 20.0;
    let font_space = lead[1].1 - lead[0].1 - em;
    let ordinary_space = lead[2].1 - lead[1].1;
    assert!(
        (font_space - 7.2).abs() < 0.16,
        "기호 앞 글꼴 공백 {font_space}"
    );
    assert!(
        (ordinary_space - 0.5 * em).abs() < 0.16,
        "기호 뒤 반각 공백 {ordinary_space}"
    );

    // 음수 자간 줄의 공백 전진이 여덟 번 누적된 다음 마침표가 놓인다.
    let tail = lines
        .windows(2)
        .find(|w| w[0].0.starts_with("속이 익을") && w[1].0 == ".")
        .expect("문단 마지막 글줄");
    let period_advance = tail[1].1 - tail[0].1;
    assert!(
        (period_advance - (622.08 - 109.76)).abs() < 0.25,
        "공백 누적 후 마침표까지의 폭 {period_advance}"
    );
}
