//! 원본 첫 개체 상자가 본문 아래를 닫으면 후속 저장 쪽 컷도 같은 물리 프레임을 소유한다.

use super::{LayoutEngine, ResolvedStyleSet};
use crate::model::{control::Control, paragraph::Paragraph, shape::VertAlign, table::Table};

impl LayoutEngine {
    /// 물리 끝 상자를 복원할 때 컷 뒤의 저장 쪽을 여는 유닛 앞 전진량을 읽는다.
    /// 쪽에 글을 더 담기 위해 빼는 예산용 trim과는 별개다.
    pub(in crate::renderer::layout) fn stored_page_break_closing_advance(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> f64 {
        self.indexed_row_cut_cell_order(table, row)
            .iter()
            .zip(cut)
            .filter_map(|(&index, &end)| {
                let cell = &table.cells[index];
                let units = self.cell_units(cell, table, styles);
                let next = units.get(end)?;
                let closing = units.get(end.checked_sub(1)?)?;
                (next.page_frame_reset_before
                    && !closing.reflowed_line_slot
                    && closing.nested_row.is_none()
                    && closing.vis_start < closing.vis_end)
                    .then_some(closing.following_line_advance)
            })
            .fold(0.0, f64::max)
    }

    /// 실제 병합 종료 컷이 다음 저장 쪽을 열면 앞 조각도 독립된 정렬 상자다.
    /// 본문 프레임 소유 확인은 호출자가 공유하며, 여기서는 같은 실제 유닛을 읽는다.
    pub(in crate::renderer::layout) fn original_restart_span_cut_owns_alignment(
        &self,
        table: &Table,
        cell: &crate::model::table::Cell,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let units = self.cell_units(cell, table, styles);
        cell.row_span > 1
            && end > 0
            && end < units.len()
            && self
                .native_multirow_saved_reset_frame_cut(table, cell, &units, end, styles)
                .is_some()
    }

    /// 컷 인덱스가 모든 일반 소유자의 끝에 있는가. 남은 내용이 큰 예산에
    /// 들어가는 것과 이미 모든 유닛을 소비한 것은 서로 다른 상태다.
    pub(crate) fn row_cut_consumes_all_ordinary_units(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let owners = Self::row_cut_cell_order(table, row);
        !owners.is_empty()
            && owners.len() == cut.len()
            && owners.iter().zip(cut).all(|(&index, &end)| {
                end == self.cell_units(&table.cells[index], table, styles).len()
            })
    }

    /// 실제 일반 컷과 걸침 컷이 소유하는 원본 쪽 재시작을 대조한다.
    /// 처음부터0인 줄 하나로 쪽을 추측하지 않으며, 완료 셀의 빈 높이와
    /// 다음 쪽에 남은 병합 셀의 유닛을 별도로 확인한다.
    pub(crate) fn row_cut_closes_original_restart_frame(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        row_heights: &[f64],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let owners = Self::row_cut_cell_order(table, row);
        if owners.is_empty() || owners.len() != cut.len() || row >= row_heights.len() {
            return false;
        }
        let mut unfinished = 0;
        let mut advances_after_restart = false;
        for (index, &cell_index) in owners.iter().enumerate() {
            let cell = &table.cells[cell_index];
            let units = self.cell_units(cell, table, styles);
            let end = cut[index];
            if end > units.len() {
                return false;
            }
            if end == units.len() {
                continue;
            }
            unfinished += 1;
            // 첫 줄의 공동0→0 슬롯만 이 경로가 소유한다. 이후 양수
            // 되감김은 기존 공동 프레임 계약에서 판정한다.
            let lines: Vec<_> = cell
                .paragraphs
                .iter()
                .flat_map(|para| para.line_segs.iter().map(move |line| (para, line)))
                .collect();
            if end != 1
                || units[0].para_idx != 0
                || units[0].vis_start != 0
                || units[0].vis_end != 1
                || lines.len() < 2
                || lines[..2].iter().any(|(para, line)| {
                    !para.controls.is_empty()
                        || line.vertical_pos != 0
                        || line.line_height <= 0
                        || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            != 0
                })
            {
                return false;
            }
            // 다음 실제 유닛이 바로 두 번째 저장 줄을 소유해야 한다.
            let next = &units[end];
            let Some(next_line) = cell
                .paragraphs
                .get(next.para_idx)
                .and_then(|para| para.line_segs.get(next.vis_start))
            else {
                return false;
            };
            if !std::ptr::eq(next_line, lines[1].1) {
                return false;
            }
            advances_after_restart |= lines.get(2).is_some_and(|(para, line)| {
                para.controls.is_empty()
                    && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && i64::from(line.vertical_pos)
                        == i64::from(next_line.line_height)
                            + i64::from(next_line.line_spacing.max(0))
            });
        }
        let mut spanning_restart = false;
        for cell in table.cells.iter().filter(|cell| {
            let first = usize::from(cell.row);
            first <= row && row + 1 < first + usize::from(cell.row_span)
        }) {
            let first = usize::from(cell.row);
            let physical = row_heights[first..=row].iter().sum::<f64>()
                + crate::renderer::hwpunit_to_px(table.cell_spacing as i32, self.dpi)
                    * (row - first) as f64;
            let (_, end) = self.rowbreak_straddle_cut_units(
                table,
                cell,
                0,
                row + 1,
                &[],
                false,
                None,
                cut,
                false,
                None,
                physical,
                row_heights,
                &[],
                styles,
            );
            let units = self.cell_units(cell, table, styles);
            if end == units.len() {
                continue;
            }
            if self
                .native_multirow_saved_reset_frame_cut(table, cell, &units, end, styles)
                .is_none()
            {
                return false;
            }
            spanning_restart = true;
        }
        // 미소비 소유자가 하나여도 같은 셀의0→0 뒤 정상 사다리가
        // 이어지면 실제 저장 쪽 재시작이다. 완료 소유자의 수는 쪽
        // 프레임을 줄이지 않으며, 양수 reset의 공동 계약과 구분한다.
        (unfinished > 0 && advances_after_restart) || (unfinished == 0 && spanning_restart)
    }

    /// 저장 호스트·개체 높이로 첫 본문 프레임의 종료를 독립적으로 확인한다.
    /// 호스트 앵커에서 닫히는 상자와 본문 크기로 선언된 뷰포트를 구분한다.
    /// 호출자는 이어받는 조각에만 사용한다. 첫 앵커와 개체 오프셋은 이미 소비됐어도
    /// 선언 뷰포트의 상하 여백과 기존 하단 inset은 다음 본문에 남는다.
    /// 내용 높이 또는 현재 출력 좌표를 증거로 쓰지 않는다. 한컴의 정수 HU
    /// 저장 반올림 두 단위만 허용하며, 편집·재조판한 원본에는 적용하지 않는다.
    pub(crate) fn original_body_closed_table_frame(
        &self,
        host: &Paragraph,
        table: &Table,
        body_height: f64,
    ) -> bool {
        self.original_body_closed_table_bottom(host, table, body_height)
            .is_some()
    }

    /// 원본 앵커가 증언한 종료선을 예약과 실제 조각에 함께 전달한다.
    /// 바깥 아래 경계와 추가 100HU가 있는 기존 프레임을 혼동하지 않는다.
    pub(crate) fn original_body_closed_table_bottom(
        &self,
        host: &Paragraph,
        table: &Table,
        body_height: f64,
    ) -> Option<f64> {
        let profile = self.profile.get();
        let [line] = host.line_segs.as_slice() else {
            return None;
        };
        // 다른 표나 안쪽 표를 편집한 세션에서도 이 표 칸의 저장 줄과 첫 상자는 그대로다.
        // 이 표의 칸 줄을 다시 지었을 때만 원본 종료선을 버린다.
        if !profile.hwp5_stored_pagination_layout()
            || host.stored_text_partition_is_dirty()
            || host.cell_format_vpos_dirty
            || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.vertical_pos < 0
            || line.line_height <= 0
            || !body_height.is_finite()
            || body_height <= 0.0
            || table.common.treat_as_char
            || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            || !table.common.flow_with_text
            || table.common.allow_overlap
            || table.common.vert_align != VertAlign::Top
            || table.common.height == 0
            || table.common.height > i32::MAX as u32
            || table.row_count <= 1
            || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
            || table.caption.is_some()
            // 셀 글줄의 관측 정규화와 원본 호스트의 물리 종료선은 별도 소유다.
            // 명시적 전체 편집·출처 미확정 재조판은 종전대로 프레임을 무효화한다.
            || self
                .render_normalization
                .borrow()
                .table_frame_reflowed_without_cell_scope(table)
            || table.cells.iter().any(|cell| {
                cell.dirty_flag
                    || cell.paragraphs.iter().any(|para| {
                        para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty
                            || (profile.session_edited() && para.cell_lines_edited)
                    })
            })
        {
            return None;
        }
        let stored_bottom = i64::from(line.vertical_pos)
            + i64::from(table.common.vertical_offset as i32)
            + i64::from(table.outer_margin_top)
            + i64::from(table.common.height);
        let outer_bottom = body_height
            - crate::renderer::hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi);
        let outer_bottom_hu = (outer_bottom * 7200.0 / self.dpi).round() as i64;
        let empty_host = !super::super::para_has_non_whitespace_text(host);
        let single_table_owner = host
            .controls
            .iter()
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
            == 1
            && host.controls.iter().all(|control| {
                matches!(control, Control::Table(_))
                    || crate::renderer::composer::control_is_width_neutral_marker(control)
            });
        // 제목 글줄과 설정 메타데이터는 표의 독립 앵커를 지우지 않는다.
        // 원본 offset이 제목의 잉크와 뒤 간격 이후를 가리킬 때만 같은 닫힘을 인증한다.
        let table_offset = i64::from(table.common.vertical_offset as i32);
        let host_advance = i64::from(line.line_height) + i64::from(line.line_spacing.max(0));
        let original_single_host =
            single_table_owner && table_offset >= 0 && (empty_host || table_offset >= host_advance);
        if original_single_host && (stored_bottom - outer_bottom_hu).abs() <= 2 {
            return Some(outer_bottom);
        }
        let frame_bottom = crate::renderer::float_placement::single_cell_page_fragment_bottom(
            table,
            body_height,
            self.dpi,
        );
        let frame_bottom_hu = (frame_bottom * 7200.0 / self.dpi).round() as i64;
        let anchored_frame = original_single_host && (stored_bottom - frame_bottom_hu).abs() <= 2;
        // 같은 호스트의 흐름 표는 각자 독립된 개체 상자를 갖는다. 앵커의 첫 위치나
        // 형제 개수로 본문 뷰포트를 부정하지 않으며, 다른 개체·겹침은 추정하지 않는다.
        let flow_table_host = empty_host
            && !host.controls.is_empty()
            && host.controls.iter().all(|control| {
                matches!(control, Control::Table(peer)
                    if !peer.common.treat_as_char
                        && crate::renderer::float_placement::is_para_topbottom_float(&peer.common)
                        && peer.common.flow_with_text
                        && !peer.common.allow_overlap)
            });
        let declared_frame = i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom)
            + i64::from(
                crate::renderer::float_placement::SINGLE_CELL_PAGE_FRAGMENT_BOTTOM_INSET_HU,
            );
        let body_hu = (body_height * 7200.0 / self.dpi).round() as i64;
        (anchored_frame || (flow_table_host && (declared_frame - body_hu).abs() <= 2))
            .then_some(frame_bottom)
    }

    /// 칸 선언이 본문을 조금 넘지만 글은 모두 들어간 한 칸 표의 물리 행 높이(px).
    ///
    /// 한/글은 쪽 경계에서 나누는 표를 본문 아래 − 바깥 여백 − 100HU 에서 닫고 그 높이를 개체
    /// 높이로 저장한다. 넘친 몫은 빈 높이뿐이라 이어지는 조각이 없고, 세로 가운데 정렬도 닫힌
    /// 상자에서 한다(문서 #788 2쪽: 칸 45824HU, 개체 45541HU, 인쇄 상자 607.2px).
    pub(super) fn body_closed_single_row_height(&self, table: &Table) -> Option<f64> {
        let [cell] = table.cells.as_slice() else {
            return None;
        };
        let body_height = self.current_body_area.get().3;
        let declared = i32::try_from(table.common.height).ok()?;
        let cell_height = i32::try_from(cell.height).ok()?;
        let outer = i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom);
        if !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || cell.dirty_flag
            || cell.text_direction != 0
            || table.row_count != 1
            || table.caption.is_some()
            || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
            || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            || table.common.vertical_offset != 0
            || declared <= 0
            || declared >= cell_height
            || body_height <= 0.0
            || crate::renderer::hwpunit_to_px(cell_height.checked_add(outer)?, self.dpi)
                <= body_height
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
        {
            return None;
        }
        let bottom = crate::renderer::float_placement::single_cell_page_fragment_bottom(
            table,
            body_height,
            self.dpi,
        );
        let closed = crate::renderer::hwpunit_to_px(
            i32::from(table.outer_margin_top).checked_add(declared)?,
            self.dpi,
        );
        if (closed - bottom).abs() > crate::renderer::hwpunit_to_px(2, self.dpi) {
            return None;
        }
        let mut end = 0;
        for line in cell.paragraphs.iter().flat_map(|para| &para.line_segs) {
            if line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
                || line.vertical_pos < end
            {
                return None;
            }
            end = line.vertical_pos.checked_add(line.line_height)?;
        }
        (end.checked_add(cell.effective_vertical_padding_hu(&table.padding))? <= declared)
            .then(|| crate::renderer::hwpunit_to_px(declared, self.dpi))
    }

    /// 한 칸이 소유한 자식 표의 첫 선언 상자가 이 컷의 마지막 행에서 닫힌다.
    /// 자식 행을 추가로 받지 않고, 부모 본문 상자의 남은 공간만 예약한다.
    pub(in crate::renderer) fn row_cut_closes_original_nested_object_frame(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let owners = Self::row_cut_cell_order(table, row);
        let ([index], [end]) = (owners.as_slice(), cut) else {
            return false;
        };
        let cell = &table.cells[*index];
        let [para] = cell.paragraphs.as_slice() else {
            return false;
        };
        let [Control::Table(child)] = para.controls.as_slice() else {
            return false;
        };
        if !para.text.trim().is_empty()
            || child.common.treat_as_char
            || !crate::renderer::float_placement::is_para_topbottom_float(&child.common)
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return false;
        }
        let units = self.cell_units(cell, table, styles);
        let Some(prefix) = units.get(..*end).filter(|_| *end < units.len()) else {
            return false;
        };
        Self::nested_row_projection_cut(prefix).is_some_and(|child_cut| {
            child_cut.start_row == 0
                && child_cut.start_cut.is_empty()
                && child_cut.end_cut.is_empty()
                && self.stored_object_frame_row_count(child) == Some(child_cut.end_row)
        })
    }

    /// 미소비 셀 모두가 같은 원본 쪽 경계에서 끝나는지 확인한다.
    /// 완료 셀과 미소비 셀을 구분하며 한 셀의 로컬 reset으로 전체 행을 늘리지 않는다.
    pub(crate) fn row_cut_closes_shared_original_frame(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        if self.row_cut_closes_original_nested_object_frame(table, row, cut, styles) {
            return true;
        }
        if table.cells.iter().any(|cell| {
            cell.row_span > 1
                && usize::from(cell.row) <= row
                && row < usize::from(cell.row) + usize::from(cell.row_span)
        }) {
            return false;
        }
        self.ordinary_cells_close_shared_original_frame(table, row, cut, styles)
    }

    /// 병합 셀에 이번 컷의 미소비 내용이 없고 일반 셀들이 같은 원본
    /// 재시작을 소유하면 일반 행의 선언 상자를 독립적으로 보존한다.
    pub(crate) fn stored_span_free_restart_row_height(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        carried: &[crate::renderer::pagination::StraddleCellCarry],
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let (ordinary, spans): (Vec<_>, Vec<_>) = table
            .cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| {
                let first = usize::from(cell.row);
                first <= row && row < first + usize::from(cell.row_span)
            })
            .partition(|(_, cell)| cell.row_span == 1);
        let height = ordinary.first()?.1.height;
        if height == 0
            || height > i32::MAX as u32
            || spans.is_empty()
            || ordinary.iter().any(|(_, cell)| {
                cell.height != height || !self.stored_body_text_cell_frame(table, cell)
            })
            || spans.iter().any(|&(index, cell)| {
                let vacant = if usize::from(cell.row) == row {
                    cell.paragraphs
                        .iter()
                        .all(|para| para.text.trim().is_empty() && para.controls.is_empty())
                } else {
                    carried.iter().any(|entry| {
                        entry.cell_index == index
                            && entry.accepted_physical_height.is_some()
                            && entry.next_unit == Some(self.cell_units(cell, table, styles).len())
                    })
                };
                !vacant || !self.stored_body_text_cell_frame(table, cell)
            })
            || !self.ordinary_cells_close_shared_original_frame(table, row, cut, styles)
        {
            return None;
        }
        Some(crate::renderer::hwpunit_to_px(height as i32, self.dpi))
    }

    fn ordinary_cells_close_shared_original_frame(
        &self,
        table: &Table,
        row: usize,
        cut: &[usize],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let owners = Self::row_cut_cell_order(table, row);
        if owners.is_empty() || owners.len() != cut.len() {
            return false;
        }
        let mut unfinished = 0;
        for (index, cell_index) in owners.into_iter().enumerate() {
            let cell = &table.cells[cell_index];
            let units = self.cell_units(cell, table, styles);
            let end = cut[index];
            if end > units.len() {
                return false;
            }
            if end == units.len() {
                continue;
            }
            unfinished += 1;
            let certified = self
                .native_multirow_saved_reset_frame_cut(table, cell, &units, end, styles)
                .is_some();
            if certified {
                continue;
            }
            let Some(previous) = end.checked_sub(1).and_then(|i| units.get(i)) else {
                return false;
            };
            let next = &units[end];
            let Some(before_para) = cell.paragraphs.get(previous.para_idx) else {
                return false;
            };
            let Some(after_para) = cell.paragraphs.get(next.para_idx) else {
                return false;
            };
            let before = if previous.empty_spacer {
                before_para.line_segs.last()
            } else {
                previous
                    .vis_end
                    .checked_sub(1)
                    .and_then(|i| before_para.line_segs.get(i))
            };
            let after = if next.empty_spacer {
                after_para.line_segs.first()
            } else {
                after_para.line_segs.get(next.vis_start)
            };
            let (Some(before), Some(after)) = (before, after) else {
                return false;
            };
            // 종료 간격의 개별 술어는 같은 높이의 줄을 요구할 수 있다. 본문
            // 프레임의 공동 종료는 각 셀의 실제 컷을 대조하며 글꼴 높이를 같다고
            // 가정하지 않는다. 줄 상자 밖의 상자를 가진 개체 문단의 로컬 재시작은 이
            // 증거에 포함하지 않는다. 글자처럼 취급하는 개체는 저장 줄 상자가 품는다.
            if !crate::renderer::cell_paragraph_is_line_box_owned(before_para)
                || !crate::renderer::cell_paragraph_is_line_box_owned(after_para)
                || (before.tag | after.tag)
                    & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                    != 0
                || before.vertical_pos <= 0
                || after.vertical_pos != 0
                || next.para_idx < previous.para_idx
                || (next.para_idx == previous.para_idx && previous.vis_end != next.vis_start)
                || (next.para_idx != previous.para_idx
                    && !previous.empty_spacer
                    && previous.vis_end != before_para.line_segs.len())
            {
                return false;
            }
        }
        // 이미 완료한 셀은 다음 쪽의 공동 소유자가 아니다. 한 셀의 정상 쪽
        // 재시작은 내용 종료를 증명해도 빈 띠를 포함한 행 전체 종료를 증명하지
        // 않는다. 실제 미소비 소유자 둘 이상이 같은 종료 컷을 공유해야 한다.
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            eprintln!(
                "SOURCE_BODY_FRAME_OWNERS: row={} cut={:?} unfinished={}",
                row, cut, unfinished
            );
        }
        unfinished > 1
    }
}
