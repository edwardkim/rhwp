//! 밑줄 위치 — HWP5 attr bits 2-3 / HWPX `hh:underline@type`.

use crate::model::style::UnderlineType;

/// HWPX underline type 토큰.
pub const UNDERLINE_TYPE_HWPX: [&str; 4] = ["NONE", "BOTTOM", "CENTER", "TOP"];

pub fn underline_type_str(kind: UnderlineType) -> &'static str {
    match kind {
        UnderlineType::None => "NONE",
        UnderlineType::Bottom => "BOTTOM",
        UnderlineType::Center => "CENTER",
        UnderlineType::Top => "TOP",
    }
}

pub fn underline_type_from_hwpx(token: &str) -> UnderlineType {
    match token {
        "BOTTOM" => UnderlineType::Bottom,
        "CENTER" => UnderlineType::Center,
        "TOP" => UnderlineType::Top,
        _ => UnderlineType::None,
    }
}

/// HWP 5 표의 위치 값. 예약값 2는 선 모양과 취소선을 함께 확인해야 한다.
/// 한/글 2024가 쓰는 호환 필드의 판정은 parse_char_shape에서 한다.
pub fn underline_type_from_bits(bits: u32) -> UnderlineType {
    match bits & 0x3 {
        1 => UnderlineType::Bottom,
        3 => UnderlineType::Top,
        _ => UnderlineType::None,
    }
}

pub fn underline_type_to_bits(kind: UnderlineType) -> u32 {
    match kind {
        UnderlineType::None => 0,
        UnderlineType::Bottom => 1,
        UnderlineType::Center => 2,
        UnderlineType::Top => 3,
    }
}
