//! 한컴 Print의 장식 잉크 프레임에 공개 MATH 화살촉을 배치한다.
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
