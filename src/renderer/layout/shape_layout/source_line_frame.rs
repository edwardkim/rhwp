//! 저장 아핀의 단일 축과 공통 물리 상자가 이미 정한 직선 방향.

use crate::model::shape::{LineShape, ShapeObject, TextWrap};

/// 글자 기준 머리말·꼬리말 선의 저장 점과 물리 상자가 같은 원점을 갖는다.
/// 한/글 변환본과 Print에서 확인한 문단 원점의 선으로 투영한다.
pub(super) fn hwp3_running_rule(shape: &ShapeObject) -> Option<ShapeObject> {
    let ShapeObject::Line(line) = shape else {
        return None;
    };
    let common = &line.common;
    let top = crate::renderer::float_placement::signed_hwpunit(common.vertical_offset);
    let left = crate::renderer::float_placement::signed_hwpunit(common.horizontal_offset);
    let left_point = line.start.x.min(line.end.x);
    let width = line.start.x.abs_diff(line.end.x);
    // 선의 상자 폭·높이는 끝점/굵기 바깥을 원본 단위 하나까지 감싼다.
    if !common.treat_as_char
        || common.affect_line_spacing
        || top <= 0
        || left_point != left
        || line.start.y != top
        || line.end.y != top
        || width == 0
        || common.width.abs_diff(width) > 4
        || line.drawing.border_line.width <= 0
        || common
            .height
            .abs_diff(line.drawing.border_line.width as u32)
            > 4
    {
        return None;
    }
    let mut line = line.clone();
    line.common.treat_as_char = false;
    line.common.text_wrap = TextWrap::BehindText;
    line.start.x = line.start.x.checked_sub(left)?;
    line.end.x = line.end.x.checked_sub(left)?;
    line.start.y = 0;
    line.end.y = 0;
    Some(ShapeObject::Line(line))
}

/// 축을 접은 원본 행렬의 실제 선이 저장 물리 상자와 일치하는데,
/// 회전 메타데이터를 다시 적용하면 다른 축의 상자가 되는 경우다.
/// 일반 회전·대각선·행렬 없는 입력은 이 계약으로 인증하지 않는다.
pub(super) fn owns_axis_rotation(line: &LineShape) -> bool {
    let sa = &line.drawing.shape_attr;
    if sa.raw_rendering.is_empty()
        || sa.rotation_angle == 0
        || line.common.width >= 0x8000_0000
        || line.common.height >= 0x8000_0000
        || (line.common.width == 0 && line.common.height == 0)
        || ![
            sa.render_sx,
            sa.render_b,
            sa.render_tx,
            sa.render_c,
            sa.render_sy,
            sa.render_ty,
        ]
        .iter()
        .all(|value| value.is_finite())
    {
        return false;
    }
    // 단순히 작은 폭인 선을 고르지 않는다. 원본 행렬이 출력 축 하나를
    // 정확히 접었다는 계약이 있어야 메타데이터와 실제 점의 소유를 구별한다.
    let x_collapsed = sa.render_sx == 0.0 && sa.render_b == 0.0;
    let y_collapsed = sa.render_c == 0.0 && sa.render_sy == 0.0;
    if !(x_collapsed || y_collapsed) {
        return false;
    }
    let dx = f64::from(line.end.x) - f64::from(line.start.x);
    let dy = f64::from(line.end.y) - f64::from(line.start.y);
    let width = (sa.render_sx * dx + sa.render_b * dy).abs();
    let height = (sa.render_c * dx + sa.render_sy * dy).abs();
    // 선의 0축은 공통 상자에서 1~4HU로 보존되기도 한다. 접힌 축만 4HU까지,
    // 나머지 축은 한 단위만 허용하며 화면 픽셀 허용치로 판정하지 않는다.
    let tolerance = |collapsed: bool| if collapsed { 4.0 } else { 1.0 };
    let closes = |w: f64, h: f64| {
        (w - f64::from(line.common.width)).abs() <= tolerance(x_collapsed)
            && (h - f64::from(line.common.height)).abs() <= tolerance(y_collapsed)
    };
    let angle = f64::from(sa.rotation_angle).to_radians();
    let (sin, cos) = angle.sin_cos();
    width.is_finite()
        && height.is_finite()
        && closes(width, height)
        && !closes(
            cos.abs() * width + sin.abs() * height,
            sin.abs() * width + cos.abs() * height,
        )
}
