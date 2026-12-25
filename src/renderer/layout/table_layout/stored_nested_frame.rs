//! 투명한 자식 표가 쪽에서 갈릴 때 닫는 줄 뒤의 줄간격 소유.

use crate::model::table::{Cell, Table};

use super::{CellUnit, LayoutEngine, ResolvedStyleSet};

impl LayoutEngine {
    /// 투명 자식의 이어받은 박스에서 원본 다음 쪽으로 넘어가는 줄간격.
    /// 컷은 이미 정해졌으며 쪽 수용에 쓰는 논리 전진을 바꾸지 않는다.
    pub(super) fn stored_transparent_child_closing_advance(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        start: usize,
        end: usize,
        styles: &ResolvedStyleSet,
    ) -> f64 {
        let Some((previous, next)) = end
            .checked_sub(1)
            .and_then(|last| units.get(last).zip(units.get(end)))
        else {
            return 0.0;
        };
        let profile = self.profile.get();
        if start == 0
            || start >= end
            || table.row_count != 1
            || table.col_count != 1
            || table.caption.is_some()
            || profile.session_edited()
            || !(profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
            || previous.para_idx != next.para_idx
            || previous.vis_end != next.vis_start
            || !self.stored_in_paragraph_unit_is_original_restart(table, cell, next)
            || !self
                .nested_table_ptrs
                .borrow()
                .contains(&(std::ptr::from_ref(table) as usize))
            || Self::transparent_single_cell_wrapper(table, styles).is_none()
        {
            return 0.0;
        }
        self.stored_span_line_tail_spacing(previous)
    }
}
