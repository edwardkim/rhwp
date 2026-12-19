//! 관계형·고정형 검사. 원문 기호의 검색 문자와 장평별 전진폭 및 4쪽의 원형 화살표 3개.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T08:07:25+09:00 (bef3a435d524b12246943c23eac73ae6a90eb0cc).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `nas-apiary-recovery-2025.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 4쪽 Native 99.82657% / fresh WASM 99.93922%.
//! 전 5쪽 최저 Native 99.14971% / fresh WASM 99.33449%.
//! 당시 근거 `bef3a435d52:mydocs/pr/assets/institution-087/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/nas-apiary-recovery-2025/`.
//! 시각 수치는 원본의 결과다. 장평별 윤곽과 검색 문자는 별도 합성 문자열로도 검사한다.
//! 관계형 검사. 원문 기호의 개수와 검색용 문자, 별도 기호 프로그램의 전진폭을 대조한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::{
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        svg::SvgRenderer,
        Renderer, TextStyle,
    },
    DocumentCore,
};

#[test]
fn apiary_table_paints_one_searchable_arrow_per_source_marker() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/nas-apiary-recovery-2025.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    // 원문 4쪽 벌통 관리 표의 세 항목은 모두 Wingdings 0xDC로 시작한다.
    let svg = core.render_page_svg_native(3).unwrap();
    assert_eq!(
        svg.matches("fill-opacity=\"0\">⮊</text>").count(),
        3,
        "원형 화살표 누락 또는 중복"
    );
}

#[test]
fn wingdings_advance_scales_with_width_without_claiming_literal_unicode() {
    for ratio in [1.0, 0.75] {
        let style = TextStyle {
            font_family: "함초롬돋움".into(),
            font_size: 16.0,
            ratio,
            bold: true,
            ..Default::default()
        };
        // 독립 한컴 인쇄에서 원 안 화살표와 Wingdings 굵은 고리는 폭이 같다.
        let width = |text| EmbeddedTextMeasurer.compute_char_positions(text, &style)[1];
        assert_eq!(width("\u{f0dc}"), width("\u{f0a1}"));
        assert!((width("\u{f0dc}") - style.font_size * ratio * 1825.0 / 2048.0).abs() < 0.06);

        let mut svg = SvgRenderer::new();
        svg.draw_text_positioned("\u{f0dc}⮊Ü\u{f0dc}", 0.0, 20.0, &style, None);
        let paths: Vec<_> = svg
            .output()
            .lines()
            .filter(|s| s.contains("<path "))
            .collect();
        assert_eq!(paths.len(), 2);
        assert!(
            paths.iter().all(|s| s.contains(" A") && s.contains(" L")),
            "원호와 화살촉"
        );
        assert_eq!(
            svg.output().matches("fill-opacity=\"0\">⮊</text>").count(),
            2
        );
    }
}
