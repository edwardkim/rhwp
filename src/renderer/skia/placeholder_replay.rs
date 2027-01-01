//! 대체 표시의 공통 도형 하나를 주어진 paint로 그린다.
use skia_safe::{Canvas, Paint, PathBuilder, Point, Rect};

use crate::renderer::placeholder_appearance::PlaceholderShape;

fn point([x, y]: [f64; 2]) -> Point {
    Point::new(x as f32, y as f32)
}

pub(super) fn draw_placeholder_shape(canvas: &Canvas, shape: &PlaceholderShape, paint: &Paint) {
    match shape {
        PlaceholderShape::Rect(b) => canvas.draw_rect(
            Rect::from_xywh(b.x as f32, b.y as f32, b.width as f32, b.height as f32),
            paint,
        ),
        PlaceholderShape::Polyline(points) => {
            let points: Vec<Point> = points.iter().copied().map(point).collect();
            let mut path = PathBuilder::new();
            path.add_polygon(&points, false);
            canvas.draw_path(&path.detach(), paint)
        }
        PlaceholderShape::Circle { center, radius } => {
            canvas.draw_circle(point(*center), *radius as f32, paint)
        }
        PlaceholderShape::Line(from, to) => canvas.draw_line(point(*from), point(*to), paint),
    };
}
