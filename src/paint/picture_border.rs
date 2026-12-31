//! 실제 그림 프레임에서 폭 0의 Print 채움 띠를 만든다.

use super::PaintOp;
use crate::renderer::render_tree::{BoundingBox, RectangleNode};
use crate::renderer::{alpha_to_opacity, StrokeDash};

pub(super) fn cosmetic_ring(image: BoundingBox, rect: &RectangleNode) -> Option<Vec<PaintOp>> {
    if rect.picture_border_width_hu != Some(0)
        || rect.print_picture_pen.is_some()
        || rect.style.stroke_dash != StrokeDash::Explicit([0.0; 6])
    {
        return None;
    }
    let pixel = rect.style.stroke_width;
    if ![image.x, image.y].into_iter().all(f64::is_finite)
        || ![image.width, image.height, pixel]
            .into_iter()
            .all(|extent| extent.is_finite() && extent > 0.0)
    {
        return None;
    }
    let (left, top) = (image.x, image.y);
    let (right, bottom) = (left + image.width, top + image.height);
    // 한컴의 채움 다각형은 오른쪽과 아래로 장치 한 픽셀을 더 차지한다. 안쪽은 비워 그림 내용과
    // 투명도를 보존한다. 네 띠는 겹치지 않는 사각형으로 낸다: 한 경로로 묶으면 Skia 가 변의
    // 세로 좌표를 1/4 픽셀로 맞춰 96 DPI 에서 0.16px 인 가로 띠가 사라지거나 두꺼워진다.
    let mut bands = vec![
        BoundingBox::new(left, top, image.width + pixel, pixel),
        BoundingBox::new(left, bottom, image.width + pixel, pixel),
    ];
    let inner = image.height - pixel;
    if inner > 0.0 {
        bands.push(BoundingBox::new(left, top + pixel, pixel, inner));
        bands.push(BoundingBox::new(right, top + pixel, pixel, inner));
    }
    let mut style = rect.style.clone();
    style.fill_color = Some(style.stroke_color.take()?);
    style.opacity *= alpha_to_opacity(style.stroke_alpha);
    let mut band = RectangleNode::new(0.0, style, None);
    band.picture_border = true;
    Some(
        bands
            .into_iter()
            .map(|bounds| PaintOp::rectangle(bounds, band.clone()))
            .collect(),
    )
}
