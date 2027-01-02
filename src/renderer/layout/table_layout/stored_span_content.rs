//! 저장된 글줄 병합 칸의 실제 점유와 다음 줄 전진을 구분한다.

use crate::model::paragraph::LineSeg;
use crate::model::table::{Cell, Table, TablePageBreak};
use crate::renderer::hwpunit_to_px;

use super::{unit_diagnostics, CellUnit, LayoutEngine, ResolvedStyleSet};

// Reject unrelated cells before summing row heights for the candidate span.
fn ending_span_candidate(
    cell: &Cell,
    start_row: usize,
    start_cut: &[usize],
    start_row_height_override: Option<f64>,
    end_row: usize,
) -> bool {
    let row = usize::from(cell.row);
    cell.row_span > 1
        && row + usize::from(cell.row_span) == end_row
        && (row > start_row
            || (row == start_row && start_cut.is_empty() && start_row_height_override.is_none()))
}

impl LayoutEngine {
    /// 온전한 행 경계의 수용 상자가 이미 소유한 빈 하단 띠다.
    /// 내용·안여백·앞 조각의 띠를 반영한 자연 행 높이와 비교하므로
    /// 병합 셀의 남은 내용이나 패딩을 빈 공간으로 다시 차감하지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn reserved_straddle_end_band(
        &self,
        table: &Table,
        resolved_row_heights: &[f64],
        start_row: usize,
        end_row: usize,
        start_cut: &[usize],
        is_continuation: bool,
        start_row_height_override: Option<f64>,
        end_row_height_override: Option<f64>,
        straddle_row_relief: &[(usize, f64)],
        carried: &[crate::renderer::pagination::StraddleCellCarry],
        styles: &ResolvedStyleSet,
    ) -> f64 {
        let Some(accepted) = end_row_height_override else {
            return 0.0;
        };
        let Some(last) = end_row.checked_sub(1).filter(|last| *last >= start_row) else {
            return 0.0;
        };
        if !table.cells.iter().any(|cell| {
            usize::from(cell.row) < end_row
                && end_row < usize::from(cell.row) + usize::from(cell.row_span)
        }) {
            return 0.0;
        }
        // 배치와 같은 행 소유 결과에서 마지막 상자 확장만 제외한다.
        let natural = self.ordinary_rowbreak_fragment_heights(
            table,
            resolved_row_heights,
            start_row,
            end_row,
            start_cut,
            &[],
            is_continuation,
            start_row_height_override,
            None,
            straddle_row_relief,
            carried,
            true,
            styles,
        );
        natural
            .get(last)
            .map_or(0.0, |height| (accepted - height).max(0.0))
    }

    /// 조각 끝 행에서 닫히는 저장 글줄 병합 칸이 수용 상자보다 길 때 들어가는 줄 수.
    /// 이 조각 안에서 온전히 시작한 칸만 대상이다. `cell_box`는 칸이 시작한 행부터
    /// 끝 행까지의 수용 상자다.
    ///
    /// 한/글 2020 Print(HACCP 보고서 70·71쪽, 표 문단 1246 행 174~180 병합 칸, 한 줄
    /// 1000+600HU 문단 14개): 14번째 줄이 쪽 끝에 들지 않으면 끝 행은 13번째 줄의
    /// 글줄 상자와 아래 안 여백(괘선 939→1008px)에서 닫히고, 남은 줄은 다음 쪽
    /// 첫머리의 줄 높이 + 위아래 안 여백 띠(115→130px)로 이어진다.
    pub(crate) fn stored_ending_span_fitting_lines(
        &self,
        table: &Table,
        cell: &Cell,
        cell_box: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<usize> {
        if !matches!(
            table.layout_page_break(),
            TablePageBreak::RowBreak | TablePageBreak::CellBreak
        ) || !self.stored_plain_text_span_frame(table, cell)
            || cell.paragraphs.iter().any(|para| {
                !para.controls.is_empty()
                    || para.stored_text_partition_is_dirty()
                    || para.line_segs.is_empty()
            })
        {
            return None;
        }
        let count = self.cell_units(cell, table, styles).len();
        if count < 2
            || self.cell_cut_visible_height(cell, table, styles, 0, count) <= cell_box + 0.5
        {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        (1..count).rev().find(|end| {
            self.cell_cut_visible_height(cell, table, styles, 0, *end) <= cell_box + 0.1
                || self
                    .stored_reset_span_cut_ink_height(
                        table,
                        cell,
                        &units,
                        0,
                        *end,
                        units[..*end].iter().map(|unit| unit.height).sum(),
                        styles,
                    )
                    .is_some_and(|height| height <= cell_box + 0.1)
        })
    }

    /// 끝 행 상자가 위 줄 경계에서 닫힌 병합 칸인가. 스캔이 정한 상자와 배치가 같은
    /// 줄 수를 소비한다. 쪽 끝까지 채운 상자(줄 경계가 아닌 상자)는 해당하지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stored_ending_span_closes_at_line(
        &self,
        table: &Table,
        cell: &Cell,
        start_row: usize,
        start_cut: &[usize],
        start_row_height_override: Option<f64>,
        end_row: usize,
        end_row_height_override: Option<f64>,
        cell_box: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<usize> {
        if end_row_height_override.is_none()
            || !ending_span_candidate(
                cell,
                start_row,
                start_cut,
                start_row_height_override,
                end_row,
            )
        {
            return None;
        }
        let lines = self.stored_ending_span_fitting_lines(table, cell, cell_box, styles)?;
        ((self.cell_cut_visible_height(cell, table, styles, 0, lines) - cell_box).abs() <= 0.1)
            .then_some(lines)
    }

    /// 쪽 끝 행 `row`에서 닫히는 저장 글줄 병합 칸의 줄 경계 상자.
    /// 반환값은 끝 행이 이 조각에서 차지할 높이다.
    pub(crate) fn stored_ending_span_line_band(
        &self,
        table: &Table,
        row: usize,
        start_row: usize,
        start_cut: &[usize],
        start_row_height_override: Option<f64>,
        resolved_row_heights: &[f64],
        rest: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let spacing = hwpunit_to_px(table.cell_spacing as i32, self.dpi);
        self.spanning_cells(table)
            .filter(|cell| {
                ending_span_candidate(
                    cell,
                    start_row,
                    start_cut,
                    start_row_height_override,
                    row + 1,
                )
            })
            .filter_map(|cell| {
                let prefix = (usize::from(cell.row)..row)
                    .map(|r| resolved_row_heights.get(r).copied().unwrap_or(0.0) + spacing)
                    .sum::<f64>();
                let lines =
                    self.stored_ending_span_fitting_lines(table, cell, prefix + rest, styles)?;
                let band = self.cell_cut_visible_height(cell, table, styles, 0, lines) - prefix;
                (band > 0.5).then_some(band)
            })
            .reduce(f64::max)
    }

    /// 끝 행 상자 `end_box`가 그 행에서 닫히는 병합 칸의 줄 경계인가.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn end_row_box_is_stored_span_line_cut(
        &self,
        table: &Table,
        start_row: usize,
        start_cut: &[usize],
        start_row_height_override: Option<f64>,
        end_row: usize,
        end_box: Option<f64>,
        resolved_row_heights: &[f64],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let (Some(end_box), Some(last)) = (end_box, end_row.checked_sub(1)) else {
            return false;
        };
        let spacing = hwpunit_to_px(table.cell_spacing as i32, self.dpi);
        self.spanning_cells(table).any(|cell| {
            if !ending_span_candidate(
                cell,
                start_row,
                start_cut,
                start_row_height_override,
                end_row,
            ) {
                return false;
            }
            let prefix = (usize::from(cell.row)..last)
                .map(|r| resolved_row_heights.get(r).copied().unwrap_or(0.0) + spacing)
                .sum::<f64>();
            self.stored_ending_span_closes_at_line(
                table,
                cell,
                start_row,
                start_cut,
                start_row_height_override,
                end_row,
                Some(end_box),
                prefix + end_box,
                styles,
            )
            .is_some()
        })
    }

    /// 일반 칸은 이미 끝나도 병합 칸은 독립적인 시작 유닛을 이어받는다.
    pub(crate) fn carried_span_has_visible_content(
        &self,
        table: &Table,
        carried: &[crate::renderer::pagination::StraddleCellCarry],
        styles: &ResolvedStyleSet,
    ) -> bool {
        carried.iter().any(|carry| {
            let Some((cell, next)) = table.cells.get(carry.cell_index).zip(carry.next_unit) else {
                return false;
            };
            self.cell_units(cell, table, styles)
                .iter()
                .skip(next)
                .any(|unit| Self::cell_unit_has_visible_content(cell, unit))
        })
    }

    /// 일반 칸의 완료 컷으로 같은 행을 재개할 때 이번 쪽에 들어갈 글줄만 잰다.
    /// 남은 모든 글줄이나 쪽의 빈 공간을 조각 높이로 예약하지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn carried_span_line_band(
        &self,
        table: &Table,
        row: usize,
        start_cut: &[usize],
        start_height: Option<f64>,
        row_heights: &[f64],
        carried: &[crate::renderer::pagination::StraddleCellCarry],
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if carried.is_empty()
            || !self.row_cut_consumes_all_ordinary_units(table, row, start_cut, styles)
        {
            return None;
        }
        let mut band = 0.0_f64;
        let mut advances = false;
        for carry in carried {
            let cell = table.cells.get(carry.cell_index)?;
            if usize::from(cell.row) + usize::from(cell.row_span) != row + 1
                || cell.paragraphs.iter().any(|p| !p.controls.is_empty())
            {
                return None;
            }
            let count = self.cell_units(cell, table, styles).len();
            if carry.next_unit? >= count {
                continue;
            }
            // 일반 칸은 같은 컷을 양쪽에 유지하고, 병합 칸은 실제 수용 공간에서 전진한다.
            let (start, end) = self.rowbreak_straddle_cut_units(
                table,
                cell,
                row,
                row + 1,
                start_cut,
                false,
                start_height,
                start_cut,
                false,
                Some(available),
                available,
                row_heights,
                carried,
                styles,
            );
            if end <= start {
                return None;
            }
            advances |= end < count;
            band = band.max(self.cell_cut_visible_height(cell, table, styles, start, end));
        }
        (advances && band > 0.0 && band <= available).then_some(band)
    }

    /// 줄 경계에서 닫힌 끝 병합 칸이 다음 조각 첫머리에 이어받는 상자.
    pub(crate) fn stored_ending_span_line_carry(
        &self,
        table: &Table,
        end_row: usize,
        accepted: &[crate::renderer::pagination::StraddleCellCarry],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        accepted
            .iter()
            .filter_map(|carry| {
                let cell = table.cells.get(carry.cell_index)?;
                if usize::from(cell.row) + usize::from(cell.row_span) != end_row {
                    return None;
                }
                let (start, end) = carry.fragment_cut?;
                let before = carry.accepted_before_fragment?;
                let through = carry.accepted_physical_height?;
                if before == 0.0 && !self.cell_uses_plain_reflow_units(cell, table) {
                    let lines =
                        self.stored_ending_span_fitting_lines(table, cell, through, styles)?;
                    if lines != end {
                        return None;
                    }
                } else if end <= start
                    || cell.paragraphs.iter().any(|para| !para.controls.is_empty())
                    || (before > 0.0
                        && (carry.next_unit != Some(start)
                            || (through
                                - before
                                - self.cell_cut_visible_height(cell, table, styles, start, end))
                            .abs()
                                > 0.1))
                {
                    return None;
                }
                let count = self.cell_units(cell, table, styles).len();
                (end < count).then(|| self.cell_cut_visible_height(cell, table, styles, end, count))
            })
            .reduce(f64::max)
    }

    /// RowBreak/CellBreak의 경계 rowspan 셀이 소유하는 유닛 범위.
    /// 높이 예약과 실제 셀 배치가 시작 컷 및 native 저장 문단 owner를 함께 사용한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn rowbreak_straddle_cut_units(
        &self,
        table: &crate::model::table::Table,
        cell: &crate::model::table::Cell,
        start_row: usize,
        end_row: usize,
        start_cut: &[usize],
        start_cut_is_block: bool,
        start_row_height_override: Option<f64>,
        end_cut: &[usize],
        end_cut_is_block: bool,
        end_row_height_override: Option<f64>,
        cell_height: f64,
        resolved_row_heights: &[f64],
        straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
        styles: &ResolvedStyleSet,
    ) -> (usize, usize) {
        let cell_row = cell.row as usize;
        let cell_end = cell_row + cell.row_span as usize;
        // [#7226] 앞 행에서 걸쳐 온 칸뿐 아니라, 앞 조각이 **이 행 안에서** 멈춰
        // 빈 컷으로 재개한 걸침 전용 행의 칸도 이미 일부 소비된 상태다.
        let straddles_start = (cell_row < start_row && cell_end > start_row)
            || crate::renderer::layout::table_partial::resumes_inside_own_start_row(
                table,
                cell,
                start_row,
                start_cut,
                start_cut_is_block,
                start_row_height_override,
                straddle_page_bands,
            );
        let straddles_end = crate::renderer::layout::table_partial::cell_crosses_fragment_end(
            cell, end_row, end_cut,
        ) || (cell_row < end_row
            && cell_row + usize::from(cell.row_span) == end_row
            && end_row_height_override.is_some()
            && self.cell_uses_plain_reflow_units(cell, table))
            || self
                .stored_ending_span_closes_at_line(
                    table,
                    cell,
                    start_row,
                    start_cut,
                    start_row_height_override,
                    end_row,
                    end_row_height_override,
                    cell_height,
                    styles,
                )
                .is_some();
        // 원본에서 인증한 재시작 소유와 실제 수용 상자·이전 소비 컷을 공유한다.
        let stored_opening_owner = self
            .stored_span_opening_frame(table, cell_row)
            .is_some_and(|frame| frame.restart_columns.contains(&cell.col));
        // 시작 컷은 start_row가 소유한다. 그보다 앞 행의 이어받기는
        // 같은 조각의 뒤 행에서 시작하는 이 셀의 내용을 소비하지 않는다.
        if stored_opening_owner
            && straddles_end
            && end_row == cell_row + 1
            && end_cut.is_empty()
            && (start_row < cell_row
                || (start_row == cell_row
                    && start_cut.is_empty()
                    && start_row_height_override.is_none()))
        {
            return (0, 1);
        }
        let resumes_stored_opening = stored_opening_owner
            && straddles_start
            && start_row == cell_row + 1
            && start_cut.is_empty()
            && start_row_height_override.is_none();
        let cell_spacing = hwpunit_to_px(table.cell_spacing as i32, self.dpi);
        let padding = cell.effective_padding(&table.padding);
        let pad_top = hwpunit_to_px(padding.top as i32, self.dpi);
        let mut prior_h = 0.0;
        if straddles_start {
            let stored_physical_span = self.stored_plain_text_span_frame(table, cell);
            for r in cell_row..start_row {
                prior_h += self.rowbreak_prior_row_height(
                    table,
                    r,
                    resolved_row_heights,
                    styles,
                    stored_physical_span,
                );
                prior_h += cell_spacing;
            }
            if let Some(remaining_band) = start_row_height_override {
                // 내용 컷으로는 이미 소비한 물리 빈 밴드를 알 수 없다. 앞 조각이
                // 남긴 정확한 행 높이로 소비 구간을 복원해 앞 조각 eu와 이어준다.
                let physical_prefix = (resolved_row_heights.get(start_row).copied().unwrap_or(0.0)
                    - remaining_band)
                    .max(0.0);
                // 저장 행 높이는 전체가 아닌 첫 프레임만 나타낼 수 있다.
                // 수용한 RowCut의 내용·여백과 그보다 큰 빈 물리 띠를 보존한다.
                let accepted_cut_prefix = if !start_cut_is_block && !start_cut.is_empty() {
                    self.row_cut_content_height(table, start_row, &[], start_cut, styles)
                } else {
                    0.0
                };
                prior_h += physical_prefix.max(accepted_cut_prefix);
            } else if !start_cut_is_block && !start_cut.is_empty() {
                prior_h += self.row_cut_content_height(table, start_row, &[], start_cut, styles);
            }
        }
        let whole_source_rows =
            start_cut.is_empty() && start_row_height_override.is_none() && end_cut.is_empty();
        let saved_start_owner = whole_source_rows
            .then(|| self.stored_span_row_boundary_owner(table, cell, start_row, styles))
            .flatten()
            .or_else(|| {
                (!start_cut_is_block)
                    .then(|| {
                        self.stored_span_partial_first_frame_owner(
                            table,
                            cell,
                            start_row,
                            start_cut,
                            resolved_row_heights,
                            styles,
                        )
                    })
                    .flatten()
            })
            .or_else(|| {
                (!start_cut_is_block)
                    .then(|| {
                        self.stored_shared_span_cut_owner(table, cell, start_row, start_cut, styles)
                    })
                    .flatten()
            });
        if straddles_start {
            if let Some(index) = table
                .cells
                .iter()
                .position(|owner| std::ptr::eq(owner, cell))
            {
                if let Some(carry) = straddle_page_bands
                    .iter()
                    .find(|carry| carry.cell_index == index)
                {
                    // 실제 앞 상자는 내용과 빈 공간을 이미 함께 포함한다. 원래
                    // 행이나 내용 컷으로 다시 추정한 값에 띠를 덧붙이지 않는다.
                    // PageItem의 장부는 현재 조각까지 포함한다. 그 단계에서는
                    // 이미 확정한 fragment_cut을 쓰므로 이를 앞 상자로 재사용하지 않는다.
                    prior_h = carry
                        .accepted_physical_height
                        .filter(|_| carry.fragment_cut.is_none())
                        .unwrap_or(prior_h + carry.physical_height);
                }
            }
        }
        let accepted_start = table
            .cells
            .iter()
            .position(|owner| std::ptr::eq(owner, cell))
            .and_then(|index| {
                straddle_page_bands
                    .iter()
                    .find(|carry| carry.cell_index == index)
            })
            .and_then(|carry| carry.next_unit);
        let su = accepted_start.unwrap_or_else(|| {
            if resumes_stored_opening {
                // 앞 조각이 소비한 첫 원본 유닛을 이어받는다. 실제 carry 컷이 우선한다.
                1
            } else if let Some(owner) = saved_start_owner {
                owner
            } else if prior_h > 0.0 {
                let fit = self.cell_units_fitting_height(cell, table, styles, prior_h - pad_top);
                self.snap_units_to_stored_cell_reset(cell, table, styles, 0, fit)
            } else {
                0
            }
        });
        let eu = if straddles_end {
            // 종료 RowCut은 경계 행의 일반 셀만 소유한다. 걸침 셀은 이미 수용한
            // 자기 물리 상자로 유닛을 선택하고, 그 컷을 다음 조각에 그대로 전달한다.
            let owner = whole_source_rows
                .then(|| self.stored_span_row_boundary_owner(table, cell, end_row, styles))
                .flatten()
                .or_else(|| {
                    (!end_cut_is_block)
                        .then(|| {
                            self.stored_span_partial_first_frame_owner(
                                table,
                                cell,
                                end_row.saturating_sub(1),
                                end_cut,
                                resolved_row_heights,
                                styles,
                            )
                        })
                        .flatten()
                })
                .or_else(|| {
                    (!end_cut_is_block)
                        .then(|| {
                            self.stored_shared_span_cut_owner(
                                table,
                                cell,
                                end_row.saturating_sub(1),
                                end_cut,
                                styles,
                            )
                        })
                        .flatten()
                });
            owner
                .unwrap_or_else(|| {
                    let accepted_height = cell_height.max(0.0);
                    // 실제 수용 커서에서 예산을 다시 시작한다. 저장 되감김으로
                    // 커서가 바뀌면 원래 행의 누적 높이는 이 유닛들의 높이가 아니다.
                    let units = self.cell_units(cell, table, styles);
                    let mut fit = su.min(units.len());
                    let frame = super::row_block_cut::CellCutFrame::new(
                        self, cell, table, styles, &units, fit,
                    );
                    let mut advance = 0.0;
                    while fit < units.len() {
                        let next = advance + units[fit].height;
                        let fits_before_reset = self
                            .stored_reset_span_cut_ink_height(
                                table,
                                cell,
                                &units,
                                su,
                                fit + 1,
                                next,
                                styles,
                            )
                            .is_some_and(|height| height <= accepted_height + 0.1);
                        if frame.fitting_height(fit + 1, next) > accepted_height + 0.1
                            && !fits_before_reset
                        {
                            break;
                        }
                        advance = next;
                        fit += 1;
                    }
                    // 수용 상자에 들어가는 유닛은 그대로 소비한다. 원점0 근처라고
                    // 한 유닛 되감으면 들어가는 줄을 다음 조각으로 잘못 미룬다.
                    // 독립적으로 인증된 저장 owner는 위 경로에서 이미 선택했다.
                    // 다음 조각의 시작(`su`)과 같은 저장 되감김 경계에서 끝낸다.
                    self.snap_units_to_stored_cell_reset(cell, table, styles, su, fit)
                })
                .max(su)
        } else {
            usize::MAX
        };
        unit_diagnostics::trace_span_cut(cell, start_row, end_row, prior_h, cell_height, su, eu);
        (su, eu)
    }

    pub(in crate::renderer::layout) fn rowbreak_prior_row_height(
        &self,
        table: &Table,
        row: usize,
        resolved_row_heights: &[f64],
        styles: &ResolvedStyleSet,
        stored_physical_span: bool,
    ) -> f64 {
        let physical = resolved_row_heights.get(row).copied().unwrap_or(0.0);
        // The previous fragment accepted this physical box. Re-measuring its
        // single-row siblings discards the trailing band and repeats span units.
        if stored_physical_span {
            return physical;
        }
        let has_single_row_cells = table
            .cells
            .iter()
            .any(|cell| cell.row as usize == row && cell.row_span == 1);
        let content = if has_single_row_cells {
            self.row_cut_content_height(table, row, &[], &[], styles)
        } else {
            0.0
        };
        if content > 0.0 {
            content
        } else {
            physical
        }
    }

    pub(in crate::renderer::layout) fn stored_plain_text_span_frame(
        &self,
        table: &Table,
        cell: &Cell,
    ) -> bool {
        cell.row_span > 1 && self.stored_plain_text_cell_frame(table, cell)
    }

    /// 높이로 고른 원본 병합 칸의 가운데/아래 정렬은 전체 줄 슬롯을
    /// 수용한 뒤, 같은 컷의 가시 내용으로 실제 물리 상자 안에서 정렬한다.
    pub(in crate::renderer::layout) fn stored_span_cut_preserves_line_slots(
        &self,
        table: &Table,
        cell: &Cell,
    ) -> bool {
        cell.vertical_align != crate::model::table::VerticalAlign::Top
            && self.stored_plain_text_span_frame(table, cell)
    }

    /// 현재 글꼴 프로그램으로 다시 구성한 순수 글줄은 실제 수용한 조각에서
    /// 명시한 valign을 유지한다. 낡은 LineSeg 프레임을 되살리는 인증이 아니다.
    /// 내용 컷과 그 물리 상자는 호출자가 이미 공통 유닛으로 결정했다.
    pub(in crate::renderer::layout) fn current_program_span_owns_alignment(
        &self,
        table: &Table,
        cell: &Cell,
    ) -> bool {
        let profile = self.profile.get();
        cell.row_span > 1
            && cell.vertical_align != crate::model::table::VerticalAlign::Top
            && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            && !profile.session_edited()
            && !cell.dirty_flag
            && self
                .render_normalization
                .borrow()
                .cell_has_current_render_partition(table, cell)
            && cell.paragraphs.iter().all(|para| {
                para.controls.is_empty()
                    && !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
            })
    }

    /// 슬롯 수용과 정렬 프레임은 별도 계약이다. 원본 문단 안의 실제 쪽
    /// 재시작이 있으면 그 앞 프레임을 다 소비한 컷만 해당 정렬을 소유한다.
    /// 문단별 로컬 원점이나 실제 페이지 경계가 없는 일반 슬롯 컷은 기존 계약을 쓴다.
    pub(in crate::renderer::layout) fn stored_span_cut_owns_alignment(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        start: usize,
        end: usize,
    ) -> bool {
        self.stored_span_cut_preserves_line_slots(table, cell)
            && self.stored_cut_closes_saved_frame(cell, table, styles, start, end)
    }

    /// 병합 블록과 함께 끝난 걸침 없는 칸. 걸침 칸과 같은 물리 상자에서 정렬한다.
    pub(in crate::renderer::layout) fn stored_block_row_cut_owns_alignment(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        start: usize,
        end: usize,
    ) -> bool {
        cell.row_span == 1
            && cell.vertical_align != crate::model::table::VerticalAlign::Top
            && self.stored_plain_text_cell_frame(table, cell)
            && self.stored_cut_closes_saved_frame(cell, table, styles, start, end)
    }

    /// 선택한 컷이 마지막 문단 안의 저장 쪽 재시작 바로 앞에서 끝나거나, 그런 재시작이 없다.
    fn stored_cut_closes_saved_frame(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        start: usize,
        end: usize,
    ) -> bool {
        let units = self.cell_units(cell, table, styles);
        // An open-ended fragment cut owns the remaining units of the cell.
        let end = end.min(units.len());
        let Some(last) = end.checked_sub(1).and_then(|index| units.get(index)) else {
            return false;
        };
        if start >= end {
            return false;
        }
        for (index, unit) in units.iter().enumerate().skip(end) {
            if unit.para_idx != last.para_idx {
                break;
            }
            if self.stored_in_paragraph_unit_is_original_restart(table, cell, unit) {
                return index == end;
            }
        }
        true
    }

    pub(in crate::renderer::layout) fn stored_plain_text_cell_frame(
        &self,
        table: &Table,
        cell: &Cell,
    ) -> bool {
        self.stored_body_text_cell_frame(table, cell)
            && cell
                .paragraphs
                .iter()
                .all(crate::renderer::cell_paragraph_has_only_text_metadata)
    }

    /// 머리말·꼬리말 정의는 별도 쪽 영역의 소유자이며 셀 본문의 개체가 아니다.
    /// 저장 줄의 유효성은 같은 계약으로 확인하되, 순수 글줄 소비자는 위의
    /// 독립 개체 없는 한 단 메타데이터 조건을 유지한다.
    pub(super) fn stored_body_text_cell_frame(&self, table: &Table, cell: &Cell) -> bool {
        self.stored_cell_content_frame(table, cell, false)
    }

    /// 글줄 안의 개체도 같은 저장 슬롯과 조판 유닛으로 완결을 확인한다.
    /// 중첩 표는 별도의 재귀 컷 영역이므로 이 인증으로 포함하지 않는다.
    pub(super) fn stored_inline_content_cell_frame(&self, table: &Table, cell: &Cell) -> bool {
        self.stored_cell_content_frame(table, cell, true)
    }

    fn stored_cell_content_frame(&self, table: &Table, cell: &Cell, inline_objects: bool) -> bool {
        self.stored_cell_content_is_intact(table, cell, inline_objects)
            && (!self.profile.get().session_edited()
                || (cell.row_span == 1 && self.original_rowbreak_cells(table)))
    }

    /// 끝 행을 닫는 호출자가 편집 중인 표의 원본 여부와 끝 행 높이를 먼저 확인한다.
    pub(super) fn stored_terminal_text_cell_is_intact(&self, table: &Table, cell: &Cell) -> bool {
        self.stored_cell_content_is_intact(table, cell, false)
            && cell
                .paragraphs
                .iter()
                .all(crate::renderer::cell_paragraph_has_only_text_metadata)
    }

    fn stored_cell_content_is_intact(
        &self,
        table: &Table,
        cell: &Cell,
        inline_objects: bool,
    ) -> bool {
        let profile = self.profile.get();
        (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            && !self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
            && !table.common.treat_as_char
            && table.layout_page_break() == TablePageBreak::RowBreak
            && !cell.dirty_flag
            && !cell.paragraphs.is_empty()
            && cell.paragraphs.iter().all(|para| {
                !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && para.controls.iter().all(|control| {
                        matches!(
                            control,
                            crate::model::control::Control::Header(_)
                                | crate::model::control::Control::Footer(_)
                        ) || crate::renderer::cell_control_is_text_metadata(control)
                            // 글자 겹침은 자기 줄 상자 안의 한 글자다(문서 #554 17쪽).
                            || matches!(control, crate::model::control::Control::CharOverlap(_))
                            || (inline_objects
                                && control.is_treat_as_char_object()
                                && !matches!(control, crate::model::control::Control::Table(_)))
                    })
                    && !para.line_segs.is_empty()
                    && para.line_segs.iter().all(|line| {
                        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                            && line.vertical_pos >= 0
                            && line.line_height > 0
                            && line.line_spacing >= 0
                    })
            })
    }

    /// 원본 문단 안의 컷은 온전한 저장 슬롯을 예약한다. 문단 끝에서는
    /// 공통 용량 계약이 구분한 다음 문단으로의 전진을 실제 점유와 분리한다.
    /// 새로 조판한 줄은 현재 줄 생산자의 간격을 소비한다.
    pub(super) fn stored_span_cut_closing_advance(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> f64 {
        let Some(unit) = end.checked_sub(1).and_then(|index| units.get(index)) else {
            return 0.0;
        };
        if start >= end || end >= units.len() {
            return 0.0;
        }
        if self.stored_span_cut_preserves_line_slots(table, cell) && !unit.reflowed_line_slot {
            // 원본 문단 내부에서는 저장 되감김의 trim도 한 줄 슬롯을 대신할 수 없다.
            // 문단을 온전히 닫았을 때만 다음 문단으로 가는 전진을 분리한다.
            if unit.para_idx == units[end].para_idx
                || units[start + 1..end]
                    .iter()
                    .any(|owned| owned.hard_break_before && !owned.reflowed_line_slot)
            {
                // 이미 수용한 저장 프레임 경계를 마지막 문단의 간격으로 접지 않는다.
                // 경계 자체에서 시작한 컷은 한 프레임 안의 정상 종료 계약을 따른다.
                0.0
            } else {
                self.row_cut_capacity_trailing_trim(table, cell, units, start, end, styles)
            }
        } else {
            self.stored_span_line_tail_spacing(unit)
        }
    }

    /// [#10528] 저장 쪽 되감김 바로 앞에서 끝나는 병합 칸 컷의 물리 상자(내용 + 안 여백).
    ///
    /// 되감김(`page_frame_reset_before`)은 원본이 그 자리에서 쪽 프레임을 닫았다는 기록이다.
    /// 그 앞 줄들은 앞 프레임에 놓였으므로 마지막 줄 뒤 간격(다음 줄로 가는 전진)은 쪽
    /// 경계로 넘어가고, 상자에는 보이는 줄 상자와 안 여백만 들면 된다. 한/글 2020: 자영업
    /// 생태계 보고서 부록 1 표 행 84~85 걸침 칸(선언 2354HU)은 되감김 앞 3줄
    /// (2×1172 + 900HU)과 안 여백 282HU 를 113쪽 상자 3562HU 에 담는다 — 마지막 줄 슬롯까지
    /// 세면 3798HU 라 들지 않는다. 컷 선택(`rowbreak_straddle_cut_units`)과 다음 조각이 이어받는
    /// 줄 수(`stored_ending_span_fitting_lines`)가 이 값을 함께 쓴다. 수용 예약의 마지막 슬롯
    /// 소유(`stored_reset_span_owns_closing_slot`)는 바꾸지 않는다.
    pub(super) fn stored_reset_span_cut_ink_height(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        content_advance: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let last = end.checked_sub(1).and_then(|index| units.get(index))?;
        if end <= start || !units.get(end)?.page_frame_reset_before {
            return None;
        }
        let (_, _, top, bottom) = self.resolve_stored_nested_cell_padding(cell, table, styles);
        Some(content_advance - self.stored_span_line_tail_spacing(last) + top + bottom)
    }

    pub(super) fn stored_span_line_tail_spacing(&self, unit: &CellUnit) -> f64 {
        if unit.vis_start >= unit.vis_end
            || unit.nested_row.is_some()
            || unit.mixed_nested_fragment
            || unit.non_inline_control_range.is_some()
        {
            return 0.0;
        }
        unit.following_line_advance.min(unit.height.max(0.0))
    }
    /// 병합 칸의 행 프레임이 이미 예약한 줄간격과 보이는 끝을 분리한다.
    /// 일반 저장 줄의 연속성은 다음 물리 쪽으로 간격을 넘길 증거가 아니다.
    pub(super) fn stored_spanning_cut_closing_advance(
        &self,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
        units: &[CellUnit],
        end: usize,
    ) -> f64 {
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || cell.row_span <= 1
            || cell.dirty_flag
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
            || end == 0
            || end >= units.len()
        {
            return 0.0;
        }
        let unit = &units[end - 1];
        let Some(para) = cell.paragraphs.get(unit.para_idx) else {
            return 0.0;
        };
        if !para.controls.is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || unit.vis_end != unit.vis_start + 1
        {
            return 0.0;
        }
        let Some(line) = para.line_segs.get(unit.vis_start) else {
            return 0.0;
        };
        if line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.line_height <= 0
            || line.line_spacing < 0
        {
            return 0.0;
        }
        hwpunit_to_px(line.line_spacing, self.dpi)
            .min((unit.height - hwpunit_to_px(line.line_height, self.dpi)).max(0.0))
    }
}
