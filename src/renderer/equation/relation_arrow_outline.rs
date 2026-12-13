//! 원 수식 face(HYhwpEQ)의 관계 화살표 조각을 그릴 수 없을 때 그 조각 자리에 그릴 공개 윤곽.
//! 화살촉은 장식 화살표와 같은 공개 Latin Modern Math 1.959 arrowboth.lft / arrowboth.rt다
//! (`arrow_head_outline`). 사설 face에서는 UPM 1024의 글리프 bbox 메트릭만 소비한다.
//! 윤곽·바이트는 복제하지 않는다.
//! HYhwpEQ 메트릭(전진은 모두 512):
//!   U+E058 왼쪽 머리 bbox (98, 75.4, 512, 441.57)
//!   U+E059 몸통 bbox (0, 239, 511, 279)
//!   U+E05A 오른쪽 머리 bbox (0, 75.22, 414, 441.17)

use super::arrow_head_outline::{append_head, BOTH_RIGHT_HEAD, LEFT_HEAD};
use super::GlyphOutlineCommand as Command;

const SHAFT_BOTTOM: f64 = 239.0;
const SHAFT_TOP: f64 = 279.0;
const SHAFT_RIGHT: f64 = 511.0;
const HEAD_WIDTH: f64 = 414.0;
const LEFT_HEAD_X: f64 = 98.0;
const LEFT_HEAD_INK: (f64, f64) = (75.4, 441.57);
const RIGHT_HEAD_INK: (f64, f64) = (75.22, 441.17);
/// 공개 arrowboth 부품(폭 499)의 곧은 stem이 화살촉 곡선과 만나는 x.
/// 오른쪽 부품은 0..400, 왼쪽 부품은 99..499가 stem이다.
const PUBLIC_WIDTH: f64 = 499.0;
const RIGHT_STEM_END: f64 = 400.0;
const LEFT_STEM_START: f64 = 99.0;

/// HYhwpEQ 관계 화살표 조각(왼쪽 머리·몸통·오른쪽 머리)의 코드인가.
pub(super) fn is_piece(glyph: char) -> bool {
    matches!(glyph, '\u{e058}'..='\u{e05a}')
}

/// `glyph` 조각의 윤곽. 좌표는 조각 상자의 왼쪽 위 기준이고, 가로는 상자의 가로 배율을 적용하기 전 값이다.
/// 화살촉의 공개 stem은 세로 배율로 가늘어지므로 몸통 두께의 연결부를 stem 끝까지 겹친다.
pub(super) fn piece(glyph: char, font_size: f64, baseline: f64) -> Option<Vec<Command>> {
    let unit = font_size / 1024.0;
    let y = |font_y: f64| baseline - font_y * unit;
    // 화살촉 윤곽과 같은 방향으로 감는다. 반대로 감으면 0이 아닌 감김 규칙에서 겹친 stem이 지워진다.
    let shaft = |left: f64, right: f64| {
        vec![
            Command::Move((left * unit, y(SHAFT_TOP))),
            Command::Line((left * unit, y(SHAFT_BOTTOM))),
            Command::Line((right * unit, y(SHAFT_BOTTOM))),
            Command::Line((right * unit, y(SHAFT_TOP))),
            Command::Close,
        ]
    };
    let head =
        |result: &mut Vec<Command>, outline: &[Command], x: f64, (bottom, top): (f64, f64)| {
            append_head(
                result,
                outline,
                PUBLIC_WIDTH,
                x * unit,
                y((bottom + top) / 2.0),
                HEAD_WIDTH * unit,
                (top - bottom) * unit,
            );
        };
    match glyph {
        '\u{e059}' => Some(shaft(0.0, SHAFT_RIGHT)),
        '\u{e05a}' => {
            let mut result = shaft(0.0, HEAD_WIDTH * RIGHT_STEM_END / PUBLIC_WIDTH);
            head(&mut result, BOTH_RIGHT_HEAD, 0.0, RIGHT_HEAD_INK);
            Some(result)
        }
        '\u{e058}' => {
            let mut result = shaft(
                LEFT_HEAD_X + HEAD_WIDTH * LEFT_STEM_START / PUBLIC_WIDTH,
                LEFT_HEAD_X + HEAD_WIDTH,
            );
            head(&mut result, LEFT_HEAD, LEFT_HEAD_X, LEFT_HEAD_INK);
            Some(result)
        }
        _ => None,
    }
}
