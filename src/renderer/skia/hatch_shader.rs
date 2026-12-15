//! 확대 화면에서 한 주기의 선을 장치 배율에 맞춰 재생한다.

use super::renderer::colorref_to_skia;
use crate::{model::style::HatchStyle, renderer::PatternFillInfo};
use skia_safe::{
    paint, FilterMode, Matrix, Paint, PathBuilder, PictureRecorder, Rect, Shader, TileMode,
};

const SIDE: f32 = 8.0;

pub(super) fn screen_hatch_shader(pattern: &PatternFillInfo) -> Option<Shader> {
    let hatch = HatchStyle::from_pattern_type(pattern.pattern_type)?;
    let size = pattern.tile_size as f32;
    let dot = size / SIDE;
    if !size.is_finite() || dot <= 0.0 || !dot.recip().is_finite() {
        return None;
    }
    // Picture::to_shader unwraps the native result, which rejects singular matrices.
    let matrix = Matrix::scale((dot, dot));
    matrix.invert()?;

    let tile = Rect::from_wh(SIDE, SIDE);
    let mut recorder = PictureRecorder::new();
    let canvas = recorder.begin_recording(tile, false);
    canvas.clear(colorref_to_skia(pattern.background_color, 1.0));

    // The first dot of the raster pattern is centred on the page origin.
    // Here each tile owns half of a stroke along either edge.
    let mut lines = PathBuilder::new();
    let (lo, hi) = (-1.0, SIDE + 1.0);
    for edge in [0.0, SIDE] {
        if matches!(hatch, HatchStyle::Horizontal | HatchStyle::Cross) {
            lines.move_to((lo, edge)).line_to((hi, edge));
        }
        if matches!(hatch, HatchStyle::Vertical | HatchStyle::Cross) {
            lines.move_to((edge, lo)).line_to((edge, hi));
        }
    }
    // The neighbouring diagonals enter the two opposite corners. Extend
    // each segment beyond the tile so its end caps cannot interrupt a seam.
    for offset in [-SIDE, 0.0, SIDE] {
        if matches!(hatch, HatchStyle::Falling | HatchStyle::DiagonalCross) {
            lines.move_to((lo, lo + offset)).line_to((hi, hi + offset));
        }
        if matches!(hatch, HatchStyle::Rising | HatchStyle::DiagonalCross) {
            lines.move_to((lo, hi + offset)).line_to((hi, lo + offset));
        }
    }

    let mut ink = Paint::default();
    ink.set_anti_alias(true)
        .set_style(paint::Style::Stroke)
        .set_stroke_width(1.0)
        .set_color(colorref_to_skia(pattern.pattern_color, 1.0));
    canvas.draw_path(&lines.detach(), &ink);
    // Shape opacity is applied once by the caller, including at crossings.
    let picture = recorder.finish_recording_as_picture(None)?;
    Some(picture.to_shader(
        (TileMode::Repeat, TileMode::Repeat),
        FilterMode::Linear,
        &matrix,
        &tile,
    ))
}
