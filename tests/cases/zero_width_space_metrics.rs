//! 시험지 옛한글 원문에 남은 U+200B의 조판 경계와 편집 경계.
use rhwp::model::paragraph::Paragraph;
use rhwp::renderer::{
    composer::expand_pua_display_text,
    layout::{EmbeddedTextMeasurer, TextMeasurer},
    TextStyle,
};
use rhwp::DocumentCore;

#[test]
fn zero_width_spaces_keep_positions_without_advancing_hangul() {
    let style = TextStyle {
        font_family: "HY신명조".into(),
        font_size: 46.0 / 3.0,
        ratio: 0.95,
        extra_char_spacing: 0.5,
        ..TextStyle::default()
    };
    let measurer = EmbeddedTextMeasurer;
    for glyph in ["가", "\u{E1C2}"] {
        let plain = expand_pua_display_text(&format!("{glyph}나"));
        let padded = expand_pua_display_text(&format!("{glyph}\u{200B}\u{200B}나"));
        let plain_positions = measurer.compute_char_positions(&plain, &style);
        let padded_positions = measurer.compute_char_positions(&padded, &style);
        let glyph_end = plain_positions.len() - 2;
        assert_eq!(padded_positions.len(), plain_positions.len() + 2);
        assert_eq!(
            padded_positions[..=glyph_end],
            plain_positions[..=glyph_end]
        );
        assert_eq!(
            padded_positions[glyph_end..=glyph_end + 2],
            [plain_positions[glyph_end]; 3]
        );
        assert_eq!(padded_positions.last(), plain_positions.last());
        assert_eq!(
            measurer.estimate_text_width(&padded, &style),
            measurer.estimate_text_width(&plain, &style)
        );
    }
}

#[test]
fn reflow_preserves_the_break_at_a_plain_space_after_zero_width_spaces() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut template = core.document().clone();
    template.doc_info.char_shapes[0].base_size = 1_200;
    template.sections[0].paragraphs = vec![Paragraph::new_empty()];
    // At 96 dpi, the body fits one 16 px glyph and a space.
    let paper = &mut template.sections[0].section_def.page_def;
    paper.width = 4_025;
    paper.margin_left = 1_000;
    paper.margin_right = 1_000;

    for (text, second_start) in [("가 나", 2), ("가\u{200B}\u{200B} 나", 4)] {
        core.set_document(template.clone());
        core.insert_text_native(0, 0, 0, text).unwrap();
        let before = &core.document().sections[0].paragraphs[0];
        let offsets = before.char_offsets.clone();
        let count = before.char_count;

        core.reflow_body_paragraph_range_native(0, 0..1).unwrap();

        let paragraph = &core.document().sections[0].paragraphs[0];
        let starts: Vec<_> = paragraph
            .line_segs
            .iter()
            .map(|row| row.text_start)
            .collect();
        assert_eq!(starts, [0, second_start], "{text:?}");
        assert_eq!(paragraph.text, text);
        assert_eq!(paragraph.char_offsets, offsets);
        assert_eq!(paragraph.char_count, count);
    }
}
