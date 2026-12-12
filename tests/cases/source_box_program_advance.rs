//! 구미시 공공근로 신청서 2쪽의 U+F02EA는 원 프로그램이 공급된 경우에만
//! 해당 글리프의 전진을 사용한다. 일반 Unicode 빈 네모의 전진과 구별한다.
use rhwp::{
    renderer::{
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        native_pua_fonts::NativePuaFonts,
        style_resolver::resolve_styles,
        TextStyle,
    },
    DocumentCore,
};

const SOURCE: &str = "\u{F02EA}";

#[test]
fn source_box_requests_a_program_but_literal_square_does_not() {
    for (text, requested) in [(SOURCE, true), ("□", false)] {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, text).unwrap();
        assert_eq!(
            !core.native_pua_font_requests().is_empty(),
            requested,
            "{text}"
        );
    }
}

#[test]
fn source_box_uses_the_supplied_hmtx_at_both_source_spacings() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/institution-rendering/gumi-public-work-form-2026.hwpx"
    ))
    .unwrap();
    let info = &core.document().doc_info;
    let styles = resolve_styles(info, 96.0);

    // 저장소에 있는 Plane 15 지원 TTF를 사용한다. HCR Dotum과 전진이 달라
    // 특정 글꼴의 폭을 상수로 적용하는 경우도 검출할 수 있다.
    let bytes = include_bytes!("../fixtures/fonts/last-resort/LastResortHE-Regular.ttf");
    let face = ttf_parser::Face::parse(bytes, 0).unwrap();
    let glyph = face.glyph_index('\u{F02EA}').unwrap();
    let em = f64::from(face.glyph_hor_advance(glyph).unwrap()) / f64::from(face.units_per_em());
    let family = "Last Resort High-Efficiency";
    let mut fonts = NativePuaFonts::default();
    assert!(fonts.register(family, false, false, bytes, 0).unwrap());
    let metrics = fonts.get(family, false, false).unwrap();
    assert_eq!(metrics.advance_em('\u{F02EA}'), Some(em));
    assert_eq!(metrics.advance_em('□'), None);

    let advance =
        |style: &TextStyle, text: &str| EmbeddedTextMeasurer.compute_char_positions(text, style)[1];
    for spacing in [0, -4] {
        let (_, resolved) = info
            .char_shapes
            .iter()
            .zip(&styles.char_styles)
            .find(|(shape, _)| {
                shape.base_size == 900
                    && !shape.bold
                    && shape.ratios[0] == 100
                    && shape.spacings[0] == spacing
                    && info.font_faces[0][usize::from(shape.font_ids[0])].name == "맑은 고딕"
            })
            .expect("공공근로 신청서의 9pt 빈 네모 서식");
        let mut style = TextStyle {
            font_family: family.into(),
            metric_font_family: Some("맑은 고딕".into()),
            source_font_is_ttf: resolved.source_ttf_for_lang(0),
            font_size: resolved.font_size,
            letter_spacing: resolved.letter_spacing,
            ratio: resolved.ratio,
            ..Default::default()
        };
        let fallback = advance(&style, SOURCE);
        let literal = advance(&style, "□");
        style.native_pua_metrics = Some(metrics.clone());
        let provided = advance(&style, SOURCE);
        let expected = em * (style.font_size + style.letter_spacing);
        // 한컴 인쇄 장치에서 전진과 자간은 각각 한 눈금 단위로 반올림된다.
        assert!(
            (provided - expected).abs() <= 96.0 / 1800.0,
            "자간 {spacing}%"
        );
        assert_ne!(provided, fallback);
        assert_eq!(advance(&style, "□"), literal);
    }
}
