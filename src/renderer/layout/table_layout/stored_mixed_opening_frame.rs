//! 선언된 셀의 첫 프레임과 그 안에서 끝난 자식 source 프레임의 공통 점유.

use super::{
    row_block_cut::CellCutFrame, unit_diagnostics::trace_mixed_opening, LayoutEngine,
    ResolvedStyleSet,
};
use crate::model::{
    control::Control,
    paragraph::{LineSeg, Paragraph},
    table::{Cell, Table, TablePageBreak},
};
use crate::renderer::{float_placement::ParagraphFloatPlacement, hwpunit_to_px};

#[derive(Clone, Copy)]
pub(in crate::renderer::layout) struct StoredMixedOpeningFrame {
    pub physical_height: f64,
    pub content_height: f64,
}

impl LayoutEngine {
    /// 원본의 여러 행을 가진 손자 표 안에서 쪽이 갈리고 읽기 전용 줄
    /// 재구성으로 그 표가 첫 조각에 전부 들어오는 경우. 다음 문단의
    /// 원점은 손자 표의 이어진 행 다음이므로 반드시 0이지는 않다.
    pub(super) fn opening_ends_with_reflowed_nested_rows(
        &self,
        child: &Table,
        cut: &super::NestedTableCut,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let [inner] = child.cells.as_slice() else {
            return false;
        };
        let [end] = cut.end_cut.as_slice() else {
            return false;
        };
        if !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || child.row_count != 1
            || child.col_count != 1
            || child.layout_page_break() != TablePageBreak::RowBreak
            || child.common.treat_as_char
            || child.caption.is_some()
            || inner.dirty_flag
            || inner.text_direction != 0
            || cut.start_cut.iter().any(|u| *u != 0)
            || !self
                .render_normalization
                .borrow()
                .cell_has_current_render_partition(child, inner)
        {
            return false;
        }
        let units = self.cell_units(inner, child, styles);
        let Some((before, rest)) = units.split_at_checked(*end) else {
            return false;
        };
        let (Some(last), Some(next)) = (before.last(), rest.first()) else {
            return false;
        };
        let Some(last_row) = last.nested_row else {
            return false;
        };
        if last.para_idx + 1 != next.para_idx || next.vis_start != 0 {
            return false;
        }
        let (Some(host), Some(successor)) = (
            inner.paragraphs.get(last.para_idx),
            inner.paragraphs.get(next.para_idx),
        ) else {
            return false;
        };
        let [Control::Table(table)] = host.controls.as_slice() else {
            return false;
        };
        original(host)
            && original(successor)
            && host.text.trim().is_empty()
            && host.line_segs.len() == 1
            && successor.line_segs[0].vertical_pos < host.line_segs[0].vertical_pos
            && !table.common.treat_as_char
            && table.layout_page_break() == TablePageBreak::RowBreak
            && table.caption.is_none()
            && last_row + 1 == usize::from(table.row_count)
            && before
                .iter()
                .rev()
                .take_while(|u| u.para_idx == last.para_idx)
                .any(|u| u.page_frame_reset_before && u.nested_row.is_some_and(|i| i > 0))
    }

    /// 앞 글줄과 자리차지 표가 한 칸짜리 래퍼에 함께 든 경우다. 첫 자식 컷이
    /// 원본 조각 높이를 닫고, 다음 쪽으로 넘긴 줄 뒤 전진을 빼야 래퍼 선언과
    /// 정확히 일치할 때만 첫 물리 상자를 복구한다. 호스트 원점은 이동하지 않는다.
    pub(super) fn prefixed_wrapper_opening_height(
        &self,
        table: &Table,
        start: &[usize],
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let [end] = end else { return None };
        let [cell] = table.cells.as_slice() else {
            return None;
        };
        if !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || start.iter().any(|n| *n != 0)
            || table.common.treat_as_char
            || table.caption.is_some()
            || table.layout_page_break() != TablePageBreak::RowBreak
            || cell.dirty_flag
            || cell.text_direction != 0
            || cell.paragraphs.len() < 2
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
        {
            return None;
        }
        let (host, prefix) = cell.paragraphs.split_last()?;
        let [Control::Table(child)] = host.controls.as_slice() else {
            return None;
        };
        let [origin] = host.line_segs.as_slice() else {
            return None;
        };
        if !original(host)
            || !host.text.trim().is_empty()
            || origin.vertical_pos <= 0
            || child.row_count <= 1
            || child.col_count != 1
            || child.caption.is_some()
            || child.common.treat_as_char
            || !child.common.flow_with_text
            || child.common.allow_overlap
            || child.common.vertical_offset > i32::MAX as u32
            || child.common.text_wrap != crate::model::shape::TextWrap::TopAndBottom
            || child.common.vert_rel_to != crate::model::shape::VertRelTo::Para
            || child.layout_page_break() != TablePageBreak::RowBreak
            || prefix
                .iter()
                .any(|p| !original(p) || !p.controls.is_empty())
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        let restart = units.get(*end)?;
        if !restart.page_frame_reset_before || !restart.hard_break_before {
            return None;
        }
        let split =
            self.nested_table_split_from_cut_units(cell, table, styles, 0, *end, prefix.len())?;
        let cut = split.recursive_cut.as_ref()?;
        let [last] = cut.end_cut.as_slice() else {
            return None;
        };
        let row = cut.end_row.checked_sub(1)?;
        if split.terminal
            || cut.start_row != 0
            || !cut.start_cut.is_empty()
            || cut.is_block_split
            || cut.start_cut_is_block
            || child.cells.len() != usize::from(child.row_count)
        {
            return None;
        }
        let inner = child.cells.get(row)?;
        let source = self.cell_units(inner, child, styles);
        let selected = source.get(last.checked_sub(1)?)?;
        let line = inner
            .paragraphs
            .get(selected.para_idx)?
            .line_segs
            .get(selected.vis_end.checked_sub(1)?)?;
        if inner.dirty_flag
            || inner.row_span != 1
            || usize::from(inner.row) != row
            || !source.get(*last)?.page_frame_reset_before
            || selected.reflowed_line_slot
            || line.line_spacing <= 0
            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        {
            return None;
        }
        let measured = self.nested_cut_physical_height(child, cut, styles);
        let expected = hwpunit_to_px(i32::try_from(child.common.height).ok()?, self.dpi);
        if !measured.is_finite() || (measured - expected).abs() > hwpunit_to_px(1, self.dpi) / 2.0 {
            return None;
        }
        let padding = cell.effective_padding(&table.padding);
        let closed = i64::from(padding.top)
            + i64::from(origin.vertical_pos)
            + i64::from(child.common.vertical_offset)
            + i64::from(child.outer_margin_top)
            + i64::from(child.common.height)
            + i64::from(child.outer_margin_bottom)
            + i64::from(padding.bottom)
            - i64::from(line.line_spacing);
        let height = i32::try_from(table.common.height).ok()?;
        (height > 0 && closed == i64::from(height)).then(|| hwpunit_to_px(height, self.dpi))
    }

    /// 원본 칸 높이가 여백만 담고 두 표의 첫 조각 높이가 함께 닫히는 경우.
    /// 읽기 전용 줄 재구성으로 자식이 한 줄 줄어들어 다음 문단 첫 줄까지
    /// 수용해도, 그 줄의 뒤 줄간격만 넘친다면 원래 상자를 넘기지 않는다.
    fn nested_opening_advance_frame(
        &self,
        parent: &Table,
        cell: &Cell,
        styles: &ResolvedStyleSet,
        end: usize,
    ) -> Option<StoredMixedOpeningFrame> {
        let host = cell.paragraphs.first()?;
        let child = match host.controls.as_slice() {
            [Control::Table(table)] => table,
            [Control::ColumnDef(columns), Control::Table(table)] if columns.column_count == 1 => {
                table
            }
            _ => return None,
        };
        let [inner] = child.cells.as_slice() else {
            return None;
        };
        let norm = self.render_normalization.borrow();
        if !original(host)
            || !host.text.trim().is_empty()
            || host.line_segs.len() != 1
            || host.line_segs[0].vertical_pos != 0
            || parent.layout_page_break() != TablePageBreak::RowBreak
            || parent.common.treat_as_char
            || parent.caption.is_some()
            || child.layout_page_break() != TablePageBreak::RowBreak
            || !child.common.flow_with_text
            || child.common.treat_as_char
            || child.common.vertical_offset != 0
            || child.outer_margin_top != 0
            || child.outer_margin_bottom != 0
            || child.caption.is_some()
            || inner.dirty_flag
            || inner.text_direction != 0
            || norm.table_frame_reflowed_without_cell_scope(parent)
            || norm.table_frame_reflowed_without_cell_scope(child)
            || norm.nested_table_has_reflowed_host(child)
            || !norm.cell_has_current_render_partition(parent, cell)
            || !norm.cell_has_current_render_partition(child, inner)
        {
            return None;
        }
        drop(norm);
        let prefix = self
            .stored_frame_row_plans
            .borrow()
            .get(&(parent as *const Table as usize))?
            .get(..usize::from(cell.row))?
            .iter()
            .sum::<f64>()
            + hwpunit_to_px(i32::from(parent.cell_spacing), self.dpi) * f64::from(cell.row);
        let content_height = hwpunit_to_px(i32::try_from(child.common.height).ok()?, self.dpi);
        let physical_height =
            content_height + hwpunit_to_px(i32::try_from(cell.height).ok()?, self.dpi);
        let epsilon = hwpunit_to_px(1, self.dpi) / 2.0;
        let declared = hwpunit_to_px(i32::try_from(parent.common.height).ok()?, self.dpi);
        if !prefix.is_finite() || (prefix + physical_height - declared).abs() > epsilon {
            return None;
        }
        let lines = self.cell_units(inner, child, styles);
        let closing = lines.get(end.checked_sub(1)?)?;
        let successor = lines.get(end)?;
        if closing.vis_start != 0
            || closing.vis_end != 1
            || closing.para_idx != successor.para_idx
            || successor.vis_start != closing.vis_end
            || closing.following_line_advance <= 0.0
        {
            return None;
        }
        // 실제로 선택된 줄이 다음 저장 프레임의 첫 줄이고 직전 문단이
        // 정확히 한 줄분 짧아졌을 때만 두 상자의 동일성을 인정한다.
        let previous = inner
            .paragraphs
            .get(closing.para_idx.checked_sub(1)?)?
            .line_segs
            .last()?;
        let line = inner.paragraphs.get(closing.para_idx)?.line_segs.first()?;
        let occupied = i64::from(previous.vertical_pos)
            + i64::from(previous.line_height)
            + i64::from(inner.effective_vertical_padding_hu(&child.padding));
        if previous.vertical_pos <= line.vertical_pos
            || line.vertical_pos < 0
            || previous.line_spacing < 0
            || previous.line_height <= 0
            || previous.line_height != line.line_height
            || previous.line_spacing != line.line_spacing
            || occupied + i64::from(previous.line_height) + i64::from(previous.line_spacing)
                != i64::from(child.common.height)
        {
            return None;
        }
        let owners = self.cell_units(cell, parent, styles);
        let advance = owners.get(..end)?.iter().map(|u| u.height).sum::<f64>();
        if advance <= content_height
            || advance - closing.following_line_advance > content_height
            || !owners
                .get(..=end)?
                .iter()
                .zip(&lines[..=end])
                .all(|(owner, line)| {
                    owner.mixed_nested_fragment
                        && !owner.mixed_nested_trailing
                        && owner.para_idx == 0
                        && !owner.reflowed_line_slot
                        && !line.reflowed_line_slot
                        && (owner.height - line.height).abs() <= epsilon
                })
        {
            return None;
        }
        Some(StoredMixedOpeningFrame {
            content_height,
            physical_height,
        })
    }

    /// 셀 선언 예산에 정확히 수용되는 source 컷이 자식의 첫 저장 프레임을
    /// 닫을 때, 예약 높이와 정렬 점유를 함께 반환한다. 전체 내용이 훨씬 큰
    /// page wrapper의 선언 높이를 현재 조각의 정렬 상자로 가져오지 않는다.
    pub(in crate::renderer::layout) fn stored_mixed_opening_frame(
        &self,
        parent: &Table,
        cell: &Cell,
        styles: &ResolvedStyleSet,
        start: usize,
        end: usize,
    ) -> Option<StoredMixedOpeningFrame> {
        let profile = self.profile.get();
        if start != 0
            || end == 0
            || (cell.height == 0
                && (!profile.hwp5_stored_pagination_layout()
                    || parent.layout_page_break() != TablePageBreak::RowBreak
                    || cell.paragraphs.len() != 1
                    || cell.paragraphs[0].controls.len() != 1
                    || cell.vertical_align != crate::model::table::VerticalAlign::Top))
            || cell.height > i32::MAX as u32
            || cell.row_span != 1
            || cell.text_direction != 0
            || cell.dirty_flag
            || profile.session_edited()
            || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
        {
            return None;
        }
        if self
            .render_normalization
            .borrow()
            .table_text_reflowed(parent)
        {
            if profile.hwp5_stored_pagination_layout()
                && cell.row > 0
                && cell.row.checked_add(1) == Some(parent.row_count)
                && cell.height > 0
                && cell.height as i32 == cell.effective_vertical_padding_hu(&parent.padding)
            {
                return self.nested_opening_advance_frame(parent, cell, styles, end);
            }

            return None;
        }
        let units = self.cell_units(cell, parent, styles);
        let last = units.get(end.checked_sub(1)?)?;
        let next = units.get(end)?;
        if !last.mixed_nested_fragment
            || !next.mixed_nested_fragment
            || last.para_idx != next.para_idx
        {
            return None;
        }
        let host_index = last.para_idx;
        let first = cell.paragraphs.first()?.line_segs.first()?;
        if first.vertical_pos != 0 {
            return None;
        }
        let mut previous = None;
        for (index, paragraph) in cell.paragraphs.iter().enumerate().take(host_index + 1) {
            if paragraph.stored_text_partition_is_dirty()
                || paragraph.cell_format_vpos_dirty
                || paragraph.line_segs.is_empty()
                || (index < host_index
                    && !crate::renderer::cell_paragraph_has_only_text_metadata(paragraph))
            {
                return None;
            }
            for line in &paragraph.line_segs {
                if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || line.vertical_pos < 0
                    || line.line_height <= 0
                    || previous.is_some_and(|origin| line.vertical_pos < origin)
                {
                    return None;
                }
                previous = Some(line.vertical_pos);
            }
        }
        let host = cell.paragraphs.get(host_index)?;
        let [Control::Table(child)] = host.controls.as_slice() else {
            return None;
        };
        let [child_cell] = child.cells.as_slice() else {
            return None;
        };
        if child.common.height == 0
            || child.common.height > i32::MAX as u32
            || child_cell.dirty_flag
            || child_cell.text_direction != 0
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return None;
        }
        let split = self.mixed_nested_split_from_cut(cell, parent, styles, 0, end, host_index)?;
        let cut = split.recursive_cut.as_ref()?;
        if cut.start_row != 0 || cut.start_cut.iter().any(|n| *n != 0) || cut.end_cut.len() != 1 {
            return None;
        }
        // 손자 표가 닫는 별도 첫 상자라면 자식의 전체 cell.height는 첫 쪽
        // 크기가 아니다. 부모 첫 조각 선언도 같은 컷을 증명할 때만 반영한다.
        if child.common.vertical_offset == 0
            && child.common.flow_with_text
            && next.hard_break_before
            && next.stored_frame_break_before
            && self
                .prefixed_wrapper_opening_height(child, &cut.start_cut, &cut.end_cut, styles)
                .is_some()
        {
            let padding = cell.effective_padding(&parent.padding);
            let content = i64::from(host.line_segs.first()?.vertical_pos)
                + i64::from(child.outer_margin_top)
                + i64::from(child.common.height)
                + i64::from(child.outer_margin_bottom);
            let physical = content + i64::from(padding.top) + i64::from(padding.bottom);
            let rows = self.indexed_raw_row_heights(parent);
            let preceding = rows
                .get(..usize::from(cell.row))?
                .iter()
                .map(|n| i64::from(*n) + i64::from(parent.cell_spacing))
                .sum::<i64>();
            if physical > 0 && physical + preceding == i64::from(parent.common.height) {
                return Some(StoredMixedOpeningFrame {
                    physical_height: hwpunit_to_px(i32::try_from(physical).ok()?, self.dpi),
                    content_height: hwpunit_to_px(i32::try_from(content).ok()?, self.dpi),
                });
            }
        }
        let child_end = cut.end_cut[0];
        let child_units = self.cell_units(child_cell, child, styles);
        let child_last = child_units.get(child_end.checked_sub(1)?)?;
        let child_next = child_units.get(child_end)?;
        let child_resets =
            child_next.stored_frame_break_before || child_next.page_frame_reset_before;
        let mut child_previous_origin = None;
        if child_units[..child_end].iter().any(|unit| {
            unit.mixed_nested_fragment
                || unit.nested_row.is_some()
                || unit.nested_table_fragment.is_some()
                || child_cell
                    .paragraphs
                    .get(unit.para_idx)
                    .is_none_or(|paragraph| {
                        paragraph.stored_text_partition_is_dirty()
                            || paragraph.cell_format_vpos_dirty
                            || !crate::renderer::cell_paragraph_has_only_text_metadata(paragraph)
                            || paragraph
                                .line_segs
                                .get(unit.vis_start..unit.vis_end)
                                .is_none_or(|lines| {
                                    lines.is_empty()
                                        || lines.iter().any(|line| {
                                            let invalid = line.tag
                                                & LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                                != 0
                                                || line.vertical_pos < 0
                                                || line.line_height <= 0
                                                || child_previous_origin.is_some_and(|origin| {
                                                    line.vertical_pos < origin
                                                });
                                            child_previous_origin = Some(line.vertical_pos);
                                            invalid
                                        })
                                })
                    })
        }) {
            return None;
        }
        if child_units
            .iter()
            .take(child_end)
            .skip(1)
            .any(|unit| unit.stored_frame_break_before)
            || child_cell
                .paragraphs
                .first()?
                .line_segs
                .first()?
                .vertical_pos
                != 0
        {
            return None;
        }
        let last_line = child_cell
            .paragraphs
            .get(child_last.para_idx)?
            .line_segs
            .get(child_last.vis_end.checked_sub(1)?)?;
        let padding = child_cell.effective_padding(&child.padding);
        let closed_height_hu = i64::from(last_line.vertical_pos)
            + i64::from(last_line.line_height)
            + i64::from(padding.top)
            + i64::from(padding.bottom);
        if last_line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
            return None;
        }
        let source_origin = hwpunit_to_px(host.line_segs.first()?.vertical_pos, self.dpi);
        let physical_height = hwpunit_to_px(cell.height as i32, self.dpi);
        let (_, _, top, bottom) = self.resolve_stored_nested_cell_padding(cell, parent, styles);
        // 부모 칸에 선언 높이가 없더라도 글 앞에 둔 표의 양수 오프셋은
        // 첫 조각에 남는다. 같은 자식 문단의 실제 줄 되감김과 첫 개체 높이가
        // 함께 닫힐 때만 그리기와 같은 원점과 여백으로 점유를 계산한다.
        if cell.height == 0 {
            if !child_resets
                || !next.stored_frame_break_before
                || child_last.para_idx != child_next.para_idx
                || child_last.vis_end != child_next.vis_start
                || child_last.vis_end == 0
                || child_cell
                    .paragraphs
                    .get(child_next.para_idx)?
                    .line_segs
                    .get(child_next.vis_start)?
                    .vertical_pos
                    != 0
                || closed_height_hu != i64::from(child.common.height)
                || child.caption.is_some()
                || parent.common.treat_as_char
                || child.common.vertical_offset == 0
                || child.common.vertical_offset > i32::MAX as u32
            {
                return None;
            }
            let content_height = ParagraphFloatPlacement::from_stored_head_host(
                host,
                child,
                0,
                source_origin,
                hwpunit_to_px(child.common.height as i32, self.dpi),
                self.dpi,
            )?
            .occupied_bottom;
            return Some(StoredMixedOpeningFrame {
                physical_height: top + content_height + bottom,
                content_height,
            });
        }
        if !child_resets {
            // HWPX는 같은 저장 줄을 쪽마다 되감지 않고 하나의 연속 사다리로
            // 보관할 수 있다. 이때 child 전체 캐시를 첫 조각 높이로 쓰지 않는다.
            // 온전한 child의 저장 잉크가 선언 상자를 닫는지 먼저 확인하고,
            // 부모의 선언 첫 상자에 정확히 들어가는 maximal source prefix만
            // 예약·정렬이 공유한다. 다음 줄도 들어가면 임의 컷이므로 기각한다.
            let full_ink =
                crate::renderer::float_placement::stored_plain_cell_ink_height(child_cell)?;
            if i64::from(full_ink) + i64::from(padding.top) + i64::from(padding.bottom)
                != i64::from(child.common.height)
            {
                return None;
            }
            let next_line = child_cell
                .paragraphs
                .get(child_next.para_idx)?
                .line_segs
                .get(child_next.vis_end.checked_sub(1)?)?;
            let next_height_hu = i64::from(next_line.vertical_pos)
                + i64::from(next_line.line_height)
                + i64::from(padding.top)
                + i64::from(padding.bottom);
            let placed_end = |height: i64| {
                i32::try_from(height).ok().and_then(|height| {
                    ParagraphFloatPlacement::from_stored_host(
                        host,
                        child,
                        0,
                        source_origin,
                        hwpunit_to_px(height, self.dpi),
                        self.dpi,
                    )
                    .map(|placement| placement.occupied_bottom)
                })
            };
            let content_height = placed_end(closed_height_hu)?;
            let next_content_height = placed_end(next_height_hu)?;
            return (content_height.is_finite()
                && content_height > 0.0
                && content_height + top + bottom <= physical_height
                && next_content_height + top + bottom > physical_height)
                .then_some(StoredMixedOpeningFrame {
                    physical_height,
                    content_height,
                });
        }
        if closed_height_hu != i64::from(child.common.height) {
            return None;
        }
        // 선언 예산의 maximal prefix가 같은 컷이어야 한다. 임의 쪽 컷이나
        // 전체 셀 높이를 조각 상자로 오인한 wrapper는 다음 유닛도 fit하므로 기각한다.
        // 이 컷 자체의 수용은 아래에서 닫힌 자식 상자의 실제 바닥으로 판정한다. 유닛 합에는
        // 자식 마지막 줄 뒤의 줄간격이 남아 있어, 들어가는 상자도 넘친 것으로 읽힌다.
        let frame = CellCutFrame::new(self, cell, parent, styles, &units, 0);
        let advance = units[..end].iter().map(|unit| unit.height).sum::<f64>();
        if frame.height_without_mixed_opening(end + 1, advance + next.height) <= physical_height {
            return None;
        }
        let child_height = hwpunit_to_px(child.common.height as i32, self.dpi);
        let placement = ParagraphFloatPlacement::from_stored_host(
            host,
            child,
            0,
            source_origin,
            child_height,
            self.dpi,
        )?;
        let content_height = placement.occupied_bottom;
        (content_height.is_finite()
            && content_height > 0.0
            && content_height + top + bottom <= physical_height)
            .then_some(StoredMixedOpeningFrame {
                physical_height,
                content_height,
            })
    }
}

pub(in crate::renderer::layout) struct StoredMixedOpeningCellFrame {
    pub content_height: f64,
    paragraph: usize,
    control: usize,
    placement: ParagraphFloatPlacement,
}

impl StoredMixedOpeningCellFrame {
    /// 정렬에서 측정한 같은 상대 상자를 실제 셀 원점으로 평행 이동한다.
    pub fn placement_for_host(
        &self,
        paragraph: usize,
        control: usize,
        origin: f64,
    ) -> Option<ParagraphFloatPlacement> {
        if (paragraph, control) != (self.paragraph, self.control) {
            return None;
        }
        let mut placement = self.placement;
        placement.anchor_y += origin;
        placement.table_top += origin;
        placement.occupied_bottom += origin;
        placement.stored_host_origin = placement.stored_host_origin.map(|value| value + origin);
        placement.stored_successor_line_origin = placement
            .stored_successor_line_origin
            .map(|value| value + origin);
        Some(placement)
    }
}

fn original(paragraph: &Paragraph) -> bool {
    !paragraph.stored_text_partition_is_dirty()
        && !paragraph.cell_format_vpos_dirty
        && !paragraph.line_segs.is_empty()
        && paragraph.line_segs.iter().all(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
                && line.line_spacing >= 0
        })
}

impl LayoutEngine {
    /// 선언된 부모 첫 상자와 실제 자식 첫 컷이 모두 닫히는 원본만 수용한다.
    /// 로컬 reset이나 남은 페이지 예산만으로 정렬 소유를 추정하지 않는다.
    pub(in crate::renderer::layout) fn stored_mixed_opening_cell_frame(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        start: usize,
        end: usize,
        measured_rows: &[f64],
    ) -> Option<StoredMixedOpeningCellFrame> {
        trace_mixed_opening(cell, "entry");
        if !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
            || table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || cell.dirty_flag
            || cell.row_span != 1
            || cell.text_direction != 0
            || start != 0
            || table
                .cells
                .iter()
                .any(|peer| peer.row <= cell.row && peer.row_span != 1)
        {
            return None;
        }
        trace_mixed_opening(cell, "original_cell");
        let row = usize::from(cell.row);
        let rows = self.indexed_raw_row_heights(table);
        // 앞 행은 중첩 표가 원본 cellSz보다 큰 실제 측정 상자를 소유할 수 있다.
        // 이미 수용한 그 행의 결과와 현재 행의 선언 프레임을 함께 읽는다.
        if !(0..row).all(|owner| self.whole_fragment_row_uses_measured_height(table, owner)) {
            return None;
        }
        let opening = measured_rows.get(..row)?.iter().sum::<f64>()
            + hwpunit_to_px(i32::from(table.cell_spacing), self.dpi) * row as f64
            + hwpunit_to_px(i32::try_from(*rows.get(row)?).ok()?, self.dpi);
        let declared = hwpunit_to_px(i32::try_from(table.common.height).ok()?, self.dpi);
        if (opening - declared).abs() > hwpunit_to_px(2, self.dpi) {
            return None;
        }
        trace_mixed_opening(cell, "accepted_parent_frame");
        let units = self.cell_units(cell, table, styles);
        let selected = units.get(..end)?;
        let closing = selected.last()?;
        let successor = units.get(end)?;
        if !closing.mixed_nested_fragment
            || !closing.mixed_nested_recursive
            || !successor.mixed_nested_fragment
            || successor.para_idx != closing.para_idx
            || !successor.stored_frame_break_before
            || !successor.hard_break_before
            || selected.iter().skip(1).any(|unit| {
                unit.hard_break_before
                    || unit.stored_frame_break_before
                    || unit.page_frame_reset_before
            })
            || selected.iter().any(|unit| {
                unit.reflowed_line_slot
                    || unit.empty_spacer
                    || unit.nested_row.is_some()
                    || unit.mixed_nested_trailing
                    || !original(&cell.paragraphs[unit.para_idx])
                    || (unit.mixed_nested_fragment
                        && (!unit.mixed_nested_recursive || unit.para_idx != closing.para_idx))
            })
        {
            return None;
        }
        let host_index = closing.para_idx;
        trace_mixed_opening(cell, "recursive_source_units");
        // 앞 문단의 로컬 원점을 셀 공통 원점으로 읽지 않는다.
        if !crate::renderer::cell_vpos_ladder_is_intact(&cell.paragraphs[..=host_index]) {
            return None;
        }
        let host = cell.paragraphs.get(host_index)?;
        let [Control::Table(child)] = host.controls.as_slice() else {
            return None;
        };
        if cell.paragraphs[..host_index]
            .iter()
            .any(|para| !para.controls.is_empty())
            || cell.paragraphs.first()?.line_segs.first()?.vertical_pos != 0
            || child.common.treat_as_char
            || !child.common.flow_with_text
            || child.caption.is_some()
            || child.row_count != 1
            || child.col_count != 1
            || child.layout_page_break() != TablePageBreak::RowBreak
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return None;
        }
        let split =
            self.mixed_nested_split_from_cut(cell, table, styles, start, end, host_index)?;
        trace_mixed_opening(cell, "original_child");
        let cut = split.recursive_cut?;
        if split.terminal
            || cut.start_row != 0
            || cut.end_row != 1
            || !cut.start_cut.is_empty()
            || cut.is_block_split
            || cut.start_cut_is_block
        {
            return None;
        }
        let [child_end] = cut.end_cut.as_slice() else {
            return None;
        };
        let [child_cell] = child.cells.as_slice() else {
            return None;
        };
        if child_cell.dirty_flag
            || child_cell
                .paragraphs
                .iter()
                .any(|para| !original(para) || !para.controls.is_empty())
        {
            return None;
        }
        let child_units = self.cell_units(child_cell, child, styles);
        trace_mixed_opening(cell, "recursive_child_cut");
        let last = child_units.get(child_end.checked_sub(1)?)?;
        let next = child_units.get(*child_end)?;
        let last_line = child_cell
            .paragraphs
            .get(last.para_idx)?
            .line_segs
            .get(last.vis_end.checked_sub(1)?)?;
        let next_line = child_cell
            .paragraphs
            .get(next.para_idx)?
            .line_segs
            .get(next.vis_start)?;
        let padding = child_cell.effective_padding(&child.padding);
        let declared = i64::from(last_line.vertical_pos)
            + i64::from(last_line.line_height)
            + i64::from(padding.top)
            + i64::from(padding.bottom);
        if !next.stored_frame_break_before
            || next_line.vertical_pos != 0
            || last_line.vertical_pos <= next_line.vertical_pos
            || declared != i64::from(child.common.height)
        {
            return None;
        }
        let height = self.nested_cut_physical_height(child, &cut, styles);
        trace_mixed_opening(cell, "closed_child_frame");
        if (height - hwpunit_to_px(i32::try_from(declared).ok()?, self.dpi)).abs()
            > hwpunit_to_px(2, self.dpi)
        {
            return None;
        }
        let origin = hwpunit_to_px(host.line_segs.first()?.vertical_pos, self.dpi);
        let placement =
            ParagraphFloatPlacement::from_stored_host(host, child, 0, origin, height, self.dpi)?;
        let visible_text_end = selected
            .iter()
            .filter(|unit| !unit.mixed_nested_fragment)
            .filter_map(|unit| {
                let line = cell
                    .paragraphs
                    .get(unit.para_idx)?
                    .line_segs
                    .get(unit.vis_end.checked_sub(1)?)?;
                Some(hwpunit_to_px(
                    line.vertical_pos.checked_add(line.line_height)?,
                    self.dpi,
                ))
            })
            .fold(0.0_f64, f64::max);
        trace_mixed_opening(cell, "accepted_geometry");
        Some(StoredMixedOpeningCellFrame {
            content_height: placement.occupied_bottom.max(visible_text_end),
            paragraph: host_index,
            control: 0,
            placement,
        })
    }
}
