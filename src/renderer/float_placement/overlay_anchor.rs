//! 글 앞·뒤 개체의 문단 기준 세로 원점.

use crate::model::paragraph::Paragraph;
use crate::model::shape::{CommonObjAttr, TextWrap, VertAlign, VertRelTo};

/// 글 앞·뒤 개체가 달린 줄의 위치(이 조각의 첫 줄 기준 HWPUNIT). 첫 줄에 달렸으면 `None`이다.
///
/// 한/글은 문단 기준 세로 오프셋을 개체 control이 놓인 줄에서 잰다. 자리차지 개체의 #8435·#9396과
/// 같은 규칙이고, 글 앞·뒤 개체는 줄을 밀지 않으므로 저장 줄 위치를 그대로 쓴다.
/// 앞 쪽에 남은 어울림 개체는 되감긴 줄이 이어질 자리에서 잰다.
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
            TextWrap::InFrontOfText | TextWrap::BehindText | TextWrap::Square
        )
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
    {
        return None;
    }
    let line = crate::renderer::layout::control_line_seg_index(para, control_index)?;
    let rows = para.line_segs.get(start_line..=line)?;
    if common.text_wrap == TextWrap::Square {
        // 어울림 개체는 달린 줄만 다음 쪽으로 되감기고 개체가 앞 쪽에 남은 때만 여기서 잰다. 그 줄은
        // 앞 줄이 끝난 자리에서 시작한다(문서 이슈 #800 3쪽: 용지 아래로 내려가 인쇄되지 않는다).
        let [.., previous, own] = rows else {
            return None;
        };
        let end = previous
            .vertical_pos
            .checked_add(previous.line_height)?
            .checked_add(previous.line_spacing)?;
        return (own.vertical_pos < previous.vertical_pos)
            .then(|| end.checked_sub(rows[0].vertical_pos))
            .flatten();
    }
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
