//! 수식 윗장식의 채우기 윤곽. 화살표는 한컴 Print의 잉크 프레임에 공개 MATH 화살촉을 배치한다.
//! 공개 Latin Modern Math 1.959의 arrowright.rt / arrowboth.lft / arrowboth.rt만 사용한다.
//! Copyright 2012--2014 B. Jackowski, P. Strzelczyk, P. Pianowski.
//! GUST Font License: assets/fonts/LatinModernMath-GUST-FONT-LICENSE.txt.
//! 원본 LatinModernMath-Regular.woff2 SHA-256:
//! 1177d9025d1e797c54b3c7676976365abd90f903423091de7f0f4e7a4b372162.
//! 사설 글꼴의 곡선·바이트는 포함하지 않는다. 독립 Print의 bbox·논리 크기만 대조한다.

use super::arrow_head_outline::{append_head, BOTH_RIGHT_HEAD, LEFT_HEAD, RIGHT_HEAD};
use super::layout::LayoutBox;
use super::symbols::DecoKind;
use super::GlyphOutlineCommand as Command;

/// 윗장식의 예약 높이와 본체 위치는 그대로 두고 잉크만 구성한다.
/// #10357의 96pt Print에서 소문자 이탤릭의 강세는 본체 중앙보다 오른쪽에
/// 있고, 반달표는 두 글자 전진폭보다 좁다. 좌표는 em과 실제 전진폭의 비율이다.
pub(super) fn diacritic(kind: DecoKind, body: &LayoutBox, fs: f64) -> Option<Vec<Command>> {
    if body.width <= 0.0 || fs <= 0.0 {
        return None;
    }
    let middle = body.x + body.width * 0.5;
    let lower_italic = super::hancom_glyphs::intrinsic_variable(body).is_some();
    // 가는 변수의 오른쪽 전진 경계를 넘지 않게 한다.
    let center = |offset: f64, half: f64| {
        if lower_italic {
            middle + (fs * offset).min(body.width * 0.5 - half)
        } else {
            middle
        }
    };
    let bottom = fs * if lower_italic { 0.28 } else { 0.22 };
    Some(match kind {
        DecoKind::Check => {
            let half = (body.width * 0.4).min(fs * 0.15625);
            let middle = center(1.0 / 16.0, half);
            let top = bottom - fs * 0.125;
            let thickness = fs * 0.025;
            vec![
                Command::Move((middle - half + thickness, top)),
                Command::Line((middle, bottom - 2.0 * thickness)),
                Command::Line((middle + half - thickness, top)),
                Command::Line((middle + half, top + thickness)),
                Command::Line((middle, bottom)),
                Command::Line((middle - half, top + thickness)),
                Command::Close,
            ]
        }
        DecoKind::Acute | DecoKind::Grave => {
            let half = (body.width * 0.35).min(fs * 0.09375);
            let middle = center(0.09, half);
            let dx = if kind == DecoKind::Acute { half } else { -half };
            let top = bottom - fs * 0.1875;
            vec![
                Command::Move((middle - dx, bottom - fs * 0.016)),
                Command::Line((middle + dx * 0.30, top + fs * 0.016)),
                Command::Cubic([
                    (middle + dx * 0.65, top - fs * 0.035),
                    (middle + dx * 1.35, top + fs * 0.035),
                    (middle + dx * 0.83, top + fs * 0.063),
                ]),
                Command::Line((middle - dx * 0.82, bottom)),
                Command::Close,
            ]
        }
        DecoKind::Arch => {
            let half = body.width * 0.345;
            let bottom = fs * 0.16;
            let top = -fs * 0.015;
            let thickness = fs * 0.03125;
            let left = middle - half;
            let right = middle + half;
            let left_control = middle - half * 0.5;
            let right_control = middle + half * 0.5;
            vec![
                Command::Move((left, bottom - thickness)),
                Command::Cubic([
                    (left_control, top),
                    (right_control, top),
                    (right, bottom - thickness),
                ]),
                Command::Line((right, bottom)),
                Command::Cubic([
                    (right_control, top + thickness),
                    (left_control, top + thickness),
                    (left, bottom),
                ]),
                Command::Close,
            ]
        }
        _ => return None,
    })
}

/// 크기·장평은 배치 단계에서 한 번 발행하며 backend는 이 채우기 윤곽만 소비한다.
pub(super) fn commands(
    kind: DecoKind,
    body: &LayoutBox,
    fs: f64,
    dpi: f64,
) -> Option<Vec<Command>> {
    if body.width <= 0.0 || !matches!(kind, DecoKind::Bar | DecoKind::Vec | DecoKind::Dyad) {
        return None;
    }
    // 독립 Print의 600dpi 글꼴 크기 격자. 출력 DPI가 바뀌어도 같은 물리 기하다.
    let em = (fs * 600.0 / dpi).round() * dpi / 600.0;
    let center = body.y - fs * if kind == DecoKind::Vec { 0.25 } else { 0.15 };
    // HYhwpEQ의 shaft bbox 높이는 UPM 1024에서 41이다.
    let thickness = em * 41.0 / 1024.0;
    let head_width = em * 400.0 / 1024.0;
    let head_height = em * 265.0 / 1024.0;
    let right_tip = body.x + body.width + em * 0.075;
    let left_tip = body.x - em * 0.10;
    // 공개 화살촉의 직선 stem 끝까지 shaft를 겹친다. 화살촉 bbox를 맞춘
    // 세로 배율은 stem도 가늘게 하므로 최소 connector까지만 겹치면
    // 접합 뒤에 더 가는 선이 남는다. 공통 shaft의 굵기를 이 끝까지 보존한다.
    let right_stem_end = if kind == DecoKind::Vec {
        408.0 / 507.0
    } else {
        400.0 / 499.0
    };
    let tip_to_stem = head_width * (1.0 - right_stem_end);
    let (start, end) = match kind {
        DecoKind::Bar => (body.x, body.x + body.width),
        DecoKind::Vec => (body.x - em * 0.025, right_tip - tip_to_stem),
        DecoKind::Dyad => (
            left_tip + head_width * 99.0 / 499.0,
            right_tip - tip_to_stem,
        ),
        _ => unreachable!(),
    };
    let mut result = vec![
        Command::Move((start, center - thickness / 2.0)),
        Command::Line((end, center - thickness / 2.0)),
        Command::Line((end, center + thickness / 2.0)),
        Command::Line((start, center + thickness / 2.0)),
        Command::Close,
    ];
    if kind == DecoKind::Vec || kind == DecoKind::Dyad {
        let (outline, width) = if kind == DecoKind::Vec {
            (RIGHT_HEAD, 507.0)
        } else {
            (BOTH_RIGHT_HEAD, 499.0)
        };
        append_head(
            &mut result,
            outline,
            width,
            right_tip - head_width,
            center,
            head_width,
            head_height,
        );
    }
    if kind == DecoKind::Dyad {
        append_head(
            &mut result,
            LEFT_HEAD,
            499.0,
            left_tip,
            center,
            head_width,
            head_height,
        );
    }
    Some(result)
}
