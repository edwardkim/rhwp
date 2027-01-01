//! 일반 글자·양각·음각·그림자 모두 같은 원본 기호 윤곽을 소비한다.

use crate::renderer::implicit_symbol::InkShape;
use crate::renderer::TextStyle;
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule};

pub(super) fn paint(
    ctx: &CanvasRenderingContext2d,
    sources: Option<&[char]>,
    index: usize,
    style: &TextStyle,
    x: f64,
    y: f64,
    stroke: bool,
) -> bool {
    let Some((shape, cx, cy, rx, ry)) =
        crate::renderer::implicit_symbol::ink(sources, index, style)
    else {
        return false;
    };
    let (cx, cy) = (x + cx, y + cy);
    let ellipse = |rx: f64, ry: f64| {
        ctx.move_to(cx + rx, cy);
        let _ = ctx.ellipse(cx, cy, rx, ry, 0.0, 0.0, std::f64::consts::TAU);
    };
    let rect = |rx: f64, ry: f64| ctx.rect(cx - rx, cy - ry, 2.0 * rx, 2.0 * ry);
    ctx.begin_path();
    let rule = match shape {
        InkShape::Ellipse => {
            ellipse(rx, ry);
            CanvasWindingRule::Nonzero
        }
        InkShape::Rectangle => {
            rect(rx, ry);
            CanvasWindingRule::Nonzero
        }
        InkShape::CircledRightArrow => {
            let (angle, points) =
                crate::renderer::implicit_symbol::circled_right_arrow(cx, cy, rx, ry);
            let _ = ctx.ellipse(cx, cy, rx, ry, 0.0, -angle, angle);
            for (x, y) in points {
                ctx.line_to(x, y);
            }
            ctx.close_path();
            CanvasWindingRule::Nonzero
        }
        InkShape::Diamond => {
            let [left, top, right, bottom] =
                crate::renderer::implicit_symbol::diamond_vertices(cx, cy, rx, ry);
            ctx.move_to(left.0, left.1);
            ctx.line_to(top.0, top.1);
            ctx.line_to(right.0, right.1);
            ctx.line_to(bottom.0, bottom.1);
            ctx.close_path();
            CanvasWindingRule::Nonzero
        }
        InkShape::Ring { inner } => {
            ellipse(rx, ry);
            ellipse(rx * inner, ry * inner);
            CanvasWindingRule::Evenodd
        }
        InkShape::Frame { inner, .. } => {
            rect(rx, ry);
            rect(rx * inner, ry * inner);
            CanvasWindingRule::Evenodd
        }
        InkShape::ShadowedFrame { shadow_above } => {
            let (outer, hole) = crate::renderer::implicit_symbol::shadowed_frame_vertices(
                cx,
                cy,
                rx,
                ry,
                shadow_above,
            );
            for polygon in [&outer[..], &hole[..]] {
                ctx.move_to(polygon[0].0, polygon[0].1);
                for &(px, py) in &polygon[1..] {
                    ctx.line_to(px, py);
                }
                ctx.close_path();
            }
            CanvasWindingRule::Evenodd
        }
    };
    ctx.fill_with_canvas_winding_rule(rule);
    if stroke {
        ctx.stroke();
    }
    true
}
