//! 한컴 UNDERBRACE의 가로 중괄호를 공개 기본 도형으로 그린다. 사설 글꼴의 윤곽은 포함하지 않는다.
//!
//! 잉크 자리는 한컴 2020 Print(문서 #649 107·108쪽, 13pt 수식의 중괄호 다섯 개)에서 읽은 em
//! 비율이다. 한컴은 1em 폭의 왼쪽 끝·가운데·오른쪽 끝 조각 사이를 곧은 몸통으로 잇는다.

use super::GlyphOutlineCommand as Command;

/// 본문 아래끝에서 잰 양 끝의 위쪽, 몸통의 위·아래, 가운데 꼭지의 아래쪽(em).
const TIP: f64 = 0.102;
const BAR_TOP: f64 = 0.246;
const BAR_BOTTOM: f64 = 0.305;
const SPIKE: f64 = 0.426;
/// 본문 왼쪽에서 왼쪽 끝까지, 본문 오른쪽에서 오른쪽 끝까지의 거리(em).
const LEFT_INSET: f64 = 0.067;
const RIGHT_OVERHANG: f64 = 0.037;

/// 폭 `width` 인 본문 아래에 놓이는 중괄호. 좌표는 본문의 왼쪽 아래 기준이다.
pub(super) fn under(width: f64, fs: f64) -> Vec<Command> {
    let y = |em: f64| em * fs;
    let (left, right) = (LEFT_INSET * fs, width + RIGHT_OVERHANG * fs);
    let middle = (left + right) / 2.0;
    // 끝과 꼭지의 굽은 부분은 반 em 이며, 좁은 본문에서는 서로 만나는 데까지만 줄인다.
    let curl = (0.5 * fs).min((right - left) / 4.0);
    let (tip, top, bottom, spike) = (y(TIP), y(BAR_TOP), y(BAR_BOTTOM), y(SPIKE));
    let valley = bottom + (spike - bottom) * 0.25;
    vec![
        Command::Move((left, tip)),
        Command::Cubic([
            (left, tip + (bottom - tip) * 0.6),
            (left + curl * 0.35, bottom),
            (left + curl, bottom),
        ]),
        Command::Line((middle - curl, bottom)),
        Command::Cubic([
            (middle - curl * 0.4, bottom),
            (middle, valley),
            (middle, spike),
        ]),
        Command::Cubic([
            (middle, valley),
            (middle + curl * 0.4, bottom),
            (middle + curl, bottom),
        ]),
        Command::Line((right - curl, bottom)),
        Command::Cubic([
            (right - curl * 0.35, bottom),
            (right, tip + (bottom - tip) * 0.6),
            (right, tip),
        ]),
        Command::Cubic([
            (right - curl * 0.05, tip + (top - tip) * 0.7),
            (right - curl * 0.4, top),
            (right - curl, top),
        ]),
        Command::Line((middle + curl, top)),
        Command::Cubic([
            (middle + curl * 0.4, top),
            (middle + curl * 0.05, bottom),
            (middle, valley),
        ]),
        Command::Cubic([
            (middle - curl * 0.05, bottom),
            (middle - curl * 0.4, top),
            (middle - curl, top),
        ]),
        Command::Line((left + curl, top)),
        Command::Cubic([
            (left + curl * 0.4, top),
            (left + curl * 0.05, tip + (top - tip) * 0.7),
            (left, tip),
        ]),
        Command::Close,
    ]
}
