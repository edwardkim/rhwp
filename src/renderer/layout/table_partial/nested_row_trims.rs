//! 조각이 닫은 뒤 다음 조각으로 넘기는 중첩 표 끝 행의 줄인 몫.

use super::{cell_cut_window, rowspan_block_range, start_cut_covers_cell};
use crate::model::{control::Control, table::Table};
use crate::renderer::{
    hwpunit_to_px, layout::LayoutEngine, pagination::NestedRowTrim,
    style_resolver::ResolvedStyleSet,
};

impl LayoutEngine {
    /// 수용한 조각의 컷에서 칸마다 중첩 표 행 창을 읽어 쪽 프레임이 줄인 몫을 낸다.
    ///
    /// `cell_box` 는 칸이 이번 조각에서 차지한 물리 상자 높이다. 배치와 같은
    /// [`LayoutEngine::nested_row_page_band`] 를 써서 예약과 그리기가 한 값을 본다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn nested_row_trims_after_fragment(
        &self,
        table: &Table,
        start_row: usize,
        end_row: usize,
        start_cut: &[usize],
        start_cut_is_block: bool,
        end_cut: &[usize],
        is_block_split: bool,
        cell_box: &dyn Fn(usize, usize) -> f64,
        incoming: &[NestedRowTrim],
        styles: &ResolvedStyleSet,
    ) -> Vec<NestedRowTrim> {
        if end_cut.is_empty() || end_row <= start_row {
            return Vec::new();
        }
        let split_start_block = (start_cut_is_block && !start_cut.is_empty())
            .then(|| rowspan_block_range(table, start_row));
        let split_end_block = is_block_split.then(|| rowspan_block_range(table, end_row - 1));
        let mut trims = Vec::new();
        for (cell_index, cell) in table.cells.iter().enumerate() {
            let cell_row = usize::from(cell.row);
            let cell_end_row = cell_row + usize::from(cell.row_span.max(1));
            let ends_here = if is_block_split {
                split_end_block.is_some_and(|(s, e)| cell_row < e && cell_end_row > s)
            } else {
                cell.row_span == 1 && cell_row + 1 == end_row
            };
            if !ends_here {
                continue;
            }
            let starts_here = start_cut_covers_cell(
                cell_row,
                cell_end_row,
                start_row,
                start_cut,
                start_cut_is_block,
                split_start_block,
            );
            let units = self.cell_units(cell, table, styles);
            let (first, end) = cell_cut_window(
                table,
                cell,
                start_cut_is_block,
                is_block_split,
                starts_here,
                split_start_block,
                true,
                split_end_block,
                start_cut,
                end_cut,
                Some(units.len()),
                start_row,
                end_row - 1,
            );
            if end <= first || end >= units.len() {
                continue;
            }
            for (para_index, para) in cell.paragraphs.iter().enumerate() {
                let [Control::Table(child)] = para.controls.as_slice() else {
                    continue;
                };
                let Some((row_lo, row_hi)) = self
                    .nested_row_range_from_cut_units(cell, table, styles, first, end, para_index)
                else {
                    continue;
                };
                if row_hi >= usize::from(child.row_count)
                    || crate::renderer::float_placement::nested_table_is_overlay(child)
                {
                    continue;
                }
                let lead: f64 = units[first..end]
                    .iter()
                    .take_while(|unit| unit.para_idx != para_index || unit.nested_row.is_none())
                    .map(|unit| unit.height)
                    .sum();
                let (_, _, pad_top, pad_bottom) =
                    self.resolve_stored_nested_cell_padding(cell, table, styles);
                let frame_bottom = cell_box(cell_row.max(start_row), cell_end_row.min(end_row))
                    - pad_top
                    - pad_bottom
                    - lead
                    - hwpunit_to_px(i32::from(child.outer_margin_top), self.dpi);
                let col_count = usize::from(child.col_count);
                let row_count = usize::from(child.row_count);
                let rows =
                    self.resolve_row_heights(child, col_count, row_count, None, styles, true);
                let band = self.nested_row_page_band(
                    child,
                    &rows,
                    row_lo,
                    row_hi,
                    self.resolved_nested_header_height(child, row_lo, styles),
                    Some(frame_bottom),
                    Self::incoming_nested_row_trim(incoming, cell_index, para_index, row_lo),
                    styles,
                );
                if band.trim > 0.0 {
                    trims.push(NestedRowTrim {
                        cell_index,
                        para_index,
                        child_row: row_hi - 1,
                        trim: band.trim,
                    });
                }
            }
        }
        trims
    }
}
