//! 자식의 종료 RowCut과 뒤 원본 빈 줄이 닫는 같은 물리 프레임을 확인한다.

use super::{CellUnit, LayoutEngine, ResolvedStyleSet};
use crate::model::{
    control::Control,
    paragraph::LineSeg,
    shape::{TextWrap, VertAlign, VertRelTo},
    table::{Cell, Table},
};
use crate::renderer::hwpunit_to_px;

impl LayoutEngine {
    /// 완전한 자리차지 자식 뒤에서 원점으로 돌아온 빈 줄만 별도 조각으로
    /// 넘어왔다. 이전 조각이 차지한 자식 높이까지 일치할 때만 여백을 연다.
    pub(super) fn reset_line_closes_nested_cell(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
    ) -> bool {
        let [atom, tail] = units else { return false };
        let [host, blank] = cell.paragraphs.as_slice() else {
            return false;
        };
        // 단일 단 정의는 그리거나 높이를 차지하는 개체가 아니다.
        let child = match host.controls.as_slice() {
            [Control::Table(child)] => child,
            [Control::ColumnDef(col), Control::Table(child)] if col.column_count == 1 => child,
            _ => return false,
        };
        self.profile.get().hwp5_stored_pagination_layout()
            && !self.profile.get().session_edited()
            && !table.common.treat_as_char
            && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
            && !cell.dirty_flag
            && cell.row_span == 1
            && atom.para_idx == 0
            && tail.para_idx == 1
            && tail.page_frame_reset_before
            && !tail.reflowed_line_slot
            && blank.controls.is_empty()
            && blank.text.trim().is_empty()
            && host.text.trim().is_empty()
            && [host, blank].iter().all(|p| {
                !p.stored_text_partition_is_dirty()
                    && !p.cell_format_vpos_dirty
                    && matches!(p.line_segs.as_slice(), [line]
                        if line.vertical_pos == 0
                            && line.line_height > 0
                            && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
            })
            && !child.common.treat_as_char
            && child.common.flow_with_text
            && child.common.text_wrap == TextWrap::TopAndBottom
            && child.common.vert_rel_to == VertRelTo::Para
            && child.common.vert_align == VertAlign::Top
            && child.common.vertical_offset == 0
            && child.caption.is_none()
            && child.outer_margin_top == 0
            && child.outer_margin_bottom == 0
            && i32::try_from(child.common.height).is_ok_and(|height| {
                height > 0
                    && (atom.height - hwpunit_to_px(height, self.dpi)).abs()
                        < hwpunit_to_px(1, self.dpi) / 2.0
            })
    }

    /// 글 문단 뒤의 빈 끝 문단이 새 쪽 원점에서 다시 시작해 행의 마지막 조각을 혼자 닫는다.
    /// 한/글은 이 조각도 칸 여백을 갖춘 한 줄 상자로 그린다(문서 이슈 #347 9쪽: 빈 줄 1200HU 와
    /// 위아래 여백 276HU = 19.68px).
    pub(super) fn reset_line_closes_text_cell(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
    ) -> bool {
        let (Some(tail), Some((blank, before))) = (units.get(start), cell.paragraphs.split_last())
        else {
            return false;
        };
        let profile = self.profile.get();
        start > 0
            && start + 1 == units.len()
            && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            && !profile.session_edited()
            && !table.common.treat_as_char
            && !self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
            && !cell.dirty_flag
            && tail.para_idx == before.len()
            && tail.page_frame_reset_before
            && !tail.reflowed_line_slot
            && blank.controls.is_empty()
            && blank.text.trim().is_empty()
            && before.last().is_some_and(|text| {
                text.controls.is_empty()
                    && !text.text.trim().is_empty()
                    && !text.stored_text_partition_is_dirty()
                    && !text.cell_format_vpos_dirty
            })
            && !blank.stored_text_partition_is_dirty()
            && !blank.cell_format_vpos_dirty
            && matches!(blank.line_segs.as_slice(), [line]
                if line.vertical_pos == 0
                    && line.line_height > 0
                    && line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
    }

    /// 쪽 끝까지 채운 병합 행 묶음에서 새 쪽 원점으로 되감긴 빈 끝 문단만 다음 쪽에 남기는 컷.
    /// 앞 조각은 묶음의 물리 상자를 모두 차지하고, 다음 조각은 빈 줄 상자 하나로 이어진다
    /// (문서 이슈 #347 16·17쪽 행 56~57). 묶음 뒤에 빈 줄 상자가 더 들어갈 자리가 있으면
    /// 되감긴 자리가 실제 쪽 경계와 맞지 않으므로 적용하지 않는다.
    pub(crate) fn stored_block_closing_reset_cut(
        &self,
        table: &Table,
        rows: (usize, usize),
        remaining: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<Vec<usize>> {
        self.stored_block_closing_reset(table, rows, styles)
            .and_then(|(cut, carried)| (remaining < carried).then_some(cut))
    }

    /// 앞 쪽에서 상자를 닫은 병합 행 묶음이 이 조각에 남긴 빈 줄 상자의 높이. 시작 컷이
    /// [`Self::stored_block_closing_reset_cut`] 가 만든 컷일 때만 돌려준다. 묶음의 행들은
    /// 앞 조각이 이미 차지했으므로 이 조각에서 다시 세지 않는다.
    pub(crate) fn carried_block_closing_reset_height(
        &self,
        table: &Table,
        rows: (usize, usize),
        start_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        self.stored_block_closing_reset(table, rows, styles)
            .filter(|(cut, _)| cut.as_slice() == start_cut)
            .map(|(_, carried)| carried)
    }

    /// 되감긴 빈 끝 문단 앞까지의 묶음 컷과, 그 문단이 다음 조각에서 차지할 상자 높이.
    fn stored_block_closing_reset(
        &self,
        table: &Table,
        rows: (usize, usize),
        styles: &ResolvedStyleSet,
    ) -> Option<(Vec<usize>, f64)> {
        let mut cells = Self::row_block_cells(table, rows.0, rows.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        let mut carried = 0.0f64;
        let cut = cells
            .iter()
            .map(|cell| {
                let units = self.cell_units(cell, table, styles);
                let Some(tail) = units.len().checked_sub(1) else {
                    return 0;
                };
                if usize::from(cell.row) + usize::from(cell.row_span) != rows.1
                    || !self.reset_line_closes_text_cell(table, cell, &units, tail)
                {
                    return units.len();
                }
                let (_, _, top, bottom) =
                    self.resolve_stored_nested_cell_padding(cell, table, styles);
                carried = carried.max(units[tail].height + top + bottom);
                tail
            })
            .collect();
        (carried > 0.0).then_some((cut, carried))
    }

    /// 개체 host의 placeholder 줄 높이 대신 실제 자식 종료 상자로 뒤 줄 소유를 증명한다.
    /// 같은 자식 RowCut을 예약과 배치가 소비하므로 내용을 다시 추측하거나 합산하지 않는다.
    pub(super) fn closed_nested_frame_owns_following_empty_line(
        &self,
        cell: &Cell,
        table: &Table,
        unit: &CellUnit,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let check = || -> Option<()> {
            if cell.dirty_flag || self.profile.get().session_edited() {
                return None;
            }
            let previous_index = unit.para_idx.checked_sub(1)?;
            let previous = cell.paragraphs.get(previous_index)?;
            let paragraph = cell.paragraphs.get(unit.para_idx)?;
            if unit.vis_start != 0
                || unit.vis_end != 1
                || !paragraph.text.is_empty()
                || !paragraph.controls.is_empty()
                || cell.paragraphs.get(unit.para_idx + 1).is_some()
                || !previous.text.is_empty()
                || previous.line_segs.is_empty()
                || previous.line_segs.iter().any(|line| {
                    line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                        || line.vertical_pos < 0
                        || line.line_height <= 0
                })
                || [previous, paragraph].iter().any(|para| {
                    para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty
                })
            {
                return None;
            }
            let [line] = paragraph.line_segs.as_slice() else {
                return None;
            };
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.vertical_pos <= 0
                || line.line_height <= 0
                || line.text_height != line.line_height
                || line.baseline_distance <= 0
            {
                return None;
            }
            let mut child = None;
            for control in &previous.controls {
                match control {
                    Control::Table(nested) if child.is_none() => child = Some(nested.as_ref()),
                    Control::ColumnDef(columns) if columns.column_count == 1 => {}
                    _ => return None,
                }
            }
            let child = child?;
            if child.common.treat_as_char
                || child.common.text_wrap != TextWrap::TopAndBottom
                || child.common.vert_rel_to != VertRelTo::Para
                || child.common.vert_align != VertAlign::Top
                || child.common.vertical_offset != 0
                || child.caption.is_some()
            {
                return None;
            }
            let units = self.cell_units(cell, table, styles);
            let end = units.iter().position(|owner| std::ptr::eq(owner, unit))?;
            let start = units[..end].iter().rposition(|owner| {
                owner.para_idx == previous_index && owner.stored_frame_break_before
            })?;
            if !units[start..end].iter().all(|owner| {
                owner.para_idx == previous_index
                    && owner.mixed_nested_fragment
                    && owner.mixed_nested_recursive
                    && !owner.mixed_nested_trailing
            }) {
                return None;
            }
            let cut = self
                .mixed_nested_split_from_cut(cell, table, styles, start, end, previous_index)?
                .recursive_cut?;
            if !cut.end_cut.is_empty() {
                return None;
            }
            let physical = self.nested_cut_physical_height(child, &cut, styles)
                + hwpunit_to_px(
                    i32::from(child.outer_margin_top) + i32::from(child.outer_margin_bottom),
                    self.dpi,
                );
            ((physical - hwpunit_to_px(line.vertical_pos, self.dpi)).abs()
                <= hwpunit_to_px(2, self.dpi))
            .then_some(())
        };
        check().is_some()
    }
}
