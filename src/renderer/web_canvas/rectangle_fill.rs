//! Canvas2D는 사각형 채움의 장치 경계를 별도로 추측하지 않는다.

use crate::renderer::render_tree::{BoundingBox, RectangleNode};
use web_sys::CanvasRenderingContext2d;

pub(super) fn bounds(
    context: &CanvasRenderingContext2d,
    bbox: BoundingBox,
    rectangle: &RectangleNode,
    print: bool,
) -> BoundingBox {
    if !print || !crate::paint::device_fill::eligible(rectangle) {
        return bbox;
    }
    context
        .get_transform()
        .ok()
        .and_then(|matrix| {
            crate::paint::device_fill::bounds(
                bbox,
                [
                    matrix.a(),
                    matrix.b(),
                    matrix.c(),
                    matrix.d(),
                    matrix.e(),
                    matrix.f(),
                ],
            )
        })
        .unwrap_or(bbox)
}

/// 가속 Canvas2D는 한 화소보다 가는 띠를 중심선 양옆으로 퍼뜨린다.
/// 인쇄용 그림 테두리의 축 정렬 채움만 장치 화소와 겹치는 면적대로 칠한다.
pub(super) fn paint_border_band(
    context: &CanvasRenderingContext2d,
    bbox: BoundingBox,
    rect: &RectangleNode,
) -> bool {
    let Some(color) = rect.style.fill_color else {
        return false;
    };
    if !rect.picture_border
        || rect.style.stroke_color.is_some()
        || rect.style.stroke_dash != crate::renderer::StrokeDash::Explicit([0.0; 6])
        || rect.gradient.is_some()
        || rect.style.shadow.is_some()
        || rect.style.pattern.is_some()
        || rect.corner_radius != 0.0
    {
        return false;
    }
    let Ok(m) = context.get_transform() else {
        return false;
    };
    if m.b() != 0.0 || m.c() != 0.0 || m.a() <= 0.0 || m.d() <= 0.0 {
        return false;
    }
    let x = m.a() * bbox.x + m.e();
    let y = m.d() * bbox.y + m.f();
    let right = x + m.a() * bbox.width;
    let bottom = y + m.d() * bbox.height;
    if ![x, y, right, bottom].into_iter().all(f64::is_finite)
        || right <= x
        || bottom <= y
        || (right - x).min(bottom - y) >= 1.0
    {
        return false;
    }

    // 한 축마다 양 끝의 부분 화소와 그 사이의 온전한 구간만 필요하다.
    fn spans(lo: f64, hi: f64) -> [(f64, f64, f64); 3] {
        let first = lo.floor();
        let last = hi.ceil() - 1.0;
        [
            (first, 1.0, hi.min(first + 1.0) - lo),
            (first + 1.0, last - first - 1.0, 1.0),
            (last, 1.0, if last > first { hi - last } else { 0.0 }),
        ]
    }
    context.save();
    if context.reset_transform().is_err() {
        context.restore();
        return false;
    }
    let alpha = context.global_alpha() * rect.style.opacity;
    context.set_fill_style_str(&super::color_to_css(color));
    for (px, w, ax) in spans(x, right) {
        for (py, h, ay) in spans(y, bottom) {
            if w > 0.0 && h > 0.0 && ax > 0.0 && ay > 0.0 {
                context.set_global_alpha(alpha * ax * ay);
                context.fill_rect(px, py, w, h);
            }
        }
    }
    context.restore();
    true
}
