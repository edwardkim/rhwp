//! Original line frames can restart at zero beyond the opening object box.

use crate::model::paragraph::LineSeg;
use crate::model::shape::TextWrap;
use crate::model::table::{Cell, Table, TablePageBreak};

use super::{CellUnit, LayoutEngine, ResolvedStyleSet, RowCut};

/// 원본 셀 문단의 원점0 재시작을 저장 물리 경계로 인증한 근거.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SavedZeroOriginWitness {
    /// 행이 표의 선언 첫 개체 프레임(`common.height`) 경계를 가로지르거나, 같은 행의
    /// 다른 원본 사다리가 같은 경계를 확인한다 — 저장 쪽 나눔과 무관한 기하 근거.
    OpeningFrame,
    /// 첫 프레임 뒤 행의 재시작. 저장 당시의 쪽 나눔이 그 행 안에 있었다는 기록일 뿐이라,
    /// 지금의 흐름에서도 그 행이 쪽 끝에 걸릴 때만 물리 경계가 된다.
    LaterPage,
}

impl LayoutEngine {
    /// A completed sibling cannot certify another owner's unfinished cut.
    pub(crate) fn row_cut_ends_at_saved_zero_origin_frame(
        &self,
        table: &Table,
        row: usize,
        start_cut: &[usize],
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut cells: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
            .collect();
        cells.sort_by_key(|cell| cell.col);
        let mut unfinished = false;
        for (index, cell) in cells.into_iter().enumerate() {
            let units = self.cell_units(cell, table, styles);
            let start = start_cut.get(index).copied().unwrap_or(0);
            let end = end_cut.get(index).copied().unwrap_or(start);
            if end >= units.len() {
                continue;
            }
            if end <= start
                || !self.cut_starts_saved_zero_origin_text_frame(table, cell, &units, end)
            {
                return false;
            }
            unfinished = true;
        }
        unfinished
    }

    /// 행의 첫 조각이 저장된 공동 첫 되감김에서 끊기는가.
    ///
    /// 문단 앞 간격이 있는 칸은 새 조각의 첫 줄을 0이 아니라 그 간격(예: 50HU)에서
    /// 다시 시작하므로 원점0 판정으로는 경계가 보이지 않는다. 되감김 자체와 이웃 칸의
    /// 증언은 줄 단위 컷과 같은 [`Self::stored_row_first_restart_is_joint`]를 쓴다.
    /// 되감김 없이 이 조각에서 끝난 칸은 경계와 모순되지 않는다. 문단마다 원점을 다시
    /// 적은 입력과 가르도록, 되감긴 줄 다음 줄이 전진한 칸이 하나는 있어야 한다.
    pub(crate) fn row_cut_ends_at_joint_first_restart(
        &self,
        table: &Table,
        row: usize,
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut cells: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
            .collect();
        cells.sort_by_key(|cell| cell.col);
        let mut advances = false;
        for (index, cell) in cells.into_iter().enumerate() {
            let units = self.cell_units(cell, table, styles);
            let end = end_cut.get(index).copied().unwrap_or(0);
            if end >= units.len() {
                continue;
            }
            let (Some(closing), Some(next)) = (
                end.checked_sub(1).and_then(|last| units.get(last)),
                units.get(end),
            ) else {
                return false;
            };
            if !self.stored_row_first_restart_is_joint(cell, table, closing, next) {
                return false;
            }
            let mut lines = cell
                .paragraphs
                .iter()
                .skip(next.para_idx)
                .flat_map(|para| para.line_segs.iter())
                .skip(next.vis_start);
            advances |= lines
                .next()
                .zip(lines.next())
                .is_some_and(|(restart, after)| {
                    after.vertical_pos >= restart.vertical_pos.saturating_add(restart.line_height)
                });
        }
        advances
    }

    /// 제 저장 쪽 되감김을 넘긴 칸을 조각 안의 마지막 되감김에서 끝낸 컷을 준다. 끝나지 않은 칸이
    /// 둘 이상이고 모두 되감김을 가질 때만 같은 쪽 경계로 본다. 되감김이 없는 미완 칸이 섞이면 같은 쪽 경계라는
    /// 증거가 없으므로 주지 않는다.
    /// 글줄만 든 칸은 줄마다 남은 높이로 다시 재므로 되감김이 이번 쪽의 끝이라는 뜻이 아니다(한/글 2020:
    /// issue8539 2쪽은 세 칸의 되감김 뒤 한 줄을 더 담는다). 칸 안 표에서 끝나지 않은 칸이 있어야 한다.
    pub(crate) fn row_cut_at_shared_stored_page_frame(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<RowCut> {
        let order = self.indexed_row_cut_cell_order(table, row);
        if !(start.is_empty() || order.len() == start.len()) || order.len() != end.len() {
            return None;
        }
        let mut cut = end.to_vec();
        let (mut unfinished, mut retreated, mut closes_at_frame) = (0, false, false);
        let mut inside_nested_row = false;
        for (slot, index) in order.into_iter().enumerate() {
            let cell = table.cells.get(index)?;
            let units = self.cell_units(cell, table, styles);
            if end[slot] >= units.len() {
                continue;
            }
            unfinished += 1;
            inside_nested_row |= units[end[slot]].nested_row.is_some();
            // 칸 안 표의 행에서 시작한 쪽은 자식 줄의 되감김으로만 남는다.
            let opens = |unit: usize| {
                units[unit].page_frame_reset_before || units[unit].stored_frame_break_before
            };
            let first = start.get(slot).copied().unwrap_or(0) + 1;
            // 칸 안 표의 새 행은 첫 줄이 늘 0이라 되감김 표시만으로는 쪽 경계가 아니다. 바로 앞에 받은
            // 유닛이 앞 행 안에서 되감긴 줄이면 쪽은 그 줄에서 열렸다(문서 #348 50쪽의 '사항').
            let restarts_inside_row = |unit: usize| {
                unit >= first
                    && opens(unit)
                    && units[unit].nested_row.is_some()
                    && units[unit].nested_row != units[end[slot]].nested_row
                    && units[unit]
                        .nested_table_fragment
                        .as_ref()
                        .is_some_and(|cut| cut.start_cut.iter().any(|&line| line > 0))
            };
            if opens(end[slot]) {
                if end[slot] > 0 && restarts_inside_row(end[slot] - 1) {
                    cut[slot] = end[slot] - 1;
                    retreated = true;
                } else {
                    closes_at_frame = true;
                }
                continue;
            }
            // 칸 안 표의 한 칸에서 첫 줄 뒤의 줄이 다시 0에서 시작하면 되감김 폭이 0이라 쪽 되감김으로
            // 표시되지 않는다. 마지막에 받은 줄이 그런 줄이면 형제 칸의 되감김이 이를 확인한다
            // (문서 #348 50쪽: 오른쪽 칸 안 표 첫 행의 '심사' 와 '사항' 두 줄이 모두 vpos 0).
            let repeats_zero = |unit: usize| {
                unit + 1 == end[slot]
                    && units[unit].hard_break_before
                    && units[unit].nested_row.is_some()
            };
            cut[slot] = (first..end[slot])
                .rev()
                .find(|&unit| opens(unit) || repeats_zero(unit))?;
            closes_at_frame |= opens(cut[slot]);
            retreated = true;
        }
        (unfinished > 1 && retreated && closes_at_frame && inside_nested_row).then_some(cut)
    }

    /// 앞 컷이 저장된 쪽 되감김을 지나친 표에서, 되감김을 무시하면 `row` 의 내용이 모두 `rest` 에
    /// 들어가는가. 들어가면 행 끝 컷과 안 여백을 담은 높이를 돌려준다.
    pub(crate) fn row_cut_past_abandoned_page_frames(
        &self,
        table: &Table,
        (cursor_row, start_cut): (usize, &[usize]),
        row: usize,
        rest: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<(RowCut, f64)> {
        let order = self.indexed_row_cut_cell_order(table, cursor_row);
        if order.len() != start_cut.len() {
            return None;
        }
        let mut abandoned = false;
        for (slot, index) in order.into_iter().enumerate() {
            let units = self.cell_units(table.cells.get(index)?, table, styles);
            let start = start_cut[slot];
            let opens = |unit: usize| {
                units[unit].hard_break_before
                    || units[unit].page_frame_reset_before
                    || units[unit].stored_frame_break_before
            };
            if start > 0 && start < units.len() && opens(start) {
                return None;
            }
            abandoned |= (1..start.min(units.len())).any(opens);
        }
        abandoned
            .then(|| self.row_cut_ignoring_page_frames(table, row, rest, styles))
            .flatten()
    }

    /// 저장된 쪽 되감김을 무시하고 `row` 의 내용을 모두 담는 컷과 안 여백을 담은 높이.
    /// 내용이 `rest` 를 넘거나 안쪽 표가 있으면 돌려주지 않는다.
    pub(crate) fn row_cut_ignoring_page_frames(
        &self,
        table: &Table,
        row: usize,
        rest: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<(RowCut, f64)> {
        let mut cut = Vec::new();
        for index in self.indexed_row_cut_cell_order(table, row) {
            let units = self.cell_units(table.cells.get(index)?, table, styles);
            if units.iter().any(|unit| unit.nested_row.is_some()) {
                return None;
            }
            cut.push(units.len());
        }
        let height = self.row_cut_content_height(table, row, &[], &cut, styles);
        (height <= rest).then_some((cut, height))
    }

    /// `to` 가 `from` 보다 앞당긴 칸마다 저장된 쪽 되감김 앞에서 끝나는가.
    pub(crate) fn row_cut_retreats_to_stored_page_frames(
        &self,
        table: &Table,
        row: usize,
        from: &[usize],
        to: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut retreated = false;
        self.indexed_row_cut_cell_order(table, row)
            .into_iter()
            .zip(from.iter().zip(to))
            .filter(|(_, (from, to))| to < from)
            .all(|(index, (_, &to))| {
                retreated = true;
                table.cells.get(index).is_some_and(|cell| {
                    self.cell_units(cell, table, styles)
                        .get(to)
                        .is_some_and(|unit| {
                            unit.page_frame_reset_before || unit.stored_frame_break_before
                        })
                })
            })
            && retreated
    }

    pub(crate) fn row_cut_ends_at_shared_zero_origin_frame(
        &self,
        table: &Table,
        row: usize,
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut cells: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| cell.row as usize == row && cell.row_span == 1)
            .collect();
        cells.sort_by_key(|cell| cell.col);
        if cells.len() != end_cut.len() {
            return false;
        }
        let mut boundary_owner = false;
        for (cell, &end) in cells.iter().zip(end_cut) {
            let units = self.cell_units(cell, table, styles);
            if end >= units.len() {
                // A completed sibling has no next-frame owner to restart.
                continue;
            }
            if end != 1
                || !self.cut_starts_saved_zero_origin_text_frame(table, cell, &units, end)
                || !self.row_shared_zero_origin_frame_peer(table, cell)
            {
                return false;
            }
            boundary_owner = true;
        }
        boundary_owner
    }

    pub(super) fn row_shared_zero_origin_frame_peer(&self, table: &Table, cell: &Cell) -> bool {
        table.cells.iter().any(|peer| {
            if peer.row != cell.row
                || peer.col == cell.col
                || peer.row_span <= 1
                || peer.dirty_flag
                || peer.paragraphs.iter().any(|para| {
                    para.stored_text_partition_is_dirty()
                        || para.cell_format_vpos_dirty
                        || !para.controls.is_empty()
                })
            {
                return false;
            }
            let mut lines = peer.paragraphs.iter().flat_map(|para| &para.line_segs);
            let (Some(first), Some(second), Some(after)) =
                (lines.next(), lines.next(), lines.next())
            else {
                return false;
            };
            [first, second, after].iter().all(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && line.line_height > 0
                    && line.line_spacing >= 0
            }) && first.vertical_pos == 0
                && second.vertical_pos == 0
                && i64::from(after.vertical_pos)
                    == i64::from(second.line_height) + i64::from(second.line_spacing)
        })
    }

    /// 행의 단일 행 칸에 원본 원점0 재시작이 있으면 그 인증 종류(첫 개체 프레임이 우선).
    pub(crate) fn row_saved_zero_origin_text_frame(
        &self,
        table: &Table,
        row: usize,
    ) -> Option<SavedZeroOriginWitness> {
        let mut found = None;
        for cell in self
            .cells_starting_on_row(table, row)
            .filter(|cell| cell.row_span == 1)
        {
            for para in &cell.paragraphs {
                for lines in para.line_segs.windows(2) {
                    match self.stored_zero_origin_text_frame_break_witness(
                        table, cell, &lines[0], &lines[1],
                    ) {
                        Some(SavedZeroOriginWitness::OpeningFrame) => {
                            return Some(SavedZeroOriginWitness::OpeningFrame)
                        }
                        Some(SavedZeroOriginWitness::LaterPage) => {
                            found = Some(SavedZeroOriginWitness::LaterPage)
                        }
                        None => {}
                    }
                }
            }
        }
        found
    }

    pub(super) fn stored_zero_origin_text_frame_break(
        &self,
        table: &Table,
        cell: &Cell,
        previous: &LineSeg,
        next: &LineSeg,
    ) -> bool {
        self.stored_zero_origin_text_frame_break_witness(table, cell, previous, next)
            .is_some()
    }

    /// 원점0 재시작이 무엇으로 인증됐는가 — [`SavedZeroOriginWitness`].
    pub(super) fn stored_zero_origin_text_frame_break_witness(
        &self,
        table: &Table,
        cell: &Cell,
        previous: &LineSeg,
        next: &LineSeg,
    ) -> Option<SavedZeroOriginWitness> {
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
            || self
                .render_normalization
                .borrow()
                .nested_table_has_reflowed_host(table)
            || table.common.treat_as_char
            || table.common.text_wrap != TextWrap::TopAndBottom
            || table.layout_page_break() != TablePageBreak::RowBreak
            || cell.row_span != 1
            || cell.dirty_flag
            || table.common.height == 0
            || table.common.height > i32::MAX as u32
            || (previous.tag | next.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || previous.vertical_pos != 0
            || next.vertical_pos != 0
            || previous.line_height <= 0
            || next.line_height <= 0
            || previous.line_spacing < 0
            || previous.text_start >= next.text_start
            || previous.column_start != next.column_start
            || previous.segment_width <= 0
            || previous.segment_width != next.segment_width
        {
            return None;
        }
        // A paragraph change can reset a writer-local cursor. Require adjacent
        // source lines in this paragraph, then a physical frame or an independent
        // spanning owner whose next source ladder confirms the same row boundary.
        if !cell.paragraphs.iter().any(|para| {
            !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && crate::renderer::cell_paragraph_has_only_text_metadata(para)
                && !para.text.trim().is_empty()
                && para.line_segs.windows(2).enumerate().any(|(index, lines)| {
                    if !std::ptr::eq(&lines[0], previous) || !std::ptr::eq(&lines[1], next) {
                        return false;
                    }
                    // A terminal line needs no later position. When a
                    // following source line exists, its advance must agree
                    // with this restart; a later valid pair cannot certify
                    // the current cut or a manually broken source ladder.
                    let paragraph_index = cell
                        .paragraphs
                        .iter()
                        .position(|candidate| std::ptr::eq(candidate, para))
                        .expect("source paragraph belongs to cell");
                    let after = para.line_segs.get(index + 2).or_else(|| {
                        cell.paragraphs
                            .get(paragraph_index + 1)
                            .and_then(|following| following.line_segs.first())
                    });
                    after.is_none_or(|line| {
                        i64::from(line.vertical_pos)
                            == i64::from(next.line_height) + i64::from(next.line_spacing)
                    })
                })
        }) {
            return None;
        }
        if profile.session_edited() && !self.original_rowbreak_source(table) {
            return None;
        }
        if self.row_shared_zero_origin_frame_peer(table, cell) {
            return Some(SavedZeroOriginWitness::OpeningFrame);
        }
        // The original opening-frame witness owns positive trailing spacing.
        // A zero-spacing pair alone does not identify a physical page boundary.
        if previous.line_spacing == 0 {
            return None;
        }
        // 원시 행 높이는 최소 선언값이다. 앞 행이 저장 글줄에 따라 성장했다면
        // 같은 물리 행 계획의 원점으로 첫 개체 프레임과의 교차를 판정한다.
        // 유닛을 재귀 조회하지 않아 줄 생산자와 컷 소비자가 같은 계획을 읽는다.
        // 측정 행 원점과 원본 글줄 원점을 직접 비교하는 보완은 위쪽 정렬에서만
        // 성립한다. 가운데·아래 정렬의 지역 원점0은 행 위쪽의 물리 쪽 경계가 아니며,
        // 아래의 독립 원시 프레임·동료 소유 근거를 통해서만 인증한다.
        let measured_opening = cell.vertical_align == crate::model::table::VerticalAlign::Top
            && !self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
            && self
                .stored_frame_row_plans
                .borrow()
                .get(&(table as *const Table as usize))
                .is_some_and(|rows| {
                    let row = usize::from(cell.row);
                    let (Some(prefix), Some(&height)) = (rows.get(..row), rows.get(row)) else {
                        return false;
                    };
                    let start = prefix.iter().sum::<f64>()
                        + crate::renderer::hwpunit_to_px(table.cell_spacing as i32, self.dpi)
                            * row as f64;
                    let frame =
                        crate::renderer::hwpunit_to_px(table.common.height as i32, self.dpi);
                    start < frame && frame < start + height
                });
        if measured_opening {
            return Some(SavedZeroOriginWitness::OpeningFrame);
        }
        let rows = table.get_raw_row_heights();
        let row = usize::from(cell.row);
        let prefix = rows.get(..row)?;
        let &height = rows.get(row)?;
        if prefix.iter().any(|&height| height > i32::MAX as u32)
            || height == 0
            || height > i32::MAX as u32
        {
            return None;
        }
        let start = prefix.iter().map(|&height| i64::from(height)).sum::<i64>()
            + i64::from(table.cell_spacing) * row as i64;
        let frame = i64::from(table.common.height);
        // The first object box cannot bound every later page of a table.
        // An original in-paragraph return to zero in the same text column
        // still owns a line-frame boundary after that opening box. The raw
        // row boxes must independently prove that the object is a fragment;
        // paragraph-local origins and a complete object box do not suffice.
        // A merged-only row can have no single-row declaration. Zero then
        // contributes only a lower bound: it cannot authenticate an exact
        // opening cut, but cannot erase the known preceding physical space.
        if prefix.iter().all(|&height| height > 0)
            && start < frame
            && frame < start + i64::from(height)
        {
            Some(SavedZeroOriginWitness::OpeningFrame)
        } else if start >= frame && self.stored_row_boxes_exceed_first_frame(table) {
            Some(SavedZeroOriginWitness::LaterPage)
        } else {
            None
        }
    }

    pub(super) fn cut_starts_saved_zero_origin_text_frame(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        next: usize,
    ) -> bool {
        let Some(previous) = next.checked_sub(1).and_then(|index| units.get(index)) else {
            return false;
        };
        let Some(following) = units.get(next) else {
            return false;
        };
        if previous.para_idx != following.para_idx || previous.vis_end != following.vis_start {
            return false;
        }
        cell.paragraphs.get(previous.para_idx).is_some_and(|para| {
            para.line_segs
                .get(previous.vis_end.saturating_sub(1))
                .zip(para.line_segs.get(following.vis_start))
                .is_some_and(|(before, after)| {
                    self.stored_zero_origin_text_frame_break(table, cell, before, after)
                })
        })
    }
}
