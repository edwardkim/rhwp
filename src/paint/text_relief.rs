//! HWP5 표 35 bit 13·14(양각·음각)의 돋움 자리를 한 번 정해 모든 출력 경로가 함께 쓴다.
//!
//! 근거: 한글 2020·2024 인쇄본의 벡터 좌표. 600dpi 장치의 글자 크기를 50으로 나눠 반올림한
//! 장치점만큼 본문의 오른쪽 아래와 왼쪽 위에 같은 글자를 겹친다. 위첨자는 줄인 크기로 센다.
//! 관측(글자 크기 장치점 → 간격): 75→2, 80→2, 125→3, 167→3, 200→4, 208→4, 233→5, 400→8.

use std::fmt::Write;

const PRINT_DPI: f64 = 600.0;
const LAYOUT_DPI: f64 = 96.0;
const GRAY: u32 = 0x0099_9999;
const WHITE: u32 = 0x00FF_FFFF;

/// 본문보다 먼저 그릴 두 겹의 (가로·세로 이동 px, COLORREF). 앞의 것을 먼저 그린다.
/// 두 속성이 함께 있으면 양각이 이긴다. `font_size` 는 첨자 축소까지 끝난 그릴 크기(px)다.
pub(crate) fn passes(emboss: bool, engrave: bool, font_size: f64) -> Option<[(f64, u32); 2]> {
    if !emboss && !engrave {
        return None;
    }
    let dots = ((font_size * PRINT_DPI / LAYOUT_DPI).round() / 50.0).round();
    let offset = dots * LAYOUT_DPI / PRINT_DPI;
    let (lower, upper) = if emboss { (GRAY, WHITE) } else { (WHITE, GRAY) };
    Some([(offset, lower), (-offset, upper)])
}

/// CanvasKit 은 크기에서 다시 계산하지 않고 여기서 정한 두 겹을 그대로 그린다.
pub(super) fn write_json(buf: &mut String, emboss: bool, engrave: bool, font_size: f64) {
    let Some([(lower, lower_color), (upper, upper_color)]) = passes(emboss, engrave, font_size)
    else {
        return;
    };
    let _ = write!(
        buf,
        ",\"reliefPasses\":[{{\"offset\":{lower},\"color\":\"#{lower_color:06x}\"}},{{\"offset\":{upper},\"color\":\"#{upper_color:06x}\"}}]"
    );
}
