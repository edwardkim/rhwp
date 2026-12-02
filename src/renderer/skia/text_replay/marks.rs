//! 편집 화면의 공백·탭·문단 끝 표시를 본문 출력과 별도로 그린다.
use super::super::font_lookup::{
    legacy_typeface_for_style, match_supplied_family, match_system_family_style,
    resolve_typeface_for_character, select_typeface_for_character, text_typeface_candidates,
    TypefaceCandidate,
};
use super::SkiaTextReplay;
use crate::renderer::{render_tree::BoundingBox, TextStyle};
use skia_safe::{font, Color, Font, FontMgr, FontStyle, Paint, Typeface};
use std::sync::OnceLock;

pub(super) fn draw(
    replay: &SkiaTextReplay<'_>,
    text: &str,
    bbox: BoundingBox,
    style: &TextStyle,
    baseline: f64,
    rotation: f64,
    is_marker: bool,
    is_para_end: bool,
    is_line_break_end: bool,
    layout_positions: Option<&[f64]>,
) {
    let canvas = replay.canvas;
    let output_options = replay.output_options;
    if !output_options.show_paragraph_marks && !output_options.show_control_codes {
        return;
    }
    let font_size = style.effective_font_size() as f32;
    let make_mark_font = |size: f32| {
        let mut font = match_system_family_style(
            replay.font_mgr,
            replay.system_families,
            "DejaVu Sans",
            FontStyle::normal(),
        )
        .or_else(|| legacy_typeface_for_style(replay.font_mgr, FontStyle::normal()))
        .or_else(|| {
            ["RHWP Public Batang", "Noto Sans KR"]
                .into_iter()
                .find_map(|family| {
                    match_supplied_family(replay.custom_typefaces, family, FontStyle::normal())
                        .or_else(|| {
                            match_supplied_family(
                                replay.bundled_typefaces,
                                family,
                                FontStyle::normal(),
                            )
                        })
                })
        })
        .map(|tf| {
            Font::new(
                super::super::pdf_fonts::for_output(replay.pdf_fonts, replay.font_mgr, tf),
                size,
            )
        })
        .unwrap_or_else(|| {
            let mut font = Font::default();
            font.set_size(size);
            font
        });
        font.set_edging(font::Edging::AntiAlias);
        font
    };
    let font = make_mark_font(font_size * 0.5);
    let mut mark_paint = Paint::default();
    mark_paint.set_anti_alias(true);
    mark_paint.set_color(Color::from_argb(255, 0, 102, 255));
    let y = if baseline > 0.0 {
        bbox.y + baseline
    } else {
        bbox.y + bbox.height
    };
    let effective_rotation = rotation;
    if effective_rotation != 0.0 {
        canvas.save();
        canvas.rotate(
            effective_rotation as f32,
            Some(
                (
                    (bbox.x + bbox.width / 2.0) as f32,
                    (bbox.y + bbox.height / 2.0) as f32,
                )
                    .into(),
            ),
        );
    }
    if !text.is_empty() && !is_marker {
        let char_positions =
            crate::renderer::replay_positions_or_compute(text, style, layout_positions);
        let visual = crate::renderer::text_direction::VisualTextPositions::for_style(
            text,
            &char_positions,
            style,
        );
        let origin = |index: usize| {
            visual
                .as_ref()
                .and_then(|p| p.span_origin(index, index + 1))
                .unwrap_or_else(|| char_positions.get(index).copied().unwrap_or(0.0))
        };
        for (index, ch) in text.chars().enumerate() {
            if ch == ' ' {
                let x = bbox.x + origin(index);
                let next_x = if index + 1 < char_positions.len() {
                    x + char_positions[index + 1] - char_positions[index]
                } else {
                    bbox.x + bbox.width
                };
                let mark_x = ((x + next_x) / 2.0) as f32 - font_size * 0.125;
                canvas.draw_str("\u{2228}", (mark_x, y as f32), &font, &mark_paint);
            } else if ch == '\t' {
                let mark_x = bbox.x as f32 + origin(index) as f32;
                canvas.draw_str("\u{2192}", (mark_x, y as f32), &font, &mark_paint);
            }
        }
    }
    if is_para_end || is_line_break_end {
        let end_font = make_mark_font(font_size);
        let mark = if is_line_break_end {
            "\u{2193}"
        } else {
            "\u{21B5}"
        };
        let mark_x = if text.is_empty() {
            bbox.x as f32
        } else {
            (bbox.x + bbox.width) as f32
        };
        let end_font = if is_line_break_end {
            end_font
        } else {
            paragraph_mark_font(replay, style, end_font)
        };
        canvas.draw_str(mark, (mark_x, y as f32), &end_font, &mark_paint);
    }
    if effective_rotation != 0.0 {
        canvas.restore();
    }
}

fn paragraph_mark_font(replay: &SkiaTextReplay<'_>, style: &TextStyle, mut font: Font) -> Font {
    const MARK: char = '↵';
    let primary = TypefaceCandidate::primary(font.typeface(), "mark");
    if select_typeface_for_character(std::slice::from_ref(&primary), MARK).is_some() {
        return font;
    }
    let normal = FontStyle::normal();
    let (_, candidates) = text_typeface_candidates(
        replay.font_mgr,
        replay.system_families,
        replay.custom_typefaces,
        replay.bundled_typefaces,
        &crate::renderer::native_font_family_for_style(style),
        normal,
    );
    let fallback = resolve_typeface_for_character(&candidates, MARK, replay.font_mgr, normal)
        .map(|candidate| candidate.typeface.clone())
        .or_else(|| {
            // The native editor can run with only a supplied Korean font. Keep a real
            // Unicode glyph for both raster and PDF output in that case.
            static PACKAGED: OnceLock<Option<Typeface>> = OnceLock::new();
            PACKAGED
                .get_or_init(|| {
                    FontMgr::default().new_from_bytes(
                        include_bytes!(
                            "../../../../assets/native-skia/RHWPParagraphMark-Regular.ttf"
                        ),
                        None,
                    )
                })
                .clone()
        });
    if let Some(face) = fallback {
        font.set_typeface(super::super::pdf_fonts::for_output(
            replay.pdf_fonts,
            replay.font_mgr,
            face,
        ));
    }
    font
}
