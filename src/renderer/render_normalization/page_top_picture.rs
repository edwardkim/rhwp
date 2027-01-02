//! 다음 쪽으로 넘어간 자리차지 그림의 음수 세로 오프셋을 렌더 사본에서 0 으로 읽는다.
//!
//! 글 없는 host 가 새 쪽을 열고 그 줄이 그림 띠에 흡수돼 저장되면(`segment_width = 0`), 다음 문단의
//! 저장 줄이 `host 줄 + 그림 높이` 인지 `host 줄 + 오프셋 + 그림 높이` 인지로 그림 위끝을 알 수 있다.
//! 앞이면 한/글은 그림을 쪽 본문 위끝에 놓았고 오프셋은 앞 쪽에서 소비됐다. 문서 이슈 #785 122쪽:
//! 오프셋 −1557, 높이 14400, 다음 줄 14400 — 한/글 2020 Print 의 그림 위끝도 본문 위끝이다.

use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{TextWrap, VertAlign, VertRelTo};

/// 오프셋이 앞 쪽에서 소비된 그림 host 문단의 색인.
pub(crate) fn hosts(paragraphs: &[Paragraph]) -> impl Iterator<Item = usize> + '_ {
    paragraphs
        .windows(3)
        .enumerate()
        .filter(|(_, group)| offset_was_consumed(&group[0], &group[1], &group[2]))
        .map(|(index, _)| index + 1)
}

fn offset_was_consumed(previous: &Paragraph, para: &Paragraph, next: &Paragraph) -> bool {
    let ([Control::Picture(picture)], [line], Some(before), Some(after)) = (
        para.controls.as_slice(),
        para.line_segs.as_slice(),
        previous.line_segs.last(),
        next.line_segs.first(),
    ) else {
        return false;
    };
    let common = &picture.common;
    let stored = |line: &LineSeg| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0;
    let Ok(height) = i32::try_from(common.height) else {
        return false;
    };
    !common.treat_as_char
        && picture.caption.is_none()
        && common.text_wrap == TextWrap::TopAndBottom
        && common.vert_rel_to == VertRelTo::Para
        && common.vert_align == VertAlign::Top
        && crate::renderer::float_placement::signed_hwpunit(common.vertical_offset) < 0
        && para.text.trim().is_empty()
        && [before, line, after].into_iter().all(stored)
        && line.segment_width == 0
        && line.vertical_pos < before.vertical_pos
        && after.vertical_pos - line.vertical_pos
            == height + i32::from(common.margin.top) + i32::from(common.margin.bottom)
}

/// [`hosts`] 가 고른 문단의 그림을 문단 위끝에 둔다.
pub(crate) fn place_at_origin(para: &mut Paragraph) {
    if let [Control::Picture(picture)] = para.controls.as_mut_slice() {
        picture.common.vertical_offset = 0;
    }
}
