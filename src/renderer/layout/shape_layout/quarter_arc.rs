//! 타원의 두 축 끝을 잇는 호를 아핀 변환에 닫힌 ¼타원 곡선으로 만든다.

use super::connector_quarter_ellipse;
use crate::model::shape::ArcShape;
use crate::model::Point;
use crate::renderer::PathCommand;

fn from_center(arc: &ArcShape, axis: &Point) -> (f64, f64) {
    (
        f64::from(axis.x) - f64::from(arc.center.x),
        f64::from(axis.y) - f64::from(arc.center.y),
    )
}

/// 중심에서 두 축 끝까지의 벡터가 원본 좌표축에 놓여 호가 ¼타원인지.
pub(super) fn spans_quarter(arc: &ArcShape) -> bool {
    let (ax, ay) = from_center(arc, &arc.axis1);
    let (bx, by) = from_center(arc, &arc.axis2);
    (ay == 0.0 && bx == 0.0 && ax != 0.0 && by != 0.0)
        || (ax == 0.0 && by == 0.0 && ay != 0.0 && bx != 0.0)
}

/// ¼타원 호의 경로.
///
/// 회전·기울임·대칭이 합성된 행렬에서는 외접 상자만으로 호가 지나는 사분면을 알 수 없다.
/// 접선이 만나는 모서리와 양 끝점을 그대로 변환하면 곡선도 정확히 변환된다.
pub(super) fn commands(
    arc: &ArcShape,
    mut place: impl FnMut(f64, f64) -> (f64, f64),
) -> Vec<PathCommand> {
    let (first, second) = (from_center(arc, &arc.axis1), from_center(arc, &arc.axis2));
    let mut at =
        |dx: f64, dy: f64| place(f64::from(arc.center.x) + dx, f64::from(arc.center.y) + dy);
    let start = at(first.0, first.1);
    let corner = at(first.0 + second.0, first.1 + second.1);
    let end = at(second.0, second.1);
    let mut path = vec![
        PathCommand::MoveTo(start.0, start.1),
        connector_quarter_ellipse(start, corner, end),
    ];
    match arc.arc_type {
        1 => {
            let center = at(0.0, 0.0);
            path.push(PathCommand::LineTo(center.0, center.1));
            path.push(PathCommand::ClosePath);
        }
        2 => path.push(PathCommand::ClosePath),
        _ => {}
    }
    path
}
