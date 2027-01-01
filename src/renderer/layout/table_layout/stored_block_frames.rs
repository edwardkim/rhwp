//! 저장 쪽 경계에서 나뉜 블록의 내용 컷과 물리 행 상자를 구분한다.

use crate::model::table::{Cell, Table, TablePageBreak};
use crate::renderer::hwpunit_to_px;

use super::{CellUnit, LayoutEngine, ResolvedStyleSet};

impl LayoutEngine {
    /// 원본 저장 쪽을 여닫는 두 개 이상의 독립 본문 칸이 같은 끝 행을
    /// 공유할 때, 마지막 줄 상자까지를 현재 조각의 물리 점유로 사용한다.
    /// 뒤 줄간격은 다음 줄 원점의 전진이며 닫힌 상자의 하단이 아니다.
    pub(crate) fn stored_text_block_closing_height(
        &self,
        table: &Table,
        range: (usize, usize),
        start_cut: &[usize],
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let mut cells = Self::row_block_cells(table, range.0, range.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if cells.len() != start_cut.len() || cells.len() != end_cut.len() {
            return None;
        }
        let mut active = 0;
        let mut height_hu = 0;
        for ((cell, &start), &end) in cells.iter().zip(start_cut).zip(end_cut) {
            if start == end {
                continue;
            }
            if usize::from(cell.row) + usize::from(cell.row_span) != range.1
                || !self.stored_plain_text_cell_frame(table, cell)
            {
                return None;
            }
            let units = self.cell_units(cell, table, styles);
            let padding = cell.effective_vertical_padding_hu(&table.padding);
            if start == 0
                || !units.get(start)?.page_frame_reset_before
                || !units.get(end)?.page_frame_reset_before
                || padding < 0
            {
                return None;
            }
            let mut bottom = 0;
            for (index, unit) in units.get(start..end)?.iter().enumerate() {
                let para = cell.paragraphs.get(unit.para_idx)?;
                let line = para.line_segs.get(unit.vis_start)?;
                if unit.reflowed_line_slot
                    || unit.vis_end != unit.vis_start + 1
                    || line.vertical_pos < bottom
                    || (index == 0 && line.vertical_pos != 0)
                {
                    return None;
                }
                bottom = line.vertical_pos.checked_add(line.line_height)?;
            }
            let padded = bottom.checked_add(padding)?;
            height_hu = height_hu.max(padded);
            active += 1;
        }
        (active >= 2).then(|| hwpunit_to_px(height_hu, self.dpi))
    }

    /// 완료한 병합 라벨의 전체 행합과 일반 칸의 첫 저장 조각은 별도 상자다.
    /// 미완료 칸의 실제 쪽 재시작과 더 작은 셀 선언이 함께 인증한 경우만
    /// 그 첫 물리 상자를 보존한다. 뒤 조각의 내용 컷이나 전체 행합을 차감하지 않는다.
    pub(crate) fn stored_block_opening_cell_rows(
        &self,
        table: &Table,
        range: (usize, usize),
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<Vec<f64>> {
        let (first, end) = range;
        if end <= first + 1
            || table.cell_spacing != 0
            || table.layout_page_break() != TablePageBreak::RowBreak
        {
            return None;
        }
        let mut cells = Self::row_block_cells(table, first, end);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if cells.is_empty()
            || cells.len() != end_cut.len()
            || cells
                .iter()
                .any(|cell| !self.stored_body_text_cell_frame(table, cell))
        {
            return None;
        }
        let mut rows: Vec<u32> = (first..end)
            .map(|row| {
                cells
                    .iter()
                    .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
                    .map(|cell| cell.height)
                    .max()
                    .filter(|height| *height > 0 && *height <= i32::MAX as u32)
            })
            .collect::<Option<_>>()?;
        let mut spanning = false;
        let mut opening = None;
        for (cell, &cut) in cells.into_iter().zip(end_cut) {
            let units = self.cell_units(cell, table, styles);
            if cut == 0 || cut > units.len() {
                return None;
            }
            let offset = usize::from(cell.row).checked_sub(first)?;
            if cell.row_span > 1 {
                let covered = rows.get(offset..offset + usize::from(cell.row_span))?;
                if cut != units.len()
                    || covered.iter().map(|&height| u64::from(height)).sum::<u64>()
                        != u64::from(cell.height)
                    || !self.stored_block_cell_frames_fit(table, cell, styles)
                {
                    return None;
                }
                spanning = true;
            } else {
                if !self.stored_block_cell_frames_fit_in_height(table, cell, styles, rows[offset]) {
                    return None;
                }
                if cut < units.len() {
                    if offset + 1 != rows.len()
                        || !units[cut].page_frame_reset_before
                        || cell.height == 0
                        || cell.height >= rows[offset]
                        || opening.is_some_and(|height| height != cell.height)
                    {
                        return None;
                    }
                    opening = Some(cell.height);
                } else if cell.height != rows[offset] {
                    return None;
                }
            }
        }
        if !spanning {
            return None;
        }
        *rows.last_mut()? = opening?;
        let physical: Vec<_> = rows
            .into_iter()
            .map(|height| hwpunit_to_px(height as i32, self.dpi))
            .collect();
        for (row, &height) in (first..end).zip(&physical) {
            if self.row_block_cut_row_content_height(table, first, end, row, &[], end_cut, styles)
                > height
            {
                return None;
            }
        }
        Some(physical)
    }

    /// 병합 블록의 실제 컷이 원본 일반 글줄의 다음 쪽 프레임을 여는가.
    /// 블록 뒤의 미수용 행은 컷 0을 유지한다. 완료한 걸침 칸은 다음 줄의
    /// 소유자가 아니며, 미완료 칸은 모두 같은 저장 쪽 경계에서 끝나야 한다.
    /// 물리 프레임의 종료선 자체는 호출자가 원본 호스트·개체 예산에서 인증한다.
    pub(crate) fn row_block_cut_closes_original_text_frame(
        &self,
        table: &Table,
        range: (usize, usize),
        end_row: usize,
        start_cut: &[usize],
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut cells = Self::row_block_cells(table, range.0, range.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if range.0 >= end_row
            || end_row > range.1
            || cells.is_empty()
            || cells.len() != end_cut.len()
            || (!start_cut.is_empty() && cells.len() != start_cut.len())
        {
            return false;
        }
        let mut opens_next_frame = false;
        for (index, cell) in cells.into_iter().enumerate() {
            if !self.stored_plain_text_cell_frame(table, cell) {
                return false;
            }
            let units = self.cell_units(cell, table, styles);
            let start = start_cut.get(index).copied().unwrap_or(0);
            let end = end_cut[index];
            if std::env::var_os("RHWP_DIAG_SCAN").is_some() {
                eprintln!(
                    "DIAG_SCAN BLOCK_TEXT_FRAME_OWNER row={} col={} units={} start={} end={} next_frame={}",
                    cell.row, cell.col, units.len(), start, end,
                    units.get(end).is_some_and(|unit| unit.page_frame_reset_before),
                );
            }
            if start > end || end > units.len() {
                return false;
            }
            if usize::from(cell.row) >= end_row {
                if start != 0 || end != 0 {
                    return false;
                }
                continue;
            }
            if end == units.len() {
                continue;
            }
            if end <= start || !units[end].page_frame_reset_before {
                return false;
            }
            // 공통 유닛이 인증한 저장 경계만 소비한다. 단순한 문단별 vpos=0이나
            // 새로 조판한 줄을 다른 칸의 되감김으로 쪽 경계에 승격하지 않는다.
            if units[start..=end]
                .iter()
                .any(|unit| unit.reflowed_line_slot)
            {
                return false;
            }
            opens_next_frame = true;
        }
        opens_next_frame
    }

    /// 현재 소유한 원본 컷이 독립된 저장 쪽 프레임을 여닫는가.
    /// 앞뒤 조각의 중첩 개체를 현재 컷의 소유로 추정하지 않는다.
    pub(crate) fn row_block_cut_is_original_source_page(
        &self,
        table: &Table,
        range: (usize, usize),
        start_cut: &[usize],
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let profile = self.profile.get();
        if !profile.hwp5_stored_pagination_layout()
            || profile.session_edited()
            || table.common.treat_as_char
            || table.cell_spacing != 0
            || table.layout_page_break() != TablePageBreak::RowBreak
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
        {
            return false;
        }
        let mut cells = Self::row_block_cells(table, range.0, range.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if cells.is_empty() || cells.len() != start_cut.len() || cells.len() != end_cut.len() {
            return false;
        }
        let mut opens_next_frame = false;
        // 한 칸이 저장 쪽 프레임 한 장을 온전히 여닫으면 이 조각이 그 원본 쪽이다. 같은 조각의 다른
        // 칸은 중첩 표의 행 경계처럼 바깥 줄에 되감김이 없는 곳에서 끊길 수 있다. 그런 칸은 쪽을
        // 인증하지 않지만, 컷 안쪽에 다른 저장 쪽 경계를 품지 않아야 한다(조달청 설계 평가지침
        // 대비표 28~38쪽: 사유 칸은 22줄마다 되감기고 현행·개정 칸은 중첩 표 행에서 끊긴다.
        // 한/글 2024 Print 는 이 조각들을 모두 쪽 프레임 끝 712px 에서 닫는다).
        for ((cell, &start), &end) in cells.iter().zip(start_cut).zip(end_cut) {
            let units = self.cell_units(cell, table, styles);
            if cell.dirty_flag || start > end || end > units.len() {
                return false;
            }
            if start == end {
                // 다 소비했거나 아직 열리지 않은 칸은 이 조각에 내용이 없다.
                if end != units.len() && start != 0 {
                    return false;
                }
                continue;
            }
            let certified = start > 0
                && units[start].page_frame_reset_before
                && (end == units.len() || units[end].page_frame_reset_before)
                && self.stored_cell_cut_keeps_source_units(cell, &units, start, end);
            if !certified {
                if units[start + 1..end]
                    .iter()
                    .any(|unit| unit.page_frame_reset_before)
                {
                    return false;
                }
                continue;
            }
            if end < units.len() {
                opens_next_frame = true;
            }
        }
        opens_next_frame
    }

    /// 블록의 첫 조각이 원본 쪽 프레임 한 장을 가득 채우는가.
    ///
    /// 첫 조각에는 여는 되감김이 없다. 대신 한 칸이 처음부터 저장 되감김까지를 원본 줄 그대로
    /// 소유하고, 그 다음 저장 줄을 같은 프레임(`frame_height`)에 더 놓을 수 없으면 한/글이 프레임이
    /// 차서 쪽을 넘긴 것이다. 행이 쪽 중간에서 시작했다면 첫 저장 프레임은 그보다 짧다.
    pub(crate) fn row_block_opening_cut_fills_source_page(
        &self,
        table: &Table,
        range: (usize, usize),
        end_cut: &[usize],
        frame_height: f64,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let profile = self.profile.get();
        if !profile.hwp5_stored_pagination_layout()
            || profile.session_edited()
            || table.common.treat_as_char
            || table.cell_spacing != 0
            || table.layout_page_break() != TablePageBreak::RowBreak
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
        {
            return false;
        }
        let mut cells = Self::row_block_cells(table, range.0, range.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if cells.is_empty() || cells.len() != end_cut.len() {
            return false;
        }
        let mut fills_frame = false;
        for (cell, &end) in cells.iter().zip(end_cut) {
            let units = self.cell_units(cell, table, styles);
            if cell.dirty_flag || end > units.len() {
                return false;
            }
            if end == 0 {
                continue;
            }
            let certified = end < units.len()
                && units[end].page_frame_reset_before
                && self.stored_cell_cut_keeps_source_units(cell, &units, 0, end);
            if units[1..end]
                .iter()
                .any(|unit| unit.page_frame_reset_before)
            {
                return false;
            }
            if !certified {
                continue;
            }
            let (_, _, top, bottom) = self.resolve_stored_nested_cell_padding(cell, table, styles);
            let extent = units[..end].iter().map(|unit| unit.height).sum::<f64>() + top + bottom;
            if extent <= frame_height + 0.5 && extent + units[end].height > frame_height + 0.5 {
                fills_frame = true;
            }
        }
        fills_frame
    }

    /// 컷 `start..end` 의 유닛이 모두 원본 저장 줄·온전한 중첩 표 전진을 그대로 쓰는가.
    fn stored_cell_cut_keeps_source_units(
        &self,
        cell: &crate::model::table::Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
    ) -> bool {
        use crate::model::{control::Control, paragraph::LineSeg};

        let mut index = start;
        while index < end {
            let unit = &units[index];
            let para = &cell.paragraphs[unit.para_idx];
            if matches!(para.controls.as_slice(), [Control::Table(_)]) {
                let stop = units[index..end]
                    .iter()
                    .position(|next| next.para_idx != unit.para_idx)
                    .map_or(end, |length| index + length);
                if !self.stored_nested_group_matches_source_advance(
                    cell,
                    unit.para_idx,
                    &units[index..stop],
                ) {
                    return false;
                }
                index = stop;
                continue;
            }
            if unit.reflowed_line_slot
                || unit.vis_end <= unit.vis_start
                || para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
                || para
                    .controls
                    .iter()
                    .any(|control| !matches!(control, Control::Header(_) | Control::Footer(_)))
                || !para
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
            {
                return false;
            }
            index += 1;
        }
        true
    }

    /// 온전한 중첩 표의 원본 전진과 선언 상자, 현재 행 유닛의 점유가 같은가.
    /// 개체를 포함한 문단 그룹에서 한 번 확인하며 부분 행 컷은 인증하지 않는다.
    fn stored_nested_group_matches_source_advance(
        &self,
        cell: &crate::model::table::Cell,
        para_index: usize,
        units: &[CellUnit],
    ) -> bool {
        use crate::model::{control::Control, paragraph::LineSeg, shape::VertAlign};
        let para = &cell.paragraphs[para_index];
        let [Control::Table(child)] = para.controls.as_slice() else {
            return false;
        };
        let [line] = para.line_segs.as_slice() else {
            return false;
        };
        let Some(next) = cell.paragraphs.get(para_index + 1) else {
            return false;
        };
        let Some(next_line) = next.line_segs.first() else {
            return false;
        };
        let source_line = |line: &LineSeg| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
                && line.line_spacing >= 0
        };
        if !para.text.trim().is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || next.stored_text_partition_is_dirty()
            || next.cell_format_vpos_dirty
            || !source_line(line)
            || !source_line(next_line)
            || child.common.treat_as_char
            || !child.common.flow_with_text
            || child.common.allow_overlap
            || child.common.vert_align != VertAlign::Top
            || !crate::renderer::float_placement::is_para_topbottom_float(&child.common)
            || child.caption.is_some()
            || child.common.height == 0
            || child.common.height > i32::MAX as u32
            || child.outer_margin_top < 0
            || child.outer_margin_bottom < 0
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
            || child.cells.is_empty()
            || child.cells.iter().any(|cell| {
                cell.dirty_flag
                    || cell.paragraphs.iter().any(|para| {
                        para.stored_text_partition_is_dirty()
                            || para.cell_format_vpos_dirty
                            || para.line_segs.is_empty()
                            || !para.line_segs.iter().all(source_line)
                            || para.controls.iter().any(|control| {
                                !matches!(control, Control::Header(_) | Control::Footer(_))
                            })
                    })
            })
            || units.len() != usize::from(child.row_count)
            || units.iter().enumerate().any(|(row, unit)| {
                unit.nested_row != Some(row)
                    || unit.nested_table_fragment.is_some()
                    || unit.mixed_nested_fragment
                    || unit.reflowed_line_slot
            })
        {
            return false;
        }
        let declared = i64::from(child.common.height)
            + i64::from(child.outer_margin_top)
            + i64::from(child.outer_margin_bottom);
        let source_advance = i64::from(next_line.vertical_pos) - i64::from(line.vertical_pos);
        if source_advance != declared || source_advance <= 0 || source_advance > i64::from(i32::MAX)
        {
            return false;
        }
        let measured = units.iter().map(|unit| unit.height).sum::<f64>();
        // 원본 정수 HU로 선언한 점유와 같은지 확인한다. 화면 좌표를 보정하지 않는다.
        (measured - hwpunit_to_px(source_advance as i32, self.dpi)).abs()
            <= hwpunit_to_px(1, self.dpi)
    }

    /// 실제 원본 줄·단일행 선언·걸침 셀의 저장 쪽 재시작이 함께 증명하는 행 상자.
    /// 편집/재조판과 중첩 개체는 `stored_body_text_cell_frame`에서 제외한다.
    /// 분리 괘선의 간격은 행과 별도 소유자이므로 이 연속 행 상자 계약을 쓰지 않는다.
    pub(crate) fn stored_block_source_rows(
        &self,
        table: &Table,
        range: (usize, usize),
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<Vec<f64>> {
        let (first, end) = range;
        if end <= first + 1
            || table.cell_spacing != 0
            || table.layout_page_break() != TablePageBreak::RowBreak
        {
            return None;
        }
        let mut cells = Self::row_block_cells(table, first, end);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if cells.is_empty()
            || end_cut.len() != cells.len()
            || cells
                .iter()
                .any(|cell| !self.stored_body_text_cell_frame(table, cell))
        {
            return None;
        }
        let span_restart = cells.iter().zip(end_cut).any(|(cell, &unit)| {
            cell.row_span > 1
                && unit > 0
                && self.cell_unit_opens_stored_page_frame(cell, table, styles, unit)
        });
        // 병합 제목이 먼저 끝난 뒤 일반 칸에서 쪽을 나눌 수도 있다. 이때는
        // 실제 미완료 칸의 저장 경계와 완료한 병합 칸의 선언 합을 함께 확인한다.
        let completed_spans = cells.iter().zip(end_cut).all(|(cell, &unit)| {
            cell.row_span == 1 || unit == self.cell_units(cell, table, styles).len()
        });
        let ordinary_restart = cells.iter().zip(end_cut).any(|(cell, &unit)| {
            cell.row_span == 1
                && unit > 0
                && self.cell_unit_opens_stored_page_frame(cell, table, styles, unit)
        });
        if !span_restart && !(completed_spans && ordinary_restart) {
            return None;
        }
        let rows: Vec<_> = (first..end)
            .map(|row| {
                let owners: Vec<_> = cells
                    .iter()
                    .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
                    .collect();
                if owners.is_empty() {
                    return None;
                }
                let mut declared = 0_u32;
                for cell in owners {
                    if cell.height == 0 || cell.height > i32::MAX as u32 {
                        return None;
                    }
                    if !self.stored_block_cell_frames_fit(table, cell, styles) {
                        return None;
                    }
                    declared = declared.max(cell.height);
                }
                Some(declared)
            })
            .collect::<Option<_>>()?;
        if !span_restart {
            let spans: Vec<_> = cells.iter().filter(|cell| cell.row_span > 1).collect();
            if spans.is_empty()
                || spans.iter().any(|cell| {
                    let start = usize::from(cell.row).checked_sub(first);
                    let covered =
                        start.and_then(|start| rows.get(start..start + usize::from(cell.row_span)));
                    !covered.is_some_and(|rows| {
                        rows.iter().map(|&height| u64::from(height)).sum::<u64>()
                            == u64::from(cell.height)
                    })
                })
            {
                return None;
            }
        }
        // 병합 칸의 저장 높이가 걸친 행의 합보다 크면 그 차이는 병합이 끝나는 행이 갖는다
        // (문서 #557 298쪽: 26042 = 행 14 의 4282 + 행 15 의 21760, 행 15 홑칸 저장 높이는 20782).
        let mut rows: Vec<_> = rows.into_iter().map(i64::from).collect();
        for cell in cells.iter().filter(|cell| cell.row_span > 1) {
            let start = usize::from(cell.row) - first;
            let stop = start + usize::from(cell.row_span);
            if let Some(covered) = rows.get_mut(start..stop) {
                let missing = i64::from(cell.height) - covered.iter().sum::<i64>();
                if let Some(last) = covered.last_mut().filter(|_| missing > 0) {
                    *last += missing;
                }
            }
        }
        rows.into_iter()
            .map(|height| {
                i32::try_from(height)
                    .ok()
                    .map(|height| hwpunit_to_px(height, self.dpi))
            })
            .collect()
    }

    /// 블록의 첫 행 하나만 저장 쪽 경계에서 나뉜 조각의 행 상자.
    ///
    /// 나뉜 칸이 모두 저장된 새 쪽에서 이어지고 그 행의 상자를 내용이 아니라 칸 선언 높이가
    /// 정했으면, 한/글은 앞 조각이 쓴 만큼만 뺀 선언 높이를 다음 쪽에 남긴다. 중첩 표가 든 칸도
    /// 같다(문서 #668 250·251쪽: 33769 HU 가운데 앞쪽 309.4px, 다음 쪽 140.9px). 뒤 행은 이
    /// 조각이 건드리지 않았으므로 측정한 높이를 그대로 쓴다.
    pub(crate) fn stored_block_split_row_rows(
        &self,
        table: &Table,
        range: (usize, usize, usize),
        end_cut: &[usize],
        measured: &[f64],
        styles: &ResolvedStyleSet,
    ) -> Option<Vec<f64>> {
        let (first, stop, end) = range;
        let profile = self.profile.get();
        if stop != first + 1
            || end <= stop
            || table.cell_spacing != 0
            || table.common.treat_as_char
            || table.layout_page_break() != TablePageBreak::RowBreak
            || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
        {
            return None;
        }
        let mut cells = Self::row_block_cells(table, first, end);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if cells.len() != end_cut.len() {
            return None;
        }
        let mut declared = 0_u32;
        let mut split_span = false;
        let mut split_row = false;
        for (cell, &unit) in cells.iter().zip(end_cut) {
            if usize::from(cell.row) != first {
                if unit > 0 {
                    return None;
                }
                continue;
            }
            if cell.dirty_flag
                || self
                    .render_normalization
                    .borrow()
                    .cell_frame_reflowed(table, cell)
            {
                return None;
            }
            if cell.row_span == 1 {
                declared = declared.max(cell.height);
            }
            let units = self.cell_units(cell, table, styles).len();
            if unit < units {
                let opens =
                    |at: usize| self.cell_unit_opens_stored_page_frame(cell, table, styles, at);
                // 선언 높이로 남은 몫을 셈할 수 있는 것은 저장 쪽 경계가 하나일 때뿐이다. 여러
                // 쪽을 잇는 칸은 앞쪽에서 글이 끝난 행의 빈 띠가 남지 않는다(#10187 37쪽).
                if unit == 0 || !opens(unit) || (unit + 1..units).any(opens) {
                    return None;
                }
                split_span |= cell.row_span > 1;
                split_row |= cell.row_span == 1;
            }
        }
        let height = hwpunit_to_px(i32::try_from(declared).ok()?, self.dpi);
        (split_span
            && split_row
            && (measured.first()? - height).abs() <= hwpunit_to_px(1, self.dpi))
        .then(|| measured.to_vec())
    }

    /// 저장 줄의 겹침은 실제 유닛의 쪽 재시작에서만 허용한다. 각 프레임의
    /// 내용은 원본 행 선언 안에 들어가야 하며 단순한 로컬0은 경계가 아니다.
    fn stored_block_cell_frames_fit(
        &self,
        table: &Table,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
    ) -> bool {
        self.stored_block_cell_frames_fit_in_height(table, cell, styles, cell.height)
    }

    fn stored_block_cell_frames_fit_in_height(
        &self,
        table: &Table,
        cell: &crate::model::table::Cell,
        styles: &ResolvedStyleSet,
        height: u32,
    ) -> bool {
        let padding = cell.effective_padding(&table.padding);
        if padding.top < 0 || padding.bottom < 0 {
            return false;
        }
        let mut previous_end = None;
        let units = self.cell_units(cell, table, styles);
        if units.is_empty() {
            return false;
        }
        for unit in units.iter() {
            if unit.reflowed_line_slot || unit.vis_start >= unit.vis_end {
                return false;
            }
            let para = &cell.paragraphs[unit.para_idx];
            let Some(lines) = para.line_segs.get(unit.vis_start..unit.vis_end) else {
                return false;
            };
            for (index, line) in lines.iter().enumerate() {
                let top = i64::from(line.vertical_pos);
                if previous_end.is_some_and(|end| top < end)
                    && !(index == 0 && unit.page_frame_reset_before)
                {
                    return false;
                }
                let end = top + i64::from(line.line_height);
                if end + i64::from(padding.top) + i64::from(padding.bottom) > i64::from(height) {
                    return false;
                }
                previous_end = Some(end);
            }
        }
        true
    }

    /// 이어받은 병합 셀의 미소비 내용은 자기 행 범위에서 공간을 예약한다.
    /// 블록에 속하더라도 셀 바깥의 행 높이는 그 셀의 가시 상자가 될 수 없다.
    pub(crate) fn reserve_block_continuation_span_heights(
        &self,
        table: &Table,
        block: (usize, usize),
        rows: &mut [f64],
        start_cut: &[usize],
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) {
        let (first, end) = block;
        let mut cells = Self::row_block_cells(table, first, end);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        let mut spans: Vec<_> = cells
            .into_iter()
            .enumerate()
            .filter_map(|(index, cell)| {
                let start = usize::from(cell.row).checked_sub(first)?;
                let stop = (start + usize::from(cell.row_span)).min(rows.len());
                (cell.row_span > 1 && start < stop).then_some((stop, start, index, cell))
            })
            .collect();
        // 먼저 끝나는 셀에 배정한 공간은 뒤에서 끝나는 겹친 셀도 사용할 수 있다.
        spans.sort_by_key(|&(stop, start, index, _)| (stop, start, index));
        let spacing = crate::renderer::hwpunit_to_px(i32::from(table.cell_spacing), self.dpi);
        // 이 조각에서 처음 열리는 행: 그 행에서 시작하는 칸이 아직 한 유닛도 소비하지 않았다.
        let opened_rows: Vec<bool> = (0..rows.len())
            .map(|offset| {
                let mut ordered = Self::row_block_cells(table, first, end);
                ordered.sort_by_key(|cell| (cell.row, cell.col));
                let mut starting = ordered
                    .iter()
                    .enumerate()
                    .filter(|(_, cell)| usize::from(cell.row) == first + offset)
                    .peekable();
                starting.peek().is_some()
                    && starting.all(|(index, _)| start_cut.get(index).copied().unwrap_or(0) == 0)
            })
            .collect();
        for (stop, start, index, cell) in spans {
            let su = start_cut.get(index).copied().unwrap_or(0);
            let eu = end_cut.get(index).copied().unwrap_or(usize::MAX);
            let mut required = self.cell_cut_visible_height(cell, table, styles, su, eu);
            // 내용을 앞 조각에서 다 소비한 병합 칸도, 이 조각에서 처음 열리는 행까지 걸치면 그 행에
            // 조각 상자를 가진다. 내용이 없는 조각 상자는 위·아래 안여백이다(조달청 설계 평가지침
            // 대비표 17×3 표 37쪽: 행 14–15 병합 칸은 36쪽에서 끝났지만 한/글 2024 Print 는 행 15 에
            // 282HU(안여백 141+141) 띠를 그리고, 저장 높이도 행 15–16 칸 130187 − 행 16 칸 129905
            // = 282HU 다).
            if su > 0
                && su >= self.cell_units(cell, table, styles).len()
                && opened_rows[start..stop].iter().any(|&opened| opened)
            {
                let (_, _, top, bottom) =
                    self.resolve_stored_nested_cell_padding(cell, table, styles);
                required = required.max(top + bottom);
            }
            let occupied = rows[start..stop].iter().filter(|&&height| height > 0.0);
            let gaps = occupied.clone().count().saturating_sub(1);
            let available = occupied.sum::<f64>() + spacing * gaps as f64;
            if required - available > super::ROW_CUT_CAPACITY_FP_EPSILON_PX {
                let last = (start..stop)
                    .rfind(|&row| rows[row] > 0.0)
                    .unwrap_or(stop - 1);
                rows[last] += required - available;
            }
        }
    }

    /// 앞 쪽에서 닫은 행의 짧은 남은 높이를 버린 뒤, 그 행을 지나 이어지는 병합 칸의 저장
    /// 높이가 걸친 행의 합보다 크면 모자란 만큼을 병합이 끝나는 행에 돌려준다(문서 #557 301쪽:
    /// 93632HU 칸이 두 쪽에서 1200.04px 를 쓰고 남긴 48.4px 가 3065HU 행 4 의 높이다).
    pub(crate) fn restore_open_span_frames(
        &self,
        table: &Table,
        range: (usize, usize),
        rows: &mut [f64],
        closing: usize,
    ) {
        for cell in Self::row_block_cells(table, range.0, range.1) {
            let start = usize::from(cell.row) - range.0;
            let stop = start + usize::from(cell.row_span);
            if start > closing || stop <= closing + 1 {
                continue;
            }
            let Ok(height) = i32::try_from(cell.height) else {
                continue;
            };
            if let Some(covered) = rows.get_mut(start..stop) {
                let missing = hwpunit_to_px(height, self.dpi) - covered.iter().sum::<f64>();
                if let Some(last) = covered.last_mut().filter(|_| missing > 0.0) {
                    *last += missing;
                }
            }
        }
    }

    /// 닫는 행이 쪽 끝까지 더 받은 `taken` 만큼, 그 행을 지나 이어지는 병합 칸의 저장 높이가
    /// 모자라 끝 행에 얹어 둔 몫을 되돌린다. 끝 행 자신의 저장 높이와 그 행에서 끝나는 다른
    /// 병합 칸의 저장 높이는 줄이지 않는다(문서 #615 37→38쪽: 행 7–9 의 걸침 칸 8942HU =
    /// 2921 + 2697 + 3324 중 613HU 를 37쪽의 행 7 이 쓰고, 38쪽의 행 9 는 2711HU 다).
    pub(crate) fn release_open_span_surplus(
        &self,
        table: &Table,
        range: (usize, usize),
        rows: &mut [f64],
        closing: usize,
        mut taken: f64,
    ) {
        let cells = Self::row_block_cells(table, range.0, range.1);
        let span = |cell: &Cell| {
            let start = usize::from(cell.row).saturating_sub(range.0);
            (start, start + usize::from(cell.row_span))
        };
        let declared = |cell: &Cell| {
            i32::try_from(cell.height)
                .map_or(f64::INFINITY, |height| hwpunit_to_px(height, self.dpi))
        };
        for last in closing + 1..rows.len() {
            let crosses = cells.iter().any(|cell| {
                let (start, stop) = span(cell);
                start <= closing && stop == last + 1
            });
            if !crosses {
                continue;
            }
            // 이 행에서 끝나는 모든 칸(홑칸 포함)의 저장 높이를 지키고 남는 몫.
            let spare = cells
                .iter()
                .filter(|cell| span(cell).1 == last + 1)
                .map(|cell| rows[span(cell).0..=last].iter().sum::<f64>() - declared(cell))
                .fold(f64::INFINITY, f64::min);
            let owns_row = cells.iter().any(|cell| span(cell) == (last, last + 1));
            if owns_row && spare > 0.0 {
                let given = spare.min(taken);
                rows[last] -= given;
                taken -= given;
            }
        }
    }

    /// 내용을 다 그린 행의 남은 높이가 그 행의 첫 줄과 안쪽 위·아래 여백도 못 담는지 본다.
    pub(crate) fn stored_row_tail_is_shorter_than_line(
        &self,
        table: &Table,
        row: usize,
        left: f64,
    ) -> bool {
        table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
            .filter_map(|cell| {
                let line = cell.paragraphs.first()?.line_segs.first()?;
                let padding = cell.effective_vertical_padding_hu(&table.padding);
                i32::try_from(i64::from(line.line_height) + i64::from(padding)).ok()
            })
            .min()
            .is_some_and(|height| left < hwpunit_to_px(height, self.dpi))
    }

    /// 앞 조각이 실제 수용한 높이를 원본 행 순서로 차감한다. 남은 내용/안여백은
    /// 최소 높이보다 우선하며 걸침이 끝나는 행에 부족분을 예약한다.
    pub(crate) fn stored_block_remaining_rows(
        &self,
        table: &Table,
        range: (usize, usize),
        source_rows: &[f64],
        accepted: f64,
        start_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Vec<f64> {
        let (first, end) = range;
        let mut debit = accepted;
        let mut rows: Vec<_> = source_rows
            .iter()
            .enumerate()
            .map(|(offset, &source)| {
                let used = debit.min(source).max(0.0);
                debit -= used;
                (source - used).max(self.row_block_cut_row_content_height(
                    table,
                    first,
                    end,
                    first + offset,
                    start_cut,
                    &[],
                    styles,
                ))
            })
            .collect();
        let mut cells = Self::row_block_cells(table, first, end);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        for (index, cell) in cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| cell.row_span > 1)
        {
            let start = usize::from(cell.row) - first;
            let stop = (start + usize::from(cell.row_span)).min(rows.len());
            if start >= stop {
                continue;
            }
            let unit = start_cut.get(index).copied().unwrap_or(0);
            let need = self.cell_cut_visible_height(cell, table, styles, unit, usize::MAX);
            let have = rows[start..stop].iter().sum::<f64>();
            if need > have {
                rows[stop - 1] += need - have;
            }
        }
        rows
    }
}
