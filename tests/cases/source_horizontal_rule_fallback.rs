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
