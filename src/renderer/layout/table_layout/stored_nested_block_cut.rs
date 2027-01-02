//! 중첩 표의 병합 묶음을 원본 줄 재시작에서 나누는 컷.
//!
//! 한/글은 병합 칸의 글이 쪽 끝을 넘으면 그 줄부터 다음 쪽에 놓고, 재시작한 줄의 세로
//! 위치를 새 쪽 원점으로 저장한다. 묶음의 다른 칸은 앞 조각에서 모두 끝난다.
//! 행 유닛 생산, 예약 높이, 배치가 아래의 한 계산을 함께 쓴다.

use super::CellUnit;
use super::RowCut;
use crate::model::table::{Cell, Table, TablePageBreak};
use crate::renderer::layout::LayoutEngine;
use crate::renderer::style_resolver::ResolvedStyleSet;

/// 원본 재시작 하나로 두 조각이 된 병합 묶음.
#[derive(Debug, Clone)]
pub(in crate::renderer::layout) struct StoredNestedBlockCut {
    pub range: (usize, usize),
    /// 블록 칸 `(행, 열)` 순서의 앞 조각 끝이자 뒤 조각 시작.
    pub cut: RowCut,
    /// 묶음 행별 높이. 앞 조각과 뒤 조각의 합이 원래 묶음 높이보다 작아지지 않는다.
    pub opening_rows: Vec<f64>,
    pub closing_rows: Vec<f64>,
}

/// 앞 문단이 쪽 끝에서 끝나고 이 문단의 첫 줄이 새 쪽 원점에 저장됐는가
/// (문서 #812 15쪽: 병합 칸의 열두 문단 뒤 문단이 0 에서 다시 시작한다).
fn stored_paragraph_restarts_frame(cell: &Cell, unit: &CellUnit) -> bool {
    use crate::model::paragraph::LineSeg;
    if cell.dirty_flag
        || !unit.page_frame_reset_before
        || unit.vis_start != 0
        || unit.vis_end == 0
        || unit.para_idx == 0
    {
        return false;
    }
    let pair = cell
        .paragraphs
        .get(unit.para_idx - 1)
        .zip(cell.paragraphs.get(unit.para_idx));
    pair.is_some_and(|(previous, current)| {
        [previous, current].iter().all(|paragraph| {
            !paragraph.stored_text_partition_is_dirty()
                && !paragraph.cell_format_vpos_dirty
                && crate::renderer::cell_paragraph_has_only_text_metadata(paragraph)
        }) && previous
            .line_segs
            .last()
            .zip(current.line_segs.first())
            .is_some_and(|(last, first)| {
                (last.tag | first.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && last.vertical_pos > 0
                    && first.vertical_pos == 0
                    && last.line_height > 0
                    && first.line_height > 0
            })
    })
}

impl LayoutEngine {
    /// `row` 에서 시작하는 병합 묶음에 원본 줄 재시작이 있으면 그 컷과 두 조각의 행 높이.
    pub(in crate::renderer::layout) fn stored_nested_block_cut(
        &self,
        table: &Table,
        row: usize,
        rows: &[f64],
        styles: &ResolvedStyleSet,
    ) -> Option<StoredNestedBlockCut> {
        let profile = self.profile.get();
        if profile.session_edited()
            || !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
            || table.common.treat_as_char
            || table.cell_spacing != 0
            || !matches!(table.layout_page_break(), TablePageBreak::RowBreak)
            || !table
                .cells
                .iter()
                .any(|cell| usize::from(cell.row) == row && cell.row_span > 1)
        {
            return None;
        }
        let range = crate::renderer::layout::table_partial::rowspan_block_range(table, row);
        if range.0 != row || range.1 > rows.len() {
            return None;
        }
        let mut cells = Self::row_block_cells(table, range.0, range.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        let restart = |cell: &Cell, units: &[CellUnit]| {
            let mut found = units.iter().enumerate().skip(1).filter(|(_, unit)| {
                self.stored_in_paragraph_unit_is_original_restart(table, cell, unit)
                    || stored_paragraph_restarts_frame(cell, unit)
            });
            let first = found.next().map(|(index, _)| index);
            // 재시작이 둘 이상이면 조각이 셋 이상이라 이 두 조각 계산이 맞지 않는다.
            (first, found.next().is_some())
        };
        // 한/글은 쪽을 넘은 표의 개체 높이로 첫 조각 상자를 저장한다. 그 상자가 이 묶음
        // 안에서 닫히면 앞 행을 뺀 나머지가 앞 조각에 그린 묶음 높이다.
        let declared = i32::try_from(table.common.height).ok()?;
        let block_height: f64 = rows[range.0..range.1].iter().sum();
        let mut opening = crate::renderer::hwpunit_to_px(declared, self.dpi)
            - rows[..range.0].iter().sum::<f64>();
        if opening <= 0.0 {
            // 첫 조각이 앞 쪽에서 닫힌 표는 개체 높이로 이 묶음을 가를 수 없다. 앞 조각은
            // 묶음 전체에 걸친 칸이 선언한 높이까지 그린다(한/글 2020: 문서 #348 46쪽, 행
            // 18282 + 2102HU = 걸친 칸 20384HU. 되감기 전 글은 19502HU 이고 인쇄본의 둘째 행은
            // 974.1px 에서 1003px 까지다).
            opening = cells
                .iter()
                .filter(|cell| {
                    usize::from(cell.row) == range.0
                        && usize::from(cell.row_span) == range.1 - range.0
                })
                .filter_map(|cell| i32::try_from(cell.height).ok())
                .map(|height| crate::renderer::hwpunit_to_px(height, self.dpi))
                .fold(0.0, f64::max);
        }
        if opening <= 0.0 || opening >= block_height {
            return None;
        }
        let height = |cell: &Cell, units: &[CellUnit]| {
            let (_, _, top, bottom) = self.resolve_stored_nested_cell_padding(cell, table, styles);
            units.iter().map(|unit| unit.height).sum::<f64>() + top + bottom
        };
        let mut cut: RowCut = Vec::with_capacity(cells.len());
        let mut closing: f64 = 0.0;
        for cell in &cells {
            let units = self.cell_units(cell, table, styles);
            let (first, repeated) = restart(cell, &units);
            if repeated {
                return None;
            }
            if let Some(first) = first {
                // 묶음 전체에 걸친 칸만 두 조각의 높이를 정한다.
                if usize::from(cell.row) != range.0
                    || usize::from(cell.row_span) != range.1 - range.0
                    || self
                        .render_normalization
                        .borrow()
                        .cell_frame_reflowed(table, cell)
                {
                    return None;
                }
                closing = closing.max(height(cell, &units[first..]));
                cut.push(first);
            } else {
                cut.push(units.len());
            }
        }
        if closing <= 0.0 {
            return None;
        }
        // 앞 조각에 남는 내용은 저장된 상자 안에서 끝나야 한다.
        for (cell, &end) in cells.iter().zip(&cut) {
            let top: f64 = rows[range.0..usize::from(cell.row)].iter().sum();
            let units = self.cell_units(cell, table, styles);
            if top + height(cell, &units[..end]) > opening + 0.5 {
                return None;
            }
        }
        let mut left = opening;
        let mut opening_rows: Vec<f64> = rows[range.0..range.1]
            .iter()
            .map(|&row| {
                let used = left.min(row).max(0.0);
                left -= used;
                used
            })
            .collect();
        *opening_rows.last_mut()? += left.max(0.0);
        let mut closing_rows: Vec<f64> = rows[range.0..range.1]
            .iter()
            .zip(&opening_rows)
            .map(|(&row, &used)| (row - used).max(0.0))
            .collect();
        let short = closing - closing_rows.iter().sum::<f64>();
        *closing_rows.last_mut()? += short.max(0.0);
        Some(StoredNestedBlockCut {
            range,
            cut,
            opening_rows,
            closing_rows,
        })
    }

    /// 블록 공간 컷이 가리키는 조각의 `(첫 행, 행별 높이)`. 예약과 배치가 함께 쓴다.
    pub(in crate::renderer::layout) fn stored_nested_block_fragment_rows(
        &self,
        table: &Table,
        row: usize,
        rows: &[f64],
        start_cut: &[usize],
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<(usize, Vec<f64>)> {
        let first = crate::renderer::layout::table_partial::rowspan_block_range(table, row).0;
        let block = self.stored_nested_block_cut(table, first, rows, styles)?;
        if start_cut.is_empty() && end_cut == block.cut {
            Some((first, block.opening_rows))
        } else if end_cut.is_empty() && start_cut == block.cut {
            Some((first, block.closing_rows))
        } else {
            None
        }
    }
}
