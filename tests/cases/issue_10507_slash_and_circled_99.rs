//! 교원능력평가 설문지 38쪽의 HCI Poppy 굵은 슬래시와 원 99.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::parser::tags::{hancom_symbol_to_plane15, plane15_to_hancom_symbol};
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::TextStyle;

#[test]
fn legacy_circled_digit_matches_hancom_2020_resave() {
    assert_eq!(hancom_symbol_to_plane15(0xA291), Some(0xF0291));
    assert_eq!(plane15_to_hancom_symbol(0xF0291), Some(0xA291));
}

#[test]
fn bold_poppy_slash_preserves_original_print_advance() {
    let style = TextStyle {
        font_family: "Gulim".into(),
        font_size: 1000.0 * 96.0 / 7200.0,
        ratio: 0.9,
        bold: true,
        source_font_is_hft: true,
        source_latin_slot_differs: true,
        original_glyph_metric_family: Some("HCI Poppy".to_owned().into()),
        ..Default::default()
    };
    let positions = EmbeddedTextMeasurer.compute_char_positions("/", &style);
    let expected = style.font_size * 0.605 * 0.9;
    assert!((positions[1] - expected).abs() < 0.05);
    let mut protected_style = style.clone();
    protected_style.source_latin_slot_differs = false;
    // 기존 #8160 단일 원본 프로그램의 실제 표시 대체 글꼴.
    protected_style.font_family = "Palatino Linotype".into();
    let single = EmbeddedTextMeasurer.compute_char_positions("/", &protected_style);
    let original = style.font_size * (151.0 / 512.0) * 0.9;
    assert!((single[1] - original).abs() < 0.05);
    protected_style.source_latin_slot_differs = true;
    protected_style.font_family = "Gulim".into();
    protected_style.hangul2024_layout = true;
    let modern = EmbeddedTextMeasurer.compute_char_positions("/", &protected_style);
    assert!((modern[1] - expected).abs() > 0.05);
    protected_style.hangul2024_layout = false;
    protected_style.source_hwp3_hft_bold = true;
    let hwp3 = EmbeddedTextMeasurer.compute_char_positions("/", &protected_style);
    assert!((hwp3[1] - expected).abs() > 0.05);
    protected_style.source_hwp3_hft_bold = false;
    protected_style.font_family = "HCI Poppy".into();
    protected_style.source_font_is_hft = false;
    protected_style.source_font_is_ttf = true;
    let supplied = EmbeddedTextMeasurer.compute_char_positions("/", &protected_style);
    assert!((supplied[1] - expected).abs() > 0.05);
}
