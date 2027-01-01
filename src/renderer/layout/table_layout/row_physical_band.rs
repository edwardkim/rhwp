//! 논리 전진 예산과 실제 조각 끝의 내용 점유를 구분한다.

use super::{
    CellUnit, LayoutEngine, NestedTableCut, ResolvedStyleSet, RowCutResult,
    ROW_CUT_CAPACITY_FP_EPSILON_PX,
};
use crate::model::{
    control::Control,
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
    table::{Cell, Table, TablePageBreak},
};
use crate::renderer::hwpunit_to_px;

/// 같은 내용 컷의 수용 전진과 실제 마지막 상자를 재귀 부모까지 구분한다.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CutHeight {
    Capacity,
    Occupied,
}

#[derive(Clone, Copy)]
pub(super) enum ClosingLineBox {
    Flow,
    Page,
    Stored { slot: usize, advance: f64 },
}

#[derive(Clone, Copy)]
pub(super) enum RowCutCapacity<'a> {
    Content,
    Physical {
        deltas: &'a [f64],
        allow_stored_tail: bool,
    },
}

impl<'a> RowCutCapacity<'a> {
    pub(super) fn deltas(self) -> Option<&'a [f64]> {
        match self {
            Self::Content => None,
            Self::Physical { deltas, .. } => Some(deltas),
        }
    }

    pub(super) fn allows_stored_tail(self) -> bool {
        match self {
            Self::Content => true,
            Self::Physical {
                allow_stored_tail, ..
            } => allow_stored_tail,
        }
    }
}

fn continues_stored_line(previous: &LineSeg, next: &LineSeg) -> bool {
    previous.column_start == next.column_start
        && i64::from(next.vertical_pos)
            == i64::from(previous.vertical_pos)
                + i64::from(previous.line_height)
                + i64::from(previous.line_spacing)
}

fn plain_progressing_stored_paragraph(paragraph: &Paragraph) -> bool {
    // A single-column HWPX definition is cell metadata. The parser still
    // records it as MultiColumn to preserve the original break information.
    let plain_columns = match (paragraph.column_type, paragraph.controls.as_slice()) {
        (ColumnBreakType::None, []) => true,
        (ColumnBreakType::MultiColumn, [Control::ColumnDef(columns)]) => {
            paragraph.raw_break_type == 0x02 && columns.column_count == 1
        }
        _ => false,
    };
    !paragraph.stored_text_partition_is_dirty()
        && !paragraph.cell_format_vpos_dirty
        && plain_columns
        && paragraph.line_segs.iter().all(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
                && line.line_spacing >= 0
        })
        && paragraph
            .line_segs
            .windows(2)
            .all(|pair| continues_stored_line(&pair[0], &pair[1]))
}

impl LayoutEngine {
    /// An opening text paragraph and the two paragraphs following its saved
    /// rewind establish both axes of a stored HWPX row fragment. A sibling
    /// that already fit remains in the opening fragment.
    pub(crate) fn stored_plain_opening_row_cut(
        &self,
        table: &Table,
        row: usize,
        ordinary: &RowCutResult,
        physical_budget: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<RowCutResult> {
        let profile = self.profile.get();
        // HWPX→HWP 변환본에서도 저장 줄의 원점과 되감김은 같은 조각 경계를 가리킨다.
        if !profile.hwpx_stored_layout()
            || profile.hwp5_origin_hwpx()
            || profile.session_edited()
            || table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || ordinary.fully_consumed
        {
            return None;
        }

        let order = self.indexed_row_cut_cell_order(table, row);
        if order.len() < 2 || order.len() != ordinary.end_cut.len() {
            return None;
        }
        let mut source_cut = None;
        for (slot, (&index, &end)) in order.iter().zip(&ordinary.end_cut).enumerate() {
            let cell = &table.cells[index];
            let units = self.cell_units(cell, table, styles);
            if end == units.len() {
                continue;
            }
            // Two open cells would need joint proof of fragment ownership.
            if source_cut.is_some() || cell.dirty_flag {
                return None;
            }
            let [opening, restart, following, ..] = cell.paragraphs.as_slice() else {
                return None;
            };
            let boundary = opening.line_segs.len();
            if boundary < 2
                || boundary.abs_diff(end) != 1
                || opening.text.trim().is_empty()
                || opening.line_segs[0].vertical_pos != 0
                || ![opening, restart, following]
                    .into_iter()
                    .all(plain_progressing_stored_paragraph)
            {
                return None;
            }
            let restart_first = restart.line_segs.first()?;
            let restart_last = restart.line_segs.last()?;
            let following_first = following.line_segs.first()?;
            let opening_last = opening.line_segs.last()?;
            let next = units.get(boundary)?;
            if restart_first.vertical_pos != 0
                || opening_last.column_start != restart_first.column_start
                || !continues_stored_line(restart_last, following_first)
                || next.para_idx != 1
                || next.vis_start != 0
                || !next.page_frame_reset_before
                || (end > boundary && !next.empty_spacer)
                || !units[..boundary].iter().enumerate().all(|(line, unit)| {
                    unit.para_idx == 0
                        && unit.vis_start == line
                        && unit.vis_end == line + 1
                        && !unit.reflowed_line_slot
                        && !unit.empty_spacer
                })
            {
                return None;
            }
            let last_unit = &units[boundary - 1];
            let line_box = hwpunit_to_px(opening_last.line_height, self.dpi);
            let stored_advance = hwpunit_to_px(opening_last.line_spacing, self.dpi);
            let closing_advance = stored_advance.min((last_unit.height - line_box).max(0.0));
            source_cut = Some((slot, boundary, closing_advance));
        }

        let (slot, boundary, advance) = source_cut?;
        let mut end_cut = ordinary.end_cut.clone();
        end_cut[slot] = boundary;
        // The gap after the opening paragraph advances to a line owned by
        // another fragment. Charge the actual closing boxes and cell padding.
        let physical_height = self.row_cut_height_in_source_band(
            table,
            row,
            &[],
            &end_cut,
            styles,
            CutHeight::Occupied,
            ClosingLineBox::Stored { slot, advance },
        );
        if physical_height > physical_budget + ROW_CUT_CAPACITY_FP_EPSILON_PX {
            return None;
        }
        let padding = self.row_remaining_visible_padding_height(table, row, &[], styles);
        Some(RowCutResult {
            end_cut,
            hit_hard_break: true,
            fully_consumed: false,
            consumed_height: (physical_height - padding).max(0.0),
            physical_height: Some(physical_height),
        })
    }

    /// 글자처럼 취급한 그림으로 시작하는 저장 칸이 이 컷에 한 유닛도 두지 못하는가.
    ///
    /// 그림은 그 칸 첫 줄의 글자이므로 줄과 함께만 옮겨진다. 이웃 칸의 글만 앞 쪽에
    /// 남기는 컷은 저장본에 되감김이 없는 한 한/글이 만든 경계가 아니다.
    pub(crate) fn row_cut_strands_inline_picture(
        &self,
        table: &Table,
        row: usize,
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        Self::row_cut_cell_order(table, row)
            .into_iter()
            .zip(end_cut)
            .filter(|(_, end)| **end == 0)
            .any(|(index, _)| {
                let cell = &table.cells[index];
                let units = self.cell_units(cell, table, styles);
                let Some(para) = units
                    .first()
                    .and_then(|unit| cell.paragraphs.get(unit.para_idx))
                else {
                    return false;
                };
                cell.row_span == 1
                    && !crate::renderer::para_has_no_stored_line_segs(para)
                    && !crate::renderer::layout::para_has_non_whitespace_text(para)
                    && para.controls.iter().any(|control| {
                        matches!(control, Control::Picture(picture)
                            if picture.common.treat_as_char)
                    })
            })
    }

    /// The selected cut can finish one cell's text while a sibling cell's
    /// indivisible picture and empty anchor both belong to the next page.
    pub(crate) fn row_cut_separates_text_from_unstored_picture(
        &self,
        table: &Table,
        row: usize,
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut finished_text = false;
        let mut deferred_picture = false;
        for (slot, index) in Self::row_cut_cell_order(table, row).into_iter().enumerate() {
            let cell = &table.cells[index];
            let Some(&end) = end_cut.get(slot) else {
                return false;
            };
            let units = self.cell_units(cell, table, styles);
            if cell
                .paragraphs
                .iter()
                .any(|para| !crate::renderer::para_has_no_stored_line_segs(para))
            {
                return false;
            }
            if end < units.len() {
                let Some((index, picture)) =
                    crate::renderer::float_placement::unstored_standalone_topbottom_picture(cell)
                else {
                    return false;
                };
                if end != 0
                    || !picture.common.flow_with_text
                    || !units.last().is_some_and(|unit| {
                        unit.top_and_bottom_flow
                            && unit.non_inline_control_range == Some((index, index))
                    })
                {
                    return false;
                }
                deferred_picture = true;
            } else if end == units.len() {
                finished_text |= units.iter().any(|unit| {
                    unit.vis_start < unit.vis_end
                        && crate::renderer::layout::para_has_non_whitespace_text(
                            &cell.paragraphs[unit.para_idx],
                        )
                });
            } else {
                return false;
            }
        }
        finished_text && deferred_picture
    }

    /// 원본 병합 칸의 같은 문단이 저장 쪽 프레임에서 재시작하면 앞 슬롯은
    /// 수용과 물리 출력이 함께 소유한다. 마지막 테두리 접기도 같은 계약을 쓴다.
    pub(in crate::renderer::layout) fn stored_reset_span_owns_closing_slot(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        end: usize,
    ) -> bool {
        let Some((last, next)) = end
            .checked_sub(1)
            .and_then(|last| units.get(last).zip(units.get(end)))
        else {
            return false;
        };
        !last.reflowed_line_slot
            && last.para_idx == next.para_idx
            && next.page_frame_reset_before
            && !self.declared_opening_frame_closes_at_ink(table, cell, last)
            && self.stored_span_cut_preserves_line_slots(table, cell)
            && cell.paragraphs.get(last.para_idx).is_some_and(|para| {
                !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && last.vis_end.checked_sub(1).is_some_and(|line| {
                        para.line_segs
                            .get(line)
                            .is_some_and(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
                    })
            })
    }

    /// 표 높이는 첫 조각의 상자다. 모든 행에 걸친 칸의 되감김 앞 마지막 글줄 끝에 위아래
    /// 여백을 더한 값이 그 높이와 같으면 조각은 글줄에서 닫히고 뒤 줄 간격은 담지 않는다
    /// (문서 #816 110쪽: 47880 + 1400 + 282 = 표 높이 49562).
    fn declared_opening_frame_closes_at_ink(
        &self,
        table: &Table,
        cell: &Cell,
        last: &CellUnit,
    ) -> bool {
        if cell.row != 0 || cell.row_span != table.row_count {
            return false;
        }
        let Some(line) = last.vis_end.checked_sub(1).and_then(|line| {
            cell.paragraphs
                .get(last.para_idx)
                .and_then(|para| para.line_segs.get(line))
        }) else {
            return false;
        };
        let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
        let padding = crate::renderer::px_to_hwpunit(top + bottom, self.dpi);
        let ink_end = i64::from(line.vertical_pos) + i64::from(line.line_height);
        line.line_spacing > 0
            && (ink_end + i64::from(padding) - i64::from(table.common.height)).abs() <= 2
    }

    /// 셀 전체에 이어진 저장 줄 사다리의 마지막 글줄 끝. 첫 줄은 셀 안쪽 위 끝이나
    /// 첫 문단의 위 간격 아래에서 시작한다.
    pub(super) fn stored_cell_ink_height(
        &self,
        cell: &Cell,
        styles: &ResolvedStyleSet,
    ) -> Option<i32> {
        let before = cell
            .paragraphs
            .first()
            .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
            .map_or(0, |style| {
                crate::renderer::px_to_hwpunit(style.spacing_before, self.dpi)
            });
        let ink_height = |origin| {
            crate::renderer::float_placement::stored_plain_cell_ink_height_from(cell, origin)
        };
        ink_height(0).or_else(|| ink_height(before))
    }

    /// 독립 선언 최소 안의 마지막 저장 슬롯은 완결 수용량에 포함한다.
    /// 받아들인 컷의 잉크·안여백은 기존 Occupied 경로가 그대로 측정한다.
    /// 원본 유닛 높이를 늘려 이어받기 쪽에 종료 전진을 다시 더하지 않는다.
    pub(super) fn stored_complete_cell_slot_capacity(
        &self,
        cell: &Cell,
        table: &Table,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if start != 0
            || end != units.len()
            || cell.row_span != 1
            || cell.vertical_align != crate::model::table::VerticalAlign::Top
            || cell.height > i32::MAX as u32
            || !self.stored_plain_fragment_table(table)
        {
            return None;
        }
        // 셀 전체의 연속 저장 좌표가 마지막 줄 상자를 증명하면 뒤 줄간격은
        // 다음 소유자의 전진이다. 선언 높이에 남은 빈 밴드는 내용 컷과
        // 독립적으로 나눌 수 있으므로 그 간격으로 마지막 줄을 밀지 않는다.
        // 문단별 좌표가 재시작해 전체 종점이 없는 경우에만 슬롯을 예약한다.
        // 저장 사다리는 첫 문단의 위 간격만큼 내려서 시작할 수도 있다(#11143 4·6쪽 끝 행).
        if self.stored_cell_ink_height(cell, styles).is_some() {
            return None;
        }
        let last = units.last()?;
        let para = cell.paragraphs.get(last.para_idx)?;
        if last.empty_spacer
            || last.para_idx + 1 != cell.paragraphs.len()
            || last.vis_end != para.line_segs.len()
            || last.vis_start >= last.vis_end
            || last.following_line_advance != 0.0
        {
            return None;
        }
        let line = para.line_segs.last()?;
        let gap = crate::renderer::hwpunit_to_px(line.line_spacing, self.dpi);
        let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
        let complete = units.iter().map(|unit| unit.height).sum::<f64>() + gap + top + bottom;
        (gap > 0.0
            && crate::renderer::hwpunit_to_px(cell.height as i32, self.dpi)
                > complete + crate::renderer::hwpunit_to_px(2, self.dpi))
        .then_some(complete)
    }

    /// 실제 선택한 컷에 일반 글줄만 남는 재조판 행인지 확인한다.
    /// 바깥 프레임을 쓰는 개체 viewport를 일반 글줄과 혼동하지 않는다.
    pub(crate) fn row_cut_has_plain_reflow_units(
        &self,
        table: &Table,
        row: usize,
        start_cut: &[usize],
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> bool {
        if !self.row_uses_outer_fragment_frame(table, row) {
            return false;
        }
        let (cut, _) =
            self.advance_row_cut_for_physical_band(table, row, start_cut, available, styles);
        let mut has_reflow_line = false;
        for (slot, index) in Self::row_cut_cell_order(table, row).into_iter().enumerate() {
            let cell = &table.cells[index];
            let units = self.cell_units(cell, table, styles);
            let start = start_cut.get(slot).copied().unwrap_or(0).min(units.len());
            let end = cut
                .end_cut
                .get(slot)
                .copied()
                .unwrap_or(start)
                .clamp(start, units.len());
            for unit in &units[start..end] {
                if unit.nested_row.is_some()
                    || unit.nested_table_fragment.is_some()
                    || unit.mixed_nested_fragment
                    || unit.top_and_bottom_flow
                    || unit.non_inline_control_range.is_some()
                {
                    return false;
                }
                has_reflow_line |= cell
                    .paragraphs
                    .get(unit.para_idx)
                    .is_some_and(crate::renderer::para_has_no_stored_line_segs);
            }
        }
        has_reflow_line
    }

    /// 앞 쪽 꼬리의 무료 spacer는 바로 뒤 저장 프레임이 재시작함을 확인한다.
    /// 새 조각의 빈 줄은 양의 높이를 가진 상태로 같은 컷의 예약과 paint에 남긴다.
    pub(super) fn physical_start_after_leading_spacers(
        &self,
        cell: &Cell,
        table: &Table,
        units: &[CellUnit],
        start: usize,
        styles: &ResolvedStyleSet,
    ) -> usize {
        if start == 0 {
            return start;
        }
        let mut next = start.min(units.len());
        while units
            .get(next)
            .is_some_and(|unit| self.is_free_leading_spacer(cell, table, unit, styles))
        {
            next += 1;
        }
        let restarts_after = units.get(next).is_some_and(|unit| {
            unit.hard_break_before || unit.stored_frame_break_before || unit.page_frame_reset_before
        });
        if next > start && restarts_after {
            next
        } else {
            start
        }
    }

    /// 같은 저장 줄의 TAC 표 본체와 위·아래 여백이 그 줄 상자를 실제로 소유한다.
    fn unit_owns_stored_inline_table_frame(&self, cell: &Cell, unit: &CellUnit) -> bool {
        if !(self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().hwpx_stored_layout())
        {
            return false;
        }
        let Some(para) = cell.paragraphs.get(unit.para_idx) else {
            return false;
        };
        if !para.text.trim().is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || crate::renderer::para_has_no_stored_line_segs(para)
        {
            return false;
        }
        para.controls.iter().enumerate().any(|(index, control)| {
            let Control::Table(child) = control else {
                return false;
            };
            if !child.common.treat_as_char
                || child.common.height == 0
                || self
                    .render_normalization
                    .borrow()
                    .table_text_reflowed(child)
            {
                return false;
            }
            let Some(line_index) = super::super::control_line_seg_index(para, index) else {
                return false;
            };
            let height = i64::from(child.common.height)
                + i64::from(child.outer_margin_top)
                + i64::from(child.outer_margin_bottom);
            unit.vis_start <= line_index
                && line_index < unit.vis_end
                && para.line_segs.get(line_index).is_some_and(|line| {
                    line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && i64::from(line.line_height) == height
                })
        })
    }

    /// 바깥 조각의 예산은 행 전체가 아닌 표의 실제 프레임 소유로 정한다.
    /// 부모가 크기를 정하는 중첩 viewport는 자신의 예산을 유지한다.
    pub(crate) fn row_uses_outer_fragment_frame(&self, table: &Table, row: usize) -> bool {
        !self
            .nested_table_ptrs
            .borrow()
            .contains(&(table as *const Table as usize))
            && !Self::row_cut_cell_order(table, row).is_empty()
    }

    /// 현재 밴드가 실제로 소비하는 일반 글줄의 바깥 프레임이다.
    /// 먼 개체의 존재나 표의 중첩 깊이만으로 현재 컷의 소유자를 추정하지 않는다.
    pub(crate) fn row_cut_uses_outer_line_frame(
        &self,
        table: &Table,
        row: usize,
        start_cut: &[usize],
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> bool {
        if !self.row_uses_outer_fragment_frame(table, row) {
            return false;
        }
        if self.row_has_plain_line_units(table, row, styles) {
            return true;
        }
        // 내용 선택과 같은 물리 컷 생산자를 사용한다. 개체 viewport가 예약한
        // 몫까지 일반 글줄의 바깥 예산으로 다시 차감하지 않는다.
        let (cut, _) =
            self.advance_row_cut_for_physical_band(table, row, start_cut, available, styles);
        let mut has_content = false;
        for (slot, index) in Self::row_cut_cell_order(table, row).into_iter().enumerate() {
            let units = self.cell_units(&table.cells[index], table, styles);
            let start = start_cut.get(slot).copied().unwrap_or(0).min(units.len());
            let end = cut
                .end_cut
                .get(slot)
                .copied()
                .unwrap_or(start)
                .clamp(start, units.len());
            for unit in &units[start..end] {
                if self.unit_owns_stored_inline_table_frame(&table.cells[index], unit) {
                    return false;
                }
                if unit.nested_row.is_some()
                    || unit.nested_table_fragment.is_some()
                    || unit.mixed_nested_fragment
                    || unit.top_and_bottom_flow
                    || unit.non_inline_control_range.is_some()
                {
                    // 저장 부모 프레임이 없는 재구성 사다리는 이 viewport도
                    // 현재 바깥 조각 안에서 예약해야 한다. 자식 reset을 부모
                    // 쪽 프레임의 증거로 대신하지 않는다.
                    return !self.table_uses_stored_fragment_coordinates(table);
                }
                has_content = true;
            }
        }
        has_content
    }

    /// 내용 커서는 무높이 보조 spacer도 소비한다. 이어받은 조각의 실제
    /// 전진 범위는 이 공통 소유 판정으로 컷 선택과 물리 높이 측정에 전달한다.
    /// 다른 컷 경로의 원본 빈 문단 소유까지 이 전진 범위로 대체하지 않는다.
    /// 저장 빈 줄과 재조판 빈 문단의 유효 줄 상자는 제외하지 않는다.
    pub(super) fn cell_cut_flow_range(
        &self,
        cell: &Cell,
        table: &Table,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> std::ops::Range<usize> {
        let mut first = start.min(units.len());
        let mut last = end.clamp(first, units.len());
        if first > 0 {
            first = self
                .physical_start_after_leading_spacers(cell, table, units, first, styles)
                .min(last);
            if last == units.len() {
                while last > first
                    && self.is_free_leading_spacer(cell, table, &units[last - 1], styles)
                {
                    last -= 1;
                }
            }
        }
        first..last
    }

    /// 일반 셀이 없어 컷 슬롯이 비어도 시작 행의 잔여 물리 상자는 존재한다.
    /// 끝나는 병합 셀의 내용 요구는 기존 continuation demand가 별도로 예약한다.
    /// 블록 컷과 일반 셀 컷은 각자의 내용/물리 상자 계약을 유지한다.
    pub(crate) fn carried_span_row_physical_height(
        table: &Table,
        row: usize,
        start_cut: &[usize],
        start_cut_is_block: bool,
        carried: Option<f64>,
    ) -> Option<f64> {
        let height = carried.filter(|height| height.is_finite() && *height >= 0.0)?;
        if start_cut_is_block
            || !start_cut.is_empty()
            || table
                .cells
                .iter()
                .any(|cell| usize::from(cell.row) == row && cell.row_span == 1)
        {
            return None;
        }
        table
            .cells
            .iter()
            .any(|cell| {
                let first = usize::from(cell.row);
                cell.row_span > 1 && first <= row && row < first + usize::from(cell.row_span)
            })
            .then_some(height)
    }

    /// 수용 용량과 실제 마지막 줄 상자를 같은 유닛의 서로 다른 값으로 구분한다.
    /// 저장 슬롯이 없는 새 줄은 다음 줄 전진까지 들어가야 수용할 수 있다.
    /// 수용한 뒤 다음 조각으로 넘어가는 전진은 실제 끝 상자에 다시 포함하지 않는다.
    fn cut_trailing_advances(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> (f64, f64) {
        let stored =
            self.native_saved_reset_cut_trailing_trim(table, cell, units, start, end, styles);
        let Some(last) = end.checked_sub(1).and_then(|index| units.get(index)) else {
            return (stored, stored);
        };
        if start >= end || end >= units.len() {
            return (stored, stored);
        }
        if let Some(spacing) =
            self.mixed_child_next_paragraph_spacing(table, cell, units, start, end, styles)
        {
            return (stored.max(spacing), stored.max(spacing));
        }
        let original_slot = !last.reflowed_line_slot
            && cell.paragraphs.get(last.para_idx).is_some_and(|para| {
                !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && last.vis_end.checked_sub(1).is_some_and(|line| {
                        para.line_segs.get(line).is_some_and(|seg| {
                            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        })
                    })
            });
        let paragraph_end = last.para_idx != units[end].para_idx;
        // 원본 병합 칸의 같은 문단이 저장 쪽 프레임에서 재시작하면,
        // 앞 조각은 수용할 때 예약한 마지막 줄 슬롯도 실제로 소유한다.
        // 그 줄간격을 잉크 끝 trim으로 회수하면 예약과 paint의 하단이 달라진다.
        if self.stored_reset_span_owns_closing_slot(table, cell, units, end) {
            return (0.0, 0.0);
        }
        let following = self.stored_span_line_tail_spacing(last);
        // 문단 끝 유닛에는 줄간격과 문단 뒤 간격이 함께 들어 있다.
        // 다음 문단이 다른 조각에 속하면 두 간격 모두 그 소유자에게 넘긴다.
        // 마지막 글줄의 뒤 간격을 확인한 일반 텍스트 유닛에만 적용한다.
        let following = if paragraph_end && following > 0.0 {
            following
                + cell
                    .paragraphs
                    .get(last.para_idx)
                    .and_then(|para| styles.para_styles.get(para.para_shape_id as usize))
                    .map_or(0.0, |style| style.spacing_after.max(0.0))
        } else {
            following
        };
        let capacity = if original_slot && paragraph_end {
            following
        } else {
            0.0
        };
        let occupied = if paragraph_end || !original_slot {
            following
        } else {
            0.0
        };
        let child_closing =
            self.stored_transparent_child_closing_advance(table, cell, units, start, end, styles);
        (
            stored.max(capacity),
            stored.max(occupied).max(child_closing),
        )
    }

    /// 저장 줄이 증언한 컷의 수용량만 완화한다. 새 줄의 잉크 높이로 용량을 늘리지 않는다.
    pub(super) fn row_cut_capacity_trailing_trim(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> f64 {
        self.cut_trailing_advances(table, cell, units, start, end, styles)
            .0
    }

    /// 수용된 컷의 실제 끝 상자. 문단 간격·빈 줄·개체의 점유는 그대로 유지한다.
    pub(super) fn physical_cut_trailing_trim(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> f64 {
        self.cut_trailing_advances(table, cell, units, start, end, styles)
            .1
    }

    /// 한 칸짜리 자식 표의 선언 높이가 되감김 앞 마지막 줄의 상자에서 정확히 끝나면, 그 컷은
    /// 원본이 저장한 첫 조각이다. 다음 줄이 0 이 아닌 자리로 되감겨도 같은 증거다
    /// (문서 #348 57쪽: 선언 12442HU = 안 여백 282 + 원점 11360 + 줄 800, 다음 줄 원점 800).
    pub(super) fn opening_closes_declared_child_frame(
        &self,
        child: &Table,
        cut: &NestedTableCut,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let ([cell], [end]) = (child.cells.as_slice(), cut.end_cut.as_slice()) else {
            return false;
        };
        if !self.stored_cell_objects_keep_origin()
            || child.common.treat_as_char
            || child.common.height >= 0x8000_0000
            || cell.dirty_flag
            || cut.start_cut.iter().any(|unit| *unit != 0)
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return false;
        }
        let units = self.cell_units(cell, child, styles);
        let Some((last_unit, next_unit)) = end
            .checked_sub(1)
            .and_then(|last| Some((units.get(last)?, units.get(*end)?)))
        else {
            return false;
        };
        let line = |unit: &CellUnit, last: bool| {
            let lines = super::stored_frame_picture_lines::source_physical_lines(
                cell.paragraphs.get(unit.para_idx)?,
                unit,
            )?;
            let line = if last { lines.last() } else { lines.first() }?;
            (line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0).then_some(line)
        };
        let (Some(last), Some(next)) = (line(last_unit, true), line(next_unit, false)) else {
            return false;
        };
        let (_, _, top, bottom) = self.resolve_cell_padding(cell, child);
        let closed = hwpunit_to_px(last.vertical_pos.saturating_add(last.line_height), self.dpi)
            + top
            + bottom;
        next.vertical_pos < last.vertical_pos
            && (hwpunit_to_px(child.common.height as i32, self.dpi) - closed).abs()
                <= hwpunit_to_px(2, self.dpi)
    }

    /// 한 셀의 원본 유닛을 그대로 투영한 부모도 같은 컷의 후행 전진을 넘긴다.
    /// 줄 뒤 간격만 감소 한도로 사용하며, 자식의 선언된 빈 물리 띠는 회수하지 않는다.
    pub(super) fn projected_cut_trailing_advance(
        &self,
        child: &Table,
        cut: &NestedTableCut,
        styles: &ResolvedStyleSet,
        purpose: CutHeight,
    ) -> f64 {
        let [cell] = child.cells.as_slice() else {
            return 0.0;
        };
        if cut.start_row != 0 || cut.end_row != 1 || cut.is_block_split || cut.start_cut_is_block {
            return 0.0;
        }
        let units = self.cell_units(cell, child, styles);
        let start = cut.start_cut.first().copied().unwrap_or(0).min(units.len());
        let end = cut
            .end_cut
            .first()
            .copied()
            .unwrap_or(units.len())
            .clamp(start, units.len());
        if start == end || end == units.len() {
            return 0.0;
        }
        let trailing = match purpose {
            CutHeight::Capacity => {
                self.row_cut_capacity_trailing_trim(child, cell, &units, start, end, styles)
            }
            CutHeight::Occupied => {
                self.physical_cut_trailing_trim(child, cell, &units, start, end, styles)
            }
        };
        trailing.max(self.continued_cut_nested_atom_tail(cell, &units, start, end, styles))
    }

    /// 행 컷에서 나뉜 칸이 모두 한/글이 저장한 쪽 경계에서 이어지는가.
    ///
    /// 나뉜 칸이 없으면 저장된 분할과 같다고 볼 근거가 없으므로 `false`.
    pub(crate) fn row_cut_closes_stored_page_frame(
        &self,
        table: &Table,
        row: usize,
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut split = false;
        for (slot, cell) in self
            .indexed_row_cut_cell_order(table, row)
            .into_iter()
            .filter_map(|index| table.cells.get(index))
            .enumerate()
        {
            let Some(&end) = end_cut.get(slot) else {
                return false;
            };
            if end >= self.cell_units(cell, table, styles).len() {
                continue;
            }
            if !self.cell_unit_opens_stored_page_frame(cell, table, styles, end) {
                return false;
            }
            split = true;
        }
        split
    }

    /// 한 칸 표의 첫 조각이 `available` 안에서 자리차지 중첩 표만 든 문단으로 끝나고
    /// 뒤에 내용이 남는가. 이 유닛은 뒤 줄간격 없이 표 바깥 상자만 소유한다.
    pub(crate) fn first_fragment_ends_with_nested_table_box(
        &self,
        table: &Table,
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let [cell] = table.cells.as_slice() else {
            return false;
        };
        let (cut, _) = self.advance_row_cut_for_physical_band(table, 0, &[], available, styles);
        let end = cut.end_cut.first().copied().unwrap_or(0);
        let units = self.cell_units(cell, table, styles);
        if end >= units.len() {
            return false;
        }
        end.checked_sub(1)
            .and_then(|index| cell.paragraphs.get(units[index].para_idx))
            .is_some_and(|para| {
                para.text.is_empty()
                    && matches!(para.controls.as_slice(), [Control::Table(child)]
                        if !child.common.treat_as_char
                            && child.common.text_wrap
                                == crate::model::shape::TextWrap::TopAndBottom)
            })
    }

    /// 이어받은 자리차지 표의 컷을 나란한 칸이 함께 저장한 쪽 되감김으로 되돌려 예산에 드는 컷을 준다.
    #[allow(clippy::too_many_arguments)]
    fn shared_stored_frame_cut_within(
        &self,
        table: &Table,
        row: usize,
        start_cut: &[usize],
        cut: &RowCutResult,
        physical_budget: f64,
        padding: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<RowCutResult> {
        let profile = self.profile.get();
        if start_cut.is_empty()
            || cut.fully_consumed
            || table.common.treat_as_char
            || table.common.text_wrap != crate::model::shape::TextWrap::TopAndBottom
            || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
        {
            return None;
        }
        let end =
            self.row_cut_at_shared_stored_page_frame(table, row, start_cut, &cut.end_cut, styles)?;
        let height = self.row_cut_height(table, row, start_cut, &end, styles, CutHeight::Capacity);
        if height > physical_budget + ROW_CUT_CAPACITY_FP_EPSILON_PX {
            return None;
        }
        let mut fitted = cut.clone();
        fitted.end_cut = end;
        fitted.hit_hard_break = true;
        fitted.consumed_height = (height - padding).max(0.0);
        fitted.physical_height = None;
        Some(fitted)
    }

    /// 실제 칸별 안여백과 같은 컷의 내용 점유로 물리 밴드 안의 유닛을 고른다.
    /// 안여백이 같아도 논리 전진 예산으로 되돌아가지 않는다.
    pub(crate) fn advance_row_cut_for_physical_band(
        &self,
        table: &Table,
        row: usize,
        start_cut: &[usize],
        physical_budget: f64,
        styles: &ResolvedStyleSet,
    ) -> (RowCutResult, f64) {
        // 외부 공동 앵커의 컷은 부모 패딩까지 포함한 물리 프레임과 비교했다.
        // 일반 칸 예산으로 바꾸며 같은 패딩을 다시 빼지 않는다.
        if let Some(cut) =
            self.advance_reflow_external_row_cut(table, row, start_cut, physical_budget, styles)
        {
            return (cut, physical_budget);
        }
        let padding = self.row_remaining_visible_cell_padding(table, row, start_cut, styles);
        let max_padding = padding.iter().copied().fold(0.0, f64::max);
        let mut physical_cut_budget = physical_budget;
        let mut previous_cut = None;
        let mut allow_stored_tail = true;
        let mut shared_frame: Option<(RowCutResult, f64)> = None;
        loop {
            let budget = (physical_cut_budget - max_padding).max(0.0);
            let deltas: Vec<f64> = padding
                .iter()
                .map(|value| (physical_cut_budget - value).max(0.0) - budget)
                .collect();
            let cut = self.advance_row_cut_inner(
                table,
                row,
                start_cut,
                budget,
                styles,
                RowCutCapacity::Physical {
                    deltas: &deltas,
                    allow_stored_tail,
                },
            );
            // 예산을 줄여 고른 컷도 되감김에서 끝나면 그 컷의 높이를 그대로 쓴다.
            if shared_frame
                .as_ref()
                .is_some_and(|(fitted, _)| fitted.end_cut == cut.end_cut)
            {
                return (cut, budget);
            }
            if shared_frame.is_none() {
                if let Some(fitted) = self.advance_reflow_nested_closing_band(
                    table,
                    row,
                    start_cut,
                    cut.clone(),
                    physical_budget,
                    styles,
                ) {
                    return (fitted, budget);
                }
            }
            let required = self.row_cut_height(
                table,
                row,
                start_cut,
                &cut.end_cut,
                styles,
                CutHeight::Capacity,
            );
            let excess = (required - physical_budget).max(0.0);
            if excess > ROW_CUT_CAPACITY_FP_EPSILON_PX && std::env::var("RHWP_DIAG_SCAN").is_ok() {
                let owners: Vec<_> = Self::row_cut_cell_order(table, row)
                    .iter()
                    .enumerate()
                    .map(|(slot, &index)| {
                        let cell = &table.cells[index];
                        let units = self.cell_units(cell, table, styles);
                        let start = start_cut.get(slot).copied().unwrap_or(0).min(units.len());
                        let end = cut.end_cut[slot].clamp(start, units.len());
                        let advance = units[start..end]
                            .iter()
                            .map(|unit| unit.height)
                            .sum::<f64>();
                        let trim = self
                            .physical_cut_trailing_trim(table, cell, &units, start, end, styles);
                        (cell.col, start, end, advance, trim)
                    })
                    .collect();
                eprintln!(
                    "DIAG_SCAN PHYSICAL_REFIT r={row} start={start_cut:?} end={:?} physical={physical_budget:.3} budget={budget:.3} required={required:.3} owners={owners:?}",
                    cut.end_cut,
                );
            }
            // 나란한 칸 하나만 저장 쪽 되감김을 넘겨 예산이 넘쳤으면 그 칸을 되감김으로 되돌린다.
            // 예산을 줄여 다시 가르면 되감김에서 맞게 끝난 칸까지 한 줄 물러난다
            // (한/글 2020: 문서 #348 49쪽 — 왼쪽 칸이 저장된 되감김보다 한 줄 먼저 끝났다).
            if excess > ROW_CUT_CAPACITY_FP_EPSILON_PX && shared_frame.is_none() {
                if let Some(fitted) = self.shared_stored_frame_cut_within(
                    table,
                    row,
                    start_cut,
                    &cut,
                    physical_budget,
                    max_padding,
                    styles,
                ) {
                    shared_frame = Some((fitted, budget));
                }
            }
            // 실제 상자가 예산을 넘으면 옛 저장 reset까지의 꼬리 흡수는
            // 현재 컷의 수용 근거가 아니다. 원래 물리 예산에서 다시 선택해
            // 초과를 일으킨 허용량 때문에 정상 앞부분까지 물러나지 않는다.
            if excess > ROW_CUT_CAPACITY_FP_EPSILON_PX && allow_stored_tail {
                allow_stored_tail = false;
                physical_cut_budget = physical_budget;
                previous_cut = None;
                continue;
            }
            if excess <= ROW_CUT_CAPACITY_FP_EPSILON_PX
                || physical_cut_budget <= 0.0
                || previous_cut.as_ref() == Some(&cut.end_cut)
            {
                return shared_frame.unwrap_or((cut, budget));
            }
            previous_cut = Some(cut.end_cut);
            // 논리 컷이 아직 예약하지 않은 자식 상자·전진 전체를 다음 예산에 반영한다.
            // 초과분만 빼면 남은 여유가 그 예약을 상쇄해 같은 컷을 다시 고를 수 있다.
            let additional_reserve = (required - cut.consumed_height - max_padding).max(0.0);
            physical_cut_budget = (physical_cut_budget - excess)
                .min(physical_budget - additional_reserve)
                .max(0.0);
        }
    }
}
