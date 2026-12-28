//! Source row boxes authenticate partial text frames beyond the opening fragment.

use crate::model::paragraph::LineSeg;
use crate::model::table::{Cell, Table, TablePageBreak};

use super::{hwpunit_to_px, CellUnit, LayoutEngine, ResolvedStyleSet};

impl LayoutEngine {
    /// 첫 물리 조각이 실제로 소유한 글줄만 확인한다. 다음 쪽의 개체 때문에
    /// 현재 순수 글줄 컷을 개체 조각으로 분류하지 않는다. 미완료 소유자는
    /// 모두 원본 쪽 재시작에서 끝나야 하며 로컬 좌표 되감김은 수용하지 않는다.
    pub(crate) fn row_cut_has_original_plain_text_owners(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let profile = self.profile.get();
        let owners = self.indexed_row_cut_cell_order(table, row);
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
            || table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || owners.is_empty()
            || owners.len() != cut.len()
        {
            return false;
        }
        owners.iter().zip(cut).all(|(&index, &end)| {
            let cell = &table.cells[index];
            let units = self.cell_units(cell, table, styles);
            if usize::from(cell.row) != row
                || cell.row_span != 1
                || cell.dirty_flag
                || end == 0
                || end > units.len()
                || units
                    .get(end)
                    .is_some_and(|unit| !unit.page_frame_reset_before)
            {
                return false;
            }
            units[..end].iter().all(|unit| {
                let para = &cell.paragraphs[unit.para_idx];
                !unit.reflowed_line_slot
                    && unit.nested_row.is_none()
                    && unit.nested_table_fragment.is_none()
                    && !unit.mixed_nested_fragment
                    && unit.vis_start < unit.vis_end
                    && !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && para.controls.is_empty()
                    && para
                        .line_segs
                        .get(unit.vis_start..unit.vis_end)
                        .is_some_and(|lines| {
                            lines.iter().all(|line| {
                                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                    && line.vertical_pos >= 0
                                    && line.line_height > 0
                                    && line.line_spacing >= 0
                            })
                        })
            })
        })
    }

    /// 저장 쪽 재시작이 없는 칸을 문단 사이에서 자른 컷의 다음 글줄 높이. 개체가 섞인 칸은
    /// 되감김 대신, 첫 조각 상자의 남은 띠가 이 줄보다 얇은지로 조각 끝을 확인한다.
    pub(crate) fn row_cut_next_line_height_without_reset(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let owners = self.indexed_row_cut_cell_order(table, row);
        if table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || owners.is_empty()
            || owners.len() != cut.len()
        {
            return None;
        }
        let mut next_line: Option<f64> = None;
        for (&index, &end) in owners.iter().zip(cut) {
            let cell = &table.cells[index];
            if usize::from(cell.row) != row
                || cell.row_span != 1
                || cell.dirty_flag
                || cell.paragraphs.iter().any(|para| {
                    para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty
                })
            {
                return None;
            }
            let units = self.cell_units(cell, table, styles);
            if end >= units.len() {
                continue;
            }
            let next = &units[end];
            // 문단 사이이거나 안쪽 표의 행 사이여야 온전한 조각 끝이다.
            let ends_between_paragraphs = end > 0
                && next.vis_start == 0
                && next.nested_row.is_none()
                && next.para_idx != units[end - 1].para_idx;
            if !(ends_between_paragraphs
                || end > 0 && units[end - 1].closes_whole_nested_row_before(next))
                || units.iter().enumerate().any(|(index, unit)| {
                    unit.page_frame_reset_before
                        && !(index > end
                            && self
                                .stored_restart_follows_nested_cut(cell, &units[end - 1..=index]))
                })
            {
                return None;
            }
            next_line = Some(next_line.map_or(next.height, |height| height.min(next.height)));
        }
        next_line
    }

    /// 안쪽 표를 행 사이에서 나눈 저장 쪽은 그 표 다음 문단에서야 좌표가 되감긴다. 되감긴 첫 줄이
    /// 다음 쪽으로 넘어간 안쪽 행들의 높이만큼 내려가 있으면 저장된 쪽도 같은 행에서 나뉜 것이다.
    /// `units` 는 컷 바로 앞 유닛부터 되감긴 유닛까지다.
    fn stored_restart_follows_nested_cut(&self, cell: &Cell, units: &[CellUnit]) -> bool {
        let [before, carried @ .., restart] = units else {
            return false;
        };
        let carried_height: f64 = carried.iter().map(|unit| unit.height).sum();
        !carried.is_empty()
            && carried
                .iter()
                .all(|unit| unit.para_idx == before.para_idx && unit.nested_row.is_some())
            && restart.vis_start == 0
            && restart.para_idx == before.para_idx + 1
            && cell.paragraphs[restart.para_idx]
                .line_segs
                .first()
                .is_some_and(|line| {
                    (hwpunit_to_px(line.vertical_pos, self.dpi) - carried_height).abs() <= 1.0
                })
    }

    /// 일반 부분 컷의 저장 글줄은 중첩 개체의 물리 조각을 입증하지 않는다.
    /// 해당 행의 실제 소유자 전부가 원본 일반 글줄 상자를 공유하는지 확인한다.
    pub(crate) fn row_has_original_plain_text_owners(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
    ) -> bool {
        let owners: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| {
                usize::from(cell.row) <= row
                    && row < usize::from(cell.row) + usize::from(cell.row_span)
            })
            .collect();
        !owners.is_empty()
            && owners.len() == cut.len()
            && owners.iter().all(|cell| {
                usize::from(cell.row) == row
                    && cell.row_span == 1
                    && self.stored_plain_text_cell_frame(table, cell)
            })
    }

    /// 원본 빈 행의 논리 줄 상자와 활성 여백. 가시 글자의 고아 기준과 구분하되
    /// 이 상자보다 작은 물리 띠로 행을 완결하지 않는다.
    pub(crate) fn stored_empty_row_frame_height(
        &self,
        table: &Table,
        row: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let owners = self.indexed_row_cut_cell_order(table, row);
        if owners.is_empty() {
            return None;
        }
        let mut height = 0_i64;
        for &index in owners.iter() {
            let cell = &table.cells[index];
            if cell.row_span != 1
                || cell.text_direction != 0
                || cell.height > i32::MAX as u32
                || !self.stored_plain_text_cell_frame(table, cell)
            {
                return None;
            }
            let mut end = 0_i64;
            for para in &cell.paragraphs {
                if !para.text.is_empty()
                    || para.has_para_text
                    || !para.title_marks.is_empty()
                    || para.column_type != crate::model::paragraph::ColumnBreakType::None
                    || para
                        .numbering_marker
                        .text()
                        .is_some_and(|text| !text.is_empty())
                    || !styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .is_some_and(|style| style.head_type == crate::model::style::HeadType::None)
                {
                    return None;
                }
                for line in &para.line_segs {
                    let top = i64::from(line.vertical_pos);
                    if top < end {
                        return None;
                    }
                    end = top + i64::from(line.line_height);
                }
            }
            let pad = cell.effective_padding(&table.padding);
            if pad.top < 0 || pad.bottom < 0 {
                return None;
            }
            let occupied = end + i64::from(pad.top) + i64::from(pad.bottom);
            if occupied > i64::from(cell.height) {
                return None;
            }
            height = height.max(occupied);
        }
        Some(crate::renderer::hwpunit_to_px(
            i32::try_from(height).ok()?,
            self.dpi,
        ))
    }

    pub(crate) fn stored_span_opening_frame(
        &self,
        table: &Table,
        row: usize,
    ) -> Option<crate::renderer::float_placement::StoredSpanOpeningFrame> {
        let profile = self.profile.get();
        crate::renderer::float_placement::stored_span_opening_frame(
            table,
            row,
            profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout(),
            profile.session_edited(),
            self.render_normalization
                .borrow()
                .row_frame_reflowed(table, row),
        )
    }

    /// A frame with blank tail cannot identify an ordinary row cut from one
    /// cell alone. Completed siblings fit; remaining owners must agree on the
    /// same source ink boundary before restarting within their paragraph.
    pub(super) fn stored_row_cut_has_shared_ink_end(
        &self,
        table: &Table,
        cell: &Cell,
        previous: &LineSeg,
        frame: i64,
    ) -> bool {
        let padding = cell.effective_padding(&table.padding);
        let ink_end = i64::from(previous.vertical_pos)
            + i64::from(previous.line_height)
            + i64::from(padding.top)
            + i64::from(padding.bottom);
        let mut shared_boundary = false;
        for peer in table
            .cells
            .iter()
            .filter(|peer| peer.row == cell.row && peer.row_span == 1 && peer.col != cell.col)
        {
            if peer.dirty_flag
                || peer.paragraphs.iter().any(|para| {
                    !para.controls.is_empty()
                        || para.stored_text_partition_is_dirty()
                        || para.cell_format_vpos_dirty
                        || para.line_segs.is_empty()
                        || para.line_segs.iter().any(|line| {
                            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                                || line.vertical_pos < 0
                                || line.line_height <= 0
                        })
                })
            {
                return false;
            }
            let pad = peer.effective_padding(&table.padding);
            let peer_padding = i64::from(pad.top) + i64::from(pad.bottom);
            let shared = peer.paragraphs.iter().any(|para| {
                para.line_segs.windows(2).any(|pair| {
                    let (before, after) = (&pair[0], &pair[1]);
                    let prefix: Vec<_> = peer
                        .paragraphs
                        .iter()
                        .flat_map(|paragraph| &paragraph.line_segs)
                        .take_while(|line| !std::ptr::eq(*line, before))
                        .collect();
                    before.vertical_pos > 0
                        && after.vertical_pos == 0
                        && before.line_spacing >= 0
                        && after.text_start > before.text_start
                        && before.column_start == after.column_start
                        && before.segment_width > 0
                        && before.segment_width == after.segment_width
                        && prefix
                            .windows(2)
                            .all(|lines| lines[0].vertical_pos <= lines[1].vertical_pos)
                        && prefix
                            .last()
                            .is_none_or(|line| line.vertical_pos <= before.vertical_pos)
                        && i64::from(before.vertical_pos)
                            + i64::from(before.line_height)
                            + peer_padding
                            == ink_end
                        && ink_end < frame
                        && frame
                            < ink_end
                                + i64::from(before.line_spacing)
                                + i64::from(after.line_height)
                        && frame < i64::from(peer.height)
                })
            });
            if shared {
                shared_boundary = true;
                continue;
            }
            let lines: Vec<_> = peer
                .paragraphs
                .iter()
                .flat_map(|para| &para.line_segs)
                .collect();
            if lines.is_empty()
                || lines
                    .windows(2)
                    .any(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
                || lines.iter().any(|line| {
                    i64::from(line.vertical_pos) + i64::from(line.line_height) + peer_padding
                        > frame
                })
            {
                return false;
            }
        }
        shared_boundary
    }

    pub(crate) fn stored_row_boxes_exceed_first_frame(&self, table: &Table) -> bool {
        if table.common.height == 0 || table.common.height > i32::MAX as u32 {
            return false;
        }
        // Rows without a single-row declaration contribute a zero lower bound.
        // A merged-only row cannot erase the independently declared other rows.
        let lower_bound: i64 = self
            .indexed_raw_row_heights(table)
            .iter()
            .filter(|&&height| height < 0x8000_0000)
            .map(|&height| i64::from(height))
            .sum();
        lower_bound + i64::from(table.cell_spacing) * i64::from(table.row_count.saturating_sub(1))
            > i64::from(table.common.height)
    }

    pub(crate) fn stored_two_line_row_cut_frame(
        &self,
        table: &Table,
        row: usize,
        styles: &ResolvedStyleSet,
    ) -> bool {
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
        {
            return false;
        }
        let cells: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row)
            .collect();
        !cells.is_empty()
            && cells.iter().all(|cell| {
                cell.row_span == 1
                    && !cell.dirty_flag
                    && cell.paragraphs.iter().all(|para| {
                        !para.stored_text_partition_is_dirty()
                            && !para.cell_format_vpos_dirty
                            && para.controls.is_empty()
                    })
            })
            && cells.iter().any(|cell| {
                let [first, next] = cell.paragraphs.as_slice() else {
                    return false;
                };
                let ([before], [after]) = (first.line_segs.as_slice(), next.line_segs.as_slice())
                else {
                    return false;
                };
                let padding = cell.effective_padding(&table.padding);
                (before.tag | after.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && before.vertical_pos == 0
                    && after.vertical_pos == 0
                    && before.line_height > 0
                    && after.line_height > 0
                    && before.line_spacing >= 0
                    && i64::from(before.line_height)
                        + i64::from(before.line_spacing)
                        + i64::from(after.line_height)
                        + i64::from(padding.top)
                        + i64::from(padding.bottom)
                        == i64::from(cell.height)
                    && [first, next].iter().all(|para| {
                        styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .is_some_and(|style| {
                                style.spacing_before == 0.0 && style.spacing_after == 0.0
                            })
                    })
            })
    }
}
