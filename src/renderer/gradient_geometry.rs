//! 도형과 같은 물리 좌표계에서 채우기의 원형 축을 계산한다.

/// 원형 채우기는 중심에서 가장 먼 상자 모서리까지를 반지름으로 사용한다.
/// 독립 Print의 정사각형·가로/세로 직사각형·이동한 중심도 같은 물리 원을
/// 사용한다. 축별 정규화나 긴 축 절반은 모서리까지의 색상 띠를 잘라 낸다.
pub(crate) fn radial_circle(
    bbox: (f64, f64, f64, f64),
    center_x: i16,
    center_y: i16,
) -> Option<(f64, f64, f64)> {
    let (x, y, width, height) = bbox;
    if ![x, y, width, height].into_iter().all(f64::is_finite) || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let local_x = width * f64::from(center_x) / 100.0;
    let local_y = height * f64::from(center_y) / 100.0;
    let dx = local_x.abs().max((width - local_x).abs());
    let dy = local_y.abs().max((height - local_y).abs());
    let geometry = (x + local_x, y + local_y, dx.hypot(dy));
    [geometry.0, geometry.1, geometry.2]
        .into_iter()
        .all(f64::is_finite)
        .then_some(geometry)
}

/// The independent Hancom Print covers a two-color, 50-band ramp at angle 0.
/// The IR contains expanded stops, so match the equivalent ramp rather than
/// guessing the source stop count from its length alone.
pub(crate) fn conical_center(
    gradient: &super::GradientFillInfo,
    (x, y, w, h): (f64, f64, f64, f64),
) -> Option<(f64, f64)> {
    const BANDS: usize = 50;
    if gradient.gradient_type != 3
        || gradient.angle != 0
        || !(0..=100).contains(&gradient.center_x)
        || !(0..=100).contains(&gradient.center_y)
        || gradient.colors.len() != BANDS * 2
        || gradient.positions.len() != BANDS * 2
        || ![x, y, w, h].iter().all(|v| v.is_finite())
        || w <= 0.0
        || h <= 0.0
    {
        return None;
    }
    let first = gradient.colors[0];
    let last = *gradient.colors.last()?;
    for (i, (colors, positions)) in gradient
        .colors
        .chunks_exact(2)
        .zip(gradient.positions.chunks_exact(2))
        .enumerate()
    {
        let color = super::lerp_color(first, last, i as f64 / (BANDS - 1) as f64);
        if colors != [color, color]
            || positions != [i as f64 / BANDS as f64, (i + 1) as f64 / BANDS as f64]
        {
            return None;
        }
    }
    Some((
        x + w * f64::from(gradient.center_x) / 100.0,
        y + h * f64::from(gradient.center_y) / 100.0,
    ))
}

/// A full turn reaches the last color at 180°, then retraces the same bands.
pub(crate) fn mirrored_sweep_stops(gradient: &super::GradientFillInfo) -> (Vec<u32>, Vec<f64>) {
    let stops = gradient
        .colors
        .iter()
        .copied()
        .zip(gradient.positions.iter().copied());
    stops
        .clone()
        .map(|(c, t)| (c, t * 0.5))
        .chain(stops.rev().map(|(c, t)| (c, 1.0 - t * 0.5)))
        .unzip()
}
