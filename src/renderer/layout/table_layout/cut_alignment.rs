//! 선택된 중첩 표 컷의 잉크 점유와 다음 줄 전진을 구분한다.

use super::{CellUnit, Control, LayoutEngine, ResolvedStyleSet};

impl LayoutEngine {
    /// 글줄 범위에 표현되지 않는 중첩 표도 선택된 컷의 정렬 점유에 포함한다.
    pub(in crate::renderer::layout) fn nested_cell_cut_content_height(
        &self,
        cell: &crate::model::table::Cell,
        table: &crate::model::table::Table,
        styles: &ResolvedStyleSet,
        start: usize,
        end: usize,
    ) -> f64 {
        let units = self.cell_units(cell, table, styles);
        let lo = start.min(units.len());
        let window = &units[lo..end.clamp(lo, units.len())];
        if let Some(height) = self.continued_plain_child_frame_height(
            cell,
            &units,
            lo,
            lo + window.len(),
            styles,
            super::row_physical_band::CutHeight::Occupied,
        ) {
            return height;
        }
        if window.iter().any(|unit| {
            unit.mixed_nested_fragment
                || unit.nested_row.is_some()
                || unit.nested_table_fragment.is_some()
                || cell.paragraphs.get(unit.para_idx).is_some_and(|paragraph| {
                    paragraph
                        .controls
                        .iter()
                        .any(|control| matches!(control, Control::Table(_)))
                })
        }) {
            let trailing = self.nested_cut_terminal_line_spacing(
                table,
                cell,
                window,
                units.get(lo + window.len()),
            );
            window.iter().map(|unit| unit.height).sum::<f64>()
                + self.nested_continuation_header_height(cell, &units, lo, styles)
                - trailing.max(self.continued_cut_nested_atom_tail(
                    cell,
                    &units,
                    lo,
                    lo + window.len(),
                    styles,
                ))
                + self.mixed_nested_flow_extra_from_cut(cell, table, styles, lo, lo + window.len())
                + window
                    .last()
                    .and_then(|unit| unit.overlay_cut_bottom_margin())
                    .unwrap_or(0.0)
        } else {
            0.0
        }
    }

    /// 마지막 저장 글줄 뒤의 전진 간격은 같은 조각의 가운데 정렬 잉크가 아니다.
    /// 선택된 유닛이 원본 줄 높이+간격을 실제로 계상한 경우만 분리한다.
    fn nested_cut_terminal_line_spacing(
        &self,
        table: &crate::model::table::Table,
        cell: &crate::model::table::Cell,
        selected: &[CellUnit],
        next: Option<&CellUnit>,
    ) -> f64 {
        use crate::model::paragraph::LineSeg;
        let profile = self.profile.get();
        if !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
            || self
                .render_normalization
                .borrow()
                .table_text_reflowed(table)
            || cell.dirty_flag
        {
            return 0.0;
        }
        let Some(last) = selected.last() else {
            return 0.0;
        };
        let paragraph = &cell.paragraphs[last.para_idx];
        if last.nested_row.is_some()
            || last.nested_table_fragment.is_some()
            || last.mixed_nested_fragment
            || last.mixed_nested_trailing
            || last.vis_end <= last.vis_start
            || !(last.vis_start + 1..last.vis_end).all(|index| {
                crate::renderer::height_measurer::stored_seg_is_row_fragment(paragraph, index)
            })
            || !paragraph.controls.is_empty()
            || paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
        {
            return 0.0;
        }
        // 한 유닛의 가로 조각들은 같은 물리 줄이며, 생산자가 마지막
        // 조각에서 계상한 줄 높이·뒤 간격을 그대로 소비한다.
        let Some(line) = paragraph.line_segs.get(last.vis_end - 1) else {
            return 0.0;
        };
        if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || line.line_height <= 0 {
            return 0.0;
        }
        // 본문만 바꾼 뒤에도 원본 첫 조각의 끝에서 다음 쪽으로 넘어갈 간격은
        // 같은 정렬 높이에서 뺀다. 임의로 자른 줄·실제 셀 편집에는 적용하지 않는다.
        if profile.session_edited()
            && !(selected
                .first()
                .is_some_and(|u| u.para_idx == 0 && u.vis_start == 0)
                && next.is_some_and(|u| self.unchanged_split_restart(table, cell, last, u, true)))
        {
            return 0.0;
        }
        let advance = super::hwpunit_to_px(line.line_height, self.dpi)
            + super::hwpunit_to_px(line.line_spacing, self.dpi);
        // 글자가 없는 저장 줄도 자기 줄 상자는 내용에 남긴다. 유닛이 실제로
        // 계상한 줄 상자+뒤 간격이 확인되면, 뒤 간격만 정렬 높이에서 분리한다.
        // 저장 줄이 없는 보조 spacer는 위의 줄 범위·출처 조건을 통과하지 못한다.
        if (last.height - advance).abs() <= super::hwpunit_to_px(2, self.dpi) {
            super::hwpunit_to_px(line.line_spacing, self.dpi)
        } else {
            0.0
        }
    }
}
