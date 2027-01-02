//! EMF 글자의 기준점(`Reference`)을 SVG 글자의 왼쪽 기준선 원점으로 옮긴다.
//!
//! `Reference`가 가리키는 자리는 `EMR_SETTEXTALIGN`이 정한다(MS-WMF 2.1.2.3, 2.1.2.4).
//! 세로로는 글자 칸의 위(`TA_TOP`)·아래(`TA_BOTTOM`)·기준선(`TA_BASELINE`), 가로로는
//! 글줄의 왼쪽·오른쪽·가운데다. `TA_UPDATECP`면 `Reference` 대신 현재 위치를 쓴다.
//! 글꼴의 `Escapement`는 그 기준점을 중심으로 글줄 전체를 돌린다.

use std::borrow::Cow;

use crate::emf::parser::objects::LogFontW;
use crate::emf::parser::records::ExtTextOut;
use crate::renderer::layout::map_pua_bullet_char;

use super::device_context::DeviceContext;

pub(super) const TA_UPDATECP: u32 = 0x0001;
const TA_RIGHT: u32 = 0x0002;
const TA_CENTER: u32 = 0x0006;
const TA_BOTTOM: u32 = 0x0008;
const TA_BASELINE: u32 = 0x0018;
pub(super) const TA_RTLREADING: u32 = 0x0100;

/// 글자 칸이 기준선 위와 아래로 차지하는 비율(em). 원본 프로그램의 OS/2 Win 높이다.
fn cell_frame(face: &str) -> (f64, f64) {
    // 굴림·돋움·바탕·궁서(gulim.ttc, batang.ttc)와 HY 계열이 모두 같은 값이다.
    verified_cell_frame(face).unwrap_or((879.0 / 1024.0, 145.0 / 1024.0))
}

/// 글꼴 프로그램의 Win 높이를 확인한 글꼴만 준다. WMF 글자도 같은 값을 쓴다.
pub(crate) fn verified_cell_frame(face: &str) -> Option<(f64, f64)> {
    let (above, below, em) = match face.trim_start_matches('@') {
        // #8677 최종보고서 17쪽 한컴 2020 Print의 ArialMT에서도 같은 상승량을 확인했다.
        "Arial" => (1854.0, 434.0, 2048.0),
        "Times New Roman" => (1825.0, 443.0, 2048.0),
        "Courier New" => (1705.0, 615.0, 2048.0),
        "맑은 고딕" | "Malgun Gothic" => (2229.0, 495.0, 2048.0),
        "함초롬바탕" | "HCR Batang" | "함초롬돋움" | "HCR Dotum" => {
            (1070.0, 230.0, 1000.0)
        }
        _ => return None,
    };
    Some((above / em, below / em))
}

/// 기호 글꼴의 코드는 글꼴이 없는 환경에서도 보이도록 표준 문자로 옮긴다.
/// Wingdings 는 본문 글머리표와 같은 대응표를 쓰고, 표에 없는 가는 화살표만 여기서 보탠다.
pub(crate) fn display_text<'a>(text: &'a str, face: &str) -> Cow<'a, str> {
    if let Some(text) = equation_symbols(text, face) {
        return text.into();
    }
    if !face.eq_ignore_ascii_case("Wingdings") {
        return Cow::Borrowed(text);
    }
    text.chars()
        .map(|ch| match ch as u32 & 0xFF {
            _ if !matches!(ch as u32, 0x21..=0xFF | 0xF021..=0xF0FF) => ch,
            0xDF => '←',
            0xE0 => '→',
            0xE1 => '↑',
            0xE2 => '↓',
            code => {
                let symbol = char::from_u32(0xF000 + code).unwrap_or(ch);
                map_pua_bullet_char(symbol)
            }
        })
        .collect::<String>()
        .into()
}

/// 수식 편집기가 EMF 에 남긴 Symbol·MT Extra 의 사설 영역(`U+F020`~`U+F0FF`) 글자를 옮긴다.
/// 문서 이슈 #785 387쪽의 그림 수식(ω, −, °, 글자 위 점)은 한/글 2020 Print 에서 보인다.
fn equation_symbols(text: &str, face: &str) -> Option<String> {
    let symbol = face.eq_ignore_ascii_case("Symbol");
    if !(symbol || face.eq_ignore_ascii_case("MT Extra"))
        || !text.chars().any(|ch| matches!(ch, '\u{F020}'..='\u{F0FF}'))
    {
        return None;
    }
    let display = |ch: char| {
        let code = matches!(ch, '\u{F020}'..='\u{F0FF}').then_some((ch as u32 & 0xFF) as u8)?;
        match (symbol, code) {
            // Symbol 의 0x2D 는 붙임표가 아니라 빼기표다.
            (true, 0x2D) => Some('−'),
            (true, code) => crate::wmf::parser::symbol_char(code),
            (false, 0x26) => Some('˙'),
            (false, _) => None,
        }
    };
    Some(text.chars().map(|ch| display(ch).unwrap_or(ch)).collect())
}

pub(super) struct TextOrigin {
    /// 첫 글자의 왼쪽 원점. `anchor`가 있으면 글줄의 기준점이다.
    pub x: i32,
    /// 기준선.
    pub y: i32,
    /// 글자 크기(em).
    pub size: f64,
    /// 저장된 전진폭이 없어 글줄 폭을 모를 때만 쓰는 `text-anchor`.
    pub anchor: Option<&'static str>,
    /// 회전 중심과 SVG 회전각(시계 방향, 도).
    pub rotation: Option<(f64, i32, i32)>,
    /// 그린 뒤의 현재 위치.
    pub next_position: Option<(i32, i32)>,
}

pub(super) fn resolve(t: &ExtTextOut, dc: &DeviceContext, font: Option<&LogFontW>) -> TextOrigin {
    let (above, below) = cell_frame(font.map_or("", |f| f.face_name.as_str()));
    // LOGFONT의 음수 높이는 글자 크기, 양수 높이는 글자 칸 전체 높이다.
    let size = font.map_or(12.0, |f| {
        let height = f64::from(f.height.unsigned_abs().max(1));
        if f.height > 0 {
            height / (above + below)
        } else {
            height
        }
    });
    let updates_position = dc.text_align & TA_UPDATECP != 0;
    let (reference_x, reference_y) = if updates_position {
        dc.current_pos
    } else {
        (t.reference.x, t.reference.y)
    };
    // GDI는 정수 전진으로 기준선까지 옮긴다.
    let y = reference_y.saturating_add(match dc.text_align & TA_BASELINE {
        0 => (size * above).round() as i32,
        TA_BOTTOM => -((size * below).round() as i32),
        _ => 0,
    });
    let width = (!t.dx.is_empty()).then(|| {
        t.dx.iter()
            .fold(0i32, |sum, advance| sum.saturating_add(*advance))
    });
    let (x, anchor) = match (dc.text_align & TA_CENTER, width) {
        (TA_RIGHT, Some(width)) => (reference_x.saturating_sub(width), None),
        (TA_RIGHT, None) => (reference_x, Some("end")),
        (TA_CENTER, Some(width)) => (reference_x.saturating_sub(width / 2), None),
        (TA_CENTER, None) => (reference_x, Some("middle")),
        _ => (reference_x, None),
    };
    // Escapement는 반시계 방향 0.1도, SVG의 rotate는 시계 방향이다.
    let rotation = font
        .map(|f| f.escapement % 3600)
        .filter(|tenths| *tenths != 0)
        .map(|tenths| (-f64::from(tenths) / 10.0, reference_x, reference_y));
    let next_position = match (updates_position && rotation.is_none(), width) {
        (true, Some(width)) => match dc.text_align & TA_CENTER {
            TA_RIGHT => Some((reference_x.saturating_sub(width), reference_y)),
            TA_CENTER => None,
            _ => Some((reference_x.saturating_add(width), reference_y)),
        },
        _ => None,
    };
    TextOrigin {
        x,
        y,
        size,
        anchor,
        rotation,
        next_position,
    }
}
