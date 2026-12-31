//! 이어받은 걸침 셀의 내용과 물리 종료 요구를 함께 산출한다.

use super::{LayoutEngine, ResolvedStyleSet};
use crate::renderer::hwpunit_to_px;

#[derive(Debug, Clone, Copy)]
pub(crate) struct StraddleContinuationDemand {
    /// 이 조각이 받는 내용과 상하 안 여백의 점유.
    pub(crate) content: f64,
    /// 실제 앞 상자를 차감한 원본 물리 최소 높이.
    pub(crate) physical: f64,
}

impl StraddleContinuationDemand {
    pub(crate) fn required(self) -> f64 {
        self.content.max(self.physical)
    }
}

impl LayoutEngine {
    /// 저장 일반 칸의 내용과 안 여백이 선언된 행을 독립적으로 닫는다.
    pub(crate) fn stored_ordinary_row_closes_content(
        &self,
        table: &crate::model::table::Table,
        row: usize,
        styles: &ResolvedStyleSet,
    ) -> bool {
        !self.profile.get().session_edited()
            && (self.profile.get().hwp5_stored_pagination_layout()
                || self.profile.get().hwpx_stored_layout())
            && self
                .indexed_row_cut_cell_order(table, row)
                .into_iter()
                .map(|index| &table.cells[index])
                .filter(|cell| {
                    cell.row_span == 1
                        && !self
                            .render_normalization
                            .borrow()
                            .cell_frame_reflowed(table, cell)
                })
                .any(|cell| {
                    let padding = i64::from(cell.effective_vertical_padding_hu(&table.padding));
                    self.stored_cell_ink_height(cell, styles)
                        .is_some_and(|ink| {
                            (i64::from(ink) + padding - i64::from(cell.height)).abs() <= 1
                        })
                })
    }

    /// 여러 완성 행을 지나며 글을 다 소비한 병합 칸은 독립 행에 공간을 더하지 않는다.
    /// 짧은 두 행 병합에는 앞 조각에 소비한 본체 상자와 이 행의 실제 잔여가 남는다.
    pub(crate) fn accepted_text_span_exhausted(
        &self,
        table: &crate::model::table::Table,
        cell: &crate::model::table::Cell,
        carry: &crate::renderer::pagination::StraddleCellCarry,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let incoming = carry
            .fragment_cut
            .map(|(start, _)| start)
            .or(carry.next_unit);
        let unit_count = self.cell_units(cell, table, styles).len();
        cell.row_span > 2
            && carry.accepted_prefix_physical_height().is_some()
            && unit_count > 0
            && incoming == Some(unit_count)
            && cell
                .paragraphs
                .iter()
                .any(|para| !para.text.trim().is_empty())
    }

    /// 쪽 끝에 남은 띠가 바로 앞 행에서 시작한 병합 칸들의 안 여백보다 좁으면 그 행들은
    /// 아직 열리지 않은 것이다. 한/글은 병합 칸이 시작한 행부터 다음 쪽에 통째로 놓는다
    /// (문서 이슈 #347 46·47쪽 행 384~386: 남은 띠 1.8px, 안 여백 3.68px).
    pub(crate) fn unopened_spanning_rows_start(
        &self,
        table: &crate::model::table::Table,
        rows: (usize, usize),
        row_heights: &[f64],
        rest: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<usize> {
        let (cursor_row, row) = rows;
        let mut first = None;
        let mut room = rest;
        for candidate in (cursor_row + 1..row).rev() {
            room += *row_heights.get(candidate)?;
            let mut opens = false;
            let mut fits = false;
            for cell in table
                .cells
                .iter()
                .filter(|cell| usize::from(cell.row) == candidate)
            {
                let (_, _, top, bottom) =
                    self.resolve_stored_nested_cell_padding(cell, table, styles);
                opens = true;
                fits |= candidate + usize::from(cell.row_span) <= row || room >= top + bottom;
            }
            if !opens || fits {
                break;
            }
            first = Some(candidate);
        }
        first
    }

    /// 앞 쪽에서 글을 다 쓴 병합 칸이 병합 칸만 시작하는 행에서 끝나면, 이어진 조각도 칸의
    /// 위아래 안 여백은 갖는다(문서 이슈 #347 47쪽 행 384: 선언 잔여 1HU, 안 여백 282HU).
    fn exhausted_span_padding_floor(
        &self,
        table: &crate::model::table::Table,
        cell: &crate::model::table::Cell,
        row: usize,
        styles: &ResolvedStyleSet,
    ) -> f64 {
        let mut owners = table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row)
            .peekable();
        if owners.peek().is_none() || owners.any(|owner| owner.row_span == 1) {
            return 0.0;
        }
        let (_, _, top, bottom) = self.resolve_stored_nested_cell_padding(cell, table, styles);
        top + bottom
    }

    /// 시작 경계를 걸친 셀의 마지막 행을 온전히 배치할 때 필요한 조각 높이.
    /// 끝 컷이 있으면 남은 유닛 전부를 받지 않으므로 그 셀의 증분 예약은 제외한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn straddle_continuation_demand(
        &self,
        table: &crate::model::table::Table,
        row: usize,
        start_row: usize,
        start_cut: &[usize],
        start_cut_is_block: bool,
        start_row_height_override: Option<f64>,
        resolved_row_heights: &[f64],
        straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
        styles: &ResolvedStyleSet,
        fragment_end: (usize, bool),
    ) -> Option<StraddleContinuationDemand> {
        if !matches!(
            table.layout_page_break(),
            crate::model::table::TablePageBreak::RowBreak
                | crate::model::table::TablePageBreak::CellBreak
        ) {
            return None;
        }
        let (end_row, end_cut_is_empty) = fragment_end;
        let closes_independent_opening_row = row == start_row
            && start_cut.is_empty()
            && self.stored_ordinary_row_closes_content(table, row, styles);
        self.spanning_cells(table)
            .filter(|cell| {
                let cell_row = cell.row as usize;
                let cell_end = cell_row + cell.row_span as usize;
                // 같은 행 재개도 남은 물리 띠를 소유한다. 예약과 paint는
                // 동일한 원본 셀·내용 창과 수용 전 prefix를 소비한다.
                // 표 전체 셀을 찾는 재개 판정은 이 행에서 닫히는 후보에만 한다.
                let resumes_own_row = || {
                    super::super::table_partial::resumes_inside_own_start_row(
                        table,
                        cell,
                        start_row,
                        start_cut,
                        start_cut_is_block,
                        start_row_height_override,
                        straddle_page_bands,
                    )
                };
                cell.row_span > 1
                    && cell_end > start_row
                    && cell_end == row + 1
                    && (cell_end < end_row || (cell_end == end_row && end_cut_is_empty))
                    && (cell_row < start_row || resumes_own_row())
            })
            .map(|cell| {
                let (su, eu) = self.rowbreak_straddle_cut_units(
                    table,
                    cell,
                    start_row,
                    end_row,
                    start_cut,
                    start_cut_is_block,
                    start_row_height_override,
                    // 이 소유자의 마지막 행은 온전히 받는다. 뒤 행에 있는
                    // 별도 끝 컷을 이 칸의 내용 컷으로 오인하지 않는다.
                    &[],
                    false,
                    None,
                    0.0,
                    resolved_row_heights,
                    straddle_page_bands,
                    styles,
                );
                let content = self.cell_cut_visible_height(cell, table, styles, su, eu);
                let carry = straddle_page_bands.iter().find(|carry| {
                    table
                        .cells
                        .get(carry.cell_index)
                        .is_some_and(|owner| std::ptr::eq(owner, cell))
                });
                let prefix = carry.and_then(|carry| carry.accepted_prefix_physical_height());
                let physical = prefix.map_or(0.0, |before| {
                    let unit_count = self.cell_units(cell, table, styles).len();
                    if closes_independent_opening_row
                        && content == 0.0
                        && carry.is_some_and(|carry| {
                            self.accepted_text_span_exhausted(table, cell, carry, styles)
                        })
                    {
                        return 0.0;
                    }
                    let declared = if cell.height < 0x8000_0000 {
                        hwpunit_to_px(cell.height as i32, self.dpi)
                    } else {
                        0.0
                    };
                    // 앞 조각이 줄 경계에서 닫혔으면 그 줄과 다음 줄 사이 간격은 쪽 경계가
                    // 소비했다. 남은 줄의 상자만 이어받는다(HACCP 보고서 71쪽 첫 띠 15.3px).
                    let line_cut = carry.and_then(|carry| carry.next_unit).filter(|unit| {
                        *unit > 0
                            && *unit < unit_count
                            && ((self.stored_plain_text_span_frame(table, cell)
                                && (self.cell_cut_visible_height(cell, table, styles, 0, *unit)
                                    - before)
                                    .abs() <= 0.1)
                                // 두 번 이상 끊어지면 이미 접힌 줄 간격만큼 누적 상자와
                                // 단일 조각의 높이가 달라진다. 남은 줄을 그대로 이어받은
                                // 완료 컷에는 그 간격을 되살리지 않는다.
                                || (row == start_row
                                    && !start_cut_is_block
                                    && start_row_height_override.is_some_and(|height| (height - content).abs() <= 0.1)
                                    && self.row_cut_consumes_all_ordinary_units(table, row, start_cut, styles)
                                    && cell.paragraphs.iter().all(|para| para.controls.is_empty())))
                    });
                    if let Some(unit) = line_cut {
                        return (declared - before).max(
                            self.cell_cut_visible_height(cell, table, styles, unit, unit_count),
                        );
                    }
                    let whole = self.cell_cut_visible_height(cell, table, styles, 0, unit_count);
                    (declared.max(whole) - before).max(0.0)
                });
                let physical = if content == 0.0 && row == start_row && start_cut.is_empty() {
                    physical.max(self.exhausted_span_padding_floor(table, cell, row, styles))
                } else {
                    physical
                };
                super::unit_diagnostics::trace_continuation_demand(
                    cell,
                    (content, physical),
                    (
                        prefix,
                        carry.and_then(|carry| carry.accepted_physical_height),
                    ),
                    carry.is_some_and(|carry| carry.fragment_cut.is_some()),
                );
                StraddleContinuationDemand { content, physical }
            })
            .reduce(|a, b| StraddleContinuationDemand {
                content: a.content.max(b.content),
                physical: a.physical.max(b.physical),
            })
    }

    /// 시작 블록 뒤에서 새로 시작한 일반 행 셀은 실제 수용 상자를 소유한다.
    /// 블록 안에서 시작한 셀은 아직 계상하지 않은 블록 공간을 추정하지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn accepted_straddle_after_block(
        &self,
        table: &crate::model::table::Table,
        resolved_row_heights: &[f64],
        trailing_start: Option<usize>,
        end_row: usize,
        end_cut: &[usize],
        is_continuation: bool,
        end_row_height_override: Option<f64>,
        straddle_row_relief: &[(usize, f64)],
        carried: &[crate::renderer::pagination::StraddleCellCarry],
        styles: &ResolvedStyleSet,
    ) -> Vec<crate::renderer::pagination::StraddleCellCarry> {
        let mut accepted: Vec<_> = carried
            .iter()
            .cloned()
            .map(|mut carry| {
                carry.accepted_physical_height = None;
                carry.owns_blank_band = false;
                carry
            })
            .collect();
        if let Some(start) = trailing_start {
            let ordinary = self.accepted_straddle_fragment_units(
                table,
                resolved_row_heights,
                start,
                end_row,
                &[],
                end_cut,
                is_continuation,
                None,
                end_row_height_override,
                straddle_row_relief,
                carried,
                styles,
            );
            for owner in ordinary.into_iter().filter(|carry| {
                table
                    .cells
                    .get(carry.cell_index)
                    .is_some_and(|cell| usize::from(cell.row) >= start)
            }) {
                accepted.retain(|carry| carry.cell_index != owner.cell_index);
                accepted.push(owner);
            }
        }
        accepted
    }

    /// 수용한 조각의 쪽 끝 빈 띠를 경계를 넘는 걸침 칸마다 누적한다.
    /// 내용 컷과 실제 상자 원장도 보존하고, 경계를 다 지난 칸은 버린다.
    pub(crate) fn straddle_page_bands_after_fragment(
        table: &crate::model::table::Table,
        carried_bands: &[crate::renderer::pagination::StraddleCellCarry],
        next_row: usize,
        band: f64,
        owns_blank_band: bool,
    ) -> Vec<crate::renderer::pagination::StraddleCellCarry> {
        table
            .cells
            .iter()
            .enumerate()
            .filter(|(index, cell)| {
                // 같은 행에서 재개할 때 내용 컷이 0→0이어도 앞 조각이
                // 실제 공간을 사용했을 수 있다. 내용과 물리 prefix를 함께
                // 유지해야 새 첫 상자로 오인해 선언 높이를 다시 예약하지 않는다.
                // 미접촉 미래 셀은 앞 조각의 수용 목록에 없다.
                let started_on_own_row = cell.row as usize == next_row
                    && carried_bands.iter().any(|carry| {
                        carry.cell_index == *index
                            && (carry.next_unit.is_some_and(|unit| unit > 0)
                                || carry.fragment_cut.is_some_and(|(start, end)| end > start)
                                || carry
                                    .accepted_physical_height
                                    .is_some_and(|height| height.is_finite() && height > 0.0))
                    });
                cell.row_span > 1
                    && ((cell.row as usize) < next_row || started_on_own_row)
                    && next_row < cell.row as usize + cell.row_span as usize
            })
            .map(|(index, _)| {
                let before = carried_bands
                    .iter()
                    .find(|carry| carry.cell_index == index)
                    .map_or(0.0, |carry| carry.physical_height);
                let accepted = carried_bands.iter().find(|carry| carry.cell_index == index);
                crate::renderer::pagination::StraddleCellCarry {
                    cell_index: index,
                    physical_height: before + band.max(0.0),
                    owns_blank_band: owns_blank_band
                        || accepted.is_some_and(|carry| carry.owns_blank_band),
                    accepted_physical_height: accepted
                        .and_then(|carry| carry.accepted_physical_height),
                    accepted_before_fragment: None,
                    next_unit: accepted.and_then(|carry| {
                        carry.fragment_cut.map(|(_, end)| end).or(carry.next_unit)
                    }),
                    fragment_cut: None,
                }
            })
            .collect()
    }
}
