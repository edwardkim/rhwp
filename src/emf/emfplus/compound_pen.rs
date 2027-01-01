//! 복합 선(겹선). 펜 폭을 나눈 띠마다 원래 꺾은선에서 떨어진 선 하나를 그린다.

use std::fmt::Write;

use super::stream::{f32_at, u32_at};

/// 띠 하나의 중심 거리와 폭. 둘 다 펜 폭에 대한 비율이고 거리 0은 펜 중심이다.
pub(super) struct Band {
    offset: f64,
    pub(super) width: f64,
}

/// [MS-EMFPLUS] EmfPlusCompoundLineData를 읽고 띠와 다음 위치를 준다. 어느 쪽이 0인지에
/// 기대지 않도록 중심에 대칭인 배열만 받는다.
pub(super) fn bands(data: &[u8], offset: usize) -> Option<(Vec<Band>, usize)> {
    let count = usize::try_from(u32_at(data, offset)?).ok()?;
    if count < 2 || count % 2 != 0 || count > 16 {
        return None;
    }
    let edges = (0..count)
        .map(|index| f32_at(data, offset + 4 + index * 4).map(f64::from))
        .collect::<Option<Vec<_>>>()?;
    let symmetric = edges
        .iter()
        .zip(edges.iter().rev())
        .all(|(low, high)| (low + high - 1.0).abs() < 1e-4);
    if !symmetric || edges[0] < 0.0 || edges.windows(2).any(|pair| pair[0] >= pair[1]) {
        return None;
    }
    let bands = edges
        .chunks_exact(2)
        .map(|edge| Band {
            offset: (edge[0] + edge[1]) / 2.0 - 0.5,
            width: edge[1] - edge[0],
        })
        .collect();
    Some((bands, offset + 4 + count * 4))
}

impl Band {
    /// 열린 꺾은선만 옮긴다. 곡선과 닫힌 도형은 옮긴 모양이 정해지지 않아 받지 않는다.
    pub(super) fn shift(&self, path: &str, pen_width: f64, miter: bool) -> Option<String> {
        let distance = self.offset * pen_width;
        let mut result = String::new();
        for line in path.split('M').skip(1) {
            let mut points = Vec::new();
            for point in line.split('L') {
                let mut numbers = point.split_whitespace().map(str::parse::<f64>);
                let (x, y) = (numbers.next()?.ok()?, numbers.next()?.ok()?);
                if numbers.next().is_some() || !x.is_finite() || !y.is_finite() {
                    return None;
                }
                if points.last() != Some(&(x, y)) {
                    points.push((x, y));
                }
            }
            for (index, (x, y)) in shifted(&points, distance, miter).into_iter().enumerate() {
                write!(result, " {}{x} {y}", if index == 0 { 'M' } else { 'L' }).ok()?;
            }
        }
        Some(result)
    }
}

fn shifted(points: &[(f64, f64)], distance: f64, miter: bool) -> Vec<(f64, f64)> {
    let normals: Vec<_> = points
        .windows(2)
        .map(|pair| {
            let (dx, dy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
            let length = dx.hypot(dy);
            (-dy / length, dx / length)
        })
        .collect();
    let mut result = Vec::with_capacity(points.len());
    for (index, &(x, y)) in points.iter().enumerate() {
        let before = index.checked_sub(1).and_then(|at| normals.get(at));
        let (before, after) = match (before, normals.get(index)) {
            (Some(&before), Some(&after)) => (before, after),
            (Some(&normal), None) | (None, Some(&normal)) => (normal, normal),
            (None, None) => return Vec::new(),
        };
        let dot = before.0 * after.0 + before.1 * after.1;
        let turn = before.0 * after.1 - before.1 * after.0;
        // 꺾인 바깥쪽은 펜의 이음 모양을 따르고, 안쪽은 옮긴 두 선이 만나는 점이다.
        // 거의 되돌아가는 꺾임은 만나는 점이 멀어 양쪽 끝을 그대로 잇는다.
        if dot > -0.9 && (miter || turn * distance >= 0.0) {
            let scale = distance / (1.0 + dot);
            result.push((
                x + (before.0 + after.0) * scale,
                y + (before.1 + after.1) * scale,
            ));
        } else {
            for normal in [before, after] {
                result.push((x + normal.0 * distance, y + normal.1 * distance));
            }
        }
    }
    result
}
