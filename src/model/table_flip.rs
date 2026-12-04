//! 표 뒤집기 (한컴 [표 - 표 뒤집기], 셀 블록 T).
//!
//! 대칭(줄 기준·칸 기준·줄/칸)과 회전(시계 90°·반시계 90°·180°)으로 셀 자리를 옮긴다.
//! 셀 테두리의 네 변도 같은 방향으로 돌리고, 선택하면 셀 안 여백도 함께 돌린다.

use super::Table;

/// 뒤집는 방식.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableFlip {
    /// 줄 기준 대칭 (위아래)
    Rows,
    /// 칸 기준 대칭 (좌우)
    Cols,
    /// 줄/칸 대칭 (왼쪽 위–오른쪽 아래 대각선)
    Diagonal,
    /// 시계 방향 90°
    Cw,
    /// 반시계 방향 90°
    Ccw,
    /// 180°
    Half,
}

impl TableFlip {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "rows" => Self::Rows,
            "cols" => Self::Cols,
            "diagonal" => Self::Diagonal,
            "cw" => Self::Cw,
            "ccw" => Self::Ccw,
            "180" => Self::Half,
            _ => return None,
        })
    }

    /// 줄과 칸이 서로 바뀌는가.
    pub fn swaps_axes(self) -> bool {
        matches!(self, Self::Diagonal | Self::Cw | Self::Ccw)
    }

    /// 새 [왼, 오른, 위, 아래] 변이 가져올 옛 변의 번호.
    pub fn side_map(self) -> [usize; 4] {
        match self {
            Self::Rows => [0, 1, 3, 2],
            Self::Cols => [1, 0, 2, 3],
            Self::Half => [1, 0, 3, 2],
            Self::Diagonal => [2, 3, 0, 1],
            Self::Cw => [3, 2, 0, 1],
            Self::Ccw => [2, 3, 1, 0],
        }
    }

    /// 옛 자리 `(줄, 칸, 줄 수, 칸 수)` 를 새 자리로 옮긴다. `rows`·`cols` 는 옛 표 크기다.
    fn place(self, (r, c, rs, cs): (u16, u16, u16, u16), rows: u16, cols: u16) -> (u16, u16, u16, u16) {
        let flip_r = rows - r - rs;
        let flip_c = cols - c - cs;
        match self {
            Self::Rows => (flip_r, c, rs, cs),
            Self::Cols => (r, flip_c, rs, cs),
            Self::Half => (flip_r, flip_c, rs, cs),
            Self::Diagonal => (c, r, cs, rs),
            Self::Cw => (c, flip_r, cs, rs),
            Self::Ccw => (flip_c, r, cs, rs),
        }
    }
}

/// `sizes` 를 합이 `total` 이 되도록 비례해 나눈다.
fn scale(sizes: &[i64], total: i64) -> Vec<i64> {
    let sum: i64 = sizes.iter().sum();
    if sum <= 0 {
        let n = sizes.len().max(1) as i64;
        return sizes.iter().map(|_| total / n).collect();
    }
    let mut acc = 0i64;
    let mut prev = 0i64;
    sizes
        .iter()
        .map(|&s| {
            acc += s;
            let at = ((acc as i128 * total as i128 + sum as i128 / 2) / sum as i128) as i64;
            let size = at - prev;
            prev = at;
            size
        })
        .collect()
}

fn permute<T: Copy>(v: [T; 4], map: [usize; 4]) -> [T; 4] {
    [v[map[0]], v[map[1]], v[map[2]], v[map[3]]]
}

impl Table {
    /// 표를 `mode` 대로 뒤집는다.
    ///
    /// `col_bounds`·`row_bounds` 는 칸·줄 격자선 위치(HWPUNIT, 길이 = 칸 수 + 1, 줄 수 + 1)다.
    /// 줄과 칸이 바뀌는 방식은 표 크기를 그대로 두고 옛 줄 높이 비율로 새 칸 너비를, 옛 칸
    /// 너비 비율로 새 줄 높이를 나눈다. `remap_fill` 은 테두리/배경 번호를 네 변을 돌린
    /// 번호로 바꾼다. 반환: 옛 셀 번호마다 정렬한 뒤의 새 번호.
    pub fn flip(
        &mut self,
        mode: TableFlip,
        flip_padding: bool,
        col_bounds: &[i64],
        row_bounds: &[i64],
        remap_fill: &mut dyn FnMut(u16) -> u16,
    ) -> Result<Vec<usize>, String> {
        let (rows, cols) = (self.row_count, self.col_count);
        if rows == 0 || cols == 0 {
            return Err("뒤집을 표가 비어 있습니다".to_string());
        }
        if col_bounds.len() != usize::from(cols) + 1 || row_bounds.len() != usize::from(rows) + 1 {
            return Err("표 격자 경계가 올바르지 않습니다".to_string());
        }
        for cell in &self.cells {
            if cell.row_span == 0
                || cell.col_span == 0
                || cell.row.saturating_add(cell.row_span) > rows
                || cell.col.saturating_add(cell.col_span) > cols
            {
                return Err("표 격자가 올바르지 않습니다".to_string());
            }
        }
        let diffs = |b: &[i64]| -> Vec<i64> { b.windows(2).map(|w| (w[1] - w[0]).max(0)).collect() };
        let (col_w, row_h) = (diffs(col_bounds), diffs(row_bounds));
        let (total_w, total_h) = (col_w.iter().sum::<i64>(), row_h.iter().sum::<i64>());
        let rev = |v: &[i64]| -> Vec<i64> { v.iter().rev().copied().collect() };
        // 새 칸 너비·줄 높이
        let (new_w, new_h) = match mode {
            TableFlip::Rows => (col_w.clone(), rev(&row_h)),
            TableFlip::Cols => (rev(&col_w), row_h.clone()),
            TableFlip::Half => (rev(&col_w), rev(&row_h)),
            TableFlip::Diagonal => (scale(&row_h, total_w), scale(&col_w, total_h)),
            TableFlip::Cw => (scale(&rev(&row_h), total_w), scale(&col_w, total_h)),
            TableFlip::Ccw => (scale(&row_h, total_w), scale(&rev(&col_w), total_h)),
        };
        let span_sum = |v: &[i64], at: u16, n: u16| -> u32 {
            v[usize::from(at)..usize::from(at) + usize::from(n)]
                .iter()
                .sum::<i64>()
                .clamp(1, i64::from(u32::MAX)) as u32
        };
        let map = mode.side_map();
        let swaps = mode.swaps_axes();
        let mut fills = std::collections::HashMap::new();
        let mut fill = |id: u16| *fills.entry(id).or_insert_with(|| remap_fill(id));

        for cell in &mut self.cells {
            let (r, c, rs, cs) = mode.place((cell.row, cell.col, cell.row_span, cell.col_span), rows, cols);
            cell.row = r;
            cell.col = c;
            cell.row_span = rs;
            cell.col_span = cs;
            if swaps {
                let width = span_sum(&new_w, c, cs);
                cell.width = width;
                if cell.raw_list_extra.len() >= 4 {
                    cell.raw_list_extra[0..4].copy_from_slice(&width.to_le_bytes());
                }
                cell.height = span_sum(&new_h, r, rs);
            }
            cell.border_fill_id = fill(cell.border_fill_id);
            if flip_padding {
                let p = &mut cell.padding;
                [p.left, p.right, p.top, p.bottom] =
                    permute([p.left, p.right, p.top, p.bottom], map);
            }
        }
        for zone in &mut self.zones {
            if zone.end_row < zone.start_row
                || zone.end_col < zone.start_col
                || zone.end_row >= rows
                || zone.end_col >= cols
            {
                continue;
            }
            let (r, c, rs, cs) = mode.place(
                (
                    zone.start_row,
                    zone.start_col,
                    zone.end_row - zone.start_row + 1,
                    zone.end_col - zone.start_col + 1,
                ),
                rows,
                cols,
            );
            zone.start_row = r;
            zone.start_col = c;
            zone.end_row = r + rs - 1;
            zone.end_col = c + cs - 1;
            zone.border_fill_id = fill(zone.border_fill_id);
        }
        self.border_fill_id = fill(self.border_fill_id);
        if flip_padding {
            let p = &mut self.padding;
            [p.left, p.right, p.top, p.bottom] = permute([p.left, p.right, p.top, p.bottom], map);
        }
        if swaps {
            self.row_count = cols;
            self.col_count = rows;
        }

        let mut order: Vec<usize> = (0..self.cells.len()).collect();
        order.sort_by_key(|&i| (self.cells[i].row, self.cells[i].col));
        let mut cells: Vec<Option<super::Cell>> = std::mem::take(&mut self.cells)
            .into_iter()
            .map(Some)
            .collect();
        self.cells = order.iter().filter_map(|&i| cells[i].take()).collect();
        self.rebuild_row_sizes();
        let (w, h) = (self.common.width, self.common.height);
        self.sync_ctrl_dimensions(w, h);
        self.invalidate_layout_page_break();
        self.rebuild_grid();
        let mut moved_to = vec![0; order.len()];
        for (new, &old) in order.iter().enumerate() {
            moved_to[old] = new;
        }
        Ok(moved_to)
    }
}

#[cfg(test)]
mod tests {
    use super::TableFlip;

    #[test]
    fn place_rotations_cover_grid() {
        // 2줄 3칸 표의 (0,0) 칸: 시계 방향 90° 는 오른쪽 위 (0,1) 로 간다(새 표 3줄 2칸).
        assert_eq!(TableFlip::Cw.place((0, 0, 1, 1), 2, 3), (0, 1, 1, 1));
        assert_eq!(TableFlip::Ccw.place((0, 0, 1, 1), 2, 3), (2, 0, 1, 1));
        assert_eq!(TableFlip::Half.place((0, 0, 1, 1), 2, 3), (1, 2, 1, 1));
        assert_eq!(TableFlip::Rows.place((0, 1, 1, 2), 2, 3), (1, 1, 1, 2));
        assert_eq!(TableFlip::Cols.place((0, 1, 1, 2), 2, 3), (0, 0, 1, 2));
        assert_eq!(TableFlip::Diagonal.place((1, 0, 1, 2), 2, 3), (0, 1, 2, 1));
    }

    use crate::document_core::DocumentCore;
    use crate::model::control::Control;
    use crate::model::table::{CellSizeAxis, Table};

    const ORIGINAL: &str = "tests/fixtures/table_equal_cell_sizes/original.hwp";
    const PARA: usize = 25;

    fn open() -> (DocumentCore, usize) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(ORIGINAL);
        let core = DocumentCore::from_bytes(&std::fs::read(path).expect("read")).expect("open");
        let ci = control(&core);
        (core, ci)
    }

    fn control(core: &DocumentCore) -> usize {
        core.document().sections[0].paragraphs[PARA]
            .controls
            .iter()
            .position(|c| matches!(c, Control::Table(_)))
            .expect("표")
    }

    fn table(core: &DocumentCore) -> &Table {
        match &core.document().sections[0].paragraphs[PARA].controls[control(core)] {
            Control::Table(t) => t,
            _ => unreachable!(),
        }
    }

    /// 셀마다 (자리, 병합, 테두리, 내용).
    fn layout(t: &Table) -> Vec<(u16, u16, u16, u16, u16, String)> {
        t.cells
            .iter()
            .map(|c| {
                let text: Vec<&str> = c.paragraphs.iter().map(|p| p.text.as_str()).collect();
                (c.row, c.col, c.row_span, c.col_span, c.border_fill_id, text.join("\n"))
            })
            .collect()
    }

    fn covers_grid(t: &Table) {
        let mut seen = vec![0u8; usize::from(t.row_count) * usize::from(t.col_count)];
        for c in &t.cells {
            for r in c.row..c.row + c.row_span {
                for k in c.col..c.col + c.col_span {
                    seen[usize::from(r) * usize::from(t.col_count) + usize::from(k)] += 1;
                }
            }
        }
        assert!(seen.iter().all(|&n| n == 1), "격자를 칸이 한 번씩 덮어야 한다");
    }

    #[test]
    fn flips_return_to_original() {
        for (once, back) in [
            (TableFlip::Rows, TableFlip::Rows),
            (TableFlip::Cols, TableFlip::Cols),
            (TableFlip::Half, TableFlip::Half),
            (TableFlip::Diagonal, TableFlip::Diagonal),
            (TableFlip::Cw, TableFlip::Ccw),
        ] {
            let (mut core, ci) = open();
            let before = layout(table(&core));
            let (rows, cols) = (table(&core).row_count, table(&core).col_count);
            core.flip_table_native(0, PARA, ci, once, true).expect("뒤집기");
            let t = table(&core);
            covers_grid(t);
            if once.swaps_axes() {
                assert_eq!((t.row_count, t.col_count), (cols, rows));
            } else {
                assert_eq!((t.row_count, t.col_count), (rows, cols));
            }
            assert_ne!(layout(t), before, "{once:?} 는 셀 자리를 바꾼다");
            // 저장 후 다시 열어도 같은 격자다.
            let saved = DocumentCore::from_bytes(&core.export_hwp_native().expect("hwp")).expect("reopen");
            assert_eq!(layout(table(&saved)), layout(table(&core)));
            core.flip_table_native(0, PARA, ci, back, true).expect("되돌리기");
            assert_eq!(layout(table(&core)), before, "{once:?} → {back:?}");
        }
    }

    #[test]
    fn moving_a_column_edge_keeps_table_width() {
        let (mut core, ci) = open();
        let width = table(&core).common.width;
        let cols = table(&core).col_count;
        let rows = table(&core).row_count;
        let ending: Vec<u32> = table(&core)
            .cells
            .iter()
            .filter(|c| c.row >= 2 && c.row <= 5 && c.col + c.col_span == 3)
            .map(|c| c.width)
            .collect();
        assert!(!ending.is_empty());
        // 셀 블록 줄(2~5)만: 그 줄의 칸 경계만 옮기므로 칸이 하나 늘어난다.
        core.move_table_cell_edge_native(0, PARA, ci, CellSizeAxis::Width, 3, (2, 5), 500)
            .expect("경계 옮기기");
        let t = table(&core);
        covers_grid(t);
        assert_eq!(t.common.width, width, "표 너비는 그대로");
        assert_eq!(t.col_count, cols + 1);
        let widened: Vec<u32> = t
            .cells
            .iter()
            .filter(|c| c.row >= 2 && c.row <= 5 && c.col_span >= 1 && c.col + c.col_span == 4)
            .map(|c| c.width)
            .collect();
        assert_eq!(widened, ending.iter().map(|w| w + 500).collect::<Vec<_>>());

        // 표 전체 줄: 칸 경계 전체를 옮기므로 칸 수는 그대로다.
        let (mut core, ci) = open();
        core.move_table_cell_edge_native(0, PARA, ci, CellSizeAxis::Width, 3, (0, rows - 1), -400)
            .expect("경계 옮기기");
        let t = table(&core);
        covers_grid(t);
        assert_eq!((t.col_count, t.common.width), (cols, width));
        let saved = DocumentCore::from_bytes(&core.export_hwp_native().expect("hwp")).expect("reopen");
        assert_eq!(layout(table(&saved)), layout(t));

        // 표 끝 경계는 옮기지 않는다.
        assert!(core
            .move_table_cell_edge_native(0, PARA, ci, CellSizeAxis::Width, usize::from(cols), (0, 0), 100)
            .is_err());
    }

    #[test]
    fn moving_a_row_edge_keeps_cells_covering_grid() {
        let (mut core, ci) = open();
        let rows = table(&core).row_count;
        core.move_table_cell_edge_native(0, PARA, ci, CellSizeAxis::Height, 4, (3, 5), 600)
            .expect("줄 경계 옮기기");
        let t = table(&core);
        covers_grid(t);
        assert_eq!(t.row_count, rows + 1);
    }

    #[test]
    fn scale_keeps_total() {
        let v = super::scale(&[1000, 2000, 3000], 9001);
        assert_eq!(v.iter().sum::<i64>(), 9001);
        assert_eq!(v, vec![1500, 3001, 4500]);
    }
}
