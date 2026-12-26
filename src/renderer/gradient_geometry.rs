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

const CONICAL_RAMP_BANDS: usize = 50;

/// Independent Hancom Print covers a two-color, 50-band ramp at 0° and 90°.
/// The IR contains expanded stops, so match the equivalent ramp rather than
/// guessing the source stop count from its length alone.
pub(crate) fn conical_center(
    gradient: &super::GradientFillInfo,
    (x, y, w, h): (f64, f64, f64, f64),
) -> Option<(f64, f64)> {
    if gradient.gradient_type != 3
        || !matches!(gradient.angle, 0 | 90)
        || !(0..=100).contains(&gradient.center_x)
        || !(0..=100).contains(&gradient.center_y)
        || gradient.colors.len() != CONICAL_RAMP_BANDS * 2
        || gradient.positions.len() != CONICAL_RAMP_BANDS * 2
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
        let color = super::lerp_color(first, last, i as f64 / (CONICAL_RAMP_BANDS - 1) as f64);
        if colors != [color, color]
            || positions
                != [
                    i as f64 / CONICAL_RAMP_BANDS as f64,
                    (i + 1) as f64 / CONICAL_RAMP_BANDS as f64,
                ]
        {
            return None;
        }
    }
    Some((
        x + w * f64::from(gradient.center_x) / 100.0,
        y + h * f64::from(gradient.center_y) / 100.0,
    ))
}

/// The ramp reaches the last color after a half turn, then retraces the same bands.
/// Only call for a ramp accepted by `conical_center`.
pub(crate) fn mirrored_sweep_stops(gradient: &super::GradientFillInfo) -> (Vec<u32>, Vec<f64>) {
    let stops = gradient
        .colors
        .iter()
        .copied()
        .zip(gradient.positions.iter().copied());
    let (mut colors, positions): (Vec<_>, Vec<_>) = stops
        .clone()
        .map(|(c, t)| (c, t * 0.5))
        .chain(stops.rev().map(|(c, t)| (c, 1.0 - t * 0.5)))
        .unzip();
    if gradient.angle == 90 {
        // Hancom's 90° starts at the top, a counterclockwise quarter turn.
        // Move 25 of the 100 bands (two colors per band). Keep the positions,
        // including equal offsets at hard edges, and the shader's full turn.
        colors.rotate_left(CONICAL_RAMP_BANDS);
    }
    (colors, positions)
}

pub(crate) fn square_corners(cx: f64, cy: f64, radius: f64, cos: f64, sin: f64) -> [(f64, f64); 4] {
    [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(u, v)| {
        (
            cx + radius * (u * cos - v * sin),
            cy + radius * (u * sin + v * cos),
        )
    })
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) struct SquareGradientBand {
    pub(crate) color: u32,
    pub(crate) corners: [(f32, f32); 4],
}

/// Direct PDF records bounded, opaque square ramps as nested vector fills.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn square_gradient_bands(
    gradient: &super::GradientFillInfo,
    bounds: super::render_tree::BoundingBox,
) -> Option<impl DoubleEndedIterator<Item = SquareGradientBand> + '_> {
    const MAX_BANDS: usize = 100;
    if gradient.gradient_type != 4
        || !(0..=100).contains(&gradient.center_x)
        || !(0..=100).contains(&gradient.center_y)
        || !(4..=2 * MAX_BANDS).contains(&gradient.colors.len())
        || !gradient.colors.len().is_multiple_of(2)
        || gradient.colors.len() != gradient.positions.len()
        || gradient.positions.last() != Some(&1.0)
    {
        return None;
    }
    let mut previous_end = 0.0;
    for (colors, stops) in gradient
        .colors
        .chunks_exact(2)
        .zip(gradient.positions.chunks_exact(2))
    {
        if colors[0] != colors[1]
            || stops[0] != previous_end
            || !(stops[0] < stops[1] && stops[1] <= 1.0)
        {
            return None;
        }
        previous_end = stops[1];
    }

    let replay_bounds = skia_safe::Rect::from_xywh(
        bounds.x as f32,
        bounds.y as f32,
        bounds.width as f32,
        bounds.height as f32,
    );
    if !replay_bounds.is_finite() || replay_bounds.is_empty() {
        return None;
    }
    let (cx, cy, radius, cos, sin) =
        super::square_gradient_geometry(gradient, bounds.x, bounds.y, bounds.width, bounds.height);
    let bands = gradient
        .colors
        .chunks_exact(2)
        .zip(gradient.positions.chunks_exact(2))
        .map(move |(colors, stops)| {
            let r = radius * stops[1];
            SquareGradientBand {
                color: colors[0],
                corners: square_corners(cx, cy, r, cos, sin).map(|(x, y)| (x as f32, y as f32)),
            }
        });

    let left_of_edge = |(ax, ay), (bx, by), (x, y)| (bx - ax) * (y - ay) > (by - ay) * (x - ax);
    let mut previous = [(f64::from(cx as f32), f64::from(cy as f32)); 4];
    for band in bands.clone() {
        if band
            .corners
            .iter()
            .any(|(x, y)| !x.is_finite() || !y.is_finite())
        {
            return None;
        }
        let corners = band.corners.map(|(x, y)| (f64::from(x), f64::from(y)));
        let [a, b, c, d] = corners;
        // Narrow bands must remain convex and fully enclose the prior band
        // after conversion to Skia's f32 geometry.
        if [(a, b, c), (b, c, d), (c, d, a), (d, a, b)]
            .into_iter()
            .any(|(start, end, next)| {
                !left_of_edge(start, end, next)
                    || previous
                        .iter()
                        .any(|&point| !left_of_edge(start, end, point))
            })
        {
            return None;
        }
        previous = corners;
    }
    Some(bands)
}
