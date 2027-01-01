//! 원본 일반 행의 저장 내용 컷과 실제 물리 조각 상자를 함께 조회한다.

use super::{LayoutEngine, ResolvedStyleSet};
use crate::model::table::{Cell, Table};
use crate::renderer::hwpunit_to_px;

impl LayoutEngine {
    /// A complete leading cell keeps the physical row offset already used by
    /// the opening block cut for its same-column successor.
    pub(super) fn stored_opening_block_row_minimum(
        &self,
        table: &Table,
        block: (usize, usize),
        row: usize,
        start: &[usize],
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if row != block.0 || row + 1 >= block.1 || !start.is_empty() || end.is_empty() {
            return None;
        }
        let mut cells = Self::row_block_cells(table, block.0, block.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if end.len() != cells.len() {
            return None;
        }
        let mut owners = cells
            .iter()
            .zip(end)
            .filter(|(cell, _)| usize::from(cell.row) == row && cell.row_span == 1);
        let (cell, &cut) = owners.next()?;
        if owners.next().is_some()
            || cell.height > i32::MAX as u32
            || !self.stored_plain_text_cell_frame(table, cell)
            || !crate::renderer::cell_vpos_ladder_is_intact(&cell.paragraphs)
        {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        if cut == 0 || cut != units.len() {
            return None;
        }
        let padding_only = |peer: &Cell| {
            let padding = peer.effective_padding(&table.padding);
            i64::from(peer.height) == i64::from(padding.top) + i64::from(padding.bottom)
        };
        let closes_into_successor = cells.iter().zip(end).any(|(peer, &selected)| {
            usize::from(peer.row) == row + 1
                && peer.row_span == 1
                && peer.col == cell.col
                && peer.col_span == cell.col_span
                && peer.width == cell.width
                && selected > 0
                && padding_only(peer)
                && self.stored_plain_text_cell_frame(table, peer)
        });
        let shares_spanning_flow = cells.iter().zip(end).any(|(peer, &selected)| {
            usize::from(peer.row) == row
                && peer.row_span > 1
                && selected > 0
                && padding_only(peer)
                && self.stored_plain_text_cell_frame(table, peer)
                && selected < self.cell_units(peer, table, styles).len()
        });
        if !closes_into_successor || !shares_spanning_flow {
            return None;
        }
        let height = hwpunit_to_px(cell.height as i32, self.dpi);
        let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
        let content = self.cell_cut_visible_height(cell, table, styles, 0, cut);
        (height > content + top + bottom).then_some(height)
    }

    /// 이어받은 병합 블록에서도 완전한 일반 칸의 선언 공간은 따로 남는다.
    /// 같은 원본 행 사슬이 병합 상자를 닫고 이번 컷이 일반 칸 전체를 소유할 때만 인증한다.
    pub(in crate::renderer::layout) fn stored_complete_block_row_minimum(
        &self,
        table: &Table,
        block: (usize, usize),
        row: usize,
        start: &[usize],
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if start.is_empty() || !start.iter().any(|&unit| unit > 0) || !end.is_empty() {
            return None;
        }
        let mut cells = Self::row_block_cells(table, block.0, block.1);
        cells.sort_by_key(|cell| (cell.row, cell.col));
        let mut minimum = 0.0_f64;
        let mut owns_row = false;
        for (index, cell) in cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| usize::from(cell.row) == row && cell.row_span == 1)
        {
            let units = self.cell_units(cell, table, styles);
            if cell.height == 0
                || cell.height > i32::MAX as u32
                || !self.stored_plain_text_cell_frame(table, cell)
                || !crate::renderer::cell_vpos_ladder_is_intact(&cell.paragraphs)
                || units.is_empty()
                || start.get(index).copied().unwrap_or(0) != 0
            {
                return None;
            }
            let height = hwpunit_to_px(cell.height as i32, self.dpi);
            let (_, _, top, bottom) = self.resolve_cell_padding(cell, table);
            let content = self.cell_cut_visible_height(cell, table, styles, 0, units.len());
            if content + top + bottom > height + hwpunit_to_px(2, self.dpi) {
                return None;
            }
            minimum = minimum.max(height);
            owns_row = true;
        }
        if !owns_row {
            return None;
        }
        let raw = table.get_raw_row_heights();
        let closed_chain = cells.iter().any(|cell| {
            let first = usize::from(cell.row);
            let limit = first + usize::from(cell.row_span);
            cell.row_span > 1
                && first <= row
                && row < limit
                && cell.height > 0
                && cell.height <= i32::MAX as u32
                && self.stored_plain_text_cell_frame(table, cell)
                && raw.get(first..limit).is_some_and(|rows| {
                    rows.iter()
                        .all(|&height| height > 0 && height < 0x8000_0000)
                        && rows.iter().map(|&height| i64::from(height)).sum::<i64>()
                            + i64::from(table.cell_spacing) * (rows.len() - 1) as i64
                            == i64::from(cell.height)
                })
        });
        closed_chain.then_some(minimum)
    }

    /// 원본 일반 칸의 선언 최소는 내용 컷과 별개의 물리 공간이다.
    /// 편집·재조판 또는 유효하지 않은 저장 줄은 같은 근거로 사용하지 않는다.
    fn stored_independent_row_minimum(
        &self,
        table: &Table,
        row: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        table
            .cells
            .iter()
            .filter(|cell| {
                usize::from(cell.row) == row
                    && cell.row_span == 1
                    && cell.height > 0
                    && cell.height <= i32::MAX as u32
                    && self.stored_plain_text_cell_frame(table, cell)
            })
            .filter_map(|cell| {
                let minimum = hwpunit_to_px(cell.height as i32, self.dpi);
                let end = self.cell_units(cell, table, styles).len();
                let content = self.cell_cut_visible_height(cell, table, styles, 0, end);
                (minimum > content + hwpunit_to_px(2, self.dpi)).then_some(minimum)
            })
            .reduce(f64::max)
    }

    /// 원본 일반 행의 물리 최소는 셀 선언이며, 여러 저장 프레임의 내용 합이 아니다.
    /// 병합 칸의 수용 원장이 따로 필요한 행은 이 일반 칸 계약에 포함하지 않는다.
    pub(crate) fn stored_ordinary_row_uses_declared_minimum(
        &self,
        table: &Table,
        row: usize,
    ) -> bool {
        let owners = self.indexed_row_cut_cell_order(table, row);
        !owners.is_empty()
            && !table.cells.iter().any(|cell| {
                cell.row_span > 1
                    && usize::from(cell.row) <= row
                    && row < usize::from(cell.row) + usize::from(cell.row_span)
            })
            && owners.iter().all(|&index| {
                let cell = &table.cells[index];
                usize::from(cell.row) == row
                    && cell.row_span == 1
                    && self.stored_plain_text_cell_frame(table, cell)
            })
    }

    fn original_ordinary_row_cells<'a>(
        &self,
        table: &'a Table,
        row: usize,
        boundary: Option<(&[usize], &ResolvedStyleSet)>,
    ) -> Option<Vec<&'a Cell>> {
        if !self.stored_row_boxes_exceed_first_frame(table)
            || table.cells.iter().any(|cell| {
                cell.row_span > 1
                    && usize::from(cell.row) <= row
                    && row < usize::from(cell.row) + usize::from(cell.row_span)
            })
        {
            return None;
        }
        let mut cells: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row)
            .collect();
        cells.sort_by_key(|cell| cell.col);
        (!cells.is_empty()
            && cells
                .iter()
                .all(|cell| cell.row_span == 1 && cell.height <= i32::MAX as u32)
            && (cells
                .iter()
                .all(|cell| self.stored_plain_text_cell_frame(table, cell))
                || boundary.is_some_and(|(cut, styles)| {
                    self.unchanged_row_cut(table, row, cut, styles, false)
                })))
        .then_some(cells)
    }

    /// 일반 칸 자신의 선언 최소는 다른 열의 병합 프레임과 별도다.
    /// 내용 컷을 정하는 저장 행 프레임과 혼동하지 않도록, 여기서는
    /// 모든 일반 내용이 끝나고도 최소 공간이 남는 소유자만 조회한다.
    fn completed_ordinary_minimum_cells<'a>(
        &self,
        table: &'a Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<Vec<&'a Cell>> {
        if !self.stored_row_boxes_exceed_first_frame(table) {
            return None;
        }
        let cells: Vec<_> = self
            .indexed_row_cut_cell_order(table, row)
            .into_iter()
            .filter_map(|index| table.cells.get(index))
            .collect();
        if cells.is_empty()
            || cells.len() != cut.len()
            || !cells.iter().zip(cut).all(|(cell, &end)| {
                cell.height <= i32::MAX as u32
                    && self.stored_plain_text_cell_frame(table, cell)
                    && end == self.cell_units(cell, table, styles).len()
            })
        {
            return None;
        }
        let minimum = cells
            .iter()
            .map(|cell| hwpunit_to_px(cell.height as i32, self.dpi))
            .fold(0.0_f64, f64::max);
        (minimum > self.row_complete_cut_content_height(table, row, styles)).then_some(cells)
    }

    /// 미완료 컷의 원본 프레임과 전내용을 소비한 뒤의 독립 최소를 같은 소비자에게 전달한다.
    fn ordinary_row_cells_for_cut<'a>(
        &self,
        table: &'a Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<Vec<&'a Cell>> {
        self.original_ordinary_row_cells(table, row, Some((cut, styles)))
            .or_else(|| self.completed_ordinary_minimum_cells(table, row, cut, styles))
    }

    /// 한 글줄은 쪼개지 않되, 원본 최소 높이의 빈 부분은 별도 물리 조각일 수 있다.
    pub(crate) fn stored_single_line_row_is_fragmentable(
        &self,
        table: &Table,
        row: usize,
        styles: &ResolvedStyleSet,
    ) -> bool {
        self.original_ordinary_row_cells(table, row, None)
            .is_some_and(|cells| {
                let cut: Vec<_> = cells
                    .iter()
                    .map(|cell| self.cell_units(cell, table, styles).len())
                    .collect();
                self.stored_ordinary_row_cut_height(table, row, &[], &cut, styles)
                    .is_some_and(|content| {
                        cells.iter().all(|cell| {
                            let units = self.cell_units(cell, table, styles);
                            units.len() == 1
                                && units[0].vis_end == units[0].vis_start + 1
                                && hwpunit_to_px(cell.height as i32, self.dpi) > content
                        })
                    })
            })
    }

    /// 다음 줄로의 전진과 이 조각의 잉크 점유를 같은 원본 유닛에서 구분한다.
    pub(in crate::renderer::layout) fn stored_ordinary_cell_cut_content_height(
        &self,
        table: &Table,
        cell: &Cell,
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if !self.stored_plain_text_cell_frame(table, cell) {
            if !self.profile.get().session_edited() {
                return None;
            }
            let units = self.cell_units(cell, table, styles);
            if ![start, end].iter().any(|&at| {
                at > 0
                    && at < units.len()
                    && self.unchanged_split_restart(table, cell, &units[at - 1], &units[at], false)
            }) {
                return None;
            }
        }
        self.checked_cell_cut_content_height(table, cell, start, end, styles)
    }

    // 호출자가 행 전체 또는 해당 셀의 원본 글줄과 컷을 이미 확인했다.
    fn checked_cell_cut_content_height(
        &self,
        table: &Table,
        cell: &Cell,
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let units = self.cell_units(cell, table, styles);
        let selected = units.get(start..end)?;
        let Some(last) = selected.last() else {
            return Some(0.0);
        };
        let line = cell.paragraphs.get(last.para_idx).and_then(|paragraph| {
            if last.empty_spacer {
                paragraph.line_segs.last()
            } else {
                paragraph.line_segs.get(last.vis_end.checked_sub(1)?)
            }
        })?;
        let advance =
            hwpunit_to_px(line.line_height, self.dpi) + hwpunit_to_px(line.line_spacing, self.dpi);
        // 유닛에 실제 들어 있는 저장 다음 줄 간격만 제외한다. 빈 spacer나
        // 문단 여백이 다른 높이를 소유하면 그 점유를 줄 간격으로 대체하지 않는다.
        let trailing = if (last.height - advance).abs() <= hwpunit_to_px(2, self.dpi) {
            hwpunit_to_px(line.line_spacing, self.dpi)
        } else {
            0.0
        };
        // 줄 전진에는 문단 앞 간격도 들어갈 수 있다. last.height와 줄간격의
        // 단순 비교로 저장 쪽 끝의 전진을 다시 세지 않고, 컷 선택과 같은
        // 생산자의 종료 간격·보조 spacer 범위를 정렬 높이에도 소비한다.
        let trim = self.physical_cut_trailing_trim(table, cell, &units, start, end, styles);
        let range = self.cell_cut_flow_range(cell, table, &units, start, end, styles);
        Some(
            (units[range].iter().map(|unit| unit.height).sum::<f64>() - trailing.max(trim))
                .max(0.0),
        )
    }

    /// 행 전체 글줄과 안 여백의 높이.
    /// 저장 쪽 되감김으로 나뉜 각 물리 프레임은 자기 마지막 줄간격 없이 닫히므로
    /// 칸 내용은 프레임별 컷 내용의 합이다(편람 HWPX 327쪽 22행: 연속 합 68195HU는
    /// 선언 68028HU보다 크지만 되감김 두 곳의 줄간격 472HU를 빼면 선언 안에 든다).
    fn stored_ordinary_row_content(
        &self,
        table: &Table,
        cells: &[&Cell],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        cells.iter().try_fold(0.0_f64, |height, cell| {
            let units = self.cell_units(cell, table, styles);
            if units.is_empty() {
                return Some(height);
            }
            let mut bounds: Vec<usize> = (1..units.len())
                .filter(|&index| units[index].page_frame_reset_before)
                .collect();
            bounds.insert(0, 0);
            bounds.push(units.len());
            let content = bounds.windows(2).try_fold(0.0_f64, |sum, frame| {
                Some(
                    sum + self
                        .checked_cell_cut_content_height(table, cell, frame[0], frame[1], styles)?,
                )
            })?;
            let padding = cell.effective_padding(&table.padding);
            let physical = content
                + hwpunit_to_px(i32::from(padding.top) + i32::from(padding.bottom), self.dpi);
            Some(height.max(physical))
        })
    }

    pub(crate) fn stored_ordinary_row_cut_height(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let cells = self.ordinary_row_cells_for_cut(table, row, end, styles)?;
        self.checked_ordinary_cut_height(table, &cells, start, end, styles)
    }

    // 남은 내용을 모두 쓰는 경우에도 출발 컷에서 인증한 같은 행 소유자를 쓴다.
    // 행 끝은 다음 쪽을 여는 경계가 아니므로 다시 인증하지 않는다.
    fn checked_ordinary_cut_height(
        &self,
        table: &Table,
        cells: &[&Cell],
        start: &[usize],
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        if end.len() != cells.len() {
            return None;
        }
        cells
            .iter()
            .enumerate()
            .try_fold(0.0_f64, |height, (index, cell)| {
                let from = start.get(index).copied().unwrap_or(0);
                let to = end[index];
                let content =
                    self.checked_cell_cut_content_height(table, cell, from, to, styles)?;
                let padding = cell.effective_padding(&table.padding);
                let physical = if to > from {
                    content
                        + hwpunit_to_px(
                            i32::from(padding.top) + i32::from(padding.bottom),
                            self.dpi,
                        )
                } else {
                    0.0
                };
                Some(height.max(physical))
            })
    }

    // 문단 간 경계와 문단 내부의 원본 되감김·원점0 경계는 같은 유닛 컷을 소유한다.
    // 이미 출처를 확인한 생산 술어를 재사용하며 문단 간 리셋으로만 소비를 제한하지 않는다.
    fn stored_ordinary_row_cut_has_physical_frame(
        &self,
        table: &Table,
        row: usize,
        start: &[usize],
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        self.row_cut_ends_at_original_plain_text_reset(table, row, start, end, styles)
            || self.row_cut_ends_at_saved_zero_origin_frame(table, row, start, end, styles)
            // 실제 용량에서 나눈 진행 줄도 독립 선언 최소를 소유한다.
            // 내용이 앞뒤에 남는 컷만 해당하며, 완료한 원본에 빈 꼬리를 만들지 않는다.
            || (end
                .iter()
                .enumerate()
                .any(|(index, &to)| to > start.get(index).copied().unwrap_or(0))
                && !self.row_cut_consumes_all_ordinary_units(table, row, end, styles)
                && self
                    .stored_independent_row_minimum(table, row, styles)
                    .is_some())
    }

    /// 단일 칸의 두 원본 물리 프레임이 후속 저장 원점을 함께 닫는다.
    /// 마지막 줄간격보다 큰 빈 부분도 이 독립 종료식으로 인증할 수 있다.
    pub(crate) fn stored_single_cell_two_frame_opening(
        &self,
        host: &crate::model::paragraph::Paragraph,
        successor: &crate::model::paragraph::Paragraph,
        table: &Table,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let profile = self.profile.get();
        let [cell] = table.cells.as_slice() else {
            return None;
        };
        let [end] = cut else {
            return None;
        };
        if profile.session_edited()
            || !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
            || crate::renderer::float_placement::stored_two_frame_successor_origin_hu(
                table, successor,
            )
            .is_none()
            || crate::renderer::float_placement::stored_single_cell_closing_frame_height(
                host, successor, table, self.dpi,
            )
            .is_none()
            || !self.cell_unit_opens_stored_page_frame(cell, table, styles, *end)
        {
            return None;
        }
        Some(hwpunit_to_px(table.common.height as i32, self.dpi))
    }

    /// 인라인 양식이 실제 줄 폭에 따라 다음 물리 쪽까지 이어질 때는
    /// 글줄 컷과 행 상자의 바닥이 별도다. 전체 폭 칸의 같은 문단 안에서
    /// 저장 또는 재조판된 다음 유닛을 확인한 경우만 물리 여백을 예약한다.
    pub(crate) fn form_row_cut_owns_page_end(
        &self,
        table: &Table,
        row: usize,
        end: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let mut cells = table.cells.iter().filter(|cell| {
            usize::from(cell.row) <= row && row < usize::from(cell.row) + usize::from(cell.row_span)
        });
        let (Some(cell), [cut]) = (cells.next(), end) else {
            return false;
        };
        if cells.next().is_some()
            || usize::from(cell.row) != row
            || cell.row_span != 1
            || cell.col != 0
            || cell.col_span != table.col_count
            || cell.vertical_align != crate::model::table::VerticalAlign::Top
        {
            return false;
        }
        let units = self.cell_units(cell, table, styles);
        let Some((previous, next)) = cut
            .checked_sub(1)
            .and_then(|before| units.get(before).zip(units.get(*cut)))
        else {
            return false;
        };
        previous.para_idx == next.para_idx
            && previous.vis_end == next.vis_start
            && (next.page_frame_reset_before || next.reflowed_line_slot)
            && cell.paragraphs.get(next.para_idx).is_some_and(|paragraph| {
                paragraph.controls.len() > 1
                    && paragraph.controls.iter().all(|control| {
                        matches!(control, crate::model::control::Control::Form(form) if form.common.treat_as_char)
                    })
            })
    }

    /// 저장 컷과 같은 물리 상자를 첫 조각·이어받기에서 예약한다.
    /// 이어받은 상자는 앞 조각을 차감한 동일 행의 잔여만 사용한다.
    pub(crate) fn stored_ordinary_row_end_frame(
        &self,
        table: &Table,
        row: usize,
        cut: (&[usize], &[usize]),
        available: f64,
        carried: Option<(f64, Option<f64>)>,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let (start, end) = cut;
        let cells = self.ordinary_row_cells_for_cut(table, row, end, styles)?;
        if end.len() != cells.len()
            || !(self.stored_ordinary_row_cut_has_physical_frame(table, row, start, end, styles)
                || self.row_cut_consumes_all_ordinary_units(table, row, end, styles))
        {
            return None;
        }
        let declared = cells
            .iter()
            .map(|cell| hwpunit_to_px(cell.height as i32, self.dpi))
            .fold(0.0, f64::max);
        let full = if start.is_empty() {
            // 뒤에 남은 저장 내용 프레임 수는 현재 수용 상자의 크기가 아니다.
            // 첫 컷도 원본 선언을 현재 예산 안에서 받고 실제 수용분만 다음에 차감한다.
            declared
        } else {
            // 미소비 내용이 여러 쪽이어도 같은 물리 잔여를 이어받는다.
            // 블록 컷이나 알 수 없는 prefix를 원본 전체 높이로 추측하지 않는다.
            if start.len() != cells.len() {
                return None;
            }
            let (height, accepted) =
                carried.filter(|(height, _)| height.is_finite() && *height > 0.0)?;
            // 저장 행을 다시 나눌 때 남은 전체 내용 높이는 이후 조각도 포함한다.
            // 현재 컷의 빈 띠는 앞 조각들이 실제 사용한 상자를 뺀 선언 잔여만 소유한다.
            if let Some(before) = accepted.filter(|_| {
                self.profile.get().hwp5_stored_pagination_layout()
                    && !self.row_cut_consumes_all_ordinary_units(table, row, end, styles)
            }) {
                height.min((declared - before).max(0.0))
            } else if !self.row_cut_consumes_all_ordinary_units(table, row, end, styles)
                && self
                    .stored_ordinary_row_content(table, &cells, styles)
                    .is_some_and(|content| declared <= content)
            {
                // [#10555] 행 높이는 max(선언, 내용)이다. 선언이 내용보다 작으면 빈 띠가 없어
                // 이어받은 잔여는 모두 이후 조각의 글줄이다. 끝 컷 뒤에 내용이 남은 가운데
                // 조각의 상자는 이 컷의 내용에서 닫는다 — 본문 끝까지 늘리면 가운데 정렬
                // 칸의 글줄이 남는 띠 절반만큼 내려간다(예술인권리보장법 3단 비교 14·15쪽:
                // 한/글 2020 표 아래 선 653·650px = 위 선 + 내용 517.9·514.4px).
                0.0
            } else {
                height
            }
        };
        let content = self.checked_ordinary_cut_height(table, &cells, start, end, styles)?;
        let profile = self.profile.get();
        // 현재 조각의 글줄과 안 여백이 칸의 선언 높이를 이미 채웠다. 저장 쪽
        // 경계 사이에서 남은 내용 요구량은 이후 조각이 쓰므로, 이 조각에서
        // 본문 끝까지 빈 띠를 예약하지 않는다.
        if !start.is_empty()
            && full > content
            && declared <= content
            && profile.hwpx_container()
            && !profile.hwp5_origin_hwpx()
            && self.row_start_owns_stored_frame(table, row, start, styles)
            && self.row_cut_ends_at_stored_page_reset(table, row, start, end, styles)
        {
            return None;
        }
        (available.is_finite() && available >= content).then_some(full.min(available).max(content))
    }

    /// 내용 완료 행도 수용 상자가 독립 최소보다 작으면 같은 행의 물리 컷이다.
    /// 완전 소비 유닛을 명시해 다음 조각이 내용 대신 남은 빈 상자만 이어받는다.
    /// 줄 전진 또는 쪽 끝에서 흡수하는 작은 꼬리는 기존 잔여 계약이 제외한다.
    pub(crate) fn stored_complete_row_physical_tail_cut(
        &self,
        table: &Table,
        row: usize,
        accepted: f64,
        styles: &ResolvedStyleSet,
    ) -> Option<Vec<usize>> {
        let cut: Vec<_> = self
            .indexed_row_cut_cell_order(table, row)
            .into_iter()
            .map(|index| self.cell_units(&table.cells[index], table, styles).len())
            .collect();
        let remaining =
            self.stored_ordinary_row_remainder(table, row, &cut, accepted, None, styles)?;
        (!self.stored_complete_row_tail_is_line_advance(table, row, &cut, remaining, styles))
            .then_some(cut)
    }

    /// 같은 원본 또는 이어받은 상자에서 이미 수용한 공간을 한 번만 차감한다.
    pub(crate) fn stored_ordinary_row_remainder(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        accepted: f64,
        carried: Option<f64>,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let cells = self.ordinary_row_cells_for_cut(table, row, cut, styles)?;
        let single_frame =
            self.row_cut_remaining_is_single_stored_frame(table, row, cut, None, styles);
        // 문단 사이의 로컬 원점은 선언 전체에서 뺄 물리 프레임을 증언하지 않는다.
        // 여러 프레임의 새 잔여는 같은 원본 문단 안의 쪽 재시작이 소유해야 한다.
        // 이미 인증해 이어받은 잔여는 현재 수용분만 차감한다.
        let owns_physical_remainder = single_frame
            || carried.is_some()
            || cells.iter().zip(cut).any(|(cell, &next)| {
                self.cell_units(cell, table, styles)
                    .get(next)
                    .is_some_and(|unit| {
                        self.stored_in_paragraph_unit_is_original_restart(table, cell, unit)
                    })
            });
        if cut.len() != cells.len()
            || !owns_physical_remainder
            || !(self.stored_ordinary_row_cut_has_physical_frame(table, row, &[], cut, styles)
                || self.stored_single_line_row_is_fragmentable(table, row, styles)
                || carried.is_some()
                || self
                    .completed_ordinary_minimum_cells(table, row, cut, styles)
                    .is_some())
        {
            return None;
        }
        let declared = cells
            .iter()
            .map(|cell| hwpunit_to_px(cell.height as i32, self.dpi))
            .fold(0.0, f64::max);
        let end: Vec<_> = cells
            .iter()
            .map(|cell| self.cell_units(cell, table, styles).len())
            .collect();
        // 여러 내용 프레임도 같은 원본 행의 물리 잔여를 이어받는다.
        // 한 프레임 조건은 마지막 텍스트 프레임으로 잔여를 대체할 때만 필요하다.
        let closing = single_frame
            .then(|| self.stored_ordinary_closing_text_frame(table, row, cut, styles))
            .flatten();
        if let Some(height) = closing {
            // 내용 합보다 큰 저장 높이도 앞 쪽에서 접힌 간격을 담을 수 있다.
            // 원본 Common 상자가 첫 내용 컷의 물리 공간을 함께 증언한
            // 경우에만 선언 최소의 잔여를 유지한다. 그 근거가 없는 후속
            // 원본 행의 마지막 프레임을 전체 전진 합의 잔여로 늘리지 않는다.
            // 다만 이어받은 잔여가 없는 두 번째 조각(행이 한 번만 나뉨)은 앞 쪽에서
            // 실제 수용한 첫 상자 하나만 뺀다 — 접힌 여러 쪽 간격이 없어 선언에서
            // 그 상자를 뺀 값이 물리 잔여다(mode4 73쪽 행 5: 선언 1118.19 − 수용 315.60
            // = 802.59px, 한컴 2024 Print 괘선 937~938px 일치). 편람 row12 처럼 여러 쪽을
            // 이어받은(`carried`) 행은 종전대로 원본 첫 상자 근거가 있을 때만 유지한다.
            let content = self.row_cut_content_height(table, row, &[], &end, styles);
            let repeated_header_restart = self.profile.get().hwp5_stored_pagination_layout()
                && crate::renderer::float_placement::native_square_repeated_header_rowbreak(table)
                && self
                    .row_plain_restart_capacity_cut(table, row, styles)
                    .as_deref()
                    == Some(cut);
            let source_minimum = repeated_header_restart
                || cells
                    .iter()
                    .any(|cell| self.first_source_frame_owner(table, cell, styles).is_some());
            // 선언이 내용 합과 같은 행도 한 번만 나뉘면 앞 쪽 경계에서 접힌 줄 간격만큼 남은
            // 글줄보다 큰 상자를 이어받는다(문서 이슈 #347 12쪽 행 61: 선언 106.08 − 수용
            // 49.04 = 57.04px, 남은 글줄 48.48px).
            let unit = hwpunit_to_px(1, self.dpi);
            let minimum = if (declared > content && (source_minimum || carried.is_none()))
                || (carried.is_none() && (declared - content).abs() < unit)
            {
                (carried.unwrap_or(declared) - accepted).max(0.0)
            } else {
                0.0
            };
            #[cfg(not(target_arch = "wasm32"))]
            if std::env::var_os("RHWP_DIAG_ROW_TAIL").is_some() {
                eprintln!(
                    "DIAG_ROW_TAIL stored row={row} declared={declared:.6} content={content:.6} frame={height:.6} accepted={accepted:.6} carried={carried:?} minimum={minimum:.6} cut={cut:?}"
                );
            }
            return Some(height.max(minimum));
        }
        // 같은 행을 다시 나누면 이전 조각까지 차감한 커서의 물리 잔여를 쓴다.
        // 원본 전체 높이로 돌아가 이미 소비한 공간을 다시 예약하지 않는다.
        let full = carried.unwrap_or(declared);
        let content = self.checked_ordinary_cut_height(table, &cells, cut, &end, styles)?;
        // [#10555] 선언이 내용보다 작은 행이 여러 쪽에 걸쳐 이어받은 잔여(`carried`)는 내용
        // 합이다 — 빈 띠가 없어 남은 물리 상자 = 남은 글줄. 가운데 조각이 자기 컷 내용에서
        // 닫혀 수용분이 줄어도 그 차이를 잔여로 넘기지 않는다. 한 번만 나뉘는 행(이어받은
        // 잔여 없음)은 선언 상자에서 첫 수용분을 뺀 몫을 유지한다(71352 43쪽: 선언 7762HU 가
        // 쪽 경계에서 접힌 줄 간격만큼 남은 글줄보다 3.4px 크고 한/글이 그 상자를 그린다).
        let remaining = if carried.is_some()
            && self
                .stored_ordinary_row_content(table, &cells, styles)
                .is_some_and(|whole| declared <= whole)
        {
            content
        } else {
            (full - accepted).max(content)
        };
        // 저장 여부와 무관하게 이미 끝난 내용 뒤의 한 줄 이하 빈 꼬리는
        // 새 행 프레임을 열지 않는다. 큰 독립 최소와 미소비 내용은 보존한다.
        if self.row_cut_consumes_all_ordinary_units(table, row, cut, styles)
            && self.row_blank_tail_is_line_sliver(table, row, remaining, styles)
        {
            return None;
        }
        (accepted > 0.0 && accepted < full).then_some(remaining)
    }

    /// 미완료 칸들이 여는 마지막 원본 텍스트 프레임의 물리 끝이다.
    /// 전체 내용 전진 합에는 앞 쪽 경계에서 접힌 간격도 들어 있으므로,
    /// 같은 합의 잔여를 다시 예약하지 않고 저장 원점과 줄 끝을 소비한다.
    fn stored_ordinary_closing_text_frame(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let cells = self.original_ordinary_row_cells(table, row, Some((cut, styles)))?;
        if cells.len() != cut.len() {
            return None;
        }
        let mut owners = 0;
        let mut height = 0.0_f64;
        for (cell, &start) in cells.iter().zip(cut) {
            let units = self.cell_units(cell, table, styles);
            if start == units.len() {
                continue;
            }
            let first = units.get(start)?;
            let paragraph = cell.paragraphs.get(first.para_idx)?;
            let paragraph_restart = first.vis_start == 0
                && first
                    .para_idx
                    .checked_sub(1)
                    .and_then(|index| cell.paragraphs.get(index))
                    .is_some_and(|previous| {
                        self.stored_plain_paragraph_restart(cell, table, previous, paragraph)
                    });
            // 다른 칸이 완료돼도 원본 문단 내부의 다음 쪽 줄은 같은
            // 마지막 프레임을 연다. 전체 줄 전진 합으로 그 상자를 늘리지 않는다.
            if !paragraph_restart
                && !self.stored_in_paragraph_unit_is_original_restart(table, cell, first)
            {
                return None;
            }
            let range = self.cell_cut_flow_range(cell, table, &units, start, units.len(), styles);
            let mut previous_top = 0;
            let mut bottom = 0;
            for unit in &units[range] {
                let para = cell.paragraphs.get(unit.para_idx)?;
                for line in para.line_segs.get(unit.vis_start..unit.vis_end)? {
                    if line.vertical_pos < previous_top {
                        return None;
                    }
                    previous_top = line.vertical_pos;
                    bottom = bottom.max(line.vertical_pos.checked_add(line.line_height)?);
                }
            }
            let padding = cell.effective_padding(&table.padding);
            let physical = bottom
                .checked_add(i32::from(padding.top))?
                .checked_add(i32::from(padding.bottom))?;
            height = height.max(hwpunit_to_px(physical, self.dpi));
            owners += 1;
        }
        (owners > 0).then_some(height)
    }

    /// 종료 줄의 다음 줄 간격만 남은 컷은 새 내용·빈 밴드 소유자를 만들지 않는다.
    pub(crate) fn stored_complete_row_tail_is_line_advance(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        tail: f64,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let Some(cells) = self.original_ordinary_row_cells(table, row, Some((cut, styles))) else {
            return false;
        };
        if cells.len() != cut.len() || tail <= 0.0 {
            return false;
        }
        cells.iter().zip(cut).all(|(cell, &end)| {
            let units = self.cell_units(cell, table, styles);
            let Some(last) = units.last().filter(|_| end == units.len()) else {
                return false;
            };
            cell.paragraphs
                .get(last.para_idx)
                .and_then(|paragraph| {
                    if last.empty_spacer {
                        paragraph.line_segs.last()
                    } else {
                        paragraph.line_segs.get(last.vis_end.checked_sub(1)?)
                    }
                })
                .is_some_and(|line| {
                    // 저장 줄의 뒤 줄간격 몫, 그리고 [#7732] 재조판 행과 같은 쪽 끝 빈 꼬리
                    // 상한(`complete_row_blank_tail_is_absorbed`)까지 흡수한다 — 내용이 모두
                    // 끝난 행의 선언 높이 잔여는 다음 쪽에 빈 띠로 이어받지 않는다
                    // (issue1937 32쪽 끝 행: 선언 131.6px 중 125.3px 만 그리고 33쪽은 다음 행).
                    (line.line_spacing > 0
                        && tail
                            <= hwpunit_to_px(line.line_spacing, self.dpi)
                                + hwpunit_to_px(2, self.dpi))
                        || self.complete_row_blank_tail_is_absorbed(tail)
                })
        })
    }

    /// 실제 전달된 조각 높이 안에서 원본 정렬을 적용한다. 좌표를 다시 추측하지 않는다.
    pub(crate) fn stored_ordinary_row_frame_owns_alignment(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        self.ordinary_row_cells_for_cut(table, row, cut, styles)
            .is_some_and(|cells| {
                if cut.len() != cells.len() {
                    return false;
                }
                // 문단 내부의 실제 쪽 재시작은 새 쪽의 원점0을 이미 소유한다.
                // 내용 컷의 마지막 줄간격을 뺀 잉크 높이로 다시 가운데 정렬하면
                // 저장 원점을 밀어낸다. 모든 미완료 셀이 같은 재시작을 공유할 때
                // 해당 쪽 원점을 보존하고, 최소 높이만 이어받는 빈 상자는 유지한다.
                let mut has_page_owner = false;
                let page_origin_is_shared = cells.iter().zip(cut).all(|(cell, &start)| {
                    let units = self.cell_units(cell, table, styles);
                    units.get(start).is_none_or(|unit| {
                        let owns =
                            self.stored_in_paragraph_unit_is_original_restart(table, cell, unit);
                        has_page_owner |= owns;
                        owns
                    })
                });
                !(page_origin_is_shared && has_page_owner)
                    && (self.stored_ordinary_row_cut_has_physical_frame(
                        table,
                        row,
                        &[],
                        cut,
                        styles,
                    ) || self.stored_single_line_row_is_fragmentable(table, row, styles)
                        || self.row_cut_consumes_all_ordinary_units(table, row, cut, styles))
            })
    }
}
