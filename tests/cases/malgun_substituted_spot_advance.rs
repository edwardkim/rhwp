//! 관계형·고정형 검사. 글머리표의 글자 크기 대비 전진폭 및 보통 6개와 굵게 4개.
//! 재검증 2026-12-28T12:10:42+09:00. 직전 파일 커밋 9a5a6092e8 (2026-12-23T15:58:06+00:00).
//! 통합본 2649a20412d에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! regional-bullets-source-host 1쪽 · Native 99.95836%, fresh WASM 99.96007%.
//! 글머리표와 본문 간격을 대조했다. 아래 참조 기호의 모양 차이는 남는다.
//! 원문 TSV와 비교 이미지:
//! https://github.com/seo-rii/rhwp/tree/bed32746ca11f13bb05b39e923869b5fcfd621c0/mydocs/pr/assets/issue_536/review-20261228/extra
//! 신축 대괄호 보정 뒤의 인쇄 대조는 #10962 본문에서 별도로 추적한다.
//!
//! 주석 갱신 2026-12-23T01:28:00+09:00. 직전 파일 커밋 2026-12-23T00:37:43+09:00 (601ef97cf9bf57c3ccb9e17e14af6a32b5152525).
//! 저장 줄과 새로 나눈 줄의 대조는 같은 글자 모양의 전진 비교이며 별도 시각 측정은 없다.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T09:03:20+09:00 (68e9ec43275f8d611ccb1562eac3f410e5abc5b0).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `regional-bullets-source-host.hwpx` (`moe-regional-education-brief-2026` 원본 8쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.34500% / fresh WASM 98.38371%.
//! 전 1쪽 최저 Native 99.34500% / fresh WASM 98.38371%.
//! 당시 근거 `68e9ec43275:mydocs/pr/assets/institution-086/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/regional-bullets-source-host/`.
//! 시각 수치는 발췌본의 결과다. HFT 전각 대조에는 합성 서식을 사용한다.
//! 관계형 검사. 표시 글꼴을 치환한 맑은 고딕의 ⦁와 원본 HFT 전각 처리를 구분한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::{
        font_environment::FontEnvironment,
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        render_tree::{RenderNode, RenderNodeType},
        TextStyle,
    },
    DocumentCore,
};
use serde_json::Value;

fn substituted_report() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/regional-bullets-source-host.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    core.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"spot-display-only","preserveSourceMetrics":true,"substitutions":{"맑은 고딕":"Pretendard-Regular"}}"#,
    ).unwrap())).unwrap();
    core
}

#[test]
fn substituted_malgun_spots_keep_the_suppliers_width_in_both_weights() {
    let core = substituted_report();
    let trace: Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(0, r#"{"maxCharacters":4096}"#)
            .unwrap(),
    )
    .unwrap();
    let mut counts = [0usize; 2];
    for record in trace["records"].as_array().unwrap() {
        if record["source"]["character"] != "⦁" {
            continue;
        }
        assert_eq!(record["document"]["face"], "맑은 고딕");
        let id = record["source"]["charShapeId"].as_u64().unwrap() as usize;
        let slot = record["document"]["languageSlot"].as_u64().unwrap() as usize;
        let shape = &core.document().doc_info.char_shapes[id];
        let em = f64::from(shape.base_size) * f64::from(shape.relative_sizes[slot]) / 100.0;
        let metric = &record["layoutMetric"];
        // 한컴 2020 Print의 HCRDotum과 HCRDotum-Bold는 모두 970/1000em이다.
        // 원문 자간이 다른 셀도 포함하므로 자간을 적용하기 전의 전진을 비교한다.
        assert_eq!(metric["widthSource"], "declaredGlyphFallbackMetric");
        let base = metric["baseAdvanceHwpunit"].as_f64().unwrap();
        assert!(
            (base - em * 0.97).abs() <= 1.0,
            "원본 크기 {em}HU, 전진 {base}HU"
        );
        counts[usize::from(shape.bold)] += 1;
    }
    assert_eq!(
        counts,
        [6, 4],
        "표의 보통·굵은 글머리표가 각각 한 번씩 출력돼야 한다"
    );
}

/// 편집으로 줄을 다시 나누면 굵은 맑은 고딕은 보통 굵기 표로 측정한다. 그 표에도 없는
/// 글머리표는 저장 줄과 같은 공급자의 전진을 유지해야 뒤 본문이 움직이지 않는다.
#[test]
fn regenerated_bold_lines_keep_the_stored_spot_advance() {
    let core = substituted_report();
    let tree = core.build_page_render_tree(0).unwrap();
    let width = |s: &TextStyle| EmbeddedTextMeasurer.compute_char_positions("⦁", s)[1];
    let mut stack: Vec<&RenderNode> = vec![&tree.root];
    let mut checked = 0;
    while let Some(node) = stack.pop() {
        stack.extend(node.children.iter());
        let RenderNodeType::TextRun(run) = &node.node_type else {
            continue;
        };
        if !run.style.bold || !run.text.contains('⦁') {
            continue;
        }
        let mut style = run.style.clone();
        style.regenerated_font_metrics = false;
        let stored = width(&style);
        style.regenerated_font_metrics = true;
        assert_eq!(width(&style), stored, "{}", run.text);
        checked += 1;
    }
    assert!(checked > 0, "굵은 맑은 고딕 글머리표");
}

#[test]
fn spot_does_not_override_the_legacy_fullwidth_contract() {
    let mut style = TextStyle {
        font_family: "Pretendard-Regular".into(),
        metric_font_family: Some("맑은 고딕".into()),
        font_size: 16.0,
        source_font_is_ttf: true,
        ..Default::default()
    };
    let width = |s: &TextStyle| EmbeddedTextMeasurer.compute_char_positions("⦁", s)[1];
    let ttf = width(&style);
    style.source_font_is_ttf = false;
    style.source_font_is_hft = true;
    let hft = width(&style);
    assert!((hft - style.font_size).abs() < 0.06);
    assert!((ttf / hft - 0.97).abs() < 0.004);
}
