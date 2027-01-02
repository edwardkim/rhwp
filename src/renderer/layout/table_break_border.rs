//! 자동 분할 경계선은 셀의 원래 테두리와 별도의 표 속성이다.

use super::border_rendering::{border_line_type_from_code, BorderEdge};
use crate::model::style::{BorderLine, BorderLineType};
use crate::model::table::{Cell, Table};
use crate::renderer::style_resolver::ResolvedStyleSet;

/// 쪽 조각의 내부 컷에만 적용한다. 온전한 원본 시작·종료 변은 포함하지 않는다.
#[derive(Clone, Copy, Default)]
pub(crate) struct AutomaticBreakEdges {
    pub top_row: Option<BreakRows>,
    pub bottom_row: Option<BreakRows>,
}

/// 컷이 자르는 칸의 행 조건. 행 안의 컷은 `last == next`이고, 완전한 행 사이의 컷은
/// 두 행을 함께 덮는 병합 칸만 자른다.
#[derive(Clone, Copy)]
pub(crate) struct BreakRows {
    pub last: usize,
    pub next: usize,
}

impl BreakRows {
    pub(super) fn inside(row: usize) -> Self {
        Self {
            last: row,
            next: row,
        }
    }

    pub(super) fn cuts(self, cell: &Cell) -> bool {
        let start = usize::from(cell.row);
        let end = start + usize::from(cell.row_span.max(1));
        start <= self.last && self.next < end
    }
}

/// 한컴 TableBorderFill의 경계선은 DiagonalType·Width·Color를 소비한다.
/// NONE도 명시적 덮어쓰기이며 기존의 굵은 셀 테두리로 다시 채우지 않는다.
pub(super) fn separate_break_line(table: &Table, styles: &ResolvedStyleSet) -> Option<BorderLine> {
    let style = table
        .border_fill_id
        .checked_sub(1)
        .and_then(|id| styles.border_styles.get(usize::from(id)))?;
    style.break_cell_separate_line.then_some(BorderLine {
        line_type: border_line_type_from_code(style.diagonal.diagonal_type),
        width: style.diagonal.width,
        color: style.diagonal.color,
    })
}

pub(super) fn replace_grid_edge(
    edge: &mut [Option<BorderEdge>],
    line: BorderLine,
    table: &Table,
    rows: BreakRows,
) {
    let replacement = || (line.line_type != BorderLineType::None).then(|| line.into());
    if rows.last == rows.next {
        edge.fill(replacement());
        return;
    }
    for cell in table.cells.iter().filter(|cell| rows.cuts(cell)) {
        let start = usize::from(cell.col).min(edge.len());
        let end = (start + usize::from(cell.col_span.max(1))).min(edge.len());
        edge[start..end].fill(replacement());
    }
}
