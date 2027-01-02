//! The opening table frame and a later source cell use different vertical origins.

use crate::model::table::{Cell, Table};
use crate::renderer::hwpunit_to_px;

use super::{CellUnit, LayoutEngine, ResolvedStyleSet};
use crate::model::{control::Control, paragraph::LineSeg};

impl LayoutEngine {
    /// 원본 문단 안의 저장 재시작은 선언 높이가 있는 중첩 행도 분할한다.
    /// 문단마다 시작하는 로컬 좌표와 편집 후 만든 줄 정보는 이 근거가 아니다.
    pub(super) fn stored_nested_row_has_in_paragraph_cut(
        &self,
        table: &Table,
        cells: &[&Cell],
        units: &[std::sync::Arc<Vec<CellUnit>>],
    ) -> bool {
        let profile = self.profile.get();
        if profile.session_edited()
            || !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
        {
            return false;
        }
        cells.iter().zip(units).any(|(cell, units)| {
            !self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
                && units.iter().any(|unit| {
                    self.stored_in_paragraph_unit_is_original_restart(table, cell, unit)
                })
        })
    }

    /// 행 분해와 상위 투영은 동일한 원본 줄의 재시작을 판별한다.
    pub(super) fn stored_in_paragraph_unit_is_original_restart(
        &self,
        table: &Table,
        cell: &Cell,
        unit: &CellUnit,
    ) -> bool {
        if cell.dirty_flag
            || !unit.page_frame_reset_before
            || unit.vis_start == 0
            || unit.vis_end <= unit.vis_start
        {
            return false;
        }
        let Some(paragraph) = cell.paragraphs.get(unit.para_idx) else {
            return false;
        };
        if paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
            || !crate::renderer::cell_paragraph_has_only_text_metadata(paragraph)
        {
            return false;
        }
        let Some(previous) = paragraph.line_segs.get(unit.vis_start - 1) else {
            return false;
        };
        let Some(current) = paragraph.line_segs.get(unit.vis_start) else {
            return false;
        };
        let synthetic = crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        previous.tag & synthetic == 0
            && current.tag & synthetic == 0
            && (previous.vertical_pos > 0
                || (previous.vertical_pos == 0
                    && unit.stored_frame_break_before
                    && matches!(
                        self.stored_zero_origin_text_frame_break_witness(
                            table, cell, previous, current,
                        ),
                        Some(super::stored_zero_origin::SavedZeroOriginWitness::OpeningFrame)
                    )))
            && current.vertical_pos == 0
            && previous.line_height > 0
            && current.line_height > 0
            && current.text_start > previous.text_start
    }

    /// 단일 셀의 원본 쪽을 온전히 소유할 때는 저장 마지막 줄의 끝까지 점유한다.
    /// 문단 안의 쪽 재시작으로 컷을 인증하고 빈 마지막 줄 상자도 포함한다.
    pub(super) fn stored_single_cell_restart_content_height(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if table.row_count != 1
            || table.col_count != 1
            || table.cells.len() != 1
            || matches!(cell.vertical_align, crate::model::table::VerticalAlign::Top)
        {
            return None;
        }
        let selected = units.get(start..end)?;
        let (first, rest) = selected.split_first()?;
        let is_restart =
            |unit: &CellUnit| self.stored_in_paragraph_unit_is_original_restart(table, cell, unit);
        let starts_at_restart = is_restart(first);
        let ends_at_restart = units.get(end).is_some_and(is_restart);
        if (start == 0 || starts_at_restart)
            && !rest.iter().any(|unit| unit.page_frame_reset_before)
        {
            if let Some(line) = units
                .get(end)
                .filter(|child| child.stored_frame_break_before)
                .and_then(|_| self.stored_nested_host_closing_line(cell, units, start, end, styles))
            {
                return Some(hwpunit_to_px(
                    line.vertical_pos.checked_add(line.line_height)?,
                    self.dpi,
                ));
            }
        }
        if (!starts_at_restart && !ends_at_restart)
            || (start != 0 && !starts_at_restart)
            || (end != units.len() && !ends_at_restart)
            || rest.iter().any(|unit| unit.page_frame_reset_before)
            || !self.stored_plain_text_cell_frame(table, cell)
        {
            return None;
        }
        let mut ink_end = 0;
        for unit in selected {
            let para = cell.paragraphs.get(unit.para_idx)?;
            let empty_line = unit.empty_spacer
                && unit.vis_start == 0
                && unit.vis_end == 0
                && para.text.trim().is_empty()
                && para.line_segs.len() == 1;
            if unit.reflowed_line_slot || (!empty_line && unit.vis_end != unit.vis_start + 1) {
                return None;
            }
            let line = para.line_segs.get(unit.vis_start)?;
            if line.vertical_pos < ink_end {
                return None;
            }
            ink_end = line.vertical_pos.checked_add(line.line_height)?;
        }
        Some(hwpunit_to_px(ink_end, self.dpi))
    }

    /// 자식 표가 같은 문단의 원본 새 쪽 줄을 소유하면 앞쪽은 제목 줄 상자에서 닫힌다.
    /// 제목 앞 빈 문단까지 같은 축의 저장 줄로 이어져야 그 끝을 예약과 정렬에 사용한다.
    fn stored_nested_host_closing_line<'a>(
        &self,
        cell: &'a Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<&'a LineSeg> {
        let profile = self.profile.get();
        if cell.dirty_flag
            || profile.session_edited()
            || !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
        {
            return None;
        }
        let first = units.get(start)?;
        let title = units.get(end.checked_sub(1)?)?;
        let child = units.get(end)?;
        let host = cell.paragraphs.get(title.para_idx)?;
        let [Control::Table(_)] = host.controls.as_slice() else {
            return None;
        };
        if !child.page_frame_reset_before
            || title.para_idx != child.para_idx
            || title.vis_end != child.vis_start
            || first.reflowed_line_slot
            || title.reflowed_line_slot
            || child.reflowed_line_slot
            || crate::renderer::composer::control_slot_line_index(host, 0) != Some(child.vis_start)
        {
            return None;
        }
        crate::renderer::float_placement::stored_empty_successor_geometry(
            &cell.paragraphs,
            title.para_idx.checked_sub(1)?,
            styles,
            self.dpi,
        )?;
        let opening = cell
            .paragraphs
            .get(first.para_idx)?
            .line_segs
            .get(first.vis_start)?;
        let closing = host.line_segs.get(title.vis_end.checked_sub(1)?)?;
        let restart = host.line_segs.get(child.vis_start)?;
        if opening.vertical_pos != 0
            || restart.vertical_pos != 0
            || closing.vertical_pos <= 0
            || closing.line_height <= 0
            || [opening, closing, restart]
                .iter()
                .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        {
            return None;
        }
        Some(closing)
    }

    /// 이미 분할한 원생 HWPX의 첫 조각에서, 마지막 제목의 뒤 간격까지
    /// 점유량에 들어 있으면 제목 줄 상자까지만 가운데 정렬한다. 원본 쪽
    /// 나눔을 새로 인증하지 않으므로 예약 높이와 다음 조각은 바뀌지 않는다.
    pub(in crate::renderer::layout) fn stored_nested_title_alignment(
        &self,
        table: &Table,
        cell: &Cell,
        styles: &ResolvedStyleSet,
        end: usize,
        content_height: f64,
    ) -> Option<(usize, f64)> {
        let profile = self.profile.get();
        if !profile.hwpx_container()
            || !profile.hwpx_stored_layout()
            || table.row_count != 1
            || table.col_count != 1
            || table.cells.len() != 1
            || table.common.treat_as_char
            || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
            || self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
        {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        let child = units.get(end)?;
        let title = units.get(end.checked_sub(1)?)?;
        let host = cell.paragraphs.get(title.para_idx)?;
        if !child.hard_break_before
            || child.stored_frame_break_before
            || title.vis_start != 0
            || units
                .get(1..end)?
                .iter()
                .any(|u| u.page_frame_reset_before || u.reflowed_line_slot)
            || !matches!(host.controls.as_slice(), [Control::Table(t)] if t.common.treat_as_char)
        {
            return None;
        }
        let line = self.stored_nested_host_closing_line(cell, &units, 0, end, styles)?;
        let bottom = line.vertical_pos.checked_add(line.line_height)?;
        (line.line_spacing > 0
            && bottom.checked_add(line.line_spacing)?
                == crate::renderer::px_to_hwpunit(content_height, self.dpi))
        .then(|| (title.para_idx, hwpunit_to_px(bottom, self.dpi)))
    }

    /// Normalize the original opening box into the ordinary source row. This
    /// only supplies the existing saved-cut tail calculation; accepted physical
    /// rows and the table's occupied extent remain in their original ledger.
    pub(super) fn stored_first_cell_frame_height(&self, table: &Table, cell: &Cell) -> Option<f64> {
        (cell.row_span == 1)
            .then(|| self.source_first_cell_frame_height(table, cell))
            .flatten()
    }

    /// 저장된 첫 조각 상자가 되감기 전 글보다 커서, 저장할 때 남아 있던 자리를 끝까지 채운 상자인가.
    ///
    /// 글 끝에서 닫힌 상자는 그 자리에 얼마가 남아 있었는지 말하지 않는다. 그때는 저장 재시작이
    /// 쪽의 경계다(한/글 2020: 항공교통관제사 보고서 122쪽 2×2 표 — 상자 10162HU = 다섯 줄 9880 +
    /// 안 여백 282HU, 아래에 한 줄이 더 들지만 여섯째 줄부터 123쪽으로 간다).
    pub(super) fn stored_opening_frame_was_filled(&self, table: &Table, cell: &Cell) -> bool {
        let Some(frame) = self.stored_first_cell_frame_height(table, cell) else {
            return false;
        };
        table
            .cells
            .iter()
            .filter(|sibling| sibling.row == cell.row && sibling.row_span == 1)
            .filter_map(|sibling| {
                let mut lines = sibling
                    .paragraphs
                    .iter()
                    .flat_map(|p| &p.line_segs)
                    .peekable();
                let mut bottom = 0;
                while let Some(line) = lines.next() {
                    bottom = bottom.max(line.vertical_pos.saturating_add(line.line_height));
                    if lines
                        .peek()
                        .is_some_and(|next| next.vertical_pos < line.vertical_pos)
                    {
                        let padding = sibling.effective_vertical_padding_hu(&table.padding);
                        return Some(hwpunit_to_px(bottom.saturating_add(padding), self.dpi));
                    }
                }
                None
            })
            .all(|content| frame > content + hwpunit_to_px(2, self.dpi))
    }

    /// 표 예산이 저장된 첫 조각 상자를 지금 쪽의 경계로 받았는지 적는다.
    pub(crate) fn record_superseded_opening_frame(&self, table: &Table, superseded: bool) {
        let key = table as *const Table as usize;
        let mut frames = self.superseded_opening_frames.borrow_mut();
        let changed = if superseded {
            frames.insert(key)
        } else {
            frames.remove(&key)
        };
        drop(frames);
        // 빈 첫 조각을 나눈 칸 유닛은 이 판정에 따라 달라지므로 다시 만들게 한다.
        if changed {
            let mut units = self.cell_units_cache.borrow_mut();
            for cell in &table.cells {
                units.remove(&(cell as *const Cell as usize));
            }
        }
    }

    pub(crate) fn opening_frame_is_superseded(&self, table: &Table) -> bool {
        self.superseded_opening_frames
            .borrow()
            .contains(&(table as *const Table as usize))
    }

    fn source_first_cell_frame_height(&self, table: &Table, cell: &Cell) -> Option<f64> {
        // 첫 행의 원점도 0으로 정규화한다. 원본 줄과 같은 물리 상자를
        // 인증하는 조건은 아래에서 뒤 행과 동일하게 적용한다.
        if !self.stored_plain_text_cell_frame(table, cell)
            || self
                .render_normalization
                .borrow()
                .nested_table_has_reflowed_host(table)
            || table.common.height == 0
            || table.common.height > i32::MAX as u32
            || self.opening_frame_is_superseded(table)
        {
            return None;
        }
        let rows = self.indexed_raw_row_heights(table);
        let row = usize::from(cell.row);
        let prefix = rows.get(..row)?;
        let span_end = row.checked_add(usize::from(cell.row_span))?;
        let source_span = rows.get(row..span_end)?;
        if prefix
            .iter()
            .chain(source_span)
            .any(|&height| height == 0 || height > i32::MAX as u32)
        {
            return None;
        }
        let (origin, current) = self
            .stored_frame_row_plans
            .borrow()
            .get(&(table as *const Table as usize))
            .and_then(|rows| {
                Some((
                    rows.get(..row)?.iter().sum::<f64>(),
                    rows.get(row..span_end)?.iter().sum::<f64>(),
                ))
            })
            .unwrap_or_else(|| {
                (
                    prefix
                        .iter()
                        .map(|&height| hwpunit_to_px(height as i32, self.dpi))
                        .sum(),
                    source_span
                        .iter()
                        .map(|&height| hwpunit_to_px(height as i32, self.dpi))
                        .sum(),
                )
            });
        let origin = origin + hwpunit_to_px(table.cell_spacing as i32, self.dpi) * row as f64;
        let current = current
            + hwpunit_to_px(table.cell_spacing as i32, self.dpi)
                * usize::from(cell.row_span).saturating_sub(1) as f64;
        let end = hwpunit_to_px(table.common.height as i32, self.dpi);
        if std::env::var_os("RHWP_DIAG_SCAN").is_some() {
            eprintln!(
                "DIAG_SCAN STORED_CELL_FRAME table={:p} row={} span={} origin={:.6} current={:.6} end={:.6} cached={}",
                table,
                row,
                cell.row_span,
                origin,
                current,
                end,
                self.stored_frame_row_plans
                    .borrow()
                    .contains_key(&(table as *const Table as usize)),
            );
        }
        // A completed opening row or a later frame cannot authenticate this
        // partial source row. Unknown zero-height rows are not a physical origin.
        if !origin.is_finite() || !current.is_finite() || end <= origin || end >= origin + current {
            return None;
        }
        Some(end - origin)
    }

    pub(super) fn first_source_frame_owner(
        &self,
        table: &Table,
        cell: &Cell,
        styles: &ResolvedStyleSet,
    ) -> Option<(usize, f64)> {
        let opening = self.source_first_cell_frame_height(table, cell)?;
        let units = self.cell_units(cell, table, styles);
        // 저장 상자는 실제 컷과 같은 유효 안여백으로 인증한다. 선언 셀 높이로
        // 축소된 여백 대신 원본 여백을 더하면 현재 배치에 없는 물리 띠가 생긴다.
        let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
        let padding = top + bottom;
        let epsilon = hwpunit_to_px(2, self.dpi);
        let source_padding = cell.effective_padding(&table.padding);
        let source_padding = hwpunit_to_px(
            i32::from(source_padding.top) + i32::from(source_padding.bottom),
            self.dpi,
        );
        // 원본 Common 상자의 좌표는 저장 안여백을 포함한다. 실제 컷에서 그
        // 여백을 축소했다면 원본 상자를 같은 좌표의 물리 프레임으로 재사용할 수 없다.
        if (source_padding - padding).abs() > epsilon {
            return None;
        }
        let mut previous: Option<&crate::model::paragraph::LineSeg> = None;
        let mut advance = 0.0;
        for (index, unit) in units.iter().enumerate() {
            let paragraph = cell.paragraphs.get(unit.para_idx)?;
            // 글자가 없는 물리 전진 유닛은 가시 줄 범위가 비어 있어도 실제 저장
            // 줄 하나를 대표할 수 있다. 아래의 원본 원점·높이·간격 대조를 그대로
            // 통과해야 하며, 높이 없는 보조 꼬리를 근거 없이 인증하지 않는다.
            let source_only_empty_line = unit.empty_spacer
                && unit.vis_start == 0
                && unit.vis_end == 0
                && paragraph.text.trim().is_empty()
                && paragraph.line_segs.len() == 1;
            if unit.vis_end != unit.vis_start + 1 && !source_only_empty_line {
                return None;
            }
            let line = paragraph.line_segs.get(unit.vis_start)?;
            if let Some(before) = previous {
                if line.vertical_pos == 0
                    && (before.vertical_pos > 0
                        || (unit.stored_frame_break_before
                            && units[index - 1].para_idx == unit.para_idx
                            && matches!(
                                self.stored_zero_origin_text_frame_break_witness(
                                    table, cell, before, line,
                                ),
                                Some(
                                    super::stored_zero_origin::SavedZeroOriginWitness::OpeningFrame
                                )
                            )))
                {
                    let ink = hwpunit_to_px(
                        before.vertical_pos.checked_add(before.line_height)?,
                        self.dpi,
                    ) + padding;
                    // A stored empty line owns the same line box and following
                    // advance as text. The opening box ends in that final gap.
                    // A span can cross complete rows before the first partial
                    // row. Its source restart still owns the same Common frame
                    // when an independent ordinary cell closes that frame.
                    let independently_closed_span = cell.row_span > 1
                        && unit.stored_frame_break_before
                        && unit.page_frame_reset_before
                        && opening <= hwpunit_to_px(cell.height as i32, self.dpi)
                        && table.cells.iter().any(|peer| {
                            peer.row_span == 1
                                && peer.row >= cell.row
                                && usize::from(peer.row)
                                    < usize::from(cell.row) + usize::from(cell.row_span)
                                && peer.col != cell.col
                                && self.first_source_frame_owner(table, peer, styles).is_some()
                        });
                    // 같은 여백 좌표에서 인증한 Common 상자는 내용 전진 뒤의 빈
                    // 물리 공간도 소유할 수 있다. 같은 문단의 실제 쪽 프레임 재시작을
                    // 요구하며, 그 공간을 줄 전진의 상한으로 다시 잘라내지 않는다.
                    let ordinary_source_restart = cell.row_span == 1
                        && unit.page_frame_reset_before
                        && units[index - 1].para_idx == unit.para_idx;
                    // [#8481] 문단 경계의 쪽 프레임 재시작도 같은 Common 상자를 증언한다 — 상자가
                    // 앞 줄들의 전진을 넘겨도 다음 줄의 글자 상자가 들어가지 못하는 크기면, 저장
                    // 되감김은 그 상자에 실린 마지막 줄 뒤에서 일어난 것이다(1613000-202500122
                    // 137·138쪽 3×1 표 행 0: Common 17593HU, 9줄 전진 17010 + 안여백 282 = 17292,
                    // 다음 줄 1050 을 더하면 18342 > 17593; 한/글 잔여 = 칸 선언 29138 − 17593).
                    let paragraph_boundary_restart = cell.row_span == 1
                        && unit.page_frame_reset_before
                        && units[index - 1].para_idx != unit.para_idx
                        && line.line_height > 0
                        && opening + epsilon
                            < advance + padding + hwpunit_to_px(line.line_height, self.dpi);
                    let accepted = opening + epsilon >= ink
                        && (opening <= advance + padding + epsilon
                            || independently_closed_span
                            || ordinary_source_restart
                            || paragraph_boundary_restart);
                    return accepted.then_some((index, opening));
                }
                if i64::from(line.vertical_pos)
                    != i64::from(before.vertical_pos)
                        + i64::from(before.line_height)
                        + i64::from(before.line_spacing)
                {
                    return None;
                }
            } else {
                // A real paragraph's leading spacing is part of its first
                // line origin. Authenticate it against the independent style
                // instead of treating every positive origin as stale alignment.
                let before = styles
                    .para_styles
                    .get(cell.paragraphs.get(unit.para_idx)?.para_shape_id as usize)?
                    .spacing_before;
                let origin = hwpunit_to_px(line.vertical_pos, self.dpi);
                if origin < 0.0 || (origin != 0.0 && (origin - before).abs() > epsilon) {
                    return None;
                }
            }
            let source_advance =
                hwpunit_to_px(line.line_height.checked_add(line.line_spacing)?, self.dpi)
                    + if previous.is_none() {
                        hwpunit_to_px(line.vertical_pos, self.dpi)
                    } else {
                        0.0
                    };
            if (unit.height - source_advance).abs() > epsilon {
                return None;
            }
            advance += unit.height;
            previous = Some(line);
        }
        None
    }

    /// A partial opening row has one physical height even when a sibling has
    /// finished. Every unfinished owner must restart at this same source cut.
    pub(crate) fn row_cut_first_source_frame_height(
        &self,
        table: &Table,
        row: usize,
        start_cut: &[usize],
        end_cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if !start_cut.is_empty() || end_cut.is_empty() {
            return None;
        }
        let cells = self.indexed_row_cut_cell_order(table, row);
        if cells.len() != end_cut.len() {
            return None;
        }
        let epsilon = hwpunit_to_px(2, self.dpi);
        let mut frame: Option<f64> = None;
        let mut completed_height = 0.0f64;
        for (&index, &end) in cells.iter().zip(end_cut) {
            let cell = &table.cells[index];
            if !self.stored_plain_text_cell_frame(table, cell) {
                return None;
            }
            let units = self.cell_units(cell, table, styles);
            if units.is_empty() || end == 0 || end > units.len() {
                return None;
            }
            if end < units.len() {
                let (owner, opening) = self.first_source_frame_owner(table, cell, styles)?;
                if owner != end || frame.is_some_and(|height| (height - opening).abs() > epsilon) {
                    return None;
                }
                frame = Some(opening);
            } else {
                let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
                let height = units.iter().map(|unit| unit.height).sum::<f64>() + top + bottom;
                completed_height = completed_height.max(height);
            }
        }
        frame.filter(|height| completed_height <= *height)
    }

    /// 온전한 행의 내용이 개체가 저장한 첫 조각 끝에서 완결되는가.
    /// 선언 행의 빈 꼬리는 이 첫 상자에 포함되지 않는다. 실제 잔여와
    /// 저장 상자가 같은 경계를 가리킬 때만 정렬한 내용까지 확인한다.
    pub(crate) fn completed_row_closes_opening_source_frame(
        &self,
        table: &Table,
        row: usize,
        end_cut: &[usize],
        natural_height: f64,
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let order = self.indexed_row_cut_cell_order(table, row);
        if order.is_empty() || order.len() != end_cut.len() || !available.is_finite() {
            return None;
        }
        let epsilon = hwpunit_to_px(2, self.dpi);
        let mut frame: Option<f64> = None;
        for (&index, &end) in order.iter().zip(end_cut) {
            let cell = &table.cells[index];
            let units = self.cell_units(cell, table, styles);
            if units.is_empty() || end != units.len() {
                return None;
            }
            let height = self.source_first_cell_frame_height(table, cell)?;
            if (height - available).abs() > epsilon
                || frame.is_some_and(|before| (height - before).abs() > epsilon)
            {
                return None;
            }
            frame = Some(height);
        }
        let height = frame?;
        // 내용 완료가 위 정렬 행의 물리 빈 밴드까지 소진한 것은 아니다.
        // 기존 닫힘 계약이 정렬·패딩·후행 전진을 구분한 점유 끝을 함께 쓴다.
        let required =
            self.stored_closing_row_occupancy(table, row, natural_height, height, styles)?;
        (required <= height).then_some(height)
    }

    /// 표 외곽의 첫 저장 상자는 완결 행이나 원본 재시작 컷의 빈 띠도 소유한다.
    /// 두 경계 모두 수용된 상자에서 보이는 칸 내용을 정렬한다.
    pub(crate) fn stored_overlay_opening_closing_row(
        &self,
        table: &Table,
        row: usize,
        end_cut: &[usize],
        measured_rows: &[f64],
        available: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if self.profile.get().session_edited()
            || table.caption.is_some()
            || table.cell_spacing != 0
            || row == 0
            || (end_cut.is_empty() && row + 1 >= usize::from(table.row_count))
            || (!end_cut.is_empty()
                && !self.row_cut_ends_at_original_plain_text_reset(
                    table,
                    row,
                    &[],
                    end_cut,
                    styles,
                ))
            || !self.stored_row_boxes_exceed_first_frame(table)
            || !crate::renderer::float_placement::complete_declared_column_grid(table)
            || table.cells.iter().any(|cell| {
                usize::from(cell.row) <= row
                    && (cell.row_span != 1 || !self.stored_plain_text_cell_frame(table, cell))
            })
        {
            return None;
        }
        let rows = self.indexed_raw_row_heights(table);
        let measured = measured_rows.get(..row)?;
        let source = rows.get(..row)?;
        let unit = hwpunit_to_px(1, self.dpi);
        if source.iter().zip(measured).any(|(&source, &measured)| {
            source == 0 || (hwpunit_to_px(source as i32, self.dpi) - measured).abs() > unit
        }) {
            return None;
        }
        let prefix = source.iter().map(|&height| i64::from(height)).sum::<i64>();
        let band = i32::try_from(i64::from(table.common.height) - prefix).ok()?;
        let band = hwpunit_to_px(band, self.dpi);
        let declared = hwpunit_to_px(*rows.get(row)? as i32, self.dpi);
        if band <= 0.0 || band >= declared || band > available {
            return None;
        }
        let content = if end_cut.is_empty() {
            self.row_complete_cut_content_height(table, row, styles)
        } else {
            self.row_cut_content_height(table, row, &[], end_cut, styles)
        };
        (content > 0.0
            && self.row_aligned_content_bottom(table, row, content, band, styles) <= band)
            .then_some(band)
    }

    /// 다음 행이 다음 쪽으로 넘어간 첫 조각에서 저장 첫 프레임의 남은 띠는 마지막 온전한 행의 몫이다.
    ///
    /// 저장 표 높이가 첫 조각의 높이인 표에서만 답한다. 그 행까지의 선언 높이 합과 표 높이의
    /// 차이가 넘긴 행의 선언 높이보다 작아야 넘긴 행을 놓지 못한 빈 띠다. `next` 는 넘긴 행이다.
    pub(crate) fn stored_overlay_closing_whole_row(
        &self,
        table: &Table,
        next: usize,
        measured_rows: &[f64],
        available: f64,
    ) -> Option<f64> {
        if self.profile.get().session_edited()
            || table.caption.is_some()
            || table.cell_spacing != 0
            || next < 2
            || next >= usize::from(table.row_count)
            || !self.stored_row_boxes_exceed_first_frame(table)
            || !crate::renderer::float_placement::complete_declared_column_grid(table)
        {
            return None;
        }
        let rows = self.indexed_raw_row_heights(table);
        let unit = hwpunit_to_px(1, self.dpi);
        let source = rows.get(..next)?;
        let measured = measured_rows.get(..next)?;
        // 글이 선언 높이를 넘은 행은 실제 높이로 띠를 줄인다(문서 #1193 69쪽: 머리 행이 선언
        // 5664HU 보다 높아 남은 띠가 2436HU 가 아니라 975HU 이다).
        if source.iter().zip(measured).any(|(&source, &measured)| {
            source == 0
                || source >= 0x8000_0000
                || hwpunit_to_px(source as i32, self.dpi) - measured > unit
        }) {
            return None;
        }
        let frame = hwpunit_to_px(i32::try_from(table.common.height).ok()?, self.dpi);
        let band = frame - measured.iter().sum::<f64>();
        if band <= unit || band >= hwpunit_to_px(i32::try_from(*rows.get(next)?).ok()?, self.dpi) {
            return None;
        }
        let height = measured.last()? + band;
        (height <= available).then_some(height)
    }

    pub(super) fn stored_span_partial_first_frame_owner(
        &self,
        table: &Table,
        cell: &Cell,
        row: usize,
        cut: &[usize],
        measured_rows: &[f64],
        styles: &ResolvedStyleSet,
    ) -> Option<usize> {
        if cell.row_span <= 1 || usize::from(cell.row) != row || cut.is_empty() {
            return None;
        }
        let (owner, opening) = self.first_source_frame_owner(table, cell, styles)?;
        let epsilon = hwpunit_to_px(2, self.dpi);
        let origin = measured_rows.get(..row)?.iter().sum::<f64>()
            + hwpunit_to_px(table.cell_spacing as i32, self.dpi) * row as f64;
        if (origin + opening - hwpunit_to_px(table.common.height as i32, self.dpi)).abs() > epsilon
            || (self.row_cut_content_height(table, row, &[], cut, styles) - opening).abs() > epsilon
        {
            return None;
        }
        table
            .cells
            .iter()
            .any(|peer| {
                peer.row == cell.row
                    && peer.col != cell.col
                    && self
                        .first_source_frame_owner(table, peer, styles)
                        .is_some_and(|(_, height)| (height - opening).abs() <= epsilon)
            })
            .then_some(owner)
    }

    /// 1×1 RowBreak 표는 개체 높이에 첫 조각의 상자를, 셀 높이에 전체 상자를 저장한다.
    /// 저장 줄이 컷에서 새 쪽으로 되감기고 뒤에 다른 쪽 프레임이 없으면 마지막 조각의
    /// 상자는 두 선언의 차이다. 인라인 표가 섞인 칸도 저장 되감김이 같은 컷을 증명한다
    /// (01770 변호사법 보도자료: 셀 119930 − 개체 49933 = 69997HU, 한/글 2020 Print 2쪽
    /// 상자 69922HU. 내용은 757px 에서 끝나고 나머지는 빈 띠다).
    fn stored_single_cell_restart_remainder(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let ([cell], [end]) = (table.cells.as_slice(), cut) else {
            return None;
        };
        let profile = self.profile.get();
        if row != 0
            || *end == 0
            || table.row_count != 1
            || table.col_count != 1
            || table.caption.as_ref().is_some_and(|caption| {
                caption.direction != crate::model::shape::CaptionDirection::Top
                    || self
                        .saved_single_cell_opening_frame_height(table, row, &[], cut, styles)
                        .is_none()
            })
            || table.common.treat_as_char
            || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
            || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || cell.dirty_flag
            || table.common.height == 0
            || cell.height <= table.common.height
            || cell.height > i32::MAX as u32
            || self
                .render_normalization
                .borrow()
                .nested_table_has_reflowed_host(table)
            || cell.paragraphs.iter().any(|paragraph| {
                paragraph.stored_text_partition_is_dirty() || paragraph.cell_format_vpos_dirty
            })
        {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        if !units.get(*end)?.page_frame_reset_before
            || units[..*end]
                .iter()
                .skip(1)
                .chain(&units[*end + 1..])
                .any(|unit| unit.page_frame_reset_before)
        {
            return None;
        }
        let epsilon = hwpunit_to_px(2, self.dpi);
        let opening = hwpunit_to_px(table.common.height as i32, self.dpi);
        let remaining = hwpunit_to_px(cell.height as i32, self.dpi) - opening;
        (self.row_cut_content_height(table, row, &[], cut, styles) <= opening + epsilon
            && remaining > self.row_cut_content_height(table, row, cut, &[], styles) + epsilon)
            .then_some(remaining)
    }

    /// A source cut consumes the opening physical box, not the row's entire
    /// trailing band. The next fragment reserves and paints this same remainder.
    pub(crate) fn stored_first_frame_row_remainder(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        measured_rows: &[f64],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if let Some(remaining) = self.stored_single_cell_restart_remainder(table, row, cut, styles)
        {
            return Some(remaining);
        }
        let mut cells: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
            .collect();
        cells.sort_by_key(|cell| cell.col);
        if cells.len() != cut.len() || row >= measured_rows.len() {
            return None;
        }
        let epsilon = hwpunit_to_px(2, self.dpi);
        let mut opening: Option<f64> = None;
        for (cell, &end) in cells.into_iter().zip(cut) {
            let units = self.cell_units(cell, table, styles);
            if end >= units.len() {
                continue;
            }
            if end == 0 {
                return None;
            }
            let height = self.stored_first_cell_frame_height(table, cell)?;
            let before = units[..end - 1].iter().map(|unit| unit.height).sum();
            if self.native_intra_para_saved_reset_trailing_trim(
                table,
                cell,
                &units,
                end,
                before,
                units[end - 1].height,
                styles,
            ) <= 0.0
                || opening.is_some_and(|other| (other - height).abs() > epsilon)
            {
                return None;
            }
            opening = Some(height);
        }
        let opening = opening?;
        let origin = measured_rows[..row].iter().sum::<f64>()
            + hwpunit_to_px(table.cell_spacing as i32, self.dpi) * row as f64;
        let source_end = hwpunit_to_px(table.common.height as i32, self.dpi);
        let accepted = self.row_cut_content_height(table, row, &[], cut, styles);
        // Source and measured coordinates must identify the same opening box.
        // A grown prefix cannot be replaced with raw row minima to certify it.
        if (origin + opening - source_end).abs() > epsilon || (accepted - opening).abs() > epsilon {
            return None;
        }
        // 넘길 물리 잔여는 행 **상자**의 남은 몫이다. 측정 행 높이가 선언 상자보다 크면
        // 그 초과분은 내용(마지막 줄의 줄간격 포함)이 만든 높이라 빈 물리 띠가 아니다 —
        // 남은 내용은 다음 조각이 제 높이로 재므로 여기서 다시 넘기지 않는다.
        // 80168 hwp 5쪽: 선언 869px · 측정 929.6px 행의 이어받기가 33.6px(내용 22.4px)로
        // 늘어 한/글 2024 PDF(≈21px)보다 상자가 11px 길었다.
        let declared = self
            .indexed_raw_row_heights(table)
            .get(row)
            .copied()
            .filter(|&height| height > 0 && height <= i32::MAX as u32)
            .map(|height| hwpunit_to_px(height as i32, self.dpi));
        let physical = declared.map_or(measured_rows[row], |declared| {
            declared.min(measured_rows[row])
        });
        let remaining = physical - opening;
        let content = self.row_cut_content_height(table, row, cut, &[], styles);
        (remaining > content + epsilon).then_some(remaining)
    }
}
