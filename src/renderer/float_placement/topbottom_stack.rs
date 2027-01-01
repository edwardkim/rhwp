//! 글이 있는 칸 문단에 달린 자리차지 그림 여럿의 겹침 없는 자리를 측정·정렬·배치가 함께 쓴다.

use crate::model::{
    control::Control,
    paragraph::{LineSeg, Paragraph},
    shape::{TextWrap, VertAlign, VertRelTo},
};

pub(crate) struct CellTextHostTopBottomStack {
    /// 그림을 가진 문단의 번호.
    pub host_para: usize,
    /// (control 번호, 칸 내용 위끝 기준 그림 위끝 HWPUNIT).
    pub tops_hu: Vec<(usize, i32)>,
    /// 칸 내용 위끝부터 글줄·그림 가운데 가장 아래 끝까지(HWPUNIT).
    pub extent_hu: i32,
}

impl CellTextHostTopBottomStack {
    pub(crate) fn top_hu(&self, para: usize, control: usize) -> Option<i32> {
        self.tops_hu
            .iter()
            .find(|(index, _)| para == self.host_para && *index == control)
            .map(|(_, top)| *top)
    }
}

/// 칸의 유일한 문단이 한 줄과 겹침을 허용하지 않는 문단 기준 자리차지 그림 둘 이상을 가지면,
/// 그림은 문단 위끝에서 자기 양수 세로 오프셋 자리에 놓이고 먼저 놓인 그림과 겹치면 그 아래로
/// 내려간다. 음수 오프셋은 문단 위로 올라가지 않는다. 칸 내용의 끝은 가장 아래 그림 바닥이다.
///
/// 가로로 떨어져 나란히 놓인 그림은 서로 밀지 않는다(#6761). 캡션·바깥 여백·글자처럼 취급·
/// 다른 배치·재조판 줄은 각자의 기존 계약에 남긴다.
///
/// 글자 없는 문단은 그림 하나여도 같은 규칙이다. 다만 저장 줄이 쌓인 그림의 바닥에 있거나 그
/// 띠 안의 폭 없는 줄이어야 한다. 두 경우 모두 칸의 선언 높이보다 그림이 크면 칸이 그림을 따라간다.
/// 그 아래로 글줄 문단이 저장 사다리로 이어지면 칸 내용의 끝은 마지막 글줄이다.
pub(crate) fn cell_text_host_topbottom_stack(
    paragraphs: &[Paragraph],
) -> Option<CellTextHostTopBottomStack> {
    cell_opening_topbottom_stack(paragraphs).or_else(|| cell_tail_picture_below_text(paragraphs))
}

/// 글줄 사다리의 마지막 문단에 달린 자리차지 그림 하나가 모든 글줄 아래에 놓이는 칸.
///
/// 그림은 자기 문단의 첫 줄에서 세로 오프셋만큼 내려간 자리에 놓이고 음수 오프셋은 문단 위로
/// 올라가지 않는다. 칸 내용의 끝은 그림 바닥이며 한/글은 그 높이로 칸 세로 정렬을 한다
/// (식중독 안전관리 보고서 한컴 2020 Print 262쪽: 문단 7020 + 그림 17933, 오프셋 -35064.
/// 266쪽: 문단 6240 + 오프셋 3859 + 그림 13866, 글줄 끝 9360).
///
/// 글 있는 문단은 자기 글줄이 모두 그림 위에 있어야 하고, 글자 없는 문단은 폭 없는 줄이 그림
/// 띠 안에 있어야 한다. 그림이 글줄을 밀었거나 글줄과 겹치는 칸은 기존 계약에 남긴다.
fn cell_tail_picture_below_text(paragraphs: &[Paragraph]) -> Option<CellTextHostTopBottomStack> {
    let (para, before) = paragraphs.split_last()?;
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let common = &picture.common;
    if common.treat_as_char
        || !common.flow_with_text
        || common.allow_overlap
        || picture.caption.is_some()
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || common.margin.top != 0
        || common.margin.bottom != 0
        || before.iter().any(|para| !para.controls.is_empty())
        || !before.iter().any(|para| !para.text.trim().is_empty())
        || !crate::renderer::cell_vpos_ladder_is_intact(paragraphs)
        || paragraphs.iter().any(|para| {
            para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
                || para.line_segs.is_empty()
                || para.line_segs.iter().any(|line| {
                    line.line_height <= 0 || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                })
        })
    {
        return None;
    }
    let line_end = |line: &LineSeg| i64::from(line.vertical_pos) + i64::from(line.line_height);
    let height = i64::from(super::signed_hwpunit(common.height));
    let origin = i64::from(para.line_segs.first()?.vertical_pos);
    let top = origin + i64::from(super::signed_hwpunit(common.vertical_offset)).max(0);
    let bottom = top + height;
    let before_end = before
        .iter()
        .flat_map(|para| &para.line_segs)
        .map(line_end)
        .max()?;
    let clears_text = if para.text.trim().is_empty() {
        matches!(para.line_segs.as_slice(), [line] if line.segment_width == 0
            && line_end(line) <= bottom)
    } else {
        para.line_segs.iter().all(|line| line_end(line) <= top)
    };
    if height <= 0 || origin < before_end || !clears_text {
        return None;
    }
    Some(CellTextHostTopBottomStack {
        host_para: before.len(),
        tops_hu: vec![(0, i32::try_from(top).ok()?)],
        extent_hu: i32::try_from(bottom).ok()?,
    })
}

fn cell_opening_topbottom_stack(paragraphs: &[Paragraph]) -> Option<CellTextHostTopBottomStack> {
    let (para, rest) = paragraphs.split_first()?;
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let blank_host = para.text.trim().is_empty();
    // 뒤 문단은 글자 없는 그림 문단 아래에서 저장 사다리를 그대로 잇는 글줄이어야 한다.
    if !rest.is_empty()
        && (!blank_host
            || !crate::renderer::cell_vpos_ladder_is_intact(paragraphs)
            || rest.iter().any(|para| {
                !para.controls.is_empty()
                    || para.stored_text_partition_is_dirty()
                    || para.cell_format_vpos_dirty
                    || para.line_segs.is_empty()
                    || para
                        .line_segs
                        .iter()
                        .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
            }))
    {
        return None;
    }
    if para.text.contains(['\r', '\n'])
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || (!blank_host && line.vertical_pos != 0)
        || line.line_height <= 0
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
    {
        return None;
    }
    let pictures = para
        .controls
        .iter()
        .filter(|control| matches!(control, Control::Picture(_)))
        .count();
    if pictures < if blank_host { 1 } else { 2 } {
        return None;
    }
    // (x0, x1, y0, y1)
    let mut placed: Vec<(i64, i64, i64, i64)> = Vec::with_capacity(para.controls.len());
    let mut tops = Vec::with_capacity(para.controls.len());
    for (index, control) in para.controls.iter().enumerate() {
        let picture = match control {
            Control::Picture(picture) => picture,
            // 줄도 띠도 차지하지 않는 표식은 빈 호스트의 그림 자리를 바꾸지 않는다.
            Control::Bookmark(_)
            | Control::ColumnDef(_)
            | Control::Field(_)
            | Control::HiddenComment(_)
                if blank_host =>
            {
                continue;
            }
            _ => return None,
        };
        let common = &picture.common;
        if common.treat_as_char
            || !common.flow_with_text
            || common.allow_overlap
            || picture.caption.is_some()
            || common.text_wrap != TextWrap::TopAndBottom
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || common.margin.top != 0
            || common.margin.bottom != 0
            || common.margin.left != 0
            || common.margin.right != 0
        {
            return None;
        }
        let width = i64::from(super::signed_hwpunit(common.width));
        let height = i64::from(super::signed_hwpunit(common.height));
        if width <= 0 || height <= 0 {
            return None;
        }
        let x0 = i64::from(super::signed_hwpunit(common.horizontal_offset));
        let x1 = x0 + width;
        let mut y0 = i64::from(super::signed_hwpunit(common.vertical_offset)).max(0);
        while let Some(lower) = placed
            .iter()
            .filter(|&&(px0, px1, py0, py1)| x0 < px1 && px0 < x1 && y0 < py1 && py0 < y0 + height)
            .map(|&(_, _, _, py1)| py1)
            .max()
        {
            y0 = lower;
        }
        placed.push((x0, x1, y0, y0 + height));
        tops.push((index, i32::try_from(y0).ok()?));
    }
    let picture_end = placed.iter().map(|&(_, _, _, bottom)| bottom).max()?;
    let line_top = i64::from(line.vertical_pos);
    let line_end = line_top + i64::from(line.line_height);
    if blank_host {
        // 저장 줄이 쌓인 그림의 바닥에서 시작하거나(그림이 줄을 밀었다), 폭 없는 줄이 그림 띠
        // 안에 들어 있을 때만 한컴의 저장 배치가 이 쌓기와 같다.
        let pushed = line_top == picture_end;
        let covered = line.segment_width == 0
            && line_top >= 0
            && line_end <= picture_end
            && rest.first().is_none_or(|next| {
                next.line_segs
                    .first()
                    .is_some_and(|line| i64::from(line.vertical_pos) == picture_end)
            });
        if !pushed && !covered {
            return None;
        }
    }
    let rest_end = rest
        .iter()
        .flat_map(|para| &para.line_segs)
        .map(|line| i64::from(line.vertical_pos) + i64::from(line.line_height))
        .max()
        .unwrap_or(0);
    let extent = picture_end.max(line_end).max(rest_end);
    Some(CellTextHostTopBottomStack {
        host_para: 0,
        tops_hu: tops,
        extent_hu: i32::try_from(extent).ok()?,
    })
}
