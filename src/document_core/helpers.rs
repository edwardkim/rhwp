//! document_core 헬퍼 함수 모음
//!
//! JSON 파싱, 색상 변환, HTML 처리, CSS 파싱 등 유틸리티 함수.

use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::paragraph::{ParaMeta, Paragraph};
use crate::model::path::PathSegment;
use crate::model::style::BorderLineType;

pub(crate) fn is_treat_as_char_object_control(ctrl: &Control) -> bool {
    ctrl.is_treat_as_char_object()
}

fn is_logical_inline_control(ctrl: &Control) -> bool {
    ctrl.is_logical_inline()
}

/// 문단의 탐색 가능한 텍스트 길이를 반환한다.
///
/// CharOverlap(TCPS)은 inline 컨트롤이라 para.text에 포함되지 않지만,
/// 레이아웃에서 각 overlap이 char_offset 1개를 차지하므로 보정한다.
pub(crate) fn navigable_text_len(para: &Paragraph) -> usize {
    logical_paragraph_length(para)
}

/// 문단 내 컨트롤의 텍스트 위치를 복원한다.
///
/// HWP 파서가 텍스트에서 컨트롤 문자(각 8 UTF-16 코드 유닛)를 제거한다.
/// char_offsets의 갭(연속된 위치 차이 > 문자 폭)으로 컨트롤 원래 위치를 복원한다.
///
/// 논리적 오프셋 → 텍스트 오프셋 변환.
/// 논리적 오프셋: 텍스트 문자 + 인라인 컨트롤을 각각 1로 세는 위치.
/// 반환: (텍스트 char_offset, 컨트롤 직후 여부)
pub(crate) fn logical_to_text_offset(para: &Paragraph, logical_offset: usize) -> (usize, bool) {
    let ctrl_positions = find_control_text_positions(para);
    if ctrl_positions.is_empty() {
        return (logical_offset, false);
    }

    // 논리적 위치에서 컨트롤 슬롯을 구성
    // 텍스트 "abc[ctrl]XYZ" → 논리적: a(0) b(1) c(2) [ctrl](3) X(4) Y(5) Z(6)
    // ctrl_positions = [3] (텍스트 인덱스 3에 컨트롤 삽입)
    // 정렬된 (텍스트위치, 컨트롤인덱스) 목록
    let mut sorted_ctrls: Vec<(usize, usize)> = para
        .controls
        .iter()
        .enumerate()
        .filter(|(_, ctrl)| is_logical_inline_control(ctrl))
        .filter_map(|(ci, _)| ctrl_positions.get(ci).copied().map(|pos| (pos, ci)))
        .collect();
    sorted_ctrls.sort_by_key(|(pos, _)| *pos);

    let text_len = para.text.chars().count();
    let mut text_idx = 0usize;
    let mut logical_idx = 0usize;
    let mut ctrl_cursor = 0usize; // sorted_ctrls 내 현재 위치

    while logical_idx < logical_offset {
        // 현재 text_idx 위치에 컨트롤이 있는지 확인
        if ctrl_cursor < sorted_ctrls.len() && sorted_ctrls[ctrl_cursor].0 == text_idx {
            // 컨트롤 슬롯
            logical_idx += 1;
            ctrl_cursor += 1;
            if logical_idx == logical_offset {
                return (text_idx, true);
            }
            continue;
        }
        // 텍스트 문자
        if text_idx < text_len {
            text_idx += 1;
            logical_idx += 1;
        } else {
            break;
        }
    }
    (text_idx, false)
}

/// 텍스트 오프셋 → 논리적 오프셋 변환.
/// text_offset 위치 앞에 있는 컨트롤 수만큼 논리적 위치가 밀림.
pub(crate) fn text_to_logical_offset(para: &Paragraph, text_offset: usize) -> usize {
    let ctrl_positions = find_control_text_positions(para);
    if ctrl_positions.is_empty() {
        return text_offset;
    }

    // text_offset 이전(미만)에 있는 컨트롤 수를 더함
    // pos < text_offset: 해당 컨트롤은 text_offset 앞에 위치
    // pos == text_offset: 컨트롤과 텍스트가 같은 위치 → 컨트롤이 먼저
    let before_count = para
        .controls
        .iter()
        .enumerate()
        .filter(|(_, ctrl)| is_logical_inline_control(ctrl))
        .filter_map(|(ci, _)| ctrl_positions.get(ci))
        .filter(|&&pos| pos < text_offset)
        .count();
    text_offset + before_count
}

/// 논리적 문단 길이 (텍스트 문자 + 텍스트 흐름에 위치하는 컨트롤 수).
/// find_control_text_positions에 의해 텍스트 위치가 결정되는 컨트롤만 포함.
pub(crate) fn logical_paragraph_length(para: &Paragraph) -> usize {
    let text_len = para.text.chars().count();
    let inline_count = para
        .controls
        .iter()
        .filter(|ctrl| is_logical_inline_control(ctrl))
        .count();
    let logical_positions = find_logical_control_positions(para);
    let max_inline_end = para
        .controls
        .iter()
        .enumerate()
        .filter(|(_, ctrl)| is_logical_inline_control(ctrl))
        .filter_map(|(ci, _)| logical_positions.get(ci).copied())
        .max()
        .map(|pos| pos + 1)
        .unwrap_or(0);

    (text_len + inline_count).max(max_inline_end)
}

/// 반환: positions[i] = para.controls[i]가 삽입되어야 할 텍스트 문자 인덱스
///
/// 알고리즘 본체는 [`Paragraph::control_text_positions`] 로 이동했으며 (#390),
/// 본 함수는 기존 호출 경로를 유지하기 위한 thin wrapper 다.
pub(crate) fn find_control_text_positions(para: &Paragraph) -> Vec<usize> {
    para.control_text_positions()
}

/// 편집/커서 이동용 control position 을 반환한다.
///
/// `find_control_text_positions()` 는 HWP/HWPX record stream 의 raw text position 을 보존한다.
/// 반면 커서 이동은 `SectionDef`, `ColumnDef` 같은 구조 컨트롤을 건너뛰고,
/// Shape/Table/Picture/Equation/Footnote/Endnote 같은 인라인 개체만 한 글자 폭으로 센다.
///
/// 알고리즘 본체는 [`Paragraph::logical_control_positions`] 로 이동했으며, 본 함수는
/// 기존 호출 경로를 유지하기 위한 thin wrapper 다.
pub(crate) fn find_logical_control_positions(para: &Paragraph) -> Vec<usize> {
    para.logical_control_positions()
}

/// ShapeObject에서 TextBox를 추출하는 헬퍼
pub(crate) fn get_textbox_from_shape(
    shape: &crate::model::shape::ShapeObject,
) -> Option<&crate::model::shape::TextBox> {
    use crate::model::shape::ShapeObject;
    let drawing = match shape {
        ShapeObject::Rectangle(s) => &s.drawing,
        ShapeObject::Ellipse(s) => &s.drawing,
        ShapeObject::Polygon(s) => &s.drawing,
        ShapeObject::Curve(s) => &s.drawing,
        _ => return None,
    };
    drawing.text_box.as_ref()
}

/// 셀 편집 주소로 지정한 글상자를 찾는다. 묶음도 원본 자식 순서의 글상자 번호로 구분한다.
pub(crate) fn get_textbox_at(
    shape: &crate::model::shape::ShapeObject,
    index: usize,
) -> Option<&crate::model::shape::TextBox> {
    shape.textbox_shape_at(index)?.drawing()?.text_box.as_ref()
}

pub(crate) fn get_textbox_at_mut(
    shape: &mut crate::model::shape::ShapeObject,
    index: usize,
) -> Option<&mut crate::model::shape::TextBox> {
    shape
        .textbox_shape_at_mut(index)?
        .drawing_mut()?
        .text_box
        .as_mut()
}

/// 독립 ShapeObject의 TextBox 가변 참조를 추출한다.
pub(crate) fn get_textbox_from_shape_mut(
    shape: &mut crate::model::shape::ShapeObject,
) -> Option<&mut crate::model::shape::TextBox> {
    use crate::model::shape::ShapeObject;
    let drawing = match shape {
        ShapeObject::Rectangle(s) => &mut s.drawing,
        ShapeObject::Ellipse(s) => &mut s.drawing,
        ShapeObject::Polygon(s) => &mut s.drawing,
        ShapeObject::Curve(s) => &mut s.drawing,
        _ => return None,
    };
    drawing.text_box.as_mut()
}

/// ShapeObject에서 캡션을 추출하는 헬퍼 (#4321).
///
/// 캡션이 실제로 어느 필드에 남는지는 변형마다 다르다 — `.drawing()`(`DrawingObjAttr.caption`)
/// 을 보면 되는 것과, 자기 struct의 `caption` 필드를 직접 봐야 하는 것으로 갈린다:
///
/// - `Line`/`Rectangle`/`Ellipse`/`Arc`/`Polygon`/`Curve`: `.drawing()` 이 `Some` 이고 파서가
///   캡션을 거기 그대로 둔다 (`src/parser/control/shape.rs` 일반 도형 분기 — `xxx.drawing =
///   drawing;` 뒤에 별도 이동이 없다. HWPX(`src/parser/hwpx/section.rs::parse_shape_object`)도
///   `<hp:caption>` 을 같은 `DrawingObjAttr.caption` 자리에 직접 채운다).
/// - `Group`/`Picture`: `.drawing()` 이 `None` 이다. 파서가 캡션을 자기 struct의 `caption`
///   필드로 옮겨(HWP5: `group.caption = drawing.caption;`) 또는 처음부터 거기로(HWPX:
///   `parse_container`/`parse_picture`) 채운다.
/// - `Chart`/`Ole`: **`.drawing()` 이 `Some` 이지만 캡션은 거기 없다.** HWP5 파서
///   (`src/parser/control/shape.rs:213,222`)가 `chart.caption = chart.drawing.caption.take();`
///   / `ole.caption = ole.drawing.caption.take();` 로 캡션을 파싱 직후 `drawing.caption` 밖으로
///   `.take()` 해 자기 struct 최상위 필드로 옮긴다 — `.drawing()` 만 보면 항상 `None` 이라
///   미스캔이었다. (HWPX 의 `parse_hp_chart_element`/`parse_hp_ole_element` 는 `<hp:caption>`
///   자체를 파싱하지 않아 — 아예 어느 필드에도 값이 없다 — 이건 별개의 파서 결함 #4319 다.)
pub(crate) fn get_caption_from_shape(
    shape: &crate::model::shape::ShapeObject,
) -> Option<&crate::model::shape::Caption> {
    use crate::model::shape::ShapeObject;
    match shape {
        ShapeObject::Group(g) => g.caption.as_ref(),
        ShapeObject::Picture(p) => p.caption.as_ref(),
        ShapeObject::Chart(c) => c.caption.as_ref(),
        ShapeObject::Ole(o) => o.caption.as_ref(),
        _ => shape.drawing().and_then(|d| d.caption.as_ref()),
    }
}

/// [`get_caption_from_shape`] 의 가변 짝 — 변형별 캡션 자리 판정은 그 문서를 따른다.
pub(crate) fn get_caption_from_shape_mut(
    shape: &mut crate::model::shape::ShapeObject,
) -> Option<&mut crate::model::shape::Caption> {
    use crate::model::shape::ShapeObject;
    match shape {
        ShapeObject::Group(g) => g.caption.as_mut(),
        ShapeObject::Picture(p) => p.caption.as_mut(),
        ShapeObject::Chart(c) => c.caption.as_mut(),
        ShapeObject::Ole(o) => o.caption.as_mut(),
        _ => shape.drawing_mut().and_then(|d| d.caption.as_mut()),
    }
}

/// 문단 목록에서 DocumentPath를 따라 중첩 표에 대한 가변 참조를 얻는다.
///
/// 경로 형식:
/// - 종단: `[Paragraph(pi), Control(ci)]` → 해당 표 반환
/// - 중첩: `[Paragraph(pi), Control(ci), Cell(r,c), ...rest]` → 셀 내 재귀
pub(crate) fn navigate_path_to_table<'a>(
    paragraphs: &'a mut Vec<Paragraph>,
    path: &[PathSegment],
) -> Result<&'a mut crate::model::table::Table, HwpError> {
    match path {
        [PathSegment::Paragraph(pi), PathSegment::Control(ci)] => {
            let para = paragraphs
                .get_mut(*pi)
                .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", pi)))?;
            match para.controls.get_mut(*ci) {
                Some(Control::Table(t)) => Ok(t),
                Some(_) => Err(HwpError::RenderError(
                    "지정된 컨트롤이 표가 아닙니다".to_string(),
                )),
                None => Err(HwpError::RenderError(format!(
                    "컨트롤 인덱스 {} 범위 초과",
                    ci
                ))),
            }
        }
        [PathSegment::Paragraph(pi), PathSegment::Control(ci), PathSegment::Cell(row, col), rest @ ..] =>
        {
            let para = paragraphs
                .get_mut(*pi)
                .ok_or_else(|| HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", pi)))?;
            match para.controls.get_mut(*ci) {
                Some(Control::Table(t)) => {
                    let cell = t.cell_at_mut(*row, *col).ok_or_else(|| {
                        HwpError::RenderError(format!("셀({},{}) 접근 실패", row, col))
                    })?;
                    navigate_path_to_table(&mut cell.paragraphs, rest)
                }
                Some(_) => Err(HwpError::RenderError(
                    "지정된 컨트롤이 표가 아닙니다".to_string(),
                )),
                None => Err(HwpError::RenderError(format!(
                    "컨트롤 인덱스 {} 범위 초과",
                    ci
                ))),
            }
        }
        _ => Err(HwpError::RenderError("잘못된 경로 형식".to_string())),
    }
}

/// UTF-16 위치를 char 인덱스로 변환한다.
pub(crate) fn utf16_pos_to_char_idx(char_offsets: &[u32], utf16_pos: u32) -> usize {
    char_offsets
        .iter()
        .position(|&off| off >= utf16_pos)
        .unwrap_or(char_offsets.len())
}

/// 줄 정보 결과 (구조체 반환용)
pub(crate) struct LineInfoResult {
    pub line_index: usize,
    pub line_count: usize,
    pub char_start: usize,
    pub char_end: usize,
}

/// 문단이 표 컨트롤을 포함하면 해당 control_idx를 반환한다.
pub(crate) fn has_table_control(para: &Paragraph) -> Option<usize> {
    para.controls
        .iter()
        .position(|c| matches!(c, Control::Table(_)))
}

/// COLORREF (BGR) → CSS 색상 문자열 변환 (클립보드용).
pub(crate) fn clipboard_color_to_css(color: u32) -> String {
    let b = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let r = color & 0xFF;
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

/// HTML 특수문자 이스케이프 (클립보드용).
pub(crate) fn clipboard_escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 이미지 MIME 타입 감지 (클립보드용).
pub(crate) fn detect_clipboard_image_mime(data: &[u8]) -> &'static str {
    if data.len() >= 8 && data.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        "image/png"
    } else if data.len() >= 3 && data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if data.len() >= 6 && (data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a")) {
        "image/gif"
    } else {
        "application/octet-stream"
    }
}

/// JSON 문자열에서 CharShapeMods를 파싱한다 (간단한 키-값 파싱).
pub(crate) fn parse_char_shape_mods(json: &str) -> crate::model::style::CharShapeMods {
    use crate::model::style::{CharShapeMods, UnderlineType};
    let mut mods = CharShapeMods::default();

    if let Some(v) = json_bool(json, "bold") {
        mods.bold = Some(v);
    }
    if let Some(v) = json_bool(json, "italic") {
        mods.italic = Some(v);
    }
    if let Some(v) = json_bool(json, "underline") {
        mods.underline = Some(v);
    }
    if let Some(v) = json_bool(json, "strikethrough") {
        mods.strikethrough = Some(v);
    }
    if let Some(v) = json_i32(json, "fontSize") {
        mods.base_size = Some(v);
    }
    if let Some(v) = json_u16(json, "fontId") {
        mods.font_id = Some(v);
    }
    if let Some(v) = json_str(json, "fontName") {
        mods.font_name = Some(v);
    }
    if let Some(v) = json_color(json, "textColor") {
        mods.text_color = Some(v);
    }
    if let Some(v) = json_color(json, "shadeColor") {
        mods.shade_color = Some(v);
    }
    // 확장 속성
    if let Some(v) = json_str(json, "underlineType") {
        mods.underline_type = Some(match v.as_str() {
            "Bottom" => UnderlineType::Bottom,
            "Top" => UnderlineType::Top,
            "Center" => UnderlineType::Center,
            _ => UnderlineType::None,
        });
    }
    if let Some(v) = json_color(json, "underlineColor") {
        mods.underline_color = Some(v);
    }
    if let Some(v) = json_u8(json, "outlineType") {
        mods.outline_type = Some(v);
    }
    if let Some(v) = json_u8(json, "shadowType") {
        mods.shadow_type = Some(v);
    }
    if let Some(v) = json_color(json, "shadowColor") {
        mods.shadow_color = Some(v);
    }
    if let Some(v) = json_i8(json, "shadowOffsetX") {
        mods.shadow_offset_x = Some(v);
    }
    if let Some(v) = json_i8(json, "shadowOffsetY") {
        mods.shadow_offset_y = Some(v);
    }
    if let Some(v) = json_color(json, "strikeColor") {
        mods.strike_color = Some(v);
    }
    if let Some(v) = json_bool(json, "subscript") {
        mods.subscript = Some(v);
    }
    if let Some(v) = json_bool(json, "superscript") {
        mods.superscript = Some(v);
    }
    if let Some(v) = json_bool(json, "emboss") {
        mods.emboss = Some(v);
    }
    if let Some(v) = json_bool(json, "engrave") {
        mods.engrave = Some(v);
    }
    // 강조점/밑줄모양/취소선모양/커닝
    if let Some(v) = json_u8(json, "emphasisDot") {
        mods.emphasis_dot = Some(v);
    }
    if let Some(v) = json_u8(json, "underlineShape") {
        mods.underline_shape = Some(v);
    }
    if let Some(v) = json_u8(json, "strikeShape") {
        mods.strike_shape = Some(v);
    }
    if let Some(v) = json_bool(json, "kerning") {
        mods.kerning = Some(v);
    }
    // 언어별 배열
    if let Some(arr) = json_u16_array(json, "fontIds") {
        mods.font_ids = Some(arr);
    }
    if json.contains("\"fontSlotIds\"") {
        mods.font_slot_ids = serde_json::from_str::<serde_json::Value>(json)
            .ok()
            .and_then(|value| serde_json::from_value(value.get("fontSlotIds")?.clone()).ok());
    }
    if let Some(arr) = json_u8_array(json, "ratios") {
        mods.ratios = Some(arr);
    }
    if let Some(arr) = json_i8_array(json, "spacings") {
        mods.spacings = Some(arr);
    }
    if let Some(arr) = json_u8_array(json, "relativeSizes") {
        mods.relative_sizes = Some(arr);
    }
    if let Some(arr) = json_i8_array(json, "charOffsets") {
        mods.char_offsets = Some(arr);
    }

    mods
}

/// JSON 의 문자열 밖 공백(스페이스·탭·줄바꿈)을 걷어낸다 (#8439).
///
/// 아래 `json_*` helper 들은 `"키":값` 꼴의 고정 문자열을 찾는다. `{"alignment": "center"}` 처럼
/// 콜론 뒤에 공백이 있는 표준 JSON(Python `json.dumps`·`jq` 기본 출력)은 그대로면 키를 찾지
/// 못해 조용히 무시된다. 각 helper 입구에서 이 함수를 거쳐 공백 유무와 관계없이 같은 결과를
/// 내게 한다. 문자열 안의 공백과 이스케이프는 보존하고, 걷어낼 공백이 없으면 복사하지 않는다.
pub(crate) fn compact_json(json: &str) -> std::borrow::Cow<'_, str> {
    let mut in_string = false;
    let mut escaped = false;
    let needs = json.chars().any(|c| {
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            false
        } else if c == '"' {
            in_string = true;
            false
        } else {
            c.is_ascii_whitespace()
        }
    });
    if !needs {
        return std::borrow::Cow::Borrowed(json);
    }
    let mut out = String::with_capacity(json.len());
    let (mut in_string, mut escaped) = (false, false);
    for c in json.chars() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if !c.is_ascii_whitespace() {
            out.push(c);
        }
    }
    std::borrow::Cow::Owned(out)
}

/// 문단 서식 JSON 이 바꿀 속성을 하나라도 담는지 (#8439).
///
/// `apply_para_format*_native` 가 읽는 키 — 문단 모양(`parse_para_shape_mods`), 탭, 테두리/배경,
/// `borderSpacing` — 중 하나도 읽히지 않으면 적용해도 아무것도 바뀌지 않는다.
pub(crate) fn para_format_props_have_effect(json: &str) -> bool {
    parse_para_shape_mods(json) != crate::model::style::ParaShapeMods::default()
        || json_has_tab_keys(json)
        || json_has_border_keys(json)
        || parse_json_i16_array(json, "borderSpacing", 4).is_some()
}

/// 글자 서식 JSON 이 바꿀 속성을 하나라도 담는지 (#8439). `apply_char_format*_native` 가 읽는
/// 키는 글자 모양(`parse_char_shape_mods`)과 테두리/배경이다.
pub(crate) fn char_format_props_have_effect(json: &str) -> bool {
    parse_char_shape_mods(json) != crate::model::style::CharShapeMods::default()
        || json_has_border_keys(json)
}

/// JSON에서 [v0,v1,...,v6] 형태의 u8 배열 파싱 (7 요소)
pub(crate) fn json_u8_array(json: &str, key: &str) -> Option<[u8; 7]> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":[", key);
    let pos = json.find(&pattern)?;
    let rest = &json[pos + pattern.len()..];
    let end = rest.find(']')?;
    let nums: Vec<u8> = rest[..end]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    if nums.len() == 7 {
        Some([
            nums[0], nums[1], nums[2], nums[3], nums[4], nums[5], nums[6],
        ])
    } else {
        None
    }
}

/// JSON에서 [v0,v1,...,v6] 형태의 i8 배열 파싱 (7 요소)
pub(crate) fn json_i8_array(json: &str, key: &str) -> Option<[i8; 7]> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":[", key);
    let pos = json.find(&pattern)?;
    let rest = &json[pos + pattern.len()..];
    let end = rest.find(']')?;
    let nums: Vec<i8> = rest[..end]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    if nums.len() == 7 {
        Some([
            nums[0], nums[1], nums[2], nums[3], nums[4], nums[5], nums[6],
        ])
    } else {
        None
    }
}

/// JSON에서 [v0,v1,...,v6] 형태의 u16 배열 파싱 (7 요소)
pub(crate) fn json_u16_array(json: &str, key: &str) -> Option<[u16; 7]> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":[", key);
    let pos = json.find(&pattern)?;
    let rest = &json[pos + pattern.len()..];
    let end = rest.find(']')?;
    let nums: Vec<u16> = rest[..end]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    if nums.len() == 7 {
        Some([
            nums[0], nums[1], nums[2], nums[3], nums[4], nums[5], nums[6],
        ])
    } else {
        None
    }
}

/// JSON에 border/fill 관련 키가 포함되어 있는지 확인한다.
pub(crate) fn json_has_border_keys(json: &str) -> bool {
    json.contains("\"borderLeft\"")
        || json.contains("\"borderRight\"")
        || json.contains("\"borderTop\"")
        || json.contains("\"borderBottom\"")
        || json.contains("\"fillType\"")
}

/// JSON에서 중첩 오브젝트를 문자열로 추출한다. (예: "borderLeft":{"type":1,"width":0,"color":"#000"})
pub(crate) fn json_object(json: &str, key: &str) -> Option<String> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":{{", key);
    let pos = json.find(&pattern)?;
    let rest = &json[pos + pattern.len() - 1..]; // '{' 포함
                                                 // 중괄호 매칭
    let mut depth = 0;
    let mut end = 0;
    for (i, ch) in rest.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    if end > 0 {
        Some(rest[..end].to_string())
    } else {
        None
    }
}

/// JSON 문자열에서 ParaShapeMods를 파싱한다.
pub(crate) fn parse_para_shape_mods(json: &str) -> crate::model::style::ParaShapeMods {
    use crate::model::style::{Alignment, HeadType, LineSpacingType, ParaShapeMods};
    let mut mods = ParaShapeMods::default();

    if let Some(v) = json_str(json, "alignment") {
        mods.alignment = Some(match v.as_str() {
            "left" => Alignment::Left,
            "right" => Alignment::Right,
            "center" => Alignment::Center,
            "justify" => Alignment::Justify,
            "distribute" => Alignment::Distribute,
            // 나눔 정렬 — 한글 `ParagraphShapeAlignDivision`(AlignType 5).
            "split" | "division" => Alignment::Split,
            _ => Alignment::Justify,
        });
    }
    if let Some(v) = json_i32(json, "lineSpacing") {
        mods.line_spacing = Some(v);
    }
    if let Some(v) = json_str(json, "lineSpacingType") {
        mods.line_spacing_type = Some(match v.as_str() {
            "Fixed" => LineSpacingType::Fixed,
            "SpaceOnly" => LineSpacingType::SpaceOnly,
            "Minimum" => LineSpacingType::Minimum,
            _ => LineSpacingType::Percent,
        });
    }
    if let Some(v) = json_i32(json, "indent") {
        mods.indent = Some(v);
    }
    if let Some(v) = json_i32(json, "marginLeft") {
        mods.margin_left = Some(v);
    }
    if let Some(v) = json_i32(json, "marginRight") {
        mods.margin_right = Some(v);
    }
    if let Some(v) = json_i32(json, "spacingBefore") {
        mods.spacing_before = Some(v);
    }
    if let Some(v) = json_i32(json, "spacingAfter") {
        mods.spacing_after = Some(v);
    }
    // 확장 탭 속성
    if let Some(v) = json_str(json, "headType") {
        mods.head_type = Some(match v.as_str() {
            "Outline" => HeadType::Outline,
            "Number" => HeadType::Number,
            "Bullet" => HeadType::Bullet,
            _ => HeadType::None,
        });
    }
    if let Some(v) = json_u8(json, "paraLevel") {
        mods.para_level = Some(v);
    }
    if let Some(v) = json_u16(json, "numberingId") {
        mods.numbering_id = Some(v);
    }
    if let Some(v) = json_bool(json, "widowOrphan") {
        mods.widow_orphan = Some(v);
    }
    if let Some(v) = json_bool(json, "keepWithNext") {
        mods.keep_with_next = Some(v);
    }
    if let Some(v) = json_bool(json, "keepLines") {
        mods.keep_lines = Some(v);
    }
    if let Some(v) = json_bool(json, "pageBreakBefore") {
        mods.page_break_before = Some(v);
    }
    if let Some(v) = json_bool(json, "fontLineHeight") {
        mods.font_line_height = Some(v);
    }
    if let Some(v) = json_bool(json, "singleLine") {
        mods.single_line = Some(v);
    }
    if let Some(v) = json_bool(json, "autoSpaceKrEn") {
        mods.auto_space_kr_en = Some(v);
    }
    if let Some(v) = json_bool(json, "autoSpaceKrNum") {
        mods.auto_space_kr_num = Some(v);
    }
    if let Some(v) = json_u8(json, "verticalAlign") {
        mods.vertical_align = Some(v);
    }
    if let Some(v) = json_u8(json, "englishBreakUnit") {
        mods.english_break_unit = Some(v);
    }
    if let Some(v) = json_u8(json, "koreanBreakUnit") {
        mods.korean_break_unit = Some(v);
    }
    if let Some(v) = json_bool(json, "borderConnect") {
        mods.border_connect = Some(v);
    }
    if let Some(v) = json_bool(json, "borderIgnoreMargin") {
        mods.border_ignore_margin = Some(v);
    }

    mods
}

/// JSON에 탭 설정 관련 키가 포함되어 있는지 확인한다.
pub(crate) fn json_has_tab_keys(json: &str) -> bool {
    json.contains("\"tabStops\"")
        || json.contains("\"tabAutoLeft\"")
        || json.contains("\"tabAutoRight\"")
}

/// JSON에서 TabDef를 구성한다. 기존 TabDef를 기반으로 변경된 필드만 덮어쓴다.
pub(crate) fn build_tab_def_from_json(
    json: &str,
    base_tab_id: u16,
    tab_defs: &[crate::model::style::TabDef],
) -> crate::model::style::TabDef {
    use crate::model::style::TabDef;
    let base = tab_defs
        .get(base_tab_id as usize)
        .cloned()
        .unwrap_or_default();
    let auto_left = json_bool(json, "tabAutoLeft").unwrap_or(base.auto_tab_left);
    let auto_right = json_bool(json, "tabAutoRight").unwrap_or(base.auto_tab_right);
    let tabs = if let Some(mut tabs) = parse_tab_stops_json(json) {
        // Studio는 탭을 추가하거나 삭제할 때 단위가 없는 전체 목록을 보낸다.
        // 위치가 그대로인 탭의 HwpUnitChar 단위를 보존한다. 같은 위치가 여러 번
        // 저장된 경우에도 기존 항목 하나의 단위를 두 번 사용하지 않는다.
        if base.tabs.iter().any(|item| item.hwpx_case_position_char) {
            let mut units = std::collections::BTreeMap::<_, Vec<_>>::new();
            for item in base.tabs.iter().rev() {
                units
                    .entry(item.position)
                    .or_default()
                    .push(item.hwpx_case_position_char);
            }
            for item in &mut tabs {
                if let Some(unit) = units.get_mut(&item.position).and_then(Vec::pop) {
                    item.hwpx_case_position_char = unit;
                }
            }
        }
        tabs
    } else {
        base.tabs
    };
    let attr = (if auto_left { 1u32 } else { 0 }) | (if auto_right { 2u32 } else { 0 });
    TabDef {
        raw_data: None,
        attr,
        tabs,
        auto_tab_left: auto_left,
        auto_tab_right: auto_right,
    }
}

/// JSON "tabStops":[...] 배열에서 Vec<TabItem>을 파싱한다.
pub(crate) fn parse_tab_stops_json(json: &str) -> Option<Vec<crate::model::style::TabItem>> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    use crate::model::style::TabItem;
    let key = "\"tabStops\":[";
    let start = json.find(key)?;
    let rest = &json[start + key.len()..];
    // ']' 까지의 내용을 추출 (중첩 대괄호 없으므로 단순 검색)
    let end = rest.find(']')?;
    let arr_str = &rest[..end];
    let mut tabs = Vec::new();
    let mut pos = 0;
    while pos < arr_str.len() {
        if let Some(obj_start) = arr_str[pos..].find('{') {
            let obj_rest = &arr_str[pos + obj_start..];
            if let Some(obj_end) = obj_rest.find('}') {
                let obj = &obj_rest[..=obj_end];
                let position = json_i32(obj, "position").unwrap_or(0) as u32;
                let tab_type = json_u8(obj, "type").unwrap_or(0);
                let fill_type = json_u8(obj, "fill").unwrap_or(0);
                tabs.push(TabItem {
                    position,
                    hwpx_case_position_char: false,
                    tab_type,
                    fill_type,
                });
                pos += obj_start + obj_end + 1;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    Some(tabs)
}

/// JSON 배열에서 i16 값들을 파싱한다 (예: "borderSpacing":[0,0,0,0])
pub(crate) fn parse_json_i16_array(json: &str, key: &str, count: usize) -> Option<Vec<i16>> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":[", key);
    let start = json.find(&pattern)?;
    let rest = &json[start + pattern.len()..];
    let end = rest.find(']')?;
    let arr_str = &rest[..end];
    let vals: Vec<i16> = arr_str
        .split(',')
        .filter_map(|s| s.trim().parse::<i16>().ok())
        .collect();
    if vals.len() == count {
        Some(vals)
    } else {
        None
    }
}

/// 간단한 JSON boolean 파싱
pub(crate) fn json_bool(json: &str, key: &str) -> Option<bool> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":", key);
    let pos = json.find(&pattern)?;
    let rest = &json[pos + pattern.len()..];
    let rest = rest.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// JSON 숫자 글자열의 정수 값. 소수부는 버린다.
///
/// 지수 표기(`1e3`, `1e-7`)는 정수부만 읽으면 다른 값이 된다(1e3 → 1, 1e-7 → 1). 표준 JSON
/// 숫자이고 JavaScript 의 `JSON.stringify` 도 아주 작은 값과 큰 값을 이렇게 쓴다. `T` 에 담지
/// 못하는 값은 잘라 담지 않고 읽지 못한 값으로 다룬다.
fn leading_json_integer<T: std::str::FromStr + TryFrom<i64>>(
    rest: &str,
    is_digit: fn(char) -> bool,
) -> Option<T> {
    let rest = rest.trim_start();
    let token = json_number_token(rest);
    if token.contains(['e', 'E']) {
        let value = token.parse::<f64>().ok()?.trunc();
        // f64 → i64 변환은 범위를 벗어나면 끝값이 되므로 먼저 거른다.
        if value.abs() > u32::MAX as f64 {
            return None;
        }
        return T::try_from(value as i64).ok();
    }
    let end = rest.find(|c: char| !is_digit(c)).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// 앞에서부터 JSON 숫자에 쓰이는 글자가 이어지는 구간.
fn json_number_token(rest: &str) -> &str {
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(rest.len());
    &rest[..end]
}

/// 간단한 JSON i32 파싱
pub(crate) fn json_i32(json: &str, key: &str) -> Option<i32> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":", key);
    let pos = json.find(&pattern)?;
    leading_json_integer(&json[pos + pattern.len()..], |c| {
        c.is_ascii_digit() || c == '-'
    })
}

/// 간단한 JSON u16 파싱. 범위를 벗어난 값은 잘라 담지 않고 `None` 이다.
pub(crate) fn json_u16(json: &str, key: &str) -> Option<u16> {
    json_i32(json, key).and_then(|v| u16::try_from(v).ok())
}

/// 간단한 JSON 문자열 파싱 (이스케이프 시퀀스 디코딩 지원)
pub(crate) fn json_str(json: &str, key: &str) -> Option<String> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":\"", key);
    let pos = json.find(&pattern)?;
    let rest = &json[pos + pattern.len()..];
    let mut result = String::new();
    let mut chars = rest.chars();
    loop {
        match chars.next() {
            None => return None,
            Some('"') => break,
            Some('\\') => match chars.next() {
                Some('n') => result.push('\n'),
                Some('r') => result.push('\r'),
                Some('t') => result.push('\t'),
                Some('\\') => result.push('\\'),
                Some('"') => result.push('"'),
                Some(c) => {
                    result.push('\\');
                    result.push(c);
                }
                None => return None,
            },
            Some(c) => result.push(c),
        }
    }
    Some(result)
}

/// CSS hex (#rrggbb) → HWP BGR (0x00BBGGRR) 변환
pub(crate) fn css_color_to_bgr(css: &str) -> Option<u32> {
    let hex = css.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let r = u32::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u32::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u32::from_str_radix(&hex[4..6], 16).ok()?;
    Some(r | (g << 8) | (b << 16))
}

/// JSON에서 색상 값 파싱 (CSS hex → BGR)
pub(crate) fn json_color(json: &str, key: &str) -> Option<u32> {
    let css = json_str(json, key)?;
    css_color_to_bgr(&css)
}

/// 간단한 JSON u32 파싱
pub(crate) fn json_u32(json: &str, key: &str) -> Option<u32> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":", key);
    let pos = json.find(&pattern)?;
    leading_json_integer(&json[pos + pattern.len()..], |c| c.is_ascii_digit())
}

/// 간단한 JSON u8 파싱. 범위를 벗어난 값은 잘라 담지 않고 `None` 이다.
pub(crate) fn json_u8(json: &str, key: &str) -> Option<u8> {
    json_u32(json, key).and_then(|v| u8::try_from(v).ok())
}

/// 간단한 JSON i8 파싱. 범위를 벗어난 값은 잘라 담지 않고 `None` 이다.
pub(crate) fn json_i8(json: &str, key: &str) -> Option<i8> {
    json_i32(json, key).and_then(|v| i8::try_from(v).ok())
}

/// 간단한 JSON i16 파싱. 범위를 벗어난 값은 잘라 담지 않고 `None` 이다.
pub(crate) fn json_i16(json: &str, key: &str) -> Option<i16> {
    json_i32(json, key).and_then(|v| i16::try_from(v).ok())
}

/// 간단한 JSON f64 파싱
pub(crate) fn json_f64(json: &str, key: &str) -> Option<f64> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":", key);
    let pos = json.find(&pattern)?;
    json_number_token(json[pos + pattern.len()..].trim_start())
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

/// JSON 필수 필드 usize 파싱 (없으면 에러)
pub(crate) fn json_usize(json: &str, key: &str) -> Result<usize, HwpError> {
    let compacted = compact_json(json);
    let json: &str = &compacted;
    let pattern = format!("\"{}\":", key);
    let pos = json
        .find(&pattern)
        .ok_or_else(|| HwpError::RenderError(format!("JSON 필드 '{}' 없음", key)))?;
    let rest = &json[pos + pattern.len()..];
    let num_str: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    num_str
        .parse::<usize>()
        .map_err(|_| HwpError::RenderError(format!("JSON 필드 '{}' 값 파싱 실패", key)))
}

/// JSON 선택 필드 usize 파싱 (없으면 `None`, 있는데 값이 잘못되면 에러)
pub(crate) fn json_usize_opt(json: &str, key: &str) -> Result<Option<usize>, HwpError> {
    let pattern = format!("\"{}\":", key);
    if !compact_json(json).contains(&pattern) {
        return Ok(None);
    }
    json_usize(json, key).map(Some)
}

/// JSON 문자열 이스케이프
/// JSON 문자열 본문으로 이스케이프한다 (바깥 따옴표는 호출부 몫).
///
/// RFC 8259 는 U+0000..=U+001F 를 모두 이스케이프하도록 요구한다. HWP 본문에는 필드
/// 마커(`\u{0015}`~`\u{0017}`) 같은 제어문자가 그대로 들어 있어, 자주 쓰는 넷만 처리하면
/// 파서가 거부하는 JSON 이 나간다 (Task #3216).
pub(crate) fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// 바이트를 JSON 문자열 리터럴(따옴표 포함)로 버퍼에 바로 base64 인코딩한다.
///
/// base64 표준 알파벳은 `A-Za-z0-9+/=` 뿐이라 [`json_escape`] 가 바꿀 문자가 하나도
/// 없다. 그림 바이트는 수 MB 라서 이스케이프 스캔과 중간 String 할당이 레이어 JSON
/// 직렬화 비용의 대부분을 차지했다 (Task #3315: 3.7MB 그림 1장 36.4ms 중 29.5ms).
pub(crate) fn write_json_base64(buf: &mut String, bytes: &[u8]) {
    use base64::Engine;

    buf.push('"');
    base64::engine::general_purpose::STANDARD.encode_string(bytes, buf);
    buf.push('"');
}

/// JSON 성공 응답 생성: {"ok":true}
pub(crate) fn json_ok() -> String {
    r#"{"ok":true}"#.to_string()
}

/// JSON 성공 응답 생성: {"ok":true,...fields}
pub(crate) fn json_ok_with(fields: &str) -> String {
    format!("{{\"ok\":true,{}}}", fields)
}

/// 병합 결과 JSON 에 덧붙일 `,"removedParaMeta":{...}` 조각 (Task #2342).
///
/// undo 가 `split_at` 뒤 되돌릴 값이며 스튜디오는 내용을 해석하지 않고 그대로
/// 분할 호출에 되돌려준다.
pub(crate) fn removed_para_meta_field(meta: &ParaMeta) -> String {
    format!(
        ",\"removedParaMeta\":{}",
        serde_json::to_string(meta).unwrap()
    )
}

/// 병합 결과 JSON 에서 `removedParaMeta` 를 꺼낸다 — 병합 undo 왕복 테스트용.
#[cfg(test)]
pub(crate) fn removed_para_meta_of(merge_result: &str) -> ParaMeta {
    let value: serde_json::Value =
        serde_json::from_str(merge_result).expect("병합 결과가 JSON 이어야 함");
    serde_json::from_value(value["removedParaMeta"].clone())
        .expect("병합 결과에 removedParaMeta 가 있어야 함")
}

/// 분할 호출이 받은 `removedParaMeta` JSON 을 되돌릴 메타로 해석한다 (Task #2342).
pub(crate) fn parse_removed_para_meta(json: Option<String>) -> Result<Option<ParaMeta>, HwpError> {
    json.map(|raw| {
        serde_json::from_str(&raw)
            .map_err(|error| HwpError::RenderError(format!("문단 메타 파싱 실패: {}", error)))
    })
    .transpose()
}

/// HWP BGR 색상 (0x00BBGGRR)을 CSS hex (#RRGGBB)로 변환
/// 문자 위치 배열에서 x 좌표에 해당하는 문자 인덱스를 찾는다.
///
/// positions[i]는 i번째 문자의 왼쪽 끝 x좌표이다 (positions[0] = 0.0).
/// 각 문자의 중간점을 기준으로 좌/우를 판별한다.
pub(crate) fn find_char_at_x(positions: &[f64], x: f64) -> usize {
    if positions.len() <= 1 {
        return 0;
    }
    let char_count = positions.len() - 1;
    for i in 0..char_count {
        let mid = (positions[i] + positions[i + 1]) / 2.0;
        if x < mid {
            return i;
        }
    }
    char_count
}

pub(crate) fn color_ref_to_css(color: crate::model::ColorRef) -> String {
    let r = (color & 0xFF) as u8;
    let g = ((color >> 8) & 0xFF) as u8;
    let b = ((color >> 16) & 0xFF) as u8;
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

/// 테두리/배경 채우기의 속성 JSON 값 `(fillType, fillColor, patternColor, patternType)`.
///
/// 면 색이 '색 없음'(상위 바이트 ≠ 0, 한컴 `0xFFFFFFFF`)이고 무늬도 없으면 `none` 이다.
/// 렌더러(`style_resolver::resolve_single_border_style`)가 칠하지 않는 채우기와 같다.
/// HWPX `faceColor="none"` 은 파서가 이미 `FillType::None` 으로 읽지만(#1172), HWP 는
/// 단색 레코드로 남는다. `color_ref_to_css` 가 상위 바이트를 버리므로 이 판정이 없으면
/// '색 없음'이 흰색 단색으로 보인다.
///
/// 그러데이션·그림은 개체 속성 조회와 같은 `gradient`·`image` 로 알린다. `none` 으로 알리면
/// 읽은 속성을 그대로 다시 쓰는 호출이 채우기를 지운다(`create_border_fill_from_json`).
pub(crate) fn fill_json_values(
    fill: &crate::model::style::Fill,
) -> (&'static str, String, String, i32) {
    use crate::model::style::{FillType, HatchStyle};
    match (&fill.fill_type, &fill.solid) {
        (FillType::Solid, Some(s)) => {
            let no_fill = s.hatch().is_none()
                && crate::model::color::opaque_rgb(s.background_color).is_none();
            (
                if no_fill { "none" } else { "solid" },
                color_ref_to_css(s.background_color),
                color_ref_to_css(s.pattern_color),
                s.pattern_type,
            )
        }
        // 무늬 없음은 -1이다. 0은 가로줄이라, 조회값을 되쓰며 fillType 만 solid 로
        // 바꾸는 호출이 가로줄을 저장하게 된다 (#8978).
        (FillType::Gradient, _) => (
            "gradient",
            "#ffffff".to_string(),
            "#000000".to_string(),
            HatchStyle::NONE,
        ),
        (FillType::Image, _) => (
            "image",
            "#ffffff".to_string(),
            "#000000".to_string(),
            HatchStyle::NONE,
        ),
        _ => (
            "none",
            "#ffffff".to_string(),
            "#000000".to_string(),
            HatchStyle::NONE,
        ),
    }
}

/// 그림 채우기의 세부 값 JSON 조각(`,"image…"`). 도형 속성 조회가 쓴다.
pub(crate) fn image_fill_json(image: &crate::model::style::ImageFill) -> String {
    let (bright, contrast) = image.display_brightness_contrast();
    // HWPX TOTAL(크기에 맞추어)은 HWP의 크기에 맞추어와 같은 항목으로 알린다.
    let fill_mode = match image.fill_mode {
        crate::model::style::ImageFillMode::Total => crate::model::style::ImageFillMode::FitToSize,
        mode => mode,
    };
    format!(
        ",\"imageBinDataId\":{},\"imageFillMode\":\"{}\",\"imageEffect\":{},\"imageBrightness\":{},\"imageContrast\":{}",
        image.bin_data_id,
        IMAGE_FILL_MODES
            .iter()
            .find(|(_, mode)| *mode == fill_mode)
            .map_or("tileAll", |(name, _)| name),
        image.effect,
        bright,
        contrast,
    )
}

/// [`image_fill_json`]의 값으로 그림 채우기를 만든다. `imageBinDataId`가 1 이상일 때만 만든다.
pub(crate) fn image_fill_from_json(json: &str) -> Option<crate::model::style::ImageFill> {
    let id = json_u32(json, "imageBinDataId").filter(|id| (1..=u16::MAX as u32).contains(id))?;
    let fill_mode = json_str(json, "imageFillMode")
        .and_then(|name| {
            IMAGE_FILL_MODES
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, mode)| *mode)
        })
        .unwrap_or_default();
    let byte = |key: &str| json_i32(json, key).unwrap_or(0).clamp(-100, 100) as i8;
    // 이진 FILL_INFO 순서: 첫 바이트가 화면 대비, 둘째가 화면 밝기다.
    Some(crate::model::style::ImageFill {
        fill_mode,
        brightness: byte("imageContrast"),
        contrast: byte("imageBrightness"),
        effect: json_i32(json, "imageEffect").unwrap_or(0).clamp(0, 3) as u8,
        bin_data_id: id as u16,
    })
}

/// 그림 채우기 유형 이름(채우기 JSON)과 모델 값.
pub(crate) const IMAGE_FILL_MODES: [(&str, crate::model::style::ImageFillMode); 18] = {
    use crate::model::style::ImageFillMode as M;
    [
        ("tileAll", M::TileAll),
        ("tileHorzTop", M::TileHorzTop),
        ("tileHorzBottom", M::TileHorzBottom),
        ("tileVertLeft", M::TileVertLeft),
        ("tileVertRight", M::TileVertRight),
        ("fitToSize", M::FitToSize),
        ("zoom", M::Zoom),
        ("total", M::Total),
        ("center", M::Center),
        ("centerTop", M::CenterTop),
        ("centerBottom", M::CenterBottom),
        ("leftCenter", M::LeftCenter),
        ("leftTop", M::LeftTop),
        ("leftBottom", M::LeftBottom),
        ("rightCenter", M::RightCenter),
        ("rightTop", M::RightTop),
        ("rightBottom", M::RightBottom),
        ("none", M::None),
    ]
};

// === HTML 파싱 유틸리티 함수 ===

/// chars 배열에서 pos부터 target 문자를 찾아 인덱스를 반환한다.
pub(crate) fn find_char(chars: &[char], start: usize, target: char) -> usize {
    for i in start..chars.len() {
        if chars[i] == target {
            return i;
        }
    }
    chars.len()
}

/// HTML에서 닫는 태그의 다음 위치를 찾는다 (중첩 고려).
/// ASCII 대소문자 무시 바이트 비교
pub(crate) fn ascii_starts_with_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if haystack.len() < needle.len() {
        return false;
    }
    haystack
        .iter()
        .zip(needle.iter())
        .all(|(h, n)| h.to_ascii_lowercase() == *n)
}

/// 바이트 인덱스 기반으로 닫는 태그를 찾는다 (parse_table_html 등 바이트 기반 파서 용).
/// start_pos는 바이트 인덱스이며, 반환값도 바이트 인덱스이다.
pub(crate) fn find_closing_tag(html: &str, start_pos: usize, tag_name: &str) -> usize {
    let bytes = html.as_bytes();
    let open_tag = format!("<{}", tag_name).to_lowercase().into_bytes();
    let close_tag = format!("</{}>", tag_name).to_lowercase().into_bytes();
    let len = bytes.len();

    let mut depth = 0;
    let mut pos = start_pos;

    while pos < len {
        if bytes[pos] == b'<' {
            // 닫는 태그 확인
            if ascii_starts_with_ci(&bytes[pos..], &close_tag) {
                depth -= 1;
                if depth <= 0 {
                    return pos + close_tag.len();
                }
                pos += close_tag.len();
                continue;
            }
            // 여는 태그 확인
            if ascii_starts_with_ci(&bytes[pos..], &open_tag) {
                depth += 1;
                pos += open_tag.len();
                continue;
            }
        }
        pos += 1;
    }

    len
}

/// char 인덱스 기반으로 닫는 태그를 찾는다 (parse_html_to_paragraphs 등 char 배열 기반 파서 용).
pub(crate) fn find_closing_tag_chars(chars: &[char], start_pos: usize, tag_name: &str) -> usize {
    let open_tag: Vec<char> = format!("<{}", tag_name).to_lowercase().chars().collect();
    let close_tag: Vec<char> = format!("</{}>", tag_name).to_lowercase().chars().collect();
    let len = chars.len();

    let mut depth = 0;
    let mut pos = start_pos;

    while pos < len {
        if chars[pos].to_lowercase().next() == Some('<') {
            // 닫는 태그 확인
            if pos + close_tag.len() <= len {
                let slice: String = chars[pos..pos + close_tag.len()].iter().collect();
                if slice.to_lowercase() == close_tag.iter().collect::<String>() {
                    depth -= 1;
                    if depth <= 0 {
                        return pos + close_tag.len();
                    }
                    pos += close_tag.len();
                    continue;
                }
            }
            // 여는 태그 확인
            if pos + open_tag.len() <= len {
                let slice: String = chars[pos..pos + open_tag.len()].iter().collect();
                if slice.to_lowercase() == open_tag.iter().collect::<String>() {
                    depth += 1;
                    pos += open_tag.len();
                    continue;
                }
            }
        }
        pos += 1;
    }

    len
}

/// HTML 태그의 style 속성에서 인라인 스타일 문자열을 추출한다.
pub(crate) fn parse_inline_style(tag: &str) -> String {
    let tag_lower = tag.to_lowercase();
    if let Some(style_start) = tag_lower.find("style=\"") {
        let after = &tag[style_start + 7..];
        if let Some(end) = after.find('"') {
            return after[..end].to_string();
        }
    }
    if let Some(style_start) = tag_lower.find("style='") {
        let after = &tag[style_start + 7..];
        if let Some(end) = after.find('\'') {
            return after[..end].to_string();
        }
    }
    String::new()
}

/// CSS 인라인 스타일에서 특정 속성의 값을 추출한다.
pub(crate) fn parse_css_value<'a>(css: &'a str, property: &str) -> Option<String> {
    let css = css.trim();
    // "property:" 또는 "property :" 패턴 검색
    for part in css.split(';') {
        let part = part.trim();
        if let Some(colon) = part.find(':') {
            let key = part[..colon].trim();
            if key == property {
                return Some(part[colon + 1..].trim().to_string());
            }
        }
    }
    None
}

/// pt/px 값 파싱 (예: "10.0pt", "12px", "14")
pub(crate) fn parse_pt_value(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.ends_with("pt") {
        s.trim_end_matches("pt").trim().parse().ok()
    } else if s.ends_with("px") {
        // px → pt (1px = 0.75pt at 96dpi)
        let px: f64 = s.trim_end_matches("px").trim().parse().ok()?;
        Some(px * 0.75)
    } else if s.ends_with("em") {
        // em → pt (1em ≈ 12pt 기본)
        let em: f64 = s.trim_end_matches("em").trim().parse().ok()?;
        Some(em * 12.0)
    } else {
        // 단위 없는 숫자 (pt로 간주)
        s.parse().ok()
    }
}

/// CSS 색상 문자열을 HWP BGR (0x00BBGGRR)로 변환한다.
pub(crate) fn css_color_to_hwp_bgr(css: &str) -> Option<u32> {
    let css = css.trim();
    if css.starts_with('#') {
        let hex = &css[1..];
        if hex.len() == 6 {
            let r = u32::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u32::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u32::from_str_radix(&hex[4..6], 16).ok()?;
            Some(r | (g << 8) | (b << 16))
        } else if hex.len() == 3 {
            let r = u32::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u32::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u32::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some(r | (g << 8) | (b << 16))
        } else {
            None
        }
    } else if css.starts_with("rgb") {
        // rgb(r, g, b) / rgba(r, g, b, a) 형식 — 브라우저는 알파 포함 색을
        // rgba()로 직렬화하므로 함께 처리한다.
        let open = css.find('(')?;
        let inner = css[open + 1..].trim_end_matches(')');
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() >= 3 {
            let r: u32 = parts[0].trim().parse().ok()?;
            let g: u32 = parts[1].trim().parse().ok()?;
            let b: u32 = parts[2].trim().parse().ok()?;
            // rgba()의 alpha=0(완전 투명)은 색 없음으로 처리
            if let Some(a_str) = parts.get(3) {
                let a: f64 = a_str.trim().parse().ok()?;
                if a <= 0.0 {
                    return None;
                }
            }
            Some(r | (g << 8) | (b << 16))
        } else {
            None
        }
    } else {
        // 색상 이름 (기본적인 것만)
        match css.trim() {
            "black" => Some(0x000000),
            "white" => Some(0xFFFFFF),
            "red" => Some(0x0000FF),
            "green" => Some(0x008000),
            "blue" => Some(0xFF0000),
            "yellow" => Some(0x00FFFF),
            _ => None,
        }
    }
}

/// HTML 엔티티를 디코딩한다.
pub(crate) fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&#160;", " ")
        .replace("&#xA0;", " ")
}

/// HTML 태그를 제거하고 텍스트만 추출한다.
pub(crate) fn html_strip_tags(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        if c == '<' {
            in_tag = true;
            continue;
        }
        if c == '>' {
            in_tag = false;
            continue;
        }
        if !in_tag {
            result.push(c);
        }
    }
    result
}

/// HTML을 플레인 텍스트로 변환한다 (태그 제거 + 엔티티 디코딩).
pub(crate) fn html_to_plain_text(html: &str) -> String {
    decode_html_entities(&html_strip_tags(html))
        .trim()
        .to_string()
}

/// 첫 여는 태그에서 이름이 일치하는 따옴표 속성의 값을 읽는다.
/// 다른 속성의 이름·값 안을 검색하지 않으며, 기존 따옴표 값 지원 범위를 유지한다.
pub(crate) fn html_quoted_attribute<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let bytes = tag.as_bytes();
    let mut pos = 0;
    while bytes.get(pos).is_some_and(u8::is_ascii_whitespace) {
        pos += 1;
    }
    if bytes.get(pos) != Some(&b'<') {
        return None;
    }
    pos += 1;
    // 태그 이름을 건너뛴다. ASCII 구분자에서만 자르므로 UTF-8 값의 byte 위치도 보존한다.
    while bytes
        .get(pos)
        .is_some_and(|b| !b.is_ascii_whitespace() && !matches!(b, b'>' | b'/'))
    {
        pos += 1;
    }
    loop {
        while bytes.get(pos).is_some_and(u8::is_ascii_whitespace) {
            pos += 1;
        }
        if matches!(bytes.get(pos), None | Some(b'>' | b'/')) {
            return None;
        }
        let name_start = pos;
        while bytes
            .get(pos)
            .is_some_and(|b| !b.is_ascii_whitespace() && !matches!(b, b'=' | b'>' | b'/'))
        {
            pos += 1;
        }
        let name_matches = tag[name_start..pos].eq_ignore_ascii_case(attr);
        while bytes.get(pos).is_some_and(u8::is_ascii_whitespace) {
            pos += 1;
        }
        if bytes.get(pos) != Some(&b'=') {
            if name_matches {
                return None;
            }
            continue;
        }
        pos += 1;
        while bytes.get(pos).is_some_and(u8::is_ascii_whitespace) {
            pos += 1;
        }
        if let Some(&quote @ (b'\'' | b'"')) = bytes.get(pos) {
            pos += 1;
            let value_start = pos;
            while bytes.get(pos).is_some_and(|b| *b != quote) {
                pos += 1;
            }
            bytes.get(pos)?;
            let value_end = pos;
            pos += 1;
            if name_matches {
                return Some(&tag[value_start..value_end]);
            }
        } else {
            // 따옴표 없는 값도 한 속성으로 건너뛰어 뒤의 유효한 속성을 읽는다.
            while bytes
                .get(pos)
                .is_some_and(|b| !b.is_ascii_whitespace() && *b != b'>')
            {
                pos += 1;
            }
            if name_matches {
                return None;
            }
        }
    }
}

/// HTML 태그에서 숫자 속성값을 추출한다.
pub(crate) fn parse_html_attr_f64(tag: &str, attr: &str) -> Option<f64> {
    let val_str = html_quoted_attribute(tag, attr)?.trim();
    // 한글은 `width="97pt"` 로 낸다 — pt 를 px 로 읽으면 그림이 25% 작아진다.
    // "200px"·"200" → 200.0, "97pt" → 129.3(px), "2cm"·"20mm" 도 px 로 환산.
    let (num_str, factor) = if let Some(v) = val_str.strip_suffix("pt") {
        (v, 96.0 / 72.0)
    } else if let Some(v) = val_str.strip_suffix("cm") {
        (v, 96.0 / 2.54)
    } else if let Some(v) = val_str.strip_suffix("mm") {
        (v, 96.0 / 25.4)
    } else if let Some(v) = val_str.strip_suffix("in") {
        (v, 96.0)
    } else {
        (val_str.trim_end_matches("px"), 1.0)
    };
    num_str.trim().parse::<f64>().ok().map(|n| n * factor)
}

/// HTML 태그에서 정수 속성값을 추출한다 (colspan="3" 등).
pub(crate) fn parse_html_attr_u16(tag: &str, attr: &str) -> Option<u16> {
    parse_html_attr_f64(tag, attr).map(|v| v as u16)
}

/// CSS dimension 값을 pt로 파싱한다 (width, height 등).
/// "38.50pt" → 38.5, "100px" → 75.0, "2cm" → 56.69
pub(crate) fn parse_css_dimension_pt(css: &str, property: &str) -> f64 {
    if let Some(val) = parse_css_value(css, property) {
        let val = val.trim();
        if val.ends_with("pt") {
            val.trim_end_matches("pt")
                .trim()
                .parse::<f64>()
                .unwrap_or(0.0)
        } else if val.ends_with("px") {
            val.trim_end_matches("px")
                .trim()
                .parse::<f64>()
                .unwrap_or(0.0)
                * 0.75
        } else if val.ends_with("cm") {
            val.trim_end_matches("cm")
                .trim()
                .parse::<f64>()
                .unwrap_or(0.0)
                * 28.3465
        } else if val.ends_with("mm") {
            val.trim_end_matches("mm")
                .trim()
                .parse::<f64>()
                .unwrap_or(0.0)
                * 2.83465
        } else if val.ends_with("in") {
            val.trim_end_matches("in")
                .trim()
                .parse::<f64>()
                .unwrap_or(0.0)
                * 72.0
        } else if val.ends_with('%') {
            0.0 // 백분율은 무시
        } else {
            // 단위 없는 숫자 → pt로 간주
            val.parse::<f64>().unwrap_or(0.0)
        }
    } else {
        0.0
    }
}

/// CSS padding 축약형/개별 값을 파싱하여 [left, right, top, bottom] (pt)로 반환한다.
pub(crate) fn parse_css_padding_pt(css: &str) -> [f64; 4] {
    let mut result = [0.0f64; 4]; // left, right, top, bottom

    // 축약형 padding: "1.41pt 5.10pt" 또는 "5pt" 또는 "5pt 10pt 5pt 10pt"
    if let Some(val) = parse_css_value(css, "padding") {
        let parts: Vec<f64> = val
            .split_whitespace()
            .map(|p| parse_single_dimension_pt(p))
            .collect();
        match parts.len() {
            1 => {
                result = [parts[0]; 4];
            }
            2 => {
                // top/bottom, left/right
                result = [parts[1], parts[1], parts[0], parts[0]];
            }
            3 => {
                // top, left/right, bottom
                result = [parts[1], parts[1], parts[0], parts[2]];
            }
            4 => {
                // top, right, bottom, left
                result = [parts[3], parts[1], parts[0], parts[2]];
            }
            _ => {}
        }
    }

    // 개별 방향 오버라이드
    if let Some(v) = parse_css_value(css, "padding-left") {
        result[0] = parse_single_dimension_pt(&v);
    }
    if let Some(v) = parse_css_value(css, "padding-right") {
        result[1] = parse_single_dimension_pt(&v);
    }
    if let Some(v) = parse_css_value(css, "padding-top") {
        result[2] = parse_single_dimension_pt(&v);
    }
    if let Some(v) = parse_css_value(css, "padding-bottom") {
        result[3] = parse_single_dimension_pt(&v);
    }

    result
}

/// 단일 CSS 치수 값을 pt로 변환한다.
pub(crate) fn parse_single_dimension_pt(s: &str) -> f64 {
    let s = s.trim();
    if s.ends_with("pt") {
        s.trim_end_matches("pt")
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
    } else if s.ends_with("px") {
        s.trim_end_matches("px")
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
            * 0.75
    } else if s.ends_with("cm") {
        s.trim_end_matches("cm")
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
            * 28.3465
    } else if s.ends_with("mm") {
        s.trim_end_matches("mm")
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
            * 2.83465
    } else if s.ends_with("in") {
        s.trim_end_matches("in")
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
            * 72.0
    } else {
        s.parse::<f64>().unwrap_or(0.0)
    }
}

/// CSS border 축약형 ("solid #000000 0.28pt" 등)을 파싱한다.
/// 반환값: (width_pt, color_bgr, style: 0=none,1=solid,2=dashed,3=dotted,4=double)
pub(crate) fn parse_css_border_shorthand(val: &str) -> (f64, u32, u8) {
    let val = val.trim();
    if val == "none" || val == "0" || val.is_empty() {
        return (0.0, 0, 0);
    }

    // rgb()/rgba() 안에 공백이 있으면(예: "rgb(255, 0, 0)") 단순 split_whitespace가
    // 색상 토큰을 여러 조각으로 쪼개버리므로, 괄호 내부의 공백은 보존한 채로 분리한다.
    let mut parts: Vec<String> = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in val.chars() {
        match ch {
            '(' => {
                depth += 1;
                cur.push(ch);
            }
            ')' => {
                depth -= 1;
                cur.push(ch);
            }
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    parts.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    let mut width_pt = 0.0f64;
    let mut color: u32 = 0; // black
    let mut style: u8 = 1; // solid

    for part in &parts {
        let p = part.trim();
        // 스타일 키워드
        match p {
            "solid" => {
                style = 1;
                continue;
            }
            "dashed" => {
                style = 2;
                continue;
            }
            "dotted" => {
                style = 3;
                continue;
            }
            "double" => {
                style = 4;
                continue;
            }
            "none" => {
                style = 0;
                continue;
            }
            "hidden" => {
                style = 0;
                continue;
            }
            // CSS 표준 border-width 키워드 (브라우저 기준 thin=1px, medium=3px, thick=5px)
            "thin" => {
                width_pt = 0.75; // 1px
                continue;
            }
            "medium" => {
                width_pt = 2.25; // 3px
                continue;
            }
            "thick" => {
                width_pt = 3.75; // 5px
                continue;
            }
            _ => {}
        }
        // 색상 (#hex 또는 rgb())
        if p.starts_with('#') || p.starts_with("rgb") {
            if let Some(c) = css_color_to_hwp_bgr(p) {
                color = c;
            }
            continue;
        }
        // 치수 값
        let dim = parse_single_dimension_pt(p);
        if dim > 0.0 {
            width_pt = dim;
        }
    }

    (width_pt, color, style)
}

/// CSS border 두께(pt)를 HWP border width 인덱스로 변환한다.
/// HWP 스펙: width 값이 선 굵기 인덱스 (0: 0.1mm, 1: 0.12mm, 2: 0.15mm, 3: 0.2mm, 4: 0.25mm, 5: 0.3mm, 6: 0.4mm, 7: 0.5mm)
pub(crate) fn css_border_width_to_hwp(pt: f64) -> u8 {
    let mm = pt * 0.3528; // 1pt ≈ 0.3528mm
    if mm < 0.11 {
        0
    } else if mm < 0.14 {
        1
    } else if mm < 0.18 {
        2
    } else if mm < 0.23 {
        3
    } else if mm < 0.28 {
        4
    } else if mm < 0.35 {
        5
    } else if mm < 0.45 {
        6
    } else {
        7
    }
}

/// BorderLineType을 u8 값으로 변환한다.
pub(crate) fn border_line_type_to_u8_val(lt: crate::model::style::BorderLineType) -> u8 {
    use crate::model::style::BorderLineType;
    match lt {
        BorderLineType::None => 0,
        BorderLineType::Solid => 1,
        BorderLineType::Dash => 2,
        BorderLineType::Dot => 3,
        BorderLineType::DashDot => 4,
        BorderLineType::DashDotDot => 5,
        BorderLineType::LongDash => 6,
        BorderLineType::Circle => 7,
        BorderLineType::Double => 8,
        BorderLineType::ThinThickDouble => 9,
        BorderLineType::ThickThinDouble => 10,
        BorderLineType::ThinThickThinTriple => 11,
        BorderLineType::Wave => 12,
        BorderLineType::DoubleWave => 13,
        BorderLineType::Thick3D => 14,
        BorderLineType::Thick3DReverse => 15,
        BorderLineType::Thin3D => 16,
        BorderLineType::Thin3DReverse => 17,
    }
}

/// u8 값을 BorderLineType으로 변환한다.
pub(crate) fn u8_to_border_line_type(v: u8) -> crate::model::style::BorderLineType {
    use crate::model::style::BorderLineType;
    match v {
        0 => BorderLineType::None,
        1 => BorderLineType::Solid,
        2 => BorderLineType::Dash,
        3 => BorderLineType::Dot,
        4 => BorderLineType::DashDot,
        5 => BorderLineType::DashDotDot,
        6 => BorderLineType::LongDash,
        7 => BorderLineType::Circle,
        8 => BorderLineType::Double,
        9 => BorderLineType::ThinThickDouble,
        10 => BorderLineType::ThickThinDouble,
        11 => BorderLineType::ThinThickThinTriple,
        12 => BorderLineType::Wave,
        13 => BorderLineType::DoubleWave,
        14 => BorderLineType::Thick3D,
        15 => BorderLineType::Thick3DReverse,
        16 => BorderLineType::Thin3D,
        17 => BorderLineType::Thin3DReverse,
        _ => BorderLineType::None,
    }
}

/// 두 BorderFill이 동일한지 비교한다.
pub(crate) fn border_fills_equal(
    a: &crate::model::style::BorderFill,
    b: &crate::model::style::BorderFill,
) -> bool {
    if a.attr != b.attr {
        return false;
    }
    if a.center_line != b.center_line {
        return false;
    }
    if a.diagonal.diagonal_type != b.diagonal.diagonal_type {
        return false;
    }
    if a.diagonal.width != b.diagonal.width {
        return false;
    }
    if a.diagonal.color != b.diagonal.color {
        return false;
    }
    for i in 0..4 {
        if a.borders[i].line_type != b.borders[i].line_type {
            return false;
        }
        if a.borders[i].width != b.borders[i].width {
            return false;
        }
        if a.borders[i].color != b.borders[i].color {
            return false;
        }
    }
    // 채우기는 면 색뿐 아니라 무늬 종류·무늬 색, 그러데이션, 그림, 투명도까지 모두 같아야 한다.
    // 면 색만 비교하면 무늬만 바꾼 정의가 옛 정의로 재사용되어 칸 배경 무늬가 바뀌지 않는다.
    a.fill == b.fill
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::document::SectionDef;
    use crate::model::footnote::Footnote;
    use crate::model::image::Picture;
    use crate::model::page::ColumnDef;
    use crate::model::shape::TextWrap;

    /// `write_json_base64` 는 "이스케이프를 건너뛰어도 같은 출력"이라는 전제로 스캔을
    /// 없앤 것이므로, 전제 자체를 옛 경로와의 차분으로 고정한다 (Task #3315).
    #[test]
    fn json_base64_matches_escaped_encoding_for_every_byte_value() {
        use base64::Engine;

        let all_bytes: Vec<u8> = (0..=255u8).collect();
        let cases: Vec<Vec<u8>> = vec![
            Vec::new(),
            vec![0x00],
            vec![b'"', b'\\', b'\n', b'\r', b'\t', 0x08, 0x0C],
            all_bytes.clone(),
            // 길이 % 3 을 모두 훑어 패딩(`=`) 유무를 전부 통과시킨다.
            all_bytes[..255].to_vec(),
            all_bytes[..254].to_vec(),
            all_bytes[..253].to_vec(),
        ];

        for bytes in cases {
            let mut actual = String::new();
            write_json_base64(&mut actual, &bytes);

            let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
            let expected = format!("\"{}\"", json_escape(&encoded));

            assert_eq!(actual, expected, "len={}", bytes.len());
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(actual.trim_matches('"'))
                .expect("base64 왕복");
            assert_eq!(decoded, bytes);
        }
    }

    #[test]
    fn navigable_text_len_counts_trailing_footnote_marker() {
        let para = Paragraph {
            text: "abc".to_string(),
            char_offsets: vec![0, 1, 2],
            controls: vec![Control::Footnote(Box::default())],
            ..Default::default()
        };

        assert_eq!(find_control_text_positions(&para), vec![3]);
        assert_eq!(navigable_text_len(&para), 4);
    }

    #[test]
    fn logical_positions_ignore_section_and_column_controls() {
        let para = Paragraph {
            text: "  ".to_string(),
            char_offsets: vec![24, 25],
            controls: vec![
                Control::SectionDef(Box::default()),
                Control::ColumnDef(ColumnDef::default()),
                Control::Footnote(Box::default()),
                Control::Footnote(Box::default()),
            ],
            ..Default::default()
        };

        assert_eq!(find_control_text_positions(&para), vec![0, 0, 0, 2]);
        assert_eq!(find_logical_control_positions(&para), vec![0, 0, 0, 3]);
        assert_eq!(logical_paragraph_length(&para), 4);
        assert_eq!(navigable_text_len(&para), 4);
    }

    #[test]
    fn logical_positions_do_not_double_count_control_only_fallback() {
        let mut first_picture = Picture::default();
        first_picture.common.treat_as_char = true;
        let mut second_picture = Picture::default();
        second_picture.common.treat_as_char = true;

        let para = Paragraph {
            text: String::new(),
            char_offsets: vec![],
            controls: vec![
                Control::SectionDef(Box::<SectionDef>::default()),
                Control::ColumnDef(ColumnDef::default()),
                Control::Picture(Box::new(first_picture)),
                Control::Picture(Box::new(second_picture)),
            ],
            ..Default::default()
        };

        assert_eq!(find_control_text_positions(&para), vec![0, 0, 0, 0]);
        assert_eq!(find_logical_control_positions(&para), vec![0, 0, 0, 1]);
        assert_eq!(logical_paragraph_length(&para), 2);
        assert_eq!(navigable_text_len(&para), 2);
    }

    #[test]
    fn logical_positions_skip_non_tac_picture_controls() {
        let mut tac_picture = Picture::default();
        tac_picture.common.treat_as_char = true;
        let mut topbottom_picture = Picture::default();
        topbottom_picture.common.treat_as_char = false;
        topbottom_picture.common.text_wrap = TextWrap::TopAndBottom;

        let para = Paragraph {
            text: String::new(),
            char_offsets: vec![],
            controls: vec![
                Control::SectionDef(Box::<SectionDef>::default()),
                Control::ColumnDef(ColumnDef::default()),
                Control::Picture(Box::new(topbottom_picture)),
                Control::Picture(Box::new(tac_picture)),
            ],
            ..Default::default()
        };

        assert_eq!(find_control_text_positions(&para), vec![0, 0, 0, 0]);
        assert_eq!(find_logical_control_positions(&para), vec![0, 0, 0, 0]);
        assert_eq!(logical_paragraph_length(&para), 1);
        assert_eq!(navigable_text_len(&para), 1);
    }
}

/// 셀 경로 한 단계가 가리키는 문단 목록. 표의 칸, 글상자, 캡션, 머리말·꼬리말, 각주·미주를 짚는다.
///
/// 표와 도형의 캡션은 셀 65534, 그림 캡션은 셀 0이다.
pub(crate) fn step_paragraphs(control: &Control, cell: usize) -> Option<&[Paragraph]> {
    let caption = cell == crate::document_core::TABLE_CAPTION_CELL_SENTINEL;
    let paragraphs = match control {
        Control::Table(table) if caption => &table.caption.as_ref()?.paragraphs,
        Control::Table(table) => &table.cells.get(cell)?.paragraphs,
        Control::Shape(shape) if caption => {
            &crate::document_core::DocumentCore::shape_caption_ref(shape)?.paragraphs
        }
        Control::Shape(shape) => &get_textbox_at(shape, cell)?.paragraphs,
        _ if cell != 0 => return None,
        Control::Picture(picture) => &picture.caption.as_ref()?.paragraphs,
        Control::Footnote(note) => &note.paragraphs,
        Control::Endnote(note) => &note.paragraphs,
        _ => control.header_footer_paragraphs()?,
    };
    Some(paragraphs)
}

/// 양식이 놓일 수 있는 문단 목록과 그 셀 번호를 읽는 순서로 준다.
///
/// 바탕쪽은 구역 정의 컨트롤의 단계로 짚고, 셀 번호가 그 구역의 바탕쪽 순번이다. 컨트롤에
/// 든 사본이 아니라 화면이 쓰는 `section`의 바탕쪽을 준다.
pub(crate) fn form_hosts<'a>(
    section: &'a crate::model::document::Section,
    control: &'a Control,
) -> Vec<(usize, FormArea, &'a [Paragraph])> {
    let one = |cell, area| step_paragraphs(control, cell).map(|own| (cell, area, own));
    let caption = || {
        one(
            crate::document_core::TABLE_CAPTION_CELL_SENTINEL,
            FormArea::Caption,
        )
    };
    match control {
        Control::Table(table) => (caption().into_iter())
            .chain((0..table.cells.len()).filter_map(|cell| one(cell, FormArea::Cell)))
            .collect(),
        // 묶음은 글상자를 여러 개 가질 수 있다.
        Control::Shape(_) => (caption().into_iter())
            .chain((0..).map_while(|nth| one(nth, FormArea::TextBox)))
            .collect(),
        Control::Picture(_) => one(0, FormArea::Caption).into_iter().collect(),
        Control::Header(_) | Control::Footer(_) | Control::Footnote(_) | Control::Endnote(_) => {
            one(0, FormArea::Outside).into_iter().collect()
        }
        Control::SectionDef(_) => (section.section_def.master_pages.iter().enumerate())
            .map(|(slot, master)| (slot, FormArea::Outside, master.paragraphs.as_slice()))
            .collect(),
        _ => Vec::new(),
    }
}

/// 양식을 바로 담은 문단 목록의 종류.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FormArea {
    Cell,
    TextBox,
    Caption,
    /// 머리말·꼬리말·바탕쪽·각주·미주. 본문 캐럿을 둘 수 없다.
    Outside,
}
