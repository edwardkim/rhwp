//! Resolve a stored float reset after a terminal table fragment and empty guides.

use super::{MeasuredTable, Paragraph, ResolvedStyleSet, TypesetEngine, TypesetState};
use crate::model::{control::Control, paragraph::ColumnBreakType, table::Table};
use crate::renderer::float_placement::{
    stored_complete_table_source_is_current, stored_empty_control_table_frame,
    stored_plain_table_source_is_current, ParagraphFloatPlacement,
};
use crate::renderer::pagination::{PageItem, ParagraphOrigin};
use crate::storage::Storage;
use std::collections::HashSet;

impl TypesetEngine {
    /// The closed title frames are already on the outgoing page. Start the
    /// following body at the part of its saved axis those frames did not consume.
    pub(super) fn try_place_trailing_float_prefix<S: Storage>(
        &self,
        st: &mut TypesetState,
        paragraphs: &[Paragraph],
        first_index: usize,
        styles: &ResolvedStyleSet,
        measured_tables: &[MeasuredTable],
        force_break_before: &HashSet<usize>,
        storage: &S,
    ) -> Result<Option<usize>, S::Error> {
        let Some(plan) = self.trailing_float_prefix(
            st,
            paragraphs,
            first_index,
            styles,
            measured_tables,
            force_break_before,
        ) else {
            return Ok(None);
        };

        let body_index = first_index + plan.headings.len();
        for (offset, placement) in plan.headings.into_iter().enumerate() {
            accept_frame(st, first_index + offset, placement, storage)?;
        }
        st.advance_column_or_new_page_with_storage(storage)?;
        st.record_paragraph_origin_with_storage(
            ParagraphOrigin {
                paragraph_index: body_index,
                spacing_before: 0.0,
                source_vpos_base: plan.consumed_source,
                flow_start: 0.0,
                flow_end: plan.body.occupied_bottom,
            },
            storage,
        )?;
        st.record_stored_column_origin(Some((plan.consumed_source, 0.0)));
        accept_frame(st, body_index, plan.body, storage)?;
        st.record_previous_layout_paragraph(Some(body_index));
        Ok(Some(body_index))
    }

    fn trailing_float_prefix(
        &self,
        st: &TypesetState,
        paragraphs: &[Paragraph],
        first_index: usize,
        styles: &ResolvedStyleSet,
        measured_tables: &[MeasuredTable],
        force_break_before: &HashSet<usize>,
    ) -> Option<TrailingFloatPrefix> {
        if !st.profile.hwp5_stored_pagination_layout()
            || st.profile.session_edited()
            || st.col_count != 1
            || st.current_zone_y_offset != 0.0
            || st.current_endnote_flow
            || st.current_footnote_height != 0.0
            || !st.current_height.is_finite()
            || st.has_deferred_table_controls()
        {
            return None;
        }

        let first = paragraphs.get(first_index)?;
        let second = paragraphs.get(first_index + 1)?;
        let body = paragraphs.get(first_index + 2)?;
        let following = paragraphs.get(first_index + 3)?;
        let first_origin = stored_line_origin(first)?;
        let second_origin = stored_line_origin(second)?;
        let consumed_source = stored_line_origin(body)?;
        if second_origin <= 0 || second_origin >= first_origin || consumed_source <= second_origin {
            return None;
        }

        let preceding = st.current_items.as_slice();
        let [PageItem::PartialTable {
            para_index: terminal,
            control_index,
            end_row,
            is_continuation: true,
            end_cut,
            ..
        }, guides @ ..] = preceding
        else {
            return None;
        };
        let Control::Table(terminal_table) =
            paragraphs.get(*terminal)?.controls.get(*control_index)?
        else {
            return None;
        };
        if guides.is_empty()
            || !end_cut.is_empty()
            || *end_row != usize::from(terminal_table.row_count)
            || terminal.checked_add(guides.len() + 1)? != first_index
        {
            return None;
        }
        let mut source = first_origin;
        for (n, item) in guides.iter().rev().enumerate() {
            let PageItem::FullParagraph { para_index } = item else {
                return None;
            };
            if para_index.checked_add(n + 1)? != first_index {
                return None;
            }
            let guide = paragraphs.get(*para_index)?;
            let start = stored_line_origin(guide)?;
            let line = &guide.line_segs[0];
            if !guide.controls.is_empty()
                || !unforced_style(guide, styles)
                || line.line_spacing < 0
                || start
                    .checked_add(line.line_height)?
                    .checked_add(line.line_spacing)?
                    != source
            {
                return None;
            }
            source = start;
        }

        let first_table = source_table(first)?;
        let second_table = source_table(second)?;
        let body_table = source_table(body)?;
        if first_table.row_count != 1
            || second_table.row_count != 1
            || body_table.row_count < 2
            || !stored_plain_table_source_is_current(first_table)
            || !stored_plain_table_source_is_current(second_table)
            || !stored_complete_table_source_is_current(body_table)
            || first_table.common.width != second_table.common.width
            || second_table.common.width != body_table.common.width
            || !following.controls.is_empty()
            || stored_line_origin(following).is_none()
            || (first_index..first_index + 3).any(|index| force_break_before.contains(&index))
        {
            return None;
        }

        let frame = |index, host: &Paragraph, next, table, frame_vpos| {
            if !unforced_style(host, styles) {
                return None;
            }
            let measured = measured_tables
                .iter()
                .find(|measured| measured.para_index == index && measured.control_index == 0)?;
            stored_empty_control_table_frame(
                host,
                next,
                table,
                measured.total_height,
                0.0,
                frame_vpos,
                self.dpi,
            )
        };
        let first = frame(first_index, first, second, first_table, 0)?;
        let second = frame(first_index + 1, second, body, second_table, 0)?;
        let body = frame(
            first_index + 2,
            body,
            following,
            body_table,
            consumed_source,
        )?;
        if first.anchor_y != 0.0 || body.anchor_y != 0.0 {
            return None;
        }

        let available = st.base_available_height();
        let headings_end = st.current_height + second.occupied_bottom;
        if headings_end > available
            || headings_end + body.occupied_bottom <= available
            || body.occupied_bottom > available
        {
            return None;
        }
        Some(TrailingFloatPrefix {
            headings: [
                place_after(first, st.current_height),
                place_after(second, st.current_height),
            ],
            body,
            consumed_source,
        })
    }
}

struct TrailingFloatPrefix {
    headings: [ParagraphFloatPlacement; 2],
    body: ParagraphFloatPlacement,
    consumed_source: i32,
}

fn stored_line_origin(paragraph: &Paragraph) -> Option<i32> {
    let [line] = paragraph.line_segs.as_slice() else {
        return None;
    };
    (paragraph.column_type == ColumnBreakType::None
        && paragraph.text.is_empty()
        && !paragraph.stored_text_partition_is_dirty()
        && !paragraph.cell_format_vpos_dirty
        && paragraph.source_line_seg_vertical_pos.is_none()
        && !super::is_synthetic_line_seg(line)
        && line.line_height > 0)
        .then_some(line.vertical_pos)
}

fn unforced_style(paragraph: &Paragraph, styles: &ResolvedStyleSet) -> bool {
    styles
        .para_styles
        .get(paragraph.para_shape_id as usize)
        .is_some_and(|style| {
            !style.page_break_before && style.spacing_before == 0.0 && style.spacing_after == 0.0
        })
}

fn source_table(paragraph: &Paragraph) -> Option<&Table> {
    let [Control::Table(table)] = paragraph.controls.as_slice() else {
        return None;
    };
    (!table.common.allow_overlap
        && table.common.vertical_offset == 0
        && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak)
        .then_some(table.as_ref())
}

fn place_after(mut frame: ParagraphFloatPlacement, offset: f64) -> ParagraphFloatPlacement {
    frame.anchor_y += offset;
    frame.table_top += offset;
    frame.occupied_bottom += offset;
    frame.stored_successor_line_origin = Some(frame.occupied_bottom);
    frame
}

fn accept_frame<S: Storage>(
    st: &mut TypesetState,
    para_index: usize,
    placement: ParagraphFloatPlacement,
    storage: &S,
) -> Result<(), S::Error> {
    st.record_paragraph_float_placement_with_storage((para_index, 0), placement, storage)?;
    st.append_item_with_storage(
        PageItem::Table {
            para_index,
            control_index: 0,
        },
        storage,
    )?;
    st.align_flow_to(placement.occupied_bottom);
    Ok(())
}

/// [#8480] 앞 부동 표의 마지막 조각 바로 뒤를 저장된 인라인 줄이
/// 소유하면 그보다 앞서 앵커된 부동 표가 그 공간을 가로챌 수 없다.
/// 다음 명시적 쪽 경계까지 원래 줄 사다리가 닫히는 경우에만 이월한다.
pub(super) fn stored_float_after_inline_tail(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
    forced: &HashSet<usize>,
    dpi: f64,
) -> Option<usize> {
    let [PageItem::PartialTable {
        para_index,
        control_index,
        is_continuation: true,
        end_row,
        end_cut,
        ..
    }] = st.current_items.as_slice()
    else {
        return None;
    };
    if *para_index + 1 != index
        || !end_cut.is_empty()
        || st.has_deferred_table_controls()
        || !st.profile.hwp5_stored_pagination_layout()
        || st.profile.session_edited()
        || st.col_count != 1
        || st.current_footnote_height != 0.0
        || st.current_zone_y_offset != 0.0
        || forced.contains(&index)
        || forced.contains(&(index + 1))
    {
        return None;
    }
    let previous = paragraphs.get(*para_index)?;
    let Control::Table(prev) = previous.controls.get(*control_index)? else {
        return None;
    };
    let host = paragraphs.get(index)?;
    let inline = paragraphs.get(index + 1)?;
    let [Control::Table(float)] = host.controls.as_slice() else {
        return None;
    };
    let anchor = stored_line_origin(host)?;
    let opening = stored_line_origin(inline)?;
    let (_, line) = crate::renderer::composer::stored_owned_tac_line(inline, 0)?;
    let last = previous.line_segs.last()?;
    if *end_row != usize::from(prev.row_count)
        || !crate::renderer::float_placement::is_para_topbottom_float(&prev.common)
        || !crate::renderer::float_placement::is_para_topbottom_float(&float.common)
        // 이월 표 자체를 저장 높이 한 상자로 수용하지 않는다. 행 분할은
        // 다음 쪽의 일반 측정 경로에 맡기고, 여기서는 앵커와 칸의 편집만 배제한다.
        || float.cells.iter().any(|cell| {
            cell.dirty_flag || cell.paragraphs.iter().any(|p| {
                p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty
            })
        })
        || float.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        || float.common.vertical_offset != 0
        || float.caption.is_some()
        || !unforced_style(host, styles)
        || !unforced_style(inline, styles)
        || last
            .vertical_pos
            .checked_add(last.line_height)?
            .checked_add(last.line_spacing)?
            != anchor
        || anchor >= opening
        || opening != crate::renderer::px_to_hwpunit(st.current_height, dpi)
        || crate::renderer::hwpunit_to_px(i32::try_from(float.common.height).ok()?, dpi)
            + st.current_height
            <= st.available_height()
    {
        return None;
    }
    let mut expected = opening
        .checked_add(line.line_height)?
        .checked_add(line.line_spacing)?;
    for (i, p) in paragraphs.iter().enumerate().skip(index + 2) {
        if crate::renderer::hwpunit_to_px(expected, dpi) > st.available_height() {
            return None;
        }
        if p.column_type == ColumnBreakType::Page {
            return Some(i);
        }
        if forced.contains(&i)
            || !p.controls.is_empty()
            || !unforced_style(p, styles)
            || stored_line_origin(p)? != expected
        {
            return None;
        }
        let line = &p.line_segs[0];
        expected = expected
            .checked_add(line.line_height)?
            .checked_add(line.line_spacing)?;
    }
    None
}

/// 본문보다 큰 나눌 수 없는 자리차지 표는 앵커 쪽에 들어가지 않는다. 다음 문단의 저장 줄이
/// 빈 앵커 줄 바로 뒤에서 시작하면 한/글이 그 쪽을 뒤 글로 채우고 표만 다음 쪽에 놓은 것이다
/// (docs#592 2·3쪽). 뒤 글의 저장 사다리가 쪽 처음으로 되감기는 문단이 표 쪽의 다음 경계다.
/// 돌려주는 값은 그 경계와 앵커 줄의 전진량(HU)이다.
pub(super) fn stored_body_overflowing_float(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
    forced: &HashSet<usize>,
    dpi: f64,
) -> Option<(usize, i32)> {
    if st.has_deferred_table_controls()
        || !st.profile.hwp5_stored_pagination_layout()
        || st.profile.session_edited()
        || st.col_count != 1
        || st.current_footnote_height != 0.0
        || st.current_zone_y_offset != 0.0
    {
        return None;
    }
    let host = paragraphs.get(index)?;
    let [Control::Table(float)] = host.controls.as_slice() else {
        return None;
    };
    let anchor = stored_line_origin(host)?;
    let line = &host.line_segs[0];
    let advance = line.line_height.checked_add(line.line_spacing)?;
    let margins = i32::from(float.outer_margin_top) + i32::from(float.outer_margin_bottom);
    let occupied = i32::try_from(float.common.height)
        .ok()?
        .checked_add(margins)?;
    if !crate::renderer::float_placement::is_para_topbottom_float(&float.common)
        || float.layout_page_break() != crate::model::table::TablePageBreak::None
        || float.caption.is_some()
        || float.cells.iter().any(|cell| cell.dirty_flag)
        || !unforced_style(host, styles)
        || crate::renderer::hwpunit_to_px(occupied, dpi) <= st.base_available_height()
        || anchor != crate::renderer::px_to_hwpunit(st.current_height, dpi)
    {
        return None;
    }
    let first_line = |p: &Paragraph| {
        p.line_segs
            .first()
            .filter(|line| {
                !p.stored_text_partition_is_dirty()
                    && !p.cell_format_vpos_dirty
                    && p.source_line_seg_vertical_pos.is_none()
                    && !super::is_synthetic_line_seg(line)
            })
            .map(|line| line.vertical_pos)
    };
    let mut previous = anchor.checked_add(advance)?;
    if first_line(paragraphs.get(index + 1)?)? != previous {
        return None;
    }
    for (i, p) in paragraphs.iter().enumerate().skip(index + 1) {
        let origin = first_line(p)?;
        if p.column_type == ColumnBreakType::Page || origin == 0 {
            return (i > index + 1).then_some((i, advance));
        }
        // 뒤 글도 한 쪽 안에서 차례로 내려가야 앵커 쪽의 본문이라고 볼 수 있다.
        if origin < previous
            || forced.contains(&i)
            || p.controls.iter().any(|c| matches!(c, Control::Table(_)))
            || crate::renderer::hwpunit_to_px(origin, dpi) > st.base_available_height()
        {
            return None;
        }
        previous = origin;
    }
    None
}
