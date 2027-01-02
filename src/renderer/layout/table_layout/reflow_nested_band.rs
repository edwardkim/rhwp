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
    /// 저장된 빈 호스트의 이어받은 자식 표에서 나온 띠인가.
    pub(crate) stored_host: bool,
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
                if start.is_empty() {
                    if let Some(band) = self.stored_reset_opening_band(
                        table,
                        index,
                        *end.get(slot)?,
                        available,
                        from_budget,
                        styles,
                    ) {
                        return Some(band);
                    }
                }
                let selected = units.get(start.get(slot).copied().unwrap_or(0)..*end.get(slot)?)?;
                let para_idx = selected.last()?.para_idx;
                let para = cell.paragraphs.get(para_idx)?;
                let visible = super::visible_host_table_lead(para, self.dpi).is_some();
                // 여러 칸 행의 저장된 빈 호스트도 같은 규칙이다. 갈라진 안쪽 행의 선언 높이가 조각
                // 끝까지 닿으면 바깥 상자는 닫는 선에서 끝난다(한/글 2020: 문서 #348 30·37쪽).
                let stored_host = !visible
                    && !start.is_empty()
                    && table.col_count > 1
                    && para.text.trim().is_empty()
                    && !crate::renderer::para_has_no_stored_line_segs(para)
                    && self.stored_cell_objects_keep_origin()
                    && !cell.dirty_flag
                    && !self
                        .render_normalization
                        .borrow()
                        .table_text_reflowed(table);
                if !visible
                    && !stored_host
                    && (!para.text.trim().is_empty()
                        || !crate::renderer::para_has_no_stored_line_segs(para))
                {
                    return None;
                }
                let first = selected
                    .iter()
                    .position(|u| u.para_idx == para_idx && u.nested_row.is_some())?;
                let cut = Self::nested_row_projection_cut(&selected[first..])?;
                // 저장된 표의 병합 묶음이 행 경계에서 갈라져도 걸친 칸은 안에서 나뉜다. 이때 행을
                // 늘리는 것은 경계를 넘는 칸의 선언 높이다(한/글 2020: 문서 #348 37쪽, 28행까지
                // 담은 조각의 닫는 선이 39~44쪽과 같은 1003px 이다).
                let splits_span = stored_host && cut.end_cut.is_empty();
                if (cut.end_cut.is_empty() && !splits_span) || cut.end_row <= cut.start_row + 1 {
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
                } else if from_budget && stored_host {
                    // 안쪽 표까지 나뉘면 바깥 틀은 본문 닫는 선보다 200HU 위에서 닫힌다.
                    available - hwpunit_to_px(200, self.dpi)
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
                let lead = if stored_host {
                    selected[..first]
                        .iter()
                        .map(|unit| unit.height)
                        .sum::<f64>()
                } else {
                    0.0
                };
                let band = if !stored_host && cut.start_row == 0 && (first > 0 || opening) {
                    hwpunit_to_px(child.common.height as i32, self.dpi) - used
                } else {
                    parent
                        - pt
                        - pb
                        - bottom
                        - hwpunit_to_px(i32::from(child.outer_margin_top), self.dpi)
                        - lead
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
                // 저장된 표는 내용이 키운 높이가 아니라 원본 칸의 선언 높이가 닫는 선에 닿는지를
                // 본다. 선언 높이를 넘긴 행은 내용 끝에서 닫는다(문서 #348 34·35·38·45쪽).
                let declared = if stored_host {
                    child
                        .cells
                        .iter()
                        .filter(|cell| {
                            let first = usize::from(cell.row);
                            first >= cut.start_row
                                && first <= last
                                && first + usize::from(cell.row_span.max(1))
                                    > last + usize::from(splits_span)
                                && cell.height < 0x8000_0000
                        })
                        .map(|cell| {
                            hwpunit_to_px(cell.height as i32, self.dpi)
                                - rows[usize::from(cell.row)..last].iter().sum::<f64>()
                        })
                        .reduce(f64::max)?
                } else {
                    *rows.get(last)?
                };
                let content = self.row_cut_content_height(child, last, &[], &cut.end_cut, styles);
                let tail = self
                    .projected_row_remainder(child, last, declared, &cut.end_cut, styles)
                    .and_then(|_| (declared > band).then_some((last, declared - band)));
                if band <= 0.0
                    || band + super::ROW_CUT_CAPACITY_FP_EPSILON_PX < content
                    || band > declared
                    || band
                        + lead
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
                    stored_host,
                })
            })
            .collect()
    }
    /// 원본 칸의 첫 조각이 자식 행 안의 저장 쪽 경계에서 닫히면 그 자식 행의 상자가
    /// 쪽 끝까지 이어진다. 부모 예산에서 칸 안여백과 자식의 아래 바깥여백을 뺀다.
    fn stored_reset_opening_band(
        &self,
        table: &Table,
        index: usize,
        end: usize,
        available: f64,
        from_budget: bool,
        styles: &ResolvedStyleSet,
    ) -> Option<ProjectedRowBand> {
        let cell = &table.cells[index];
        let host = cell.paragraphs.first()?;
        let [Control::Table(child)] = host.controls.as_slice() else {
            return None;
        };
        // 단일 칸 부모는 stored_nested_page_band 가 같은 경계를 맡는다.
        if table.cells.len() == 1
            || cell.row_span != 1
            || cell.dirty_flag
            || !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || super::super::para_has_non_whitespace_text(host)
            || child.common.treat_as_char
            || child.caption.is_some()
            || child.cell_spacing != 0
            || child.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        {
            return None;
        }
        let cut = self
            .nested_table_split_from_cut_units(cell, table, styles, 0, end, 0)?
            .recursive_cut?;
        let last = cut.end_row.checked_sub(1)?;
        if cut.start_row != 0
            || !cut.start_cut.is_empty()
            || cut.is_block_split
            || last == 0
            // 문단이 바뀌며 같은 원점(200HU)에서 다시 시작한 줄도 새 쪽의 첫 줄이다.
            || !(self.row_cut_ends_at_stored_page_reset(child, last, &[], &cut.end_cut, styles)
                || self.row_cut_opens_at_stored_restart(child, last, &cut.end_cut, styles))
        {
            return None;
        }
        let (_, _, pt, pb) = self.resolve_cell_padding(cell, table);
        let parent = if from_budget {
            available - pb - hwpunit_to_px(i32::from(child.outer_margin_bottom), self.dpi)
        } else {
            available
        };
        let mut before = cut.clone();
        before.end_row = last;
        before.end_cut.clear();
        let band = parent
            - pt
            - pb
            - hwpunit_to_px(i32::from(child.outer_margin_top), self.dpi)
            - self.nested_cut_physical_height(child, &before, styles);
        let content = self.row_cut_content_height(child, last, &[], &cut.end_cut, styles);
        (band + super::ROW_CUT_CAPACITY_FP_EPSILON_PX >= content
            && band <= self.declared_row_frame_height(child, last))
        .then_some(ProjectedRowBand {
            cell_index: index,
            para_index: 0,
            parent_height: parent,
            last_row_height: band,
            remaining: None,
            stored_host: false,
        })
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

    /// 스캔이 본문 닫는 선까지 채운 조각도 저장된 자식 표가 안에서 나뉘면 더 위에서 닫힌다
    /// (한/글 2020: issue11078 2쪽 — 바깥 540.9px, 안쪽 536.9px).
    pub(crate) fn stored_nested_closing_row_height(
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
            .filter(|band| band.stored_host)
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
