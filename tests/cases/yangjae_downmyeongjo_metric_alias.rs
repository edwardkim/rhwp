//! 서울남부 특별교육 운영계획서 4쪽의 두 주석은 같은 양재다운명조M에 자간만 다르다.
//! 원본과 영문 프로그램 이름으로 측정한 각 글자의 전진을 비교한다.
use rhwp::{
    renderer::{
        font_metrics_data::find_metric,
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        style_resolver::resolve_styles,
        TextStyle,
    },
    DocumentCore,
};

#[test]
fn yangjae_downmyeongjo_uses_the_program_widths_at_both_source_spacings() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/institution-rendering/seoul-south-special-program-form-2026.hwpx"
    ))
    .unwrap();
    let info = &core.document().doc_info;
    let styles = resolve_styles(info, 96.0);
    let program = "Yj DWMMOOGJO";
    let measure = |style: &TextStyle| EmbeddedTextMeasurer.compute_char_positions("※ 2행", style);
    let measure_spacing = |spacing| {
        let (shape, resolved) = info
            .char_shapes
            .iter()
            .zip(&styles.char_styles)
            .find(|(shape, _)| {
                info.font_faces[0][usize::from(shape.font_ids[0])].name == "양재다운명조M"
                    && shape.spacings[0] == spacing
            })
            .expect("운영계획서의 두 주석 서식");
        let family = &info.font_faces[0][usize::from(shape.font_ids[0])].name;
        assert_eq!(
            find_metric(family, false, false).unwrap().metric.name,
            program
        );
        let mut style = TextStyle {
            font_family: family.clone(),
            font_size: resolved.font_size,
            ratio: resolved.ratio,
            letter_spacing: resolved.letter_spacing,
            source_font_is_ttf: resolved.source_ttf_for_lang(0),
            ..Default::default()
        };
        let positions = measure(&style);
        style.font_family = program.into();
        assert_eq!(positions, measure(&style));
        let widths: Vec<_> = positions.windows(2).map(|p| p[1] - p[0]).collect();
        assert_eq!(widths.len(), 4);
        widths
    };

    let widths = measure_spacing(0);
    // ※는 전각, 빈칸은 반각이다. 숫자와 한글은 각자의 비례 폭을 쓴다.
    assert!((widths[0] - 2.0 * widths[1]).abs() < 1e-6);
    assert!(widths[1] < widths[2] && widths[2] < widths[0]);
    assert!(widths[3] > widths[0]);
    assert!(measure_spacing(-8).iter().zip(&widths).all(|(a, b)| a < b));
}
