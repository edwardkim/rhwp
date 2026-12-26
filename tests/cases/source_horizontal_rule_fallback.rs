//! 검사 유형 관계형. 두 괘선의 전진 폭을 글자 크기와 원본 글꼴의 hmtx 값에서 계산한 폭에 대조한다.
//! 주석 갱신 2026-12-26T23:28:34+09:00.
//! 직전 파일 변경 2026-12-26T19:20:32+09:00 (`525025bf70e11dea8e56ce5425d04d2297a2d745`).
//! `tests/fixtures/fonts/last-resort/LastResortHE-Regular.ttf`로 U+F080F의 대체·직접 공급을 나눠 검사한다.
//! 측정 API만 호출하므로 실문서 페이지의 시각 일치율은 해당하지 않는다.
//! 근거 `mydocs/tech/hancom_pua_symbols.md` 및 `mydocs/pr/assets/integration_10838_10875_20261226/analysis.md`.
//!
//! 한컴 괘선의 인쇄 전진을 임의 대체 글꼴과 명시적인 원본 프로그램에서 구별한다.
use rhwp::renderer::{
    layout::{EmbeddedTextMeasurer, TextMeasurer},
    native_pua_fonts::NativePuaFonts,
    TextStyle,
};

#[test]
fn horizontal_rule_distinguishes_fallback_and_declared_glyph() {
    // 공개 테스트 글꼴은 원 PUA를 포함하지만 해당 글자의 폭이 반각이 아니다.
    let bytes = include_bytes!("../fixtures/fonts/last-resort/LastResortHE-Regular.ttf");
    let family = "Last Resort High-Efficiency";
    let mut fonts = NativePuaFonts::default();
    fonts.register(family, false, false, bytes, 0).unwrap();
    let metrics = fonts.get(family, false, false).unwrap();
    let ch = '\u{F080F}';
    let em = metrics.advance_em(ch).unwrap();
    assert!((em - 0.5).abs() > 0.01);
    let mut style = TextStyle {
        font_family: "missing-primary".into(),
        font_size: 16.0,
        source_font_is_ttf: true,
        ..Default::default()
    };
    let advance = |s: &TextStyle, text: &str| {
        *EmbeddedTextMeasurer
            .compute_char_positions(text, s)
            .last()
            .unwrap()
    };
    let original = "\u{F080F}\u{F080F}";
    let expected = advance(&style, original);
    let literal = advance(&style, "──");
    assert!((expected - style.font_size).abs() < 1e-8);
    style.native_pua_metrics = Some(metrics);
    assert_eq!(advance(&style, original), expected);
    assert_eq!(advance(&style, "──"), literal);
    // 원본 글꼴에 실제로 그 글자가 있으면 직접 제공한 hmtx를 사용한다.
    fonts
        .register_otf_for_source(family, false, false, true, bytes, 0)
        .unwrap();
    style.font_family = family.into();
    style.native_otf_metrics = Some(
        fonts
            .get_otf_for_source(family, false, false, true)
            .unwrap(),
    );
    assert!((advance(&style, original) - 2.0 * em * style.font_size).abs() <= 2.0 * 96.0 / 1800.0);
}
