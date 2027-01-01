//! Reserve the source prefix that the fragment budget can actually own.

use crate::model::table::{Cell, Table};
use crate::renderer::hwpunit_to_px;

use super::LayoutEngine;

impl LayoutEngine {
    fn stored_continuous_span_prefixes(
        &self,
        table: &Table,
        cell: &Cell,
    ) -> Option<Vec<(f64, f64)>> {
        let profile = self.profile.get();
        crate::renderer::float_placement::stored_continuous_span_prefixes_hu(
            table,
            cell,
            profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout(),
            self.render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell),
        )
        .map(|prefixes| {
            prefixes
                .into_iter()
                .map(|(ink, padded)| {
                    (
                        hwpunit_to_px(ink, self.dpi),
                        hwpunit_to_px(padded, self.dpi),
                    )
                })
                .collect()
        })
    }

    /// 이 행에서 시작해 아래 행으로 이어지는 글줄 칸이 저장한 첫 조각의 높이. 저장 줄이 0 으로
    /// 되감긴 자리가 한/글이 나눈 자리다(문서 이슈 #800 57쪽: 두 행을 걸친 칸의 네 번째 줄이 0,
    /// 앞 세 줄 3244 + 안 여백 282 = 47.0px 가 조각 끝 행의 높이).
    pub(crate) fn stored_opening_straddle_frame_height(
        &self,
        table: &Table,
        row: usize,
    ) -> Option<f64> {
        use crate::model::paragraph::LineSeg;
        table
            .cells
            .iter()
            .filter(|cell| {
                usize::from(cell.row) == row
                    && cell.row_span > 1
                    && cell.text_direction == 0
                    && !cell.dirty_flag
                    && !self
                        .render_normalization
                        .borrow()
                        .cell_frame_reflowed(table, cell)
                    && cell.paragraphs.iter().all(|para| {
                        para.controls.is_empty()
                            && !para.stored_text_partition_is_dirty()
                            && !para.cell_format_vpos_dirty
                    })
            })
            .filter_map(|cell| {
                let mut lines = cell.paragraphs.iter().flat_map(|para| &para.line_segs);
                let mut last = lines.next()?;
                let valid = |line: &LineSeg| {
                    line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && line.line_height > 0
                        && line.line_spacing >= 0
                };
                if last.vertical_pos != 0 || !valid(last) {
                    return None;
                }
                for line in lines {
                    if !valid(line) {
                        return None;
                    }
                    if line.vertical_pos == 0 {
                        let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
                        return Some(
                            hwpunit_to_px(last.vertical_pos + last.line_height, self.dpi)
                                + top
                                + bottom,
                        );
                    }
                    if line.vertical_pos <= last.vertical_pos {
                        return None;
                    }
                    last = line;
                }
                None
            })
            .reduce(f64::max)
    }

    pub(crate) fn has_stored_continuous_spans(&self, table: &Table) -> bool {
        table
            .cells
            .iter()
            .any(|cell| self.stored_continuous_span_prefixes(table, cell).is_some())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stored_span_fragment_minimum(
        &self,
        table: &Table,
        start_row: usize,
        end_row: usize,
        row_heights: &[f64],
        fresh_row_budget: f64,
        available_row_budget: Option<f64>,
        minimum_content_height: f64,
    ) -> Option<f64> {
        if start_row >= end_row || end_row > row_heights.len() {
            return None;
        }
        let spacing = hwpunit_to_px(table.cell_spacing as i32, self.dpi);
        self.spanning_cells(table)
            .filter(|cell| {
                let first = usize::from(cell.row);
                first >= start_row
                    && first < end_row
                    && first + usize::from(cell.row_span) > end_row
            })
            .filter_map(|cell| {
                let prefixes = self.stored_continuous_span_prefixes(table, cell)?;
                // Reuse the established orphan threshold in source line space.
                // A short complete owner need not invent another line to reach it.
                let opening = prefixes
                    .iter()
                    .find(|(ink, _)| *ink >= minimum_content_height)
                    .or_else(|| prefixes.last())?;
                if opening.1 > fresh_row_budget {
                    return None;
                }
                let first = usize::from(cell.row);
                let origin = row_heights[start_row..first].iter().sum::<f64>()
                    + spacing * (first - start_row) as f64;
                let height = if let Some(available) = available_row_budget {
                    prefixes
                        .iter()
                        .rev()
                        .find(|(_, padded)| origin + *padded <= available)?
                        .1
                } else {
                    opening.1
                };
                Some(origin + height)
            })
            .reduce(f64::max)
    }
}
