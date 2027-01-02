//! GDI 호 계열(Arc·Chord·Pie)의 윤곽.

use core::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ArcKind {
    Arc,
    Chord,
    Pie,
}

/// 두 방사점은 타원 위의 점이 아니라 중심에서 본 방향이고, 호는 첫 방향에서 둘째 방향까지
/// 반시계로 돈다(MS-EMF 2.3.5.2·2.3.5.15의 기본 호 방향). 두 방향이 같으면 타원 전체다.
pub(super) fn outline(
    (cx, cy): (f64, f64),
    (rx, ry): (f64, f64),
    from: (f64, f64),
    to: (f64, f64),
    kind: ArcKind,
) -> String {
    let angle = |(x, y): (f64, f64)| ((y - cy) / ry).atan2((x - cx) / rx);
    let on_ellipse =
        |angle: f64| format!("{:.2} {:.2}", cx + rx * angle.cos(), cy + ry * angle.sin());
    let (start, end) = (angle(from), angle(to));
    let close = if kind == ArcKind::Arc { "" } else { " Z" };
    // 장치의 y축은 아래로 자라므로 화면의 반시계 방향은 각이 줄어드는 쪽이다.
    let sweep = (start - end).rem_euclid(TAU);
    if sweep < 1e-9 {
        let opposite = on_ellipse(start + PI);
        let start = on_ellipse(start);
        return format!("M {start} A {rx} {ry} 0 1 0 {opposite} A {rx} {ry} 0 1 0 {start}{close}");
    }
    let large = u8::from(sweep > PI);
    let (start, end) = (on_ellipse(start), on_ellipse(end));
    let lead = if kind == ArcKind::Pie {
        format!("M {cx} {cy} L {start}")
    } else {
        format!("M {start}")
    };
    format!("{lead} A {rx} {ry} 0 {large} 0 {end}{close}")
}
