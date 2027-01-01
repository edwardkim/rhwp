//! 실제 원본 자식 컷의 바깥 프레임을 상위 예산과 부분 배치에 전달한다.

use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::table::{Cell, Table};
use crate::renderer::hwpunit_to_px;

use super::{CellUnit, LayoutEngine, ResolvedStyleSet};

impl LayoutEngine {
    pub(crate) fn stored_hwpx_cut_owns_outer_frame(&self, host: &Paragraph, table: &Table) -> bool {
        let profile = self.profile.get();
        crate::renderer::float_placement::stored_hwpx_cut_owns_outer_frame(
            (profile.hwp5_stored_pagination_layout()
                || profile.hwpx_stored_layout() && !profile.hwp5_origin_hwpx())
                && (!profile.session_edited() || self.original_rowbreak_source(table)),
            host,
            table,
        )
    }

    /// 행 사이에서 이어받아 자식 표의 끝까지 담은 조각이 여는 위 바깥 여백.
    ///
    /// 나뉘지 않은 행의 유닛은 제 높이만 담고 배치는 이어받은 상자의 위 여백을 한 번 연다. 부모가 그 몫을
    /// 예약하지 않으면 닫는 선이 여백만큼 올라간다(한/글 2020: issue6764 59쪽 — 닫는 선 276.6px).
    pub(super) fn stored_closing_rows_outer_top(
        &self,
        cell: &Cell,
        units: &[CellUnit],
        run_start: usize,
        run_end: usize,
        lo: usize,
        hi: usize,
    ) -> f64 {
        if lo <= run_start
            || lo >= run_end
            || hi < run_end
            || units[lo].nested_table_fragment.is_some()
            || units[lo].nested_row.is_none_or(|row| row == 0)
            || cell.dirty_flag
            || !self.stored_cell_objects_keep_origin()
        {
            return 0.0;
        }
        let Some(host) = cell.paragraphs.get(units[lo].para_idx) else {
            return 0.0;
        };
        match host.controls.as_slice() {
            [Control::Table(child)]
                if !child.common.treat_as_char
                    && !self.stored_hwpx_cut_owns_outer_frame(host, child) =>
            {
                hwpunit_to_px(i32::from(child.outer_margin_top), self.dpi)
            }
            _ => 0.0,
        }
    }

    /// 첫·마지막 원본 유닛의 여백은 중복 예약하지 않고 중간 컷이 여는 몫만 보충한다.
    pub(super) fn stored_nested_cut_outer_margin_extra(
        &self,
        cell: &Cell,
        table: &Table,
        styles: &ResolvedStyleSet,
        units: &[CellUnit],
        lo: usize,
        hi: usize,
    ) -> f64 {
        let mut extra = 0.0;
        let mut run_start = 0;
        while run_start < units.len() {
            let para_index = units[run_start].para_idx;
            let mut run_end = run_start + 1;
            while run_end < units.len() && units[run_end].para_idx == para_index {
                run_end += 1;
            }
            let start = lo.max(run_start);
            let end = hi.min(run_end);
            // 원본의 마지막 호스트 줄이 자식 종료를 인증하면 그 줄의 원점은
            // 종료 자식 상자와 위·아래 바깥여백을 이미 소유한다. 이어받기라는
            // 이유로 위 여백을 다시 예약하면 부모 끝과 뒤 본문만 아래로 밀린다.
            // 별도 후행 공백 줄은 같은 종료 프레임 인증이 아니다.
            let closes_stored_host_frame = end == run_end
                && para_index + 1 == cell.paragraphs.len()
                && units[run_end - 1].nested_host_closing_line_height > 0.0
                && !units[run_end - 1].host_trailing_spacing_charged;
            if start < end
                && !closes_stored_host_frame
                && !cell.dirty_flag
                && units[run_start..run_end]
                    .iter()
                    .all(|unit| unit.nested_row.is_some() || unit.mixed_nested_recursive)
            {
                if let Some((host, child)) = cell.paragraphs.get(para_index).and_then(|host| {
                    host.controls.iter().find_map(|control| match control {
                        Control::Table(child) => Some((host, child.as_ref())),
                        _ => None,
                    })
                }) {
                    if self.stored_hwpx_cut_owns_outer_frame(host, child) {
                        // 저장 자식 프레임의 흐름 높이는 이미 양쪽 바깥 여백을
                        // 포함한다. 같은 원본 컷에 여백을 다시 예약하지 않는다.
                        let saved_frame_owns_margin = (start > run_start || end < run_end)
                            && self
                                .mixed_nested_split_from_cut(
                                    cell, table, styles, lo, hi, para_index,
                                )
                                .and_then(|split| split.recursive_cut)
                                .filter(|cut| {
                                    cut.start_row == 0
                                        && cut.end_row == 1
                                        && !cut.is_block_split
                                        && !cut.start_cut_is_block
                                })
                                .and_then(|cut| {
                                    self.saved_nested_single_cell_frame_height(
                                        child,
                                        &cut.start_cut,
                                        &cut.end_cut,
                                        styles,
                                    )
                                })
                                .is_some();
                        // 뒤 문단의 저장 줄이 인증한 마지막 조각은 유닛 합이 양쪽 여백을 소유한다.
                        let closing_frame_owns_margin = self
                            .stored_split_child_closing_height(
                                cell, child, units, lo, hi, para_index,
                            )
                            .is_some();
                        if saved_frame_owns_margin || closing_frame_owns_margin {
                            run_start = run_end;
                            continue;
                        }
                        // [#9000] 한/글이 저장한 쪽 프레임 시작(되감김 유닛)에서 이어받는
                        // 자식 표의 위 바깥 여백은 `nested_continuation_header_height` 가
                        // 이미 예약한다(배치도 그 여백을 한 번 그린다 — KAF 36쪽 칸 r6·c5
                        // 중첩 표 위 괘선 119.0px = 칸 내용 위 117.13 + 1.88). 용량 컷에서
                        // 이어받는 조각은 이 프레임 인증이 없어 종전 예약을 유지한다.
                        // 자식의 끝까지 담는 조각은 용량 컷에서 이어받아도 시작 띠가 위 여백을,
                        // 끝 띠가 아래 여백을 이미 소유한다(문서 #348 50쪽 행 4).
                        // [#10663] 뒤 호스트 줄의 저장 원점이 확인한 되감김도 같은 인증이다.
                        let om_top = hwpunit_to_px(child.outer_margin_top as i32, self.dpi);
                        let header_reserves_top = start == lo
                            && (end == run_end
                                || units[lo].hard_break_before
                                    && (units[lo].stored_frame_break_before
                                        || self
                                            .stored_nested_restart_height(cell, units, lo, styles)
                                            .is_some()))
                            && !child.common.treat_as_char
                            && self.nested_continuation_header_height(cell, units, lo, styles)
                                >= om_top - 0.01;
                        if start > run_start && !header_reserves_top {
                            extra += om_top;
                        }
                        if end < run_end {
                            extra += hwpunit_to_px(child.outer_margin_bottom as i32, self.dpi);
                        }
                    }
                }
            }
            run_start = run_end;
        }
        extra
    }
}
