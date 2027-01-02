//! 콘텐츠 높이 측정 모듈
//!
//! 페이지네이션 전에 각 콘텐츠의 실제 렌더링 높이를 측정한다.
//! LayoutEngine과 동일한 계산 로직을 사용하여 정확한 높이를 산출한다.

mod reflow_cell_frames;
mod rowspan_block;
mod table_wrapper;
pub(crate) use table_wrapper::{
    sole_nested_table_in_paragraph, unrestricted_wrapper_frame,
    unstored_tac_wrapper_shares_anchor_line, whole_table_frame_height,
    wrapper_owns_paint_or_horizontal_frame, TableWrapperVerticalFrame,
};

use super::composer::{compose_paragraph, ComposedParagraph, SingleLineOverflowCache};
use super::float_placement::signed_hwpunit;
use super::style_resolver::ResolvedStyleSet;
use super::{hwpunit_to_px, DEFAULT_DPI};
use crate::model::control::Control;
use crate::model::footnote::{Footnote, FootnoteShape};
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{
    Caption, CommonObjAttr, HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo,
};
use crate::model::table::{Table, TablePageBreak};

/// 가운데/아래 정렬과 별도의 최소 높이를 소유한 셀은 투명 래퍼가 아니다.
/// 이 경우 측정과 배치 모두 외곽 셀을 보존하고 일반 셀의 실제 정렬을 소비한다.
pub(crate) fn single_table_wrapper_has_vertical_alignment_space(
    table: &Table,
    nested: &Table,
) -> bool {
    let [cell] = table.cells.as_slice() else {
        return false;
    };
    if cell.vertical_align == crate::model::table::VerticalAlign::Top {
        return false;
    }
    let padding = cell.effective_padding(&table.padding);
    let content_height = i64::from(signed_hwpunit(nested.common.height).max(0))
        + i64::from(nested.outer_margin_top.max(0))
        + i64::from(nested.outer_margin_bottom.max(0))
        + i64::from(padding.top.max(0))
        + i64::from(padding.bottom.max(0));
    i64::from(signed_hwpunit(cell.height)) > content_height
}

pub(crate) fn transparent_table_wrapper_child<'a>(
    table: &'a Table,
    styles: &ResolvedStyleSet,
) -> Option<&'a Table> {
    if wrapper_owns_paint_or_horizontal_frame(table, styles)
        || table_wrapper::wrapper_owns_row_fragment_frame(table, styles)
    {
        return None;
    }
    let [cell] = table.cells.as_slice() else {
        return None;
    };
    let [para] = cell.paragraphs.as_slice() else {
        return None;
    };
    if table.row_count != 1
        || table.col_count != 1
        || para
            .text
            .chars()
            .any(|ch| !ch.is_whitespace() && ch != '\r' && ch != '\n')
    {
        return None;
    }
    let nested = sole_nested_table_in_paragraph(para)?;
    if unrestricted_wrapper_frame(table, nested, DEFAULT_DPI).is_none()
        && single_table_wrapper_has_vertical_alignment_space(table, nested)
    {
        return None;
    }
    Some(nested)
}

/// Whole placement keeps the unwrapped row metrics intact and folds each
/// enclosing frame around them. Split placement continues to own row cuts.
pub(crate) fn unwrapped_table_whole_height(
    table: &Table,
    measured: f64,
    dpi: f64,
    styles: &ResolvedStyleSet,
) -> f64 {
    let Some(nested) = transparent_table_wrapper_child(table, styles) else {
        return measured;
    };
    TableWrapperVerticalFrame::new(table, nested, dpi, true)
        .height(unwrapped_table_whole_height(nested, measured, dpi, styles))
}

/// 칸 문단의 어울림 표가 저장 문단 위끝에서 자기 세로 오프셋만큼 내려온 자리에 놓이는가.
/// 글과 나란한 어울림 그림이 있는 칸(`beside_picture`)은 뒤 저장 줄까지 닫히는 표를 모두 받고,
/// 그 밖의 칸은 호스트 글줄 아래에서 시작해 칸을 닫는 표만 받는다.
pub(crate) fn stored_cell_square_table_offset(
    cell: &crate::model::table::Cell,
    para_idx: usize,
    beside_picture: bool,
) -> Option<i32> {
    let closes_cell = || {
        cell.paragraphs
            .iter()
            .skip(para_idx + 1)
            .all(|p| p.text.trim().is_empty() && p.controls.is_empty())
            && cell.paragraphs.get(para_idx).is_some_and(|para| {
                !para.stored_text_partition_is_dirty() && !para.cell_format_vpos_dirty
            })
    };
    (beside_picture || closes_cell())
        .then(|| stored_square_table_anchor_offset(cell, para_idx))
        .flatten()
}

/// A stored Square table fits between its host line and the next visible paragraph.
fn stored_square_table_anchor_offset(
    cell: &crate::model::table::Cell,
    para_idx: usize,
) -> Option<i32> {
    let para = cell.paragraphs.get(para_idx)?;
    let [Control::Table(table)] = para.controls.as_slice() else {
        return None;
    };
    let common = &table.common;
    let offset = signed_hwpunit(common.vertical_offset);
    let [host] = para.line_segs.as_slice() else {
        return None;
    };
    if common.treat_as_char
        || !common.flow_with_text
        || common.text_wrap != TextWrap::Square
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
        || signed_hwpunit(common.height) <= 0
        || host.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || host.line_height <= 0
        || offset < 0
        || i64::from(offset) > i64::from(host.line_height) + i64::from(host.line_spacing)
    {
        return None;
    }
    let Some(successor) = cell
        .paragraphs
        .iter()
        .skip(para_idx + 1)
        .find(|p| !p.text.trim().is_empty() || !p.controls.is_empty())
    else {
        // 칸을 닫는 표는 뒤 저장 줄로 확인할 수 없다. 표 위끝이 호스트 글줄 아래에서 시작하면
        // 오프셋은 이미 그 줄을 지나 문단 위끝에서 잰 값이다. 줄 끝에서 다시 내리면 한 줄만큼
        // 내려앉는다(문서 이슈 #348 28쪽: 줄 1200HU, 오프셋 1832HU, 위 여백 283HU, 한/글 2020
        // Print 첫 글줄 415.4px = 칸 글 위끝 376.1px + 28.2px + 표 안 첫 기준선).
        return (!para.text.trim().is_empty() && offset >= host.line_height).then_some(offset);
    };
    let next = successor.line_segs.first()?;
    let bottom = i64::from(host.vertical_pos)
        + i64::from(offset)
        + i64::from(common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    (next.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && next.line_height > 0
        && i64::from(next.vertical_pos) >= bottom)
        .then_some(offset)
}

/// 저장 `Square` 그림과 같은 세로 band에 있는 저장 텍스트 줄인지 판정한다.
fn stored_square_picture_adjacent_line(
    line_segs: &[LineSeg],
    object_top: i64,
    object_bottom: i64,
    object_left: i64,
    object_right: i64,
) -> bool {
    const POSITION_TOLERANCE_HU: i64 = 2;
    line_segs.iter().any(|candidate| {
        if candidate.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || candidate.segment_width <= 0
            || candidate.line_height <= 0
        {
            return false;
        }
        let line_top = i64::from(candidate.vertical_pos);
        let line_bottom = line_top + i64::from(candidate.line_height);
        if line_bottom <= object_top || line_top >= object_bottom {
            return false;
        }

        let mut same_line = line_segs.iter().filter(|seg| {
            seg.vertical_pos == candidate.vertical_pos
                && seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && seg.segment_width > 0
                && seg.line_height > 0
        });
        same_line.clone().any(|seg| {
            i64::from(seg.column_start) + i64::from(seg.segment_width)
                <= object_left + POSITION_TOLERANCE_HU
        }) || same_line
            .any(|seg| i64::from(seg.column_start) >= object_right - POSITION_TOLERANCE_HU)
    })
}

/// 저장 `Square` 그림의 anchor와 인접 텍스트를 연결하는 메타데이터를 반환한다.
///
/// 원본은 그림 anchor와 텍스트를 별도 문단에 두거나, 한 문단의 텍스트와 그림을
/// 함께 두면서 `LINE_SEG`의 좌우 경계를 저장한다. 두 형상 모두 그림의 물리 영역과
/// 겹치는 텍스트 줄이 그림의 좌우 경계에서 끝나거나 시작한다는 증거를 요구한다.
fn stored_square_picture_wrap_anchor_for_control(
    cell: &crate::model::table::Cell,
    para_idx: usize,
    control_idx: usize,
    target_para_idx: Option<usize>,
) -> Option<crate::renderer::pagination::WrapAnchorRef> {
    let para = cell.paragraphs.get(para_idx)?;
    let Control::Picture(picture) = para.controls.get(control_idx)? else {
        return None;
    };
    let common = &picture.common;
    if common.treat_as_char
        || !common.flow_with_text
        || !matches!(common.text_wrap, TextWrap::Square)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        // 셀 그림 배치는 문단/단 기준 모두 같은 셀 내부 영역을 받는다.
        // 단 기준 Left/Top의 저장 좌우 경계도 같은 오프셋으로 대조한다.
        // 다른 기준이나 정렬은 현재 경계 산식으로 판정하지 않는다.
        || !(matches!(common.horz_rel_to, HorzRelTo::Para)
            || (common.horz_rel_to == HorzRelTo::Column
                && common.horz_align == HorzAlign::Left
                && common.vert_align == VertAlign::Top))
        || common.width == 0
        || common.height == 0
    {
        return None;
    }

    let anchor = para.line_segs.iter().find(|seg| {
        seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && !seg.is_empty_segment()
            && seg.line_height > 0
    })?;
    let object_top = i64::from(anchor.vertical_pos)
        + i64::from(signed_hwpunit(common.vertical_offset))
        - i64::from(common.margin.top);
    let object_bottom = object_top
        + i64::from(common.height)
        + i64::from(common.margin.top)
        + i64::from(common.margin.bottom);
    let object_left =
        i64::from(signed_hwpunit(common.horizontal_offset)) - i64::from(common.margin.left);
    let object_right = object_left
        + i64::from(common.width)
        + i64::from(common.margin.left)
        + i64::from(common.margin.right);
    if object_bottom <= object_top || object_right <= object_left {
        return None;
    }

    let mut target = None;
    let mut previous_top = anchor.vertical_pos;
    for (candidate_idx, candidate) in cell.paragraphs.iter().enumerate().skip(para_idx) {
        let Some(first) = candidate
            .line_segs
            .iter()
            .find(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && seg.line_height > 0)
        else {
            break;
        };
        // A stored vpos reset starts another fragment, not a continuation of
        // this picture's wrap band even when its coordinates happen to match.
        if candidate_idx > para_idx
            && (first.vertical_pos < previous_top || i64::from(first.vertical_pos) >= object_bottom)
        {
            break;
        }
        previous_top = first.vertical_pos;
        if target_para_idx.is_none_or(|target_idx| target_idx == candidate_idx)
            && !candidate.text.trim().is_empty()
            && stored_square_picture_adjacent_line(
                &candidate.line_segs,
                object_top,
                object_bottom,
                object_left,
                object_right,
            )
        {
            target = Some(candidate_idx);
            break;
        }
    }
    let target = target?;

    let first_seg = para.line_segs.first()?;
    let result = crate::renderer::pagination::WrapAnchorRef {
        anchor_para_index: para_idx,
        anchor_cs: first_seg.column_start as i32,
        anchor_sw: first_seg.segment_width as i32,
        band_y_range: None,
        host_line_start: None,
    };
    if target_para_idx.is_some_and(|target_idx| target_idx != target) {
        return None;
    }
    Some(result)
}

/// 셀 문단에 적용할 저장 `Square` 그림 어울림 anchor를 찾는다.
pub(crate) fn stored_square_picture_wrap_anchor_for_para(
    cell: &crate::model::table::Cell,
    para_idx: usize,
) -> Option<crate::renderer::pagination::WrapAnchorRef> {
    (0..=para_idx).find_map(|anchor_para_idx| {
        let para = cell.paragraphs.get(anchor_para_idx)?;
        (0..para.controls.len()).find_map(|control_idx| {
            stored_square_picture_wrap_anchor_for_control(
                cell,
                anchor_para_idx,
                control_idx,
                Some(para_idx),
            )
        })
    })
}

/// 저장 `Square` 그림이 셀의 저장 텍스트 줄과 실제로 인접한 경우.
///
/// anchor 높이가 별도 flow unit으로 다시 더해지면 `LINE_SEG` 사다리와 중복되므로,
/// 셀 높이·렌더 cursor 양쪽에서 이 판정을 공유한다.
pub(crate) fn stored_square_picture_has_adjacent_text(
    cell: &crate::model::table::Cell,
    para_idx: usize,
    control_idx: usize,
) -> bool {
    stored_square_picture_wrap_anchor_for_control(cell, para_idx, control_idx, None).is_some()
}

/// A distinct empty anchor row can precede the text inside a Square wrap band.
/// Only a real, exact successor ladder proves that this is not a zero-flow guide.
pub(crate) fn stored_square_picture_empty_anchor_advance(
    cell: &crate::model::table::Cell,
    para_idx: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let para = cell.paragraphs.get(para_idx)?;
    if !para.text.trim().is_empty()
        || para.controls.len() != 1
        || !stored_square_picture_has_adjacent_text(cell, para_idx, 0)
    {
        return None;
    }
    let line = para.line_segs.first()?;
    if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || para.line_segs.iter().enumerate().skip(1).any(|(idx, seg)| {
            !stored_seg_is_row_fragment(para, idx)
                || seg.line_height != line.line_height
                || seg.line_spacing != line.line_spacing
        })
    {
        return None;
    }
    let next_para = cell.paragraphs.get(para_idx + 1)?;
    let next = next_para.line_segs.first()?;
    let step = line.line_height.checked_add(line.line_spacing)?;
    let paragraph_spacing = styles
        .para_styles
        .get(para.para_shape_id as usize)?
        .spacing_after
        + styles
            .para_styles
            .get(next_para.para_shape_id as usize)?
            .spacing_before;
    let stored_gap = next.vertical_pos.checked_sub(line.vertical_pos)?;
    (step > 0
        && next.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && (hwpunit_to_px(stored_gap, dpi) - hwpunit_to_px(step, dpi) - paragraph_spacing).abs()
            < 0.02)
        .then_some(step)
}

/// 어울림 그림 옆에 저장된 빈 글줄의 전진량(HU).
///
/// 빈칸만 든 문단이 그림을 품고 그 글줄이 그림 옆 좁은 자리에 저장돼 있으며, 다음 문단이
/// 바로 이어 같은 자리의 줄로 시작하면 빈 글줄도 한 줄을 차지한다(문서 #269 1쪽 머리 칸:
/// 줄 위치 0 → 2080 → 4160). 옆에 실제 글이 붙은 안내 줄은 측정이 높이를 0 으로 두므로 뺀다.
pub(crate) fn stored_square_lane_empty_line_advance_hu(
    cell: &crate::model::table::Cell,
    para_idx: usize,
) -> Option<i32> {
    let para = cell.paragraphs.get(para_idx)?;
    let [Control::Picture(picture)] = para.controls.as_slice() else {
        return None;
    };
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let next = cell.paragraphs.get(para_idx + 1)?.line_segs.first()?;
    if !para.text.trim().is_empty()
        || picture.common.treat_as_char
        || !matches!(picture.common.text_wrap, TextWrap::Square)
        || (line.tag | next.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.line_height <= 0
        || line.column_start <= 0
        || (next.column_start, next.segment_width) != (line.column_start, line.segment_width)
        || stored_square_picture_has_adjacent_text(cell, para_idx, 0)
    {
        return None;
    }
    let step = line.line_height.checked_add(line.line_spacing)?;
    (step > 0 && next.vertical_pos.checked_sub(line.vertical_pos)? == step).then_some(step)
}

/// 원본 빈 줄의 높이·뒤 간격이 다음 저장 줄의 원점을 닫을 때의 전진량.
/// 뒤 줄이 객체 호스트여도 이 정확한 연결은 빈 줄 자체의 흐름 소유를 증명한다.
/// 객체의 로컬 좌표나 합성 줄만으로 빈 문단을 흐름 줄로 승격하지 않는다.
pub(crate) fn stored_empty_line_successor_advance_hu(
    cell: &crate::model::table::Cell,
    para_idx: usize,
) -> Option<i32> {
    let para = cell.paragraphs.get(para_idx)?;
    if !para.text.trim().is_empty() || !para.controls.is_empty() {
        return None;
    }
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let next = cell.paragraphs.get(para_idx + 1)?.line_segs.first()?;
    if (line.tag | next.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.line_height <= 0 {
        return None;
    }
    let slot = line.line_height.checked_add(line.line_spacing.max(0))?;
    let advance = i64::from(next.vertical_pos) - i64::from(line.vertical_pos);
    ((advance - i64::from(slot)).abs() <= 2).then_some(slot)
}

/// Empty stored wrap lines beside a nested table consume its already-owned height.
/// Callers restrict this to native RowBreak cells with verified Square picture flow.
pub(crate) fn stored_nested_table_empty_wrap_spacer(
    cell: &crate::model::table::Cell,
    para_idx: usize,
) -> bool {
    let plain_empty = |p: &Paragraph| p.text.trim().is_empty() && p.controls.is_empty();
    if !cell.paragraphs.get(para_idx).is_some_and(plain_empty) {
        return false;
    }
    let start = (0..para_idx)
        .rev()
        .find(|&idx| !plain_empty(&cell.paragraphs[idx]))
        .map_or(0, |idx| idx + 1);
    let end = ((para_idx + 1)..cell.paragraphs.len())
        .find(|&idx| !plain_empty(&cell.paragraphs[idx]))
        .unwrap_or(cell.paragraphs.len());
    if end - start < 2 || start == 0 || end == cell.paragraphs.len() {
        return false;
    }
    let follows_table = cell.paragraphs[start - 1]
        .controls
        .iter()
        .any(|control| matches!(control, Control::Table(_)));
    let run = &cell.paragraphs[start..end];
    follows_table
        && run.iter().all(|p| {
            matches!(
                p.column_type,
                crate::model::paragraph::ColumnBreakType::None
            ) && matches!(p.line_segs.as_slice(), [seg]
                    if seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        })
        && run
            .iter()
            .any(|p| p.line_segs[0].line_height > 0 && p.line_segs[0].column_start > 0)
}

/// Find the real successor after the empty side band of a stored Square table.
pub(crate) fn stored_nested_table_wrap_successor(
    cell: &crate::model::table::Cell,
    para_idx: usize,
) -> Option<usize> {
    let para = cell.paragraphs.get(para_idx)?;
    let [Control::Table(table)] = para.controls.as_slice() else {
        return None;
    };
    if table.common.treat_as_char
        || !table.common.flow_with_text
        || !matches!(table.common.text_wrap, TextWrap::Square)
        || !matches!(table.common.vert_rel_to, VertRelTo::Para)
        || !stored_nested_table_empty_wrap_spacer(cell, para_idx + 1)
    {
        return None;
    }
    let next_idx = ((para_idx + 1)..cell.paragraphs.len()).find(|&idx| {
        let p = &cell.paragraphs[idx];
        !p.text.trim().is_empty() || !p.controls.is_empty()
    })?;
    let next = &cell.paragraphs[next_idx];
    if next.text.trim().is_empty() || !next.controls.is_empty() {
        return None;
    }
    let mut previous = para.line_segs.last()?.vertical_pos;
    for p in &cell.paragraphs[para_idx + 1..=next_idx] {
        let seg = p.line_segs.first()?;
        if seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || seg.vertical_pos <= previous {
            return None;
        }
        previous = seg.vertical_pos;
    }
    Some(next_idx)
}

/// [#6299] 같은 `vertical_pos` 를 공유하는 LINE_SEG 는 한 줄의 가로 조각
/// (어울림 개체 좌·우). 높이 회계에서는 이어지는 두 번째 이후 조각을 건너뛴다.
///
/// `vertical_pos` 만 같으면 건너뛰지 않는다. HWP3 와 페이지 분할 픽스처는
/// 모든 줄의 `vertical_pos` 가 0 이고, 그 경우 줄마다 높이를 더해야 한다.
/// 가로 조각은 `column_start` 가 갈라진다.
fn is_same_vertpos_wrap_fragment(segs: &[LineSeg], idx: usize) -> bool {
    idx > 0
        && idx < segs.len()
        && segs[idx].vertical_pos == segs[idx - 1].vertical_pos
        && segs[idx].column_start != segs[idx - 1].column_start
}

/// 합성 줄이 저장 LINE_SEG 와 1:1 일 때만 조각 건너뛰기를 적용한다.
/// 재래핑으로 줄 수가 달라지면 합성 줄이 이미 시각 줄이다.
fn skip_same_vertpos_composed_fragment(
    segs: &[LineSeg],
    composed_line_count: usize,
    line_idx: usize,
) -> bool {
    composed_line_count == segs.len() && is_same_vertpos_wrap_fragment(segs, line_idx)
}

/// 셀 마지막 줄 trailing 판정 — 같은 vertpos 조각은 한 줄이므로, 뒤에 남은
/// seg 가 전부 이 줄의 가로 조각이면 마지막 시각 줄이다.
fn is_last_visual_line_for_cell_height(
    segs: &[LineSeg],
    composed_line_count: usize,
    line_idx: usize,
) -> bool {
    if composed_line_count != segs.len() || segs.is_empty() {
        return line_idx + 1 == composed_line_count;
    }
    segs.get(line_idx + 1..)
        .map(|rest| {
            rest.iter().all(|s| {
                s.vertical_pos == segs[line_idx].vertical_pos
                    && s.column_start != segs[line_idx].column_start
            })
        })
        .unwrap_or(true)
}

/// treat_as_char 표가 인라인(텍스트와 나란히)인지 판별
///
/// 인라인 조건:
/// 1. 텍스트가 있으면 → 표 너비가 줄 너비의 90% 미만
/// 2. 텍스트가 없어도 → 같은 문단에 TAC 표가 2개 이상이고 합산 너비가 줄 너비 이내
pub fn is_tac_table_inline(
    table: &Table,
    seg_width: i32,
    text: &str,
    controls: &[Control],
) -> bool {
    // [#5785] 판정 폭은 **선언 폭**을 우선한다. `get_column_widths()` 는 전역
    // 그리드의 col_span==1 셀 max 합이라, 행마다 열 구획이 다른 표(#5697,
    // 3049001 약장)에서 12,872 vs 17,299HU 로 표마다 흔들렸다 — 과소합산된
    // 표만 90% 문턱을 우연히 통과해 인라인이 되고, 그 인라인 흐름이 이웃
    // 셀의 폴백 기준 x 를 +22~27px 오염시켰다(약장 2·5·11). 선언 폭이 없는
    // 합성 표만 colsum 폴백.
    let tac_width = |t: &Table| -> u32 { t.flow_width_hu() };
    let table_width: u32 = tac_width(table);

    if !text.is_empty() {
        return (table_width as i32) < (seg_width as f64 * 0.9) as i32;
    }

    // 텍스트 없는 문단: 나란히 놓일 TAC 개체들의 합산 너비가 줄 너비 이내이면 인라인.
    //
    // [#6754] 종전에는 **표만** 셌다. 그래서 `TAC 그림 + TAC 표` 문단에서 표가 하나뿐이라
    // `len() >= 2` 를 못 넘고 블록으로 떨어져, 표가 그림 **옆이 아니라 아래**에 놓였다
    // (156585314 3쪽: 그림 9302HU + 표 38274HU = 47576 ≤ 줄폭 48188 인데 세로로 쌓여
    // +147.9px, 그 아래 전부가 밀려 마지막 표의 캡션 행이 용지 밖으로 나가 19자 소실).
    // 저장 사다리도 둘을 **같은 vpos**(9237)에 적어 나란히임을 증언한다.
    //
    // 그림·도형도 같은 줄을 나눠 쓰므로 폭 합산에 함께 넣는다. 대상이 둘 이상일 때만
    // 보는 것은 종전과 같다 — 하나뿐인 표는 위 90% 규칙(텍스트 있는 문단)이나
    // `is_tac_table_inline_in_para` 의 다른 증거가 판단한다.
    let tac_widths: Vec<u32> = controls
        .iter()
        .filter_map(|c| match c {
            Control::Table(t) if t.common.treat_as_char => Some(tac_width(t)),
            // 그림·도형은 저장 프레임 폭과 요소 표시 폭 중 **큰 값**을 쓴다
            // (`ShapeObject::flow_height_hu` 의 가로 짝).
            Control::Picture(p) if p.common.treat_as_char => {
                Some((p.common.width).max(p.shape_attr.current_width))
            }
            Control::Shape(sh) if sh.common().treat_as_char => {
                Some((sh.common().width).max(sh.shape_attr().current_width))
            }
            _ => None,
        })
        .collect();

    if tac_widths.len() >= 2 {
        let total_width: u32 = tac_widths.iter().sum();
        return (total_width as i32) <= seg_width;
    }

    false
}

/// 표 셀 안(중첩 표 포함)에 각주·미주가 있는가. 이런 표는 일반 컨트롤 경로가
/// 주석을 예약·등록해야 한다.
pub(crate) fn table_contains_notes(table: &Table) -> bool {
    table.cells.iter().any(|cell| {
        cell.paragraphs.iter().any(|para| {
            para.controls.iter().any(|control| match control {
                Control::Footnote(_) | Control::Endnote(_) => true,
                Control::Table(nested) => table_contains_notes(nested),
                _ => false,
            })
        })
    })
}

/// 글 앞·글 뒤로 놓인 비-TAC 표는 보이지만 글줄 흐름을 점유하지 않는 장식이다.
///
/// 캡션·주석이 있는 표는 일반 표 경로가 그것을 예약해야 하므로 제외한다.
/// `flow_with_text`(쪽 영역 안 제한)는 흐름 점유 속성이 아니므로 보지 않는다.
pub(crate) fn is_non_flow_decoration_table(table: &Table) -> bool {
    !table.common.treat_as_char
        && table.caption.is_none()
        && !table_contains_notes(table)
        && matches!(
            table.common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        )
}

/// 장식 표가 같은 문단의 인라인 TAC 표 줄과 함께 있어 블록 표 문단의 근거가 되지 않는가.
///
/// 장식 표만 가진 문단은 블록 표 경로가 그 표를 쪽 나눔(RowBreak 등)까지 처리해야
/// 하므로 그대로 둔다. 문단 글줄에 인라인 TAC 표가 있으면 그 줄(같은 줄의 여러 TAC 표
/// 포함)은 일반 줄 구성이 소유하고, 장식 표는 흐름을 점유하지 않으므로 문단 기준
/// 원점에 따로 그린다. 블록 표 경로는 TAC 표마다 흐름을 전진시켜 같은 줄의 표를
/// 세로로 쌓는다.
pub(crate) fn decoration_table_beside_inline_row(
    table: &Table,
    seg_width: i32,
    para: &Paragraph,
    styles: &ResolvedStyleSet,
) -> bool {
    is_non_flow_decoration_table(table)
        && para.controls.iter().any(|c| {
            matches!(c, Control::Table(t) if t.common.treat_as_char
                && is_tac_table_inline_in_styled_para(t, seg_width, para, Some(styles)))
        })
}

/// 이 표를 담은 한/글 저장 줄의 글자 범위에 가시 글자(공백·제어·개체 표지·한컴 PUA 필러 제외)가
/// 있는지. 합성 줄(bit 31)이나 편집으로 낡은 줄은 줄 구성의 증거가 아니다.
///
/// `styles` 가 있으면 표와 그 글자가 저장 줄 폭에 실제로 들어가는지도 본다. 편집하면서 다시 만든 줄은
/// 글자처럼 취급한 표의 폭을 세지 않은 채 bit 31 없이 저장되므로, 줄 하나에 함께 적혀 있어도 폭을
/// 넘으면 한/글이 나란히 놓은 줄이 아니다(한/글은 표를 줄 머리에 두고 글을 다음 줄로 내린다, #6101).
pub(crate) fn stored_line_shares_visible_text(
    table: &Table,
    para: &Paragraph,
    styles: Option<&ResolvedStyleSet>,
) -> bool {
    if crate::renderer::para_has_no_stored_line_segs(para)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.char_offsets.len() != para.text.chars().count()
    {
        return false;
    }
    let Some(control_index) = para.controls.iter().position(
        |control| matches!(control, Control::Table(candidate) if std::ptr::eq(candidate.as_ref(), table)),
    ) else {
        return false;
    };
    line_shares_text(para, control_index, true, styles.map(|s| (table, s)))
}

/// 자리차지 표는 자기 띠를 따로 예약한다. 글자 취급 표가 본문과 한 줄을
/// 나누면 그 줄이 폭·높이와 그리기를 모두 소유한다. 공백 줄과 독립 표 줄은 제외한다.
pub(crate) fn shares_host_text_line(para: &Paragraph, control_index: usize) -> bool {
    matches!(para.controls.get(control_index), Some(Control::Table(t)) if t.common.treat_as_char)
        && para.controls.iter().any(|c| matches!(c, Control::Table(t)
            if !t.common.treat_as_char && t.common.text_wrap == crate::model::shape::TextWrap::TopAndBottom))
        && para.char_offsets.len() == para.text.chars().count()
        && line_shares_text(para, control_index, false, None)
}

fn line_shares_text(
    para: &Paragraph,
    control_index: usize,
    stored: bool,
    check: Option<(&Table, &ResolvedStyleSet)>,
) -> bool {
    let Some(line) = crate::renderer::layout::control_line_seg_index(para, control_index) else {
        return false;
    };
    let Some(seg) = para.line_segs.get(line) else {
        return false;
    };
    if stored && seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return false;
    }
    let start = seg.text_start;
    let end = para
        .line_segs
        .get(line + 1)
        .map_or(u32::MAX, |next| next.text_start);
    let mut visible = para
        .text
        .chars()
        .zip(para.char_offsets.iter().copied())
        .filter(|&(ch, offset)| {
            (start..end).contains(&offset)
                && !ch.is_whitespace()
                && ch > '\u{001F}'
                && ch != '\u{FFFC}'
                && !('\u{E000}'..='\u{F8FF}').contains(&ch)
                && (ch as u32) < 0xF0000
        })
        .peekable();
    if visible.peek().is_none() {
        return false;
    }
    match check {
        Some((table, styles)) => {
            visible_text_fits_beside_table(table, seg.segment_width, para, visible, styles)
        }
        None => true,
    }
}

/// 가시 글자의 폭 합이 줄 폭에서 표와 바깥 여백을 뺀 나머지에 들어가는지.
///
/// 한/글의 저장 줄을 부정하는 판정이므로 하한으로 잰다. 양쪽 정렬이 줄일 수 있는 공백과 같은 줄의
/// 다른 개체는 세지 않고, 대체 글꼴의 폭 차이만큼 글자 폭의 10%를 여유로 둔다.
fn visible_text_fits_beside_table(
    table: &Table,
    segment_width: i32,
    para: &Paragraph,
    visible: impl Iterator<Item = (char, u32)>,
    styles: &ResolvedStyleSet,
) -> bool {
    const FONT_SUBSTITUTION_ALLOWANCE: f64 = 0.9;
    if segment_width <= 0 {
        return true;
    }
    let occupied = i64::from(table.flow_width_hu())
        + i64::from(table.outer_margin_left)
        + i64::from(table.outer_margin_right);
    // 줄보다 넓은 표 옆에는 글자 폭을 잴 것도 없이 자리가 없다(글자 크기 0 이면 폭 합도 0 이다).
    if occupied > i64::from(segment_width) {
        return false;
    }
    let dpi = styles.resolved_dpi.unwrap_or(DEFAULT_DPI);
    let available = (i64::from(segment_width) - occupied) as f64 * dpi / 7200.0;
    let mut style_key = None;
    let mut style = crate::renderer::TextStyle::default();
    let mut width = 0.0;
    for (ch, offset) in visible {
        let key = (
            crate::renderer::composer::find_active_char_shape(&para.char_shapes, offset),
            crate::renderer::style_resolver::detect_lang_category(ch),
        );
        if style_key != Some(key) {
            style = crate::renderer::layout::resolved_to_text_style(styles, key.0, key.1);
            style_key = Some(key);
        }
        let mut glyph = [0_u8; 4];
        width += crate::renderer::layout::line_break_text_width(ch.encode_utf8(&mut glyph), &style);
        if width * FONT_SUBSTITUTION_ALLOWANCE > available {
            return false;
        }
    }
    true
}

/// treat_as_char 표가 문단 문맥에서 인라인인지 판별
///
/// 앵커 양쪽에 실제 텍스트(Letter/Number 가시 글자)가 있으면 텍스트 순서를
/// 보존하기 위해 인라인으로 판정하고, 그 외에는 [`is_tac_table_inline`] 규칙을
/// 따른다. HWP TAC 필러(U+F081C 등 PUA)·공백·오브젝트마커만 있는 문단
/// (예: 복학원서.hwp pi=16)은 실제 텍스트가 아니므로 여기서 제외된다.
pub fn is_tac_table_inline_in_para(table: &Table, seg_width: i32, para: &Paragraph) -> bool {
    is_tac_table_inline_in_styled_para(table, seg_width, para, None)
}

/// [`is_tac_table_inline_in_para`] 와 같되, 저장 줄의 증거를 글자 폭으로 확인한다.
///
/// 조판·측정·배치·조합은 같은 문단에 같은 답을 내야 하므로 글자 모양을 아는 경로는 모두 이 함수를 쓴다.
pub(crate) fn is_tac_table_inline_in_styled_para(
    table: &Table,
    seg_width: i32,
    para: &Paragraph,
    styles: Option<&ResolvedStyleSet>,
) -> bool {
    let chars: Vec<char> = para.text.chars().collect();
    let control_positions = para.control_text_positions();
    let has_middle_anchor = para
        .controls
        .iter()
        .enumerate()
        .any(|(control_index, control)| {
            matches!(control, Control::Table(candidate) if std::ptr::eq(candidate.as_ref(), table))
                && control_positions
                    .get(control_index)
                    .is_some_and(|&position| {
                        chars
                            .get(..position)
                            .is_some_and(|before| before.iter().any(|ch| ch.is_alphanumeric()))
                            && chars
                                .get(position..)
                                .is_some_and(|after| after.iter().any(|ch| ch.is_alphanumeric()))
                    })
        });
    if has_middle_anchor {
        return true;
    }

    // [#1248] 한/글이 계산한 저장 줄이 이 표와 가시 글자를 **한 줄**에 담았으면 표는 그
    // 글자와 줄을 나눠 쓴 인라인 개체다. 줄 폭 90% 문턱은 저장 줄이 없는(합성) 문단에서
    // 줄 구성을 추정하는 대체 규칙이다 — #6101 의 두 반례는 합성 줄(bit 31)뿐인 문단이다.
    if stored_line_shares_visible_text(table, para, styles) {
        return true;
    }

    // 글 옆에 놓인 다른 표가 있는 문단은 글줄이 흐름을 소유한다. 줄 폭을 채우는 표를 블록으로
    // 빼면 쪽 배치가 표만 차례로 내보내고 글을 내보내지 않는다. 한/글은 그 표에 자기 줄을 주고
    // 글과 작은 표는 글줄에 둔다.
    if shares_paragraph_with_text_row_table(table, seg_width, para) {
        return true;
    }

    // [#2322] 저장 LINE_SEG 가 이 표를 자기 줄(후행 줄, 높이 = 표높이+outer 여백)
    // 로 인코딩한 **전면급(≥30000HU≈417px)** 표는 인라인이 아니다 — 텍스트-host
    // 전면 서식 표(예: 20862337 851px/866px TAC 표 2장)가 폭 기준으로 인라인
    // 오판되어 텍스트 경로에서 문단 전체가 한 줄(1789px)로 합성, 쪽 분할이
    // 불가능해지던 결함. 소형 TAC 표는 높이 우연 일치로 오발동할 수 있어
    // (sample16 pi=394 30px 1×1 표 — 64쪽 핀 회귀) 전면급으로 한정한다.
    const FULL_PAGE_SCALE_TABLE_HU: i64 = 30_000;
    let tbl_line_h = table.common.height as i64
        + table.outer_margin_top as i64
        + table.outer_margin_bottom as i64;
    let own_line_evidence = tbl_line_h >= FULL_PAGE_SCALE_TABLE_HU
        && para.line_segs.len() >= 2
        && para
            .line_segs
            .iter()
            .skip(1)
            .any(|ls| (ls.line_height as i64 - tbl_line_h).abs() <= 75)
        && !has_row_of_tables(para);
    if own_line_evidence {
        return false;
    }

    is_tac_table_inline(table, seg_width, &para.text, &para.controls)
}

/// 글자처럼 취급 표 둘 이상을 나란히 담은 줄이 있는가. 그런 문단의 줄 높이는 표 하나의 줄이라는
/// 증거가 아니다.
fn has_row_of_tables(para: &Paragraph) -> bool {
    let mut previous = None;
    para.controls.iter().enumerate().any(|(index, control)| {
        if !matches!(control, Control::Table(table) if table.common.treat_as_char) {
            return false;
        }
        let line = crate::renderer::layout::control_line_seg_index(para, index);
        line.is_some() && std::mem::replace(&mut previous, line) == line
    })
}

/// 이 표 말고도 글줄 안에 놓이는 글자처럼 취급 표가 있고, 문단에 보이는 글이 있는가.
fn shares_paragraph_with_text_row_table(table: &Table, seg_width: i32, para: &Paragraph) -> bool {
    para.text.chars().any(|ch| {
        !ch.is_whitespace()
            && ch > '\u{001F}'
            && ch != '\u{FFFC}'
            && !('\u{E000}'..='\u{F8FF}').contains(&ch)
            && (ch as u32) < 0xF0000
    }) && para.controls.iter().any(|control| {
        matches!(control, Control::Table(other)
            if other.common.treat_as_char
                && !std::ptr::eq(other.as_ref(), table)
                && is_tac_table_inline(other, seg_width, &para.text, &para.controls))
    })
}

fn empty_paragraph_fallback_line_metrics(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    para_style: Option<&crate::renderer::style_resolver::ResolvedParaStyle>,
    hwp3_legacy_caps: bool,
) -> Option<(f64, f64)> {
    if let Some((height, leading, _)) =
        crate::renderer::reflow_float_host_line::neutral_anchor_metrics(
            para,
            styles,
            para_style,
            hwp3_legacy_caps,
            DEFAULT_DPI,
        )
    {
        return Some((height, leading));
    }
    if !crate::renderer::is_single_blank_line_text(&para.text)
        || !para.controls.is_empty()
        || !para.line_segs.is_empty()
        || para.char_count == 0
    {
        return None;
    }
    let char_shape_id =
        para.char_shape_id_at(0)
            .or_else(|| para.char_shapes.first().map(|cs| cs.char_shape_id))? as usize;
    let char_style = styles.char_styles.get(char_shape_id)?;
    let font_size = char_style.font_size;
    if font_size <= 0.0 {
        return None;
    }
    // HWP5 원본은 저장 LINE_SEG 없는 빈 문단도 글자 모양과 문단 줄간격으로
    // 조판한다. 크기 cap은 HWP3 변환본에서만 page-count 회귀를 막기 위해 유지한다.
    if hwp3_legacy_caps {
        let small_empty_para_max_font = hwpunit_to_px(1000, DEFAULT_DPI);
        if font_size > small_empty_para_max_font + 0.1 {
            return None;
        }
        let meaningful_empty_para_min_font = hwpunit_to_px(800, DEFAULT_DPI);
        if !char_style.bold && font_size < meaningful_empty_para_min_font - 0.1 {
            return None;
        }
    }
    let ls_val = para_style.map(|s| s.line_spacing).unwrap_or(160.0);
    let ls_type = para_style
        .map(|s| s.line_spacing_type)
        .unwrap_or(crate::model::style::LineSpacingType::Percent);
    // [#8582] 워드 호환 문서의 빈 문단은 끝 표지(영문 슬롯 글꼴)의 배율로 잰 크기다.
    let font_size =
        crate::renderer::composer::word_compat_empty_paragraph_font_size(para, styles, ls_type)
            .map_or(font_size, |scaled| font_size.max(scaled));
    Some(crate::renderer::corrected_line_metrics(
        0.0, 0.0, font_size, ls_type, ls_val,
    ))
}

/// 문단의 측정된 높이 정보
#[derive(Debug, Clone)]
pub struct MeasuredParagraph {
    /// 문단 인덱스
    pub para_index: usize,
    /// 총 높이 (spacing 포함, px).
    ///
    /// 표 vpos clamp·ClickHere 안내문 차감이 들어가면 `spacing_before + Σline_heights
    /// + Σline_spacings + spacing_after` 와 다를 수 있다. 프로덕션 페이지네이션은 이
    /// 필드를 읽지 않는다 — dump-pages 는 `TypesetEngine::format_paragraph` 를 쓴다 (#4628).
    pub total_height: f64,
    /// 줄별 콘텐츠 높이 목록 (line_height만, line_spacing 미포함, px)
    pub line_heights: Vec<f64>,
    /// 줄별 줄간격 목록 (line_spacing, px)
    pub line_spacings: Vec<f64>,
    /// spacing_before (px)
    pub spacing_before: f64,
    /// spacing_after (px)
    pub spacing_after: f64,
    /// 표 컨트롤 포함 여부
    pub has_table: bool,
}
crate::storage::clone_fields!(MeasuredParagraph, {para_index, total_height, line_heights, line_spacings, spacing_before, spacing_after, has_table});

impl MeasuredParagraph {
    /// 특정 줄의 전체 advance 높이 (콘텐츠 + 줄간격)를 반환한다.
    #[inline]
    pub fn line_advance(&self, line_idx: usize) -> f64 {
        self.line_heights[line_idx] + self.line_spacings[line_idx]
    }

    /// 줄 범위의 전체 advance 높이 합계를 반환한다.
    pub fn line_advances_sum(&self, range: std::ops::Range<usize>) -> f64 {
        range
            .into_iter()
            .map(|i| self.line_heights[i] + self.line_spacings[i])
            .sum()
    }
}

/// 문단의 줄 내용이 표뿐인가. 단 정의는 흐름을 설정할 뿐 자기 글줄을 만들지 않으므로 세지 않는다
/// (`reflow_block_table_host_occupied_height`·`control_is_line_content_marker`와 같은 규칙).
///
/// 결재문서 36457113 1쪽: 칸 첫머리의 단 정의 뒤에 글자처럼 취급 표가 선다. 한/글 2020이 저장한
/// 다음 문단 vpos와 표 선언 높이는 모두 표 한 줄 높이다. 단 정의를 줄 내용으로 세면 9pt·160% 글줄
/// (1440 HU)이 한 번 더 쌓여 쪽의 마지막 줄이 다음 쪽으로 넘어간다.
fn hosts_only_tables(p: &Paragraph) -> bool {
    let mut has_table = false;
    p.controls.iter().all(|control| match control {
        Control::Table(_) => {
            has_table = true;
            true
        }
        Control::ColumnDef(_) => true,
        _ => false,
    }) && has_table
}

/// [#11057] 줄 정보가 아예 없고 글줄에 참여하는 개체가 표 하나인 칸 문단.
/// 글 앞·뒤의 직인 표는 중첩 높이 합산과 같이 제외한다. 자리차지 표나
/// 다른 인라인 개체가 섞이면 한 표의 바깥 상자로 줄을 대표할 수 없다.
pub(crate) fn single_unstored_inline_table_host(p: &Paragraph) -> bool {
    let mut found = false;
    p.line_segs.is_empty()
        && p.controls.iter().all(|control| match control {
            Control::ColumnDef(_) => true,
            Control::Table(t) if t.common.treat_as_char && !found => {
                found = true;
                true
            }
            Control::Table(t) => {
                crate::renderer::float_placement::nested_table_is_overlay(t)
                    || crate::renderer::float_placement::nested_table_is_page_overlay(t)
            }
            _ => false,
        })
        && found
}

/// [#7418] 저장 줄 없는 빈 문단이 **TAC 표만** 품을 때 그 줄 뒤의 줄간격(px).
///
/// TAC 표는 host 줄 안에 서서 줄 높이가 곧 표 상자다(`#2169` 가 host 몫을 0 으로 두고 표를
/// 따로 더하는 이유). 그러나 줄간격은 그 줄 **뒤**에 붙는다 — 한/글은 글자 크기로 잰
/// 줄간격(비율 줄간격이면 글자 크기 × (비율 − 100%))을 표 아래에 둔다. 70833 pi=83 5행:
/// 10pt·160% host 의 표 아래 8.0px 가 한/글 행 387.7 과 rhwp 380.2 의 차이다.
/// 칸의 마지막 줄 뒤 줄간격은 칸을 채우지 않으므로(측정 규칙) 호출자가 마지막 문단을 뺀다.
///
/// 원본 NO_LS와 그 호스트를 투영한 합성 줄(tag 0x8…)을 같은 입력으로 본다.
/// 실제 저장 줄·보이는 본문·다른 개체가 섞인 호스트는 제외한다. 소비자는 이 종료 간격을
/// 마지막 원문 유닛에 한 번만 계상하고 자식 viewport와 부모 흐름을 구분한다.
pub(crate) fn no_ls_tac_table_host_trailing_spacing_px(
    p: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    if !crate::renderer::para_has_no_stored_line_segs(p) {
        return None;
    }
    reflowed_tac_table_host_trailing_spacing_px(p, styles, dpi)
}

/// 저장 줄 없는 원자 TAC 표·그림 호스트의 뒤 간격이다.
/// 그림 높이는 셀 유닛과 paint가 이미 소유한다. 뒤에 원문이 이어지면 글자 크기로
/// 정한 줄간격도 같은 유닛에 한 번 예약하며, 마지막 문단의 제외는 호출자가 맡는다.
pub(crate) fn no_ls_tac_object_host_trailing_spacing_px(
    p: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    if !crate::renderer::para_has_no_stored_line_segs(p)
        || p.text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
        || p.controls.is_empty()
        || !p.controls.iter().all(|control| match control {
            Control::Table(table) => table.common.treat_as_char,
            Control::Picture(picture) => picture.common.treat_as_char,
            _ => false,
        })
    {
        return None;
    }
    tac_host_font_trailing_spacing_px(p, styles, dpi)
}

/// [#7872] 저장 줄이 있는 TAC 표 host 가 **낡은** 줄인가 — 칸 내용이 자라난 표의 점유
/// 높이(`occupied_px`: 자란 행 합 + 바깥 위·아래 여백)가 저장 줄 높이를 넘는다.
///
/// 한/글은 저장 줄이 담지 못하는 표를 그 줄대로 그릴 수 없어 그 줄을 다시 조판한다
/// (`samples/issue7872/nested-tac-row-drop.hwpx` 의 저장 줄 전부를 지운 변형이 한/글
/// Print PDF 에서 원본과 같은 쪽을 낸다). 측정·배치는 그 줄을 저장 줄 없는 host 와
/// 같은 규칙(점유 높이 + 글자 크기로 잰 줄간격)으로 센다. 둘째 문단부터 `vpos=0` 인
/// 붕괴 사다리 칸에서만 쓴다 — 온전한 사다리는 저장 좌표가 증언이다.
pub(crate) fn stored_tac_table_host_line_outgrown(
    p: &Paragraph,
    occupied_px: f64,
    dpi: f64,
) -> bool {
    if crate::renderer::para_has_no_stored_line_segs(p)
        || p.text
            .chars()
            .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
        || p.controls.is_empty()
        || !p
            .controls
            .iter()
            .all(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
    {
        return false;
    }
    let line = p
        .line_segs
        .iter()
        .map(|seg| hwpunit_to_px(seg.line_height.max(0), dpi))
        .fold(0.0f64, f64::max);
    line + 0.5 < occupied_px
}

/// TAC 표만 품은 빈 host 줄 뒤의 줄간격(px) — 글자 크기로 잰 값. 저장 줄 유무를 따지지
/// 않는다. 저장 줄 없는 host 는 [`no_ls_tac_table_host_trailing_spacing_px`], 낡은 저장
/// 줄 host 는 [`stored_tac_table_host_line_outgrown`] 판정 뒤에 이 값을 쓴다.
pub(crate) fn reflowed_tac_table_host_trailing_spacing_px(
    p: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    if p.text
        .chars()
        .any(|ch| ch > '\u{001F}' && ch != '\u{FFFC}' && !ch.is_whitespace())
        || !hosts_only_tables(p)
        // 글 앞·글 뒤 표는 줄에 서지도 흐름을 밀지도 않는다. 글자처럼 취급한 표와 같은
        // 문단에 있어도 그 줄은 여전히 글자처럼 취급한 표만의 줄이다.
        || p.controls.iter().any(|c| {
            matches!(c, Control::Table(t) if !t.common.treat_as_char
                && !crate::renderer::float_placement::nested_table_is_overlay(t)
                && !crate::renderer::float_placement::nested_table_is_page_overlay(t))
        })
        || !p
            .controls
            .iter()
            .any(|c| matches!(c, Control::Table(t) if t.common.treat_as_char))
    {
        return None;
    }
    tac_host_font_trailing_spacing_px(p, styles, dpi)
}

/// 글자처럼 취급한 표의 저장 줄에서 누락된 뒤 간격(HU).
/// 표의 바깥 높이만 저장되고, 칸 안의 글줄에도 칸보다 큰 본문 폭이 그대로 남았으면
/// 줄 정보가 표 배치에 맞게 갱신되지 않았다. 한컴 인쇄는 글자 크기의 비율 간격을
/// 표의 바깥 높이에 한 번 더한다. 정상적인 0 간격과 음수 간격은 보존한다.
pub(crate) fn omitted_inline_table_spacing_hu(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let ([Control::Table(table)], [line]) = (para.controls.as_slice(), para.line_segs.as_slice())
    else {
        return None;
    };
    let style = styles.para_styles.get(para.para_shape_id as usize)?;
    let outer_height = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    if !table.common.treat_as_char
        || table.common.flow_with_text
        || table.common.affect_line_spacing
        || table.caption.is_some()
        || line.line_spacing != 0
        || line.line_height <= 0
        || i64::from(line.line_height) != outer_height
        || line.text_height != line.line_height
        || style.line_spacing_type != crate::model::style::LineSpacingType::Percent
        || style.line_spacing <= 100.0
        || !table.cells.iter().any(|cell| {
            cell.width > 0
                && i64::from(cell.width) < i64::from(line.segment_width)
                && cell.paragraphs.iter().any(|child| {
                    child.line_segs.iter().any(|row| {
                        row.segment_width == line.segment_width
                            && row.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    })
                })
        })
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || table.cells.iter().any(|cell| cell.dirty_flag)
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || !(para.text.trim().is_empty()
            || stored_line_shares_visible_text(table, para, Some(styles)))
    {
        return None;
    }
    let spacing = tac_host_font_trailing_spacing_px(para, styles, dpi)?;
    let spacing_hu = crate::renderer::px_to_hwpunit(spacing, dpi);
    (spacing_hu > 0).then_some(spacing_hu)
}

/// TAC 개체의 상자 높이와 분리된 호스트 글꼴의 뒤 줄간격을 공통으로 계산한다.
///
/// [#10142] 줄간격은 그 줄에 놓인 글자모양 가운데 가장 큰 글자 크기로 잰다. 표 조판부호도
/// 자기 글자모양을 가진 줄 요소다. docs#474 안양 동의서의 `기타 고지` 상자 host 는
/// 8pt 공백·12pt 표 조판부호·10pt 끝 표지를 한 줄에 두고 150% 줄간격이다. 한컴 2020
/// Print 는 상자 아래끝에서 다음 문단 글자까지 12pt 기준 간격(8.0px)을 둔다. 첫 글자모양
/// 8pt 로 잰 5.3px 는 그 아래 네 문단을 모두 약 3px 위로 당긴다.
fn tac_host_font_trailing_spacing_px(
    p: &Paragraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<f64> {
    let fs = p
        .char_shapes
        .iter()
        .filter_map(|cs| styles.char_styles.get(cs.char_shape_id as usize))
        .map(|cs| cs.font_size)
        .fold(0.0f64, f64::max);
    let ps = styles.para_styles.get(p.para_shape_id as usize)?;
    if fs <= 0.0 {
        return None;
    }
    // [#8582] 워드 호환 문서는 개체 아래끝이 기준선이고, 그 아래에 끝 표지의 아래쪽(한 줄
    // 높이의 1/4)이 붙는다(데스크톱 한컴 인쇄: 함초롬바탕 11pt 문단의 표 아래 465 HU).
    if let Some(mark) = crate::renderer::composer::word_compat_empty_paragraph_font_size(
        p,
        styles,
        ps.line_spacing_type,
    ) {
        let (_, spacing) = crate::renderer::corrected_line_metrics(
            0.0,
            0.0,
            mark,
            ps.line_spacing_type,
            ps.line_spacing,
        );
        return Some(mark * 0.25 + spacing);
    }
    let line = crate::renderer::corrected_line_height(
        hwpunit_to_px(400, dpi),
        fs,
        ps.line_spacing_type,
        ps.line_spacing,
    );
    Some(
        if ps.line_spacing_type == crate::model::style::LineSpacingType::Percent {
            line - fs
        } else {
            (line - fs).max(0.0)
        },
    )
}

/// 표의 측정된 높이 정보
#[derive(Debug, Clone)]
pub struct MeasuredTable {
    /// 문단 인덱스
    pub para_index: usize,
    /// 컨트롤 인덱스
    pub control_index: usize,
    /// 측정한 행의 소유 표까지 펼친 투명 래퍼 수. 분할기는 이 확정 결과를 소비한다.
    pub unwrapped_table_depth: usize,
    /// 총 높이 (px, 캡션 포함)
    pub total_height: f64,
    /// 행별 높이 목록 (px)
    pub row_heights: Vec<f64>,
    /// 원본 예약과 독립된 완료 셀의 테두리 행 높이. 부분 컷은 원본 예약을 소비한다.
    pub row_frame_heights: Option<Vec<f64>>,
    /// [편집 세션] 로드 시점(비편집) 측정의 행 배분 — 편집 재측정의 행별 하한 기준.
    /// 직전 측정이 아니라 이 값을 하한으로 써야 undo/삭제로 내용이 줄었을 때
    /// 행이 로드 배분까지 되돌아온다. 다만 가로로 넓힌 병합 셀이 더 적은 줄을
    /// 쓰면 그 셀이 차지하던 행의 하한도 낮춘다. 비편집 측정은 None(자기 자신이 기준).
    pub baseline_row_heights: Option<Vec<f64>>,
    /// 행별 하한 기준(`baseline_row_heights`, 없으면 이 측정)을 잰 때의 행 선언 높이(px).
    /// 편집으로 줄인 행 선언만큼 그 행의 하한을 낮추는 데 쓴다. 비어 있으면 낮추지 않는다.
    pub baseline_declared_row_heights: Vec<f64>,
    /// 조각이 실제 수용한 물리 행 상자의 소유 범위. 원본 전체 측정은 비어 있다.
    pub fragment_block_frames: Vec<(usize, usize)>,
    /// 앞 조각이 쪽 프레임에서 줄인 중첩 표 끝 행. 조각 배치만 채운다.
    pub nested_row_trims: Vec<crate::renderer::pagination::NestedRowTrim>,
    /// 캡션 높이 (px)
    pub caption_height: f64,
    /// 셀 간격 (px)
    pub cell_spacing: f64,
    /// 누적 행 높이 (cell_spacing 포함). len = row_heights.len() + 1
    /// cumulative_heights[0] = 0, cumulative_heights[i+1] = cumulative_heights[i] + row_heights[i] + cs_i
    /// cs_i = cell_spacing if i > 0, else 0
    pub cumulative_heights: Vec<f64>,
    /// 제목행 반복 여부
    pub repeat_header: bool,
    /// 행0에 제목 셀(is_header)이 있는지 여부
    pub has_header_cells: bool,
    /// 셀별 줄 단위 측정 데이터 (page_break == CellBreak일 때만 채움)
    pub cells: Vec<MeasuredCell>,
    /// 표 쪽 나눔 설정
    pub page_break: TablePageBreak,
    /// 각 행이 속한 rowspan 묶음 블록의 시작 행 (Task #398).
    /// 단일 행 블록(rowspan=1만 포함)이면 row_block_start[r] == r.
    /// 길이는 row_heights.len()와 동일. 빈 vec이면 모든 행이 단일 블록으로 간주.
    pub row_block_start: Vec<usize>,
    /// 각 행이 속한 rowspan 묶음 블록의 종료 행 (exclusive, Task #398).
    /// 단일 행 블록이면 row_block_end[r] == r + 1.
    pub row_block_end: Vec<usize>,
}
crate::storage::clone_fields!(MeasuredTable, {para_index, control_index, unwrapped_table_depth, total_height, row_heights, row_frame_heights, baseline_row_heights, baseline_declared_row_heights, fragment_block_frames, nested_row_trims, caption_height, cell_spacing, cumulative_heights, repeat_header, has_header_cells, cells, page_break, row_block_start, row_block_end});

/// 측정된 행 높이가 문서의 **행별 선언 높이**와 이미 일치하는가.
///
/// 일치하면 개체 높이와의 차이는 화해시킬 측정 오차가 아니다. 행 선언이 없는 행이
/// 하나라도 있으면 일치를 증명할 수 없으므로 거짓을 돌려 종전 경로를 유지한다 (#7147).
fn measured_rows_match_declared(measured: &MeasuredTable, declared_rows: &[f64]) -> bool {
    let row_count = measured.row_heights.len();
    if row_count == 0 {
        return false;
    }
    declared_rows.iter().enumerate().all(|(row, &declared)| {
        declared > 0.0 && (measured.row_heights[row] - declared).abs() <= 0.5
    })
}

/// 행 `row` 의 선언 높이(px) — 그 행에서 세로 병합 없는 칸의 최댓값.
pub(crate) fn declared_row_height_px(table: &Table, row: usize, dpi: f64) -> f64 {
    table
        .cells
        .iter()
        .filter(|cell| cell.row as usize == row && cell.row_span == 1)
        .map(|cell| hwpunit_to_px(cell.height as i32, dpi))
        .fold(0.0f64, f64::max)
}

/// 각 행의 현재 선언을 칸 순서와 무관하게 한 번에 모은다. 편집 전 기준 높이와는 다르다.
fn collect_declared_row_heights(table: &Table, scratch: &mut [f64], dpi: f64) {
    scratch.fill(0.0);
    for cell in table.cells.iter().filter(|cell| cell.row_span == 1) {
        if let Some(declared) = scratch.get_mut(usize::from(cell.row)) {
            *declared = declared.max(hwpunit_to_px(cell.height as i32, dpi));
        }
    }
}

/// 가로 여백 때문에 저장 글줄보다 줄이 늘어날 수 있는 병합 텍스트 표.
/// 크기 고정 표와 개체의 높이가 섞이는 표에는 저장 프레임 규칙을 유지한다.
pub(crate) fn reflowable_merged_text_table(table: &Table) -> bool {
    table.common.treat_as_char
        && !table.common.size_protect
        && table.cell_spacing == 0
        && table.cells.iter().any(|cell| cell.row_span > 1)
        && table
            .cells
            .iter()
            .all(|cell| cell.paragraphs.iter().all(|p| p.controls.is_empty()))
}

/// A plain HWPX cell whose saved ink already exceeds its own declaration.
/// Both measurement and paint use this witness before accepting a new line.
pub(crate) fn undersized_plain_stored_cell(
    table: &Table,
    cell: &crate::model::table::Cell,
) -> bool {
    !table.common.size_protect
        && cell.paragraphs.iter().all(|p| p.controls.is_empty())
        && super::float_placement::stored_plain_cell_ink_height(cell).is_some_and(|height| {
            i64::from(height) + i64::from(cell.effective_vertical_padding_hu(&table.padding))
                > i64::from(cell.height)
        })
}

/// [#9703] 「크기 고정」(개체 속성 크기 보호, `size_protect`) 표의 행 높이를 저장 칸
/// 높이로 둔다.
///
/// 한/글 2022(12.0.0.3747)는 크기 고정 표의 칸 내용이 칸보다 커져도 행을 키우지 않고
/// 넘친 줄을 그리지 않는다. 실측(`tests/fixtures/issue_9703/`): 2행 1열 표 첫 칸에
/// 줄 9개를 넣고 크기 고정을 켜 저장하면 칸 높이가 1282HU 그대로이고 PDF 의 첫 행이
/// 약 17px(=1282HU)이다. 크기 고정을 끈 같은 표는 내용만큼 약 187px 로 커진다.
/// 행 선언(세로 병합 없는 칸)이 없는 행은 측정값을 그대로 둔다. 측정과 배치가 같은
/// 행 높이를 쓰도록 두 경로가 이 함수를 같은 단계에서 호출한다.
pub(crate) fn keep_size_protected_declared_rows(
    table: &Table,
    row_heights: &mut [f64],
    scratch: &mut [f64],
    dpi: f64,
) {
    if !table.common.size_protect {
        return;
    }
    // [#2063] 병합 칸 배분이 끝난 행 버퍼에 행별 선언 높이를 한 번의 셀 순회로 모은다.
    debug_assert_eq!(scratch.len(), row_heights.len());
    collect_declared_row_heights(table, scratch, dpi);
    for (height, &declared) in row_heights.iter_mut().zip(scratch.iter()) {
        if declared > 0.0 {
            *height = declared;
        }
    }
}

/// 비편집 HWPX의 `noAdjust` 표에서 저장 행 경계를 측정·배치에 함께 적용한다.
/// 세로 병합 셀의 높이가 걸친 단일행 선언의 합과 맞는 경우만 신뢰한다.
/// 전체 표 높이와 행 선언 합의 작은 차이는 마지막 행의 잔여 공간으로 닫는다.
pub fn fit_stored_hwpx_no_adjust_rowspans(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> Option<MeasuredTable> {
    match fit_stored_hwpx_no_adjust_rowspans_with_storage(
        measured,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn fit_stored_hwpx_no_adjust_rowspans_with_storage<S: crate::storage::Storage>(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<Option<MeasuredTable>, S::Error> {
    crate::storage::with_optional(|failure| {
        let row_count = measured.row_heights.len();
        if table.common.text_wrap != TextWrap::TopAndBottom
            || table.raw_table_record_attr & 0x08 == 0
            || table.common.height == 0
            || row_count != table.row_count as usize
            || row_count < 2
            || !table.cells.iter().any(|cell| cell.row_span > 1)
        {
            return None;
        }

        let mut declared = crate::storage::optional(storage.filled(row_count, 0.0f64), failure)?;
        for cell in &table.cells {
            let row = cell.row as usize;
            if row >= row_count || cell.height == 0 || cell.height >= 0x8000_0000 {
                return None;
            }
            if cell.paragraphs.iter().any(|para| {
                !para.controls.is_empty()
                    || para.line_segs.is_empty()
                    || para
                        .line_segs
                        .iter()
                        .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
            }) {
                return None;
            }
            if cell.row_span == 1 {
                let height = hwpunit_to_px(cell.height as i32, dpi);
                if declared[row] > 0.0 && (declared[row] - height).abs() > 0.5 {
                    return None;
                }
                declared[row] = height;
            }
        }
        if declared.iter().any(|height| *height <= 0.0) {
            return None;
        }
        let target = hwpunit_to_px(table.common.height as i32, dpi)
            - measured.cell_spacing * (row_count - 1) as f64;
        if table.common.treat_as_char {
            if (declared.iter().sum::<f64>() - target).abs() > 0.1
                || declared
                    .iter()
                    .zip(&measured.row_heights)
                    .any(|(saved, actual)| (saved - actual).abs() > (saved * 0.15).max(12.0))
            {
                return None;
            }
        } else if declared
            .iter()
            .zip(&measured.row_heights)
            .any(|(saved, actual)| (saved - actual).abs() > 1.5)
        {
            return None;
        }
        for cell in table.cells.iter().filter(|cell| cell.row_span > 1) {
            let start = cell.row as usize;
            let end = start + cell.row_span as usize;
            if end > row_count
                || (declared[start..end].iter().sum::<f64>()
                    + measured.cell_spacing * (end - start - 1) as f64
                    - hwpunit_to_px(cell.height as i32, dpi))
                .abs()
                    > 0.5
            {
                return None;
            }
        }

        let last = target - declared[..row_count - 1].iter().sum::<f64>();
        let saved_last = declared[row_count - 1];
        let measured_content_floor = measured
            .cells
            .iter()
            .filter(|cell| cell.row == row_count - 1 && cell.row_span == 1)
            .map(|cell| cell.total_content_height)
            .fold(0.0f64, f64::max);
        let saved_content_floor = table
            .cells
            .iter()
            .filter(|cell| cell.row as usize == row_count - 1 && cell.row_span == 1)
            .map(|cell| {
                let pad = cell.effective_padding(&table.padding);
                cell.paragraphs
                    .iter()
                    .flat_map(|para| &para.line_segs)
                    .map(|seg| {
                        hwpunit_to_px(seg.vertical_pos, dpi)
                            + hwpunit_to_px(seg.line_height, dpi)
                            + hwpunit_to_px(pad.top as i32, dpi)
                            + hwpunit_to_px(pad.bottom as i32, dpi)
                    })
                    .fold(0.0f64, f64::max)
            })
            .fold(0.0f64, f64::max);
        if last <= 0.0
            || (saved_last - last).abs() > 12.0
            || last < measured_content_floor.max(saved_content_floor) - 0.5
        {
            return None;
        }
        declared[row_count - 1] = last;
        let mut fitted =
            crate::storage::optional(crate::storage::try_clone(measured, storage), failure)?;
        fitted.row_heights = declared;
        fitted.cumulative_heights =
            crate::storage::optional(storage.filled(row_count + 1, 0.0), failure)?;
        for (row, height) in fitted.row_heights.iter().enumerate() {
            fitted.cumulative_heights[row + 1] = fitted.cumulative_heights[row]
                + *height
                + if row > 0 { fitted.cell_spacing } else { 0.0 };
        }
        let previous_body = measured.row_heights.iter().sum::<f64>()
            + measured.cell_spacing * (row_count - 1) as f64;
        fitted.total_height += fitted.cumulative_heights[row_count] - previous_body;
        Some(fitted)
    })
}

/// 마지막 그림의 저장 앵커·높이·안 여백이 정확히 닫는 인라인 프레임을 보존한다.
pub(crate) fn fit_stored_inline_picture_frame(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> Option<MeasuredTable> {
    match fit_stored_inline_picture_frame_with_storage(
        measured,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn fit_stored_inline_picture_frame_with_storage<S: crate::storage::Storage>(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<Option<MeasuredTable>, S::Error> {
    crate::storage::with_optional(|failure| {
        let [cell] = table.cells.as_slice() else {
            return None;
        };
        if !table.common.treat_as_char
            || table.row_count != 1
            || table.col_count != 1
            || cell.row_span != 1
            || cell.col_span != 1
            || table.common.height <= cell.height
            || table.common.height >= 0x8000_0000
            || measured.row_heights.len() != 1
            || !super::cell_vpos_ladder_is_intact(&cell.paragraphs)
            || cell.paragraphs.iter().any(|para| {
                para.stored_text_partition_is_dirty()
                    || para.line_segs.is_empty()
                    || para
                        .line_segs
                        .iter()
                        .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
                    || para
                        .controls
                        .iter()
                        .any(|control| !matches!(control, Control::Picture(_)))
            })
        {
            return None;
        }
        let last = cell.paragraphs.last()?;
        let [Control::Picture(picture)] = last.controls.as_slice() else {
            return None;
        };
        if !last.text.trim().is_empty()
            || picture.common.treat_as_char
            || !picture.common.flow_with_text
            || picture.common.text_wrap != TextWrap::TopAndBottom
            || picture.common.vert_rel_to != VertRelTo::Para
            || picture.common.height == 0
            || !cell.paragraphs[..cell.paragraphs.len() - 1]
                .iter()
                .any(|para| {
                    para.controls
                        .iter()
                        .any(|control| matches!(control, Control::Picture(_)))
                })
        {
            return None;
        }
        let pad = cell.effective_padding(&table.padding);
        let end = i64::from(last.line_segs.first()?.vertical_pos)
            + i64::from(signed_hwpunit(picture.common.vertical_offset))
            + i64::from(picture.common.height)
            + i64::from(pad.top)
            + i64::from(pad.bottom);
        // 작은 초기 셀 높이 대신 실제 마지막 그림 끝이 닫는 프레임만 보존한다.
        // 일반 TAC 표의 낡은 개체 선언을 다시 최소 높이로 적용하지 않는다.
        if end != i64::from(table.common.height) {
            return None;
        }
        let height = hwpunit_to_px(table.common.height as i32, dpi);
        if height <= measured.row_heights[0] {
            return None;
        }
        let mut fitted =
            crate::storage::optional(crate::storage::try_clone(measured, storage), failure)?;
        fitted.total_height += height - fitted.row_heights[0];
        fitted.row_heights[0] = height;
        fitted.cumulative_heights =
            crate::storage::optional(storage.collect([0.0, height]), failure)?;
        Some(fitted)
    })
}

/// 저장 HWPX 인라인 표에서 마지막 LINE_SEG 줄간격을 측정기가
/// 행 높이에 한 번 더 실은 경우, 저장 cellSz 경계로 되돌린다.
///
/// 완전한 저장 표(개체 높이 == 선언 행합)와 컨트롤 없는 저장 줄만 대상으로 한다.
/// 각 줄의 `line_height`에는 이미 `line_spacing`이 포함되어 있으므로, 실측과
/// 선언의 차이가 마지막 줄간격과 같고 저장 잉크+패딩이 선언 안에 들 때만
/// 측정·배치가 함께 소비하는 MeasuredTable을 고친다.
pub fn trim_stored_hwpx_inline_row_trailing_spacing(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> Option<MeasuredTable> {
    match trim_stored_hwpx_inline_row_trailing_spacing_with_storage(
        measured,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn trim_stored_hwpx_inline_row_trailing_spacing_with_storage<
    S: crate::storage::Storage,
>(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<Option<MeasuredTable>, S::Error> {
    crate::storage::with_optional(|failure| {
        // 완결된 HWPX 1×1 CELL 프레임(모델 RowBreak)은 작은 초기 셀 높이를 저장할 수 있다.
        // 저장된 마지막 글자 끝과 안 여백의 합이 바깥 상자를 정확히 닫을 때만
        // 그 상자가 안 여백을 소유한다. 이어지는 셀의 중간 컷과는 다른 계약이다.
        let single_cell_frame = matches!(table.layout_page_break(), TablePageBreak::RowBreak)
            && table.row_count == 1
            && table.col_count == 1
            && table.cells.len() == 1
            && table.cells[0].vertical_padding_guard_height_hu(table) == table.common.height;
        if !table.common.treat_as_char
            || !(single_cell_frame
                || (matches!(table.layout_page_break(), TablePageBreak::RowBreak)
                    && table.row_count >= 2))
            || measured.row_heights.len() != table.row_count as usize
            || table.common.height == 0
            || table.cells.iter().any(|cell| cell.row_span != 1)
        {
            return None;
        }
        let row_count = measured.row_heights.len();
        let mut declared = crate::storage::optional(storage.filled(row_count, 0.0), failure)?;
        if single_cell_frame {
            declared[0] = hwpunit_to_px(table.common.height as i32, dpi);
        } else {
            collect_declared_row_heights(table, &mut declared, dpi);
        }
        if declared.iter().any(|height| *height <= 0.0)
            || (declared.iter().sum::<f64>()
                + measured.cell_spacing * declared.len().saturating_sub(1) as f64
                - hwpunit_to_px(table.common.height as i32, dpi))
            .abs()
                > 0.5
        {
            return None;
        }

        if !measured
            .row_heights
            .iter()
            .zip(&declared)
            .any(|(actual, saved)| actual - saved > 0.5)
        {
            return None;
        }

        // 칸이 행 순으로 저장되지 않아도 한 번만 읽는다. 한 칸이라도 저장 선을 넘으면
        // 같은 행에 마지막 줄간격이 일치하는 다른 칸이 있어도 줄일 수 없다.
        #[derive(Clone, Copy, PartialEq)]
        enum Trim {
            Unmatched,
            Matched,
            Rejected,
        }
        let mut rows =
            crate::storage::optional(storage.filled(row_count, Trim::Unmatched), failure)?;
        for cell in &table.cells {
            let row = usize::from(cell.row);
            if row >= row_count || rows[row] == Trim::Rejected {
                continue;
            }
            let excess = measured.row_heights[row] - declared[row];
            if excess <= 0.5 {
                continue;
            }
            if cell.paragraphs.is_empty()
                || cell.paragraphs.iter().any(|para| {
                    !para.controls.is_empty()
                        || para.line_segs.is_empty()
                        || para
                            .line_segs
                            .iter()
                            .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
                })
            {
                rows[row] = Trim::Rejected;
                continue;
            }
            let lines = cell.paragraphs.iter().flat_map(|para| &para.line_segs);
            let pad = cell.effective_padding(&table.padding);
            let saved_end = lines
                .clone()
                .map(|seg| i64::from(seg.vertical_pos) + i64::from(seg.line_height))
                .max()
                .unwrap_or(0)
                + i64::from(pad.top)
                + i64::from(pad.bottom);
            let fits = if single_cell_frame {
                saved_end == i64::from(table.common.height)
                    && lines.is_sorted_by_key(|seg| seg.vertical_pos)
            } else {
                saved_end <= i64::from(cell.height) + 3
            };
            if !fits {
                rows[row] = Trim::Rejected;
                continue;
            }
            let last_spacing = cell
                .paragraphs
                .last()
                .and_then(|para| para.line_segs.last())
                .map(|seg| hwpunit_to_px(seg.line_spacing, dpi))
                .unwrap_or(0.0);
            if last_spacing > 0.5 && (excess - last_spacing).abs() <= 0.5 {
                rows[row] = Trim::Matched;
            }
        }
        if !rows.contains(&Trim::Matched) {
            return None;
        }
        let mut fitted =
            crate::storage::optional(crate::storage::try_clone(measured, storage), failure)?;
        let mut reduction = 0.0;
        for (row, status) in rows.iter().enumerate() {
            if *status == Trim::Matched {
                reduction += fitted.row_heights[row] - declared[row];
                fitted.row_heights[row] = declared[row];
            }
        }
        fitted.cumulative_heights =
            crate::storage::optional(storage.filled(fitted.row_heights.len() + 1, 0.0), failure)?;
        for (row, height) in fitted.row_heights.iter().enumerate() {
            fitted.cumulative_heights[row + 1] = fitted.cumulative_heights[row]
                + *height
                + if row > 0 { fitted.cell_spacing } else { 0.0 };
        }
        fitted.total_height -= reduction;
        Some(fitted)
    })
}

/// 개체 선언 높이가 **행 경계**에 떨어지는가 — 곧 앞에서부터 정수 개의 행이
/// 정확히 그 높이를 채우는가. 채우면 그 값은 쪽 나뉘는 표의 첫 조각 높이로 읽을 수
/// 있고, 행 중간에서 끊기면 조각 경계일 수 없다 (#7147).
fn declared_height_lands_on_a_row_boundary(
    measured: &MeasuredTable,
    declared_rows: &[f64],
    target_body_height: f64,
) -> bool {
    rows_close_at_height(
        declared_rows.iter().copied(),
        measured.cell_spacing,
        target_body_height,
    )
}

/// 앞에서부터 쌓은 행 높이의 경계 가운데 하나가 `height` 에 떨어지는가.
fn rows_close_at_height(
    row_heights: impl Iterator<Item = f64>,
    cell_spacing: f64,
    height: f64,
) -> bool {
    let mut cumulative = 0.0f64;
    row_heights.enumerate().any(|(row, row_height)| {
        if row > 0 {
            cumulative += cell_spacing;
        }
        cumulative += row_height;
        (cumulative - height).abs() <= 0.5
    })
}

/// 개체 선언 높이가 선언 행 경계 `k` 에 떨어지고, 그 앞 행들은 측정이 선언과 같으며 경계를
/// 닫는 행 `k-1` 만 내용으로 선언보다 자랐는가. 그러면 개체 높이는 그 행을 선언 높이에서
/// 나누는 첫 조각 높이다 (#7147 의 행 경계 판정을, 끝 행이 자란 경우로 넓힌다).
fn declared_fragment_closes_on_a_grown_row(
    measured: &MeasuredTable,
    declared_rows: &[f64],
    target_body_height: f64,
) -> bool {
    let mut cumulative = 0.0f64;
    for (row, &declared) in declared_rows.iter().enumerate() {
        if row > 0 {
            cumulative += measured.cell_spacing;
        }
        if declared <= 0.0 {
            return false;
        }
        cumulative += declared;
        let measured_row = measured.row_heights[row];
        if (cumulative - target_body_height).abs() <= 0.5 {
            // 경계를 닫는 행은 선언보다 자랐고 다음 행이 남아 있어야 조각 경계다.
            return measured_row > declared + 0.5 && row + 1 < measured.row_heights.len();
        }
        if (measured_row - declared).abs() > 0.5 || cumulative > target_body_height + 0.5 {
            return false;
        }
    }
    false
}

pub fn fit_measured_table_to_declared_height(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> MeasuredTable {
    fit_measured_table_to_declared_height_with_outcome(measured, table, dpi).0
}

/// The boolean records a uniform shrink rejected by a content floor, after
/// the source frame and fit-window checks. A tail-only consumer must still
/// evaluate its own frame rather than infer eligibility from uniform success.
pub(crate) fn fit_measured_table_to_declared_height_with_outcome(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> (MeasuredTable, bool) {
    match fit_measured_table_to_declared_height_with_outcome_with_storage(
        measured,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// 저장 프레임 없이 재조판하는 그림 전용 칸의 안 여백은 실제 그림 상자를 소유한다.
/// 선언 높이 fit과 통째 표 수용이 같은 물리 하한을 판정할 때 함께 사용한다.
pub(crate) fn unstored_square_picture_cell_owns_padding(cell: &crate::model::table::Cell) -> bool {
    cell.paragraphs.iter().all(|para| {
        super::para_has_no_stored_line_segs(para)
            && para
                .text
                .chars()
                .all(|ch| ch.is_whitespace() || ch.is_control() || ch == '\u{FFFC}')
    }) && cell.paragraphs.iter().any(|para| {
        para.controls.iter().any(|control| {
            matches!(control, Control::Picture(picture)
                if !picture.common.treat_as_char
                    && picture.common.flow_with_text
                    && picture.common.text_wrap == TextWrap::Square)
        })
    })
}

/// 행과 행 사이의 간격까지가 본체다. 위아래 셀 간격은 별도로 표 전체 높이에
/// 포함하므로 최초 측정과 저장 높이에 맞춘 재분배 모두 같은 본체 높이를 쓴다.
fn declared_table_body_height(table: &Table, dpi: f64) -> f64 {
    (hwpunit_to_px(table.common.height as i32, dpi)
        - hwpunit_to_px(table.outer_cell_spacing_hu(), dpi))
    .max(0.0)
}

pub(crate) fn fit_measured_table_to_declared_height_with_outcome_with_storage<
    S: crate::storage::Storage,
>(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<(MeasuredTable, bool), S::Error> {
    let mut fitted = crate::storage::try_clone(measured, storage)?;
    // [#9005] 숨긴 안내문을 담아 잰 저장 표 높이는 지금 내용의 높이가 아니다.
    if fitted.row_heights.is_empty()
        || table.common.height == 0
        || table.stored_size_includes_hidden_guide()
    {
        return Ok((fitted, false));
    }

    let row_count = fitted.row_heights.len();
    let cell_spacing_total = fitted.cell_spacing * row_count.saturating_sub(1) as f64;
    let target_body_height = declared_table_body_height(table, dpi);
    let target_row_sum = (target_body_height - cell_spacing_total).max(0.0);
    let current_row_sum = fitted.row_heights.iter().sum::<f64>();
    if crate::renderer::float_placement::reflow_table_uses_row_height_constraints(table)
        && target_row_sum > current_row_sum + 0.5
    {
        return Ok((fitted, false));
    }

    // 선언 높이 보정은 #1510처럼 측정값과 저장값이 근소하게 어긋난 fixed-size 표에만
    // 적용한다. 콘텐츠가 선언 높이보다 훨씬 큰 표를 강제로 압축하면 행/중첩 표 분할
    // 페이지가 앞당겨진다(#1073).
    let min_reasonable = current_row_sum * 0.75;
    let max_reasonable = current_row_sum * 1.35;
    if target_row_sum < min_reasonable || target_row_sum > max_reasonable {
        return Ok((fitted, false));
    }

    // 뒤에서 누적 높이로 바꿀 버퍼를 먼저 행별 선언 비교에 쓴다.
    let mut cumulative = storage.filled(row_count + 1, 0.0)?;
    let declared = &mut cumulative[1..];
    collect_declared_row_heights(table, declared, dpi);

    // [#7147] 개체 높이가 **행 경계**에 떨어지면 그것은 표 전체 높이가 아니라
    // **쪽 나뉘는 표의 첫 조각** 높이다 — 그 값으로 행을 비례 축소하면 안 된다.
    //
    // 이 보정이 화해시키려는 것은 "측정이 저장 선언에서 근소하게 어긋났다"(#1510)이다.
    // 그런데 측정이 **행별 선언과 이미 일치**하는데도 개체 높이만 작은 표가 있고, 그
    // 차이의 뜻은 두 가지다. 둘을 가르는 것은 비율이 아니라 **행 경계 적중 여부**다.
    //
    // ```text
    //   시장구조조사 표 Ⅵ-5 (20행)  개체 366.6  누적 [22.7 … 345.0 366.6 388.2 … 453.1]
    //                                          → 15번 행 경계에 정확히 적중
    //   1480000-201900698 pi=303 (3행) 개체 130.2  누적 [47.0, 99.4, 144.7]
    //                                          → 어느 경계에도 안 맞음(행 중간)
    // ```
    //
    // 한/글 정본이 둘을 그렇게 그린다. 앞은 그 경계에서 쪽을 나누고 행 선언을 지킨다
    // (정본 1행 6.005mm ↔ 선언 6.004mm). 뒤는 나누지 않고 개체 높이 그대로 그린다
    // (정본 괘선 899 / 946 / 998 / 1029px → 표 높이 130px = 개체 130.2px).
    // 곧 행 중간에서 끊기는 개체 높이는 조각 경계일 수 없으므로 종전대로 화해한다.
    if measured_rows_match_declared(&fitted, declared)
        && declared_height_lands_on_a_row_boundary(&fitted, declared, target_body_height)
    {
        return Ok((fitted, false));
    }
    // 첫 조각의 마지막 행만 내용으로 자란 표도 같다. 그 행은 선언 높이만큼 첫 쪽에 놓이고
    // 나머지 줄은 다음 쪽으로 이어진다(1613000 185쪽 29×3 표: 개체 58227HU = 행 0–26 선언 합,
    // 행 26 은 두 줄로 38.4px 까지 자라지만 한/글 2020 정본은 첫 줄만 185쪽에 두고 둘째 줄을
    // 186쪽 첫머리에 둔다. 앞 행들은 모두 선언 28.4·45.4·27.3px 그대로다).
    if declared_fragment_closes_on_a_grown_row(&fitted, declared, target_body_height) {
        return Ok((fitted, false));
    }

    // [#5879] 그 창 안이라도 **내용이 필요로 하는 높이 아래로는 줄이지 않는다.**
    //
    // 위 25% 창은 "근소한 어긋남"을 노렸지만 비율만 본다. 저장 선언 높이가 낡은 문서에서는
    // 17% 축소도 글줄을 통째로 삼킨다 — `samples/issue4514/sample1-repro.hwp` 19쪽은
    // 측정 683.9px 표를 선언 565.8px 로 0.829배 줄인다. 그러면 표가 쪽에 "들어간다"고
    // 판정돼 분할되지 않고, 줄들은 그대로 그려진 뒤 셀 clip 이 지운다(4줄 소실, 다음 쪽에
    // 이어지지도 않는다 — #5784).
    //
    // 그래서 축소가 어느 한 행이라도 **글줄 높이 합** 아래로 내리면 보정을 건너뛴다.
    //
    // 하한은 패딩을 뺀 순수 내용이다 — 패딩은 눌러도 되고, #1510 이 그 경우다:
    // `decl=37.3 req=41.1 content=37.3 pad=3.8` 처럼 선언 높이가 패딩을 안 담아
    // 줄어드는 몫이 정확히 패딩이면 글자는 하나도 안 잘린다. 반면 #5879 는
    // `decl=541.0 req=589.2 content=585.5` 로 내용 자체가 선언보다 크다.
    // 늘리는 방향(scale >= 1)과 내용을 안 자르는 축소는 종전 그대로다.
    if target_row_sum > 0.0 && current_row_sum > 0.0 {
        let scale = target_row_sum / current_row_sum;
        if scale < 1.0 {
            // #1510은 표 기본 여백을 줄일 수 있지만, 그림 전용 칸과 자체 여백을 쓰는 칸은
            // 안 여백까지 보존한다(#10831). 같은 좌표의 원본 중 하나라도 소유하면 포함한다.
            let mut owns_padding = std::collections::HashSet::new();
            for cell in &table.cells {
                if cell.apply_inner_margin || unstored_square_picture_cell_owns_padding(cell) {
                    storage.insert_set(
                        &mut owns_padding,
                        (usize::from(cell.row), usize::from(cell.col)),
                    )?;
                }
            }
            // 한 행의 최댓값이 한계를 넘는지는 그 행의 칸 하나라도 넘는지와 같다.
            let cuts_content = fitted.cells.iter().any(|cell| {
                if cell.row_span != 1 || cell.row >= row_count {
                    return false;
                }
                let padding = if owns_padding.contains(&(cell.row, cell.col)) {
                    cell.padding_top.max(0.0) + cell.padding_bottom.max(0.0)
                } else {
                    0.0
                };
                let floor = cell.total_content_height + padding;
                floor > 0.0 && fitted.row_heights[cell.row] * scale < floor - 0.5
            });
            if cuts_content {
                return Ok((fitted, true));
            }
        }
    }

    if target_row_sum > 0.0 && (current_row_sum - target_row_sum).abs() > 0.5 {
        if current_row_sum > 0.0 {
            let scale = target_row_sum / current_row_sum;
            for row_height in &mut fitted.row_heights {
                *row_height *= scale;
            }
        } else {
            let per_row = target_row_sum / row_count as f64;
            for row_height in &mut fitted.row_heights {
                *row_height = per_row;
            }
        }
    }

    fitted.cumulative_heights = cumulative;
    for (idx, row_height) in fitted.row_heights.iter().enumerate() {
        let cell_spacing = if idx > 0 { fitted.cell_spacing } else { 0.0 };
        fitted.cumulative_heights[idx + 1] =
            fitted.cumulative_heights[idx] + row_height + cell_spacing;
    }

    let previous_body_height =
        current_row_sum + measured.cell_spacing * row_count.saturating_sub(1) as f64;
    let caption_and_spacing = (measured.total_height - previous_body_height).max(0.0);
    fitted.total_height = target_body_height + caption_and_spacing;
    Ok((fitted, false))
}

/// 축소-fit 대상 표에서, 중첩 표 없는 텍스트 행의 측정 높이가 그 행의 선언
/// 높이(cellSz)를 1.5배 넘게 초과하는가 — 저장-측정 드리프트(수 %)나 중첩 표
/// viewport 과대측정(76076)이 아니라 셀 편집으로 실제 콘텐츠가 자란 신호다.
/// 이때 선언 총높이로 압축하면 커진 행의 몫을 다른 행이 빼앗겨 내부가 위로
/// 밀리고, fit 판정이 과소해져 RowBreak 분할이 시작되지 않는다.
pub fn measured_table_has_grown_text_row(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> bool {
    match measured_table_has_grown_text_row_with_storage(
        measured,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn measured_table_has_grown_text_row_with_storage<S: crate::storage::Storage>(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    let declared_rows = table.get_row_heights_with_storage(storage)?;
    if declared_rows.len() != measured.row_heights.len() {
        return Ok(false);
    }
    let row_has_nested_table = |row: usize| {
        table.cells.iter().any(|cell| {
            cell.row as usize == row
                && cell.paragraphs.iter().any(|p| {
                    p.controls
                        .iter()
                        .any(|c| matches!(c, crate::model::control::Control::Table(_)))
                })
        })
    };
    Ok(measured
        .row_heights
        .iter()
        .enumerate()
        .zip(declared_rows.iter())
        .any(|((row, measured_h), declared_hu)| {
            let declared_px = hwpunit_to_px(*declared_hu as i32, dpi);
            declared_px > 0.0 && *measured_h > declared_px * 1.5 + 8.0 && !row_has_nested_table(row)
        }))
}

/// 빈 host의 native HWP5 RowBreak 표에서 마지막 중첩 셀만 선언 높이를 초과해
/// 과대 측정된 경우, 앞 행의 실제 경계는 보존하고 마지막 행만 선언 총높이에 맞춘다.
///
/// 일반 `fit_measured_table_to_declared_height`는 모든 행을 비율로 줄인다. 그러나
/// 76076의 비용/편익 표는 앞의 짧은 행들이 한컴 PDF의 저장 `cellSz` 경계와 이미
/// 일치하고, 마지막 `근거설명` 행의 1×1 비-TAC 자식 표만 parent viewport의
/// Center 정렬 때문에 커진다. 그 상태에서 전체 비율 축소를 하면 정상 행 경계까지
/// 바뀌므로, 정확히 마지막 중첩 행에만 부족분을 회수한다.
///
/// 호출자는 native HWP5의 빈 TopAndBottom host라는 저장 계약을 별도로 확인해야
/// 한다. 이 helper는 문서 구조와 측정/선언 차이만 검증한다.
pub fn fit_measured_table_nested_tail_to_declared_height(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> Option<MeasuredTable> {
    match fit_measured_table_nested_tail_to_declared_height_with_storage(
        measured,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn fit_measured_table_nested_tail_to_declared_height_with_storage<
    S: crate::storage::Storage,
>(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<Option<MeasuredTable>, S::Error> {
    crate::storage::with_optional(|failure| {
        let row_count = measured.row_heights.len();
        if row_count < 2 || table.row_count as usize != row_count || table.common.height == 0 {
            return None;
        }

        let last_row = row_count - 1;
        // 이 fit은 일반 "마지막 행에 1×1 표가 있는" 표를 위한 것이 아니다. HWP5
        // RowBreak 저장 계약의 짧은 tail은 첫 문단이 text 없는 단일 child owner이고,
        // 뒤에는 vpos=0의 빈 reset만 남는다. marker HWPX까지 profile 범위를 넓길 때
        // 느슨한 기존 조건을 그대로 쓰면 일반 nested table의 declared height도 회수해
        // 원본/재파스 수직 기준선이 달라진다 (#1939 p23/p39/p70).
        let last_row_owned_block_child = table.cells.iter().find_map(|cell| {
            if cell.row as usize != last_row || cell.row_span != 1 {
                return None;
            }
            let host = cell.paragraphs.first()?;
            let mut children = host.controls.iter().filter_map(|control| match control {
                Control::Table(child) => Some(child.as_ref()),
                _ => None,
            });
            let child = children.next()?;
            (host.text.trim().is_empty()
                && children.next().is_none()
                && cell.paragraphs.iter().skip(1).all(|paragraph| {
                    paragraph.text.trim().is_empty()
                        && paragraph.controls.is_empty()
                        && paragraph.line_segs.len() <= 1
                        // 양의 저장 원점은 child 뒤에서 공간을 소비하는 실제 줄이다.
                        // 빈 문자열이라는 이유로 reset으로 취급해 높이를 회수하지 않는다.
                        && paragraph
                            .line_segs
                            .first()
                            .is_none_or(|line| line.vertical_pos == 0)
                })
                && !child.common.treat_as_char
                && child.row_count == 1
                && child.col_count == 1
                && child.cells.len() == 1)
                .then_some(child)
        });
        let last_row_owned_block_child = last_row_owned_block_child?;

        let spacing_total = measured.cell_spacing * row_count.saturating_sub(1) as f64;
        let target_row_sum =
            (hwpunit_to_px(table.common.height as i32, dpi) - spacing_total).max(0.0);
        let current_row_sum = measured.row_heights.iter().sum::<f64>();
        let prefix_sum = measured.row_heights[..last_row].iter().sum::<f64>();
        let current_tail = measured.row_heights[last_row];
        let target_tail = target_row_sum - prefix_sum;

        // 마지막 child가 실제로 공간을 필요로 하는 경우만, 그리고 대상 행만의
        // 축소로 해결되는 작은 측정 drift만 허용한다. 큰 차이는 선언높이가 stale-min인
        // 문서일 수 있으므로 기존 콘텐츠 기반 분할에 맡긴다.
        let reduction = current_tail - target_tail;
        // 일반 nested tail은 큰 선언/실측 차이를 stale height로 간주해 fit하지 않는다.
        // 단, native RowBreak의 마지막 empty-host 1×1 short child는 기준 PDF가 parent
        // 선언 viewport에서 첫 visual line을 먼저 소유하고 다음 fragment로 이어 그린다.
        // 이 구조만 child table의 stored height가 parent보다 큰 것으로 식별된다. p33/p34의
        // 일반 nested-table 반례는 child <= parent라 여기로 들어오지 않는다.
        let owner_short_child_overflow = last_row_owned_block_child
            .cells
            .first()
            .is_some_and(|cell| cell.paragraphs.len() <= 3)
            && last_row_owned_block_child.common.height > table.common.height;
        if target_tail <= 0.0
            || reduction <= 0.5
            || current_row_sum <= target_row_sum
            || (!owner_short_child_overflow
                && (reduction > 64.0 || target_tail < current_tail * 0.85))
        {
            return None;
        }

        let mut fitted =
            crate::storage::optional(crate::storage::try_clone(measured, storage), failure)?;
        fitted.row_heights[last_row] = target_tail;
        fitted.cumulative_heights =
            crate::storage::optional(storage.filled(row_count + 1, 0.0), failure)?;
        for (idx, row_height) in fitted.row_heights.iter().enumerate() {
            let spacing = if idx > 0 { fitted.cell_spacing } else { 0.0 };
            fitted.cumulative_heights[idx + 1] =
                fitted.cumulative_heights[idx] + row_height + spacing;
        }
        let previous_body_height = current_row_sum + spacing_total;
        let caption_and_spacing = (measured.total_height - previous_body_height).max(0.0);
        fitted.total_height = target_row_sum + spacing_total + caption_and_spacing;
        Some(fitted)
    })
}

/// [#5906] 미편집 저장 자리차지 표에서 **마지막 행만 저장 선언(cellSz)으로
/// 잡히고 그 안에 여유가 남을 때**, 앞 행 경계는 그대로 두고 마지막 행에서만
/// 측정−선언 드리프트를 회수한다.
///
/// 페인트 경로의 `fit_row_heights_to_common_height` 는 이미 같은 일을 **키우는
/// 방향으로만** 한다 — 측정 합이 표 선언높이(hp:sz)보다 작으면 남는 몫을 마지막
/// 행에 몰아준다. 줄어드는 방향은 그대로 버려져서, 측정이 선언을 몇 px 넘긴 표는
/// 그 초과분 때문에 본문 바닥을 넘겨 쪽이 갈린다.
///
/// `samples/float-stack-defer.hwp` 의 두 번째 12행 표가 그 경우다. 한글 2022 정본은
/// 2쪽 한 장에 12행을 모두 담고(괘선 실측 90.86pt→770.64pt = 679.78pt ≒ 선언
/// 68051HU), 앞 11행 경계는 rhwp 측정과 ±1px 로 같다. 다른 것은 마지막 행뿐이다 —
/// 정본 70.48px, rhwp 는 저장 cellSz 그대로 77.37px. 차이 6.89px 는 rhwp 측정 합이
/// 표 선언높이를 넘긴 양과 정확히 같다. 그 6.89px 때문에 마지막 두 행이 3쪽으로
/// 밀린다.
///
/// 그래서 회수는 마지막 행 한 곳에서만, 그리고 그 행의 저장 줄 내용(line_segs +
/// 패딩) 아래로는 내려가지 않는 범위에서만 한다. 마지막 행이 콘텐츠에 밀려 커진
/// 행이면(측정 ≠ 선언) 회수할 여유가 없다고 보고 손대지 않는다.
///
/// 호출자는 HWP5/HWPX의 미편집 TopAndBottom 저장 프레임을 확인한다.
/// 호스트의 캡션 글자 유무는 행 프레임의 유효성 근거가 아니다.
/// 이 helper는 마지막 행의 형상과 측정/선언 차이만 검증한다.
pub fn fit_measured_table_declared_tail_to_declared_height(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
) -> Option<MeasuredTable> {
    match fit_measured_table_declared_tail_to_declared_height_with_storage(
        measured,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn fit_measured_table_declared_tail_to_declared_height_with_storage<
    S: crate::storage::Storage,
>(
    measured: &MeasuredTable,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<Option<MeasuredTable>, S::Error> {
    crate::storage::with_optional(|failure| {
        let rows = crate::storage::optional(
            fit_stored_declared_tail_row_heights_with_storage(
                &measured.row_heights,
                measured.cell_spacing,
                table,
                dpi,
                storage,
            ),
            failure,
        )??;
        let spacing_total = measured.cell_spacing * rows.len().saturating_sub(1) as f64;
        let previous_body_height = measured.row_heights.iter().sum::<f64>() + spacing_total;
        let caption_and_spacing = (measured.total_height - previous_body_height).max(0.0);
        let mut fitted =
            crate::storage::optional(crate::storage::try_clone(measured, storage), failure)?;
        fitted.row_heights = rows;
        fitted.cumulative_heights =
            crate::storage::optional(storage.filled(fitted.row_heights.len() + 1, 0.0), failure)?;
        for (index, height) in fitted.row_heights.iter().enumerate() {
            let spacing = if index > 0 { fitted.cell_spacing } else { 0.0 };
            fitted.cumulative_heights[index + 1] =
                fitted.cumulative_heights[index] + height + spacing;
        }
        fitted.total_height =
            fitted.row_heights.iter().sum::<f64>() + spacing_total + caption_and_spacing;
        Some(fitted)
    })
}

/// 측정 캐시 유무와 관계없이 같은 실제 행 높이·원본 줄 하한으로 끝 행을 확정한다.
/// 호출자는 수정하지 않은 저장 표의 조판 계약을 확인한다.
pub fn fit_stored_declared_tail_row_heights(
    row_heights: &[f64],
    cell_spacing: f64,
    table: &Table,
    dpi: f64,
) -> Option<Vec<f64>> {
    match fit_stored_declared_tail_row_heights_with_storage(
        row_heights,
        cell_spacing,
        table,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn fit_stored_declared_tail_row_heights_with_storage<S: crate::storage::Storage>(
    row_heights: &[f64],
    cell_spacing: f64,
    table: &Table,
    dpi: f64,
    storage: &S,
) -> Result<Option<Vec<f64>>, S::Error> {
    crate::storage::with_optional(|failure| {
        let last_row = row_heights.len().checked_sub(1)?;
        let target_tail = crate::renderer::table_row_frame::declared_tail_row_height(
            table,
            row_heights,
            cell_spacing,
            dpi,
        )?;
        let mut fitted = crate::storage::optional(storage.copy_slice(row_heights), failure)?;
        fitted[last_row] = target_tail;
        Some(fitted)
    })
}

/// 셀의 줄 단위 측정 정보 (행 내부 분할용)
#[derive(Debug, Clone)]
pub struct MeasuredCell {
    /// 행 인덱스
    pub row: usize,
    /// 열 인덱스
    pub col: usize,
    /// 행 병합 수
    pub row_span: usize,
    /// 상단 패딩 (px)
    pub padding_top: f64,
    /// 하단 패딩 (px)
    pub padding_bottom: f64,
    /// 측정한 셀의 열 폭과 좌우 패딩으로 확정한 본문 폭(px).
    pub content_width: f64,
    /// 전체 줄별 높이 (모든 문단의 줄을 평탄화, px).
    /// 각 값 = line_height + line_spacing. 마지막 줄은 line_spacing 제외.
    pub line_heights: Vec<f64>,
    /// 총 콘텐츠 높이 (line_heights의 합, px)
    pub total_content_height: f64,
    /// 문단별 줄 수 (평탄화된 인덱스를 문단/줄로 역매핑용)
    pub para_line_counts: Vec<usize>,
    /// 셀 내 중첩 표 포함 여부
    pub has_nested_table: bool,
    /// [Task #1073] 셀이 분할 가능한 단일 중첩 표(텍스트 없는 문단 + 2행 이상)를 가지면
    /// 그 표의 행 수 또는 현재 재조판 프레임이 발행한 중첩 분할 줄 수다.
    /// 아니면0. `is_row_splittable`가 실제 셀 유닛 컷의 시도 가능성을 판정한다.
    pub nested_split_row_count: usize,
    /// [#8688] 글줄 뒤에 문단 기준 자리차지 그림(비글자취급)이 있다. 한/글 2024·2020 Print
    /// 합성 대조에서 «나눔» 행의 이 그림이 남은 공간에 들지 않으면 그림만 다음 조각으로
    /// 넘어가고 칸의 글줄은 현재 조각에 남는다. 그래서 글줄이 하나뿐인 행도 그 그림 앞에서
    /// 나눌 수 있다.
    pub deferrable_top_and_bottom_picture: bool,
}
crate::storage::clone_fields!(MeasuredCell, {row, col, row_span, padding_top, padding_bottom, content_width, line_heights, total_content_height, para_line_counts, has_nested_table, nested_split_row_count, deferrable_top_and_bottom_picture});

/// 구역 전체의 측정 결과.
///
/// 두 필드의 소비자가 다르다. 프로덕션 페이지네이션은 `tables` 만 읽는다 —
/// `DocumentCore::paginate_pass` 가 `TypesetEngine::typeset_section_with_variant` 에
/// 넘기는 것이 `measured.tables` 뿐이고, 문단 높이는 `TypesetEngine::format_paragraph`
/// 가 자기 안에서 다시 만든다.
#[derive(Debug, Clone)]
pub struct MeasuredSection {
    /// 문단별 측정 정보 — **프로덕션 페이지네이션은 읽지 않는다**(#4605).
    ///
    /// 읽는 곳은 셋뿐이다.
    /// - `Paginator::paginate_with_measured_opts` — `RHWP_USE_PAGINATOR=1` 폴백과
    ///   구역 0개 문서의 빈 결과 생성에서만 돈다.
    /// - `dump-pages` 계열 진단 출력.
    /// - `measure_section_selective`/`measure_section_incremental` 의 자기 캐시.
    ///
    /// 이 필드를 프로덕션 경로로 착각해 수정 위치를 잘못 잡은 일이 #4333 계열에서
    /// 두 번 있었다(그때마다 "고쳤는데 아무 일도 안 일어남"으로 끝났다). 본문 문단
    /// 높이를 바꾸려면 `TypesetEngine::format_paragraph` 와
    /// `LayoutEngine::layout_partial_paragraph` 를 고쳐야 한다.
    pub fallback_paragraphs: Vec<MeasuredParagraph>,
    /// 표별 측정 정보 (문단 내 인라인 표). 프로덕션 페이지네이션이 읽는 유일한 필드다.
    pub tables: Vec<MeasuredTable>,
}
crate::storage::clone_fields!(MeasuredSection, {fallback_paragraphs, tables});

/// 높이 측정 엔진
pub struct HeightMeasurer {
    dpi: f64,
    section_column_spacing_hu: std::cell::Cell<Option<i32>>,
    is_hwp3_variant: bool,
    stored_geometry_policy: crate::model::provenance::StoredGeometryPolicy,
    is_native_hwp5: bool,
    hwp5_origin_hwpx: bool,
    hwpx_stored_layout: bool,
    session_edited: bool,
    use_hwp3_origin_flow_spacing_before: bool,
    render_normalization:
        std::sync::Arc<crate::renderer::render_normalization::RenderNormalizationOverlay>,
    /// [#6175] 이 구역의 용지/쪽 기준 어울림 개체 흐름 증거 — 저장 행 admission의
    /// 외부-기하 증거. 측정과 렌더가 같은 증거를 써야 두 경로가 갈리지 않는다.
    float_carve_evidence: Vec<crate::renderer::float_placement::FloatCarveEvidence>,
    /// Measurement-session owner for the same derived probe used by layout.
    /// A new measurer starts a new source/style revision scope.
    single_line_overflow_cache: SingleLineOverflowCache,
}

/// [#6299] 이 저장 seg 가 **앞 줄의 가로 조각**인가 — 같은 물리 줄의 오른쪽 조각.
///
/// 어울림(SQUARE) 개체를 낀 문단의 글줄은 개체 좌·우로 쪼개지고, 한글은 그 짝을
/// **같은 `vertical_pos`** 로 적어 둔다. 조각마다 줄 높이를 더하면 문단이 조각 수만큼
/// 부푼다 — 156518878 1쪽 머리글 칸은 seg 6개(물리 줄 3개)라 content 가 68.3px 대신
/// 136.5px 이 됐고, 칸이 `vertAlign=CENTER` 라 내용이 27.9pt 아래로 내려와 다음 행과
/// 겹쳤다.
///
/// **⚠ 판별은 `column_start` 가 함께 달라야 한다.** 같은 `vertical_pos` 쌍에는 세 가지
/// 뜻이 있고(좌우분할 · 쪽 리셋 · 중복), **이중 계상이 실제로 드러나는 것은 좌우분할
/// 하나뿐**이다. cs·sw 가 같은 쌍(쪽 리셋·중복)은 렌더 결함이 0 이라 건드리면 안 된다
/// — 10k 모집단 실측에서 확인된 구분이다.
/// bit31 행도 FIRST..LAST·비중첩 수평 구간이 물리 행 소유를 입증하면 같은 전진을 공유한다.
pub(crate) fn stored_seg_is_row_fragment(para: &Paragraph, idx: usize) -> bool {
    use crate::model::paragraph::LineSeg;
    let segs = &para.line_segs;
    if idx == 0 || idx >= segs.len() {
        return false;
    }
    let (cur, prev) = (&segs[idx], &segs[idx - 1]);
    cur.vertical_pos == prev.vertical_pos
        && cur.column_start != prev.column_start
        && ((cur.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && prev.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            || crate::renderer::stored_line_ladder::has_declared_fragment_boundary(para, idx))
}

/// 그림만 담은 셀에서 서로 겹쳐 기록된 저장 줄의 실제 세로 범위를 반환한다.
///
/// 한/글은 스크린샷을 넣은 1×1 셀에서 같은 그림 높이의 LINE_SEG를 둘 기록할 수
/// 있다. 두 번째 줄의 vpos는 첫 그림 상자 안에 있으므로 실제로는 새 줄이 아니라
/// 같은 그림의 후속 control 범위다. 이를 줄 수만큼 합산하면 셀과 표가 거의 두 배로
/// 자라며, 뒤의 본문과 꼬리말이 용지 밖으로 밀린다 (#7333).
///
/// 텍스트가 없고, 글자처럼 취급되는 그림이 그 범위를 소유하며, 모든 저장 줄이 첫
/// 그림 상자 안에서 서로 겹친다는 세 조건을 요구한다. 일반 다줄 셀·겹친 도형·표는
/// 이 경로를 사용하지 않는다.
///
/// 줄간격 0% 문단은 모든 줄을 같은 위에 놓는다. 음수 줄간격이 그 겹침을 기록하므로 첫 줄이
/// 가장 큰 그림을 담지 않아도 겹친 범위를 쓴다(#11167). 줄간격이 음수가 아닌 같은 `vpos` 는
/// 새 쪽의 원점일 수 있어 합치지 않는다. 측정과 배치의 행 높이가 함께 쓴다.
pub(crate) fn object_only_tac_picture_line_extent_px(para: &Paragraph, dpi: f64) -> Option<f64> {
    if !para.text.trim().is_empty() {
        return None;
    }

    let picture_height = para
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Picture(picture) if picture.common.treat_as_char => {
                Some(i64::from(picture.common.height))
            }
            _ => None,
        })
        .max()?;
    if picture_height <= 0 {
        return None;
    }

    let segs: Vec<&LineSeg> = para
        .line_segs
        .iter()
        .filter(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
        .collect();
    let first = *segs.first()?;
    if segs.len() < 2 || first.line_height <= 0 {
        return None;
    }

    let first_top = i64::from(first.vertical_pos);
    let first_bottom = first_top + i64::from(first.line_height);
    let lines_share_top = segs.iter().all(|seg| {
        seg.vertical_pos == first.vertical_pos
            && seg.column_start == first.column_start
            && seg.line_height > 0
            && seg.line_spacing < 0
    });
    let bottom = segs
        .iter()
        .map(|seg| i64::from(seg.vertical_pos) + i64::from(seg.line_height))
        .max()?;
    if lines_share_top && bottom - first_top >= picture_height {
        return Some(hwpunit_to_px((bottom - first_top) as i32, dpi));
    }
    if i64::from(first.line_height) < picture_height
        || !segs.iter().all(|seg| {
            let top = i64::from(seg.vertical_pos);
            let bottom = top + i64::from(seg.line_height);
            top >= first_top && top < first_bottom && bottom <= first_bottom + picture_height / 20
        })
    {
        return None;
    }

    Some(hwpunit_to_px((bottom - first_top) as i32, dpi))
}

impl HeightMeasurer {
    pub fn new(dpi: f64) -> Self {
        Self {
            dpi,
            section_column_spacing_hu: std::cell::Cell::new(None),
            is_hwp3_variant: false,
            stored_geometry_policy: Default::default(),
            is_native_hwp5: false,
            hwp5_origin_hwpx: false,
            hwpx_stored_layout: false,
            session_edited: false,
            use_hwp3_origin_flow_spacing_before: false,
            render_normalization: std::sync::Arc::new(
                crate::renderer::render_normalization::RenderNormalizationOverlay::default(),
            ),
            float_carve_evidence: Vec::new(),
            single_line_overflow_cache: SingleLineOverflowCache::default(),
        }
    }

    /// [#6175] 구역 문단에서 모은 용지/쪽 기준 어울림 개체 흐름 증거를 싣는다.
    pub(crate) fn with_float_carve_evidence(
        mut self,
        evidence: Vec<crate::renderer::float_placement::FloatCarveEvidence>,
    ) -> Self {
        self.float_carve_evidence = evidence;
        self
    }

    pub fn with_hwp3_variant(mut self, enabled: bool) -> Self {
        self.is_hwp3_variant = enabled;
        self.use_hwp3_origin_flow_spacing_before = enabled;
        self
    }

    pub fn with_legacy_hwp3_stored_geometry(mut self, enabled: bool) -> Self {
        self.stored_geometry_policy = enabled.into();
        self
    }

    /// 측정과 배치가 같은 저장 기하 수용 정책을 소비한다.
    pub fn with_stored_geometry_policy(
        mut self,
        policy: crate::model::provenance::StoredGeometryPolicy,
    ) -> Self {
        self.stored_geometry_policy = policy;
        self
    }

    /// [#4533] hwp5 네이티브 프로파일 — 저장 vpos 사다리를 셀 콘텐츠 끝점의
    /// 정본으로 신뢰할 수 있는 문서에서만 켠다 (HWPX 계산-lineseg 제외).
    pub fn with_native_hwp5(mut self, enabled: bool) -> Self {
        self.is_native_hwp5 = enabled;
        self
    }

    /// 저장 HWPX의 배경 표 역할을 실제 배치와 같은 프로파일로 판정한다.
    pub fn with_hwpx_stored_layout(mut self, enabled: bool) -> Self {
        self.hwpx_stored_layout = enabled;
        self
    }

    /// HWP5에서 변환한 저장 그림 사다리도 배치와 같은 출처로 측정한다.
    pub(crate) fn with_hwp5_origin_hwpx(mut self, enabled: bool) -> Self {
        self.hwp5_origin_hwpx = enabled;
        self
    }

    /// 편집 세션(native HWP5 편집 명령 후) — 재측정 행 높이에 로드 시점 배분을
    /// 하한으로 적용해, 편집한 행만 성장하고 다른 행의 저장 배분이 보존되게 한다.
    pub fn with_session_edited(mut self, enabled: bool) -> Self {
        self.session_edited = enabled;
        self
    }

    pub fn with_hwp3_origin_flow_spacing_before(mut self, enabled: bool) -> Self {
        self.use_hwp3_origin_flow_spacing_before = enabled;
        self
    }

    pub fn with_render_normalization(
        mut self,
        overlay: std::sync::Arc<crate::renderer::render_normalization::RenderNormalizationOverlay>,
    ) -> Self {
        self.single_line_overflow_cache.use_source(&overlay);
        self.render_normalization = overlay;
        self
    }

    pub fn with_default_dpi() -> Self {
        Self::new(DEFAULT_DPI)
    }

    /// 그림 문단에 저장 줄이 없어도 앞뒤의 같은 모양 빈 줄이 정확히 이어지면
    /// 그림은 두 줄 사이에서 자기 높이와 줄 간격만큼 전진한다. 이때 그림 바닥만
    /// 셀 원점에서 재면 중첩 표가 앞뒤 줄을 잃고, 부모의 합성 줄도 짧아진다.
    fn unstored_picture_advance_px(
        &self,
        cell: &crate::model::table::Cell,
        index: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if !self.hwpx_stored_layout
            || self.session_edited
            || cell.dirty_flag
            || cell.text_direction != 0
        {
            return None;
        }
        let host = cell.paragraphs.get(index)?;
        let [Control::Picture(picture)] = host.controls.as_slice() else {
            return None;
        };
        let before = cell.paragraphs.get(index.checked_sub(1)?)?;
        let after = cell.paragraphs.get(index + 1)?;
        let start = crate::renderer::table_row_frame::clean_single_saved_line(before)?;
        let end = crate::renderer::table_row_frame::clean_single_saved_line(after)?;
        let shape = styles.para_styles.get(host.para_shape_id as usize)?;
        if !picture.common.treat_as_char
            || picture.caption.is_some()
            || picture.common.margin.top != 0
            || picture.common.margin.bottom != 0
            || !crate::renderer::para_has_no_stored_line_segs(host)
            || host.stored_text_partition_is_dirty()
            || host.cell_format_vpos_dirty
            || host.column_type != crate::model::paragraph::ColumnBreakType::None
            || !host.text.trim().is_empty()
            || shape.spacing_before != 0.0
            || shape.spacing_after != 0.0
            || [before, after].iter().any(|p| {
                !p.controls.is_empty()
                    || !p.text.trim().is_empty()
                    || p.para_shape_id != host.para_shape_id
            })
            || start.line_spacing < 0
            || start.line_spacing != end.line_spacing
        {
            return None;
        }
        let height = i32::try_from(picture.common.height).ok()?;
        let advance = height.checked_add(start.line_spacing)?;
        let picture_top = start
            .vertical_pos
            .checked_add(start.line_height)?
            .checked_add(start.line_spacing)?;
        (height > 0 && picture_top.checked_add(advance)? == end.vertical_pos)
            .then(|| hwpunit_to_px(advance, self.dpi))
    }

    pub(crate) fn set_section_column_spacing_hu(&self, spacing: i32) {
        self.section_column_spacing_hu.set(Some(spacing));
    }

    pub(crate) fn with_section_column_spacing_hu(self, spacing: i32) -> Self {
        self.set_section_column_spacing_hu(spacing);
        self
    }

    /// 셀 안 비-TAC 자리차지 개체가 표 흐름에 요구하는 세로 범위.
    fn non_inline_control_flow_height(&self, common: &CommonObjAttr) -> f64 {
        if common.treat_as_char || !matches!(common.text_wrap, TextWrap::TopAndBottom) {
            return 0.0;
        }
        let object_height = hwpunit_to_px(common.height as i32, self.dpi)
            + hwpunit_to_px(common.margin.top as i32, self.dpi)
            + hwpunit_to_px(common.margin.bottom as i32, self.dpi);
        if matches!(common.vert_rel_to, VertRelTo::Para) {
            if common.flow_with_text {
                hwpunit_to_px(
                    crate::renderer::float_placement::topbottom_flow_vertical_offset_hu(common),
                    self.dpi,
                ) + object_height
            } else {
                0.0
            }
        } else {
            object_height
        }
    }

    /// 셀 세로 정렬 기준 콘텐츠 높이에 들어가는 비-flow 개체의 시각 bottom.
    ///
    /// [Issue #5593] 글 앞으로(`InFrontOfText`)·글 뒤로(`BehindText`) 개체도 포함한다.
    /// 이 둘은 줄 흐름을 밀지 않으므로 저장 LINE_SEG 에도 흡수되지 않는다 — 종전처럼
    /// 빼 두면 세로 가운데 정렬 셀이 **글자 줄 높이만으로** 중앙을 잡아, 줄보다 큰
    /// 개체(바코드·도장)가 줄 위치에 그려지며 칸 아래로 밀려난다(00425: 칸 85.0px,
    /// 줄 16.0px, 그림 77.5px → 칸 밖 27px).
    ///
    /// `TopAndBottom` 은 여기서 제외한 채로 둔다. 그 개체는 줄을 실제로 밀어 한컴이
    /// 저장 vpos 에 흡수하므로(#1486 악보 셀), 여기서 다시 세면 이중 계상이 된다.
    ///
    /// 세로 기준이 종이·쪽인 개체는 칸이 아니라 쪽 좌표에 놓이므로 세지 않는다
    /// ([`crate::renderer::float_placement::cell_object_detached_from_cell_flow`]).
    fn cell_wrap_object_visual_bottom(&self, common: &CommonObjAttr) -> f64 {
        if common.treat_as_char
            || crate::renderer::float_placement::cell_object_detached_from_cell_flow(common)
        {
            return 0.0;
        }
        if !matches!(
            common.text_wrap,
            TextWrap::Square
                | TextWrap::Tight
                | TextWrap::Through
                | TextWrap::InFrontOfText
                | TextWrap::BehindText
        ) {
            return 0.0;
        }
        // 종이·쪽 기준 글 앞/뒤 개체는 칸과 무관한 절대 자리에 놓인다. 한컴은 이 개체로
        // 칸을 키우지 않고(셀 안 연결선·도형: 칸은 글자 줄 높이 그대로) 뒤 본문도 밀지 않는다.
        if matches!(
            common.text_wrap,
            TextWrap::InFrontOfText | TextWrap::BehindText
        ) && !matches!(common.vert_rel_to, VertRelTo::Para)
        {
            return 0.0;
        }

        let object_height = hwpunit_to_px(common.height as i32, self.dpi);
        let top_offset = if matches!(common.vert_rel_to, VertRelTo::Para) {
            hwpunit_to_px(
                crate::renderer::float_placement::cell_wrap_vertical_offset_hu(common),
                self.dpi,
            )
        } else {
            0.0
        };
        top_offset
            + object_height
            + hwpunit_to_px(
                crate::renderer::float_placement::cell_wrap_outer_bottom_hu(common),
                self.dpi,
            )
    }

    /// `flow_heights` 는 같은 칸을 측정한 문단별 흐름 높이(앞 간격·줄·뒤 간격)다.
    ///
    /// 저장 줄이 없는 칸은 문단 원점을 저장 vpos 로 알 수 없어 종전 회계는 원점을 0 으로
    /// 둔다. 실제 배치는 문단 기준 개체를 그 문단의 흐름 위치에 그리므로, 행은 흐름 원점 +
    /// 개체 바닥까지 담아야 한다(`cell_flow_objects_bottom_height`). 종전 회계와 흐름 회계 중
    /// 큰 값을 쓴다.
    fn cell_wrap_objects_bottom_height(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        flow_heights: Option<&[f64]>,
    ) -> f64 {
        let saved_picture_extent =
            crate::renderer::float_placement::stored_cell_flow_picture_extent(
                paragraphs,
                !self.session_edited && (self.is_native_hwp5 || self.hwpx_stored_layout),
            )
            .map(|frame| hwpunit_to_px(frame.content_end_hu, self.dpi))
            .unwrap_or(0.0)
            .max(
                (!self.session_edited && (self.is_native_hwp5 || self.hwpx_stored_layout))
                    .then(|| {
                        crate::renderer::float_placement::cell_text_host_topbottom_stack(paragraphs)
                    })
                    .flatten()
                    .map_or(0.0, |stack| hwpunit_to_px(stack.extent_hu, self.dpi)),
            );
        // [Task #2226] 같은 문단에 TopAndBottom flow 개체가 있으면 첫 seg vpos 는
        // 개체에 밀려난 줄 위치라 문단 시작이 아니다 — para_top 을 사다리(이전
        // 문단 extent, 첫 문단 0)로 잡아야 개체 오프셋(문단 기준)과 원점이 맞는다.
        // (주보 p2 로고 표: line vpos 10087 + 그림 bottom 10087 = 269px 이중 계상)
        let mut prev_extent = 0.0f64;
        paragraphs
            .iter()
            .enumerate()
            .map(|(pi, p)| {
                let first_vpos = p
                    .line_segs
                    .first()
                    .map(|s| hwpunit_to_px(s.vertical_pos, self.dpi))
                    .unwrap_or(0.0);
                // 개체가 문단 시작~줄 상단 구간을 채우는 배치(줄이 개체 아래로
                // 밀림)면 first_vpos 는 문단 시작이 아니다 — 기하 판정으로 전환.
                let line_floor = |common: &CommonObjAttr| {
                    let bottom = self.cell_wrap_object_visual_bottom(common);
                    let raised = bottom
                        - hwpunit_to_px(
                            crate::renderer::float_placement::cell_wrap_raised_offset_hu(common),
                            self.dpi,
                        );
                    // 오프셋이 개체보다 커서 문단 위로 다 올라가면 줄을 민 것은 형제 개체다.
                    if raised > 0.0 {
                        raised
                    } else {
                        bottom
                    }
                };
                let probe_object_bottom = p
                    .controls
                    .iter()
                    .map(|ctrl| match ctrl {
                        Control::Picture(pic) => line_floor(&pic.common),
                        Control::Shape(shape) => line_floor(shape.common()),
                        _ => 0.0,
                    })
                    .fold(0.0f64, f64::max);
                let objects_above_line = probe_object_bottom > 0.0
                    && prev_extent + probe_object_bottom <= first_vpos + 0.5;
                let before = crate::renderer::cell_paragraph_spacing::paragraph_before(
                    p,
                    pi,
                    styles
                        .para_styles
                        .get(p.para_shape_id as usize)
                        .map_or(0.0, |s| s.spacing_before),
                    self.dpi,
                );
                let para_top = if objects_above_line {
                    prev_extent
                } else {
                    before.stored_anchor_top(first_vpos)
                };
                let para_extent = p
                    .line_segs
                    .iter()
                    .map(|s| {
                        hwpunit_to_px(
                            s.vertical_pos.saturating_add(s.line_height.max(0)),
                            self.dpi,
                        )
                    })
                    .fold(prev_extent, f64::max);
                prev_extent = para_extent;
                // 저장 lineseg 없는 빈 셀 문단의 글자처럼취급
                // 그림은 줄 높이에 실릴 곳이 없어 셀이 선언 높이로 붕괴하고, 렌더는
                // 셀 클립(33px)에 그림(188px)이 잘려 나간다(사용안내 설치 스크린샷
                // 1·2·3 실측). 이 형상 한정으로 그림 높이를 셀 시각 바닥에 계상한다.
                let para_no_ls_empty = p.text.trim().is_empty()
                    && !p.line_segs.iter().any(|seg| {
                        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    });
                let tac_bottom = |common: &CommonObjAttr| -> f64 {
                    if para_no_ls_empty && common.treat_as_char {
                        hwpunit_to_px(common.height as i32, self.dpi)
                    } else {
                        0.0
                    }
                };
                // 한컴 12.30은 셀 안 떠 있는 그림의 아래 캡션까지 셀 높이에 넣는다.
                let caption_extra = |caption: &Option<crate::model::shape::Caption>| -> f64 {
                    match caption {
                        Some(c) if c.direction == crate::model::shape::CaptionDirection::Bottom => {
                            self.measure_caption(caption, styles)
                                + hwpunit_to_px(c.spacing as i32, self.dpi)
                        }
                        _ => 0.0,
                    }
                };
                let object_bottom = p
                    .controls
                    .iter()
                    .map(|ctrl| match ctrl {
                        Control::Picture(pic) => {
                            let bottom = self.cell_wrap_object_visual_bottom(&pic.common);
                            let bottom = if bottom > 0.0 {
                                bottom + caption_extra(&pic.caption)
                            } else {
                                bottom
                            };
                            bottom.max(tac_bottom(&pic.common))
                        }
                        Control::Shape(shape)
                            if para_no_ls_empty && shape.common().treat_as_char =>
                        {
                            hwpunit_to_px(
                                crate::renderer::composer::inline_shape_occupied_size_hu(shape).1,
                                self.dpi,
                            )
                        }
                        Control::Shape(shape) => {
                            self.cell_wrap_object_visual_bottom(shape.common())
                        }
                        _ => 0.0,
                    })
                    .fold(0.0f64, f64::max);
                let object_bottom =
                    crate::renderer::float_placement::parallel_cell_picture_band_height(
                        p, self.dpi,
                    )
                    .unwrap_or(object_bottom);
                // 겹침 허용 안 함으로 쌓인 그림은 맨 아래 그림까지가 개체 범위다.
                let object_bottom =
                    crate::renderer::float_placement::cell_paragraph_no_overlap_square_stack(
                        paragraphs, pi, self.dpi,
                    )
                    .map_or(object_bottom, |stack| object_bottom.max(stack.bottom));
                // 저장 줄 없는 도형 전용 문단의 글자 줄도 정렬 띠를 소유한다.
                // TopAndBottom 도형은 위 시각 bottom 질의에서 제외되므로,
                // 개체 bottom이 0이어도 이 줄 상자는 측정·배치에 함께 남긴다.
                let anchor =
                    crate::renderer::cell_paragraph_spacing::unstored_shape_anchor_line_height(
                        p, styles,
                    )
                    .unwrap_or(0.0);
                if object_bottom > 0.0 || anchor > 0.0 {
                    para_top + object_bottom.max(anchor)
                } else {
                    0.0
                }
            })
            .fold(saved_picture_extent, f64::max)
            .max(self.cell_flow_objects_bottom_height(paragraphs, styles, flow_heights))
            .max(self.cell_ladder_skipped_picture_extent(paragraphs))
    }

    /// 저장 줄 사다리가 건너뛴 그림 띠까지 더한 칸 내용의 끝(px).
    ///
    /// 그 줄들은 그림을 다음 쪽으로 보낸 뒤의 자리라서 띠가 들어 있지 않다. 줄의 끝만 재면 표가
    /// 한 쪽에 통째로 들어가는 것으로 보여 그림이 뒤 줄 위에 겹친다(문서 #618 162쪽).
    fn cell_ladder_skipped_picture_extent(&self, paragraphs: &[Paragraph]) -> f64 {
        if self.session_edited || !self.is_native_hwp5 {
            return 0.0;
        }
        let bands: f64 = (0..paragraphs.len())
            .filter(|&index| {
                crate::renderer::float_placement::stored_ladder_skips_picture_band(
                    paragraphs, index, self.dpi,
                )
            })
            .filter_map(|index| {
                crate::renderer::float_placement::deferred_picture_band_height(
                    &paragraphs[index],
                    self.dpi,
                )
            })
            .sum();
        if bands <= 0.0 {
            return 0.0;
        }
        bands
            + paragraphs
                .iter()
                .flat_map(|para| &para.line_segs)
                .map(|line| {
                    hwpunit_to_px(
                        line.vertical_pos.saturating_add(line.line_height.max(0)),
                        self.dpi,
                    )
                })
                .fold(0.0, f64::max)
    }

    /// 저장 줄 없는 칸에서 문단 기준 개체의 바닥(칸 내용 상단 기준, px).
    ///
    /// 문단 원점은 `flow_heights`(문단별 흐름 높이)를 쌓은 자리 + 그 문단의 앞 간격이다.
    /// 대상은 `cell_wrap_object_visual_bottom` 이 세는 비-흐름 개체(어울림·글 앞·글 뒤)와
    /// 글자 없는 문단의 글자처럼 취급한 그림·도형이다. 웹한글기안기는 결재 칸의 셋째·넷째
    /// 문단 도장(어울림·글 앞·글자처럼 취급)을 담도록 행을 이 바닥 + 안 여백까지 키운다.
    /// 전 문단이 저장 줄 없는 칸에서만 계산한다(저장 vpos 와 흐름 높이를 섞지 않는다).
    /// 해당이 없으면 0.
    fn cell_flow_objects_bottom_height(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        flow_heights: Option<&[f64]>,
    ) -> f64 {
        let Some(heights) = flow_heights.filter(|heights| {
            heights.len() == paragraphs.len()
                && paragraphs
                    .iter()
                    .all(crate::renderer::para_has_no_stored_line_segs)
        }) else {
            return 0.0;
        };
        let mut flow_start = 0.0f64;
        let mut bottom = 0.0f64;
        for (pi, p) in paragraphs.iter().enumerate() {
            let before = crate::renderer::cell_paragraph_spacing::paragraph_before(
                p,
                pi,
                styles
                    .para_styles
                    .get(p.para_shape_id as usize)
                    .map_or(0.0, |s| s.spacing_before),
                self.dpi,
            );
            let para_top = flow_start + before.occupied_before();
            flow_start += heights[pi];
            // 글자처럼 취급한 개체 하나만 든 글자 없는 문단은 그 개체가 곧 줄이다.
            // 공백·여러 개체가 섞인 줄은 줄 구성이 따로 정하므로 세지 않는다.
            let empty = p.text.is_empty()
                && p.controls
                    .iter()
                    .filter(|ctrl| match ctrl {
                        Control::Picture(pic) => pic.common.treat_as_char,
                        Control::Shape(shape) => shape.common().treat_as_char,
                        _ => false,
                    })
                    .count()
                    == 1;
            let object_bottom = p
                .controls
                .iter()
                .filter_map(|ctrl| match ctrl {
                    Control::Picture(pic) => Some(&pic.common),
                    Control::Shape(shape) => Some(shape.common()),
                    _ => None,
                })
                .map(|common| {
                    if common.treat_as_char {
                        if empty {
                            hwpunit_to_px(common.height as i32, self.dpi)
                        } else {
                            0.0
                        }
                    } else {
                        self.cell_wrap_object_visual_bottom(common)
                    }
                })
                .fold(0.0f64, f64::max);
            if object_bottom > 0.0 {
                bottom = bottom.max(para_top + object_bottom);
            }
        }
        bottom
    }

    /// 구역의 모든 콘텐츠 높이를 측정한다.
    ///
    /// `column_width_px`: 단 너비 (px). `Some` 이면 line_segs.empty paragraph 의
    /// compose_lines fallback 결과를 단 너비 기반으로 recompose 하여 측정한다
    /// (Task #1042 Stage 6c: typeset/layout 측정 정합).
    pub fn measure_section(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        column_width_px: Option<f64>,
    ) -> MeasuredSection {
        match self.measure_section_with_storage(
            paragraphs,
            composed,
            styles,
            column_width_px,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_section_with_storage<S: crate::storage::Storage>(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        column_width_px: Option<f64>,
        storage: &S,
    ) -> Result<MeasuredSection, S::Error> {
        let mut measured = MeasuredSection {
            fallback_paragraphs: Vec::new(),
            tables: Vec::new(),
        };
        self.extend_section_measurements_with_storage(
            paragraphs,
            composed,
            styles,
            column_width_px,
            paragraphs.len(),
            &mut measured,
            storage,
        )?;
        Ok(measured)
    }

    /// Measure only newly requested paragraphs at their original indexes. Keep
    /// the full source available to rules that inspect the following paragraph.
    pub(crate) fn extend_section_measurements_with_storage<S: crate::storage::Storage>(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        column_width_px: Option<f64>,
        through_exclusive: usize,
        measured: &mut MeasuredSection,
        storage: &S,
    ) -> Result<(), S::Error> {
        let start = measured.fallback_paragraphs.len();
        let end = through_exclusive.min(paragraphs.len());
        if end <= start {
            return Ok(());
        }
        storage.reserve(&mut measured.fallback_paragraphs, end - start)?;
        for (offset, para) in paragraphs[start..end].iter().enumerate() {
            let para_idx = start + offset;
            let comp = composed.get(para_idx);

            // 블록 표 컨트롤 감지 (일반 표 + treat_as_char 블록형)
            let seg_width = para.line_segs.first().map(|s| s.segment_width).unwrap_or(0);
            let has_table = para.controls.iter().any(|c| {
                matches!(c, Control::Table(t) if (!t.common.treat_as_char
                        && !decoration_table_beside_inline_row(t, seg_width, para, styles))
                    || (t.common.treat_as_char && !is_tac_table_inline_in_styled_para(t, seg_width, para, Some(styles))))
            });

            // 문단 높이 측정
            let paragraph_measurement = self.measure_paragraph_with_storage(
                para,
                comp,
                styles,
                para_idx,
                has_table,
                column_width_px,
                storage,
            )?;

            let table_start = measured.tables.len();
            // Commit a paragraph and all its tables together so a failed
            // allocation or measurement can be retried from this paragraph.
            let add_tables = (|| {
                // 표 높이 측정
                for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
                    if let Control::Table(table) = ctrl {
                        let mut measured_table = self.measure_table_with_storage(
                            table, para_idx, ctrl_idx, styles, storage,
                        )?;
                        if self.is_native_hwp5 && !self.session_edited {
                            restore_declared_rows_for_stored_continuation(
                                para,
                                paragraphs.get(para_idx + 1),
                                table,
                                &mut measured_table,
                                self.dpi,
                            );
                        }
                        storage.push(&mut measured.tables, measured_table)?;
                    }
                }
                Ok(())
            })();
            if let Err(error) = add_tables {
                measured.tables.truncate(table_start);
                return Err(error);
            }
            measured.fallback_paragraphs.push(paragraph_measurement);
        }
        Ok(())
    }

    /// 단일 문단의 높이를 측정한다.
    fn measure_paragraph(
        &self,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        para_index: usize,
        has_table: bool,
        column_width_px: Option<f64>,
    ) -> MeasuredParagraph {
        match self.measure_paragraph_with_storage(
            para,
            composed,
            styles,
            para_index,
            has_table,
            column_width_px,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_paragraph_with_storage<S: crate::storage::Storage>(
        &self,
        para: &Paragraph,
        composed: Option<&ComposedParagraph>,
        styles: &ResolvedStyleSet,
        para_index: usize,
        has_table: bool,
        column_width_px: Option<f64>,
        storage: &S,
    ) -> Result<MeasuredParagraph, S::Error> {
        // 문단 스타일에서 spacing 조회
        let para_style_id = composed.map(|c| c.para_style_id as usize).unwrap_or(0);
        let para_style = styles.para_styles.get(para_style_id);
        let spacing_before = crate::renderer::hwp3_variant_flow_spacing_before(
            para_style.map(|s| s.spacing_before).unwrap_or(0.0),
            self.use_hwp3_origin_flow_spacing_before,
        );
        let spacing_after = para_style.map(|s| s.spacing_after).unwrap_or(0.0);

        // [Task #1042 Stage 6c][#2632] line_segs.empty paragraph 의 compose_lines
        // fallback 결과를 단 상자 기반으로 recompose — typeset(format_paragraph)·
        // render(layout_partial_paragraph) 와 동일한 프레임 소유자
        // (`recompose_stored_lines_in_frame`) 사용. 종전엔 셀 전용 폭 기반 재래핑을
        // 써 글자모양별 run 재분할을 건너뛰어, 글자모양이 섞인 본문 NO_LS 문단의
        // 측정 폭/줄수가 typeset/render 와 어긋났다. #5193 으로 셀도 같은 소유자를
        // 쓰므로 이제 세 경로가 한 메커니즘이다.
        let recomposed: Option<ComposedParagraph> = match (composed, column_width_px) {
            // [#2553] line_segs.is_empty() 를 match guard 에 두면 저장 line_segs 가 있는
            // 문단이 곧장 `_ => None` 으로 떨어져 아래 stale 재래핑 분기에 도달할 수 없다.
            // typeset.rs / paragraph_layout.rs 와 동일하게 술어를 arm 본문으로 내린다.
            (Some(c), Some(cw)) if cw > 0.0 => {
                let margin_l = para_style.map(|s| s.margin_left).unwrap_or(0.0);
                let margin_r = para_style.map(|s| s.margin_right).unwrap_or(0.0);
                let inner = (cw - margin_l - margin_r).max(0.0);
                // 측정도 렌더와 같은 소유자를 쓴다 — NO_LS 재구축도 저장분할
                // 판정도 프레임이 소유하고, 측정기는 그 결과를 받는다.
                // 프레임의 fill 은 `para.char_shapes` 로 토크나이즈하므로
                // #2632 가 요구한 글자모양 재분할이 그 안에 있다.
                // `body_for_style`, not `body` — see the note in `typeset.rs`.
                let paragraph_box = crate::renderer::composer::ParagraphBox::body_for_style(
                    cw, para_style, self.dpi,
                );
                if inner > 0.0 {
                    crate::renderer::composer::recompose_stored_lines_in_frame_with_storage(
                        c,
                        para,
                        paragraph_box,
                        inner,
                        styles,
                        self.dpi,
                        self.stored_geometry_policy,
                        crate::renderer::composer::StoredRowMissPolicy::Reflow,
                        &self.float_carve_evidence,
                        storage,
                    )?
                } else {
                    None
                }
            }
            _ => None,
        };
        let composed = recomposed.as_ref().or(composed);

        // 줄별 높이 계산: 콘텐츠 높이(line_height)와 줄간격(line_spacing)을 분리 저장
        // line_height = 줄의 콘텐츠 영역 높이
        // line_spacing = 현재 줄 하단에서 다음 줄 상단까지의 추가 공간
        // Y advance = line_height + line_spacing (HWP LineSeg 실증 결과)
        //
        // layout_paragraph와 동일한 보정: LineSeg line_height가 해당 줄의 최대
        // 폰트 크기보다 작으면 ParaShape 줄간격 설정으로 재계산한다.
        let ls_val = para_style.map(|s| s.line_spacing).unwrap_or(160.0);
        let ls_type = para_style
            .map(|s| s.line_spacing_type)
            .unwrap_or(crate::model::style::LineSpacingType::Percent);

        let (mut line_heights, mut line_spacings): (Vec<f64>, Vec<f64>) = if let Some(comp) =
            composed
        {
            let tac_offsets_px: Vec<(usize, f64, usize)> =
                storage.collect(comp.tac_controls.iter().map(
                    |(pos, width_hu, control_index)| {
                        (*pos, hwpunit_to_px(*width_hu, self.dpi), *control_index)
                    },
                ))?;
            let equation_line_available_width_px = |visual_line_idx: usize| {
                column_width_px.map(|cw| {
                    let margin_l = para_style.map(|s| s.margin_left).unwrap_or(0.0);
                    let margin_r = para_style.map(|s| s.margin_right).unwrap_or(0.0);
                    let indent = para_style.map(|s| s.indent).unwrap_or(0.0);
                    let effective_margin_l =
                        crate::renderer::equation_tac_flow::paragraph_effective_margin_left(
                            margin_l,
                            indent,
                            visual_line_idx,
                        );
                    (cw - effective_margin_l - margin_r).max(0.0)
                })
            };
            let mut pairs: Vec<(f64, f64)> =
                storage.collect(comp.lines.iter().enumerate().map(|(line_idx, line)| {
                    if !self.session_edited && !self.is_hwp3_variant {
                        if let Some(height) = crate::renderer::stored_picture_guide_line_height_px(
                            para, comp, line_idx, self.dpi,
                        ) {
                            return (height, hwpunit_to_px(line.line_spacing, self.dpi));
                        }
                    }
                    let raw_lh = hwpunit_to_px(line.line_height, self.dpi);
                    let max_fs = crate::renderer::composed_line_max_font_size(line, para, styles);
                    // [Task #1042 Stage 6c] line_segs.empty path (raw_lh < max_fs) 의 lh/ls
                    // 분해 — HWP3/HWP5 line_segs 의 (line_height=base, line_spacing=extra)
                    // 의미와 정합. 종전 처럼 ls_val/100 전체를 line_height 에 baking 하면
                    // trailing_ls 제거 효과가 line_segs 있는 path 와 어긋남.
                    let (lh, line_spacing_px) = if max_fs > 0.0 && raw_lh < max_fs {
                        use crate::model::style::LineSpacingType;
                        let (base, extra) = match ls_type {
                            LineSpacingType::Percent => {
                                // [#2279] sub-100% 퍼센트 음수 gap 존중 (line_breaking 정합)
                                // 0% 는 실값이다 — line_breaking 과 같은 계약(>=)으로 맞춘다.
                                let e = if ls_val >= 0.0 {
                                    max_fs * (ls_val - 100.0) / 100.0
                                } else {
                                    0.0
                                };
                                (max_fs, e)
                            }
                            LineSpacingType::Fixed => (ls_val.max(max_fs), 0.0),
                            LineSpacingType::SpaceOnly => (max_fs, ls_val.max(0.0)),
                            LineSpacingType::Minimum => (ls_val.max(max_fs), 0.0),
                        };
                        (base, extra)
                    } else {
                        (raw_lh, hwpunit_to_px(line.line_spacing, self.dpi))
                    };
                    let extra_rows =
                        crate::renderer::equation_tac_flow::compute_equation_only_tac_line_flow(
                            Some(para),
                            comp,
                            &tac_offsets_px,
                            line_idx,
                            equation_line_available_width_px(0).unwrap_or(f64::INFINITY),
                            equation_line_available_width_px(1).unwrap_or(f64::INFINITY),
                        )
                        .map(|flow| flow.extra_rows)
                        .unwrap_or(0);
                    let line_has_as_char_object = comp.inline_controls.iter().any(|control| {
                        control.line_index == line_idx
                            && matches!(
                                control.control_type,
                                crate::renderer::composer::InlineControlType::Table
                                    | crate::renderer::composer::InlineControlType::Shape
                            )
                    });
                    let flow_floor = if line_has_as_char_object {
                        max_fs.max(lh)
                    } else {
                        max_fs
                    };
                    let flow_lh = para
                        .line_segs
                        .get(line_idx)
                        .zip(para.line_segs.get(line_idx + 1))
                        .and_then(|(current, next)| {
                            crate::renderer::stored_line_flow_height(
                                current,
                                next,
                                lh,
                                line_spacing_px,
                                flow_floor,
                                self.dpi,
                                false,
                            )
                        })
                        .unwrap_or(lh);
                    (
                        flow_lh + extra_rows as f64 * (lh + line_spacing_px),
                        line_spacing_px,
                    )
                }))?;
            if pairs.is_empty() {
                if let Some(metric) = empty_paragraph_fallback_line_metrics(
                    para,
                    styles,
                    para_style,
                    self.is_hwp3_variant,
                ) {
                    storage.push(&mut pairs, metric)?;
                }
            }
            // [#2287] 저장 LINE_SEG 없는 빈 anchor 문단의 TAC 그림/도형 —
            // typeset format_paragraph 와 동일한 줄 메트릭 합성 (측정 정합).
            if pairs.is_empty() {
                if let Some(metrics) = crate::renderer::tac_object_stack_line_metrics(
                    para,
                    self.dpi,
                    column_width_px.map(|cw| {
                        let margin_l = para_style.map(|s| s.margin_left).unwrap_or(0.0);
                        let margin_r = para_style.map(|s| s.margin_right).unwrap_or(0.0);
                        (cw - margin_l - margin_r).max(0.0)
                    }),
                    styles,
                    para_style,
                ) {
                    storage.extend(&mut pairs, metrics)?;
                }
            }
            // [#7418] typeset `format_paragraph_for_flow` 와 같은 표 host 줄 (측정 정합).
            if pairs.is_empty() {
                if let Some(metric) =
                    crate::renderer::tac_table_host_line_metrics(para, self.dpi, styles, para_style)
                {
                    storage.push(&mut pairs, metric)?;
                }
            }
            storage.unzip(pairs.into_iter())?
        } else if !para.line_segs.is_empty() {
            // 누름틀(ClickHere) 안내문이 LINE_SEG에 포함되면 줄 수가 실제보다 많음
            // 안내문 텍스트가 차지하는 줄을 제외하여 실제 렌더링 높이를 계산
            let guide_char_count: usize = para
                .controls
                .iter()
                .filter_map(|c| {
                    if let Control::Field(f) = c {
                        f.guide_text().map(|t| t.encode_utf16().count())
                    } else {
                        None
                    }
                })
                .sum();
            if guide_char_count > 0 && para.line_segs.len() >= 2 {
                // 안내문이 차지하는 LINE_SEG 수:
                // 제어문자(필드 시작/끝 약 8 code units) + 안내문 길이까지의 text_start
                let guide_end = guide_char_count + 10; // 제어문자 + 안내문 + 여유
                                                       // [#5961] `guide_end` 는 HWP5 축 UTF-16 개수이므로 저장 `text_start` 를 올린다.
                let skip = para
                    .line_segs
                    .iter()
                    .enumerate()
                    .position(|(idx, _)| (para.line_seg_text_start(idx) as usize) >= guide_end)
                    .unwrap_or(0);
                storage.unzip(
                    para.line_segs
                        .iter()
                        .enumerate()
                        .skip(skip)
                        .filter(|(i, _)| !is_same_vertpos_wrap_fragment(&para.line_segs, *i))
                        .map(|(_, seg)| {
                            (
                                hwpunit_to_px(seg.line_height, self.dpi),
                                hwpunit_to_px(seg.line_spacing, self.dpi),
                            )
                        }),
                )?
            } else {
                storage.unzip(
                    para.line_segs
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| !is_same_vertpos_wrap_fragment(&para.line_segs, *i))
                        .map(|(_, seg)| {
                            (
                                hwpunit_to_px(seg.line_height, self.dpi),
                                hwpunit_to_px(seg.line_spacing, self.dpi),
                            )
                        }),
                )?
            }
        } else if let Some((lh, ls)) =
            empty_paragraph_fallback_line_metrics(para, styles, para_style, self.is_hwp3_variant)
        {
            (storage.collect([lh])?, storage.collect([ls])?)
        } else {
            // 빈 문단: 기본 높이
            (
                storage.collect([hwpunit_to_px(400, self.dpi)])?,
                storage.collect([0.0])?,
            )
        };

        let lines_total: f64 = {
            // `compose_paragraph()` 는 LINE_SEG 없는 빈 문단에도 400HU 안내 줄을
            // 만든다. 그 합성 줄을 그대로 쓰면 HWP5의 실제 글자모양/줄간격이
            // 소실된다(p81 20pt 빈 줄은 5.3px로, 1pt spacer는 5.3px로 오판).
            // render의 같은 보정과 맞춰 실제 빈 문단일 때는 fallback metrics가
            // compose 결과보다 우선한다.
            if let Some((lh, ls)) = empty_paragraph_fallback_line_metrics(
                para,
                styles,
                para_style,
                self.is_hwp3_variant,
            ) {
                line_heights = storage.collect([lh])?;
                line_spacings = storage.collect([ls])?;
            }
            // 최종 줄 배열과 합계가 같은 메트릭을 소비한다. 폴백 적용 전의
            // 합을 남기면 셀 측정 높이가 실제 빈 글자 줄보다 작아진다.
            let sum: f64 = line_heights
                .iter()
                .zip(line_spacings.iter())
                .map(|(height, leading)| height + leading)
                .sum();

            // TAC 표 문단에서 첫 LINE_SEG의 lh가 표 높이로 확장되고
            // 마지막 SEG도 동일한 lh를 가질 때, 합산이 이중 계산됨.
            // (표 앞 텍스트가 있어 LINE_SEG가 2개인 경우 발생)
            // → vpos 기반 실제 높이와 비교하여 작은 값 사용
            if has_table && para.line_segs.len() >= 2 {
                let first = &para.line_segs[0];
                let last = &para.line_segs[para.line_segs.len() - 1];
                if first.text_height * 2 < first.line_height
                    && first.line_height == last.line_height
                {
                    let vpos_h = hwpunit_to_px(
                        last.vertical_pos
                            .saturating_add(last.line_height)
                            .saturating_add(last.line_spacing)
                            - first.vertical_pos,
                        self.dpi,
                    );
                    vpos_h.min(sum)
                } else {
                    sum
                }
            } else {
                sum
            }
        };

        // 누름틀(ClickHere) 안내문 높이 제외
        // 안내문은 렌더링되지 않으므로 페이지네이션에서 높이를 차지하면 안 됨
        let clickhere_adjustment: f64 = para
            .controls
            .iter()
            .filter_map(|c| {
                if let Control::Field(f) = c {
                    if let Some(guide) = f.guide_text() {
                        let guide_u16_len = guide.encode_utf16().count();
                        if guide_u16_len > 0 && para.line_segs.len() >= 2 {
                            // 안내문이 차지하는 LINE_SEG 수 계산
                            let guide_end = guide_u16_len + 10; // 제어문자 여유
                            let guide_segs = para
                                .line_segs
                                .iter()
                                .position(|seg| (seg.text_start as usize) >= guide_end)
                                .unwrap_or(0);
                            if guide_segs > 0 {
                                let adj: f64 = para.line_segs[..guide_segs]
                                    .iter()
                                    .map(|seg| {
                                        hwpunit_to_px(
                                            seg.line_height.saturating_add(seg.line_spacing),
                                            self.dpi,
                                        )
                                    })
                                    .sum();
                                return Some(adj);
                            }
                        }
                    }
                }
                None
            })
            .sum();

        // 그림 높이는 문단 높이에 포함하지 않음 (별도 PageItem::Shape로 처리)
        let total_height =
            (spacing_before + lines_total + spacing_after - clickhere_adjustment).max(0.0);
        Ok(MeasuredParagraph {
            para_index,
            total_height,
            line_heights,
            line_spacings,
            spacing_before,
            spacing_after,
            has_table,
        })
    }

    /// 문단들 내 비-인라인(treat_as_char가 아닌) 그림/도형이 흐름에서 차지하는 높이.
    /// LINE_SEG에는 비-인라인 컨트롤 높이가 포함되지 않으므로 별도 계상이 필요하다.
    ///
    /// [#6761] **한 문단 안의 개체는 서로 쌓이지 않는다.** 문단 하나가 개체 여럿을 달면
    /// 그 개체들은 같은 문단 원점에서 시작해 가로로 나란히 놓인다(저장 `horz` 오프셋).
    /// 배치(`table_layout::paragraph_top_and_bottom_non_inline_flow_height`)는 이미 문단별
    /// **최댓값**을 쓰는데 측정만 세로로 합산해, 같은 값을 두 경로가 다르게 소비했다.
    ///
    /// ```text
    ///   1480000-201900042 <표 3-4> 셀[86] r=11,c=3 (선언 9531HU = 127.1px)
    ///     그림 2장: 107.3px · 101.6px, 둘 다 vert=Para(off<0) → 문단 원점에서 시작
    ///     배치   나란히 (x 499.8 / 621.9)          측정 전 합산 208.9px → 행 212.7px
    ///     정본 55·56쪽 괘선 실측 127px            측정 후 max 107.3px → 행 127.1px
    /// ```
    ///
    /// 문단 **사이**는 그대로 더한다 — 문단은 실제로 흐름을 전진시킨다.
    fn measure_non_inline_controls_height(
        &self,
        cell: &crate::model::table::Cell,
        table_padding: &crate::model::Padding,
    ) -> f64 {
        match self.measure_non_inline_controls_height_with_storage(
            cell,
            table_padding,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_non_inline_controls_height_with_storage<S: crate::storage::Storage>(
        &self,
        cell: &crate::model::table::Cell,
        table_padding: &crate::model::Padding,
        storage: &S,
    ) -> Result<f64, S::Error> {
        let padding = if cell.apply_inner_margin {
            cell.padding
        } else {
            cell.effective_padding(table_padding)
        };
        let reference_width = i64::from(cell.width)
            .saturating_sub(i64::from(padding.left))
            .saturating_sub(i64::from(padding.right))
            .max(0);
        cell.paragraphs
            .iter()
            .map(|para| -> Result<_, S::Error> {
                if let Some(band) =
                    crate::renderer::float_placement::cell_picture_band(cell, para, self.dpi)
                {
                    // 개체의 전체 점유를 측정한다. 호스트 줄과 겹치는 몫의
                    // 분리는 선택된 실제 줄을 아는 CellUnit 소비자가 맡는다.
                    // [#8688] 그림 아래로 밀린 호스트 줄은 띠와 겹치지 않는다(한/글 2024 Print:
                    // 1행 표 행 = 안 여백 + 그림 + 줄 1100HU, 마지막 줄 간격 제외).
                    let below = if band.host_line_below {
                        para.line_segs
                            .first()
                            .map_or(0.0, |line| hwpunit_to_px(line.line_height, self.dpi))
                    } else {
                        0.0
                    };
                    return Ok(band.height + below);
                }
                if let Some(height) =
                    crate::renderer::float_placement::unstored_cell_topbottom_stack_height(
                        para,
                        reference_width as f64 * self.dpi / crate::renderer::HWPUNIT_PER_INCH,
                        self.dpi,
                        storage,
                    )?
                {
                    return Ok(height);
                }
                let mut bands: Vec<(i64, i64, f64)> = Vec::new();
                for ctrl in &para.controls {
                    let common = match ctrl {
                        Control::Picture(pic) => &pic.common,
                        Control::Shape(shape) => shape.common(),
                        _ => continue,
                    };
                    let height = self.non_inline_control_flow_height(common);
                    if height <= 0.0 {
                        continue;
                    }
                    storage.push(
                        &mut bands,
                        Self::object_horizontal_band(common, reference_width, height),
                    )?;
                }
                Self::stacked_band_height_with_storage(&mut bands, storage)
            })
            .try_fold(0.0_f64, |sum, value| -> Result<f64, S::Error> {
                Ok(sum + value?)
            })
    }

    /// 개체의 가로 점유 구간과 흐름 높이. 기준(`horz_rel_to`)이 다르면 원점이 달라
    /// 좌표를 직접 비교할 수 없으므로 겹친다고 본다(종전 합산과 같은 보수적 결과).
    fn object_horizontal_band(
        common: &CommonObjAttr,
        reference_width: i64,
        height: f64,
    ) -> (i64, i64, f64) {
        if !matches!(common.horz_rel_to, HorzRelTo::Column | HorzRelTo::Para) {
            return (i64::MIN / 4, i64::MAX / 4, height);
        }
        let width = i64::from(common.width as i32).max(0);
        let offset = i64::from(common.horizontal_offset as i32);
        let visible_left = match common.horz_align {
            HorzAlign::Left | HorzAlign::Inside => offset,
            HorzAlign::Center => (reference_width - width).max(0) / 2 + offset,
            HorzAlign::Right | HorzAlign::Outside => (reference_width - width).max(0) - offset,
        };
        let left = visible_left - i64::from(common.margin.left as i32);
        let right = visible_left + width + i64::from(common.margin.right as i32);
        (left, right, height)
    }

    /// 문단의 자리차지 그림이 모두 칸 안너비 안에서 서로 떨어져 있는가. 그런 그림은 줄을
    /// 따로 요구하지 않고 한 띠에 나란히 놓인다(문서 #680 32쪽). 칸 밖으로 밀린 그림이 있으면
    /// 나란히 놓일 자리가 없다(#7333 38쪽: 가로 오프셋 5532HU 가 안너비 5247HU 밖).
    pub(crate) fn pictures_sit_side_by_side(para: &Paragraph, inner_width: i64) -> bool {
        let bands = para.controls.iter().filter_map(|control| match control {
            Control::Picture(picture)
                if !picture.common.treat_as_char
                    && matches!(picture.common.text_wrap, TextWrap::TopAndBottom) =>
            {
                let (left, right, _) =
                    Self::object_horizontal_band(&picture.common, inner_width, 0.0);
                Some((left, right))
            }
            _ => None,
        });
        bands
            .clone()
            .all(|(left, right)| left >= 0 && right <= inner_width)
            && bands.clone().enumerate().all(|(index, (left, right))| {
                bands
                    .clone()
                    .skip(index + 1)
                    .all(|(other_left, other_right)| right <= other_left || other_right <= left)
            })
    }

    /// 가로로 겹치는 개체끼리만 세로로 쌓인다. 겹침 묶음 안에서는 높이를 더하고,
    /// 서로 떨어진 묶음 사이에서는 가장 높은 묶음이 그 문단의 개체 높이다.
    fn stacked_band_height(bands: &mut [(i64, i64, f64)]) -> f64 {
        match Self::stacked_band_height_with_storage(bands, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn stacked_band_height_with_storage<S: crate::storage::Storage>(
        bands: &mut [(i64, i64, f64)],
        storage: &S,
    ) -> Result<f64, S::Error> {
        if bands.len() <= 1 {
            return Ok(bands.first().map(|(_, _, h)| *h).unwrap_or(0.0));
        }
        storage.bytes(std::mem::size_of_val(bands))?;
        bands.sort_by_key(|(left, _, _)| *left);
        let mut best = 0.0f64;
        let mut group_right = i64::MIN;
        let mut group_sum = 0.0f64;
        for &(left, right, height) in bands.iter() {
            if left < group_right {
                group_sum += height;
                group_right = group_right.max(right);
            } else {
                best = best.max(group_sum);
                group_sum = height;
                group_right = right;
            }
            best = best.max(group_sum);
        }
        Ok(best)
    }

    /// 병합 셀도 실제 배치가 선택한 유효 여백으로 내용의 물리 하한을 구한다.
    fn merged_cell_restore_floor_hu(
        table: &Table,
        cell: &crate::model::table::Cell,
        content_hu: i64,
    ) -> i64 {
        content_hu + i64::from(cell.effective_vertical_padding_hu(&table.padding))
    }

    /// [#6124] 비례 축소로 내용 아래까지 눌린 세로 병합 묶음을 되돌린다.
    ///
    /// TAC 표 축소(#5748)의 행별 내용 하한은 `row_span == 1` 셀만 세운다. 세로
    /// 병합 칸은 그 하한에 잡히지 않아, 걸친 행들이 각자 여유만큼 줄어들면
    /// 묶음 전체가 칸 내용보다 짧아질 수 있다. 이때 마지막 걸침 행에 부족분을
    /// 되돌려 준다 — 배분은 그대로 두므로, 눌리지 않은 표의 기하는 불변이다.
    fn restore_shrunk_merged_cells(
        table: &Table,
        row_count: usize,
        row_heights: &mut [f64],
        cell_spacing: f64,
        dpi: f64,
    ) {
        for cell in &table.cells {
            let r = cell.row as usize;
            let span = cell.row_span as usize;
            if span <= 1 || r >= row_count || cell.paragraphs.is_empty() {
                continue;
            }
            let end = (r + span).min(row_count);
            if end <= r
                || cell
                    .paragraphs
                    .iter()
                    .any(crate::renderer::para_has_no_stored_line_segs)
            {
                continue;
            }
            let content_hu = cell
                .paragraphs
                .iter()
                .flat_map(|p| p.line_segs.iter())
                .map(|seg| i64::from(seg.vertical_pos) + i64::from(seg.line_height))
                .max()
                .unwrap_or(0);
            if content_hu <= 0 {
                continue;
            }
            let needed = hwpunit_to_px(
                Self::merged_cell_restore_floor_hu(table, cell, content_hu) as i32,
                dpi,
            );
            // 걸친 행 사이의 칸 간격도 내용이 쓸 수 있는 높이다.
            let spanned: f64 = row_heights[r..end].iter().sum::<f64>()
                + cell_spacing * (end - r).saturating_sub(1) as f64;
            if needed > spanned + 0.5 {
                row_heights[end - 1] += needed - spanned;
            }
        }
    }

    /// [#6660] 병합 칸을 복원한 뒤, 병합되지 않은 행의 남은 여유만 회수한다.
    ///
    /// 첫 축소는 병합 칸의 하한을 모르므로, #6124 복원 뒤에는 선언 높이를
    /// 넘으면서도 다른 행에 여유가 남을 수 있다. exam_science 1쪽 문단 23의
    /// 보기 표가 이 경우다. 복원한 병합 묶음은 그대로 보존하고, 단일행 셀의
    /// 저장 내용+여백 하한 위에 남은 몫만 줄인다. 하한 합이 선언을 넘으면
    /// 필요한 초과 높이는 유지한다. 거대 overfill의 균일 축소에는 적용하지 않는다.
    fn reclaim_unmerged_row_slack(
        table: &Table,
        row_heights: &mut [f64],
        row_floors: &[f64],
        cell_spacing: f64,
        dpi: f64,
    ) {
        match Self::reclaim_unmerged_row_slack_with_storage(
            table,
            row_heights,
            row_floors,
            cell_spacing,
            dpi,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn reclaim_unmerged_row_slack_with_storage<S: crate::storage::Storage>(
        table: &Table,
        row_heights: &mut [f64],
        row_floors: &[f64],
        cell_spacing: f64,
        dpi: f64,
        storage: &S,
    ) -> Result<(), S::Error> {
        let row_count = row_heights.len();
        let target = hwpunit_to_px(table.common.height as i32, dpi);
        let mut excess = row_heights.iter().sum::<f64>()
            + cell_spacing * row_count.saturating_sub(1) as f64
            - target;
        if excess <= 0.5 {
            return Ok(());
        }

        let mut merged_rows = storage.filled(row_count, false)?;
        for cell in &table.cells {
            let start = cell.row as usize;
            let span = cell.row_span as usize;
            if span > 1 && start < row_count {
                merged_rows[start..(start + span).min(row_count)].fill(true);
            }
        }
        for ((height, floor), merged) in row_heights.iter_mut().zip(row_floors).zip(merged_rows) {
            if !merged {
                let recovered = (*height - floor).max(0.0).min(excess);
                *height -= recovered;
                excess -= recovered;
            }
        }

        Ok(())
    }

    /// 저장 텍스트·인라인 수식의 줄 점유와 안 여백을 실제 배치와 공유한다.
    fn stored_cell_text_minimum(
        &self,
        cell: &crate::model::table::Cell,
        table: &Table,
        content: f64,
        padding: f64,
    ) -> Option<f64> {
        if !(self.is_native_hwp5 || self.hwpx_stored_layout)
            || self.is_hwp3_variant
            || self.render_normalization.cell_frame_reflowed(table, cell)
        {
            return None;
        }
        crate::renderer::float_placement::stored_text_line_cell_minimum(cell, content, padding)
    }

    /// 표의 높이를 측정한다.
    /// layout_table과 동일한 방식으로 셀 내용 높이를 고려한다.
    pub(crate) fn measure_table(
        &self,
        table: &Table,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
    ) -> MeasuredTable {
        match self.measure_table_with_storage(
            table,
            para_index,
            control_index,
            styles,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_table_with_storage<S: crate::storage::Storage>(
        &self,
        table: &Table,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
        storage: &S,
    ) -> Result<MeasuredTable, S::Error> {
        self.measure_table_impl_with_storage(
            table,
            para_index,
            control_index,
            styles,
            0,
            1.0,
            storage,
        )
    }

    /// 재귀적 높이 제한
    const MAX_NESTED_DEPTH: usize = 10;

    /// 셀 내 중첩 표들의 총 높이를 계산한다.
    pub fn cell_controls_height(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        depth: usize,
        // [#2195] 부모 셀 전폭(px, 스트레치 기준). 0.0 = 미적용.
        _parent_cell_w: f64,
    ) -> f64 {
        match self.cell_controls_height_with_storage(
            paragraphs,
            styles,
            depth,
            _parent_cell_w,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn cell_controls_height_with_storage<S: crate::storage::Storage>(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        depth: usize,
        // [#2195] 부모 셀 전폭(px, 스트레치 기준). 0.0 = 미적용.
        _parent_cell_w: f64,
        storage: &S,
    ) -> Result<f64, S::Error> {
        if depth >= Self::MAX_NESTED_DEPTH {
            return Ok(0.0);
        }
        paragraphs
            .iter()
            .map(|p| -> Result<_, S::Error> {
                p.controls
                    .iter()
                    .map(|ctrl| -> Result<_, S::Error> {
                        Ok(if let Control::Table(nested) = ctrl {
                            let stretch =
                                self.render_normalization.nested_table_width_scale(nested);
                            let mt = self.measure_table_impl_with_storage(
                                nested,
                                0,
                                0,
                                styles,
                                depth + 1,
                                stretch,
                                storage,
                            )?;
                            Some(mt.total_height)
                        } else {
                            None
                        })
                    })
                    .try_fold(0.0_f64, |sum, value| -> Result<f64, S::Error> {
                        Ok(sum + value?.unwrap_or(0.0))
                    })
            })
            .try_fold(0.0_f64, |sum, value| -> Result<f64, S::Error> {
                Ok(sum + value?)
            })
    }

    /// 셀 내 중첩 표가 실제로 차지하는 하단 위치를 계산한다.
    ///
    /// 중첩 표가 있는 문단의 LINE_SEG.line_height는 표의 실제 높이를 담지 못하는
    /// 문서가 있다. 이 경우 문단의 vertical_pos를 기준으로 중첩 표의 재귀 측정
    /// 높이를 더해 셀 콘텐츠의 실제 끝점을 구한다.
    /// 저장 vpos 사다리가 붕괴한 셀에서, **줄높이에 흡수되지 않은** 중첩 표 높이의 합.
    ///
    /// 사다리가 온전한 셀은 `para_top + 중첩표 높이` 의 max 합성이 성립하지만
    /// (`cell_nested_controls_bottom`), 붕괴한 셀은 `para_top` 이 전부 0 이 되어
    /// max 가 "가장 큰 중첩 표 하나"로 축소된다. 그 경우 줄높이 누적합에 이 값을
    /// 가산해야 한컴 배치와 맞는다.
    ///
    /// 문단의 저장 `line_height` 가 품은 중첩 표 높이를 이미 담고 있으면 가산 대상이
    /// 아니다 — 더하면 이중 계상이다. 한 셀 안에서도 문단별로 다르다(실측: 같은 셀에서
    /// `lh 2535 ⊇ 표 1965` 는 흡수, `lh 900` vs `표 30270` 은 미흡수). 0.7.13
    /// `e16a6070` 의 "이미 표 높이를 담은 LINE_SEG 가 있으면 보정 생략" 과 같은 규약.
    fn unabsorbed_nested_tables_height(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        depth: usize,
    ) -> f64 {
        match self.unabsorbed_nested_tables_height_with_storage(
            paragraphs,
            styles,
            depth,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    fn detached_nested_table_reach_with_storage<S: crate::storage::Storage>(
        &self,
        cell: &crate::model::table::Cell,
        paragraph_heights: &[f64],
        styles: &ResolvedStyleSet,
        depth: usize,
        storage: &S,
    ) -> Result<f64, S::Error> {
        let mut origin = 0.0;
        let mut reach = 0.0_f64;
        if depth < Self::MAX_NESTED_DEPTH {
            for (index, para) in cell.paragraphs.iter().enumerate() {
                for (control_index, control) in para.controls.iter().enumerate() {
                    let Control::Table(child) = control else {
                        continue;
                    };
                    if !crate::renderer::float_placement::nested_table_is_overlay(child)
                        || !crate::renderer::float_placement::nested_table_takes_no_flow(
                            cell, index, child,
                        )
                    {
                        continue;
                    }
                    let stretch = self.render_normalization.nested_table_width_scale(child);
                    let body = self.measure_table_impl_with_storage(
                        child,
                        0,
                        0,
                        styles,
                        depth + 1,
                        stretch,
                        storage,
                    )?;
                    let margins =
                        i32::from(child.outer_margin_top) + i32::from(child.outer_margin_bottom);
                    if let Some(frame) =
                        crate::renderer::float_placement::nested_overlay_outer_frame(
                            para,
                            control_index,
                            child,
                            origin,
                            body.total_height + hwpunit_to_px(margins, self.dpi),
                            self.dpi,
                        )
                    {
                        reach = reach.max(frame.end);
                    }
                }
                origin += paragraph_heights.get(index).copied().unwrap_or_default();
            }
        }
        Ok(reach)
    }

    pub(crate) fn unabsorbed_nested_tables_height_with_storage<S: crate::storage::Storage>(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        depth: usize,
        storage: &S,
    ) -> Result<f64, S::Error> {
        paragraphs
            .iter()
            .enumerate()
            .map(|(index, p)| -> Result<_, S::Error> {
                self.unabsorbed_nested_table_paragraph_height_with_storage(
                    p,
                    paragraphs.get(index + 1),
                    styles,
                    depth,
                    storage,
                )
            })
            .try_fold(0.0_f64, |sum, value| -> Result<f64, S::Error> {
                Ok(sum + value?)
            })
    }

    fn unabsorbed_nested_table_paragraph_height(
        &self,
        p: &Paragraph,
        successor: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        depth: usize,
    ) -> f64 {
        match self.unabsorbed_nested_table_paragraph_height_with_storage(
            p,
            successor,
            styles,
            depth,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn unabsorbed_nested_table_paragraph_height_with_storage<
        S: crate::storage::Storage,
    >(
        &self,
        p: &Paragraph,
        successor: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        depth: usize,
        storage: &S,
    ) -> Result<f64, S::Error> {
        self.unabsorbed_paragraph_height(p, successor, styles, depth, |_, nested| {
            self.nested_total_height(nested, styles, depth, storage)
        })
    }

    fn nested_total_height<S: crate::storage::Storage>(
        &self,
        nested: &Table,
        styles: &ResolvedStyleSet,
        depth: usize,
        storage: &S,
    ) -> Result<f64, S::Error> {
        let stretch = self.render_normalization.nested_table_width_scale(nested);
        Ok(self
            .measure_table_impl_with_storage(nested, 0, 0, styles, depth + 1, stretch, storage)?
            .total_height)
    }

    /// [#11069] 저장 줄이 없는 빈 문단의 단독 자리차지 표는 문단 위끝을
    /// 원점으로 쓴다. 글 앞·뒤에 겹친 표는 중첩 표 합산에서도 제외된다.
    fn unstored_cell_table_lead(&self, paragraphs: &[Paragraph]) -> f64 {
        let [host] = paragraphs else {
            return 0.0;
        };
        if !crate::renderer::float_placement::para_relative_float_table_host(host) {
            return 0.0;
        }
        let mut tables = host.controls.iter().filter_map(|control| match control {
            Control::Table(table)
                if !crate::renderer::float_placement::nested_table_is_overlay(table)
                    && !crate::renderer::float_placement::nested_table_is_page_overlay(table) =>
            {
                Some(table)
            }
            _ => None,
        });
        match (tables.next(), tables.next()) {
            (Some(table), None) if table.common.vert_align == VertAlign::Top => {
                crate::renderer::layout::table_layout::para_relative_float_table_lead(
                    table, self.dpi,
                )
            }
            _ => 0.0,
        }
    }

    fn unabsorbed_paragraph_height<E>(
        &self,
        p: &Paragraph,
        successor: Option<&Paragraph>,
        styles: &ResolvedStyleSet,
        depth: usize,
        mut measure: impl FnMut(usize, &Table) -> Result<f64, E>,
    ) -> Result<f64, E> {
        if depth >= Self::MAX_NESTED_DEPTH {
            return Ok(0.0);
        }
        let para_max_lh = p.line_segs.iter().map(|s| s.line_height).max().unwrap_or(0);
        p.controls
            .iter()
            .enumerate()
            .map(|(index, ctrl)| -> Result<_, E> {
                let Control::Table(nested) = ctrl else {
                    return Ok(None);
                };
                if crate::renderer::float_placement::nested_table_is_overlay(nested)
                    || crate::renderer::float_placement::nested_table_is_page_overlay(nested)
                {
                    return Ok(None);
                }
                if !crate::renderer::para_has_no_stored_line_segs(p)
                    && crate::renderer::float_placement::stored_nested_wrap_anchor_height_hu(
                        nested, p,
                    )
                    .is_some()
                {
                    // 실제 배치도 앵커 줄만 전진한다. 어울림 표의 시각 하단은
                    // cell_nested_controls_bottom과 합치며 줄 뒤에 다시 쌓지 않는다.
                    return Ok(None);
                }
                // [#7419] 글자처럼 취급(TAC) 표는 글줄 안의 글자라 재조판 프레임이 발행한 합성 줄이
                // 이미 그 줄 높이만큼 표를 담았다. 그 높이가 표 선언보다 작아도 같다 — 재조판 줄은
                // 선언이 아니라 실측 표 높이로 서므로(docs#926 36384689: 합성 줄 27613HU = 실측,
                // 선언 27878HU) 선언과 비교해 전량을 다시 더하면 칸 내용이 표 하나만큼 두 번 쌓인다.
                // 실측이 줄을 넘는 성장분만 더한다. 글줄 밖 블록 표(비-TAC)는 합성 줄이 글자 높이만
                // 담으므로(87520: 줄 1200HU, 표 선언 10014HU) 종전대로 표 전량을 더한다. 유효한 저장
                // 줄은 종전처럼 선언 이상일 때만 흡수로 본다.
                let synthetic_line_holds_table = nested.common.treat_as_char
                    && para_max_lh > 0
                    && crate::renderer::para_has_no_stored_line_segs(p);
                if synthetic_line_holds_table || para_max_lh >= nested.common.height as i32 {
                    if !crate::renderer::para_has_no_stored_line_segs(p) {
                        return Ok(None);
                    }
                    let total_height = measure(index, nested)?;
                    let grown = total_height - hwpunit_to_px(para_max_lh, self.dpi);
                    return Ok((grown > 0.5).then_some(grown));
                }
                let total_height = measure(index, nested)?;
                // 후속 원본 줄이 실측 상자를 정확히 닫으면 그 사다리가 이미
                // 표의 공간을 흡수했다. 짧은 호스트 줄높이로 다시 더하지 않는다.
                if (self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.render_normalization.table_text_reflowed(nested)
                    && successor.is_some_and(|next| {
                        crate::renderer::float_placement::stored_empty_control_table_frame(
                            p,
                            next,
                            nested,
                            total_height,
                            styles
                                .para_styles
                                .get(p.para_shape_id as usize)
                                .map_or(0.0, |style| style.spacing_before),
                            0,
                            self.dpi,
                        )
                        .is_some()
                    })
                {
                    return Ok(None);
                }
                let om = hwpunit_to_px(nested.outer_margin_top as i32, self.dpi)
                    + hwpunit_to_px(nested.outer_margin_bottom as i32, self.dpi);
                Ok(Some(
                    crate::renderer::float_placement::table_body_height_with_declared_floor(
                        nested,
                        total_height,
                        self.dpi,
                    ) + om,
                ))
            })
            .try_fold(0.0_f64, |sum, value| -> Result<f64, E> {
                Ok(sum + value?.unwrap_or(0.0))
            })
    }

    /// 저장 호스트 줄이 중첩 표의 **선언** 높이는 품지만, 칸 내용이 자라난 **실측**
    /// 높이는 못 담을 때 그 초과분(px)의 합.
    ///
    /// `unabsorbed_nested_tables_height` 는 `lh ≥ 선언` 이면 표를 줄이 흡수했다고 보고
    /// 건너뛴다. 그러나 선언 높이로만 적힌 줄(둘째 문단부터 vpos=0 인 붕괴 사다리,
    /// 생성기 저장본)은 중첩 표의 칸이 내용만큼 자란 뒤의 높이를 모른다. 페인트는
    /// `resolve_row_heights` 로 자란 행을 그대로 그리므로(#7140) 측정이 선언에 머물면
    /// 칸이 짧게 재어지고, 뒤 중첩 표가 칸 viewport 에 잘려 행이 사라진다(#7872:
    /// 1×1 문항 틀 900HU, 둘째 글자처럼 취급 표의 ④⑤ 행 소실).
    ///
    /// 붕괴 사다리·NO_LS 의 additive 경로에서만 더한다. 온전한 사다리는 저장 좌표가
    /// 흡수의 증언이므로 그대로 둔다.
    fn outgrown_absorbed_nested_tables_height(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        depth: usize,
    ) -> f64 {
        match self.outgrown_absorbed_nested_tables_height_with_storage(
            paragraphs,
            styles,
            depth,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn outgrown_absorbed_nested_tables_height_with_storage<
        S: crate::storage::Storage,
    >(
        &self,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        depth: usize,
        storage: &S,
    ) -> Result<f64, S::Error> {
        if depth >= Self::MAX_NESTED_DEPTH {
            return Ok(0.0);
        }
        let para_count = paragraphs.len();
        paragraphs
            .iter()
            .enumerate()
            .map(|(pidx, p)| -> Result<_, S::Error> {
                let para_max_lh = p.line_segs.iter().map(|s| s.line_height).max().unwrap_or(0);
                if para_max_lh <= 0 {
                    return Ok(0.0);
                }
                let line = hwpunit_to_px(para_max_lh, self.dpi);
                let mut occupied = 0.0f64;
                let excess: f64 = p
                    .controls
                    .iter()
                    .map(|ctrl| -> Result<_, S::Error> {
                        let Control::Table(nested) = ctrl else {
                            return Ok(None);
                        };
                        if crate::renderer::float_placement::nested_table_is_overlay(nested)
                            || crate::renderer::float_placement::nested_table_is_page_overlay(
                                nested,
                            )
                            || para_max_lh < nested.common.height as i32
                        {
                            return Ok(None);
                        }
                        let stretch = self.render_normalization.nested_table_width_scale(nested);
                        let mt = self.measure_table_impl_with_storage(
                            nested,
                            0,
                            0,
                            styles,
                            depth + 1,
                            stretch,
                            storage,
                        )?;
                        let declared = hwpunit_to_px(nested.common.height as i32, self.dpi);
                        let om = hwpunit_to_px(nested.outer_margin_top as i32, self.dpi)
                            + hwpunit_to_px(nested.outer_margin_bottom as i32, self.dpi);
                        let needed = mt.total_height.max(declared) + om;
                        occupied = occupied.max(needed);
                        Ok((needed > line + 0.5).then_some(needed - line))
                    })
                    .try_fold(0.0_f64, |sum, value| -> Result<f64, S::Error> {
                        Ok(sum + value?.unwrap_or(0.0))
                    })?;
                if excess <= 0.0 {
                    return Ok(0.0);
                }
                // 낡은 host 줄의 저장 줄간격은 생성기 값이다(표 선언 높이의 비율). 한/글은
                // 그 줄을 다시 조판하므로 줄 뒤 간격도 저장 줄 없는 host 와 같은 글자 크기
                // 기준 값으로 바꾼다. `text_height` 가 칸의 마지막 문단이 아닌 줄에만 저장
                // 줄간격을 더했으므로 같은 조건에서만 맞바꾼다.
                let spacing_swap = if pidx + 1 < para_count
                    && stored_tac_table_host_line_outgrown(p, occupied, self.dpi)
                {
                    let stored = p
                        .line_segs
                        .iter()
                        .map(|seg| hwpunit_to_px(seg.line_spacing, self.dpi))
                        .fold(0.0f64, f64::max);
                    reflowed_tac_table_host_trailing_spacing_px(p, styles, self.dpi)
                        .map_or(0.0, |reflowed| reflowed - stored)
                } else {
                    0.0
                };
                Ok(excess + spacing_swap)
            })
            .try_fold(0.0_f64, |sum, value| -> Result<f64, S::Error> {
                Ok(sum + value?)
            })
    }

    fn cell_stored_block_flow(
        &self,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        depth: usize,
    ) -> Option<crate::renderer::float_placement::StoredBlockCellFlow> {
        match self.cell_stored_block_flow_with_storage(
            cell,
            styles,
            depth,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn cell_stored_block_flow_with_storage<S: crate::storage::Storage>(
        &self,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        depth: usize,
        storage: &S,
    ) -> Result<Option<crate::renderer::float_placement::StoredBlockCellFlow>, S::Error> {
        if depth >= Self::MAX_NESTED_DEPTH || cell.text_direction != 0 {
            return Ok(None);
        }
        crate::renderer::float_placement::stored_block_cell_flow_with_storage(
            &cell.paragraphs,
            styles,
            self.dpi,
            |nested| -> Result<_, S::Error> {
                let stretch = self.render_normalization.nested_table_width_scale(nested);
                Ok(self
                    .measure_table_impl_with_storage(
                        nested,
                        0,
                        0,
                        styles,
                        depth + 1,
                        stretch,
                        storage,
                    )?
                    .total_height
                    + hwpunit_to_px(
                        i32::from(nested.outer_margin_top) + i32::from(nested.outer_margin_bottom),
                        self.dpi,
                    ))
            },
            storage,
        )
    }

    fn cell_reflow_block_flow(
        &self,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        depth: usize,
        inner_width: f64,
    ) -> Option<crate::renderer::float_placement::ReflowBlockCellFlow> {
        match self.cell_reflow_block_flow_with_storage(
            cell,
            styles,
            depth,
            inner_width,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }
    fn cell_reflow_block_flow_with_storage<S: crate::storage::Storage>(
        &self,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        depth: usize,
        inner_width: f64,
        storage: &S,
    ) -> Result<Option<crate::renderer::float_placement::ReflowBlockCellFlow>, S::Error> {
        crate::storage::with_optional(|failure| {
            if depth >= Self::MAX_NESTED_DEPTH || cell.text_direction != 0 || self.is_hwp3_variant {
                return None;
            }
            crate::storage::optional(
                crate::renderer::float_placement::reflow_block_cell_flow_in_width_with_storage(
                    &cell.paragraphs,
                    styles,
                    self.dpi,
                    inner_width,
                    self.stored_geometry_policy,
                    |child| {
                        let stretch = self.render_normalization.nested_table_width_scale(child);
                        let measured = self.measure_table_impl_with_storage(
                            child,
                            0,
                            0,
                            styles,
                            depth + 1,
                            stretch,
                            storage,
                        )?;
                        if let Some(flow) = self.measured_reflow_external_flow_with_storage(
                            child,
                            styles,
                            depth + 1,
                            &measured,
                            storage,
                        )? {
                            return Ok(flow.effective_height);
                        }
                        Ok(measured.row_frame_heights.as_ref().map_or(
                            measured.total_height - measured.caption_height,
                            |rows| {
                                rows.iter().sum::<f64>()
                                    + measured.cell_spacing * (rows.len() + 1) as f64
                            },
                        ))
                    },
                    storage,
                ),
                failure,
            )?
        })
    }

    fn cell_nested_controls_bottom(
        &self,
        parent: &Table,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        depth: usize,
        // [#2195] 부모 셀 전폭(px, 스트레치 기준). 0.0 = 미적용.
        _parent_cell_w: f64,
    ) -> f64 {
        match self.cell_nested_controls_bottom_with_storage(
            parent,
            cell,
            styles,
            depth,
            _parent_cell_w,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn cell_nested_controls_bottom_with_storage<S: crate::storage::Storage>(
        &self,
        parent: &Table,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        depth: usize,
        // [#2195] 부모 셀 전폭(px, 스트레치 기준). 0.0 = 미적용.
        _parent_cell_w: f64,
        storage: &S,
    ) -> Result<f64, S::Error> {
        if depth >= Self::MAX_NESTED_DEPTH {
            return Ok(0.0);
        }
        let paragraphs = &cell.paragraphs;
        // A normal stored ladder may reject the sequential plan after looking
        // at a child. Reuse that recursive measurement in the stored fallback.
        let mut nested_body_heights = std::collections::HashMap::new();
        let flow = if cell.text_direction == 0 {
            crate::renderer::float_placement::stored_block_cell_flow_with_storage(
                paragraphs,
                styles,
                self.dpi,
                |nested| -> Result<_, S::Error> {
                    let stretch = self.render_normalization.nested_table_width_scale(nested);
                    let height = self
                        .measure_table_impl_with_storage(
                            nested,
                            0,
                            0,
                            styles,
                            depth + 1,
                            stretch,
                            storage,
                        )?
                        .total_height;
                    storage.reserve_map(&mut nested_body_heights, 1)?;
                    nested_body_heights.insert(nested as *const Table as usize, height);
                    Ok(height
                        + hwpunit_to_px(
                            i32::from(nested.outer_margin_top)
                                + i32::from(nested.outer_margin_bottom),
                            self.dpi,
                        ))
                },
                storage,
            )?
        } else {
            None
        };
        if let Some(flow) = flow {
            return Ok(flow.bottom);
        }
        // [#4533] `para_top + nested_h` 는 "중첩 표가 앵커 문단 아래로 흐른다"는
        // 가정이다. 앵커 줄이 셀 하단에 있고 표가 셀 상단에 절대배치되는 서식
        // 문서(기장군 20420347: para_top 740.9 + 601.8 = 1342.6 vs 선언 794.1)
        // 에서는 이 가정이 셀을 548px 부풀려 후속 문단을 쪽 밖으로 민다.
        // 호스트 **뒤에** 저장 사다리가 이어지면(뒤 문단 저장 vpos ≥ para_top)
        // 그 사다리가 흐름-표 공간까지 이미 증명하므로 사다리 끝점으로 캡한다.
        // 호스트가 마지막 문단이면 기존 휴리스틱 유지(lh 미반영 문서의 원 목적).
        // HWPX 계산-lineseg 는 사다리 의미가 달라 hwp5 네이티브에서만 발동한다.
        let ladder_end: f64 = if self.is_native_hwp5
            && paragraphs
                .iter()
                .all(|p| !crate::renderer::para_has_no_stored_line_segs(p))
        {
            paragraphs
                .iter()
                .flat_map(|p| p.line_segs.iter())
                .map(|s| hwpunit_to_px(s.vertical_pos.saturating_add(s.line_height), self.dpi))
                .fold(0.0f64, f64::max)
        } else {
            0.0
        };
        // 앞 문단의 흐름 중첩 표 끝. 뒤 호스트의 저장 갭이 그 표의 띠인지 가린다.
        let prior_nested_end = std::cell::Cell::new(0.0f64);
        paragraphs
            .iter()
            .enumerate()
            .map(|(pidx, p)| -> Result<_,S::Error> {

                // 저장 줄별 그룹은 배치와 공유한다. 저장 줄의 간격과 빈 줄도
                // 점유 범위에 포함하고, NO_LS에서는 TAC 같은 줄을 추정하지 않는다.
                let groups = crate::renderer::float_placement::nested_table_groups_with_storage(
                    p,
                    self.hwpx_stored_layout, storage)?;
                let mut closed_frame = None;
                let mut stored_host_frame = None;
                let heights: Vec<f64> = storage.try_collect(p.controls.iter().enumerate().map(|(control_index, ctrl)| -> Result<_,S::Error> {

    Ok(if let Control::Table(nested) = ctrl {
                        let stretch = self.render_normalization.nested_table_width_scale(nested);
let body_height=match nested_body_heights
                            .get(&(nested.as_ref() as *const Table as usize))
                            .copied()
                             {Some(height)=>height,None=>{
                                self.measure_table_impl_with_storage(
                                    nested,
                                    0,
                                    0,
                                    styles,
                                    depth + 1,
                                    stretch,
                                    storage,
                                )?
                                .total_height
                            }};
                        if !self.session_edited
                            && (self.is_native_hwp5 || self.hwpx_stored_layout)
                            && !self.render_normalization.table_text_reflowed(parent)
                            && !self.render_normalization.table_text_reflowed(nested)
                        {
                            stored_host_frame = crate::renderer::float_placement::stored_nested_host_frame(
                                p, nested, control_index, 0.0, body_height, self.dpi,
                            );
                        }
                        // 기존 한 번의 재귀 측정에서 닫힌 상자도 함께 생산한다.
                        // 미수용 경로에서 자식을 다시 측정하지 않는다.
                        if (self.is_native_hwp5 || self.hwpx_stored_layout)
                            && !self.render_normalization.table_text_reflowed(nested)
                        {
                            closed_frame = paragraphs.get(pidx + 1).and_then(|next| {
                                crate::renderer::float_placement::stored_empty_control_table_frame(
                                    p,
                                    next,
                                    nested,
                                    body_height,
                                    styles
                                        .para_styles
                                        .get(p.para_shape_id as usize)
                                        .map_or(0.0, |style| style.spacing_before),
                                    0,
                                    self.dpi,
                                )
                            });
                        }
                        let outer_margin = hwpunit_to_px(
                            i32::from(nested.outer_margin_top)
                                + i32::from(nested.outer_margin_bottom),
                            self.dpi,
                        );
                        let lead = if pidx + 1 == paragraphs.len() {
                            crate::renderer::layout::table_layout::para_relative_float_table_lead(
                                nested, self.dpi,
                            )
                        } else {
                            0.0
                        };
                        // 셀 배치의 calc_nested_controls_bottom_height와 같은
                        // 개체 바깥 상자와 마지막 문단 앵커 오프셋을 소비한다.
                        (if crate::renderer::composer::inline_table_needs_reflow_measurement(nested) { body_height } else { crate::renderer::float_placement::table_body_height_with_declared_floor(nested, body_height, self.dpi) })
                            + outer_margin
                            + lead
                    } else {
                        0.0
                    })
}))?;
                if let Some(frame) = stored_host_frame {
                    // 배제 개체도 칸의 물리 공간은 점유한다. 흐름 전진과 구분하며
                    // 배치가 소비하는 저장 앵커·오프셋·바깥여백을 그대로 사용한다.
                    return Ok(crate::renderer::float_placement::stored_nested_host_content_bottom(
                        paragraphs, pidx, frame, self.dpi,
                    ));
                }
                if let Some(frame) = closed_frame {
                    return Ok(frame.occupied_bottom);
                }
                let para_top_hu = p.line_segs.first().map_or(0, |s| s.vertical_pos);
                let stored_line_lead =
                    crate::renderer::float_placement::nested_overlay_stored_line_lead(
                        p,
                        pidx,
                        styles
                            .para_styles
                            .get(p.para_shape_id as usize)
                            .map_or(0.0, |s| s.spacing_before),
                        self.dpi,
                    );
                let mut nested_h = 0.0f64;
                for group in groups {
                    let height = crate::renderer::float_placement::nested_group_occupied_height(
                        p,
                        &group,
                        &heights,
                        stored_line_lead,
                        self.dpi,
                    );
                    let top = group.top_hu(paragraphs, pidx, !self.session_edited && (self.is_native_hwp5 || self.hwpx_stored_layout))
                        .map_or(0.0, |y| hwpunit_to_px(y.saturating_sub(para_top_hu), self.dpi));
                    nested_h = nested_h.max(top + height);
                }
    Ok(if nested_h <= 0.0 {
                    0.0
                } else {
                    let para_top = p
                        .line_segs
                        .first()
                        .filter(|_| {
                            pidx > 0 || !crate::renderer::zero_width_line_hosts_topbottom_table(p)
                        })
                        .map(|s| hwpunit_to_px(s.vertical_pos, self.dpi))
                        .unwrap_or(0.0);
                    // 절대배치의 직접 증거는 "표의 공간이 호스트 줄 **위**에 이미
                    // 예약됨"이다 — 직전 저장 줄 끝→호스트 vpos 갭이 표 높이만큼
                    // 벌어진다(기장군 612 vs 표 598 · 수면 작성례 563 vs 536.5 —
                    // 호스트가 셀 마지막 문단인 변형도 같은 식으로 갈린다). 흐름형
                    // (lh 미흡수 포함)은 직전 갭이 평범한 줄간격이라 배제되고,
                    // 호스트가 셀 첫 문단이면(49308 조각 셀) 직전 줄이 없어 배제된다.
                    let prev_end = crate::renderer::float_placement::nested_host_gap_start(
                        paragraphs,
                        pidx,
                        para_top,
                        prior_nested_end.get(),
                        self.dpi,
                    );
                    let gap_before = para_top - prev_end;
                    // [#5723] 호스트가 **셀 첫 문단**인데 그 줄의 저장 vpos 가 표
                    // 높이 이상으로 내려가 있으면(셀 상단→줄 갭 = 표 공간), 그 줄은
                    // wrap 개체에 밀려난 줄이다 (#2226 displaced-line 의 표 판) —
                    // PARA 기준 float 표의 원점은 문단 시작이므로 para_top 가산은
                    // 표 공간의 이중 계상이다. 156630807 p14: 저장 줄 155.4px 아래에
                    // SQUARE 표 147.8px 를 다시 얹어 셀 303.2px(한글 184px), 짝 셀과의
                    // CENTER 슬랙 60.8px 로 왼쪽 표만 내려갔다. 중간 문단 호스트는
                    // para_top 이 앞 내용 누적이라 갭 증거가 없어 제외한다(53326
                    // 58쪽 MATCH 유지).
                    let host_line_displaced_below_float = pidx == 0
                        && !prev_end.is_finite()
                        && para_top > 0.0
                        && nested_h <= para_top + 0.5
                        // 갭이 표 공간 규모여야 한다(바깥여백·줄간격 허용) — 갭이
                        // 표보다 훨씬 크면 밀림이 아니라 임의 절대배치다.
                        && para_top <= nested_h * 1.15 + 8.0
                        && p.controls.iter().all(|ctrl| {
                            !matches!(ctrl, Control::Table(nested)
                            if nested.common.treat_as_char
                                || !matches!(
                                    nested.common.vert_rel_to,
                                    crate::model::shape::VertRelTo::Para
                                ))
                        });
                    let candidate = if host_line_displaced_below_float {
                        nested_h
                    } else {
                        para_top + nested_h
                    };
                    // 쪽을 넘는 거대 중첩 표는 셀 사다리가 조각-국소라 표를
                    // 기술하지 못한다(49308: nested_h 2664 vs ladder_end 122 —
                    // 캡하면 쪽수 70->69 로 한글 71쪽에서 멀어짐). 표가 사다리
                    // 안에 들어갈 때만 절대배치 캡을 허용한다.
                    let anchored_not_flowing = ladder_end > 0.0
                        && nested_h <= ladder_end
                        && prev_end.is_finite()
                        && gap_before >= nested_h * 0.85;
                    let bottom = if anchored_not_flowing {
                        candidate.min(ladder_end)
                    } else {
                        candidate
                    };
                    // [#8686] 흐름을 전진시키지 않는 저장 호스트 배제 띠는 뒤 문단이
                    // 오프셋 위 공간에 있어도 칸 내용의 끝이다. 배치와 같은 프레임을 쓴다.
                    let bottom = if self.is_native_hwp5 || self.hwpx_stored_layout {
                        let spacing_before = styles
                            .para_styles
                            .get(p.para_shape_id as usize)
                            .map_or(0.0, |s| s.spacing_before);
                        let last = pidx + 1 == paragraphs.len();
                        p.controls
                            .iter()
                            .enumerate()
                            .filter_map(|(ci, ctrl)| {
                                let Control::Table(nested) = ctrl else {
                                    return None;
                                };
                                if self.render_normalization.table_text_reflowed(nested) {
                                    return None;
                                }
                                let margins = hwpunit_to_px(
                                    i32::from(nested.outer_margin_top)
                                        + i32::from(nested.outer_margin_bottom),
                                    self.dpi,
                                );
                                let lead = if last {
                                    crate::renderer::layout::table_layout::para_relative_float_table_lead(
                                        nested, self.dpi,
                                    )
                                } else {
                                    0.0
                                };
                                crate::renderer::float_placement::stored_host_exclusion_bottom(
                                    p,
                                    &paragraphs[pidx + 1..],
                                    nested,
                                    ci,
                                    para_top - spacing_before,
                                    para_top,
                                    heights[ci] - margins - lead,
                                    self.dpi,
                                )
                            })
                            .fold(bottom, f64::max)
                    } else {
                        bottom
                    };
                    prior_nested_end.set(prior_nested_end.get().max(bottom));
                    bottom
                })
}) .try_fold(0.0_f64, |sum,value| -> Result<f64,S::Error>{Ok(sum.max(value?))})
    }

    /// 칸 문단 높이를 차례로 쌓되, 저장 줄 없는 어울림 그림 호스트 뒤의 글줄은
    /// 그림 아래에서 시작한다(배치 `CellSquareStackTextFloor` 와 같은 규칙).
    fn square_floor_text_height(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        heights: &[f64],
        styles: &ResolvedStyleSet,
    ) -> f64 {
        if composed.len() != paragraphs.len() || heights.len() != paragraphs.len() {
            return heights.iter().sum();
        }
        let mut floor = crate::renderer::layout::CellSquareStackTextFloor::default();
        let text_width =
            crate::renderer::layout::CellSquareStackTextFloor::text_band_width(composed, self.dpi);
        let mut y = 0.0f64;
        for (pidx, ((comp, para), h)) in composed
            .iter()
            .zip(paragraphs.iter())
            .zip(heights.iter())
            .enumerate()
        {
            y = floor.paragraph_top(self.dpi, paragraphs, styles, pidx, comp, para, y);
            // 그리기와 같은 빈 문단 전진(자리 줄 대신 em 줄박스)으로 쌓아 바닥을 맞춘다.
            y += crate::renderer::layout::CellSquareStackTextFloor::paragraph_advance(
                self.dpi,
                paragraphs,
                styles,
                pidx,
                comp,
                para,
                *h,
                self.is_hwp3_variant,
                text_width,
            );
        }
        y
    }

    /// 표의 높이를 측정한다 (depth 기반 재귀).
    fn measure_table_impl(
        &self,
        table: &Table,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
        depth: usize,
        // [#2195] 중첩 표 render-only 폭 보정의 호환 매개변수. 비-TAC 중첩 표는
        // 저장 폭으로 측정한다(76076 표325 r6: 487.6px). 부모 셀 폭으로의 근소
        // 확장은 PDF 줄바꿈·조각 높이를 바꾸므로 RenderNormalizationOverlay가
        // 1.0을 반환한다.
        width_scale: f64,
    ) -> MeasuredTable {
        match self.measure_table_impl_with_storage(
            table,
            para_index,
            control_index,
            styles,
            depth,
            width_scale,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_table_impl_with_storage<S: crate::storage::Storage>(
        &self,
        table: &Table,
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
        depth: usize,
        // [#2195] 중첩 표 render-only 폭 보정의 호환 매개변수. 비-TAC 중첩 표는
        // 저장 폭으로 측정한다(76076 표325 r6: 487.6px). 부모 셀 폭으로의 근소
        // 확장은 PDF 줄바꿈·조각 높이를 바꾸므로 RenderNormalizationOverlay가
        // 1.0을 반환한다.
        width_scale: f64,
        storage: &S,
    ) -> Result<MeasuredTable, S::Error> {
        let width_scale =
            width_scale.max(self.render_normalization.nested_table_width_scale(table));
        if depth >= Self::MAX_NESTED_DEPTH {
            let rc = table.row_count as usize;
            let (rbs, rbe) = compute_row_blocks_with_storage(table, rc, storage)?;
            return Ok(MeasuredTable {
                para_index,
                control_index,
                total_height: 0.0,
                row_heights: storage.filled(rc, 0.0)?,
                baseline_row_heights: None,
                baseline_declared_row_heights: Vec::new(),
                row_frame_heights: None,
                fragment_block_frames: Vec::new(),
                nested_row_trims: Vec::new(),
                unwrapped_table_depth: 0,
                caption_height: 0.0,
                cell_spacing: 0.0,
                cumulative_heights: storage.filled(rc + 1, 0.0)?,
                repeat_header: false,
                has_header_cells: false,
                cells: Vec::new(),
                page_break: crate::model::table::TablePageBreak::None,
                row_block_start: rbs,
                row_block_end: rbe,
            });
        }
        // 측정 행과 실제 배치가 같은 표를 소유해야 한다. 독립적인 셀 채움이나
        // 자식 문단 프레임이 있으면 부모 행을 측정하고 일반 셀 경로를 유지한다.
        if let Some(nested) = transparent_table_wrapper_child(table, styles) {
            let mut measured = self.measure_table_impl_with_storage(
                nested,
                para_index,
                control_index,
                styles,
                depth,
                width_scale,
                storage,
            )?;
            measured.unwrapped_table_depth += 1;
            // 자식 행은 그대로 쓰되, 외곽 표의 위·아래 캡션은 독립된 띠로 남긴다.
            if let Some(caption) = &table.caption {
                let height = self.measure_caption_with_storage(&table.caption, styles, storage)?;
                if height > 0.0 {
                    let band = height + hwpunit_to_px(caption.spacing as i32, self.dpi);
                    measured.caption_height += height;
                    measured.total_height += band;
                }
            }
            return Ok(measured);
        }

        // 표 레이아웃은 열 그리드를 먼저 해석한 뒤 셀 문단을 그 너비에 맞춰 줄바꿈한다.
        // 저장된 개별 cell.width는 행 보조값일 수 있어(특히 한 행의 합이 표 폭과 다른
        // HWP5 표) 그대로 높이 측정에 쓰면 화면보다 좁은 폭에서 재합성해 행을 과대
        // 계상한다. layout과 같은 소유 폭을 한 번 계산해 모든 텍스트·중첩 표 측정에
        // 사용한다. #7333 9쪽 pi=157의 1,303HU 보조 폭이 대표 사례다.
        let paragraph_frame_owner_widths =
            table.paragraph_frame_owner_widths_with_storage(storage)?;
        let measured_cell_width_px = |cell_index: usize, cell: &crate::model::table::Cell| {
            let width = paragraph_frame_owner_widths
                .get(cell_index)
                .copied()
                .unwrap_or_else(|| cell.width.min(i32::MAX as u32) as i32);
            if width > 0 {
                hwpunit_to_px(width, self.dpi) * width_scale
            } else {
                0.0
            }
        };

        let row_count = table.row_count as usize;
        let coincident_source_height = |cell: &crate::model::table::Cell| {
            ((self.is_native_hwp5 || self.hwpx_stored_layout)
                && !self.session_edited
                && !self.render_normalization.cell_frame_reflowed(table, cell))
            .then(|| {
                crate::renderer::float_placement::stored_coincident_empty_cell_height(cell, table)
            })
            .flatten()
            .map(|height| hwpunit_to_px(height, self.dpi))
        };
        let mut row_heights = storage.filled(row_count, 0.0f64)?;
        // 행별 **컨텐츠** 하한 — 2단계에서만 채워지며, 병합 선언이 행합보다 작을 때
        // (2-b 축소 규칙) 글자가 잘리지 않도록 축소 바닥으로 쓴다.
        let mut content_row_floor = storage.filled(row_count, 0.0f64)?;
        let mut reflow_picture_row_floor = storage.filled(row_count, 0.0f64)?;

        // 1단계: row_span==1인 셀에서 행별 최대 높이 추출
        // cell.height는 HWP가 저장한 셀 높이 (pad + content, trailing ls 미포함)
        for cell in &table.cells {
            if cell.row_span == 1 && (cell.row as usize) < row_count {
                let r = cell.row as usize;
                if cell.height < 0x80000000 {
                    let h = coincident_source_height(cell)
                        .unwrap_or_else(|| hwpunit_to_px(cell.height as i32, self.dpi));
                    if h > row_heights[r] {
                        row_heights[r] = h;
                    }
                }
            }
        }

        // [#6761/#6312] 빈 앵커 줄의 소유는 해당 셀의 저장 내용으로 판단한다.
        // 다른 셀의 큰 글줄이 행을 확장해도 이 셀의 앵커 줄이 독립 내용으로
        // 바뀌지 않는다. 초기 공유 행 최소 안에 이 셀의 줄·개체가 들어가면
        // 빈 줄과 개체를 다시 쌓지 않고, 실제 행 높이는 아래 내용 측정으로 확정한다.
        let cell_declared_row_covers_stored_content: Vec<bool> =
            storage.try_collect(table.cells.iter().map(|cell| -> Result<_, S::Error> {
                let Some(&declared) = row_heights.get(cell.row as usize) else {
                    return Ok(false);
                };
                if cell.row_span != 1 || declared <= 0.0 {
                    return Ok(false);
                }
                let stored_line_extent = cell
                    .paragraphs
                    .iter()
                    .flat_map(|pp| pp.line_segs.iter())
                    .filter(|seg| seg.vertical_pos >= 0 && seg.line_height > 0)
                    .map(|seg| {
                        hwpunit_to_px(seg.vertical_pos.saturating_add(seg.line_height), self.dpi)
                    })
                    .fold(0.0f64, f64::max);
                Ok(stored_line_extent <= declared + 0.5
                    && self.measure_non_inline_controls_height_with_storage(
                        cell,
                        &table.padding,
                        storage,
                    )? <= declared + 0.5)
            }))?;

        // 저장 줄 수가 달라진 행은 원본 표의 높이 합이 맞아도 저장 행 상자를 재사용할 수 없다.
        let independent_rows = super::composer::uses_independent_inline_rows(table, styles);
        let mut recomposed_rows = Vec::new();
        let merged_text = self.is_native_hwp5 && reflowable_merged_text_table(table);
        let mut expanded_stored_cell = false;
        // 재구성한 줄은 뒤의 선언 높이 조정·상세 컷 원장도 같은 셀에서 소비한다.
        // 원본 저장 줄로 하한을 다시 만들면 이미 수용한 새 줄이 축소·클리핑된다.
        let mut current_cell_frames =
            std::collections::HashMap::<usize, crate::model::table::Cell>::new();
        // 행 높이와 상세 컷 원장은 같은 자식 표를 여러 번 만난다. 이 부모 표의
        // 측정 중에만 자식 본체 실측값을 공유하고, 글줄 흡수와 후속 문단은 매번 판정한다.
        let mut nested_heights = std::collections::HashMap::new();
        let mut unabsorbed_height = |cell: usize, first: usize, paragraphs: &[Paragraph]| {
            paragraphs
                .iter()
                .enumerate()
                .try_fold(0.0, |sum, (offset, p)| {
                    let para = first + offset;
                    // 프레임 사본은 원본 포인터의 폭 투영을 상속하지 않으며
                    // paragraph_with_frame_geometry가 인라인 표의 선언 높이를 갱신할 수 있다.
                    let source = std::ptr::eq(p, &table.cells[cell].paragraphs[para]);
                    let extra = self.unabsorbed_paragraph_height(
                        p,
                        paragraphs.get(offset + 1),
                        styles,
                        depth,
                        |control, nested| {
                            let key = (cell, para, control, source, nested.common.height);
                            if let Some(&height) = nested_heights.get(&key) {
                                return Ok::<f64, S::Error>(height);
                            }
                            let height =
                                self.nested_total_height(nested, styles, depth, storage)?;
                            storage.insert_map(&mut nested_heights, key, height)?;
                            Ok(height)
                        },
                    )?;
                    Ok::<f64, S::Error>(sum + extra)
                })
        };
        // 저장 줄이 없는 일반 텍스트 칸은 아래 상세 측정에서도 같은 폭으로
        // 다시 줄을 나눈다. 한 문단 한 줄이면 분할 높이 하나만 보관하면 된다.
        let mut single_line_cut_heights = Vec::new();
        // 2단계: 셀 내 실제 컨텐츠 높이 계산 (layout_table과 동일)
        for (cell_index, cell) in table.cells.iter().enumerate() {
            if cell.row_span == 1 && (cell.row as usize) < row_count {
                let r = cell.row as usize;
                // [Task #1785] 셀 패딩 — aim=false 는 layout 의 레거시 보존값 규칙
                // (Cell::effective_padding)과 통일: 단순 table.padding 폴백은 cell > table
                // 보존값 케이스에서 layout 렌더와 어긋나 표 높이가 틀어진다 (36381023
                // micro-grid 결재란 라운드트립 9.3px). aim=true 는 기존대로 cell.padding
                // 을 0 포함 그대로 존중 — layout 의 `!= 0 → 표 기본 폴백`과 다르지만,
                // #493 세로 Shift 리사이즈(셀보호2.hwp 셀[20] aim=true pad top/bottom=0)가
                // 이 의미에 의존한다 (#1809 완전 통일 시도는 해당 테스트 회귀로 원복 —
                // vertical_shift_local_height_keeps_unrelated_cells_stable).
                let eff_pad = if cell.apply_inner_margin {
                    cell.padding
                } else {
                    cell.effective_padding(&table.padding)
                };
                let pad_top = hwpunit_to_px(eff_pad.top as i32, self.dpi);
                let pad_bottom = hwpunit_to_px(eff_pad.bottom as i32, self.dpi);
                // [Task #671] 좌우 패딩 — 셀 content box 의 inner_width 계산용
                let pad_left = hwpunit_to_px(eff_pad.left as i32, self.dpi);
                let pad_right = hwpunit_to_px(eff_pad.right as i32, self.dpi);
                let cell_w_px = measured_cell_width_px(cell_index, cell);
                // [#2279 axis B 보류] 측정 shrink 폭은 80168 r7(한글 8줄) 회귀로 보류
                // — table_layout::cell_units_uncached 의 [#2279 axis B 보류] 참조.
                let cell_inner_width = crate::renderer::composer::cell_inner_text_width(
                    cell_w_px, pad_left, pad_right, self.dpi,
                );
                // 저장한 행의 합이 맞더라도 현재 칸 너비에서 글줄이 실제로 늘어나면
                // 새 높이를 확보한다. 병합 표의 한 행짜리 칸도 같은 표의 높이를 정한다.
                let check_stored_lines = merged_text
                    || (self.hwpx_stored_layout && undersized_plain_stored_cell(table, cell));

                // 셀 내 문단들의 실제 높이 합산
                let mut frame_paragraphs = None;
                let mut stored_ladder_discarded = false;
                let mut recomposed_stale_cell = false;
                let mut para_flow_heights = Vec::new();
                let square_floor_cell =
                    crate::renderer::float_placement::cell_has_square_text_obstacle_host(
                        &cell.paragraphs,
                        self.dpi,
                    );
                let mut square_floor_comps = Vec::new();
                let text_height: f64 = if cell.text_direction != 0 {
                    crate::renderer::composer::vertical_cell_text_height(
                        &cell.paragraphs,
                        styles,
                        self.dpi,
                    )
                } else {
                    // 가로쓰기: spacing + line_height + line_spacing 합산
                    let cell_para_count = cell.paragraphs.len();
                    cell.paragraphs
                        .iter()
                        .enumerate()
                        .map(|(pidx, p)| -> Result<_,S::Error> {

                            let mut comp = crate::renderer::composer::compose_paragraph_in_context_with_storage(p, styles, storage)?;
                            let changed_advances = independent_rows
                                && p.line_segs.len() > 1
                                && !crate::renderer::para_has_no_stored_line_segs(p)
                                && super::composer::stored_advances_changed(&comp, styles, storage)?;
                            // [Task #671] line_segs 비어 있는 셀 paragraph 의 단일 ComposedLine
                            // 압축 결과를 셀 가용 너비에 맞춰 다중 ComposedLine 으로 재분할.
                            // 측정/렌더링 일관성 (layout 의 같은 프레임 호출과 동일).
                            crate::renderer::composer::recompose_cell_lines_with_nested_tables_with_storage(
                                &mut comp,
                                p,
                                cell_inner_width,
                                styles,
                                self.dpi,
                                self.stored_geometry_policy,
                                self.is_native_hwp5,
                                &self.single_line_overflow_cache,
                                cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                                |nested| -> Result<_,S::Error> {

                                    let stretch = self.render_normalization.nested_table_width_scale(nested);
                                    let measured = self.measure_table_impl_with_storage(nested, 0, 0, styles, depth + 1, stretch, storage)?;
    Ok(measured.total_height - measured.caption_height)
}, storage)?;
                            if square_floor_cell {
                                square_floor_comps.push(comp.clone());
                            }
                            // 새 프레임으로 바꾸기 전에 원본과 비교한다.
                            let stale_partition_expanded = check_stored_lines
                                && !p.line_segs.is_empty()
                                && comp.lines.len() > p.line_segs.len();
                            if stale_partition_expanded {
                                recomposed_stale_cell = true;
                                stored_ladder_discarded = true;
                                expanded_stored_cell = true;
                            }
                            if (changed_advances && p.line_segs.len() != comp.lines.len())
                                || stale_partition_expanded {
                                if recomposed_rows.is_empty() {
                                    recomposed_rows = storage.filled(row_count, false)?;
                                }
                                recomposed_rows[r] = true;
                            }
                            let frame_paragraph = comp.paragraph_with_frame_geometry_with_storage(p, storage)?;
                            if let std::borrow::Cow::Owned(ref paragraph) = frame_paragraph {
                                if frame_paragraphs.is_none(){frame_paragraphs=Some(crate::storage::try_clone(&cell.paragraphs,storage)?);}
 frame_paragraphs.as_mut().unwrap()[pidx]=storage.clone_paragraph(paragraph)?;
                            }
                            let p = frame_paragraph.as_ref();
                            // 프레임이 저장 줄을 버리고 다시 끊었는데 새 줄 좌표를 발행하지 않았으면
                            // 저장 사다리는 그리는 줄이 아니다. 아래 저장 extent 증인에 쓰지 않는다.
                            if !p.line_segs.is_empty() && comp.lines.len() != p.line_segs.len() {
                                stored_ladder_discarded = true;
                            }
                            let reflow_nested_height = if cell.paragraphs.iter().all(
                                crate::renderer::para_has_no_stored_line_segs,
                            ) && crate::renderer::float_placement::reflow_block_table_host_occupied_height(p, 0.0, 0.0).is_some() {
                                unabsorbed_height(cell_index, pidx, std::slice::from_ref(p))?
                            } else { 0.0 };
                            let para_style = styles.para_styles.get(p.para_shape_id as usize);
                            let is_last_para = pidx + 1 == cell_para_count;
                            let spacing_before = crate::renderer::cell_paragraph_spacing::occupied_cell_before(
                                table, cell, p, pidx, styles, self.dpi,
                            );
                            let spacing_after = if !is_last_para {
                                para_style.map(|s| s.spacing_after).unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let stored_square_picture_anchor = p.text.trim().is_empty()
                                && p.controls.len() == 1
                                && stored_square_picture_has_adjacent_text(cell, pidx, 0);
                            if stored_square_picture_anchor {
                                let row_advance = if self.is_native_hwp5
                                    && !table.common.treat_as_char
                                    && matches!(table.layout_page_break(), TablePageBreak::RowBreak)
                                {
                                    stored_square_picture_empty_anchor_advance(cell, pidx, styles, self.dpi)
                                        .map_or(0.0, |step| hwpunit_to_px(step, self.dpi))
                                } else {
                                    0.0
                                };
                                return Ok(spacing_before + row_advance + spacing_after);
                            }
                            if let Some(height) = self.unstored_picture_advance_px(cell, pidx, styles) {
                                return Ok(height);
                            }
                            if let Some(extent) = object_only_tac_picture_line_extent_px(p, self.dpi)
                            {
                                return Ok(spacing_before + extent + spacing_after);
                            }
                            // [#10142] 합성 줄조차 없는 TAC 표만 담은 앵커 문단은 composer 가 개체 문자로
                            // 줄 하나를 발행해도 그 줄은 표 자체다. 이런 문단의 표는 중첩 표 가산
                            // (`unabsorbed_nested_tables_height`)이 줄 높이 0 기준으로 전량 더하므로
                            // 글꼴 줄을 따로 세면 표마다 줄 하나가 두 번 쌓인다. 줄이 없는 앵커
                            // 문단(#2169)과 같이 다룬다. 재조판 프레임이 합성 줄을 발행한 문단은
                            // 그 줄이 표를 담고 가산은 성장분만 더하므로(#7419) 이 규칙 밖이다.
                            let tac_table_anchor_line = p.line_segs.is_empty()
                                && reflowed_tac_table_host_trailing_spacing_px(p, styles, self.dpi).is_some();
    Ok(if comp.lines.is_empty() || tac_table_anchor_line {
                                // [#2169] NO_LS 순수 빈 문단 = em 줄박스 (한글 공식).
                                let h = if crate::renderer::para_has_no_stored_line_segs(p)
                                    && p.controls.is_empty()
                                {
                                    let fs = p
                                        .char_shapes
                                        .first()
                                        .and_then(|cs| {
                                            styles.char_styles.get(cs.char_shape_id as usize)
                                        })
                                        .map(|cs| cs.font_size)
                                        .unwrap_or(0.0);
                                    if fs <= 0.0 {
                                        hwpunit_to_px(400, self.dpi)
                                    } else if is_last_para {
                                        fs
                                    } else {
                                        match para_style {
                                            Some(ps) => crate::renderer::corrected_line_height(
                                                hwpunit_to_px(400, self.dpi),
                                                fs,
                                                ps.line_spacing_type,
                                                ps.line_spacing,
                                            ),
                                            None => fs,
                                        }
                                    }
                                } else if crate::renderer::para_has_no_stored_line_segs(p)
                                    && hosts_only_tables(p)
                                {
                                    // [#2169] TAC 중첩 표 anchor 빈 문단 몫 = 0
                                    // (anchor 사다리: row = nested+pad 정확).
                                    // 중첩 몫은 cell_controls_height 가산이 전담.
                                    // [#7418] 단 칸의 마지막 문단이 아니면 그 줄 뒤
                                    // 줄간격은 남는다(`no_ls_tac_table_host_trailing_spacing_px`).
                                    if is_last_para {
                                        0.0
                                    } else {
                                        no_ls_tac_table_host_trailing_spacing_px(
                                            p, styles, self.dpi,
                                        )
                                        .unwrap_or(0.0)
                                    }
                                } else if crate::renderer::para_has_no_stored_line_segs(p)
                                    && p.controls
                                        .iter()
                                        .any(|c| matches!(c, Control::Table(_)))
                                {
                                    // [#2195] 표+타 컨트롤(누름틀 필드 등) 동반 anchor 빈
                                    // 문단은 자체 줄박스 계상 - 86712 근거설명 괘선 회계:
                                    // 호스트(15pt ls120) = 24px 가 자연 행높이 성분.
                                    let fs = p
                                        .char_shapes
                                        .first()
                                        .and_then(|cs| {
                                            styles.char_styles.get(cs.char_shape_id as usize)
                                        })
                                        .map(|cs| cs.font_size)
                                        .unwrap_or(0.0);
                                    if fs <= 0.0 {
                                        hwpunit_to_px(400, self.dpi)
                                    } else {
                                        match para_style {
                                            Some(ps) => crate::renderer::corrected_line_height(
                                                hwpunit_to_px(400, self.dpi),
                                                fs,
                                                ps.line_spacing_type,
                                                ps.line_spacing,
                                            ),
                                            None => fs,
                                        }
                                    }
                                } else if let Some(tac_h) =
                                    crate::renderer::tac_object_stack_cell_para_height_px_with_storage(
                                        p,
                                        self.dpi,
                                        Some(cell_inner_width),
                                        styles,
                                        para_style,
                                        is_last_para,
                                        storage,
                                    )?
                                {
                                    tac_h
                                } else {
                                    hwpunit_to_px(400, self.dpi)
                                };
                                spacing_before + if reflow_nested_height > 0.0 {
                                    crate::renderer::float_placement::reflow_block_table_host_flow_height(
                                        p, styles, self.dpi, h, reflow_nested_height,
                                    ).unwrap_or(h) - reflow_nested_height
                                } else { h } + spacing_after
                            } else {
                                let cell_ls_val =
                                    para_style.map(|s| s.line_spacing).unwrap_or(160.0);
                                let cell_ls_type = para_style
                                    .map(|s| s.line_spacing_type)
                                    .unwrap_or(crate::model::style::LineSpacingType::Percent);
                                // [Issue #1842] 저장 LINE_SEG 부재 셀 문단은 composer 가
                                // placeholder(line_height=400) 로 합성 → corrected 가
                                // max_fs*ls% 로 팽창(단행 박스에 줄간격 오적용). 한글은 폰트
                                // em 으로 렌더 → synthetic 시 em(max_fs). hwp3 synthetic 선례 확장.
                                let synthetic_line = p.line_segs.is_empty()
                                    && !p.text.is_empty()
                                    && matches!(table.layout_page_break(), TablePageBreak::CellBreak);
                                let line_count = comp.lines.len();
                                // [#2070 stage10] 저장 LINE_SEG vpos 리셋 줄(원저작
                                // 분할 흔적)도 전량 계상 — 한글 원본 오라클(개정안{{0}}
                                // 마크 워크 28줄 = stored 재현, row 918.5px = 콘텐츠 +
                                // 조각별 패딩)이 재현을 확증. stage4의 리셋 줄 제외는
                                // 픽스처(intent 절반 버그로 재계산) 산물에 맞춘 오판.
                                let lines_total: f64 = comp
                                    .lines
                                    .iter()
                                    .enumerate()
                                    .map(|(i, line)| {
                                        if skip_same_vertpos_composed_fragment(
                                            &p.line_segs,
                                            line_count,
                                            i,
                                        ) {
                                            return 0.0;
                                        }
                                        let guide_height = if !self.session_edited && !self.is_hwp3_variant {
                                            crate::renderer::stored_picture_guide_line_height_px(p, &comp, i, self.dpi)
                                        } else {
                                            None
                                        };
                                        let raw_lh = guide_height.unwrap_or_else(|| hwpunit_to_px(line.line_height, self.dpi));
                                        let max_fs = line
                                            .runs
                                            .iter()
                                            .map(|r| {
                                                styles
                                                    .char_styles
                                                    .get(r.char_style_id as usize)
                                                    .map(|cs| cs.font_size)
                                                    .unwrap_or(0.0)
                                            })
                                            .fold(0.0f64, f64::max);
                                        let is_cell_last_line = is_last_para
                                            && is_last_visual_line_for_cell_height(
                                                &p.line_segs,
                                                line_count,
                                                i,
                                            );
                                        // [#2169] NO_LS 순수 빈 문단 — 문단 char shape fs
                                        // 폴백 (한글은 완전한 em 줄박스로 취급).
                                        let max_fs = if max_fs <= 0.0
                                            && crate::renderer::para_has_no_stored_line_segs(p)
                                            && p.controls.is_empty()
                                        {
                                            p.char_shapes
                                                .first()
                                                .and_then(|cs| {
                                                    styles
                                                        .char_styles
                                                        .get(cs.char_shape_id as usize)
                                                })
                                                .map(|cs| cs.font_size)
                                                .unwrap_or(0.0)
                                        } else {
                                            max_fs
                                        };
                                        // [#2112] 실저장 LINE_SEG(비합성, tag 0x80000000
                                        // 미설정) 보유 문단은 저장 줄높이 신뢰 — 한글은
                                        // 압축 줄높이(lh<글자크기)를 저장값대로 렌더한다.
                                        // table_layout.rs 컷 측정과 동일 원칙
                                        // (39607 +335px 팽창 소거).
                                        let h = if p
                                            .line_segs
                                            .iter()
                                            .any(|ls| ls.tag & 0x8000_0000 == 0)
                                        {
                                            raw_lh
                                        } else {
                                            crate::renderer::corrected_line_height_for_variant_synthetic(
                                                raw_lh,
                                                max_fs,
                                                cell_ls_type,
                                                cell_ls_val,
                                                // [#2070] NO_LS 단일 문단·단일 줄 셀
                                                // = em (fixed_ladder: 1줄 셀 줄간격 무시).
                                                synthetic_line
                                                    || (crate::renderer::para_has_no_stored_line_segs(p)
                                                        && is_cell_last_line),
                                            )
                                        };
                                        // 마지막 가시 줄 뒤에는 다음 줄이 없으므로 줄간격을
                                        // 붙이지 않는다. 명시적 공백 문단의 빈 줄 점유는 유지한다.
                                        if is_cell_last_line {
                                            h
                                        } else {
                                            h + hwpunit_to_px(line.line_spacing, self.dpi)
                                        }
                                    })
                                    .enumerate()
                                    // [#6299] 앞 줄의 가로 조각은 높이를 다시 더하지 않는다.
                                    .filter(|(i, _)| !stored_seg_is_row_fragment(p, *i))
                                    .map(|(_, h)| h)
                                    .sum();
                                // 상세 측정은 저장 줄·HWP3 원점이 있으면 재조판하지 않는다.
                                // 프레임 사본이나 좌우 여백이 바뀌어도 그 단계에서 다시 잰다.
                                // 요청별 예산이 있으면 상세 측정의 문단 합성 비용도 계상한다.
                                if S::UNBOUNDED
                                    && cell_para_count == 1
                                    && line_count == 1
                                    && p.controls.is_empty()
                                    && frame_paragraphs.is_none()
                                    && !self.stored_geometry_policy.preserve_hwp3_origins
                                    && crate::renderer::para_has_no_stored_line_segs(p)
                                    && (!cell.apply_inner_margin || {
                                        let detail = cell.effective_padding(&table.padding);
                                        detail.left == eff_pad.left && detail.right == eff_pad.right
                                    })
                                {
                                    if single_line_cut_heights.is_empty() {
                                        single_line_cut_heights =
                                            storage.filled(table.cells.len(), None)?;
                                    }
                                    single_line_cut_heights[cell_index] =
                                        Some(lines_total + spacing_before + spacing_after);
                                }
                                spacing_before + if reflow_nested_height > 0.0 {
                                    crate::renderer::float_placement::reflow_block_table_host_flow_height(
                                        p, styles, self.dpi, lines_total, reflow_nested_height,
                                    ).unwrap_or(lines_total) - reflow_nested_height
                                } else { lines_total } + spacing_after
                            })
}) .try_fold(0.0_f64, |sum,value| -> Result<f64,S::Error>{
                        let value = value?;
                        storage.push(&mut para_flow_heights, value)?;
                        Ok(sum + value)
                    })
.map(|plain| if square_floor_cell {
                        self.square_floor_text_height(&cell.paragraphs, &square_floor_comps, &para_flow_heights, styles)
                    } else { plain })?
                };
                // 뒤의 저장 extent·프레임 판정도 실제 구성한 줄 좌표를 소비한다.
                let frame_cell = frame_paragraphs
                    .map(|paragraphs| -> Result<_, S::Error> {
                        let mut projected = storage.clone_cell(cell)?;
                        projected.paragraphs = paragraphs;
                        Ok(projected)
                    })
                    .transpose()?;
                if let Some(frame_cell) = frame_cell {
                    storage.reserve_map(&mut current_cell_frames, 1)?;
                    current_cell_frames.insert(cell_index, frame_cell);
                }
                let cell = current_cell_frames.get(&cell_index).unwrap_or(cell);
                let text_height = (self.is_native_hwp5 || self.hwpx_stored_layout)
                    .then(|| self.section_column_spacing_hu.get())
                    .flatten()
                    .and_then(|spacing| {
                        crate::renderer::float_placement::stored_single_column_cell_flow(
                            &cell.paragraphs,
                            spacing,
                        )
                    })
                    .map_or(text_height, |flow| {
                        hwpunit_to_px(flow.content_end_hu, self.dpi)
                    });
                // 중첩 표가 있는 셀: LINE_SEG.line_height에 중첩 표 높이가 미포함.
                // vpos 점프에만 반영되므로, 마지막 seg의 (vpos + lh)로 전체 높이를 계산.
                let has_nested_table_in_cell = cell
                    .paragraphs
                    .iter()
                    .any(|p| p.controls.iter().any(|c| matches!(c, Control::Table(_))));
                let cell_all_no_ls = cell
                    .paragraphs
                    .iter()
                    .all(crate::renderer::para_has_no_stored_line_segs);
                // 저장 vpos 사다리가 붕괴한 셀(둘째 이후 문단이 전부 vpos=0)은 아래
                // max 합성이 성립하지 않는다 — para_top 이 전부 0 이 되어 텍스트와
                // 중첩 표가 서로를 가린다. NO_LS 와 같은 additive 경로로 보낸다.
                // (실측: 문단 29개·중첩표 5개 호스트 셀에서 last_seg_end 26105 HU 대
                // 줄높이 누적합 81090 HU, 선언 141785 HU → 조각이 짧아져 잔여 중첩
                // 행이 렌더에서 탈락)
                let ladder_intact = crate::renderer::cell_vpos_ladder_is_intact(&cell.paragraphs);
                // [#5884] 압축-단조 사다리(제3형): 기계 저장 HWPX 는 셀 사다리를
                // 단조로 두되 중첩 표 높이를 흡수하지 않는다(3090867 외곽 셀:
                // last_seg_end 185px vs 텍스트+중첩 실측 ~1,060px). intact(단조)
                // 검사만으로는 아래 max-합성 경로로 가서 셀이 구조적으로 과소
                // 측정되고 쪽 넘김 판정이 뒤집힌다(1쪽 vs 한글 2쪽, 96자·그림
                // 2개 clip 소실). additive 증거가 저장 끝의 1.8배를 넘으면
                // additive 로 보낸다 — 물리 사다리 셀은 host lh 가 표를 흡수해
                // `unabsorbed_nested_tables_height` 가 그 표를 건너뛰므로
                // additive ≈ last_seg_end 라 걸리지 않고(이중 계상 차단은 그
                // 흡수 검사 몫), 절대배치 반례(#4533 기장군 계열)는 native
                // HWP5 라 게이트 밖이다. 3090867 실측: last_end 896.0 vs
                // additive 1,108.4(=text 595.3+nested 513.1) — 1.24×.
                let stored_block_flow = if has_nested_table_in_cell {
                    self.cell_stored_block_flow_with_storage(cell, styles, depth, storage)?
                } else {
                    None
                };
                // [#8506] 저장 호스트 줄이 표 위에서 끝나고 표가 문단 오프셋 아래에 놓이는
                // 프레임이 증명되면 "줄이 표를 흡수하지 않았다"는 압축 가정이 아니라 그
                // 프레임(앵커 + 오프셋 + 바깥 여백 + 본체)이 내용 끝이다. 가산 경로로 보내면
                // 오프셋이 빠진다(결재 표지: 가산 198.6px ↔ 프레임 240.3px, 한/글 표 상자
                // 높이가 이 프레임으로 자란 행을 증명한다).
                let stored_host_frame_cell = has_nested_table_in_cell
                    && !self.session_edited
                    && (self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.render_normalization.table_text_reflowed(table)
                    && cell.paragraphs.iter().any(|p| {
                        p.controls.iter().enumerate().any(|(index, control)| {
                            matches!(control, Control::Table(nested)
                                if !self.render_normalization.table_text_reflowed(nested)
                                    && crate::renderer::float_placement::stored_nested_host_frame(
                                        p, nested, index, 0.0, 0.0, self.dpi,
                                    )
                                    .is_some())
                        })
                    });
                let compressed_monotonic_ladder = has_nested_table_in_cell
                    && stored_block_flow.is_none()
                    && !stored_host_frame_cell
                    && !self.is_native_hwp5
                    && !cell_all_no_ls
                    && ladder_intact
                    && {
                        let last_end_px = cell
                            .paragraphs
                            .iter()
                            .flat_map(|p| p.line_segs.last())
                            .map(|s| {
                                hwpunit_to_px(
                                    s.vertical_pos.saturating_add(s.line_height),
                                    self.dpi,
                                )
                            })
                            .fold(0.0f64, f64::max);
                        last_end_px > 0.0
                            && text_height + unabsorbed_height(cell_index, 0, &cell.paragraphs)?
                                > last_end_px * 1.15
                    };
                let stored_picture_flow = (!self.session_edited
                    && (self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.render_normalization.cell_frame_reflowed(table, cell))
                .then(|| {
                    crate::renderer::float_placement::stored_partitioned_picture_cell_flow(
                        cell, table,
                    )
                })
                .flatten();
                let source_nested_frames = (self.is_native_hwp5 || self.hwpx_stored_layout)
                    .then(|| {
                        cell.paragraphs
                            .first()?
                            .controls
                            .iter()
                            .find_map(|control| {
                                let Control::Table(child) = control else {
                                    return None;
                                };
                                if self.render_normalization.cell_frame_reflowed(table, cell)
                                    || self.render_normalization.table_text_reflowed(child)
                                {
                                    return None;
                                }
                                crate::renderer::float_placement::stored_nested_row_frames(
                                    table, cell, child,
                                )
                            })
                    })
                    .flatten();
                let source_picture_end =
                    ((self.is_native_hwp5 || self.hwpx_stored_layout || self.hwp5_origin_hwpx)
                        && !self.session_edited
                        && !self.render_normalization.cell_frame_reflowed(table, cell))
                    .then(|| {
                        crate::renderer::float_placement::stored_picture_cell_content_end_hu(
                            cell, styles, self.dpi,
                        )
                    })
                    .flatten();
                let content_height = if let Some(flow) = stored_picture_flow {
                    hwpunit_to_px(flow.content_height_hu(), self.dpi)
                } else if let Some(end) = source_picture_end {
                    hwpunit_to_px(end, self.dpi)
                } else if let Some(plan) = source_nested_frames {
                    // 두 viewport의 여백과 마지막 빈 줄까지 원본 상자가 소유한다.
                    // 아래 행 조합이 부모 안 여백을 한 번 더하므로 그 몫만 분리한다.
                    let padding = cell.effective_padding(&table.padding);
                    hwpunit_to_px(
                        plan.parent_row_height_hu
                            - i32::from(padding.top)
                            - i32::from(padding.bottom),
                        self.dpi,
                    )
                } else if let Some(flow) = stored_block_flow {
                    // A block and its saved anchor line share an origin. The
                    // same plan places both the table and its following lines;
                    // additive fallback must not prepend the anchor line again.
                    flow.bottom
                } else if has_nested_table_in_cell
                    && (cell_all_no_ls || !ladder_intact || compressed_monotonic_ladder)
                {
                    // [#2148 실험] NO_LS 셀은 vpos 사다리가 없어 nested_bottom 의
                    // para_top(첫 lineseg vpos)=0 → 위 텍스트 문단이 소거된다
                    // (80168 pi=271 r6: 텍스트 2줄 + 중첩 99.7 → max 로 99.7 과소,
                    // 한글 160.2 는 합산 흐름). 텍스트 합 + 중첩 표 합(선언 max +
                    // outMargin — 이 additive 경로 한정, 한글 검산 160.1)으로 가산.
                    let nested_sum = unabsorbed_height(cell_index, 0, &cell.paragraphs)?;
                    // [#7872] 줄이 흡수한 표라도 자란 칸 내용의 초과분은 페인트가 그린다.
                    let outgrown = self.outgrown_absorbed_nested_tables_height_with_storage(
                        &cell.paragraphs,
                        styles,
                        depth,
                        storage,
                    )?;
                    let flow_end = if !self.session_edited
                        && (self.is_native_hwp5 || self.hwpx_stored_layout)
                        && !self.render_normalization.cell_frame_reflowed(table, cell)
                        && table_wrapper::unstored_tac_wrapper_shares_anchor_line(table, cell)
                    {
                        text_height.max(nested_sum + outgrown)
                    } else {
                        // 합산 경로는 저장 사다리를 증인으로 쓰지 않으므로 줄에 실리지 않는 비인라인
                        // 개체도 중첩 표가 없는 칸의 합산(아래 `additive`)처럼 더한다 — 1191000 307쪽:
                        // 되감긴 칸의 첫 조각 자리차지 그림(375px)이 빠져 행이 선언 601.7px 로 눌리고
                        // 둘째 조각(환산기준표·평가)이 그려지지 않았다.
                        let non_inline_h = self.measure_non_inline_controls_height_with_storage(
                            cell,
                            &table.padding,
                            storage,
                        )?;
                        let shared_host_lines: f64 = cell
                            .paragraphs
                            .iter()
                            .map(|pp| {
                                crate::renderer::float_placement::text_host_topbottom_picture_overlap_px(
                                    pp, self.dpi,
                                )
                            })
                            .sum();
                        text_height
                            + nested_sum
                            + outgrown
                            + (non_inline_h - shared_host_lines).max(0.0)
                    };
                    let overlay_end = self.detached_nested_table_reach_with_storage(
                        cell,
                        &para_flow_heights,
                        styles,
                        depth,
                        storage,
                    )?;
                    // 표 위의 빈 글줄과 오프셋은 같은 원점에서 시작한다.
                    // 합산한 표 높이에는 이미 위·아래 바깥여백이 들어 있다.
                    let flow_end = if cell_all_no_ls && nested_sum > 0.0 {
                        flow_end.max(nested_sum + self.unstored_cell_table_lead(&cell.paragraphs))
                    } else {
                        flow_end
                    };
                    flow_end.max(overlay_end)
                } else if has_nested_table_in_cell {
                    // 마지막 문단의 마지막 LINE_SEG의 vpos + line_height
                    let last_seg_end: i32 = cell
                        .paragraphs
                        .iter()
                        .flat_map(|p| p.line_segs.last())
                        .map(|s| s.vertical_pos.saturating_add(s.line_height))
                        .max()
                        .unwrap_or(0);
                    let nested_bottom = self.cell_nested_controls_bottom_with_storage(
                        table, cell, styles, depth, cell_w_px, storage,
                    )?;
                    let stored_end = hwpunit_to_px(last_seg_end, self.dpi);
                    let wrap_bottom = self.cell_wrap_objects_bottom_height(
                        &cell.paragraphs,
                        styles,
                        Some(&para_flow_heights),
                    );
                    // 글자처럼 취급 표의 칸에서 저장 사다리가 칸 선언 높이 안에 담기면 배치는
                    // 문단을 저장 vpos 에 놓는다(table_layout `nested_stored_overflow_rescue` →
                    // `trust_stored_cell_flow`). 재조판 줄 합으로 칸을 키우면 배치가 쓰지 않는
                    // 높이가 행에 들어가고, 표 전체 높이는 그대로라 다른 행이 그만큼 줄어든다.
                    let stored_flow_fits_declared_cell = table.common.treat_as_char
                        && self.is_native_hwp5
                        && !self.session_edited
                        && !self.render_normalization.cell_frame_reflowed(table, cell)
                        && ladder_intact
                        && last_seg_end > 0
                        && cell.height < 0x8000_0000
                        && i64::from(last_seg_end)
                            + i64::from(eff_pad.top)
                            + i64::from(eff_pad.bottom)
                            <= i64::from(cell.height)
                        && nested_bottom <= stored_end + 0.5
                        && wrap_bottom <= stored_end + 0.5;
                    if stored_flow_fits_declared_cell {
                        stored_end
                    } else {
                        stored_end
                            .max(text_height)
                            .max(nested_bottom)
                            .max(wrap_bottom)
                    }
                } else {
                    // 단, 비-인라인 이미지/도형은 LINE_SEG에 미포함이므로 별도 합산
                    let ordinary_non_inline_h = self
                        .measure_non_inline_controls_height_with_storage(
                            cell,
                            &table.padding,
                            storage,
                        )?;
                    // HWP5 RowBreak TAC 표의 빈 셀에 TopAndBottom flow 그림이 둘 이상
                    // 저장되면, 한컴은 같은 문단 안에서도 각 그림이 요구한 줄을
                    // 순서대로 보존한다. 가로 band만으로 `max`를 고르면 중간 행이
                    // 줄어들고 마지막 행에 여유가 몰린다 (#7333 p37/p38 아이콘 표).
                    // 일반 표·텍스트 셀·나란히 놓인 단일 그림은 기존 max 규칙을
                    // 유지한다.
                    //
                    // 저장 줄이 없는 칸에는 한컴이 보존한 줄 순서가 없다. 웹한글기안기는 그런
                    // 칸의 그림 둘 이상을 가로 겹침대로 놓는다 — 가로로 나란한 그림은 한 띠,
                    // 겹치는 그림만 세로로 쌓인다(위 `ordinary_non_inline_h` 의 띠 규칙). 그리고
                    // 빈 앵커 줄은 그 띠 **아래**에 한 줄을 차지한다(그림이 하나뿐인 칸은 줄을
                    // 그림 자리로 흡수한다). 그림 띠 하나 + 앵커 줄 + 안 여백이 행 높이다.
                    let unstored_multi_flow_picture_cell =
                        crate::renderer::float_placement::unstored_multi_flow_picture_cell(
                            table, cell,
                        );
                    let stacked_stored_picture_h = if table.common.treat_as_char
                        && matches!(table.layout_page_break(), TablePageBreak::RowBreak)
                        && cell.paragraphs.len() == 1
                        && cell.paragraphs[0].text.trim().is_empty()
                        && !unstored_multi_flow_picture_cell
                        && !Self::pictures_sit_side_by_side(
                            &cell.paragraphs[0],
                            i64::from(crate::renderer::px_to_hwpunit(cell_inner_width, self.dpi)),
                        ) {
                        let picture_heights: Vec<f64> =
                            storage.collect(cell.paragraphs[0].controls.iter().filter_map(
                                |control| match control {
                                    Control::Picture(picture)
                                        if !picture.common.treat_as_char
                                            && picture.common.flow_with_text
                                            && matches!(
                                                picture.common.text_wrap,
                                                TextWrap::TopAndBottom
                                            )
                                            && matches!(
                                                picture.common.vert_rel_to,
                                                VertRelTo::Para
                                            ) =>
                                    {
                                        Some(self.non_inline_control_flow_height(&picture.common))
                                    }
                                    _ => None,
                                },
                            ))?;
                        if picture_heights.len() >= 2 {
                            picture_heights.into_iter().sum()
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };
                    let non_inline_h = ordinary_non_inline_h.max(stacked_stored_picture_h);
                    let wrap_bottom = self.cell_wrap_objects_bottom_height(
                        &cell.paragraphs,
                        styles,
                        Some(&para_flow_heights),
                    );
                    // [Task #2226] 저장 LINE_SEG 흐름 extent 가 additive 합보다 작으면
                    // 저장 지오메트리 신뢰 — TopAndBottom flow 그림의 배치는 저장 vpos
                    // 사다리(줄이 그림 아래로 밀림)에 이미 반영되어 있어, 별도 합산은
                    // 이중 계상이다 (주보 p2 로고 표 셀: 그림 2개 합산 112.8px vs 저장
                    // extent 65.9px → 행 1.9× 팽창, 2행 텍스트 페이지 밖 소실).
                    // layout trust_stored_cell_flow 와 동일 원리·가드 (#2211 계보).
                    let stored_extent = if !stored_ladder_discarded
                        && !cell.paragraphs.is_empty()
                        && cell
                            .paragraphs
                            .iter()
                            .all(|pp| !crate::renderer::para_has_no_stored_line_segs(pp))
                    {
                        cell.paragraphs
                            .iter()
                            .flat_map(|pp| pp.line_segs.iter())
                            .filter(|seg| seg.vertical_pos >= 0 && seg.line_height > 0)
                            .map(|seg| {
                                hwpunit_to_px(
                                    seg.vertical_pos.saturating_add(seg.line_height),
                                    self.dpi,
                                )
                            })
                            .fold(0.0f64, f64::max)
                    } else {
                        0.0
                    };
                    // [#6660] 글자가 하나도 없는 문단의 줄은 그 개체를 담는 자리이지
                    // 개체 아래에 따로 놓이는 글줄이 아니다. `text_height` 에 그 줄을
                    // 넣고 `non_inline_h` 에 개체를 또 넣으면 같은 자리를 두 번 센다 —
                    // exam_science 4쪽 r=4: `13.3 + 57.6 = 70.9` 로 재어 행이 65.9px,
                    // 한/글은 61.0px(그림 57.6 + 여백 1.88×2).
                    //
                    // 바로 아래 `ladder_line_covers_object` 증인이 같은 것을 잡으려
                    // 하지만 `줄 높이 >= 개체 높이` 를 요구해(13.3 < 56.3) 여기서는
                    // 불발한다. 가르는 것은 줄 크기가 아니라 그 문단에 **글자가 있는가** 다.
                    //
                    // 개체가 선언 칸을 넘으면 기존 확장 경로에서 앵커 줄을 흡수한다.
                    // 칸 안에 들어가면 위에서 확정한 해당 셀의 저장 소유를 사용한다.
                    // #6312의 오른쪽 글자처럼 그림이 행을 키우는 사실은 왼쪽 로고의
                    // 빈 앵커 줄을 별도 내용으로 더할 근거가 아니다.
                    //
                    // 칸의 마지막 문단에만 적용한다. 뒤에 문단이 더 있으면 그 줄은
                    // 뒤 내용을 개체 아래로 밀어 내리는 몫을 한다. 앞에 제목 문단이
                    // 있어도 마지막 빈 문단의 줄은 개체 자리다 — 한/글은 제목 줄 +
                    // 자리차지 그림 칸을 제목 줄 + 그림 높이로 저장·렌더한다(빈 줄 없음).
                    let declared_cell_h = if cell.height < 0x8000_0000 {
                        hwpunit_to_px(cell.height as i32, self.dpi)
                    } else {
                        // A negative saved size is not a containing cell frame.
                        // Treat it as an absent lower bound, as row sizing does,
                        // so the empty object anchor does not become a second
                        // content line solely because of an invalid declaration.
                        0.0
                    };
                    let empty_para_line_height: f64 = cell
                        .paragraphs
                        .iter()
                        .enumerate()
                        .filter(|(pi, _)| {
                            pi + 1 == cell.paragraphs.len()
                                && !unstored_multi_flow_picture_cell
                                && (non_inline_h > declared_cell_h
                                    || (declared_cell_h.is_finite()
                                        && cell_declared_row_covers_stored_content[cell_index]))
                        })
                        .filter(|(_, pp)| {
                            pp.text.trim().is_empty() && pp.controls.iter().any(|c| {
                                matches!(c, Control::Picture(pic) if !pic.common.treat_as_char)
                                    || matches!(c, Control::Shape(sh) if !sh.common().treat_as_char)
                            })
                        })
                        // 그림 띠 아래로 밀린 줄이 글자처럼 취급 그림을 담으면 빈 앵커 줄이 아니다.
                        .filter(|(pi, pp)| {
                            !pp.controls.iter().any(|c| {
                                matches!(c, Control::Picture(pic) if pic.common.treat_as_char)
                            }) || crate::renderer::float_placement::first_line_below_own_picture_band(
                                cell, *pi,
                            )
                            .is_none()
                        })
                        .map(|(pi, pp)| {
                            let para_relative_object = pp.controls.iter().any(|c| match c {
                                Control::Picture(pic) => {
                                    !pic.common.treat_as_char
                                        && matches!(
                                            pic.common.vert_rel_to,
                                            crate::model::shape::VertRelTo::Para
                                        )
                                }
                                Control::Shape(sh) => {
                                    !sh.common().treat_as_char
                                        && matches!(
                                            sh.common().vert_rel_to,
                                            crate::model::shape::VertRelTo::Para
                                        )
                                }
                                _ => false,
                            });
                            // 저장 줄이 없는 문단은 위 `text_height` 가 합성한 자리 줄을
                            // 실었다. 같은 줄이므로 그때 실은 값을 그대로 뺀다(#7685) — 저장
                            // 줄만 빼면 자리 줄이 개체 아래에 남는다(issue7182 그림 칸 +5.3px).
                            // 그 줄은 글자 모양이 있으면 400HU 가 아니라 글자 크기(em)로
                            // 합성되므로 고정 400HU 를 빼면 차이가 개체 아래에 남는다
                            // (#8971: 10pt 빈 문단의 그림 칸이 13.3 − 5.3 = 8.0px 늘어남).
                            // 마지막 빈 문단의 몫만 뺀다. 칸 전체 `text_height`를 빼면
                            // 앞 제목 줄까지 없어져 낮은 선언의 사진 행이 그림보다 짧아진다.
                            // 문단 기준 개체는 저장 줄 유무와 관계없이 앞 간격 전 원점을
                            // 쓴다. 독립 Print의 200→0 HU 대조군도 그림·표 하단이 같다.
                            // 이 앞 간격까지 그림 자리에 흡수하며 앞 제목 문단은 보존한다.
                            if crate::renderer::para_has_no_stored_line_segs(pp) {
                                let before = if para_relative_object {
                                    0.0
                                } else {
                                    crate::renderer::cell_paragraph_spacing::paragraph_before(
                                        pp,
                                        pi,
                                        styles
                                            .para_styles
                                            .get(pp.para_shape_id as usize)
                                            .map_or(0.0, |s| s.spacing_before),
                                        self.dpi,
                                    )
                                    .occupied_before()
                                };
                                return (para_flow_heights[pi] - before).max(0.0);
                            }
                            // [#8427] 개체가 이 문단 기준(vert=문단)이면 한/글은 개체를 문단
                            // 앞 간격 **전** 원점에 놓는다(30396 18쪽: 문단 앞 간격 500HU 인
                            // 빈 셀 문단의 그림이 셀 내용 상단에 놓이고 행은 그림 흐름 높이만
                            // 차지). 그 간격도 개체 자리에 흡수되므로 줄과 함께 뺀다.
                            let absorbed_spacing_before = if para_relative_object {
                                styles
                                    .para_styles
                                    .get(pp.para_shape_id as usize)
                                    .map_or(0.0, |style| style.spacing_before.max(0.0))
                            } else {
                                0.0
                            };
                            absorbed_spacing_before
                                + pp.line_segs
                                    .iter()
                                    .map(|seg| hwpunit_to_px(seg.line_height.max(0), self.dpi))
                                    .sum::<f64>()
                        })
                        .sum();
                    // 띠 아래 앵커 줄은 400HU 자리 줄이 아니라 그 문단 글자 크기의 줄이다
                    // (웹한글기안기: 10pt 문단의 나란한 사진 칸 = 그림 띠 + 13.3px + 안 여백).
                    let anchor_text_height = if unstored_multi_flow_picture_cell {
                        crate::renderer::float_placement::unstored_anchor_line_px(
                            &cell.paragraphs[0],
                            styles,
                        )
                        .unwrap_or(text_height)
                    } else {
                        text_height
                    };
                    // 글줄 아래에서 시작하는 자리차지 그림은 그 줄 전진과 문단 원점을 공유한다.
                    let shared_host_lines: f64 = cell
                        .paragraphs
                        .iter()
                        .map(|pp| {
                            crate::renderer::float_placement::text_host_topbottom_picture_overlap_px(
                                pp, self.dpi,
                            )
                        })
                        .sum();
                    let additive = (anchor_text_height - empty_para_line_height).max(0.0)
                        + (non_inline_h - shared_host_lines).max(0.0);
                    // trust 는 "저장 ladder 가 개체 밀림을 이미 반영한" 셀에만 —
                    // 증거: 텍스트-빈 문단의 첫 seg vpos > 0 (줄이 개체 아래로 밀림).
                    // 반례 캘리브: KTX TOC(개체 없음 — additive 가 한컴 쪽),
                    // #1282 쪽영역제한 ON(텍스트 문단 vpos 0, 저장 h < 그림 —
                    // 한컴이 행을 그림만큼 키움).
                    let ladder_absorbed_objects = cell.paragraphs.iter().any(|pp| {
                        pp.text.trim().is_empty()
                            && pp.line_segs.first().is_some_and(|seg| seg.vertical_pos > 0)
                            && pp.controls.iter().any(|c| {
                                matches!(c, Control::Picture(pic) if !pic.common.treat_as_char)
                                    || matches!(c, Control::Shape(sh) if !sh.common().treat_as_char)
                            })
                    });
                    // [#6194] 같은 흡수를 **다음 문단의 vpos** 로 적어 둔 모양.
                    // 156494392 1쪽 머리 표 기관명 칸:
                    //   p0 [PIC h=2906HU, TopAndBottom]  lineseg vpos=0    vertsize=1200
                    //   p1 "국립농산물품질관리원"          lineseg vpos=2906 vertsize=1000
                    // 개체를 단 문단 **자신의** vpos 는 0 이라 위 증인에 안 걸린다. 밀림은
                    // 뒤 문단의 vpos(=정확히 그림 높이)에 적혀 있다. 그 모양도 사다리가
                    // 개체를 흡수했다는 증거이므로 같은 갈래로 받는다.
                    //
                    // 반례 캘리브는 그대로 통과한다 — KTX TOC 는 개체가 없어 `obj_h == 0`,
                    // #1282 는 텍스트 문단 vpos 가 0 이라 개체 바닥에 못 미친다.
                    let ladder_pushed_following_line =
                        cell.paragraphs.iter().enumerate().any(|(i, pp)| {
                            let obj_h = pp
                                .controls
                                .iter()
                                .filter_map(|c| match c {
                                    Control::Picture(pic) => {
                                        Some(self.non_inline_control_flow_height(&pic.common))
                                    }
                                    Control::Shape(sh) => {
                                        Some(self.non_inline_control_flow_height(sh.common()))
                                    }
                                    _ => None,
                                })
                                .fold(0.0f64, f64::max);
                            if obj_h <= 0.0 {
                                return false;
                            }
                            let own_top = pp
                                .line_segs
                                .first()
                                .map(|seg| hwpunit_to_px(seg.vertical_pos, self.dpi))
                                .unwrap_or(0.0);
                            // 바로 뒤의 실제 줄만 증거로 쓴다. 여러 문단 뒤의 누적 vpos까지
                            // 허용하면 긴 셀의 자연스러운 줄 흐름도 개체 흡수로 오인할 수 있다.
                            cell.paragraphs[i + 1..]
                                .iter()
                                .find_map(|later| later.line_segs.first())
                                .is_some_and(|seg| {
                                    hwpunit_to_px(seg.vertical_pos, self.dpi) + 0.5
                                        >= own_top + obj_h
                                })
                        });
                    // [#6280] 같은 흡수를 **저장 줄 높이 자체**로 적어 둔 모양.
                    // 156742029 21쪽 `의원면직` 표의 셀[0]:
                    //   p[0] text_len=0 ctrls=1  ls[0] vpos=0 lh=3000(40.0px)
                    //   그림 h=2267(30.2px) tac=false TopAndBottom vert=Para(off=488)
                    //                                        -> 흐름 높이 36.7px
                    // 텍스트가 없는데 줄이 40px 인 것은 그 줄이 그림을 담으려고 그만큼
                    // 잡혔다는 뜻이다. `vpos` 는 0 이라 위 증인에 안 걸리고, 문단이
                    // 하나뿐이라 뒤 문단으로 밀림을 적을 자리도 없다. 이때 그림을 다시
                    // 더하면 content 가 40.0+36.7=76.7 이 되어 선언 43.8 의 1.84배로
                    // 부풀고, `valign=Center` 라 제목이 내려와 장식 막대를 덮는다.
                    //
                    // 같은 쪽 같은 서식의 통제군이 이 증인을 좁혀 준다 — `타기관 파견`
                    // 표의 셀[0] 은 `lh=1400`(18.7px) < 그림 30.2px 라 줄이 그림을 담지
                    // 못했고(그림이 줄 밖으로 나간다), 이 증인은 발화하지 않는다.
                    let ladder_line_covers_object = cell.paragraphs.iter().any(|pp| {
                        if !pp.text.trim().is_empty() {
                            return false;
                        }
                        let obj_h = pp
                            .controls
                            .iter()
                            .filter_map(|c| match c {
                                Control::Picture(pic) => {
                                    Some(self.non_inline_control_flow_height(&pic.common))
                                }
                                Control::Shape(sh) => {
                                    Some(self.non_inline_control_flow_height(sh.common()))
                                }
                                _ => None,
                            })
                            .fold(0.0f64, f64::max);
                        if obj_h <= 0.0 {
                            return false;
                        }
                        pp.line_segs.first().is_some_and(|seg| {
                            hwpunit_to_px(seg.line_height, self.dpi) + 0.5 >= obj_h
                        })
                    });
                    // [#8472] 본문 직속 비-TAC 표도 같다 — 배치가 이미 저장 vpos 를 쓰므로 측정이
                    // 줄 합 + 개체 높이를 따로 쌓으면 그림 앵커 줄이 두 번 들어간다(종합보고서 32쪽
                    // 차트 칸: 저장 205.7px, 쌓은 값 224.9px). 다만 그런 표의 칸은 쪽을 넘길 수 있다.
                    // 사다리가 칸 안에서 되감기면 한/글이 칸을 여러 쪽에 나눠 기록한 것이라 최댓값은
                    // 칸 높이가 아니다(도덕과 교육과정 시안 138쪽 2×1 표: 그림 617·686px 칸의 사다리가
                    // 55938→51436 으로 되감김, 최댓값 759px). 그 경우는 종전 합산을 쓴다.
                    let stored_ladder_single_frame = {
                        let mut previous = i32::MIN;
                        cell.paragraphs
                            .iter()
                            .flat_map(|pp| pp.line_segs.iter())
                            .all(|seg| {
                                let ok = seg.vertical_pos >= previous;
                                previous = seg.vertical_pos;
                                ok
                            })
                    };
                    let trust_stored =
                        (depth > 0 || table.common.treat_as_char || stored_ladder_single_frame)
                            && non_inline_h > 0.0
                            && (ladder_absorbed_objects
                                || ladder_pushed_following_line
                                || ladder_line_covers_object)
                            && stored_extent > 0.0
                            && stored_extent + 0.5 < additive
                            && wrap_bottom <= stored_extent + 0.5;
                    // [#6135] 반대 방향 — 저장 ladder 가 additive 보다 **큰** 경우.
                    // 순수 텍스트 셀의 첫 줄 `vertical_pos > 0` 은 한글이 그 줄 위에
                    // 자리를 잡아 뒀다는 뜻이고, layout 은 그 vpos 를 그대로 존중해
                    // 줄을 내려 그린다(156544683 pi=21 r0: cell_top + pad_top 3.0 +
                    // vpos 9.3 = 렌더 692.7). 측정이 줄높이 합만 세면 행이 그만큼
                    // 모자라 **다음 행 칸이 제목 글자 위를 덮는다**.
                    //
                    // 게이트는 저장 ladder 자신이 증인이 되게 좁힌다 — 개체 없는
                    // 텍스트 전용 셀 + 전 문단 저장 보유 + 첫 줄 vpos > 0 +
                    // ladder extent 가 additive 와 **선언 셀높이**를 모두 넘을 때만.
                    // 선언 안에 들어가는 ladder 는 종전 회계를 그대로 둔다.
                    let ladder_exceeds_declared_text_cell = non_inline_h <= 0.0
                        && wrap_bottom <= 0.0
                        && stored_extent > additive + 0.5
                        && cell.height < 0x8000_0000
                        // 첫 줄이 **셀 안에서** 시작해야 한다 — 별지 서식처럼 저장
                        // vpos 가 셀 상대가 아니라 **표 누적**인 문서가 있고
                        // (74312 pi=73: 셀 48.6px 인데 vpos 22390HU=298.5px),
                        // 그 값을 extent 로 쓰면 행이 수백 px 로 부푼다.
                        && cell
                            .paragraphs
                            .first()
                            .and_then(|pp| pp.line_segs.first())
                            .is_some_and(|seg| {
                                seg.vertical_pos > 0
                                    && hwpunit_to_px(seg.vertical_pos, self.dpi)
                                        < hwpunit_to_px(cell.height as i32, self.dpi)
                            })
                        && stored_extent + pad_top + pad_bottom
                            > hwpunit_to_px(cell.height as i32, self.dpi) + 0.5;
                    if trust_stored {
                        stored_extent
                    } else if ladder_exceeds_declared_text_cell {
                        stored_extent
                    } else {
                        additive.max(wrap_bottom)
                    }
                };

                let stored_inline_frame = ((self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.session_edited
                    && !self.render_normalization.cell_frame_reflowed(table, cell))
                .then(|| crate::renderer::float_placement::stored_inline_content_frame(cell, table))
                .flatten();
                let content_height = stored_inline_frame
                    .map(|frame| hwpunit_to_px(frame.content_height_hu, self.dpi))
                    .unwrap_or(content_height);

                // 마지막 문단의 그림이 칸을 닫으면 그 앵커 줄은 그림 자리에 든다.
                let content_height = ((self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.session_edited
                    && !self.render_normalization.cell_frame_reflowed(table, cell))
                .then(|| {
                    crate::renderer::float_placement::stored_picture_tail_cell_end_hu(cell, table)
                })
                .flatten()
                .map_or(content_height, |end| hwpunit_to_px(end, self.dpi));

                // 닫힌 원본 프레임의 빈 마지막 줄은 그림 띠와 별도의 실제 공간이다.
                let empty_picture_height = ((self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.session_edited
                    && !self.render_normalization.cell_frame_reflowed(table, cell))
                .then(|| {
                    crate::renderer::float_placement::stored_empty_picture_cell_frame(
                        cell,
                        table,
                        self.hwpx_stored_layout.then_some(styles),
                        self.dpi,
                    )
                })
                .flatten()
                .map(|frame| hwpunit_to_px(frame.content_height_hu, self.dpi));
                let text_height = empty_picture_height.unwrap_or(text_height);
                let content_height = empty_picture_height
                    .map_or(content_height, |height| content_height.max(height));

                // 쪽에서 나뉜 그림 칸은 그림 띠와 밀린 앵커 줄을 모두 점유한다.
                let content_height = ((self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.session_edited)
                    .then(|| {
                        self.render_normalization
                            .stored_split_picture_line(cell, table)
                    })
                    .flatten()
                    .map_or(content_height, |parts| {
                        hwpunit_to_px(parts.picture_band_hu + parts.line_height_hu, self.dpi)
                    });

                let picture_frame = crate::renderer::float_placement::reflow_picture_cell_frame(
                    cell,
                    cell_inner_width,
                    styles,
                    self.dpi,
                );
                let content_height = picture_frame
                    .as_ref()
                    .map(|frame| frame.content_height)
                    .unwrap_or(content_height);

                // 패딩 포함 총 필요 높이.
                // [#8067] 안 여백 합이 칸 선언 높이를 넘어도 선언 높이로 누르지 않는다 —
                // 렌더도 저장 여백을 그대로 쓰므로(table_layout `resolve_cell_padding`) 측정이
                // 행을 안 늘리면 글자가 아래 괘선을 넘는다(#5751 과 같은 결).
                let total_pad = pad_top + pad_bottom;
                let stored_text_guard_height = ((self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.session_edited
                    && !self.render_normalization.cell_frame_reflowed(table, cell))
                .then(|| {
                    crate::renderer::float_placement::stored_text_cell_padding_height_hu(
                        cell, table,
                    )
                })
                .flatten();
                let padding_guard_height = cell.vertical_padding_guard_height_hu(table);
                let cell_h_px = if padding_guard_height < 0x80000000 {
                    hwpunit_to_px(padding_guard_height as i32, self.dpi)
                } else {
                    0.0
                };
                // 이 하한은 여백 판정만 소유한다. 후속 선언·간격 계약과 진단은
                // 원래 셀 높이를 읽어 물리 상자와 저장 최소를 혼동하지 않는다.
                let padding_reference_height = stored_text_guard_height
                    .map(|height| hwpunit_to_px(height, self.dpi))
                    .unwrap_or(cell_h_px);
                // [Task #2221] layout resolve_row_heights 의 relaxed_pad 미러 —
                // 중첩(depth>0)/TAC 표에서 저장 LINE_SEG 보유 텍스트 셀의 줄 흐름은
                // pad 미가산 (#2211과 동일 규칙). layout 만 정정하고 측정을 남겨두면
                // 하단앵커 배치(측정 높이)와 렌더 행합이 어긋난다 (36389312 pi=6
                // 결재란: 측정 320.4 vs 렌더 316.7 = 3.73px 드리프트). 상위 분할/
                // 앵커 표(depth=0, 비-tac)는 기존 회계 유지 — #1748 컷 예산 캘리브
                // 비접촉. 상위 TAC 표는 렌더가 measured 행높이를 그대로 쓰므로
                // (mt 우선) 측정·렌더가 이미 일관 — tac 을 미러에 포함하면 실제
                // 지오메트리가 이동한다 (KTX/exam_kor/복학원서 golden). depth>0 만.
                let relaxed_pad_mirror = depth > 0
                    && cell.text_direction == 0
                    && !has_nested_table_in_cell
                    && !cell.paragraphs.is_empty()
                    && cell
                        .paragraphs
                        .iter()
                        .all(|p| !crate::renderer::para_has_no_stored_line_segs(p));
                let stored_frame_end =
                    crate::renderer::float_placement::stored_hwpx_no_adjust_cell_content_end(
                        cell,
                        table,
                        self.dpi,
                        self.hwpx_stored_layout,
                        self.session_edited,
                        self.render_normalization.cell_frame_reflowed(table, cell),
                        relaxed_pad_mirror,
                    );
                let closed_plain_frame = (!self.session_edited
                    && (self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.is_hwp3_variant
                    && !self.render_normalization.cell_frame_reflowed(table, cell))
                .then(|| {
                    // [#8756] 자기 앵커 줄을 민 칸 자리차지 표의 내용은 저장 끝까지다.
                    crate::renderer::float_placement::stored_cell_pushed_line_block_extent_hu(
                        &cell.paragraphs,
                    )
                    .or_else(|| {
                        crate::renderer::float_placement::stored_plain_closed_cell_ink_height(
                            cell, table,
                        )
                    })
                    .or_else(|| {
                        crate::renderer::float_placement::stored_editor_tail_frame(
                            cell, table, styles,
                        )
                        .map(|frame| frame.content_end_hu)
                    })
                })
                .flatten()
                .map(|ink| {
                    hwpunit_to_px(
                        ink + cell.effective_vertical_padding_hu(&table.padding),
                        self.dpi,
                    )
                });
                let required_height = if let Some(height) = closed_plain_frame {
                    height
                } else if let Some(frame) = stored_inline_frame {
                    hwpunit_to_px(frame.body_height_hu, self.dpi)
                } else if let Some(end) = stored_frame_end {
                    end
                } else if relaxed_pad_mirror {
                    let non_inline_h = self.measure_non_inline_controls_height_with_storage(
                        cell,
                        &table.padding,
                        storage,
                    )?;
                    let object_based = non_inline_h.max(self.cell_wrap_objects_bottom_height(
                        &cell.paragraphs,
                        styles,
                        Some(&para_flow_heights),
                    ));
                    let object_req = if object_based > 0.0 {
                        object_based + total_pad
                    } else {
                        0.0
                    };
                    let declared = if cell.height < 0x8000_0000 {
                        hwpunit_to_px(cell.height as i32, self.dpi)
                    } else {
                        // 음수로 저장된 높이는 여백을 담은 상자가 아니다. 한/글 2020 Print 의 문서 #564
                        // 178쪽 안쪽 표는 이 행을 줄 1070 + 안 여백 282HU 로 그린다.
                        0.0
                    };
                    self.stored_cell_text_minimum(cell, table, text_height, total_pad)
                        .unwrap_or_else(|| {
                            crate::renderer::float_placement::stored_text_cell_required_height(
                                text_height,
                                declared,
                                total_pad,
                            )
                        })
                        .max(object_req)
                } else {
                    content_height + total_pad
                };
                // [#2146] 저장 LINE_SEG 이 전혀 없고 모든 문단이 1줄(폭 여유 포함)인
                // 라벨 셀(사선 헤더 등)은 재합성 초과가 순수 줄높이 인플레이션 —
                // 선언 셀높이 신뢰. (21761835 r0: 선언 3928HU=52.4px = 한글 실측,
                // 재합성 79.3px) 판정 기준은 composer::no_ls_short_label_cell 주석 참조.
                let required_height = if cell_h_px > 0.0
                    && cell.text_direction == 0
                    && !has_nested_table_in_cell
                    && crate::renderer::composer::no_ls_short_label_cell(
                        cell,
                        table,
                        cell_inner_width,
                        cell_h_px - pad_top - pad_bottom,
                        styles,
                        self.dpi,
                    ) {
                    cell_h_px
                } else {
                    required_height
                };
                // 여러 쪽에 나뉘어 저장된 한 칸 표의 내용은 쪽별 글 높이를 모두 더한 만큼이다. 줄에 실리지
                // 않는 안쪽 표의 자리는 저장 줄 사이에만 있어 줄 높이 합에서 빠진다.
                let required_height = if !self.session_edited
                    && (self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.render_normalization.cell_frame_reflowed(table, cell)
                {
                    crate::renderer::stored_float_anchor::stored_single_cell_frames_extent_hu(table)
                        .and_then(|extent| i32::try_from(extent).ok())
                        .map_or(required_height, |extent| {
                            required_height.max(hwpunit_to_px(extent, self.dpi) + total_pad)
                        })
                } else {
                    required_height
                };
                let required_height = coincident_source_height(cell).unwrap_or(required_height);
                let required_height = if recomposed_stale_cell {
                    required_height.max(para_flow_heights.iter().sum::<f64>() + total_pad)
                } else {
                    required_height
                };
                if required_height > content_row_floor[r] {
                    content_row_floor[r] = required_height;
                }
                if picture_frame.is_some() {
                    // 재조판한 내용이 작아도 셀 자체의 최소 높이는 남는다.
                    // 표의 낡은 common.height로 이를 줄이면 아래/가운데 정렬도 이동한다.
                    reflow_picture_row_floor[r] =
                        reflow_picture_row_floor[r].max(required_height.max(cell_h_px));
                }
                if required_height > row_heights[r] {
                    row_heights[r] = required_height;
                }
            }
        }

        // Shared source-frame content occupies its opening row, before the
        // declared span remainder can be assigned to later rows.
        for row in crate::renderer::float_placement::stored_span_opening_rows(table) {
            let Some(height) = row_heights.get_mut(row) else {
                continue;
            };
            if let Some(frame) = crate::renderer::float_placement::stored_span_opening_frame(
                table,
                row,
                self.is_native_hwp5 || self.hwpx_stored_layout,
                self.session_edited,
                self.render_normalization.row_frame_reflowed(table, row),
            ) {
                let minimum = hwpunit_to_px(frame.height_hu, self.dpi);
                *height = height.max(minimum);
                content_row_floor[row] = content_row_floor[row].max(minimum);
            }
        }

        crate::renderer::layout::LayoutEngine::seed_reflowed_span_row_floors(
            table,
            &mut row_heights,
            &mut content_row_floor,
            self.dpi,
        );
        let mut initial_span_rows = crate::storage::try_clone(&row_heights, storage)?;
        let mut span_content_requirements = Vec::new();
        let mut expanded_spans = Vec::new();
        // 2-b단계: 병합 셀에서 미지 행 높이를 반복적으로 해결
        {
            let mut constraints: Vec<(usize, usize, f64)> = Vec::new();
            for cell in &table.cells {
                let r = cell.row as usize;
                let span = cell.row_span as usize;
                if span > 1 && r + span <= row_count && cell.height < 0x80000000 {
                    // 제약은 순수 행 높이 합이다. 셀 선언에 포함된 내부 행 간격은
                    // 측정과 배치에서 같은 방식으로 먼저 제외한다.
                    let total_h = hwpunit_to_px(cell.height as i32, self.dpi)
                        - hwpunit_to_px(1, self.dpi) * table.inner_cell_spacing_hu(span) as f64;
                    if let Some(existing) = constraints.iter_mut().find(|x| x.0 == r && x.1 == span)
                    {
                        if total_h > existing.2 {
                            existing.2 = total_h;
                        }
                    } else {
                        storage.push(&mut constraints, (r, span, total_h))?;
                    }
                }
            }
            storage.bytes(std::mem::size_of_val(constraints.as_slice()))?;
            constraints.sort_by_key(|&(_, span, _)| span);
            solve_rowspan_row_heights(&constraints, &mut row_heights);
            // [#5910] 반대 방향 모순 — 병합 셀 선언이 걸친 행들의 단일행 선언 합보다
            // **작다**. 한글은 이때도 병합 선언을 권위로 삼아 마지막 걸침 행을 줄인다
            // (규칙과 실측 근거는 `Table::rowspan_declared_overflow_shrink`). 종전에는
            // 행합을 그대로 써 걸침 묶음이 부풀었고, rowspan 묶음은 행 단위로 쪼갤 수
            // 없으므로 묶음 전체가 다음 쪽으로 밀려 문서가 한글보다 길어졌다
            // (kps-ai: 한글 77쪽 → rhwp 78쪽).
            let shrink = table.rowspan_declared_overflow_shrink();
            for (r, &hu) in shrink.iter().enumerate().take(row_count) {
                if hu == 0 {
                    continue;
                }
                let shrunk = row_heights[r] - hwpunit_to_px(hu as i32, self.dpi);
                // 글자 소실 방지 — 컨텐츠 하한 밑으로는 줄이지 않는다.
                row_heights[r] = shrunk.max(content_row_floor[r]);
            }
        }

        // 2-c단계: 병합 셀의 실제 컨텐츠 높이가 결합 행 높이 초과 시 마지막 행 확장
        for (cell_index, cell) in table.cells.iter().enumerate() {
            let r = cell.row as usize;
            let span = cell.row_span as usize;
            if span > 1 && r + span <= row_count {
                // [#1809] aim 직접 분기 → 단일 출처(Cell::effective_padding) 통일.
                // aim=true 인데 cell padding 이 0 인 셀은 표 기본으로 폴백해야
                // 레이아웃(resolve_cell_padding)과 정합한다. 직접 분기가 남으면
                // HWPX→HWP 변환의 micro-grid 계약(aim 일괄 세트)만으로 병합 셀
                // 행높이 측정이 갈린다 (admrul_0296 행 32.37→31.60, 표 3.87px).
                let eff_pad = cell.effective_padding(&table.padding);
                let (pad_top, pad_bottom) = (
                    hwpunit_to_px(eff_pad.top as i32, self.dpi),
                    hwpunit_to_px(eff_pad.bottom as i32, self.dpi),
                );
                // [Task #671] 좌우 패딩 (셀 content box inner_width 계산용)
                let (pad_left, pad_right) = (
                    hwpunit_to_px(eff_pad.left as i32, self.dpi),
                    hwpunit_to_px(eff_pad.right as i32, self.dpi),
                );
                let cell_w_px = measured_cell_width_px(cell_index, cell);
                let cell_inner_width = crate::renderer::composer::cell_inner_text_width(
                    cell_w_px, pad_left, pad_right, self.dpi,
                );
                let mut span_rewrapped = false;
                let mut frame_paragraphs = None;
                let mut para_flow_heights = Vec::new();
                let square_floor_cell =
                    crate::renderer::float_placement::cell_has_square_text_obstacle_host(
                        &cell.paragraphs,
                        self.dpi,
                    );
                let mut square_floor_comps = Vec::new();
                let text_height: f64 = if cell.text_direction != 0 {
                    crate::renderer::composer::vertical_cell_text_height(
                        &cell.paragraphs,
                        styles,
                        self.dpi,
                    )
                } else {
                    let cell_para_count = cell.paragraphs.len();
                    cell.paragraphs
                        .iter()
                        .enumerate()
                        .map(|(pidx, p)| -> Result<_,S::Error> {

                            let mut comp = crate::renderer::composer::compose_paragraph_in_context_with_storage(p, styles, storage)?;
                            // [Task #671] line_segs 비어 있는 셀 paragraph 의 단일 ComposedLine
                            // 압축 결과를 셀 가용 너비에 맞춰 다중 ComposedLine 으로 재분할.
                            crate::renderer::composer::recompose_cell_lines_with_nested_tables_with_storage(
                                &mut comp,
                                p,
                                cell_inner_width,
                                styles,
                                self.dpi,
                                self.stored_geometry_policy,
                                self.is_native_hwp5,
                                &self.single_line_overflow_cache,
                                cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                                |nested| -> Result<_,S::Error> {

                                    let stretch = self.render_normalization.nested_table_width_scale(nested);
                                    let measured = self.measure_table_impl_with_storage(nested, 0, 0, styles, depth + 1, stretch, storage)?;
    Ok(measured.total_height - measured.caption_height)
}, storage)?;
                            if table.common.treat_as_char && !self.is_hwp3_variant
                                && !self.session_edited
                                && !p.line_segs.is_empty()
                                && comp.lines.len() > p.line_segs.len()
                                && undersized_plain_stored_cell(table, cell)
                            {
                                span_rewrapped = true;
                            }
                            if square_floor_cell {
                                square_floor_comps.push(comp.clone());
                            }
                            // 원본을 측정용 사본으로 교체하기 전에 비교한다 (#9566).
                            if merged_text
                                && !p.line_segs.is_empty()
                                && comp.lines.len() > p.line_segs.len()
                            {
                                expanded_stored_cell = true;
                                if recomposed_rows.is_empty() {
                                    recomposed_rows = storage.filled(row_count, false)?;
                                }
                                recomposed_rows[r..r + span].fill(true);
                            }
                            let frame_paragraph = comp.paragraph_with_frame_geometry_with_storage(p, storage)?;
                            if let std::borrow::Cow::Owned(ref paragraph) = frame_paragraph {
                                if frame_paragraphs.is_none(){frame_paragraphs=Some(crate::storage::try_clone(&cell.paragraphs,storage)?);}
 frame_paragraphs.as_mut().unwrap()[pidx]=storage.clone_paragraph(paragraph)?;
                            }
                            let p = frame_paragraph.as_ref();
                            let reflow_nested_height = if cell.paragraphs.iter().all(
                                crate::renderer::para_has_no_stored_line_segs,
                            ) && crate::renderer::float_placement::reflow_block_table_host_occupied_height(p, 0.0, 0.0).is_some() {
                                unabsorbed_height(cell_index, pidx, std::slice::from_ref(p))?
                            } else { 0.0 };
                            let para_style = styles.para_styles.get(p.para_shape_id as usize);
                            let is_last_para = pidx + 1 == cell_para_count;
                            let spacing_before = crate::renderer::cell_paragraph_spacing::occupied_cell_before(
                                table, cell, p, pidx, styles, self.dpi,
                            );
                            let spacing_after = if !is_last_para {
                                para_style.map(|s| s.spacing_after).unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            if let Some(height) = self.unstored_picture_advance_px(cell, pidx, styles) {
                                return Ok(height);
                            }
    Ok(if comp.lines.is_empty() {
                                // [#2169] NO_LS 순수 빈 문단 = em 줄박스 (한글 공식).
                                let h = if crate::renderer::para_has_no_stored_line_segs(p)
                                    && p.controls.is_empty()
                                {
                                    let fs = p
                                        .char_shapes
                                        .first()
                                        .and_then(|cs| {
                                            styles.char_styles.get(cs.char_shape_id as usize)
                                        })
                                        .map(|cs| cs.font_size)
                                        .unwrap_or(0.0);
                                    if fs <= 0.0 {
                                        hwpunit_to_px(400, self.dpi)
                                    } else if is_last_para {
                                        fs
                                    } else {
                                        match para_style {
                                            Some(ps) => crate::renderer::corrected_line_height(
                                                hwpunit_to_px(400, self.dpi),
                                                fs,
                                                ps.line_spacing_type,
                                                ps.line_spacing,
                                            ),
                                            None => fs,
                                        }
                                    }
                                } else if crate::renderer::para_has_no_stored_line_segs(p)
                                    && hosts_only_tables(p)
                                {
                                    // [#2169] TAC 중첩 표 anchor 빈 문단 몫 = 0
                                    // (anchor 사다리: row = nested+pad 정확).
                                    // 중첩 몫은 cell_controls_height 가산이 전담.
                                    // [#7418] 단 칸의 마지막 문단이 아니면 그 줄 뒤
                                    // 줄간격은 남는다(`no_ls_tac_table_host_trailing_spacing_px`).
                                    if is_last_para {
                                        0.0
                                    } else {
                                        no_ls_tac_table_host_trailing_spacing_px(
                                            p, styles, self.dpi,
                                        )
                                        .unwrap_or(0.0)
                                    }
                                } else if crate::renderer::para_has_no_stored_line_segs(p)
                                    && p.controls
                                        .iter()
                                        .any(|c| matches!(c, Control::Table(_)))
                                {
                                    // [#2195] 표+타 컨트롤(누름틀 필드 등) 동반 anchor 빈
                                    // 문단은 자체 줄박스 계상 - 86712 근거설명 괘선 회계:
                                    // 호스트(15pt ls120) = 24px 가 자연 행높이 성분.
                                    let fs = p
                                        .char_shapes
                                        .first()
                                        .and_then(|cs| {
                                            styles.char_styles.get(cs.char_shape_id as usize)
                                        })
                                        .map(|cs| cs.font_size)
                                        .unwrap_or(0.0);
                                    if fs <= 0.0 {
                                        hwpunit_to_px(400, self.dpi)
                                    } else {
                                        match para_style {
                                            Some(ps) => crate::renderer::corrected_line_height(
                                                hwpunit_to_px(400, self.dpi),
                                                fs,
                                                ps.line_spacing_type,
                                                ps.line_spacing,
                                            ),
                                            None => fs,
                                        }
                                    }
                                } else if let Some(tac_h) =
                                    crate::renderer::tac_object_stack_cell_para_height_px_with_storage(
                                        p,
                                        self.dpi,
                                        Some(cell_inner_width),
                                        styles,
                                        para_style,
                                        is_last_para,
                                        storage,
                                    )?
                                {
                                    tac_h
                                } else {
                                    hwpunit_to_px(400, self.dpi)
                                };
                                spacing_before + if reflow_nested_height > 0.0 {
                                    crate::renderer::float_placement::reflow_block_table_host_flow_height(
                                        p, styles, self.dpi, h, reflow_nested_height,
                                    ).unwrap_or(h) - reflow_nested_height
                                } else { h } + spacing_after
                            } else {
                                let cell_ls_val =
                                    para_style.map(|s| s.line_spacing).unwrap_or(160.0);
                                let cell_ls_type = para_style
                                    .map(|s| s.line_spacing_type)
                                    .unwrap_or(crate::model::style::LineSpacingType::Percent);
                                // [Issue #1842] 저장 LINE_SEG 부재 셀 문단은 composer 가
                                // placeholder(line_height=400) 로 합성 → corrected 가
                                // max_fs*ls% 로 팽창(단행 박스에 줄간격 오적용). 한글은 폰트
                                // em 으로 렌더 → synthetic 시 em(max_fs). hwp3 synthetic 선례 확장.
                                let synthetic_line = p.line_segs.is_empty()
                                    && !p.text.is_empty()
                                    && matches!(table.layout_page_break(), TablePageBreak::CellBreak);
                                let line_count = comp.lines.len();
                                // [#2070 stage10] 저장 LINE_SEG vpos 리셋 줄(원저작
                                // 분할 흔적)도 전량 계상 — 한글 원본 오라클(개정안{{0}}
                                // 마크 워크 28줄 = stored 재현, row 918.5px = 콘텐츠 +
                                // 조각별 패딩)이 재현을 확증. stage4의 리셋 줄 제외는
                                // 픽스처(intent 절반 버그로 재계산) 산물에 맞춘 오판.
                                let lines_total: f64 = comp
                                    .lines
                                    .iter()
                                    .enumerate()
                                    .map(|(i, line)| {
                                        if skip_same_vertpos_composed_fragment(
                                            &p.line_segs,
                                            line_count,
                                            i,
                                        ) {
                                            return 0.0;
                                        }
                                        let guide_height = if !self.session_edited && !self.is_hwp3_variant {
                                            crate::renderer::stored_picture_guide_line_height_px(p, &comp, i, self.dpi)
                                        } else {
                                            None
                                        };
                                        let raw_lh = guide_height.unwrap_or_else(|| hwpunit_to_px(line.line_height, self.dpi));
                                        let max_fs = line
                                            .runs
                                            .iter()
                                            .map(|r| {
                                                styles
                                                    .char_styles
                                                    .get(r.char_style_id as usize)
                                                    .map(|cs| cs.font_size)
                                                    .unwrap_or(0.0)
                                            })
                                            .fold(0.0f64, f64::max);
                                        let is_cell_last_line = is_last_para
                                            && is_last_visual_line_for_cell_height(
                                                &p.line_segs,
                                                line_count,
                                                i,
                                            );
                                        // [#2169] NO_LS 순수 빈 문단 — 문단 char shape fs
                                        // 폴백 (한글은 완전한 em 줄박스로 취급).
                                        let max_fs = if max_fs <= 0.0
                                            && crate::renderer::para_has_no_stored_line_segs(p)
                                            && p.controls.is_empty()
                                        {
                                            p.char_shapes
                                                .first()
                                                .and_then(|cs| {
                                                    styles
                                                        .char_styles
                                                        .get(cs.char_shape_id as usize)
                                                })
                                                .map(|cs| cs.font_size)
                                                .unwrap_or(0.0)
                                        } else {
                                            max_fs
                                        };
                                        // [#2112] 실저장 LINE_SEG(비합성, tag 0x80000000
                                        // 미설정) 보유 문단은 저장 줄높이 신뢰 — 한글은
                                        // 압축 줄높이(lh<글자크기)를 저장값대로 렌더한다.
                                        // table_layout.rs 컷 측정과 동일 원칙
                                        // (39607 +335px 팽창 소거).
                                        let h = if p
                                            .line_segs
                                            .iter()
                                            .any(|ls| ls.tag & 0x8000_0000 == 0)
                                        {
                                            raw_lh
                                        } else {
                                            crate::renderer::corrected_line_height_for_variant_synthetic(
                                                raw_lh,
                                                max_fs,
                                                cell_ls_type,
                                                cell_ls_val,
                                                // [#2070] NO_LS 단일 문단·단일 줄 셀
                                                // = em (fixed_ladder: 1줄 셀 줄간격 무시).
                                                synthetic_line
                                                    || (crate::renderer::para_has_no_stored_line_segs(p)
                                                        && is_cell_last_line),
                                            )
                                        };
                                        // 마지막 가시 줄 뒤에는 다음 줄이 없으므로 줄간격을
                                        // 붙이지 않는다. 명시적 공백 문단의 빈 줄 점유는 유지한다.
                                        if is_cell_last_line {
                                            h
                                        } else {
                                            h + hwpunit_to_px(line.line_spacing, self.dpi)
                                        }
                                    })
                                    .enumerate()
                                    // [#6299] 앞 줄의 가로 조각은 높이를 다시 더하지 않는다.
                                    .filter(|(i, _)| !stored_seg_is_row_fragment(p, *i))
                                    .map(|(_, h)| h)
                                    .sum();
                                spacing_before + if reflow_nested_height > 0.0 {
                                    crate::renderer::float_placement::reflow_block_table_host_flow_height(
                                        p, styles, self.dpi, lines_total, reflow_nested_height,
                                    ).unwrap_or(lines_total) - reflow_nested_height
                                } else { lines_total } + spacing_after
                            })
}) .try_fold(0.0_f64, |sum,value| -> Result<f64,S::Error>{
                        let value = value?;
                        storage.push(&mut para_flow_heights, value)?;
                        Ok(sum + value)
                    })
.map(|plain| if square_floor_cell {
                        self.square_floor_text_height(&cell.paragraphs, &square_floor_comps, &para_flow_heights, styles)
                    } else { plain })?
                };
                // LINE_SEG의 line_height에 이미 셀 내 중첩 표 높이가 반영되어 있으므로
                // controls_height를 별도로 더하면 이중 계산됨
                let frame_cell = frame_paragraphs
                    .map(|paragraphs| -> Result<_, S::Error> {
                        let mut projected = storage.clone_cell(cell)?;
                        projected.paragraphs = paragraphs;
                        Ok(projected)
                    })
                    .transpose()?;
                if let Some(frame_cell) = frame_cell {
                    storage.reserve_map(&mut current_cell_frames, 1)?;
                    current_cell_frames.insert(cell_index, frame_cell);
                }
                let cell = current_cell_frames.get(&cell_index).unwrap_or(cell);
                // 단, 비-인라인 이미지/도형은 LINE_SEG에 미포함이므로 별도 합산
                let non_inline_h = self.measure_non_inline_controls_height_with_storage(
                    cell,
                    &table.padding,
                    storage,
                )?;
                let nested_bottom = self.cell_nested_controls_bottom_with_storage(
                    table, cell, styles, depth, cell_w_px, storage,
                )?;
                let wrap_bottom = self.cell_wrap_objects_bottom_height(
                    &cell.paragraphs,
                    styles,
                    Some(&para_flow_heights),
                );
                // [Task #2221] 단일행과 동일 — 중첩/TAC 표의 저장 LINE_SEG 텍스트
                // 셀은 pad 미가산 (layout 2-b relaxed_pad 미러).
                let relaxed_pad_mirror = depth > 0
                    && cell.text_direction == 0
                    && !cell.paragraphs.is_empty()
                    && cell
                        .paragraphs
                        .iter()
                        .all(|p| !crate::renderer::para_has_no_stored_line_segs(p));
                let source_picture_end =
                    ((self.is_native_hwp5 || self.hwpx_stored_layout || self.hwp5_origin_hwpx)
                        && !self.session_edited
                        && !self.render_normalization.cell_frame_reflowed(table, cell))
                    .then(|| {
                        crate::renderer::float_placement::stored_picture_cell_content_end_hu(
                            cell, styles, self.dpi,
                        )
                    })
                    .flatten();
                let required_height = if let Some(end) = source_picture_end {
                    hwpunit_to_px(end, self.dpi) + pad_top + pad_bottom
                } else if relaxed_pad_mirror {
                    let object_based = non_inline_h.max(nested_bottom).max(wrap_bottom);
                    let object_req = if object_based > 0.0 {
                        object_based + pad_top + pad_bottom
                    } else {
                        0.0
                    };
                    let declared = if cell.height < 0x8000_0000 {
                        hwpunit_to_px(cell.height as i32, self.dpi)
                    } else {
                        // 음수로 저장된 높이는 여백을 담은 상자가 아니다. 한/글 2020 Print 의 문서 #564
                        // 178쪽 안쪽 표는 이 행을 줄 1070 + 안 여백 282HU 로 그린다.
                        0.0
                    };
                    self.stored_cell_text_minimum(cell, table, text_height, pad_top + pad_bottom)
                        .unwrap_or_else(|| {
                            crate::renderer::float_placement::stored_text_cell_required_height(
                                text_height,
                                declared,
                                pad_top + pad_bottom,
                            )
                        })
                        .max(object_req)
                } else {
                    let reflow_block_host = cell.paragraphs.iter().all(
                        crate::renderer::para_has_no_stored_line_segs,
                    ) && cell.paragraphs.iter().any(|p| {
                        crate::renderer::float_placement::reflow_block_table_host_occupied_height(p, 0.0, 0.0).is_some()
                    });
                    let flow_height = if reflow_block_host {
                        text_height + unabsorbed_height(cell_index, 0, &cell.paragraphs)?
                    } else {
                        text_height.max(nested_bottom)
                    };
                    let content_height = (flow_height + non_inline_h).max(wrap_bottom);
                    content_height + pad_top + pad_bottom
                };
                if span_rewrapped {
                    storage.push(&mut expanded_spans, (r, span, required_height))?;
                }
                let closed_plain_frame = (!self.session_edited
                    && (self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.is_hwp3_variant
                    && !self.render_normalization.cell_frame_reflowed(table, cell))
                .then(|| {
                    // [#8756] 자기 앵커 줄을 민 칸 자리차지 표의 내용은 저장 끝까지다.
                    crate::renderer::float_placement::stored_cell_pushed_line_block_extent_hu(
                        &cell.paragraphs,
                    )
                    .or_else(|| {
                        crate::renderer::float_placement::stored_plain_closed_cell_ink_height(
                            cell, table,
                        )
                    })
                    .or_else(|| {
                        crate::renderer::float_placement::stored_editor_tail_frame(
                            cell, table, styles,
                        )
                        .map(|frame| frame.content_end_hu)
                    })
                })
                .flatten()
                .map(|ink| {
                    hwpunit_to_px(
                        ink + cell.effective_vertical_padding_hu(&table.padding),
                        self.dpi,
                    )
                });
                let required_height = closed_plain_frame
                    .or_else(|| {
                        crate::renderer::float_placement::stored_hwpx_no_adjust_cell_content_end(
                            cell,
                            table,
                            self.dpi,
                            self.hwpx_stored_layout,
                            self.session_edited,
                            self.render_normalization.cell_frame_reflowed(table, cell),
                            relaxed_pad_mirror,
                        )
                    })
                    .unwrap_or(required_height);
                storage.push(
                    &mut span_content_requirements,
                    (cell_index, required_height),
                )?;
                let combined: f64 = (r..r + span).map(|i| row_heights[i]).sum::<f64>()
                    + hwpunit_to_px(1, self.dpi) * table.inner_cell_spacing_hu(span) as f64;
                if required_height > combined {
                    let deficit = required_height - combined;
                    row_heights[r + span - 1] += deficit;
                }
            }
        }

        if let Some(heights) =
            crate::renderer::layout::LayoutEngine::resolve_span_content_requirements(
                table,
                &span_content_requirements,
                &initial_span_rows,
                &content_row_floor,
                &table.rowspan_declared_overflow_shrink(),
                self.dpi,
                &self.render_normalization,
            )
        {
            row_heights = heights;
        }

        let merged_text_rewrapped = merged_text && expanded_stored_cell;
        let stored = !self.session_edited
            && !merged_text_rewrapped
            && (self.is_native_hwp5 || self.hwpx_stored_layout)
            && !self.render_normalization.table_text_reflowed(table);
        // 3단계: 어떤 칸도 높이를 정하지 않은 행에만 기본값을 쓴다(배치와 같은 helper).
        for (row, h) in row_heights.iter_mut().enumerate() {
            if *h <= 0.0 {
                *h = hwpunit_to_px(
                    crate::renderer::layout::LayoutEngine::unresolved_row_default_hu(table, row),
                    self.dpi,
                );
            }
        }
        keep_size_protected_declared_rows(
            table,
            &mut row_heights,
            &mut initial_span_rows,
            self.dpi,
        );

        // Measurement and paint consume the same independently closed saved
        // row boxes, before any declared-height fitting can redistribute them.
        let mut retain_stored_fitting = false;
        let stored_rows = if self.is_hwp3_variant
            || self.render_normalization.table_text_reflowed(table)
        {
            None
        } else if merged_text_rewrapped || (self.session_edited && !table.cells_keep_file_lines()) {
            // 병합 칸에서 줄을 다시 나눈 행은 새 높이를 쓴다. 표 밖만 편집해
            // 저장 줄이 그대로라면 배치와 같은 원본 행 경계를 사용한다.
            // 원본 격자의 합을 검증한 뒤에만, 글줄이 늘어난 칸이 덮지 않는
            // 행의 높이를 보존한다. 높이 0인 행도 격자에 포함한다 (#9566).
            if self.is_native_hwp5 && (recomposed_rows.is_empty() || merged_text_rewrapped) {
                use super::float_placement::{sparse_text_rows, SparseTextRows};
                match sparse_text_rows(table) {
                    Some(SparseTextRows::Closed(rows)) => Some(rows),
                    Some(SparseTextRows::Overfull) => {
                        // 다른 문단의 편집으로 다시 측정해도 이 표의 저장 줄은
                        // 그대로다. 행 경계를 덮어쓰지 않고 기존 축소 판정에 맡긴다.
                        retain_stored_fitting = merged_text && recomposed_rows.is_empty();
                        None
                    }
                    None => None,
                }
            } else {
                None
            }
        } else {
            super::float_placement::stored_complete_row_frame_heights(
                table,
                styles,
                stored,
                self.hwpx_stored_layout,
            )
            .or_else(|| super::float_placement::stored_plain_object_row_frame_heights(table))
        };
        if let Some(rows) = &stored_rows {
            if !recomposed_rows.is_empty() {
                // 줄이 바뀐 행만 내용과 여백으로 계산한 높이를 유지한다.
                for (row, &height) in rows.iter().enumerate() {
                    if !recomposed_rows[row] {
                        row_heights[row] = hwpunit_to_px(height, self.dpi);
                    }
                }
            } else {
                row_heights =
                    storage.collect(rows.iter().map(|height| hwpunit_to_px(*height, self.dpi)))?;
            }
            // 옛 한 줄이 병합 칸에서 실제로 다시 나뉘면 저장 경계를
            // 먼저 복원한 뒤 모자란 높이만 병합의 마지막 행에 더한다.
            if !expanded_spans.is_empty() && rows.contains(&0) {
                for (start, span, needed) in expanded_spans {
                    let end = start + span;
                    let available = row_heights[start..end].iter().sum::<f64>()
                        + hwpunit_to_px(1, self.dpi) * table.inner_cell_spacing_hu(span) as f64;
                    if needed > available {
                        row_heights[end - 1] += needed - available;
                        expanded_stored_cell = true;
                    }
                }
            }
        } else if stored {
            if let Some(frame) = self.render_normalization.stored_opening_row_frame(table) {
                frame.apply_to(&mut row_heights, self.dpi);
            }
        }

        // 원본 HWP5의 첫 쪽 프레임은 측정·행 유닛·paint가 같은 행 원장으로 소비한다.
        if stored && (self.is_native_hwp5 || self.hwp5_origin_hwpx) {
            storage.bytes(0)?;
            crate::renderer::table_row_frame::project_first_rowspan_frame(
                table,
                &mut row_heights,
                &content_row_floor,
                &span_content_requirements,
                self.dpi,
            );
        }

        // 셀 간격 포함한 표 높이
        let cell_spacing = hwpunit_to_px(table.cell_spacing as i32, self.dpi);
        let raw_table_height: f64 =
            row_heights.iter().sum::<f64>() + cell_spacing * (row_count.saturating_sub(1) as f64);
        // TAC 표: common.height(표 속성 높이)를 상한으로 사용
        // 한컴은 TAC 표의 높이를 속성값으로 유지 (셀 콘텐츠 넘침은 클리핑)
        // 비-TAC 표: 셀 콘텐츠 기반 확장 유지 (행 분할 필요)
        let common_h = declared_table_body_height(table, self.dpi);
        // [Task #672] TAC 표 비례 축소 임계값 강화 — 작은 차이 (≤2%) 는 면제.
        //
        // 본질: 셀 콘텐츠 측정값과 common.height 의 미세한 불일치 (측정 오차
        // 또는 line_height 보정 부산물) 시 비례 축소가 셀 콘텐츠 클립을 발생.
        // 한컴 뷰어는 작은 차이를 비례 축소 안 함 (계획서.hwp 1.32% 차이 — 3 줄
        // 정상 표시). 2% 이상 차이는 사용자 의도 영역 (의도적 압축) 으로 간주
        // 하여 기존 동작 유지.
        //
        // 발동 영역 sweep 진단 (187 fixture): ≤2% 7 건 면제, ≥5% 11 건 그대로.
        const TAC_SHRINK_THRESHOLD_RATIO: f64 = 0.02;
        // [Issue #1835] 내용이 저장 높이를 크게(>1.5×) 초과하는 TAC 표는 비례 축소하지
        // 않는다 — 한글 2022 편집기 오라클(issue1835 fixture: common.height 를 1/1.8 로
        // 훼손한 4×3 표를 내용 높이로 확장, 후속 문단도 그만큼 아래로 흐름) 기준.
        // 외부 도구 생성/템플릿 값 채움으로 common.height 가 stale 한 문서에서 행이
        // 1/1.8 로 눌려 셀 텍스트가 겹치던 결함. 경미한 초과(2%~150%)는 종전대로
        // 속성 높이 유지(#672 한컴 정합 — 의도적 압축 존중).
        const TAC_SHRINK_MAX_OVERFLOW_RATIO: f64 = 1.5;
        // [#6030] 하한 합이 선언을 넘는 양을 이보다 작게만 키운다.
        // exam_eng 선택지 표는 행당 ~3px·합 ~20px. 거대 overfill 은 수백 px.
        const TAC_FLOOR_OVERFLOW_NOSHRINK_CAP_PX: f64 = 48.0;
        let shrink_threshold = (common_h * TAC_SHRINK_THRESHOLD_RATIO).max(1.0);
        // [편집 세션] TAC 비례 축소(아래 분기)는 저장 시점 형상 전용 보정이다 —
        // 편집으로 셀이 자란 성장분까지 선언높이로 눌러 다른 행의 몫을 잠식한다
        // (셀 Enter 재현: 표가 선언 높이에 고정된 채 행 경계만 위로 밀림).
        // 편집 세션은 실측을 신뢰한다.
        // 저장 글줄이 없는 셀은 현재 내용으로 재조판한다. 표/셀 선언의 수치 일치는
        // 내용 높이를 줄일 근거가 아니며 선언이 조금 달라도 같은 규칙을 적용한다.
        // 현재 프레임이 발행한 중첩 표와 뒤 글줄의 실제 높이도 이 계약에 포함한다.
        // 저장 형식과 무관하다: 저장 줄 없는 HWP5 TAC 표도 한/글 Print 는 재조판한
        // 내용 높이로 행을 키운다(docs#458 머리 행 61.0px, 선언 축소 시 48.1px 로 줄 유실).
        let reflowed_cell_rows = crate::renderer::composer::table_cells_have_no_stored_lines(table);
        // 저장 줄 없는 칸이 재조판으로 선언 행 높이보다 자란 양. 선언 표 높이는 저장 당시
        // 내용으로 확정된 값이라 이 성장분을 담지 않는다. 한/글은 그 행만 키우고 저장 줄이
        // 있는 다른 행을 줄여 흡수하지 않는다(36454139 1쪽: 두 줄로 재조판되는 칸 2개만큼
        // 표가 선언 483.5px 보다 약 20px 커지고 나머지 행은 선언 28.4px 그대로).
        // 그래서 이 성장분을 뺀 높이가 선언 안에 들면 비례 축소 대상이 아니다.
        // 같은 행별 선언은 성장 판정과 최종 측정 기록에서 모두 읽는다.
        // 전체 셀을 행마다 다시 찾지 않고 원본 셀의 한 순회에서 모은다.
        let mut baseline_declared_row_heights = storage.filled(row_heights.len(), 0.0f64)?;
        let mut rows_without_stored_lines = storage.filled(row_count, false)?;
        for cell in &table.cells {
            if cell.row_span != 1 {
                continue;
            }
            let row = usize::from(cell.row);
            if let Some(height) = baseline_declared_row_heights.get_mut(row) {
                *height = height.max(hwpunit_to_px(cell.height as i32, self.dpi));
            }
            if let Some(unstored) = rows_without_stored_lines.get_mut(row) {
                *unstored |= cell
                    .paragraphs
                    .iter()
                    .any(crate::renderer::para_has_no_stored_line_segs);
            }
        }
        let reflowed_row_growth: f64 = (0..row_count)
            .filter(|&r| rows_without_stored_lines[r])
            .map(|r| (row_heights[r] - baseline_declared_row_heights[r]).max(0.0))
            .sum();
        let table_height = if stored_rows.is_some() || expanded_stored_cell {
            // The source table's declared height predates a verified new line.
            // Do not compress that line or take its space from another row.
            raw_table_height
        } else if table.common.treat_as_char
            && (!self.session_edited || retain_stored_fitting)
            && !reflowed_cell_rows
            && common_h > 0.0
            && raw_table_height > common_h + shrink_threshold
            && raw_table_height - reflowed_row_growth > common_h + shrink_threshold
            && raw_table_height <= common_h * TAC_SHRINK_MAX_OVERFLOW_RATIO
        {
            // [#5748] 비례 축소가 '내용이 딱 맞는 행'까지 누르면 그 행의 글자가
            // 칸 클립에 잘린다(156682735 제목 셋째 줄 8.3px 잘림). 한글은 저장
            // 좌표에 여유가 있는 행에서만 부족분을 흡수한다 — 행별 하한을 저장
            // lineseg 내용 높이(pad_top + max(vertpos+vertsize) + pad_bottom)로
            // 잡고, 여유(slack) 비례로만 줄인다.
            // [#6030] 하한 합이 이미 선언을 넘는 형상(모든 행이 내용+여백으로
            // 꽉 참)은 균일 축소하지 않는다. 그 폴백은 하한 아래까지 눌러
            // 마지막 글줄을 clip 한다 (exam_eng 선택지 ① 1.3px, 심사서식
            // 반 줄 미만 초과). 한글은 그 행을 내용에 맞춰 키운다.
            let mut floors = storage.filled(row_count, 0.0f64)?;
            let mut reflowed_floor = false;
            for (cell_index, source_cell) in table.cells.iter().enumerate() {
                let cell = current_cell_frames.get(&cell_index).unwrap_or(source_cell);
                let r = cell.row as usize;
                if cell.row_span != 1 || r >= row_count || cell.paragraphs.is_empty() {
                    continue;
                }
                if cell
                    .paragraphs
                    .iter()
                    .any(crate::renderer::para_has_no_stored_line_segs)
                {
                    // [docs#926] 저장 줄 없는 칸은 현재 내용으로 재조판한다(위 `reflowed_cell_rows`
                    // 와 같은 규칙을 칸 단위로 적용). 표 전체가 그런 칸이면 위에서 이 축소 갈래를
                    // 타지 않으므로, 이 갈래에 오는 재조판 칸은 저장 칸과 섞인 표의 칸뿐이다.
                    // 그 칸의 재조판 내용 높이(2단계 실측, 상하 여백 포함)를 하한으로 둬서 선언
                    // 높이로 누르지 않는다. 종전에는 "저장분이 하나라도 있는 표" 조건 아래에서만
                    // 하한을 세웠는데, 그런 표는 이 갈래에 오는 표 전부라 하한이 한 번도 서지
                    // 않았다(36404364 3쪽: 가린 칸 3개가 두 줄로 재조판되는데 머리 행까지
                    // 35.1 → 29.5px 로 눌려 표가 선언 140.1px 에 갇혔다. 한/글은 약 174px).
                    let floor = content_row_floor[r].min(row_heights[r]);
                    if floor > floors[r] {
                        floors[r] = floor;
                    }
                    reflowed_floor = true;
                    continue;
                }
                let content_hu = cell
                    .paragraphs
                    .iter()
                    .flat_map(|p| p.line_segs.iter())
                    .map(|seg| i64::from(seg.vertical_pos) + i64::from(seg.line_height))
                    .max()
                    .unwrap_or(0);
                let pad =
                    hwpunit_to_px(cell.effective_vertical_padding_hu(&table.padding), self.dpi);
                // 저장 위치가 줄들을 구분하지 못하면 이미 측정한 내용 높이를 지킨다.
                // 한 줄짜리 extent를 쓰면 여러 줄이 꽉 찬 행까지 여유 공간으로 줄인다.
                let floor = if crate::renderer::cell_vpos_ladder_is_intact(&cell.paragraphs) {
                    hwpunit_to_px(content_hu as i32, self.dpi) + pad
                } else {
                    content_row_floor[r]
                }
                .min(row_heights[r]);
                if floor > floors[r] {
                    floors[r] = floor;
                }
            }
            let deficit = raw_table_height - common_h;
            let total_slack: f64 = row_heights
                .iter()
                .zip(floors.iter())
                .map(|(h, f)| (h - f).max(0.0))
                .sum();
            // 하한 합과 선언이 원본 HWPUNIT 로 같으면(줄 끝 5300 + 안 여백 282 = 선언 5582)
            // px 환산 오차만 남는다. 1 HWPUNIT 미만의 부족은 여유 부족이 아니다.
            let unit_px = self.dpi / 7200.0;
            if total_slack > 0.0 && deficit - total_slack < unit_px {
                let deficit = deficit.min(total_slack);
                for (h, f) in row_heights.iter_mut().zip(floors.iter()) {
                    let slack = (*h - f).max(0.0);
                    *h -= deficit * slack / total_slack;
                }
                // [#6124] 위 하한은 `row_span == 1` 셀만 본다 — 세로 병합 칸은
                // 여유가 무제한인 것처럼 취급돼 그 묶음이 내용 아래로 눌린다
                // (2737927 별표 1 8쪽: 4행 병합 평가방법 칸이 179.5 → 164.4px,
                // 내용은 여백까지 178.0px 이라 마지막 줄 "정정 필요함 **" 이
                // 칸 하단 괘선에 잘렸다). 배분 자체는 건드리지 않고, 눌린
                // 묶음만 마지막 걸침 행으로 되돌린다 — #6030 과 같은 손질로,
                // 한글은 이때 표를 선언보다 키운다.
                Self::restore_shrunk_merged_cells(
                    table,
                    row_count,
                    &mut row_heights,
                    cell_spacing,
                    self.dpi,
                );
                Self::reclaim_unmerged_row_slack_with_storage(
                    table,
                    &mut row_heights,
                    &floors,
                    cell_spacing,
                    self.dpi,
                    storage,
                )?;
                row_heights.iter().sum::<f64>() + cell_spacing * row_count.saturating_sub(1) as f64
            } else if deficit <= TAC_FLOOR_OVERFLOW_NOSHRINK_CAP_PX || reflowed_floor {
                // [docs#926] 재조판 칸이 하한을 세운 표도 균일 축소하지 않는다. 균일 축소는
                // 저장 줄의 낡은 내용이 선언을 크게 넘는 표의 종전 처리이고, 재조판 내용은
                // 한/글이 행을 키워 담는다(위 `reflowed_cell_rows`, docs#458 과 같은 규칙).
                // [#6030] 선택지·심사서식처럼 하한 합이 선언을 반 줄 미만으로
                // 넘는 표는 균일 축소하지 않는다. 거대 overfill 표는 종전
                // 비례 축소를 유지한다 (overflow_cell_baseline).
                raw_table_height
            } else {
                let scale = common_h / raw_table_height.max(0.5);
                for h in &mut row_heights {
                    *h *= scale;
                }
                // [#6124] 균일 축소도 같은 사각을 갖는다 — 세로 병합 묶음은
                // 행별 내용 하한에 잡히지 않아 내용 아래로 눌린다.
                Self::restore_shrunk_merged_cells(
                    table,
                    row_count,
                    &mut row_heights,
                    cell_spacing,
                    self.dpi,
                );
                row_heights.iter().sum::<f64>() + cell_spacing * row_count.saturating_sub(1) as f64
            }
        } else if !table.common.treat_as_char
            && common_h > 0.0
            && raw_table_height > common_h + 0.5
            // 경미 모순(≤5%)만 축소한다 — 쪽보다 큰 RowBreak 표(59043: raw/선언
            // 1.24)는 여러 쪽에 걸쳐야 하므로 단일쪽 선언 sz 가 권위일 수 없다.
            && raw_table_height <= common_h * 1.05
            // 행을 쪽 경계에서 나눈 원본의 개체 높이는 첫 조각의 높이다. 행 선언과의
            // 차이는 모순이 아니라 다음 쪽으로 넘어간 줄이다.
            && !crate::renderer::stored_float_anchor::stored_row_split_inside_cell(table)
            // 개체 높이가 행 경계에 정확히 떨어져도 첫 조각의 높이다(#7147). 뒤 행은 줄지
            // 않고 다음 쪽으로 넘어간다.
            && !(table.layout_page_break() != TablePageBreak::None
                && rows_close_at_height(
                    (0..row_count - 1).map(|row| declared_row_height_px(table, row, self.dpi)),
                    cell_spacing,
                    common_h,
                ))
            // 내용이 선언보다 키운 행이 앞에 있으면 실제 행 높이의 경계로 같은 판정을 한다
            // (문서 #134 25쪽: 두 줄 머리 행이 자란 37행 표의 저장 높이는 앞 36행의 높이다).
            && !(table.layout_page_break() != TablePageBreak::None
                && rows_close_at_height(
                    row_heights.iter().take(row_count - 1).copied(),
                    cell_spacing,
                    common_h,
                ))
            && {
                // [#5757] 비-TAC 표의 **선언끼리 모순** 축소: Σ셀선언(cellSz)이 표
                // 선언높이(hp:sz)를 넘는 문서에서 한글은 표 선언을 지킨다
                // (156739836 일러두기 3×3: Σ셀선언 981.8 > 표선언 966.2, 한 쪽에 통째
                // 배치. rhwp 는 983.7px 로 12.4px 넘겨 불필요한 쪽나눔 → 전 문서 +1쪽).
                // 이 표의 괘선 18 / 18.5 / 928.5 는 비례 축소와 마지막 행 회수를
                // 가르지 못한다(#8682 재측정).
                //
                // 콘텐츠가 선언을 밀어 키운 표(#5714 행 성장 축)는 건드리면 안 되므로,
                // 측정 합이 셀 선언 합을 사실상 넘지 않는 경우(성장분 ≤ 축소 임계)로
                // 한정한다 — 축소 근거가 측정이 아니라 문서의 선언 모순일 때만 발동.
                // 모순 폭도 1% 초과일 때만 인정한다 — 반올림 급(≤1%) 불일치는 정상
                // 저장 문서에도 흔해, 발동하면 knife-edge 조판 핀이 깨진다
                // (59043 쪽수 핀 5건 실측). 156739836 은 1.61% 로 발동한다.
                let mut per_row = storage.filled( row_count, 0.0f64)?;
                for cell in &table.cells {
                    if cell.row_span == 1
                        && (cell.row as usize) < row_count
                        && cell.height < 0x8000_0000
                    {
                        let h = hwpunit_to_px(cell.height as i32, self.dpi);
                        if h > per_row[cell.row as usize] {
                            per_row[cell.row as usize] = h;
                        }
                    }
                }
                let declared_rows_sum: f64 = per_row.iter().sum::<f64>()
                    + cell_spacing * (row_count.saturating_sub(1) as f64);
                let fire = declared_rows_sum > common_h * 1.01
                    && per_row.iter().all(|h| *h > 0.0)
                    && raw_table_height - declared_rows_sum <= shrink_threshold;
                if fire && std::env::var("RHWP_DIAG_5757").is_ok() {
                    eprintln!(
                        "DIAG5757 fire rows={row_count} common={common_h:.1} declared={declared_rows_sum:.1} raw={raw_table_height:.1} wrap={:?} pb={:?}",
                        table.common.text_wrap, table.layout_page_break(),
                    );
                }
                fire
            }
        {
            // [#8682] 마지막 행의 빈 공간이 초과분을 담으면 앞 행은 저장 선언 그대로 둔다.
            // 별지 서식 1쪽 7행 표: 선언 794.9 > 표 선언 782.5, 한/글 괘선은 앞 6행이 선언대로이고
            // 마지막 행만 372.8 → 360.5 로 줄어든다. 비례 축소는 저장 행 경계를 위로 끌어 표 안
            // 글이 아래로 갈수록 어긋난다. 회수를 입증하지 못한 표만 종전대로 비례 축소한다.
            if let Some(tail) = crate::renderer::table_row_frame::declared_tail_row_height(
                table,
                &row_heights,
                cell_spacing,
                self.dpi,
            ) {
                row_heights[row_count - 1] = tail;
            } else {
                let scale = common_h / raw_table_height;
                for h in &mut row_heights {
                    *h *= scale;
                }
            }
            common_h
        } else if !table.common.treat_as_char
            && !crate::renderer::float_placement::reflow_table_uses_row_height_constraints(table)
            // [#9005] 숨긴 안내문을 담아 잰 표 선언은 최소 높이가 아니다.
            && !table.stored_size_includes_hidden_guide()
            && common_h > 0.0
            && raw_table_height > 0.0
            && common_h > raw_table_height + 0.5
            && {
                // stale-min 셀 판별: 셀 선언높이(cellSz) 합이 표 선언높이의 절반
                // 미만인 생성계 문서에서만 발동 (정상 저장 문서는 Σ셀선언 ≈ 표선언
                // 이라 무해 — 전역 발동 시 콘텐츠<선언 표가 광역 팽창, 163쪽 회귀).
                let mut per_row = storage.filled(row_count, 0.0f64)?;
                for cell in &table.cells {
                    if cell.row_span == 1
                        && (cell.row as usize) < row_count
                        && cell.height < 0x80000000
                    {
                        let h = hwpunit_to_px(cell.height as i32, self.dpi);
                        if h > per_row[cell.row as usize] {
                            per_row[cell.row as usize] = h;
                        }
                    }
                }
                let declared_rows_sum: f64 = per_row.iter().sum::<f64>()
                    + cell_spacing * (row_count.saturating_sub(1) as f64);
                // [#2195] stale-min(x0.5) 한정을 일반 발동으로 완화 — 한글은 콘텐츠가
                // 선언보다 작아도 표 선언높이를 유지한다 (80168 pi=419). #2070 당시 전면
                // 발동의 163쪽 폭발은 타 축 미정합 상태의 결과.
                //
                // [#7418] 단, 칸 선언(cellSz)이 **모든 행을 이미 담고 있으면**(내용이 어느 행도
                // 키우지 않았으면) 칸 선언이 권위다 — 표 선언은 낡은 값이다. `70833`(전기안전관리법
                // 규제영향분석서) `pi=79` 는 칸 선언 행합 159.2px 가 내용을 담고 표 선언만 823.8px 인데,
                // 한/글 2020 정본의 괘선은 34.8·31.2·31.0·31.0·31.0px(합 159px)로 칸 선언 그대로다.
                // 80168 `pi=354` 는 칸 선언이 284HU 로 내용보다 작아(행이 내용으로 자람) 종전대로
                // 표 선언을 따른다.
                let content_grew_rows = raw_table_height > declared_rows_sum + 0.5;
                content_grew_rows
                    && (declared_rows_sum < common_h * 0.5 || raw_table_height + 0.5 < common_h)
            }
        {
            // [#2070] 비-TAC 표는 선언 표높이(size.height)가 최소 높이다 — 한글은
            // max(선언, 콘텐츠)로 배치한다 (80168 pi=354/357/362 조문 표 오라클:
            // 콘텐츠 154.2px 인 세 표를 각각 선언 211.8/192.6, 콘텐츠 212.4 로 렌더).
            // 셀 선언높이(cellSz=284HU)가 stale-min 인 생성계 문서에서 표 선언높이가
            // 권위. 엇갈린 병합 칸 사이로 높이를 닫을 수 있으면 그 경계를 사용한다.
            if !crate::renderer::table_row_frame::fit_staggered_rowspan_height(
                table,
                &mut row_heights,
                common_h - raw_table_height,
            ) && !crate::renderer::table_row_frame::fit_square_child_rows_to_declared_height(
                table,
                &mut row_heights,
                self.dpi,
            ) {
                let scale = common_h / raw_table_height;
                for h in &mut row_heights {
                    *h *= scale;
                }
            }
            common_h
        } else {
            raw_table_height
        };

        // 저장 줄 없는 그림 셀은 위에서 확정한 줄 구성으로 실제 그림을 그린다.
        // 낡은 common.height로 다시 줄이면 마지막 그림이 셀 clip에 잘리고,
        // 뒤 내용의 예약 높이도 부족해진다. 같은 점유 높이를 최종 행에도 보존한다.
        let mut restored_picture_row = false;
        for (height, floor) in row_heights.iter_mut().zip(reflow_picture_row_floor) {
            if *height < floor {
                *height = floor;
                restored_picture_row = true;
            }
        }
        let table_height = if restored_picture_row {
            row_heights.iter().sum::<f64>() + cell_spacing * row_count.saturating_sub(1) as f64
        } else {
            table_height
        };

        // 누적 행 높이 계산 (이진 탐색용)
        let mut cumulative_heights = storage.filled(row_count + 1, 0.0f64)?;
        for (i, &h) in row_heights.iter().enumerate() {
            let cs_i = if i > 0 { cell_spacing } else { 0.0 };
            cumulative_heights[i + 1] = cumulative_heights[i] + h + cs_i;
        }

        // 캡션 높이 계산 (Left/Right 캡션은 표 높이에 영향 없음)
        let is_lr_caption = table.caption.as_ref().map_or(false, |c| {
            use crate::model::shape::CaptionDirection;
            matches!(
                c.direction,
                CaptionDirection::Left | CaptionDirection::Right
            )
        });
        let caption_height = if is_lr_caption {
            0.0
        } else {
            self.measure_caption_with_storage(&table.caption, styles, storage)?
        };
        let caption_spacing = if is_lr_caption {
            0.0
        } else {
            table
                .caption
                .as_ref()
                .map(|c| hwpunit_to_px(c.spacing as i32, self.dpi))
                .unwrap_or(0.0)
        };

        // 총 높이 = 표 높이 + 캡션 높이 + 캡션-표 간격
        let mut total_height = table_height
            + hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi)
            + caption_height
            + if caption_height > 0.0 {
                caption_spacing
            } else {
                0.0
            };

        // 셀 단위 분할용 상세 측정 (모든 셀, row_span > 1 포함)
        // 상세 줄 원장도 행 높이를 만든 현재 프레임을 사용한다. 원본 문단으로
        // 성장분을 다시 계산하면 이미 포함한 중첩 본체가 두 번 더해진다.
        let mut measured_frame_paragraphs =
            std::collections::HashMap::<usize, Vec<Paragraph>>::new();
        let mut measured_cells = {
            storage.try_collect(table
                .cells
                .iter()
                .enumerate()
                .filter(|(_, cell)| (cell.row as usize) < row_count)
                .map(|(cell_index, cell)| -> Result<_,S::Error> {
                    let cell = current_cell_frames.get(&cell_index).unwrap_or(cell);

                    // [#1809] aim 직접 분기 → 단일 출처 통일 (위 2-c단계와 동일 근거)
                    let eff_pad = cell.effective_padding(&table.padding);
                    let pad_top = hwpunit_to_px(eff_pad.top as i32, self.dpi);
                    let pad_bottom = hwpunit_to_px(eff_pad.bottom as i32, self.dpi);

                    let inner_width = crate::renderer::composer::cell_inner_text_width(
                        measured_cell_width_px(cell_index, cell),
                        hwpunit_to_px(eff_pad.left as i32, self.dpi),
                        hwpunit_to_px(eff_pad.right as i32, self.dpi), self.dpi,
                    );
                    let mut reflowed_nested_unit_count = 0usize;
                    let mut line_heights = Vec::new();
                    let mut reflow_block_extra_height = 0.0;
                    let mut para_line_counts = Vec::new();
                    let para_count = cell.paragraphs.len();
                    let reflow_block_hosts = cell.text_direction == 0
                        && cell.paragraphs.iter().all(crate::renderer::para_has_no_stored_line_segs)
                        && cell.paragraphs.iter().any(|p| {
                            crate::renderer::float_placement::reflow_block_table_host_occupied_height(p, 0.0, 0.0).is_some()
                        })
                        && cell.paragraphs.iter().all(|p| {
                            !p.controls.iter().any(|c| matches!(c, Control::Table(_)))
                                || crate::renderer::float_placement::reflow_block_table_host_occupied_height(p, 0.0, 0.0).is_some()
                        });

                    for (pi, p) in cell.paragraphs.iter().enumerate() {
                        let line_start = line_heights.len();
                        if let Some(&Some(height)) = single_line_cut_heights.get(cell_index) {
                            storage.push(&mut line_heights, height)?;
                            storage.push(&mut para_line_counts, 1)?;
                            continue;
                        }
                        let mut comp =
                            crate::renderer::composer::compose_paragraph_in_context_with_storage(p, styles, storage)?;
                        // 상세 컷 원장도 행 높이와 실제 배치가 사용한 셀 너비에서 합성한다.
                        // 저장 줄 없는 HWP5를 단일 줄로 세면 분할 가능한 첫 행을 통째 이월한다.
                        if cell.text_direction == 0
                            && !self.stored_geometry_policy.preserve_hwp3_origins
                            && crate::renderer::para_has_no_stored_line_segs(p)
                        {
                            crate::renderer::composer::recompose_cell_lines_with_nested_tables_with_storage(
                                &mut comp, p, inner_width, styles, self.dpi,
                                self.stored_geometry_policy, self.is_native_hwp5,
                                &self.single_line_overflow_cache,
                                cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                                |nested| -> Result<_,S::Error> {

                                    let stretch = self.render_normalization.nested_table_width_scale(nested);
                                    let measured = self.measure_table_impl_with_storage(nested, 0, 0, styles, depth + 1, stretch, storage)?;
    Ok(measured.total_height - measured.caption_height)
}, storage)?;
                            if comp.frame_owns_multiple_inline_tables() {
                                reflowed_nested_unit_count = reflowed_nested_unit_count.max(comp.lines.len());
                            }
                        }
                        let frame_paragraph = comp.paragraph_with_frame_geometry_with_storage(p, storage)?;
                        if let std::borrow::Cow::Owned(ref paragraph) = frame_paragraph {
                            if !measured_frame_paragraphs.contains_key(&cell_index){
 storage.reserve_map(&mut measured_frame_paragraphs,1)?;
 let copied=crate::storage::try_clone(&cell.paragraphs,storage)?;measured_frame_paragraphs.insert(cell_index,copied);}
 measured_frame_paragraphs.get_mut(&cell_index).unwrap()[pi]=storage.clone_paragraph(paragraph)?;
                        }
                        let p = frame_paragraph.as_ref();
                        let para_style = styles.para_styles.get(p.para_shape_id as usize);
                        let is_last_para = pi + 1 == para_count;
                        // compute_cell_line_ranges와 동일 규칙:
                        // 첫 문단은 spacing_before 없음, 마지막 문단은 spacing_after 없음
                        let spacing_before = crate::renderer::cell_paragraph_spacing::occupied_cell_before(
                            table, cell, p, pi, styles, self.dpi,
                        );
                        let spacing_after = if !is_last_para {
                            para_style.map(|s| s.spacing_after).unwrap_or(0.0)
                        } else {
                            0.0
                        };
                        // LINE_SEG의 line_height에 이미 중첩 표 높이가 반영되어 있으므로
                        // 별도 추가 줄로 넣으면 이중 계산됨
                        if let Some(height) = self.unstored_picture_advance_px(cell, pi, styles) {
                            storage.push(&mut line_heights, height)?;
                            storage.push(&mut para_line_counts, 1)?;
                        } else if comp.lines.is_empty() {
                            let h = crate::renderer::tac_object_stack_cell_para_height_px_with_storage(
                                p,
                                self.dpi,
                                Some(inner_width),
                                styles,
                                para_style,
                                is_last_para,
                                storage,
                            )?
                            .unwrap_or_else(|| hwpunit_to_px(400, self.dpi));
                            storage.push(&mut line_heights, spacing_before + h + spacing_after)?;
                            storage.push(&mut para_line_counts, 1)?;
                        } else {
                            let cell_ls_val = para_style.map(|s| s.line_spacing).unwrap_or(160.0);
                            let cell_ls_type = para_style
                                .map(|s| s.line_spacing_type)
                                .unwrap_or(crate::model::style::LineSpacingType::Percent);
                            // [Issue #1842] 부재 LINE_SEG 셀 → em(max_fs), max_fs*ls% 팽창 방지.
                            let synthetic_line = p.line_segs.is_empty()
                                && !p.text.is_empty()
                                && matches!(table.layout_page_break(), TablePageBreak::CellBreak);
                            let line_count = comp.lines.len();
                            for (li, line) in comp.lines.iter().enumerate() {
                                if skip_same_vertpos_composed_fragment(&p.line_segs, line_count, li)
                                {
                                    storage.push(&mut line_heights, 0.0)?;
                                    continue;
                                }
                                let guide_height = if !self.session_edited && !self.is_hwp3_variant {
                                    crate::renderer::stored_picture_guide_line_height_px(p, &comp, li, self.dpi)
                                } else {
                                    None
                                };
                                let raw_lh = guide_height.unwrap_or_else(|| hwpunit_to_px(line.line_height, self.dpi));
                                let max_fs = line
                                    .runs
                                    .iter()
                                    .map(|r| {
                                        styles
                                            .char_styles
                                            .get(r.char_style_id as usize)
                                            .map(|cs| cs.font_size)
                                            .unwrap_or(0.0)
                                    })
                                    .fold(0.0f64, f64::max);
                                // 셀의 마지막 줄(마지막 문단의 마지막 줄)은 ls 제외
                                let is_cell_last_line = is_last_para
                                    && is_last_visual_line_for_cell_height(
                                        &p.line_segs,
                                        line_count,
                                        li,
                                    );
                                // [#2169] NO_LS 순수 빈 문단 — char shape fs 폴백.
                                let max_fs = if max_fs <= 0.0
                                    && crate::renderer::para_has_no_stored_line_segs(p)
                                    && p.controls.is_empty()
                                {
                                    p.char_shapes
                                        .first()
                                        .and_then(|cs| {
                                            styles.char_styles.get(cs.char_shape_id as usize)
                                        })
                                        .map(|cs| cs.font_size)
                                        .unwrap_or(0.0)
                                } else {
                                    max_fs
                                };
                                // [#2112] 실저장 LINE_SEG(비합성) 보유 문단은 저장 줄높이
                                // 신뢰 (위 999/1277 사이트와 동일 원칙).
                                // [#2150/#2169] NO_LS 셀 마지막 줄 = em (한글 공식).
                                let h = if p.line_segs.iter().any(|ls| ls.tag & 0x8000_0000 == 0) {
                                    raw_lh
                                } else {
                                    crate::renderer::corrected_line_height_for_variant_synthetic(
                                        raw_lh,
                                        max_fs,
                                        cell_ls_type,
                                        cell_ls_val,
                                        // [#2070] NO_LS 단일 문단·단일 줄 셀 = em.
                                        synthetic_line
                                            || (crate::renderer::para_has_no_stored_line_segs(p)
                                                && is_cell_last_line),
                                    )
                                };
                                let ls = hwpunit_to_px(line.line_spacing, self.dpi);
                                let mut line_h = if !is_cell_last_line { h + ls } else { h };
                                if li == 0 {
                                    line_h += spacing_before;
                                }
                                if li == line_count - 1 {
                                    line_h += spacing_after;
                                }
                                storage.push(&mut line_heights, line_h)?;
                            }
                            if let Some(extent) =
                                object_only_tac_picture_line_extent_px(p, self.dpi)
                            {
                                line_heights.truncate(line_start);
                                storage.push(&mut line_heights, extent)?;
                                storage.push(&mut para_line_counts, 1)?;
                            } else {
                                storage.push(&mut para_line_counts, line_count)?;
                            }
                        }
                        if reflow_block_hosts {
                            let line_height: f64 = line_heights[line_start..].iter().sum();
                            let nested_height = unabsorbed_height(cell_index, pi, std::slice::from_ref(p))?;
                            if let Some(occupied) = crate::renderer::float_placement::reflow_block_table_host_flow_height(
                                p, styles, self.dpi, line_height - spacing_before - spacing_after, nested_height,
                            ) {
                                // These are text-line metrics, not recursive child cuts.
                                // Preserve their line ownership; the complete extent includes
                                // the union with the block. Child reservation consumes CellUnit.
                                reflow_block_extra_height += occupied
                                    - (line_height - spacing_before - spacing_after);
                            }
                        }
                    }

                    let line_sum: f64 = line_heights.iter().sum();

                    // 셀에 중첩 표가 있으면 LINE_SEG가 실제 높이를 반영하지 못함
                    let has_nested_table = cell
                        .paragraphs
                        .iter()
                        .any(|p| p.controls.iter().any(|c| matches!(c, Control::Table(_))));

                    // [Task #1073] cell_units 의 per-중첩행 분해 조건과 동일:
                    // 텍스트 없는 문단(line_segs 합성 줄 0) + 단일 중첩 표 + 2행 이상.
                    let nested_split_row_count = cell
                        .paragraphs
                        .iter()
                        .filter_map(|p| {
let mut tables=p.controls.iter().filter_map(|c| match c{Control::Table(t)=>Some(t.as_ref()),_=>None});
 let first=tables.next();
 if p.text.trim().is_empty() && tables.next().is_none(){first.filter(|table|table.row_count>=2).map(|table|table.row_count as usize)}else{None}
                        })
                        .next()
                        .unwrap_or(0)
                        .max(reflowed_nested_unit_count);
    let deferrable_top_and_bottom_picture = !line_heights.is_empty()
                        && cell.paragraphs.iter().any(|p| {
                            p.controls.iter().any(|c| {
                                matches!(c, Control::Picture(pic)
                                    if crate::renderer::float_placement::is_para_topbottom_float(&pic.common))
                            })
                        });
    Ok(MeasuredCell {
                        row: cell.row as usize,
                        col: cell.col as usize,
                        row_span: cell.row_span as usize,
                        padding_top: pad_top,
                        padding_bottom: pad_bottom,
                        content_width: inner_width,
                        line_heights,
                        total_content_height: line_sum + reflow_block_extra_height,
                        para_line_counts,
                        has_nested_table,
                        nested_split_row_count,
                        deferrable_top_and_bottom_picture,
                    })
}))?
        };

        // 측정 순서는 원본과 같고 범위 밖 행만 빠진다. 좌표가 오름차순이고
        // 빠진 칸이 없으면 두 보정 단계 모두 원본 인덱스를 그대로 쓸 수 있다.
        // 요청별 예산을 적용할 때는 기존 좌표 색인의 할당 비용을 유지한다.
        let ordered = S::UNBOUNDED
            && measured_cells.len() == table.cells.len()
            && table
                .cells
                .windows(2)
                .all(|pair| (pair[0].row, pair[0].col) < (pair[1].row, pair[1].col));
        let mut cell_at = std::collections::HashMap::new();
        if !ordered {
            // 중복 좌표에서는 기존 선형 탐색처럼 첫 번째 칸을 택한다.
            storage.reserve_map(&mut cell_at, table.cells.len())?;
            for (index, cell) in table.cells.iter().enumerate() {
                cell_at
                    .entry((cell.row as usize, cell.col as usize))
                    .or_insert(index);
            }
        }
        let source_index = |index: usize, mc: &MeasuredCell| {
            if ordered {
                Some(index)
            } else {
                cell_at.get(&(mc.row, mc.col)).copied()
            }
        };

        // 중첩 표 셀: 실제 중첩 표 높이를 재귀 측정하여 total_content_height 보정
        for (index, mc) in measured_cells.iter_mut().enumerate() {
            if mc.has_nested_table {
                let Some(cell_index) = source_index(index, mc) else {
                    continue;
                };
                let cell = &table.cells[cell_index];
                let mc_cell_w = measured_cell_width_px(cell_index, cell);
                let frame_paragraphs = measured_frame_paragraphs
                    .get(&cell_index)
                    .map_or(cell.paragraphs.as_slice(), Vec::as_slice);
                // 저장 vpos 사다리가 붕괴한 셀(둘째 이후 문단이 전부 vpos=0)은 max
                // 합성이 성립하지 않는다 — para_top 이 전부 0 이 되어 nested_bottom 이
                // "가장 큰 중첩 표 하나"로 축소되고 텍스트 줄높이를 통째로 가린다.
                // 그 경우 줄높이 누적합 + 미흡수 중첩 표 합으로 가산한다.
                //
                let all_no_ls = cell
                    .paragraphs
                    .iter()
                    .all(crate::renderer::para_has_no_stored_line_segs);
                let ladder_collapsed =
                    !all_no_ls && !crate::renderer::cell_vpos_ladder_is_intact(&cell.paragraphs);
                let reflow_block_hosts = all_no_ls && cell.text_direction == 0
                    && cell.paragraphs.iter().any(|p| {
                        crate::renderer::float_placement::reflow_block_table_host_occupied_height(p, 0.0, 0.0).is_some()
                    })
                    && cell.paragraphs.iter().all(|p| {
                        !p.controls.iter().any(|c| matches!(c, Control::Table(_)))
                            || crate::renderer::float_placement::reflow_block_table_host_occupied_height(p, 0.0, 0.0).is_some()
                    });
                mc.total_content_height = if let Some(flow) =
                    self.cell_stored_block_flow_with_storage(cell, styles, depth, storage)?
                {
                    flow.bottom
                } else if !self.session_edited
                    && (self.is_native_hwp5 || self.hwpx_stored_layout)
                    && !self.render_normalization.cell_frame_reflowed(table, cell)
                    && table_wrapper::unstored_tac_wrapper_shares_anchor_line(table, cell)
                {
                    // 행 높이와 상세 컷 원장 모두 같은 원점의 합집합을 소비한다.
                    // 실제 저장 줄과 다음 문단을 삭제하거나 선언 높이에 맞춰 자르지 않는다.
                    mc.total_content_height.max(
                        unabsorbed_height(cell_index, 0, frame_paragraphs)?
                            + self.outgrown_absorbed_nested_tables_height_with_storage(
                                frame_paragraphs,
                                styles,
                                depth,
                                storage,
                            )?,
                    )
                } else if reflow_block_hosts {
                    mc.total_content_height
                } else if ladder_collapsed || all_no_ls {
                    mc.total_content_height
                        + unabsorbed_height(cell_index, 0, frame_paragraphs)?
                        + self.outgrown_absorbed_nested_tables_height_with_storage(
                            frame_paragraphs,
                            styles,
                            depth,
                            storage,
                        )?
                } else {
                    let nested_bottom = self.cell_nested_controls_bottom_with_storage(
                        table, cell, styles, depth, mc_cell_w, storage,
                    )?;
                    nested_bottom.max(mc.total_content_height)
                };
            }
        }
        for (index, mc) in measured_cells.iter_mut().enumerate() {
            let Some(cell_index) = source_index(index, mc) else {
                continue;
            };
            let cell = &table.cells[cell_index];
            // 문단별 흐름 높이는 이 칸의 줄 원장(문단별 줄 수로 묶은 줄 높이)이다.
            let mut para_flow_heights = Vec::new();
            let mut line_start = 0usize;
            for &count in &mc.para_line_counts {
                let end = (line_start + count).min(mc.line_heights.len());
                storage.push(
                    &mut para_flow_heights,
                    mc.line_heights[line_start..end].iter().sum::<f64>(),
                )?;
                line_start = end;
            }
            let wrap_bottom = self.cell_wrap_objects_bottom_height(
                &cell.paragraphs,
                styles,
                Some(&para_flow_heights),
            );
            mc.total_content_height = mc.total_content_height.max(wrap_bottom);
            if let Some(flow) = (self.is_native_hwp5 || self.hwpx_stored_layout)
                .then(|| self.section_column_spacing_hu.get())
                .flatten()
                .and_then(|spacing| {
                    crate::renderer::float_placement::stored_single_column_cell_flow(
                        &cell.paragraphs,
                        spacing,
                    )
                })
            {
                mc.line_heights = storage.collect(
                    flow.line_advances_hu()
                        .into_iter()
                        .map(|(_, _, advance)| hwpunit_to_px(advance, self.dpi)),
                )?;
                mc.total_content_height = hwpunit_to_px(flow.content_end_hu, self.dpi);
            }
        }

        let mut row_frame_heights = self.reflow_cell_frame_rows_with_storage(
            table,
            styles,
            depth,
            &row_heights,
            &measured_cells,
            storage,
        )?;
        // Preserve the new row geometry through the complete-table paint
        // path, which otherwise accepts the old closed row frame again.
        if row_frame_heights.is_none() && expanded_stored_cell {
            row_frame_heights = Some(storage.collect(row_heights.iter().copied())?);
        }
        if let Some(frames) = row_frame_heights.as_ref() {
            for (row, &height) in frames.iter().enumerate() {
                let growth = (height - row_heights[row]).max(0.0);
                row_heights[row] += growth;
                total_height += growth;
                for end in &mut cumulative_heights[row + 1..] {
                    *end += growth;
                }
            }
        }
        let (row_block_start, row_block_end) =
            compute_row_blocks_with_storage(table, row_heights.len(), storage)?;
        if std::env::var("RHWP_DIAG_MEASURED_TABLE").is_ok_and(|filter| {
            filter == "all"
                || filter
                    .split(',')
                    .any(|id| id.parse::<u32>() == Ok(table.common.instance_id))
        }) {
            eprintln!("MEASURED_TABLE id={} depth={depth} total={total_height} rows={row_heights:?} frames={row_frame_heights:?} reflowed={}", table.common.instance_id, self.render_normalization.table_text_reflowed(table));
        }
        Ok(MeasuredTable {
            para_index,
            control_index,
            total_height,
            row_heights,
            baseline_row_heights: None,
            baseline_declared_row_heights,
            row_frame_heights,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height,
            cell_spacing,
            cumulative_heights,
            repeat_header: table.repeat_header,
            has_header_cells: table
                .cells
                .iter()
                .filter(|c| c.row == 0)
                .any(|c| c.is_header),
            cells: measured_cells,
            page_break: table.layout_page_break(),
            row_block_start,
            row_block_end,
        })
    }

    /// 칸을 편집한 표의 행을 저장 격자의 제약으로 다시 푼다. 표 높이는 쪽 나누기 뒤에 고치므로
    /// 아직 편집 전 값일 수 있다. 이때는 직전 행이 높이 0인 행까지 그 높이에 맞았는지 본다.
    fn edited_sparse_rows(
        &self,
        now: &MeasuredTable,
        prev: &MeasuredTable,
        table: &Table,
    ) -> Option<Vec<i32>> {
        use super::float_placement::{solve_sparse_text_rows, sparse_text_rows, SparseTextRows};
        if !self.is_native_hwp5
            || self.is_hwp3_variant
            || !table.has_edited_cell_lines()
            || self.render_normalization.table_text_reflowed(table)
        {
            return None;
        }
        // 저장 줄보다 많은 줄로 그리는 칸은 저장 줄로 높이를 알 수 없다.
        for (measured, cell) in now.cells.iter().zip(&table.cells) {
            let stored: usize = cell.paragraphs.iter().map(|p| p.line_segs.len()).sum();
            if measured.line_heights.len() > stored {
                return None;
            }
        }
        if let Some(SparseTextRows::Closed(rows)) = sparse_text_rows(table) {
            return Some(rows);
        }
        let before = prev.row_heights.iter().sum::<f64>() / hwpunit_to_px(1, self.dpi);
        let closed = (before.round() as i64 - i64::from(table.common.height)).abs() <= 1;
        if !closed || !prev.row_heights.contains(&0.0) {
            return None;
        }
        let rows = solve_sparse_text_rows(table)?;
        Some(rows.into_iter().map(|height| height as i32).collect())
    }

    /// [편집 세션] 재측정 행 높이에 로드 시점 배분을 행별 하한으로 적용한다.
    ///
    /// 편집기의 행 배분은 선언 높이 비례 팽창이라, 한 셀이 자라면 다른 행의
    /// 몫을 잠식해 행 경계가 위로 밀린다. 한글은 편집한 행만 키우고 나머지
    /// 행의 저장 배분을 보존한다.
    fn floor_rows_to_prev(&self, mt: &mut MeasuredTable, prev: &MeasuredTable, table: &Table) {
        match self.floor_rows_to_prev_with_storage(mt, prev, table, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn floor_rows_to_prev_with_storage<S: crate::storage::Storage>(
        &self,
        mt: &mut MeasuredTable,
        prev: &MeasuredTable,
        table: &Table,
        storage: &S,
    ) -> Result<(), S::Error> {
        // 저장 격자의 제약은 편집하지 않은 행의 높이도 지키므로 하한이 필요 없다. 하한을 쓰면
        // 병합 칸이 줄어든 뒤에도 옛 배분이 남아 다시 연 문서와 행이 달라진다 (#9566).
        if let Some(rows) = self.edited_sparse_rows(mt, prev, table) {
            let mut end = 0.0;
            let ends = storage.collect(std::iter::once(0.0).chain(rows.iter().map(|&row| {
                end += hwpunit_to_px(row, self.dpi);
                end
            })))?;
            let outside = mt.total_height - mt.cumulative_heights.last().copied().unwrap_or(0.0);
            mt.total_height = ends[rows.len()] + outside;
            mt.cumulative_heights = ends;
            mt.row_heights =
                storage.collect(rows.iter().map(|&row| hwpunit_to_px(row, self.dpi)))?;
            return Ok(());
        }
        // 하한 기준은 직전 측정이 아니라 **로드 시점 배분**이다 — 직전 측정을
        // 기준으로 삼으면 편집으로 커진 행이 undo/삭제 뒤에도 하한에 걸려
        // 되돌아오지 못한다(셀 끝 Enter 4회 → 역병합 4회: 표가 커진 채 잔존,
        // 하단 문구·개체가 페이지 밖으로 밀려 소실). baseline 체인은 최초
        // (비편집) 측정의 배분을 편집하지 않은 행에 계속 적용한다.
        let baseline = prev
            .baseline_row_heights
            .as_ref()
            .unwrap_or(&prev.row_heights);
        if baseline.len() != mt.row_heights.len() {
            return Ok(());
        }
        let mut baseline = crate::storage::try_clone(baseline, storage)?;
        // 하한은 편집하지 않은 행의 로드 배분을 지키는 값이다. 편집으로 행 선언을 줄인 행은
        // 줄인 만큼 하한도 낮춰야 화면이 새 선언을 따른다. 낮추지 않으면 로드 높이에 묶여
        // 다시 열기 전까지 줄어들지 않는다.
        let declared_now = std::mem::replace(
            &mut mt.baseline_declared_row_heights,
            crate::storage::try_clone(&prev.baseline_declared_row_heights, storage)?,
        );
        let declared_shrink = |row: usize| match (
            prev.baseline_declared_row_heights.get(row),
            declared_now.get(row),
        ) {
            (Some(before), Some(now)) => (before - now).max(0.0),
            _ => 0.0,
        };
        // 좁은 병합 셀을 저장하고 다시 열면 여러 줄의 높이가 로드 하한에 들어 있다.
        // 가로 여백 등을 바꿔 실제 줄 수가 줄면 셀의 선언 높이는 그대로여도
        // 그 행의 하한을 낮춰야 한다. 그렇지 않으면 다음 표만 위로 올라간다 (#9566).
        if self.is_native_hwp5
            && mt.cells.len() == prev.cells.len()
            && mt.cells.len() == table.cells.len()
            && reflowable_merged_text_table(table)
            && mt.cells.iter().zip(&prev.cells).all(|(now, old)| {
                (now.row, now.col, now.row_span) == (old.row, old.col, old.row_span)
            })
        {
            for ((now, old), cell) in mt.cells.iter().zip(&prev.cells).zip(&table.cells) {
                if now.row_span > 1
                    && now.content_width > old.content_width
                    && now.line_heights.len() < old.line_heights.len()
                    && now.total_content_height < old.total_content_height
                    && cell.paragraphs.iter().any(|p| p.cell_lines_edited)
                {
                    for (row, floor) in baseline
                        .iter_mut()
                        .enumerate()
                        .skip(now.row)
                        .take(now.row_span)
                    {
                        // 선언을 함께 줄인 경우 아래에서 같은 양을 두 번 빼지 않는다.
                        *floor = floor.min(mt.row_heights[row] + declared_shrink(row));
                    }
                }
            }
        }
        let mut changed = false;
        for (row, (h, b)) in mt.row_heights.iter_mut().zip(baseline.iter()).enumerate() {
            let floor = b - declared_shrink(row);
            if *h + 0.05 < floor {
                *h = floor;
                changed = true;
            }
        }
        mt.baseline_row_heights = Some(baseline);
        if !changed {
            return Ok(());
        }
        let cell_spacing = hwpunit_to_px(table.cell_spacing as i32, self.dpi);
        let row_count = mt.row_heights.len();
        let mut cumulative = storage.filled(row_count + 1, 0.0f64)?;
        for (i, &h) in mt.row_heights.iter().enumerate() {
            let cs_i = if i > 0 { cell_spacing } else { 0.0 };
            cumulative[i + 1] = cumulative[i] + h + cs_i;
        }
        let new_rows_total = cumulative[row_count];
        let old_rows_total = mt
            .cumulative_heights
            .last()
            .copied()
            .unwrap_or(mt.total_height);
        mt.total_height += new_rows_total - old_rows_total;
        mt.cumulative_heights = cumulative;

        Ok(())
    }

    /// Re-measure a section whose paragraph invalidation scope is unavailable.
    ///
    /// Table validity belongs to the section/paragraph measurement owner, not
    /// to source `Table`. A full-dirty section therefore measures every table.
    pub fn measure_section_incremental(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        prev_measured: &MeasuredSection,
        column_width_px: Option<f64>,
    ) -> MeasuredSection {
        match self.measure_section_incremental_with_storage(
            paragraphs,
            composed,
            styles,
            prev_measured,
            column_width_px,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_section_incremental_with_storage<S: crate::storage::Storage>(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        prev_measured: &MeasuredSection,
        column_width_px: Option<f64>,
        storage: &S,
    ) -> Result<MeasuredSection, S::Error> {
        let mut measured_paras = storage.vec(paragraphs.len())?;
        let mut measured_tables = Vec::new();

        for (para_idx, para) in paragraphs.iter().enumerate() {
            let comp = composed.get(para_idx);

            // 블록 표 컨트롤 감지 (일반 표 + treat_as_char 블록형)
            let seg_width_r = para.line_segs.first().map(|s| s.segment_width).unwrap_or(0);
            let has_table = para.controls.iter().any(|c| {
                matches!(c, Control::Table(t) if !t.common.treat_as_char
                    || (t.common.treat_as_char && !is_tac_table_inline_in_styled_para(t, seg_width_r, para, Some(styles))))
            });
            let measured = self.measure_paragraph_with_storage(
                para,
                comp,
                styles,
                para_idx,
                has_table,
                column_width_px,
                storage,
            )?;
            storage.push(&mut measured_paras, measured)?;

            for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
                if let Control::Table(table) = ctrl {
                    let mut measured_table = self
                        .measure_table_with_storage(table, para_idx, ctrl_idx, styles, storage)?;
                    if self.is_native_hwp5 && !self.session_edited {
                        restore_declared_rows_for_stored_continuation(
                            para,
                            paragraphs.get(para_idx + 1),
                            table,
                            &mut measured_table,
                            self.dpi,
                        );
                    }
                    // 편집 세션 재측정: 로드 시점 행 배분을 하한으로 유지한다.
                    if self.session_edited {
                        if let Some(prev) = prev_measured.get_measured_table(para_idx, ctrl_idx) {
                            self.floor_rows_to_prev_with_storage(
                                &mut measured_table,
                                prev,
                                table,
                                storage,
                            )?;
                        }
                    }
                    storage.push(&mut measured_tables, measured_table)?;
                }
            }
        }
        Ok(MeasuredSection {
            fallback_paragraphs: measured_paras,
            tables: measured_tables,
        })
    }

    /// 구역의 콘텐츠 높이를 문단 수준 증분 측정한다.
    /// dirty_paras가 Some(bits)이면 dirty 문단만 재측정하고,
    /// None이면 전체 재측정한다 (measure_section_incremental 폴백).
    pub fn measure_section_selective(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        prev_measured: &MeasuredSection,
        dirty_paras: Option<&[bool]>,
        column_width_px: Option<f64>,
    ) -> MeasuredSection {
        match self.measure_section_selective_with_storage(
            paragraphs,
            composed,
            styles,
            prev_measured,
            dirty_paras,
            column_width_px,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_section_selective_with_storage<S: crate::storage::Storage>(
        &self,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        prev_measured: &MeasuredSection,
        dirty_paras: Option<&[bool]>,
        column_width_px: Option<f64>,
        storage: &S,
    ) -> Result<MeasuredSection, S::Error> {
        let dirty_bits = match dirty_paras {
            Some(bits) => bits,
            None => {
                // 전체 dirty: 모든 문단과 표를 다시 측정한다.
                return self.measure_section_incremental_with_storage(
                    paragraphs,
                    composed,
                    styles,
                    prev_measured,
                    column_width_px,
                    storage,
                );
            }
        };

        let mut measured_paras = storage.vec(paragraphs.len())?;
        let mut measured_tables = Vec::new();

        for (para_idx, para) in paragraphs.iter().enumerate() {
            let is_dirty = dirty_bits.get(para_idx).copied().unwrap_or(true);

            if !is_dirty {
                // 문단 측정 캐시 재사용
                if let Some(prev_para) = prev_measured.fallback_paragraphs.get(para_idx) {
                    storage.push(
                        &mut measured_paras,
                        crate::storage::try_clone(prev_para, storage)?,
                    )?;
                    // A clean paragraph owns the validity of its table
                    // measurements. Missing entries fail closed to measuring.
                    for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
                        if let Control::Table(table) = ctrl {
                            if let Some(prev_t) =
                                prev_measured.get_measured_table(para_idx, ctrl_idx)
                            {
                                storage.push(
                                    &mut measured_tables,
                                    crate::storage::try_clone(prev_t, storage)?,
                                )?;
                                continue;
                            }
                            let mut mt = self.measure_table_with_storage(
                                table, para_idx, ctrl_idx, styles, storage,
                            )?;
                            if self.is_native_hwp5 && !self.session_edited {
                                restore_declared_rows_for_stored_continuation(
                                    para,
                                    paragraphs.get(para_idx + 1),
                                    table,
                                    &mut mt,
                                    self.dpi,
                                );
                            }
                            storage.push(&mut measured_tables, mt)?;
                        }
                    }
                    continue;
                }
            }

            // dirty 문단: 재측정
            let comp = composed.get(para_idx);
            // 블록 표 컨트롤 감지 (일반 표 + treat_as_char 블록형)
            let seg_width_r = para.line_segs.first().map(|s| s.segment_width).unwrap_or(0);
            let has_table = para.controls.iter().any(|c| {
                matches!(c, Control::Table(t) if !t.common.treat_as_char
                    || (t.common.treat_as_char && !is_tac_table_inline_in_styled_para(t, seg_width_r, para, Some(styles))))
            });
            let measured = self.measure_paragraph_with_storage(
                para,
                comp,
                styles,
                para_idx,
                has_table,
                column_width_px,
                storage,
            )?;
            storage.push(&mut measured_paras, measured)?;

            for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
                if let Control::Table(table) = ctrl {
                    let mut mt = self
                        .measure_table_with_storage(table, para_idx, ctrl_idx, styles, storage)?;
                    if self.is_native_hwp5 && !self.session_edited {
                        restore_declared_rows_for_stored_continuation(
                            para,
                            paragraphs.get(para_idx + 1),
                            table,
                            &mut mt,
                            self.dpi,
                        );
                    }
                    // 편집 세션 재측정: 로드 시점 행 배분을 하한으로 유지한다.
                    if self.session_edited {
                        if let Some(prev) = prev_measured.get_measured_table(para_idx, ctrl_idx) {
                            self.floor_rows_to_prev_with_storage(&mut mt, prev, table, storage)?;
                        }
                    }
                    storage.push(&mut measured_tables, mt)?;
                }
            }
        }
        Ok(MeasuredSection {
            fallback_paragraphs: measured_paras,
            tables: measured_tables,
        })
    }

    /// 캡션의 높이를 측정한다.
    ///
    /// 산식은 `composer::caption_height_px`가 단일 정의다(#4320) — 렌더 쪽
    /// `LayoutEngine::calculate_caption_height`도 같은 함수를 호출해 compose 폴백
    /// 유무로 측정·렌더 결과가 갈라지지 않는다.
    fn measure_caption(&self, caption: &Option<Caption>, styles: &ResolvedStyleSet) -> f64 {
        match self.measure_caption_with_storage(caption, styles, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(crate) fn measure_caption_with_storage<S: crate::storage::Storage>(
        &self,
        caption: &Option<Caption>,
        styles: &ResolvedStyleSet,
        storage: &S,
    ) -> Result<f64, S::Error> {
        super::composer::caption_height_px_in_context_with_storage(
            caption,
            Some(styles),
            self.dpi,
            storage,
        )
    }
}

impl MeasuredCell {
    /// Only single-row owners participate in the ordinary row-cut stream.
    /// [Task #1073] 다줄 셀 또는 per-중첩행 분해 가능한 중첩 표 셀(2행 이상)이면 분할 가능.
    fn allows_row_cut(&self) -> bool {
        self.row_span == 1
            && (self.line_heights.len() > 1
                || self.nested_split_row_count > 1
                || self.deferrable_top_and_bottom_picture)
    }
}

impl MeasuredTable {
    /// 지정 행의 셀별 남은 콘텐츠 높이 최대값을 반환한다.
    /// 셀의 콘텐츠 높이가 행 높이(패딩 제외)를 초과하면 행 높이로 캡핑한다.
    /// (HWP가 지정한 행 높이 = 보이는 콘텐츠 높이; 중첩 표의 클리핑된 높이만 반영)
    pub fn remaining_content_for_row(&self, row: usize, content_offset: f64) -> f64 {
        let row_h = self.row_heights.get(row).copied().unwrap_or(0.0);
        // row_span > 1 셀도 포함: 해당 행이 셀의 범위 내이면 콘텐츠 잔량 계산에 포함
        self.cells
            .iter()
            .filter(|c| row >= c.row && row < c.row + c.row_span)
            .map(|c| {
                let padding = c.padding_top + c.padding_bottom;
                // row_span > 1 셀: 셀이 차지하는 모든 행의 높이 합을 사용
                let cell_row_h = if c.row_span > 1 {
                    let end = (c.row + c.row_span).min(self.row_heights.len());
                    let h: f64 = self.row_heights[c.row..end].iter().sum();
                    let cs_count = if end > c.row + 1 {
                        (end - c.row - 1) as f64
                    } else {
                        0.0
                    };
                    h + cs_count * self.cell_spacing
                } else {
                    row_h
                };
                let max_content = (cell_row_h - padding).max(0.0);
                let line_sum: f64 = c.line_heights.iter().sum();
                // 중첩 표 셀: total_content_height가 실제 중첩 표 전체 높이 → capping 안 함
                // 일반 셀: LINE_SEG 기반이므로 max_content로 capping
                let capped = if c.has_nested_table {
                    c.total_content_height
                } else {
                    c.total_content_height.min(max_content.max(line_sum))
                };
                if content_offset <= 0.0 {
                    return capped;
                }
                // line_heights 합이 capped보다 현저히 작은 경우 (중첩 표 등으로
                // LINE_SEG가 실제 콘텐츠 높이를 반영하지 못하는 경우):
                // 연속적 비율 기반으로 remaining 계산
                let line_sum: f64 = c.line_heights.iter().sum();
                if line_sum < capped * 0.5 {
                    // [Task #362] nested table 의 잔여 계산 시 외부 셀 행 높이로 cap.
                    // total_content_height 가 nested 의 raw 누적이라 외부 행보다 클 수 있음 →
                    // 외부 행 기준 잔여로 cap 하여 후속 페이지 누적 결함 차단.
                    let effective_total = if c.has_nested_table {
                        capped.min(max_content.max(line_sum))
                    } else {
                        capped
                    };
                    return (effective_total - content_offset).max(0.0);
                }
                // 줄 단위 스냅: content_offset을 줄별로 소비하고 나머지 줄의 높이 합산
                // (layout의 compute_cell_line_ranges와 동일한 이산 계산)
                let mut offset_rem = content_offset;
                let mut visible_start = 0usize;
                for (i, &lh) in c.line_heights.iter().enumerate() {
                    if offset_rem <= 0.0 {
                        break;
                    }
                    if lh <= offset_rem {
                        offset_rem -= lh;
                        visible_start = i + 1;
                    } else {
                        // 줄 중간에서 offset 소진 → 이 줄부터 보임
                        offset_rem = 0.0;
                        visible_start = i;
                        break;
                    }
                }
                // visible_start 이후의 줄 높이 합산
                c.line_heights[visible_start..]
                    .iter()
                    .sum::<f64>()
                    .min(capped)
            })
            .fold(0.0f64, f64::max)
    }

    /// 지정 행의 셀별 패딩(상+하) 최대값을 반환한다.
    pub fn max_padding_for_row(&self, row: usize) -> f64 {
        self.cells
            .iter()
            .filter(|c| c.row == row && c.row_span == 1)
            .map(|c| c.padding_top + c.padding_bottom)
            .fold(0.0f64, f64::max)
    }

    /// 지정 행에서 오프셋 이후의 유효 행 높이를 반환한다 (콘텐츠 + 패딩).
    pub fn effective_row_height(&self, row: usize, content_offset: f64) -> f64 {
        let remaining = self.remaining_content_for_row(row, content_offset);
        let padding = self.max_padding_for_row(row);
        remaining + padding
    }

    /// 지정 행이 인트라-로우 분할 가능한지 판별한다.
    /// 여러 글줄, 중첩 표의 분할 행 또는 다음 조각으로 이월할 그림이 근거다.
    pub fn is_row_splittable(&self, row: usize) -> bool {
        self.cells
            .iter()
            .any(|cell| cell.row == row && cell.allows_row_cut())
    }

    /// 표의 측정값이 같은 동안 모든 조각이 이 행별 판정을 공유한다.
    /// 원본 셀 순서가 뒤섞이거나 한 행에 여러 소유자가 있어도 판정은 같다.
    pub(crate) fn splittable_rows(&self) -> Vec<bool> {
        let mut rows = vec![false; self.row_heights.len()];
        for cell in &self.cells {
            if let Some(slot) = rows.get_mut(cell.row) {
                *slot |= cell.allows_row_cut();
            }
        }
        rows
    }

    /// 지정 행에서 첫 번째 줄의 최소 높이를 반환한다 (인트라-로우 분할 가능 여부 판단용).
    /// content_offset이 있으면 해당 오프셋 이후의 첫 줄 높이를 계산한다.
    pub fn min_first_line_height_for_row(&self, row: usize, content_offset: f64) -> f64 {
        let mut min_h = f64::MAX;
        for c in self
            .cells
            .iter()
            .filter(|c| c.row == row && c.row_span == 1)
        {
            if c.line_heights.is_empty() {
                continue;
            }
            // content_offset 이후의 첫 줄 높이 찾기
            let mut cumulative = 0.0;
            for &lh in &c.line_heights {
                cumulative += lh;
                if cumulative > content_offset {
                    // 이 줄이 offset 경계를 넘음 — 이 줄이 첫 줄
                    if lh < min_h {
                        min_h = lh;
                    }
                    break;
                }
            }
        }
        if min_h == f64::MAX {
            0.0
        } else {
            min_h
        }
    }

    /// O(log R) 분할점: cursor_row부터 avail 높이에 들어가는 행 수 반환 (end_row, exclusive).
    /// effective_first_row_h: 첫 행의 유효 높이 (content_offset 반영).
    /// 인트라-로우 분할은 미고려.
    pub fn find_break_row(
        &self,
        avail: f64,
        cursor_row: usize,
        effective_first_row_h: f64,
    ) -> usize {
        let row_count = self.row_heights.len();
        if cursor_row >= row_count {
            return cursor_row;
        }
        let cs = self.cell_spacing;
        let delta = self.row_heights[cursor_row] - effective_first_row_h;
        let adj_cs = if cursor_row > 0 { cs } else { 0.0 };
        let target = self.cumulative_heights[cursor_row] + avail + delta + adj_cs;
        let search_start = cursor_row + 1;
        if search_start > row_count {
            return cursor_row;
        }
        let pos =
            self.cumulative_heights[search_start..=row_count].partition_point(|&h| h <= target);
        (cursor_row + pos).min(row_count)
    }

    /// O(1) 행 범위 높이 조회 (cell_spacing 포함).
    /// start_row..end_row 범위의 높이 (첫 행 앞에는 cs 미포함).
    pub fn range_height(&self, start_row: usize, end_row: usize) -> f64 {
        if end_row <= start_row {
            return 0.0;
        }
        let diff = self.cumulative_heights[end_row] - self.cumulative_heights[start_row];
        if start_row > 0 {
            diff - self.cell_spacing
        } else {
            diff
        }
    }

    /// 주어진 행이 속한 rowspan 묶음 블록 (start, end_exclusive, height) 반환 (Task #398).
    /// 단일 행 블록(rowspan=1만 포함)이면 (row, row+1, row_heights[row]) 반환.
    /// row가 범위를 벗어나거나 row_block_* 가 비어있으면 단일 행으로 처리.
    pub fn row_block_for(&self, row: usize) -> (usize, usize, f64) {
        let rc = self.row_heights.len();
        if row >= rc {
            return (row, row, 0.0);
        }
        let start = self.row_block_start.get(row).copied().unwrap_or(row);
        let end = self.row_block_end.get(row).copied().unwrap_or(row + 1);
        // 방어적 보정: 잘못된 데이터 시 단일 행으로
        let start = start.min(row);
        let end = end.max(row + 1).min(rc);
        let h = self.range_height(start, end);
        (start, end, h)
    }

    /// 종료 행 후보가 *보호 대상* rowspan 묶음 블록 중간이면 블록 시작 행으로 후퇴.
    /// 블록 크기가 BLOCK_UNIT_MAX_ROWS (=3) 초과인 큰 rowspan 묶음은 행 단위 분할 허용 (Task #398 v2).
    /// [Task #474] RowBreak 표는 행 경계 분할이 명시 정책이라 보호 비적용.
    pub fn snap_to_block_boundary(&self, end_row: usize) -> usize {
        let rc = self.row_heights.len();
        if end_row >= rc {
            return end_row.min(rc);
        }
        // [Task #474] RowBreak 표는 보호 블록 정책 비적용 (HWP 행 경계 분할 정책 정합)
        if self.allows_row_break_split() {
            return end_row;
        }
        let block_start = self
            .row_block_start
            .get(end_row)
            .copied()
            .unwrap_or(end_row);
        let block_end = self
            .row_block_end
            .get(end_row)
            .copied()
            .unwrap_or(end_row + 1);
        if end_row == block_start {
            return end_row;
        }
        let block_size = block_end.saturating_sub(block_start);
        if block_size <= BLOCK_UNIT_MAX_ROWS {
            block_start
        } else {
            end_row
        }
    }

    /// [Task #474] 표 정책이 RowBreak 인지 확인. RowBreak 표는 행 경계 분할이
    /// 명시 정책이므로 rowspan 보호 블록 정책 비적용 대상.
    pub fn allows_row_break_split(&self) -> bool {
        matches!(
            self.page_break,
            crate::model::table::TablePageBreak::RowBreak
        )
    }
}

/// 블록 단위 보호 분할의 최대 rowspan. 이 값을 초과하는 큰 rowspan 묶음은
/// 행 단위 분할을 허용하여 페이지 잔여 공간을 활용한다 (Task #398 v2, HanCom-compat).
pub const BLOCK_UNIT_MAX_ROWS: usize = 3;

/// 병합 칸 선언 높이로 행 높이를 푼다 — 측정기(`HeightMeasurer`)와 조판(`resolve_row_heights`)의
/// 단일 출처.
///
/// `constraints` 는 `(시작 행, 걸침 수, 선언 높이 px)` 이다. `row_heights` 의 0.0 은 rs=1 칸이
/// 없어 아직 모르는 행이다.
///
/// 한/글은 행 경계를 위에서부터 **가장 이른 위치**로 정한다. 경계 `k` 는 앞 경계와, `k` 에서
/// 끝나는 모든 칸의 `시작 경계 + 높이` 중 큰 값이다. 그래서 병합 칸 선언이 걸친 행 합보다 크면
/// 부족분은 마지막 걸침 행이 받고(#2291), rs=1 칸이 없는 행은 걸친 칸이 요구하는 만큼만, 요구가
/// 없으면 0 이 된다. 끝 행 순서로 풀어야 같은 부족분이 두 번 들어가지 않는다(#7685,
/// `1342000_edu_curriculum_map.hwp` 구역 10 표의 행 191~192 는 한/글에서 37.1px).
///
/// 실측 — `46551_도로교통법 시행규칙 일부개정령안(입법예고안).hwp` 28쪽 32×17 표: rs=1 칸이 없는
/// 행 16·17·19·24·26 을 한/글 2022 Print 는 모두 0.0~0.3px 로 그린다(두 열의 괘선이 같은 높이에
/// 놓인다). 미지 행에 다른 제약의 잔여를 먼저 배정하면 이 행들이 10~20px 가 되어 오른쪽 열 칸이
/// 20px 밀리고 표가 길어졌다.
///
/// 걸친 행 중 미지 행이 남지 않았으면(모든 제약 행이 0 이 아니면) `true` 를 돌려준다.
pub(crate) fn solve_rowspan_row_heights(
    constraints: &[(usize, usize, f64)],
    row_heights: &mut [f64],
) -> bool {
    let mut ordered: Vec<(usize, usize, f64)> = constraints
        .iter()
        .copied()
        .filter(|&(r, span, _)| span > 0 && r + span <= row_heights.len())
        .collect();
    // 끝 경계 순서 — 같은 끝이면 짧은 칸부터(결과는 같다).
    ordered.sort_by_key(|&(r, span, _)| (r + span, span));
    // 경계는 정확한 최장 경로다 — 허용 오차를 두면 잘게 나뉜 격자에서 작은 부족분(28HU 등)이
    // 행마다 버려져 아래로 누적된다(10k 06331 112행 표).
    for (r, span, total_h) in ordered {
        let known_sum: f64 = row_heights[r..r + span].iter().sum();
        if total_h > known_sum + 1e-6 {
            row_heights[r + span - 1] += total_h - known_sum;
        }
    }
    // 최장 경로에서 요구가 없는 행의 높이 0도 완성된 해다. 예전 미지 행
    // 판정을 남기면 내용 제약으로 다시 푼 결과를 버리고, 앞 행 성장 전에
    // 배정한 병합 잔여를 뒤 행에 다시 남긴다. 행별 양수가 아니라 제약 충족을 본다.
    constraints.iter().all(|&(r, span, total_h)| {
        span > 0
            && row_heights
                .get(r..r + span)
                .is_some_and(|rows| rows.iter().sum::<f64>() + 1e-6 >= total_h)
    })
}

/// 표의 모든 셀을 검사하여 rowspan 묶음 블록 경계를 산출한다 (Task #398).
/// row_block_start[r] = r 행을 포함하는 셀들의 최소 시작 행
/// row_block_end[r]   = r 행을 포함하는 셀들의 최대 종료 행 (exclusive)
/// 겹치는 블록은 전이 폐포로 통합한다.
fn compute_row_blocks(
    table: &crate::model::table::Table,
    row_count: usize,
) -> (Vec<usize>, Vec<usize>) {
    match compute_row_blocks_with_storage(table, row_count, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn compute_row_blocks_with_storage<S: crate::storage::Storage>(
    table: &crate::model::table::Table,
    row_count: usize,
    storage: &S,
) -> Result<(Vec<usize>, Vec<usize>), S::Error> {
    if row_count == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    let mut start: Vec<usize> = storage.collect(0..row_count)?;
    let mut end: Vec<usize> = storage.collect(1..=row_count)?;
    // 1단계: rowspan>1 셀로 블록 확장
    for cell in &table.cells {
        let r0 = cell.row as usize;
        let rs = (cell.row_span as usize).max(1);
        if r0 >= row_count {
            continue;
        }
        let r1 = (r0 + rs).min(row_count);
        for r in r0..r1 {
            if start[r] > r0 {
                start[r] = r0;
            }
            if end[r] < r1 {
                end[r] = r1;
            }
        }
    }
    // 2단계: 전이 폐포 (겹치는 블록 통합)
    loop {
        let mut changed = false;
        for r in 0..row_count {
            let s = start[r];
            let e = end[r];
            // 같은 블록 내 모든 행의 start 최소값, end 최대값으로 평탄화
            let mut new_s = s;
            let mut new_e = e;
            for r2 in s..e {
                if start[r2] < new_s {
                    new_s = start[r2];
                }
                if end[r2] > new_e {
                    new_e = end[r2];
                }
            }
            if new_s != s || new_e != e {
                start[r] = new_s;
                end[r] = new_e;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // 3단계: 같은 블록 내 모든 행이 동일 (start, end) 가지도록 정규화
    let mut r = 0;
    while r < row_count {
        let s = start[r];
        let e = end[r];
        for r2 in s..e {
            start[r2] = s;
            end[r2] = e;
        }
        r = e;
    }
    Ok((start, end))
}

impl MeasuredSection {
    /// 문단 인덱스로 측정된 문단 높이를 조회한다.
    /// [`MeasuredSection::fallback_paragraphs`] 를 읽는다 — 프로덕션 페이지네이션 경로가 아니다.
    pub fn get_paragraph_height(&self, para_index: usize) -> Option<f64> {
        self.fallback_paragraphs
            .get(para_index)
            .map(|p| p.total_height)
    }

    /// 문단 내 표의 측정된 높이를 조회한다.
    pub fn get_table_height(&self, para_index: usize, control_index: usize) -> Option<f64> {
        self.tables
            .iter()
            .find(|t| t.para_index == para_index && t.control_index == control_index)
            .map(|t| t.total_height)
    }

    /// 문단 내 표의 측정 정보 전체를 조회한다.
    pub fn get_measured_table(
        &self,
        para_index: usize,
        control_index: usize,
    ) -> Option<&MeasuredTable> {
        self.tables
            .iter()
            .find(|t| t.para_index == para_index && t.control_index == control_index)
    }

    /// 문단 인덱스로 측정된 문단 정보 전체를 조회한다.
    /// [`MeasuredSection::fallback_paragraphs`] 를 읽는다 — 프로덕션 페이지네이션 경로가 아니다.
    pub fn get_measured_paragraph(&self, para_index: usize) -> Option<&MeasuredParagraph> {
        self.fallback_paragraphs.get(para_index)
    }

    /// 문단이 표를 포함하는지 확인한다.
    /// [`MeasuredSection::fallback_paragraphs`] 를 읽는다 — 프로덕션 페이지네이션 경로가 아니다.
    pub fn paragraph_has_table(&self, para_index: usize) -> bool {
        self.fallback_paragraphs
            .get(para_index)
            .map(|p| p.has_table)
            .unwrap_or(false)
    }

    /// 문단 삽입 시 인덱스 조정 (전체 재측정 회피).
    /// insert_at 위치에 더미 측정값을 삽입하고, 이후 표의 para_index를 +1.
    pub fn shift_for_insert(&mut self, insert_at: usize) {
        // 표 para_index 조정
        for table in &mut self.tables {
            if table.para_index >= insert_at {
                table.para_index += 1;
            }
        }
        // 더미 문단 측정값 삽입 (dirty로 표시되어 재측정됨)
        let dummy = MeasuredParagraph {
            para_index: insert_at,
            total_height: 0.0,
            line_heights: vec![0.0],
            line_spacings: vec![0.0],
            spacing_before: 0.0,
            spacing_after: 0.0,
            has_table: false,
        };
        if insert_at <= self.fallback_paragraphs.len() {
            self.fallback_paragraphs.insert(insert_at, dummy);
        }
        // para_index 재정렬
        for (i, p) in self.fallback_paragraphs.iter_mut().enumerate() {
            p.para_index = i;
        }
    }

    /// 문단을 옮길 때 인덱스 조정. `to`는 `from`을 뺀 뒤의 자리이고, 옮긴 표의 측정값도 함께 간다.
    pub fn shift_for_move(&mut self, from: usize, to: usize) {
        let (mut moved, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.tables)
            .into_iter()
            .partition(|table| table.para_index == from);
        self.tables = rest;
        self.shift_for_remove(from);
        self.shift_for_insert(to);
        for table in &mut moved {
            table.para_index = to;
        }
        self.tables.append(&mut moved);
        self.tables
            .sort_by_key(|table| (table.para_index, table.control_index));
    }

    /// 문단 삭제 시 인덱스 조정 (전체 재측정 회피).
    /// remove_at 위치의 측정값을 제거하고, 이후 표의 para_index를 -1.
    pub fn shift_for_remove(&mut self, remove_at: usize) {
        // 삭제된 문단의 표 측정값 제거
        self.tables.retain(|t| t.para_index != remove_at);
        // 표 para_index 조정
        for table in &mut self.tables {
            if table.para_index > remove_at {
                table.para_index -= 1;
            }
        }
        // 문단 측정값 제거
        if remove_at < self.fallback_paragraphs.len() {
            self.fallback_paragraphs.remove(remove_at);
        }
        // para_index 재정렬
        for (i, p) in self.fallback_paragraphs.iter_mut().enumerate() {
            p.para_index = i;
        }
    }
}

impl HeightMeasurer {
    /// 각주 영역의 총 높이를 추정한다.
    ///
    /// 각주 영역 = 구분선 여백 + 각주 문단들 높이 + 각주 간 간격
    pub fn estimate_footnote_area_height(
        &self,
        footnotes: &[&Footnote],
        footnote_shape: Option<&FootnoteShape>,
    ) -> f64 {
        if footnotes.is_empty() {
            return 0.0;
        }

        // 기본값: FootnoteShape이 없으면 기본 여백 사용
        let separator_margin_top = footnote_shape
            .map(|s| hwpunit_to_px(s.separator_above_margin_hu() as i32, self.dpi))
            .unwrap_or(8.0); // 약 0.6mm
        let separator_margin_bottom = footnote_shape
            .map(|s| hwpunit_to_px(s.separator_below_margin_hu() as i32, self.dpi))
            .unwrap_or(4.0); // 약 0.3mm
        let note_spacing = footnote_shape
            .map(|s| hwpunit_to_px(s.between_notes_margin_hu() as i32, self.dpi))
            .unwrap_or(2.0); // 약 0.15mm
        let separator_height = 1.0; // 구분선 두께 (1px)

        // 각주 문단 높이 합산
        let mut footnote_content_height = 0.0;
        for (i, footnote) in footnotes.iter().enumerate() {
            // 각주 문단 높이 추정: LineSeg가 있으면 사용, 없으면 기본값
            let mut fn_height = 0.0;
            for para in &footnote.paragraphs {
                if para.line_segs.is_empty() {
                    fn_height += hwpunit_to_px(400, self.dpi); // 기본 약 14pt
                } else {
                    for seg in &para.line_segs {
                        fn_height += hwpunit_to_px(seg.line_height, self.dpi);
                    }
                }
            }
            // 빈 각주도 최소 높이 보장
            if fn_height <= 0.0 {
                fn_height = hwpunit_to_px(400, self.dpi);
            }
            footnote_content_height += fn_height;

            // 각주 간 간격 (마지막 각주 제외)
            if i < footnotes.len() - 1 {
                footnote_content_height += note_spacing;
            }
        }

        // 총 높이 = 구분선 위 여백 + 구분선 + 구분선 아래 여백 + 각주 내용
        separator_margin_top + separator_height + separator_margin_bottom + footnote_content_height
    }

    /// 단일 각주의 높이를 추정한다.
    pub fn estimate_single_footnote_height(&self, footnote: &Footnote) -> f64 {
        let mut fn_height = 0.0;
        for para in &footnote.paragraphs {
            if para.line_segs.is_empty() {
                fn_height += hwpunit_to_px(400, self.dpi);
            } else {
                for seg in &para.line_segs {
                    fn_height += hwpunit_to_px(seg.line_height, self.dpi);
                }
            }
        }
        if fn_height <= 0.0 {
            fn_height = hwpunit_to_px(400, self.dpi);
        }
        fn_height
    }
}

/// [#8682 경계] 표 선언 모순으로 마지막 행을 줄인 측정이라도, 다음 문단의 저장 첫 줄이
/// 「칸 선언 행 합 − 표 선언 + 바깥 위·아래 여백」으로 다음 쪽에서 시작하면 표 선언은 첫
/// 조각 높이다. 한/글은 행을 칸 선언대로 그리고 넘친 몫을 다음 쪽으로 잇는다(07612 102쪽
/// 문단 715: 1765 + 7307 + 4454 = 13526, 표 선언 11594, 103쪽 문단 716 vpos 2214 = 1932 +
/// 141 + 141). 그 저장 증거가 있으면 칸 선언 행 높이(px)를 돌려준다.
pub(crate) fn stored_continuation_declared_rows(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    dpi: f64,
) -> Option<Vec<f64>> {
    use crate::model::paragraph::LineSeg;
    let row_count = usize::from(table.row_count);
    if !dpi.is_finite()
        || dpi <= 0.0
        || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || table.common.size_protect
        || !matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
        || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        || table.caption.is_some()
        || row_count < 2
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || para.controls.len() != 1
        || para.line_segs.len() != 1
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
    {
        return None;
    }
    let source_line = |seg: &LineSeg| {
        seg.vertical_pos >= 0
            && seg.line_height > 0
            && seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    };
    // 다음 문단이 개체를 품어도 그 저장 첫 줄은 문단의 앵커 줄이다(HACCP 연구보고서 32~33쪽
    // pi=534 4×1: 칸 선언 합 58898, 표 선언 56767 = 앞 세 행, 표를 품은 pi=535 저장 2697 =
    // 끝 행 2131 + 283 + 283. 한/글 2020 Print 는 「Alt-2」 행을 33쪽 맨 위에 둔다).
    let next =
        next.filter(|next| !next.stored_text_partition_is_dirty() && !next.cell_format_vpos_dirty)?;
    let host = &para.line_segs[0];
    let tail = next.line_segs.first()?;
    if !source_line(host)
        || !source_line(tail)
        || tail.vertical_pos <= 0
        || tail.vertical_pos >= host.vertical_pos
    {
        return None;
    }
    let mut declared = vec![0i64; row_count];
    for cell in &table.cells {
        let row = usize::from(cell.row);
        if cell.row_span == 1 && row < row_count && cell.height > 0 && cell.height < 0x8000_0000 {
            declared[row] = declared[row].max(i64::from(cell.height));
        }
    }
    if declared.iter().any(|height| *height <= 0) {
        return None;
    }
    // 넘치는 마지막 행은 글줄 단위로 쪽에서 나뉘는 칸이어야 한다. 개체를 품은 칸은 행
    // 중간에서 나눌 수 없다. 다만 그 칸의 저장 내용(글줄·문단 기준 자리차지 그림)이 첫
    // 조각의 몫(표 선언 − 앞 행 합) 안에서 끝나면 넘는 것은 빈 띠뿐이다. 한/글은 그림을
    // 첫 조각에 두고 빈 띠만 다음 쪽에 그린다(HACCP 연구보고서 35~36쪽 pi=550 2×1: 칸 선언
    // 30997 × 2, 표 선언 59058, 끝 행 몫 28061 ≥ 안 여백 282 + 그림 26520, 한/글 2020 Print 는
    // 36쪽 위에 39px 빈 상자를 그리고 pi=551 을 저장 3502HU 에 둔다).
    let tail_share = i64::from(table.common.height)
        - declared[..row_count - 1].iter().sum::<i64>()
        - i64::from(table.cell_spacing) * (row_count as i64 - 1);
    if table.cells.iter().any(|cell| {
        usize::from(cell.row) + usize::from(cell.row_span) == row_count
            && cell
                .paragraphs
                .iter()
                .any(|paragraph| !paragraph.controls.is_empty())
            && !crate::renderer::table_row_frame::stored_object_cell_closes_within(
                table, cell, tail_share,
            )
    }) {
        return None;
    }
    let declared_sum =
        declared.iter().sum::<i64>() + i64::from(table.cell_spacing) * (row_count as i64 - 1);
    let remainder = declared_sum - i64::from(table.common.height);
    if remainder <= 0
        || i64::from(tail.vertical_pos)
            != remainder + i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom)
    {
        return None;
    }
    Some(
        declared
            .iter()
            .map(|height| hwpunit_to_px(*height as i32, dpi))
            .collect(),
    )
}

fn restore_declared_rows_for_stored_continuation(
    para: &Paragraph,
    next: Option<&Paragraph>,
    table: &Table,
    measured: &mut MeasuredTable,
    dpi: f64,
) {
    let row_count = usize::from(table.row_count);
    if measured.row_heights.len() != row_count {
        return;
    }
    let Some(declared_px) = stored_continuation_declared_rows(para, next, table, dpi) else {
        return;
    };
    let unit = dpi / 7200.0;
    // 측정이 칸 선언을 표 선언에 맞춰 줄이기만 한 경우로 한정한다. 마지막 행만 줄였든
    // 모든 행을 비례로 줄였든 같은 저장 등식이 되돌린다. 내용이 선언보다 키운 행이 있으면
    // 저장 등식이 그 행을 설명하지 못한다.
    if measured
        .row_heights
        .iter()
        .zip(&declared_px)
        .any(|(measured_row, declared_row)| *measured_row > declared_row + unit)
    {
        return;
    }
    let previous_body: f64 = measured.row_heights.iter().sum();
    measured.row_heights = declared_px;
    let mut cumulative = vec![0.0; row_count + 1];
    for (index, height) in measured.row_heights.iter().enumerate() {
        let spacing = if index > 0 {
            measured.cell_spacing
        } else {
            0.0
        };
        cumulative[index + 1] = cumulative[index] + height + spacing;
    }
    measured.cumulative_heights = cumulative;
    let body: f64 = measured.row_heights.iter().sum();
    measured.total_height += body - previous_body;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::paragraph::{LineSeg, Paragraph};
    use crate::model::table::{Cell, Table};

    fn wide_tac_table(width: u32) -> Box<Table> {
        Box::new(Table {
            common: CommonObjAttr {
                treat_as_char: true,
                width,
                ..Default::default()
            },
            row_count: 1,
            col_count: 1,
            cells: vec![Cell {
                row_span: 1,
                col_span: 1,
                width,
                ..Default::default()
            }],
            ..Default::default()
        })
    }

    #[test]
    fn wide_tac_table_stays_block_at_text_boundaries() {
        let leading = Paragraph {
            text: "abc".to_string(),
            char_offsets: vec![8, 9, 10],
            controls: vec![Control::Table(wide_tac_table(950))],
            ..Default::default()
        };
        let Control::Table(leading_table) = &leading.controls[0] else {
            unreachable!()
        };
        assert!(!is_tac_table_inline_in_para(leading_table, 1000, &leading));

        let trailing = Paragraph {
            text: "abc".to_string(),
            char_offsets: vec![0, 1, 2],
            controls: vec![Control::Table(wide_tac_table(950))],
            ..Default::default()
        };
        let Control::Table(trailing_table) = &trailing.controls[0] else {
            unreachable!()
        };
        assert!(!is_tac_table_inline_in_para(
            trailing_table,
            1000,
            &trailing
        ));
    }

    #[test]
    fn wide_tac_table_uses_unicode_middle_anchor_for_only_that_table() {
        let para = Paragraph {
            text: "A🎉B".to_string(),
            // A(1 UTF-16) + 🎉(2 UTF-16) + control gap(8) + B.
            char_offsets: vec![0, 1, 11],
            controls: vec![
                Control::Table(wide_tac_table(950)),
                Control::Table(wide_tac_table(950)),
            ],
            ..Default::default()
        };
        assert_eq!(para.control_text_positions(), [2, 3]);

        let Control::Table(middle_table) = &para.controls[0] else {
            unreachable!()
        };
        let Control::Table(trailing_table) = &para.controls[1] else {
            unreachable!()
        };
        assert!(is_tac_table_inline_in_para(middle_table, 1000, &para));
        assert!(!is_tac_table_inline_in_para(trailing_table, 1000, &para));
    }

    #[test]
    fn trim_requires_every_cell_to_fit_even_when_rows_are_interleaved() {
        let mut table = Table {
            row_count: 2,
            col_count: 2,
            page_break: TablePageBreak::RowBreak,
            ..Default::default()
        };
        table.common.treat_as_char = true;
        table.common.height = 3000;
        for (row, col) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let mut cell = Cell::new_empty(col, row, 6000, 1500, 1);
            cell.paragraphs[0].line_segs = vec![LineSeg {
                line_height: if (row, col) == (0, 1) { 1504 } else { 1500 },
                line_spacing: 150,
                ..Default::default()
            }];
            table.cells.push(cell);
        }
        let mut measured = HeightMeasurer::with_default_dpi().measure_table(
            &table,
            0,
            0,
            &ResolvedStyleSet::default(),
        );
        measured.row_heights = vec![22.0, 22.0];
        measured.total_height = 44.0;
        measured.baseline_declared_row_heights = vec![27.0, 27.0];

        for _ in 0..2 {
            let trimmed = trim_stored_hwpx_inline_row_trailing_spacing(&measured, &table, 96.0)
                .expect("둘째 행만 마지막 줄간격을 뺀다");
            assert_eq!(trimmed.row_heights, [22.0, 20.0]);
            assert_eq!(trimmed.cumulative_heights, [0.0, 22.0, 42.0]);
            assert_eq!(trimmed.total_height, 42.0);
            table.cells.reverse();
        }
    }

    #[test]
    fn fit_keeps_padding_owned_by_any_source_at_the_same_position() {
        let mut table = Table {
            row_count: 1,
            col_count: 1,
            cells: vec![Cell::new_empty(0, 0, 6000, 1500, 1)],
            ..Default::default()
        };
        table.common.height = 1500;
        table.cells[0].set_apply_inner_margin(false);
        let mut measured = HeightMeasurer::with_default_dpi().measure_table(
            &table,
            0,
            0,
            &ResolvedStyleSet::default(),
        );
        measured.row_heights = vec![22.0];
        measured.total_height = 22.0;
        measured.cells[0].total_content_height = 17.0;
        measured.cells[0].padding_top = 2.0;
        measured.cells[0].padding_bottom = 2.0;
        let fit = |t: &Table| fit_measured_table_to_declared_height(&measured, t, 96.0).row_heights;
        assert_eq!(fit(&table), [20.0]);
        table.cells.push(table.cells[0].clone());
        table.cells[1].set_apply_inner_margin(true);
        assert_eq!(fit(&table), [22.0]);
        table.cells.reverse();
        assert_eq!(fit(&table), [22.0]);
    }

    #[test]
    fn test_measure_table() {
        let measurer = HeightMeasurer::with_default_dpi();
        let table = Table {
            row_count: 2,
            col_count: 2,
            cells: vec![
                Cell {
                    row: 0,
                    col: 0,
                    row_span: 1,
                    col_span: 1,
                    height: 500,
                    width: 1000,
                    ..Default::default()
                },
                Cell {
                    row: 0,
                    col: 1,
                    row_span: 1,
                    col_span: 1,
                    height: 500,
                    width: 1000,
                    ..Default::default()
                },
                Cell {
                    row: 1,
                    col: 0,
                    row_span: 1,
                    col_span: 1,
                    height: 600,
                    width: 1000,
                    ..Default::default()
                },
                Cell {
                    row: 1,
                    col: 1,
                    row_span: 1,
                    col_span: 1,
                    height: 600,
                    width: 1000,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        let styles = ResolvedStyleSet::default();
        let measured = measurer.measure_table(&table, 0, 0, &styles);
        assert_eq!(measured.row_heights.len(), 2);
        assert!(measured.total_height > 0.0);
    }

    #[test]
    fn test_cumulative_heights_consistency() {
        // cumulative_heights[row_count] == table_height (cell_spacing 포함)
        let measurer = HeightMeasurer::with_default_dpi();
        let table = Table {
            row_count: 3,
            col_count: 1,
            cell_spacing: 100,
            cells: vec![
                Cell {
                    row: 0,
                    col: 0,
                    row_span: 1,
                    col_span: 1,
                    height: 1000,
                    width: 5000,
                    ..Default::default()
                },
                Cell {
                    row: 1,
                    col: 0,
                    row_span: 1,
                    col_span: 1,
                    height: 2000,
                    width: 5000,
                    ..Default::default()
                },
                Cell {
                    row: 2,
                    col: 0,
                    row_span: 1,
                    col_span: 1,
                    height: 1500,
                    width: 5000,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let styles = ResolvedStyleSet::default();
        let mt = measurer.measure_table(&table, 0, 0, &styles);

        assert_eq!(mt.cumulative_heights.len(), 4); // row_count + 1
        assert_eq!(mt.cumulative_heights[0], 0.0);

        // cumulative_heights 마지막 값은 row_heights 합 + cs * (row_count - 1)
        let expected_total: f64 = mt.row_heights.iter().sum::<f64>() + mt.cell_spacing * 2.0;
        assert!(
            (mt.cumulative_heights[3] - expected_total).abs() < 0.001,
            "cumulative_heights[3]={} expected={}",
            mt.cumulative_heights[3],
            expected_total
        );
    }

    #[test]
    fn test_find_break_row_all_fit() {
        // 모든 행이 들어가는 경우
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![20.0, 30.0, 25.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 5.0,
            cumulative_heights: vec![0.0, 20.0, 55.0, 85.0], // 0, 20, 20+30+5, 55+25+5
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        let end = mt.find_break_row(200.0, 0, 20.0); // 200px 충분
        assert_eq!(end, 3); // 전부 fit
    }

    #[test]
    fn test_find_break_row_partial() {
        // 일부만 들어가는 경우
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![20.0, 30.0, 25.0, 40.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 5.0,
            cumulative_heights: vec![0.0, 20.0, 55.0, 85.0, 130.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        // avail=60, cursor=0, first_row_h=20
        // range(0,1)=20, range(0,2)=55, range(0,3)=85 > 60
        let end = mt.find_break_row(60.0, 0, 20.0);
        assert_eq!(end, 2); // 행 0,1 fit (높이 55), 행 2 초과

        // cursor=1: range(1,2)=cumul[2]-cumul[1]-cs = 55-20-5=30
        //           range(1,3)=cumul[3]-cumul[1]-cs = 85-20-5=60
        //           range(1,4)=cumul[4]-cumul[1]-cs = 130-20-5=105 > 60
        let end2 = mt.find_break_row(60.0, 1, 30.0);
        assert_eq!(end2, 3); // 행 1,2 fit (높이 60), 행 3 초과
    }

    #[test]
    fn test_find_break_row_first_doesnt_fit() {
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![50.0, 30.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 5.0,
            cumulative_heights: vec![0.0, 50.0, 85.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        let end = mt.find_break_row(30.0, 0, 50.0); // 30 < 50
        assert_eq!(end, 0); // 첫 행도 안 들어감
    }

    #[test]
    fn test_range_height() {
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![20.0, 30.0, 25.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 5.0,
            cumulative_heights: vec![0.0, 20.0, 55.0, 85.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        // range(0,0) = 0
        assert_eq!(mt.range_height(0, 0), 0.0);
        // range(0,1) = row[0] = 20
        assert!((mt.range_height(0, 1) - 20.0).abs() < 0.001);
        // range(0,2) = row[0] + row[1] + cs = 55
        assert!((mt.range_height(0, 2) - 55.0).abs() < 0.001);
        // range(0,3) = row[0] + row[1] + cs + row[2] + cs = 85
        assert!((mt.range_height(0, 3) - 85.0).abs() < 0.001);
        // range(1,2) = row[1] = 30 (cursor>0: diff-cs = 55-20-5 = 30)
        assert!((mt.range_height(1, 2) - 30.0).abs() < 0.001);
        // range(1,3) = row[1] + row[2] + cs = 60 (cursor>0: diff-cs = 85-20-5 = 60)
        assert!((mt.range_height(1, 3) - 60.0).abs() < 0.001);
    }

    #[test]
    fn test_find_break_row_with_content_offset() {
        // effective_first_row_h < row_heights[cursor_row]일 때 더 많은 행이 fit
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![50.0, 30.0, 25.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 5.0,
            cumulative_heights: vec![0.0, 50.0, 85.0, 115.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        // avail=60, effective_first=50 → end=1 (range(0,1)=50, range(0,2)=85>60)
        let end1 = mt.find_break_row(60.0, 0, 50.0);
        assert_eq!(end1, 1);

        // avail=60, effective_first=20 (content_offset로 첫 행 줄어듦)
        // delta=50-20=30, target=0+60+30+0=90, cumul[1]=50≤90✓, cumul[2]=85≤90✓, cumul[3]=115>90
        let end2 = mt.find_break_row(60.0, 0, 20.0);
        assert_eq!(end2, 2); // 더 많은 행 fit
    }

    #[test]
    fn test_find_break_row_empty_table() {
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 0.0,
            row_heights: vec![],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 0.0,
            cumulative_heights: vec![0.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        assert_eq!(mt.find_break_row(100.0, 0, 0.0), 0);
        assert_eq!(mt.range_height(0, 0), 0.0);
    }

    #[test]
    fn test_find_break_row_single_row() {
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 50.0,
            row_heights: vec![50.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 0.0,
            cumulative_heights: vec![0.0, 50.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        assert_eq!(mt.find_break_row(100.0, 0, 50.0), 1); // fit
        assert_eq!(mt.find_break_row(30.0, 0, 50.0), 0); // doesn't fit
    }

    // ─────────────────────────────────────────────────────────────────────
    // Task #398: rowspan 묶음 블록 테스트
    // ─────────────────────────────────────────────────────────────────────

    fn make_table_with_cells(
        row_count: u16,
        col_count: u16,
        cells: Vec<crate::model::table::Cell>,
    ) -> crate::model::table::Table {
        crate::model::table::Table {
            row_count,
            col_count,
            cells,
            ..Default::default()
        }
    }

    fn cell_rs(row: u16, col: u16, row_span: u16) -> crate::model::table::Cell {
        crate::model::table::Cell {
            row,
            col,
            row_span,
            col_span: 1,
            ..Default::default()
        }
    }

    #[test]
    fn test_compute_row_blocks_all_single() {
        // 모든 셀 rowspan=1 → 각 행이 자기 자신만 포함하는 블록
        let table = make_table_with_cells(
            3,
            2,
            vec![
                cell_rs(0, 0, 1),
                cell_rs(0, 1, 1),
                cell_rs(1, 0, 1),
                cell_rs(1, 1, 1),
                cell_rs(2, 0, 1),
                cell_rs(2, 1, 1),
            ],
        );
        let (s, e) = compute_row_blocks(&table, 3);
        assert_eq!(s, vec![0, 1, 2]);
        assert_eq!(e, vec![1, 2, 3]);
    }

    #[test]
    fn test_compute_row_blocks_rs2_at_row0() {
        // 행 0에 rs=2 셀 → 블록 0~2
        let table = make_table_with_cells(
            3,
            2,
            vec![
                cell_rs(0, 0, 1),
                cell_rs(0, 1, 2), // rs=2
                cell_rs(1, 0, 1),
                cell_rs(2, 0, 1),
                cell_rs(2, 1, 1),
            ],
        );
        let (s, e) = compute_row_blocks(&table, 3);
        assert_eq!(s, vec![0, 0, 2]);
        assert_eq!(e, vec![2, 2, 3]);
    }

    #[test]
    fn test_compute_row_blocks_overlapping() {
        // 셀 A: rows 0~2, 셀 B: rows 1~3 → 통합 블록 0~3
        let table = make_table_with_cells(
            4,
            3,
            vec![
                cell_rs(0, 0, 3), // rows 0,1,2
                cell_rs(1, 1, 3), // rows 1,2,3
                cell_rs(0, 2, 1),
                cell_rs(3, 0, 1),
            ],
        );
        let (s, e) = compute_row_blocks(&table, 4);
        assert_eq!(s, vec![0, 0, 0, 0]);
        assert_eq!(e, vec![4, 4, 4, 4]);
    }

    #[test]
    fn test_compute_row_blocks_disjoint() {
        // 비인접 rowspan은 별개 블록
        let table = make_table_with_cells(
            5,
            1,
            vec![
                cell_rs(0, 0, 2), // rows 0~1
                cell_rs(2, 0, 1),
                cell_rs(3, 0, 2), // rows 3~4
            ],
        );
        let (s, e) = compute_row_blocks(&table, 5);
        assert_eq!(s, vec![0, 0, 2, 3, 3]);
        assert_eq!(e, vec![2, 2, 3, 5, 5]);
    }

    #[test]
    fn test_row_block_for_basic() {
        // 행 0+1을 묶는 rs=2 셀
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![20.0, 30.0, 25.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 5.0,
            cumulative_heights: vec![0.0, 20.0, 55.0, 85.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![0, 0, 2],
            row_block_end: vec![2, 2, 3],
        };
        // 행 0: 블록 (0, 2, h=20+30+5=55)
        let (s, e, h) = mt.row_block_for(0);
        assert_eq!((s, e), (0, 2));
        assert!((h - 55.0).abs() < 0.001);
        // 행 1: 같은 블록 (0, 2)
        let (s, e, h) = mt.row_block_for(1);
        assert_eq!((s, e), (0, 2));
        assert!((h - 55.0).abs() < 0.001);
        // 행 2: 단일 블록 (2, 3, h=25)
        let (s, e, h) = mt.row_block_for(2);
        assert_eq!((s, e), (2, 3));
        assert!((h - 25.0).abs() < 0.001);
    }

    #[test]
    fn test_row_block_for_empty_metadata() {
        // row_block_* 비어있으면 단일 행으로 처리
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 50.0,
            row_heights: vec![20.0, 30.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 5.0,
            cumulative_heights: vec![0.0, 20.0, 55.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        let (s, e, h) = mt.row_block_for(0);
        assert_eq!((s, e), (0, 1));
        assert!((h - 20.0).abs() < 0.001);
        let (s, e, h) = mt.row_block_for(1);
        assert_eq!((s, e), (1, 2));
        assert!((h - 30.0).abs() < 0.001);
    }

    #[test]
    fn test_snap_to_block_boundary() {
        // 블록 0~2, 단일 행 2, 블록 3~4 (행 3+4)
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![10.0, 10.0, 10.0, 10.0, 10.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 0.0,
            cumulative_heights: vec![0.0, 10.0, 20.0, 30.0, 40.0, 50.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![0, 0, 2, 3, 3],
            row_block_end: vec![2, 2, 3, 5, 5],
        };
        // end_row=0: 블록 시작 → 0
        assert_eq!(mt.snap_to_block_boundary(0), 0);
        // end_row=1: 블록 0~2 중간 → 0으로 후퇴
        assert_eq!(mt.snap_to_block_boundary(1), 0);
        // end_row=2: 블록 시작 (단일 행 2) → 2
        assert_eq!(mt.snap_to_block_boundary(2), 2);
        // end_row=3: 블록 시작 → 3
        assert_eq!(mt.snap_to_block_boundary(3), 3);
        // end_row=4: 블록 3~5 중간 → 3으로 후퇴
        assert_eq!(mt.snap_to_block_boundary(4), 3);
        // end_row=5: 행 범위 끝 → 5 (snap 없음)
        assert_eq!(mt.snap_to_block_boundary(5), 5);
    }

    #[test]
    fn test_snap_to_block_boundary_row_break_skipped() {
        // [Task #474] RowBreak 표는 보호 블록 정책 비적용 — end_row 그대로 반환
        let mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 100.0,
            row_heights: vec![10.0, 10.0, 10.0, 10.0, 10.0],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 0.0,
            cumulative_heights: vec![0.0, 10.0, 20.0, 30.0, 40.0, 50.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::RowBreak,
            row_block_start: vec![0, 0, 2, 3, 3],
            row_block_end: vec![2, 2, 3, 5, 5],
        };
        // None 정책에서는 end_row=1 → 0 으로 후퇴, RowBreak 에서는 1 그대로
        assert_eq!(mt.snap_to_block_boundary(1), 1);
        // None 정책에서는 end_row=4 → 3 으로 후퇴, RowBreak 에서는 4 그대로
        assert_eq!(mt.snap_to_block_boundary(4), 4);
    }

    #[test]
    fn test_allows_row_break_split() {
        // [Task #474] page_break 정책 별 RowBreak 인지 확인
        let mut mt = MeasuredTable {
            para_index: 0,
            control_index: 0,
            total_height: 0.0,
            row_heights: vec![],
            baseline_row_heights: None,
            baseline_declared_row_heights: Vec::new(),
            row_frame_heights: None,
            fragment_block_frames: Vec::new(),
            nested_row_trims: Vec::new(),
            unwrapped_table_depth: 0,
            caption_height: 0.0,
            cell_spacing: 0.0,
            cumulative_heights: vec![0.0],
            repeat_header: false,
            has_header_cells: false,
            cells: vec![],
            page_break: crate::model::table::TablePageBreak::None,
            row_block_start: vec![],
            row_block_end: vec![],
        };
        assert!(!mt.allows_row_break_split());
        mt.page_break = crate::model::table::TablePageBreak::CellBreak;
        assert!(!mt.allows_row_break_split());
        mt.page_break = crate::model::table::TablePageBreak::RowBreak;
        assert!(mt.allows_row_break_split());
    }
}
