//! Bounded Native fills using the shared upstream gradient geometry.

use std::cell::RefCell;

use super::diagnostics::ReplayDiagnostics;
use super::renderer::colorref_to_skia;
use crate::renderer::{render_tree::BoundingBox, GradientFillInfo, PatternFillInfo, ShapeStyle};
use skia_safe::{paint, surfaces, FilterMode, MipmapMode, Paint, Rect, SamplingOptions, TileMode};

pub(super) struct ShapeFill<'a> {
    pub antialias: bool,
    pub direct_pdf: bool,
    pub vector_hatches: bool,
    pub diagnostics: &'a RefCell<ReplayDiagnostics>,
}

impl ShapeFill<'_> {
    pub fn paint(
        &self,
        bounds: &BoundingBox,
        style: &ShapeStyle,
        gradient: Option<&GradientFillInfo>,
    ) -> Option<Paint> {
        if let Some(gradient) = gradient {
            // gradient_paint owns the common size, stop and finite-geometry checks.
            if let Some(mut paint) =
                super::fill::gradient_paint(gradient, bounds, style.opacity, self.direct_pdf)
            {
                paint.set_anti_alias(self.antialias);
                return Some(paint);
            }
            let mut diagnostics = self.diagnostics.borrow_mut();
            let count = &mut diagnostics.output.gradient_fallbacks;
            *count = count.saturating_add(1);
        }
        let mut paint = Paint::default();
        paint.set_anti_alias(self.antialias);
        let hatch_shader = if self.vector_hatches {
            super::hatch_shader::screen_hatch_shader
        } else {
            make_pattern_shader
        };
        if let Some(shader) = style.pattern.as_ref().and_then(hatch_shader) {
            paint.set_alpha_f(style.opacity.clamp(0.0, 1.0) as f32);
            paint.set_shader(shader);
        } else {
            // Retain the current renderer's deterministic malformed/single-stop
            // fallback rather than removing a previously visible shape.
            let color = gradient
                .and_then(|gradient| gradient.colors.first().copied())
                .or(style.pattern.map(|pattern| pattern.background_color))
                .or(style.fill_color)?;
            paint.set_color(colorref_to_skia(color, style.opacity as f32));
        }
        Some(paint)
    }
}

/// 무늬 한 주기를 이루는 픽셀 타일의 한 변. 100dpi 8-dot 무늬다.
const PATTERN_TILE_DOTS: i32 = 8;

/// Area of a tile pixel covered by a one-dot stroke at 45°. In pixel space the
/// diagonal band is bounded by x ± y = k ± 1/√2. Neighboring pixels each
/// contain a triangle of area 1/4. The center misses two small corner triangles.
fn pattern_coverage(hatch: crate::model::style::HatchStyle, x: i32, y: i32) -> f32 {
    use crate::model::style::HatchStyle;
    let phase = |offset: i32| {
        let phase = offset.rem_euclid(PATTERN_TILE_DOTS);
        phase.min(PATTERN_TILE_DOTS - phase)
    };
    let diagonal = |distance| match distance {
        0 => std::f32::consts::SQRT_2 - 0.5,
        1 => 0.25,
        _ => 0.0,
    };
    match hatch {
        HatchStyle::Horizontal => f32::from(u8::from(y == 0)),
        HatchStyle::Vertical => f32::from(u8::from(x == 0)),
        HatchStyle::Cross => f32::from(u8::from(x == 0 || y == 0)),
        HatchStyle::Falling => diagonal(phase(x - y)),
        HatchStyle::Rising => diagonal(phase(x + y)),
        HatchStyle::DiagonalCross => match (phase(x - y), phase(x + y)) {
            (0, 0) => 1.0,
            // Two neighboring triangles share an area of (1/√2 − 1/2)².
            (1, 1) => std::f32::consts::FRAC_1_SQRT_2 - 0.25,
            (fall, rise) => diagonal(fall.min(rise)),
        },
    }
}

fn make_pattern_shader(pattern: &PatternFillInfo) -> Option<skia_safe::Shader> {
    let hatch = crate::model::style::HatchStyle::from_pattern_type(pattern.pattern_type);
    let mut surface = surfaces::raster_n32_premul((PATTERN_TILE_DOTS, PATTERN_TILE_DOTS))?;
    let canvas = surface.canvas();

    let mut background = Paint::default();
    background.set_anti_alias(false);
    background.set_style(paint::Style::Fill);
    background.set_color(colorref_to_skia(pattern.background_color, 1.0));
    let side = PATTERN_TILE_DOTS as f32;
    canvas.draw_rect(Rect::from_xywh(0.0, 0.0, side, side), &background);

    let mut foreground = Paint::default();
    foreground.set_anti_alias(false);
    foreground.set_color(colorref_to_skia(pattern.pattern_color, 1.0));
    if let Some(hatch) = hatch {
        for y in 0..PATTERN_TILE_DOTS {
            for x in 0..PATTERN_TILE_DOTS {
                let coverage = pattern_coverage(hatch, x, y);
                if coverage > 0.0 {
                    foreground.set_alpha_f(coverage);
                    canvas.draw_rect(Rect::from_xywh(x as f32, y as f32, 1.0, 1.0), &foreground);
                }
            }
        }
    }

    // 레이아웃이 정한 한 주기(576HU)를 쪽 원점에 고정해 반복한다. SVG·웹 캔버스와 같다.
    let scale = if pattern.tile_size.is_finite() && pattern.tile_size > 0.0 {
        (pattern.tile_size / PATTERN_TILE_DOTS as f64) as f32
    } else {
        1.0
    };
    let matrix = skia_safe::Matrix::new_all(
        scale,
        0.0,
        -scale / 2.0,
        0.0,
        scale,
        -scale / 2.0,
        0.0,
        0.0,
        1.0,
    );
    surface.image_snapshot().to_shader(
        Some((TileMode::Repeat, TileMode::Repeat)),
        SamplingOptions::new(FilterMode::Linear, MipmapMode::None),
        Some(&matrix),
    )
}
