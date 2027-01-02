//! 저장 종료 호스트를 실제 수용 유닛의 물리 흐름으로 배치한다.

use super::{LayoutEngine, ResolvedStyleSet};
use crate::model::{
    control::Control,
    table::{Cell, Table},
};
use crate::renderer::float_placement::{
    stored_nested_host_closes_after_previous_line, stored_nested_terminal_host_line_height_hu,
};

#[derive(Clone, Copy)]
pub(in crate::renderer::layout) enum StoredNestedHostFlow {
    /// 표 본체 뒤의 호스트 줄까지 온전한 원자 유닛 구간을 소유한다.
    BeforeLine { height: f64 },
    /// 마지막 중첩 표의 뒤 줄이다. 부분 컷에서도 줄을 표 시작점으로 쓰지 않는다.
    TerminalLine,
}

/// 쪽을 넘은 표의 마지막 쪽 프레임.
struct StoredLastFrame {
    /// 마지막 줄의 아래끝(HU).
    end: i32,
    /// 되감긴 줄이 프레임의 첫 내용이다. 바로 앞 문단이 표·그림을 품으면 그 개체의 나머지가
    /// 새 쪽을 먼저 차지할 수 있으므로, 되감긴 줄부터 센 높이는 프레임 전체가 아니다.
    opens_with_line: bool,
}

/// 저장 줄이 표 안에서 쪽을 넘긴(되감긴) 칸이 있으면, 마지막 쪽 프레임을 돌려준다.
fn stored_last_frame(table: &Table) -> Option<StoredLastFrame> {
    use crate::model::paragraph::LineSeg;
    table
        .cells
        .iter()
        .filter_map(|cell| {
            let mut previous: Option<&LineSeg> = None;
            let mut frame: Option<StoredLastFrame> = None;
            for (index, para) in cell.paragraphs.iter().enumerate() {
                for (line_index, line) in para.line_segs.iter().enumerate() {
                    if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.vertical_pos < 0
                    {
                        return None;
                    }
                    let end = line.vertical_pos.saturating_add(line.line_height);
                    if previous.is_some_and(|prev| line.vertical_pos < prev.vertical_pos) {
                        frame = Some(StoredLastFrame {
                            end,
                            opens_with_line: line_index > 0
                                || index.checked_sub(1).is_some_and(|before| {
                                    crate::renderer::cell_paragraph_has_only_text_metadata(
                                        &cell.paragraphs[before],
                                    )
                                }),
                        });
                    } else if let Some(frame) = frame.as_mut() {
                        frame.end = end;
                    }
                    previous = Some(line);
                }
            }
            frame
        })
        .max_by_key(|frame| frame.end)
}

/// 필드·단 정의 같은 표식을 빼고 문단이 가진 하나뿐인 표.
fn sole_table(para: &crate::model::paragraph::Paragraph) -> Option<&Table> {
    let mut objects = para
        .controls
        .iter()
        .filter(|control| !crate::renderer::cell_control_is_text_metadata(control));
    match (objects.next(), objects.next()) {
        (Some(Control::Table(child)), None) => Some(child),
        _ => None,
    }
}

impl LayoutEngine {
    /// 자식 표가 새 쪽에서 시작하더라도 그 host의 저장 줄은 앞쪽 프레임을 닫는다.
    /// 부모의 수용된 행 상자 안에서 앞쪽 선택 글줄의 정렬 높이를 반환한다.
    pub(in crate::renderer::layout) fn stored_frame_before_nested_block_content_height(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        start: usize,
        end: usize,
    ) -> Option<f64> {
        use crate::model::{paragraph::LineSeg, table::VerticalAlign};
        if start == 0
            || start >= end
            || cell.dirty_flag
            || cell.vertical_align != VerticalAlign::Center
            || !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
        {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        let first = units.get(start)?;
        let last = units.get(end - 1)?;
        let next = units.get(end)?;
        let child_cut = next.nested_table_fragment.as_ref()?;
        if !first.page_frame_reset_before
            || !last.empty_spacer
            || next.nested_row != Some(0)
            || child_cut.start_cut.iter().any(|&cut| cut != 0)
            || units[start + 1..end].iter().any(|unit| {
                unit.reflowed_line_slot
                    || unit.page_frame_reset_before
                    || unit.nested_row.is_some()
                    || unit.mixed_nested_fragment
            })
        {
            return None;
        }
        let first_para = cell.paragraphs.get(first.para_idx)?;
        let first_line = first_para.line_segs.get(first.vis_start)?;
        let last_para = cell.paragraphs.get(last.para_idx)?;
        let previous = last_para.line_segs.get(last.vis_start)?;
        let host = cell.paragraphs.get(next.para_idx)?;
        let [Control::Table(child)] = host.controls.as_slice() else {
            return None;
        };
        let [closing] = host.line_segs.as_slice() else {
            return None;
        };
        if [first_para, last_para, host]
            .into_iter()
            .any(|para| para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty)
            || !host.text.trim().is_empty()
            || !crate::renderer::float_placement::is_para_topbottom_float(&child.common)
            || child.common.treat_as_char
            || [first_line, previous, closing].into_iter().any(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || line.vertical_pos < 0
                    || line.line_height <= 0
            })
        {
            return None;
        }
        let previous_end = previous
            .vertical_pos
            .checked_add(previous.line_height)?
            .checked_add(previous.line_spacing)?;
        if previous_end != closing.vertical_pos {
            return None;
        }
        let extent = closing
            .vertical_pos
            .checked_add(closing.line_height)?
            .checked_sub(first_line.vertical_pos)?;
        (extent > 0).then(|| crate::renderer::hwpunit_to_px(extent, self.dpi))
    }

    /// 자식 표가 새 쪽에서 차지한 상자를 뒤의 원본 빈 줄이 닫는다.
    /// 호스트의 저장 줄은 앞쪽에 있으므로, 빈 줄과 비교해 쪽 경계를 다시 만들지 않는다.
    pub(super) fn stored_nested_block_closing_line<'a>(
        &self,
        cell: &'a Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        index: usize,
    ) -> Option<&'a crate::model::paragraph::LineSeg> {
        use crate::model::paragraph::{ColumnBreakType, LineSeg};
        let [before, host, closing, restart] = cell
            .paragraphs
            .get(index.checked_sub(2)?..=index.checked_add(1)?)?
        else {
            return None;
        };
        let [Control::Table(child)] = host.controls.as_slice() else {
            return None;
        };
        if cell.dirty_flag
            || !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || [before, host, closing, restart].iter().any(|para| {
                para.column_type != ColumnBreakType::None
                    || para.stored_text_partition_is_dirty()
                    || para.cell_format_vpos_dirty
            })
            || !before.text.is_empty()
            || !before.controls.is_empty()
            || !host.text.is_empty()
            || !closing.text.is_empty()
            || !closing.controls.is_empty()
            || restart.text.trim().is_empty()
            || !restart.controls.is_empty()
            || !crate::renderer::float_placement::is_para_topbottom_float(&child.common)
            || !child.common.flow_with_text
            || crate::renderer::float_placement::signed_hwpunit(child.common.vertical_offset) <= 0
            || child.caption.is_some()
            || self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return None;
        }
        let [before_line] = before.line_segs.as_slice() else {
            return None;
        };
        let [host_line] = host.line_segs.as_slice() else {
            return None;
        };
        let [line] = closing.line_segs.as_slice() else {
            return None;
        };
        let restart_line = restart.line_segs.first()?;
        if [
            (before, before_line),
            (host, host_line),
            (closing, line),
            (restart, restart_line),
        ]
        .iter()
        .any(|(para, seg)| {
            seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || seg.vertical_pos < 0
                || seg.line_height <= 0
                || seg.line_spacing < 0
                || para
                    .source_line_seg_vertical_pos
                    .as_ref()
                    .is_some_and(|saved| saved.first() != Some(&seg.vertical_pos))
        }) || restart_line.vertical_pos != 0
            || line.vertical_pos <= 0
            || line.vertical_pos >= host_line.vertical_pos
            || before_line
                .vertical_pos
                .checked_add(before_line.line_height)?
                .checked_add(before_line.line_spacing)?
                != host_line.vertical_pos
        {
            return None;
        }
        let body =
            crate::renderer::px_to_hwpunit(self.nested_table_body_height(child, styles), self.dpi);
        (u32::try_from(body).ok()? == child.common.height
            && body
                .checked_add(i32::from(child.outer_margin_top))?
                .checked_add(i32::from(child.outer_margin_bottom))?
                == line.vertical_pos)
            .then_some(line)
    }

    /// 빈 문단에 매인 자리차지 표가 저장 쪽 안에서 시작해 다음 쪽까지 이어지는지 확인한다.
    /// 호스트 줄은 앞 문단에 이어지고, 다음 문단의 줄은 새 쪽 원점 쪽으로 되감긴다.
    pub(super) fn stored_float_continues_past_frame(
        &self,
        cell: &Cell,
        index: usize,
        child: &Table,
    ) -> bool {
        use crate::model::paragraph::LineSeg;
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || cell.dirty_flag
            || !crate::renderer::float_placement::is_para_topbottom_float(&child.common)
        {
            return false;
        }
        let Some([before, host, next]) = index
            .checked_sub(1)
            .and_then(|start| cell.paragraphs.get(start..=index + 1))
        else {
            return false;
        };
        let (Some(previous), [line], Some(successor)) = (
            before.line_segs.last(),
            host.line_segs.as_slice(),
            next.line_segs.first(),
        ) else {
            return false;
        };
        // 표가 통째로 새 쪽을 열었으면 다음 줄이 바깥여백을 품은 표 전체 높이에 놓인다.
        // 그 쪽의 표는 위끝에서 시작하고 호스트 줄에서 잰 간격을 갖지 않는다.
        let whole = i64::from(child.common.height)
            + i64::from(child.outer_margin_top)
            + i64::from(child.outer_margin_bottom);
        host.text.trim().is_empty()
            && [before, host, next]
                .into_iter()
                .all(|para| !para.stored_text_partition_is_dirty() && !para.cell_format_vpos_dirty)
            && [previous, line, successor].into_iter().all(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.vertical_pos >= 0
            })
            && line.vertical_pos > previous.vertical_pos
            && successor.vertical_pos > 0
            && successor.vertical_pos < line.vertical_pos
            && i64::from(successor.vertical_pos) < whole
    }

    /// 앞 문단의 자식 표가 스스로 쪽을 넘었고, 이 문단이 그 자식의 마지막 쪽 조각 아래에
    /// 이어지는지 확인한다.
    ///
    /// 호스트의 저장 줄은 자식이 시작한 쪽에 남으므로 다음 문단의 좌표는 되감긴다. 그 쪽
    /// 경계는 자식 표 안의 되감김이 이미 소유한다. 다음 문단이 자식의 마지막 프레임 끝보다
    /// 아래에 있으면 두 내용은 같은 쪽에 있고, 자식 끝보다 앞이면 새 쪽의 경계다.
    pub(super) fn stored_successor_follows_split_child(&self, cell: &Cell, index: usize) -> bool {
        let Some([host, next]) = index
            .checked_sub(1)
            .and_then(|start| cell.paragraphs.get(start..=index))
        else {
            return false;
        };
        let Some(child) = sole_table(host) else {
            return false;
        };
        let Some(next_line) = next.line_segs.first() else {
            return false;
        };
        host.text.trim().is_empty()
            && !child.common.treat_as_char
            && !host.stored_text_partition_is_dirty()
            && !next.stored_text_partition_is_dirty()
            && !self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
            && stored_last_frame(child).is_some_and(|frame| next_line.vertical_pos >= frame.end)
    }

    /// 이 문단의 첫 저장 줄이 자기 자리차지 자식 표의 마지막 쪽 조각 바로 아래에 있는지 확인한다.
    ///
    /// 한/글은 행 사이에서 갈린 자식 표의 개체 높이로 첫 조각만 저장하고, 표 아래로 밀린 호스트
    /// 줄은 새 쪽 원점에서 「바깥 위 여백 + 남은 행 + 바깥 아래 여백」만큼 내려 적는다. 앞 문단보다
    /// 되감긴 좌표의 쪽 경계는 자식의 행 경계가 이미 소유하므로, 표 앞에서 쪽을 넘긴 증거가
    /// 아니다. 두 조각의 합이 원본 행 높이와 정확히 맞을 때만 인증한다.
    pub(super) fn stored_host_line_closes_own_split_child(
        &self,
        cell: &Cell,
        index: usize,
    ) -> bool {
        use crate::model::paragraph::LineSeg;
        let profile = self.profile.get();
        let Some(host) = cell.paragraphs.get(index).filter(|_| index > 0) else {
            return false;
        };
        let Some((child, line)) = sole_table(host).zip(host.line_segs.first()) else {
            return false;
        };
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || !host.text.trim().is_empty()
            || host.stored_text_partition_is_dirty()
            || host.cell_format_vpos_dirty
            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || !crate::renderer::float_placement::is_para_topbottom_float(&child.common)
            || child.caption.is_some()
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return false;
        }
        let Some(split) = self.stored_object_frame_row_count(child) else {
            return false;
        };
        let rows = child.get_raw_row_heights();
        let Some(rest) = rows.get(split..).filter(|rest| {
            !rest.is_empty()
                && rest
                    .iter()
                    .all(|&height| height > 0 && height <= i32::MAX as u32)
        }) else {
            return false;
        };
        let closing = rest.iter().map(|&height| i64::from(height)).sum::<i64>()
            + i64::from(child.cell_spacing) * (rest.len() as i64 - 1)
            + i64::from(child.outer_margin_top)
            + i64::from(child.outer_margin_bottom);
        i64::from(line.vertical_pos) == closing
    }

    /// 칸 안의 한 칸짜리 자식 표가 쪽에서 갈려 첫 조각 높이만 저장했는지 확인한다.
    ///
    /// 자식의 개체 높이가 되감김 앞 줄 끝과 안 여백에서 정확히 닫히면 부모의 개체 높이도 첫
    /// 조각이다. 부모를 그 높이로 통째 수용하면 자식의 다음 쪽 내용이 앞쪽에 남는다.
    pub(crate) fn native_stored_table_has_split_child(&self, table: &Table) -> bool {
        self.profile.get().hwp5_stored_pagination_layout()
            && !self.profile.get().session_edited()
            && table
                .cells
                .iter()
                .filter(|cell| cell.row_span == 1 && !cell.dirty_flag)
                .flat_map(|cell| &cell.paragraphs)
                .filter(|para| para.text.trim().is_empty())
                .flat_map(|para| &para.controls)
                .any(|control| {
                    matches!(control, Control::Table(child)
                        if self.declared_nested_opening_frame_reset(child).is_some())
                })
    }

    /// 쪽을 넘은 자식 표의 마지막 조각 상자(HU).
    ///
    /// 이어받은 조각도 새 쪽에서 바깥 여백과 안 여백을 다시 연다. 다음 문단의 저장 줄이
    /// 「마지막 줄 끝 + 안 여백 + 바깥 여백」과 정확히 같을 때만 그 합을 상자 높이로 인증한다.
    pub(super) fn stored_split_child_closing_frame_hu(
        &self,
        cell: &Cell,
        host_index: usize,
        child: &Table,
    ) -> Option<i32> {
        if !self.stored_successor_follows_split_child(cell, host_index + 1) {
            return None;
        }
        let [child_cell] = child.cells.as_slice() else {
            return None;
        };
        let last_frame = stored_last_frame(child).filter(|frame| frame.opens_with_line)?;
        let padding = child_cell.effective_padding(&child.padding);
        let frame = [
            padding.top,
            padding.bottom,
            child.outer_margin_top,
            child.outer_margin_bottom,
        ]
        .into_iter()
        .try_fold(last_frame.end, |end, band| end.checked_add(i32::from(band)))?;
        let next = cell.paragraphs.get(host_index + 1)?.line_segs.first()?;
        (next.vertical_pos == frame).then_some(frame)
    }

    /// 이 문단의 저장 줄이 앞 문단의 쪽을 넘은 자식 상자 끝과 정확히 같은지 확인한다.
    /// 그 좌표에는 문단 앞 간격이 들어 있지 않으므로 측정과 배치가 모두 더하지 않는다.
    pub(in crate::renderer::layout) fn stored_split_child_owns_successor_spacing(
        &self,
        cell: &Cell,
        index: usize,
    ) -> bool {
        index
            .checked_sub(1)
            .and_then(|host| Some((host, sole_table(cell.paragraphs.get(host)?)?)))
            .is_some_and(|(host, child)| {
                self.stored_split_child_closing_frame_hu(cell, host, child)
                    .is_some()
            })
    }

    /// 선언 높이가 내용보다 큰 중첩 행이 저장 쪽 경계에서 한 번 갈렸을 때, 새 쪽에 남은 행
    /// 높이(px)를 돌려준다. 뒤 문단의 저장 줄은 새 쪽 원점에서 「바깥 위 여백 + 남은 행 + 뒤 행들 +
    /// 바깥 아래 여백」만큼 내려와 있다. 앞뒤 조각이 저마다 자기 내용을 담을 때만 인증한다.
    pub(super) fn stored_split_row_remainder(
        &self,
        cell: &Cell,
        host_index: usize,
        child: &Table,
        row: usize,
        row_heights: &[f64],
        driver_units: &[super::CellUnit],
    ) -> Option<f64> {
        use crate::model::paragraph::LineSeg;
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || cell.dirty_flag
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
        {
            return None;
        }
        // 걸침 칸이 덮는 행은 앞 조각의 아래끝을 여러 행이 함께 정한다. 뒤 문단의 줄에서 뺀 몫을
        // 이 행 하나에 돌리지 않는다(oracle10k 03859 13쪽: 걸침 두 줄짜리 머리 칸).
        if child.cells.iter().any(|cell| {
            cell.row_span > 1
                && (usize::from(cell.row)..usize::from(cell.row) + usize::from(cell.row_span))
                    .contains(&row)
        }) {
            return None;
        }
        let mut boundaries = driver_units
            .iter()
            .enumerate()
            .filter(|(_, unit)| unit.hard_break_before)
            .map(|(index, _)| index);
        let boundary = boundaries.next().filter(|&index| index > 0)?;
        if boundaries.next().is_some() {
            return None;
        }
        let host = cell.paragraphs.get(host_index)?;
        let next = cell.paragraphs.get(host_index + 1)?;
        let line = next.line_segs.first()?;
        if sole_table(host).is_none()
            || [host, next]
                .into_iter()
                .any(|para| para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty)
            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.vertical_pos <= 0
        {
            return None;
        }
        let whole = *row_heights.get(row)?;
        let spacing = crate::renderer::hwpunit_to_px(i32::from(child.cell_spacing), self.dpi);
        let after: f64 = row_heights[row + 1..]
            .iter()
            .map(|height| height + spacing)
            .sum();
        let rest = crate::renderer::hwpunit_to_px(
            line.vertical_pos
                - i32::from(child.outer_margin_top)
                - i32::from(child.outer_margin_bottom),
            self.dpi,
        ) - after;
        let content = |units: &[super::CellUnit]| units.iter().map(|unit| unit.height).sum::<f64>();
        // 내용이 정한 행은 앞뒤 조각이 저마다 제 줄과 위아래 여백으로 닫힌다. 나눌 몫이 없다
        // (oracle10k 03111 1쪽: 선언 282, 저장 줄 높이로 정해진 행).
        let declared = child
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
            .map(|cell| crate::renderer::hwpunit_to_px(cell.height as i32, self.dpi))
            .fold(0.0, f64::max);
        if declared + 0.5 < whole {
            return None;
        }
        (rest + 0.02 >= content(&driver_units[boundary..])
            && whole - rest + 0.02 >= content(&driver_units[..boundary]))
        .then_some(rest)
    }

    /// 저장 쪽 경계에서 갈린 행의 앞 조각 높이(px). 행 전체 높이에서 새 쪽에 남은 높이를 뺀다.
    /// 컷이 그 행의 첫 유닛에서 시작해 정확히 저장 경계에서 끝날 때만 돌려준다.
    pub(in crate::renderer::layout) fn stored_split_row_opening_height(
        &self,
        cell: &Cell,
        host_index: usize,
        child: &Table,
        cut: &super::NestedTableCut,
        styles: &ResolvedStyleSet,
    ) -> Option<f64> {
        let row = cut.end_row.checked_sub(1)?;
        if cut.is_block_split
            || cut.start_cut_is_block
            || (cut.start_row == row && cut.start_cut.iter().any(|&unit| unit > 0))
        {
            return None;
        }
        let units: Vec<_> = Self::row_cut_cell_order(child, row)
            .into_iter()
            .map(|index| self.cell_units(&child.cells[index], child, styles))
            .collect();
        let total = |units: &[super::CellUnit]| units.iter().map(|unit| unit.height).sum::<f64>();
        let (slot, driver) = units
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| total(a).total_cmp(&total(b)))?;
        let boundary = driver.iter().position(|unit| unit.hard_break_before)?;
        if cut.end_cut.get(slot) != Some(&boundary) {
            return None;
        }
        let rows = self.resolve_row_heights(
            child,
            usize::from(child.col_count),
            usize::from(child.row_count),
            None,
            styles,
            true,
        );
        let rest = self.stored_split_row_remainder(cell, host_index, child, row, &rows, driver)?;
        Some(rows.get(row)? - rest)
    }

    /// 앞 문단의 자리차지 표가 저장 쪽 안에서 닫히고, 이 문단의 저장 첫 줄이 표의 바깥 상자
    /// 아래끝과 정확히 같은지 확인한다. 그 줄은 문단 앞 간격 없이 상자 바로 아래에서 시작한다.
    pub(super) fn stored_closed_float_owns_successor_spacing(
        &self,
        cell: &Cell,
        index: usize,
    ) -> bool {
        use crate::model::{paragraph::LineSeg, shape::VertAlign};
        use crate::renderer::float_placement::{is_para_topbottom_float, signed_hwpunit};
        let profile = self.profile.get();
        if !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || cell.dirty_flag
        {
            return false;
        }
        let Some([host, next]) = index
            .checked_sub(1)
            .and_then(|start| cell.paragraphs.get(start..=index))
        else {
            return false;
        };
        let (Some(child), [line], Some(successor)) = (
            sole_table(host),
            host.line_segs.as_slice(),
            next.line_segs.first(),
        ) else {
            return false;
        };
        let common = &child.common;
        let offset = signed_hwpunit(common.vertical_offset);
        host.text.trim().is_empty()
            && is_para_topbottom_float(common)
            && common.vert_align == VertAlign::Top
            && offset >= 0
            && child.caption.is_none()
            && [host, next]
                .into_iter()
                .all(|para| !para.stored_text_partition_is_dirty() && !para.cell_format_vpos_dirty)
            && [line, successor].into_iter().all(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0 && line.vertical_pos >= 0
            })
            && !self
                .render_normalization
                .borrow()
                .table_text_reflowed(child)
            && [
                offset,
                i32::from(child.outer_margin_top),
                signed_hwpunit(common.height),
                i32::from(child.outer_margin_bottom),
            ]
            .into_iter()
            .try_fold(line.vertical_pos, |end, band| end.checked_add(band))
            .is_some_and(|end| end > line.vertical_pos && end == successor.vertical_pos)
    }

    /// 선택한 유닛이 쪽을 넘은 자식 표의 마지막 저장 조각 전체일 때 그 조각이 부모 흐름에서
    /// 차지하는 높이(바깥 여백 포함). 행 높이와 뒤 문단·표의 배치가 같은 값을 쓴다.
    pub(super) fn stored_split_child_closing_height(
        &self,
        cell: &Cell,
        child: &Table,
        units: &[super::CellUnit],
        start: usize,
        end: usize,
        host_index: usize,
    ) -> Option<f64> {
        let first = (start..end.min(units.len())).find(|&i| units[i].para_idx == host_index)?;
        let closing = units[first..]
            .iter()
            .take_while(|unit| unit.para_idx == host_index)
            .count();
        if !units[first].stored_frame_break_before
            || first + closing > end
            || units[first + 1..first + closing]
                .iter()
                .any(|unit| unit.stored_frame_break_before)
        {
            return None;
        }
        self.stored_split_child_closing_frame_hu(cell, host_index, child)
            .map(|frame| crate::renderer::hwpunit_to_px(frame, self.dpi))
    }

    /// 표가 다음 쪽으로 넘어가도 그 표를 품은 빈 문단의 저장 줄은 앞쪽 상자에 남는다.
    /// 컷 바로 앞 줄 뒤에 그 줄이 더 차지하는 높이(앞 줄 간격 + 호스트 줄 높이)를 돌려준다.
    ///
    /// 앞 줄·호스트 줄·다음 문단의 저장 좌표가 「이어짐 → 되감김」을 함께 보일 때만 인증한다.
    pub(super) fn stored_host_line_before_moved_table(
        &self,
        cell: &Cell,
        table: &Table,
        units: &[super::CellUnit],
        start: usize,
        end: usize,
    ) -> Option<(i32, i32)> {
        use crate::model::paragraph::LineSeg;
        let profile = self.profile.get();
        if start >= end
            || cell.dirty_flag
            || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
            || profile.session_edited()
            || self
                .render_normalization
                .borrow()
                .cell_frame_reflowed(table, cell)
        {
            return None;
        }
        let last = units.get(end - 1)?;
        let next = units.get(end)?;
        if last.nested_row.is_some()
            || last.mixed_nested_fragment
            || last.reflowed_line_slot
            || next.nested_row != Some(0)
            || next.para_idx != last.para_idx + 1
            || next
                .nested_table_fragment
                .as_ref()
                .is_some_and(|cut| cut.start_cut.iter().any(|&unit| unit != 0))
        {
            return None;
        }
        let [previous_para, host, following] =
            cell.paragraphs.get(last.para_idx..last.para_idx + 3)?
        else {
            return None;
        };
        let child = sole_table(host)?;
        let [line] = host.line_segs.as_slice() else {
            return None;
        };
        let previous = previous_para.line_segs.last()?;
        let successor = following.line_segs.first()?;
        if last.vis_end != previous_para.line_segs.len()
            || !host.text.trim().is_empty()
            || child.common.treat_as_char
            || !crate::renderer::float_placement::is_para_topbottom_float(&child.common)
            || [previous_para, host, following]
                .into_iter()
                .any(|para| para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty)
            || [previous, line, successor].into_iter().any(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || line.vertical_pos < 0
                    || line.line_height <= 0
                    || line.line_spacing < 0
            })
            || previous
                .vertical_pos
                .checked_add(previous.line_height)?
                .checked_add(previous.line_spacing)?
                != line.vertical_pos
            || successor.vertical_pos >= line.vertical_pos
        {
            return None;
        }
        Some((previous.line_spacing, line.line_height))
    }

    /// 자식 첫 행부터 종료 빈 줄까지 선택한 컷의 호스트와 정렬 높이.
    pub(in crate::renderer::layout) fn stored_nested_block_cut_frame(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        units: &[super::CellUnit],
        start: usize,
        end: usize,
    ) -> Option<(usize, f64)> {
        let first = units.get(start)?;
        let last = units.get(end.checked_sub(1)?)?;
        let host = first.para_idx;
        if units.get(start.checked_sub(1)?)?.para_idx == host
            || first.nested_row != Some(0)
            || last.para_idx != host + 1
            || !last.owns_stored_closing_line
            || !units.get(end)?.page_frame_reset_before
        {
            return None;
        }
        let child_cut = first.nested_table_fragment.as_ref()?;
        if child_cut.start_cut.iter().any(|&offset| offset != 0) {
            return None;
        }
        let line = self.stored_nested_block_closing_line(cell, table, styles, last.para_idx)?;
        let extent = line.vertical_pos.checked_add(line.line_height)?;
        Some((host, crate::renderer::hwpunit_to_px(extent, self.dpi)))
    }

    pub(in crate::renderer::layout) fn stored_nested_host_physical_flow(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        para_index: usize,
        cut: Option<(usize, usize)>,
    ) -> Option<StoredNestedHostFlow> {
        if let Some(height) =
            self.block_following_host_flow_height(cell, table, styles, para_index, cut)
        {
            return Some(StoredNestedHostFlow::BeforeLine { height });
        }
        if cell.dirty_flag
            || self.profile.get().session_edited()
            || !(self.profile.get().hwp5_stored_pagination_layout()
                || self.profile.get().hwpx_stored_layout())
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
        {
            return None;
        }
        let para = cell.paragraphs.get(para_index)?;
        let [Control::Table(child)] = para.controls.as_slice() else {
            return None;
        };
        if self
            .render_normalization
            .borrow()
            .table_text_reflowed(child)
        {
            return None;
        }
        let body = self.nested_table_body_height(child, styles);
        if para_index + 1 == cell.paragraphs.len()
            && stored_nested_terminal_host_line_height_hu(para, child, body, self.dpi).is_some()
        {
            return Some(StoredNestedHostFlow::TerminalLine);
        }
        if !stored_nested_host_closes_after_previous_line(
            &cell.paragraphs,
            para_index,
            child,
            body,
            self.dpi,
        ) {
            return None;
        }
        let units = self.cell_units(cell, table, styles);
        let lo = units.iter().position(|u| u.para_idx == para_index)?;
        let hi = units.iter().rposition(|u| u.para_idx == para_index)? + 1;
        let (start, end) = cut.unwrap_or((0, units.len()));
        // 같은 조각이 선행 줄과 완결 호스트를 모두 소유해야 한다. 앞 문단이
        // 이전 조각에 있거나 자식 내용 컷을 품는 유닛이면 기존 이어받기 계약을 쓴다.
        if start >= lo
            || end < hi
            || units.get(lo.checked_sub(1)?)?.para_idx + 1 != para_index
            || units[lo..hi].iter().any(|u| {
                u.nested_row.is_some()
                    || u.mixed_nested_fragment
                    || u.non_inline_control_range.is_some()
                    || u.empty_spacer
            })
        {
            return None;
        }
        let height = units[lo..hi].iter().map(|u| u.height).sum::<f64>();
        (height.is_finite() && height > 0.0).then_some(StoredNestedHostFlow::BeforeLine { height })
    }
}
