//! 칸 경계 하나를 셀 블록의 줄에서만 옮긴다 (한/글 셀 블록 + Shift+방향키, 표 크기는 그대로).
//!
//! 한/글 2022는 셀 블록의 현재 칸 오른쪽(아래) 경계를 블록이 덮는 줄(열)에서만 옮기고, 그
//! 경계에 닿은 이웃 칸이 옮긴 만큼 줄거나 는다. 블록 밖 줄의 경계는 제자리에 남으므로 표
//! 격자가 갈라진다(3×3 표 가운데 칸의 오른쪽 경계를 옮긴 저장본: 열 4개, 위·아래 줄 셋째
//! 칸 colSpan 2). 너비는 `regrid_columns_from_widths`가 같은 격자 나누기를 이미 한다. 이
//! 모듈은 경계에 닿은 칸을 찾고, 높이 쪽 격자 나누기(`regrid_rows_from_heights`)를 더한다.

use super::{CellSizeAxis, Table};

/// 옮길 경계에 닿은 칸들.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEdgeNeighbours {
    /// 경계 앞(왼쪽·위) 칸 — 경계가 이 칸의 오른쪽(아래) 끝이다.
    pub before: Vec<usize>,
    /// 경계 뒤(오른쪽·아래) 칸 — 경계가 이 칸의 왼쪽(위) 끝이다.
    pub after: Vec<usize>,
}

impl Table {
    /// `cell`의 오른쪽(`Width`) 또는 아래(`Height`) 경계 가운데 블록이 덮는 줄에 있는 부분과,
    /// 그 경계에 닿은 칸들을 찾는다.
    ///
    /// `block`은 블록이 덮는 가로지르는 줄의 범위다(너비는 행, 높이는 열, 양 끝 포함). 현재 칸이
    /// 걸친 줄은 언제나 포함한다. 경계에 닿은 칸이 범위 밖 줄까지 걸치면 범위를 그 줄까지
    /// 넓힌다 — 합친 칸이 사각형으로 남아야 하기 때문이다(한/글 합친 칸 표에서 현재 칸이 두 줄을
    /// 합친 칸이면 두 줄의 경계가 함께 움직인다). 현재 칸이 마지막 열(행)이라 옮길 경계가
    /// 없으면 `None`이다. 칸 번호나 범위가 표 밖이면 오류다.
    pub fn cell_edge_neighbours(
        &self,
        cell: usize,
        axis: CellSizeAxis,
        block: (u16, u16),
    ) -> Result<Option<CellEdgeNeighbours>, String> {
        let height = axis == CellSizeAxis::Height;
        // 칸마다 (옮기는 축 시작, 끝(배타), 가로지르는 축 시작, 끝(배타)).
        let span = |c: &super::Cell| {
            let (row, col) = (usize::from(c.row), usize::from(c.col));
            let (rows, cols) = (usize::from(c.row_span), usize::from(c.col_span));
            if height {
                (row, row + rows, col, col + cols)
            } else {
                (col, col + cols, row, row + rows)
            }
        };
        let (lines, cross) = if height {
            (self.row_count, self.col_count)
        } else {
            (self.col_count, self.row_count)
        };
        let (lines, cross) = (usize::from(lines), usize::from(cross));
        let Some(focus) = self.cells.get(cell) else {
            return Err(format!("칸 {cell}이 표에 없습니다"));
        };
        let (first, last) = (usize::from(block.0), usize::from(block.1));
        if first > last || last >= cross {
            return Err("셀 블록이 표 밖에 있습니다".to_string());
        }
        let spans: Vec<_> = self.cells.iter().map(span).collect();
        if spans
            .iter()
            .any(|&(s, e, t, f)| s >= e || t >= f || e > lines || f > cross)
        {
            return Err("표 격자가 올바르지 않습니다".to_string());
        }
        let (_, edge, focus_from, focus_to) = span(focus);
        if edge >= lines {
            return Ok(None);
        }
        let (mut lo, mut hi) = (first.min(focus_from), (last + 1).max(focus_to));
        loop {
            let (mut next_lo, mut next_hi) = (lo, hi);
            for &(s, e, t, f) in &spans {
                if f <= lo || t >= hi || (e != edge && s != edge) {
                    continue;
                }
                next_lo = next_lo.min(t);
                next_hi = next_hi.max(f);
            }
            if (next_lo, next_hi) == (lo, hi) {
                break;
            }
            (lo, hi) = (next_lo, next_hi);
        }
        let mut found = CellEdgeNeighbours {
            before: Vec::new(),
            after: Vec::new(),
        };
        for (i, &(s, e, t, f)) in spans.iter().enumerate() {
            if f <= lo || t >= hi {
                continue;
            }
            if e == edge {
                found.before.push(i);
            } else if s == edge {
                found.after.push(i);
            }
        }
        if found.before.is_empty() || found.after.is_empty() {
            return Ok(None);
        }
        Ok(Some(found))
    }

    /// 칸마다 위·아래 끝 좌표로 행 격자를 다시 나눈다 — `regrid_columns_from_widths`의 행 판.
    ///
    /// `edges[칸 번호]`는 그 칸의 (위, 아래) 좌표(HWPUNIT)다. 2HU 안의 좌표는 저장 반올림
    /// 차이로 보고 한 격자선으로 묶는다. `row`·`row_span`·행 수를 새 격자로 고치고,
    /// `resized`가 참인 칸만 선언 높이를 새 좌표 사이 거리로 적는다. 다른 칸의 높이 선언과 표
    /// 높이는 그대로 둔다. 셀 영역(zone)은 `before`(고치기 전 행 경계 좌표)에 가장 가까운 새
    /// 격자선으로 옮긴다. 칸은 (행, 열) 순서로 다시 놓는다.
    ///
    /// 반환: 옛 칸 번호마다 다시 놓은 뒤의 새 번호. 칸이 0줄이 되거나 셀 간격이 있으면 표를
    /// 그대로 두고 오류다.
    pub fn regrid_rows_from_heights(
        &mut self,
        edges: &[(i64, i64)],
        resized: &[bool],
        before: &[i64],
    ) -> Result<Vec<usize>, String> {
        if self.cell_spacing != 0 {
            return Err("셀 간격이 있는 표는 줄 경계를 옮길 수 없습니다".to_string());
        }
        if edges.len() != self.cells.len() || resized.len() != self.cells.len() {
            return Err("칸 좌표 수가 표와 다릅니다".to_string());
        }
        let mut positions: Vec<i64> = edges.iter().flat_map(|&(s, e)| [s, e]).collect();
        positions.sort_unstable();
        positions.dedup();
        let mut lines: Vec<i64> = Vec::new();
        let mut line_of: Vec<(i64, u16)> = Vec::with_capacity(positions.len());
        for pos in positions {
            if lines.last().is_none_or(|&last| pos - last > 2) {
                lines.push(pos);
            }
            let at = u16::try_from(lines.len() - 1).map_err(|_| "표 줄 수가 너무 많습니다")?;
            line_of.push((pos, at));
        }
        let rows = u16::try_from(lines.len().saturating_sub(1))
            .map_err(|_| "표 줄 수가 너무 많습니다".to_string())?;
        let line = |pos: i64| {
            line_of
                .binary_search_by_key(&pos, |&(p, _)| p)
                .map(|at| line_of[at].1)
                .unwrap_or(0)
        };
        let mut placed = Vec::with_capacity(edges.len());
        for &(s, e) in edges {
            let (top, bottom) = (line(s), line(e));
            if bottom <= top || e - s > i64::from(u32::MAX) {
                return Err("줄 경계를 옮기면 높이가 없는 칸이 생깁니다".to_string());
            }
            placed.push((top, bottom - top));
        }
        for (i, cell) in self.cells.iter_mut().enumerate() {
            (cell.row, cell.row_span) = placed[i];
            if resized[i] {
                let (s, e) = edges[i];
                cell.height = (e - s) as u32;
            }
        }
        let nearest = |pos: i64| {
            lines
                .iter()
                .enumerate()
                .min_by_key(|&(_, &l)| (l - pos).abs())
                .map_or(0, |(at, _)| at as u16)
        };
        for zone in &mut self.zones {
            let (s, e) = (usize::from(zone.start_row), usize::from(zone.end_row) + 1);
            let (Some(&from), Some(&to)) = (before.get(s), before.get(e)) else {
                continue;
            };
            let (s, e) = (nearest(from), nearest(to));
            zone.start_row = s;
            zone.end_row = e.max(s + 1) - 1;
        }
        self.row_count = rows;
        // 줄 전체를 옮기는 등 칸 순서가 유지되면 기존 셀 배열을 그대로 쓰고
        // 제자리 대응만 돌려준다. 격자와 행별 칸 수는 두 경우 모두 다시 만든다.
        let moved_to = if self.cells.is_sorted_by_key(|cell| (cell.row, cell.col)) {
            (0..self.cells.len()).collect()
        } else {
            let mut order: Vec<usize> = (0..self.cells.len()).collect();
            order.sort_by_key(|&i| (self.cells[i].row, self.cells[i].col));
            let mut cells = std::mem::replace(&mut self.cells, Vec::with_capacity(order.len()));
            let mut moved_to = vec![0; order.len()];
            for (new, old) in order.into_iter().enumerate() {
                self.cells.push(std::mem::take(&mut cells[old]));
                moved_to[old] = new;
            }
            moved_to
        };
        self.rebuild_row_sizes();
        self.rebuild_grid();
        Ok(moved_to)
    }
}

#[cfg(test)]
mod tests {
    use crate::model::table::{Cell, Table};

    #[test]
    fn partial_row_move_updates_grid_and_tracks_cells_in_both_directions() {
        for (edge, mapping, grid) in [
            (5_700, [0, 1, 2, 3], [0, 1, 2, 1, 2, 3]),
            (6_300, [0, 1, 3, 2], [0, 1, 0, 2, 3, 2]),
        ] {
            let mut table = Table {
                row_count: 2,
                col_count: 2,
                row_sizes: vec![2, 2],
                cells: (0..4)
                    .map(|i| Cell::new_empty(i % 2, i / 2, 5_000, 6_000, i + 1))
                    .collect(),
                ..Default::default()
            };
            table.rebuild_grid();
            let edges = [(0, edge), (0, 6_000), (edge, 12_000), (6_000, 12_000)];
            let moved = table
                .regrid_rows_from_heights(&edges, &[true, false, true, false], &[0, 6_000, 12_000])
                .unwrap();

            assert_eq!(moved, mapping);
            assert_eq!(table.row_count, 3);
            assert_eq!(table.row_sizes, [2, 1, 1]);
            assert_eq!(table.cell_grid, grid.map(Some));
            for (old, new) in moved.into_iter().enumerate() {
                let cell = &table.cells[new];
                assert_eq!(usize::from(cell.border_fill_id), old + 1);
                assert_eq!(i64::from(cell.height), edges[old].1 - edges[old].0);
            }
        }
    }
}
