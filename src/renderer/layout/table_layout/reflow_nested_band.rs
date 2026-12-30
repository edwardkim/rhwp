//! 재조판 중첩 행의 내용 컷과 쪽 끝의 빈 물리 띠를 함께 결정한다.

use super::{LayoutEngine, ResolvedStyleSet, RowCutResult};
use crate::model::{control::Control, table::Table};
use crate::renderer::hwpunit_to_px;

/// 부모 칸의 물리 예산을 공유하는 재조판 RowBreak 자식 프레임이다.
pub(super) fn owns_constrained_row_frame(
    para: &crate::model::paragraph::Paragraph,
    child: &Table,
) -> bool {
    super::reflow_nested_table_has_outer_frame(para, child)
        && child.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
        && !crate::renderer::float_placement::unrestricted_cell_float(&child.common)
}

pub(crate) struct ReflowNestedBand {
    pub parent_height: f64,
    pub last_row_height: f64,
}

/// 같은 행의 각 셀은 다른 자식 행에서 끊길 수 있다. 부모의 예약과
/// 자식의 마지막 행, 다음 쪽이 받을 물리 높이를 같은 컷에서 구한다.
pub(crate) struct ProjectedRowBand {
    pub(crate) cell_index: usize,
    pub(crate) para_index: usize,
    pub(crate) parent_height: f64,
    pub(crate) last_row_height: f64,
    pub(crate) remaining: Option<(usize, f64)>,
}

impl LayoutEngine {
    /// 어울림 표의 이어받은 조각은 쪽 위에서 바깥 여백을 다시 연다.
    pub(crate) fn continues_nested_row_frame(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        if start.is_empty() || !self.row_uses_outer_fragment_frame(table, row) {
            return false;
        }
        self.indexed_row_cut_cell_order(table,row)
            .into_iter()
            .zip(start)
            .any(|(index,&first)| {
                let cell=&table.cells[index];
                let units=self.cell_units(cell,table,styles);
                let Some(unit)=units.get(first) else { return false; };
                let Some(para)=cell.paragraphs.get(unit.para_idx) else { return false; };
                unit.nested_row.is_some_and(|r| r>0)
                    && crate::renderer::para_has_no_stored_line_segs(para)
                    && para.controls.iter().any(|control| {
                        matches!(control,Control::Table(child)
                            if !child.common.treat_as_char
                                && child.layout_page_break()==crate::model::table::TablePageBreak::RowBreak
                                && child.common.text_wrap==crate::model::shape::TextWrap::Square)
                    })
            })
    }

    /// 재조판한 자리차지 표가 셀 안에서 나뉜 경우에만 빈 종료 띠를 배분한다.
    /// 스캔 예산에는 자식의 닫는 여백이 포함되고, 이미 수용한 상자에서는
    /// 그 여백을 두 번 빼지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn continued_float_rows(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        available: f64,
        from_budget: bool,
        styles: &ResolvedStyleSet,
    ) -> Vec<ProjectedRowBand> {
        if end.is_empty() || !self.row_uses_outer_fragment_frame(table, row) {
            return Vec::new();
        }
        self.indexed_row_cut_cell_order(table, row)
            .into_iter()
            .enumerate()
            .filter_map(|(slot, index)| {
                let cell = &table.cells[index];
                let units = self.cell_units(cell, table, styles);
                let selected = units.get(start.get(slot).copied().unwrap_or(0)..*end.get(slot)?)?;
                let para_idx = selected.last()?.para_idx;
                let para = cell.paragraphs.get(para_idx)?;
                let visible = super::visible_host_table_lead(para, self.dpi).is_some();
                if !visible
                    && (!para.text.trim().is_empty()
                        || !crate::renderer::para_has_no_stored_line_segs(para))
                {
                    return None;
                }
                let first = selected
                    .iter()
                    .position(|u| u.para_idx == para_idx && u.nested_row.is_some())?;
                let cut = Self::nested_row_projection_cut(&selected[first..])?;
                if cut.end_cut.is_empty() || cut.end_row <= cut.start_row + 1 {
                    return None;
                }
                if visible && (first != 0 || cut.start_cut.is_empty()) {
                    return None;
                }
                let child = para.controls.iter().find_map(|c| {
                    if let Control::Table(t) = c {
                        Some(t)
                    } else {
                        None
                    }
                })?;
                if child.common.treat_as_char
                    || !(child.common.text_wrap == crate::model::shape::TextWrap::TopAndBottom
                        || (child.common.text_wrap == crate::model::shape::TextWrap::Square
                            && cut.start_row > 0
                            && first == 0))
                    || child.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
                {
                    return None;
                }
                let bottom = hwpunit_to_px(i32::from(child.outer_margin_bottom), self.dpi);
                let (_, _, pt, pb) = self.resolve_cell_padding(cell, table);
                // 원본 단일 칸의 첫 조각이 여러 행을 가진 자식 표 안에서 닫히면,
                // 부모에 실제로 들어가는 자식의 개체 높이를 보존한다.
                let opening = start.is_empty();
                if opening
                    && (table.cells.len() != 1
                        || cell.paragraphs.len() != 1
                        || first != 0
                        || cut.start_row != 0
                        || !cut.start_cut.is_empty()
                        || !self.profile.get().hwp5_stored_pagination_layout()
                        || self.profile.get().session_edited()
                        || child.caption.is_some()
                        || cell.dirty_flag
                        || !self.row_uses_reflow_physical_frame(child, cut.end_row - 1))
                {
                    return None;
                }
                let parent = if opening {
                    let declared =
                        hwpunit_to_px(i32::try_from(table.common.height).ok()?, self.dpi);
                    if declared > available + super::ROW_CUT_CAPACITY_FP_EPSILON_PX {
                        return None;
                    }
                    declared
                } else if from_budget {
                    available - pb
                } else {
                    available
                };
                let last = cut.end_row - 1;
                let mut before = cut.clone();
                before.end_row = last;
                before.end_cut.clear();
                let mut used = self.nested_cut_physical_height(child, &before, styles);
                if visible {
                    if let Some(tail) = self.projected_row_tail(child, &before, styles) {
                        used += tail
                            - self.row_cut_content_height(
                                child,
                                before.start_row,
                                &before.start_cut,
                                &[],
                                styles,
                            );
                    }
                }
                // 앞 문단 다음에 시작한 자식 표의 첫 조각은 원본 개체 높이,
                // 이어받은 조각은 이번 쪽의 내부 상자에서 앞 행을 뺀 값이다.
                let band = if cut.start_row == 0 && (first > 0 || opening) {
                    hwpunit_to_px(child.common.height as i32, self.dpi) - used
                } else {
                    parent
                        - pt
                        - pb
                        - bottom
                        - hwpunit_to_px(i32::from(child.outer_margin_top), self.dpi)
                        - used
                };
                let rows = self.resolve_row_heights(
                    child,
                    usize::from(child.col_count),
                    usize::from(child.row_count),
                    None,
                    styles,
                    true,
                );
                let declared = *rows.get(last)?;
                let content = self.row_cut_content_height(child, last, &[], &cut.end_cut, styles);
                let tail = self
                    .projected_row_remainder(child, last, declared, &cut.end_cut, styles)
                    .and_then(|_| (declared > band).then_some((last, declared - band)));
                if band <= 0.0
                    || band + super::ROW_CUT_CAPACITY_FP_EPSILON_PX < content
                    || band > declared
                    || band
                        + used
                        + pt
                        + pb
                        + bottom
                        + hwpunit_to_px(i32::from(child.outer_margin_top), self.dpi)
                        > parent + super::ROW_CUT_CAPACITY_FP_EPSILON_PX
                {
                    return None;
                }
                Some(ProjectedRowBand {
                    cell_index: index,
                    para_index: para_idx,
                    parent_height: parent,
                    last_row_height: band,
                    remaining: if visible { tail } else { None },
                })
            })
            .collect()
    }
    pub(crate) fn continued_float_row_height(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        self.continued_float_rows(table, row, start, end, available, true, styles)
            .into_iter()
            .map(|band| band.parent_height)
            .reduce(f64::min)
    }

    /// 배치는 이미 수용한 부모 상자를 입력으로 같은 종료 계획을 다시 조회한다.
    pub(in crate::renderer::layout) fn reflow_nested_band_at_height(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        height: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<ReflowNestedBand> {
        if let Some(band) = self
            .reflow_nested_opening_minimum_band(table, row, start, end, height, styles)
            .or_else(|| {
                self.reflow_text_host_opening_band(table, row, start, end, height, false, styles)
            })
        {
            return Some(band);
        }
        for (slot, index) in self
            .indexed_row_cut_cell_order(table, row)
            .into_iter()
            .enumerate()
        {
            let cell = &table.cells[index];
            let units = self.cell_units(cell, table, styles);
            let first = start.get(slot).copied().unwrap_or(0).min(units.len());
            if end.get(slot).copied().unwrap_or(first) <= first {
                continue;
            }
            let para = cell.paragraphs.get(units.get(first)?.para_idx)?;
            let child = para.controls.iter().find_map(|control| match control {
                Control::Table(child) => Some(child.as_ref()),
                _ => None,
            })?;
            return self.reflow_nested_closing_band(
                table,
                row,
                start,
                end,
                height + hwpunit_to_px(i32::from(child.outer_margin_bottom), self.dpi),
                styles,
            );
        }
        None
    }

    /// 내용은 모두 수용하되 선언 최소의 빈 끝만 쪽 예산으로 닫는다.
    /// 저장 줄·셀 내부 컷·걸침 행은 각각의 기존 물리 원장을 유지한다.
    pub(in crate::renderer::layout) fn reflow_nested_closing_band(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<ReflowNestedBand> {
        if !crate::renderer::float_placement::paragraph_following_overlay_rowbreak_frame(table)
            || !self.row_uses_outer_fragment_frame(table, row)
        {
            return None;
        }
        let mut owner = None;
        for (slot, index) in self
            .indexed_row_cut_cell_order(table, row)
            .into_iter()
            .enumerate()
        {
            let cell = &table.cells[index];
            let units = self.cell_units(cell, table, styles);
            let first = start.get(slot).copied().unwrap_or(0).min(units.len());
            let last = end
                .get(slot)
                .copied()
                .unwrap_or(first)
                .clamp(first, units.len());
            if first == last {
                continue;
            }
            if cell.row_span != 1 || owner.is_some() {
                return None;
            }
            let selected = &units[first..last];
            let cut = Self::nested_row_projection_cut(selected)?;
            if !cut.start_cut.is_empty() || !cut.end_cut.is_empty() {
                return None;
            }
            let pi = selected.first()?.para_idx;
            if selected.iter().any(|unit| unit.para_idx != pi) {
                return None;
            }
            let para = cell.paragraphs.get(pi)?;
            if !crate::renderer::para_has_no_stored_line_segs(para) || !para.text.trim().is_empty()
            {
                return None;
            }
            let mut children = para.controls.iter().filter_map(|control| match control {
                Control::Table(child) => Some(child.as_ref()),
                _ => None,
            });
            let child = children.next()?;
            if children.next().is_some()
                || !owns_constrained_row_frame(para, child)
                || cut.end_row >= usize::from(child.row_count)
                || child.cells.iter().any(|cell| cell.row_span != 1)
            {
                return None;
            }
            let last_row = cut.end_row.checked_sub(1)?;
            let child_cells = self.indexed_row_cut_cell_order(child, last_row);
            if child_cells.is_empty()
                || child_cells.iter().any(|&i| {
                    child.cells[i].paragraphs.iter().any(|para| {
                        !crate::renderer::para_has_no_stored_line_segs(para)
                            || !para.controls.is_empty()
                    })
                })
            {
                return None;
            }
            let last_end: Vec<_> = child_cells
                .iter()
                .map(|&i| self.cell_units(&child.cells[i], child, styles).len())
                .collect();
            // 명시적인 전체 내용 컷은 선언된 빈 최소를 강제하지 않는다.
            let content_minimum =
                self.row_cut_content_height(child, last_row, &[], &last_end, styles);
            let rows = self.resolve_row_heights(
                child,
                usize::from(child.col_count),
                usize::from(child.row_count),
                None,
                styles,
                true,
            );
            let declared = *rows.get(last_row)?;
            let trailing_outer = hwpunit_to_px(i32::from(child.outer_margin_bottom), self.dpi);
            // 부모의 흐름 종료 띠와 자식 viewport의 닫는 띠를 행의 빈 최소와
            // 구분한다. 같은 수용 예산에서 정한 두 경계를 배치도 그대로 쓴다.
            let parent_height = available - trailing_outer;
            let full = self.row_cut_content_height(table, row, start, end, styles);
            let last_row_height = declared + parent_height - full - trailing_outer;
            if last_row_height + super::ROW_CUT_CAPACITY_FP_EPSILON_PX < content_minimum
                || last_row_height >= declared
                || last_row_height <= 0.0
            {
                return None;
            }
            owner = Some(ReflowNestedBand {
                parent_height,
                last_row_height,
            });
        }
        owner
    }

    /// 기존 컷 또는 바로 다음 원자 행의 빈 최소만 줄여 같은 쪽에 수용한다.
    pub(super) fn advance_reflow_nested_closing_band(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        mut cut: RowCutResult,
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<RowCutResult> {
        if cut.hit_hard_break || cut.fully_consumed {
            return None;
        }
        let mut accepted =
            self.reflow_nested_closing_band(table, row, start, &cut.end_cut, available, styles);
        for (slot, index) in self
            .indexed_row_cut_cell_order(table, row)
            .into_iter()
            .enumerate()
        {
            let units = self.cell_units(&table.cells[index], table, styles);
            if cut.end_cut.get(slot).is_none_or(|&end| end >= units.len()) {
                continue;
            }
            let mut next = cut.end_cut.clone();
            next[slot] += 1;
            if let Some(band) =
                self.reflow_nested_closing_band(table, row, start, &next, available, styles)
            {
                cut.end_cut = next;
                accepted = Some(band);
            }
        }
        let band = accepted?;
        let padding = self
            .row_remaining_visible_cell_padding(table, row, start, styles)
            .into_iter()
            .fold(0.0_f64, f64::max);
        cut.consumed_height = (band.parent_height - padding).max(0.0);
        cut.physical_height = Some(band.parent_height);
        Some(cut)
    }
}
