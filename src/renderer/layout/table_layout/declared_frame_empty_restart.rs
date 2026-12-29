//! 빈 문단에서 되감긴 저장 줄이 선언된 첫 표 조각의 끝인지 확인한다.

use super::{CellUnit, LayoutEngine};
use crate::model::paragraph::LineSeg;
use crate::model::table::{Cell, Table, TablePageBreak};

/// 되감기기 직전 줄의 끝과, 이어서 놓을 다음 줄이 더 차지할 끝(셀 안 여백 포함).
fn first_restart(cell: &Cell, table: &Table) -> Option<(usize, i64, i64)> {
    let padding = cell.effective_padding(&table.padding);
    let padding = i64::from(padding.top) + i64::from(padding.bottom);
    let mut previous: Option<&LineSeg> = None;
    for (index, para) in cell.paragraphs.iter().enumerate() {
        for line in &para.line_segs {
            if let Some(before) = previous.filter(|before| line.vertical_pos < before.vertical_pos)
            {
                if line.vertical_pos != 0 || before.line_spacing < 0 {
                    return None;
                }
                let end = i64::from(before.vertical_pos) + i64::from(before.line_height) + padding;
                let next = end + i64::from(before.line_spacing) + i64::from(line.line_height);
                return Some((index, end, next));
            }
            previous = Some(line);
        }
    }
    None
}

/// 되감김 없는 칸은 모든 줄이 조각 안에 들어야 한다.
fn completes_within(cell: &Cell, table: &Table, frame: i64) -> bool {
    let padding = cell.effective_padding(&table.padding);
    cell.paragraphs
        .iter()
        .flat_map(|para| &para.line_segs)
        .all(|line| {
            i64::from(line.vertical_pos)
                + i64::from(line.line_height)
                + i64::from(padding.top)
                + i64::from(padding.bottom)
                <= frame
        })
}

impl LayoutEngine {
    /// 나뉜 RowBreak 표의 선언 높이는 첫 조각의 높이다. 그 조각에 다음 줄이 들지 않고
    /// 나란한 칸도 모두 같은 조각에서 되감기거나 끝나면, 빈 문단의 되감김도 쪽 경계다.
    /// 칸마다 줄 간격이 달라 되감긴 자리의 좌표는 서로 다를 수 있다(문서 이슈 #360 9쪽:
    /// 왼쪽 35,204HU·오른쪽 34,812HU 에서 끝나고 첫 조각은 36,526HU).
    pub(super) fn empty_restart_exceeds_declared_first_frame(
        &self,
        table: &Table,
        cell: &Cell,
        units: &[CellUnit],
        index: usize,
    ) -> bool {
        let Some(unit) = units.get(index) else {
            return false;
        };
        let profile = self.profile.get();
        if index == 0
            || unit.vis_start != 0
            || !unit.stored_frame_break_before
            || !profile.hwp5_stored_pagination_layout()
            || profile.session_edited()
            || cell.row_span != 1
            || table.common.treat_as_char
            || table.common.height == 0
            || table.layout_page_break() != TablePageBreak::RowBreak
            || self
                .render_normalization
                .borrow()
                .row_frame_reflowed(table, usize::from(cell.row))
        {
            return false;
        }
        let mut frame = i64::from(table.common.height);
        for row in 0..cell.row {
            let Some(height) = self.stored_plain_declared_row_height(table, row) else {
                return false;
            };
            frame -= height + i64::from(table.cell_spacing);
        }
        let row: Vec<_> = table
            .cells
            .iter()
            .filter(|peer| peer.row == cell.row)
            .collect();
        row.iter().all(|peer| {
            peer.row_span == 1
                && !peer.dirty_flag
                && i64::from(peer.height) > frame
                && Self::cell_has_stored_line_segs(peer)
                && peer.paragraphs.iter().all(|para| {
                    para.controls.is_empty()
                        && !para.stored_text_partition_is_dirty()
                        && !para.cell_format_vpos_dirty
                        && para.line_segs.iter().all(|line| {
                            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                && line.line_height > 0
                        })
                })
                && match first_restart(peer, table) {
                    Some((para, end, next)) => {
                        (!std::ptr::eq(*peer, cell) || para == unit.para_idx)
                            && end <= frame
                            && frame < next
                    }
                    None => completes_within(peer, table, frame),
                }
        }) && row.iter().any(|peer| std::ptr::eq(*peer, cell))
    }

    /// 개체 없는 저장 줄만으로 정해지는 앞 행의 높이.
    pub(super) fn stored_plain_declared_row_height(&self, table: &Table, row: u16) -> Option<i64> {
        let mut height = None;
        for prior in self
            .cells_starting_on_row(table, usize::from(row))
            .filter(|cell| cell.row_span == 1)
        {
            if !Self::cell_has_stored_line_segs(prior)
                || prior
                    .paragraphs
                    .iter()
                    .any(|para| !para.controls.is_empty())
            {
                return None;
            }
            let mut previous = None;
            let mut end = 0i64;
            for line in prior.paragraphs.iter().flat_map(|para| &para.line_segs) {
                if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || previous.is_some_and(|vpos| line.vertical_pos < vpos)
                {
                    return None;
                }
                previous = Some(line.vertical_pos);
                end = end.max(i64::from(line.vertical_pos) + i64::from(line.line_height));
            }
            let padding = prior.effective_padding(&table.padding);
            let occupied = (end + i64::from(padding.top) + i64::from(padding.bottom))
                .max(i64::from(prior.height));
            height = Some(height.unwrap_or(0i64).max(occupied));
        }
        height
    }
}
