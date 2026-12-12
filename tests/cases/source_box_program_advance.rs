//! 관계형 검사. 신청서의 두 자간에서 원문 기호와 일반 네모의 글꼴 요청 및 전진폭 비교.
//! 주석 갱신 2026-12-13T04:28:46+09:00. 직전 파일 커밋 2026-12-12T18:15:03+09:00 (dac5489ad861925629b51ec07931196c9747a8f5).
//! 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `gumi-public-work-form-2026.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 2쪽 Native 99.92765% / fresh WASM 99.55266%.
//! 전 3쪽 최저 Native 99.42516% / fresh WASM 98.94027%.
//! 근거 `mydocs/pr/assets/institution-088/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/gumi-public-work-form-2026/`.
//! 시각 수치는 신청서의 결과다. 원문 기호의 폭은 별도로 공급한 Last Resort TTF와 대조한다.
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
