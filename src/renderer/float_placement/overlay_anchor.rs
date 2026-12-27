//! 글 앞·뒤 개체의 문단 기준 세로 원점.

use crate::model::paragraph::Paragraph;
use crate::model::shape::{CommonObjAttr, TextWrap, VertAlign, VertRelTo};

/// 글 앞·뒤 개체가 달린 줄의 위치(이 조각의 첫 줄 기준 HWPUNIT). 첫 줄에 달렸으면 `None`이다.
///
/// 한/글은 문단 기준 세로 오프셋을 개체 control이 놓인 줄에서 잰다. 자리차지 개체의 #8435·#9396과
/// 같은 규칙이고, 글 앞·뒤 개체는 줄을 밀지 않으므로 저장 줄 위치를 그대로 쓴다.
/// `start_line`은 이 쪽(단)에 놓인 문단 조각의 첫 줄이다.
pub(crate) fn overlay_anchor_line_offset_hu(
    para: &Paragraph,
    common: &CommonObjAttr,
    control_index: usize,
    start_line: usize,
) -> Option<i32> {
    if common.treat_as_char
        || !matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
    {
        return None;
    }
    let line = crate::renderer::layout::control_line_seg_index(para, control_index)?;
    let rows = para.line_segs.get(start_line..=line)?;
    // 쪽·단이 바뀌어 줄 위치가 되감기면 같은 좌표축이 아니다.
    if rows
        .windows(2)
        .any(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
    {
        return None;
    }
    let offset = rows
        .last()?
        .vertical_pos
        .checked_sub(rows.first()?.vertical_pos)?;
    (offset > 0).then_some(offset)
}
