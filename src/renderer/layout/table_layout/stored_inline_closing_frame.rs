//! 저장된 마지막 그림 글줄 프레임의 물리 높이.

use super::{LayoutEngine, ResolvedStyleSet};
use crate::model::control::Control;
use crate::model::paragraph::LineSeg;
use crate::model::table::{Table, TablePageBreak};
use crate::renderer::hwpunit_to_px;

impl LayoutEngine {
    /// 첫 Common 상자와 첫 그림 줄의 잉크·안여백이 정수 원본 단위에서 닫히면,
    /// 원점 0으로 다시 시작한 다음 그림의 전진은 다음 조각이 소유한다.
    /// 문단 로컬 원점만으로 쪽을 추정하거나 그림 자체의 높이를 줄이지 않는다.
    pub(super) fn stored_inline_picture_opening_tail(
        &self,
        table: &Table,
        cell: &crate::model::table::Cell,
        units: &[super::CellUnit],
        start: usize,
        end: usize,
    ) -> Option<f64> {
        if start != 0 || cell.row_span != 1 {
            return None;
        }
        if let Some(tail) = self.stored_inline_picture_run_tail(table, cell, units, end) {
            return Some(tail);
        }
        if end != 1 || !self.stored_inline_content_cell_frame(table, cell) {
            return None;
        }
        let closing = units.first()?;
        let next = units.get(end)?;
        if closing.para_idx != 0
            || closing.vis_start != 0
            || closing.vis_end != 1
            || next.para_idx != 1
            || next.vis_start != 0
        {
            return None;
        }
        let before = cell.paragraphs.first()?;
        let after = cell.paragraphs.get(1)?;
        let ([Control::Picture(picture)], [line]) =
            (before.controls.as_slice(), before.line_segs.as_slice())
        else {
            return None;
        };
        let next_line = after.line_segs.first()?;
        if !picture.common.treat_as_char
            || !before.text.trim().is_empty()
            || picture.common.vertical_offset != 0
            || picture.common.height != line.line_height as u32
            || picture.common.margin.top != 0
            || picture.common.margin.bottom != 0
            || line.vertical_pos != 0
            || next_line.vertical_pos != 0
            || line.column_start != next_line.column_start
            || line.segment_width != next_line.segment_width
            || line.line_spacing <= 0
            || !matches!(after.controls.as_slice(), [Control::Picture(next)] if next.common.treat_as_char)
        {
            return None;
        }
        let row = usize::from(cell.row);
        let rows = table.get_raw_row_heights();
        let prefix = rows.get(..row)?;
        if prefix.contains(&0) {
            return None;
        }
        let padding = cell.effective_padding(&table.padding);
        let prefix: u64 = prefix.iter().map(|&height| u64::from(height)).sum::<u64>()
            + u64::try_from(table.cell_spacing).ok()? * row as u64;
        let physical = prefix
            + line.line_height as u64
            + u64::try_from(padding.top).ok()?
            + u64::try_from(padding.bottom).ok()?;
        if physical != u64::from(table.common.height) {
            return None;
        }
        let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
        let stored_padding =
            hwpunit_to_px(i32::from(padding.top) + i32::from(padding.bottom), self.dpi);
        let epsilon = hwpunit_to_px(2, self.dpi);
        let advance = hwpunit_to_px(line.line_height.checked_add(line.line_spacing)?, self.dpi);
        if (top + bottom - stored_padding).abs() > epsilon
            || (closing.height - advance).abs() > epsilon
        {
            return None;
        }
        Some(
            hwpunit_to_px(line.line_spacing, self.dpi)
                .min((closing.height - hwpunit_to_px(line.line_height, self.dpi)).max(0.0)),
        )
    }

    /// 한 문단의 그림 글줄 여러 개가 첫 조각을 채우고 다음 글줄이 원점 0에서 다시 시작한 경우다.
    /// 표의 저장 높이가 첫 조각 마지막 글줄의 잉크 끝과 안여백에서 정확히 닫힐 때만,
    /// 마지막 글줄의 줄간격을 다음 조각이 소유한 전진으로 본다. 그림만 든 글줄은 글꼴 공급에 따라
    /// 표가 다시 조판되어도 바뀌지 않으므로, 재조판 여부가 아니라 저장 줄 자체의 유효성을 본다.
    fn stored_inline_picture_run_tail(
        &self,
        table: &Table,
        cell: &crate::model::table::Cell,
        units: &[super::CellUnit],
        end: usize,
    ) -> Option<f64> {
        let [para] = cell.paragraphs.as_slice() else {
            return None;
        };
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || cell.dirty_flag
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para
                .line_segs
                .iter()
                .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        {
            return None;
        }
        let (closing, next) = (units.get(end.checked_sub(1)?)?, units.get(end)?);
        let lines = &para.line_segs;
        let last = closing.vis_end.checked_sub(1)?;
        let line = lines.get(last)?;
        if next.vis_start != closing.vis_end
            || lines.get(next.vis_start)?.vertical_pos != 0
            || lines.first()?.vertical_pos != 0
            || line.line_spacing <= 0
            || !para.text.trim().is_empty()
            || para.controls.len() != lines.len()
            || !para.controls.iter().zip(lines).all(|(control, line)| {
                matches!(control, Control::Picture(picture)
                    if picture.common.treat_as_char
                        && picture.common.height == line.line_height as u32)
            })
            || !lines[..=last].windows(2).all(|pair| {
                pair[0]
                    .vertical_pos
                    .checked_add(pair[0].line_height)
                    .and_then(|end| end.checked_add(pair[0].line_spacing))
                    == Some(pair[1].vertical_pos)
            })
        {
            return None;
        }
        let row = usize::from(cell.row);
        let rows = table.get_raw_row_heights();
        let prefix = rows.get(..row)?;
        if prefix.contains(&0) {
            return None;
        }
        let padding = cell.effective_padding(&table.padding);
        let physical = prefix.iter().map(|&height| i64::from(height)).sum::<i64>()
            + i64::from(table.cell_spacing) * row as i64
            + i64::from(line.vertical_pos)
            + i64::from(line.line_height)
            + i64::from(padding.top)
            + i64::from(padding.bottom);
        if physical != i64::from(table.common.height) {
            return None;
        }
        Some(
            hwpunit_to_px(line.line_spacing, self.dpi)
                .min((closing.height - hwpunit_to_px(line.line_height, self.dpi)).max(0.0)),
        )
    }

    /// 일반 행의 마지막 원본 프레임이 그림 글줄로 다시 시작한 경우다.
    /// 앞 프레임의 줄 전진 합이나 행 전체의 최소를 현재 프레임에 재할당하지 않는다.
    /// 이 높이는 다음 컷의 측정과 실제 배치가 함께 소비하는 이어받기 상자가 된다.
    pub(crate) fn stored_inline_picture_closing_row_height(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
            || table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || !self.stored_row_boxes_exceed_first_frame(table)
            || table.cells.iter().any(|cell| {
                cell.row_span > 1
                    && usize::from(cell.row) <= row
                    && row < usize::from(cell.row) + usize::from(cell.row_span)
            })
        {
            return None;
        }
        let indices = Self::row_cut_cell_order(table, row);
        if indices.is_empty() || indices.len() != cut.len() {
            return None;
        }
        let mut height = 0.0_f64;
        let mut has_picture = false;
        for (&index, &start) in indices.iter().zip(cut) {
            let cell = table.cells.get(index)?;
            if cell.row as usize != row || cell.row_span != 1 || cell.dirty_flag {
                return None;
            }
            // 지원하는 그림은 자체 저장 줄에 든 TAC 개체뿐이다. 떠 있는 그림,
            // 여러 개체·글이 섞인 줄과 중첩 표는 별도의 소유 계약을 유지한다.
            for para in &cell.paragraphs {
                if para.stored_text_partition_is_dirty()
                    || para.cell_format_vpos_dirty
                    || para.line_segs.is_empty()
                    || para.line_segs.iter().any(|line| {
                        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                            || line.vertical_pos < 0
                            || line.line_height <= 0
                            || line.line_spacing < 0
                    })
                {
                    return None;
                }
                if !para.controls.is_empty() {
                    let ([Control::Picture(picture)], [line]) =
                        (para.controls.as_slice(), para.line_segs.as_slice())
                    else {
                        return None;
                    };
                    if !picture.common.treat_as_char
                        || !para.text.trim().is_empty()
                        || picture.common.vertical_offset != 0
                        || picture.common.height > line.line_height as u32
                        || picture.common.margin.top != 0
                        || picture.common.margin.bottom != 0
                    {
                        return None;
                    }
                }
            }
            let units = self.cell_units(cell, table, styles);
            if start == units.len() {
                continue;
            }
            let first = units.get(start)?;
            let para = cell.paragraphs.get(first.para_idx)?;
            let previous = cell.paragraphs.get(first.para_idx.checked_sub(1)?)?;
            let opening = para.line_segs.first()?;
            let previous_first = previous.line_segs.first()?;
            let previous_last = previous.line_segs.last()?;
            if first.vis_start != 0
                || opening.vertical_pos != 0
                || previous_first.vertical_pos <= 0
                || previous_last.vertical_pos <= 0
                || opening.column_start != previous_last.column_start
                || self.cell_cut_has_projected_lines(cell, table, styles, start, units.len())
            {
                return None;
            }
            let range = self.cell_cut_flow_range(cell, table, &units, start, units.len(), styles);
            let mut previous_top = 0;
            let mut bottom = 0;
            for unit in &units[range] {
                let para = cell.paragraphs.get(unit.para_idx)?;
                has_picture |= para
                    .controls
                    .iter()
                    .any(|control| matches!(control, Control::Picture(_)));
                for line in para.line_segs.get(unit.vis_start..unit.vis_end)? {
                    if line.vertical_pos < previous_top {
                        return None;
                    }
                    previous_top = line.vertical_pos;
                    bottom = bottom.max(line.vertical_pos.checked_add(line.line_height)?);
                }
            }
            let padding = cell.effective_padding(&table.padding);
            let physical = bottom
                .checked_add(i32::from(padding.top))?
                .checked_add(i32::from(padding.bottom))?;
            height = height.max(hwpunit_to_px(physical, self.dpi));
        }
        (has_picture && height > 0.0).then_some(height)
    }

    /// 검증된 마지막 그림 프레임 앞의 현재 저장 프레임이 소유하는 물리 띠다.
    /// 실제 원점0에서 시작한 내용 끝과 같은 컷의 점유 높이가 닫혀야 한다.
    pub(crate) fn stored_inline_picture_preceding_row_frame(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if !self.profile.get().hwp5_stored_pagination_layout()
            || !available.is_finite()
            || available <= 0.0
        {
            return None;
        }
        // 같은 원본 소유 질의가 다음 그림의 닫힌 최종 프레임도 검증한다.
        self.stored_inline_picture_closing_row_height(table, row, end, styles)?;
        let owners = Self::row_cut_cell_order(table, row);
        if !start.is_empty() && start.len() != owners.len() {
            return None;
        }
        let mut declared = 0.0_f64;
        let mut expected = 0.0_f64;
        let mut owns_frame = false;
        for (slot, (&owner, &stop)) in owners.iter().zip(end).enumerate() {
            let cell = table.cells.get(owner)?;
            if cell.height > i32::MAX as u32 {
                return None;
            }
            declared = declared.max(hwpunit_to_px(cell.height as i32, self.dpi));
            let units = self.cell_units(cell, table, styles);
            let begin = start.get(slot).copied().unwrap_or(0);
            if begin > stop || stop > units.len() {
                return None;
            }
            // 먼저 끝난 짧은 형제 셀은 다음 프레임의 쪽 소유를 대신하지 않는다.
            if stop == units.len() {
                continue;
            }
            if begin == stop {
                return None;
            }
            let first = &units[begin];
            let last = &units[stop - 1];
            let opening = cell.paragraphs.get(first.para_idx)?.line_segs.first()?;
            let closing_para = cell.paragraphs.get(last.para_idx)?;
            if first.vis_start != 0
                || opening.vertical_pos != 0
                || last.vis_end != closing_para.line_segs.len()
                || last.para_idx >= units[stop].para_idx
                || self.cell_cut_has_projected_lines(cell, table, styles, begin, stop)
            {
                return None;
            }
            let mut previous_top = 0;
            let mut bottom = 0;
            for unit in &units[begin..stop] {
                let paragraph = cell.paragraphs.get(unit.para_idx)?;
                for line in paragraph.line_segs.get(unit.vis_start..unit.vis_end)? {
                    if line.vertical_pos < previous_top {
                        return None;
                    }
                    previous_top = line.vertical_pos;
                    bottom = bottom.max(line.vertical_pos.checked_add(line.line_height)?);
                }
            }
            let padding = cell.effective_padding(&table.padding);
            let occupied = bottom
                .checked_add(i32::from(padding.top))?
                .checked_add(i32::from(padding.bottom))?;
            expected = expected.max(hwpunit_to_px(occupied, self.dpi));
            owns_frame = true;
        }
        let content = self.row_cut_content_height(table, row, start, end, styles);
        // 내용 끝·현재 빈 띠·다음 그림을 구분하고 이미 소비한 그림을 다시 예약하지 않는다.
        (owns_frame
            && (content - expected).abs() <= hwpunit_to_px(2, self.dpi)
            && available > content + hwpunit_to_px(2, self.dpi)
            && available < declared)
            .then_some(available)
    }
}
