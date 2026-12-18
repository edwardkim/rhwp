//! [#10403] 표 개체 손잡이(e·s·se) 끌기 — 표 하나의 칸 크기를 새 너비·새 높이로 비례 조절한다.
//!
//! 규칙은 한/글 2022 에서 가짜 표를 손잡이로 끌고 저장한 HWPX 의 숫자로 정했다(#10403).
//!
//! | 실측 | 규칙 |
//! |---|---|
//! | 3×3 se +20/+10 mm: 열 6689/9524/15193 → 7834/11155/17794, 줄 2550/3684/4817 → 3138/4533/5927 | 모든 열·줄에 같은 비율(가로·세로 따로) |
//! | e·s 단독 | 한 방향만 바뀐다 |
//! | 너비를 크게 줄이면 1303/1801/2870, 1303/1303/1500 | 열 최소 = 칸 좌우 안 여백 + 283. 최소에 닿은 열은 멈추고 남은 너비를 나머지 열이 원래 비율로 나눈다 |
//! | 높이를 크게 줄이면 1282 ×9, 두 문단 칸만 2882 | 줄 최소 = 칸마다 자기 내용 높이(위아래 여백 포함) |
//! | 내용 때문에 선언보다 길던 첫 줄 3470 = 2550 × 1.23 + 332 | 넘친 몫(332)을 비례에서 빼고 그 줄 칸에 그대로 더한다 |
//! | 쪽 너비를 넘게 키우기 | 위쪽 한계 없음 |
//!
//! 비율로 나눈 뒤 생기는 반올림 나머지는 경계 좌표를 반올림해 마지막 열(줄)이 받는다
//! (`fit_table_to_page_native` 와 같은 「나머지는 마지막 열」).
//! 표를 품은 줄·바깥 표의 높이는 호출부(`scale_table_by_path_native`)가 맞춘다.

use crate::model::table::{Cell, Table};

/// 경계 좌표가 이만큼 안에서 같으면 같은 경계로 본다(HWPUNIT). `Table::column_bounds` 와 같은 값.
const SAME_BOUNDARY_HU: i64 = 2;

/// 한 열이 더 좁아지지 않는 바닥(HWPUNIT) = 칸 좌우 안 여백 + 1mm. 합친 칸은 걸친 열 수만큼.
///
/// 한/글 2022 실측: 안 여백 510+510 → 1303, 850+850 → 1983. 글자 내용과 무관하다(글자는 줄바꿈된다).
fn min_cell_width(cell: &Cell, table_padding: &crate::model::Padding) -> i64 {
    const ONE_MM: i64 = 283;
    let pad = cell.effective_padding(table_padding);
    let per_col = i64::from(pad.left).max(0) + i64::from(pad.right).max(0) + ONE_MM;
    per_col * i64::from(cell.col_span.max(1))
}

/// 물 채우기: 열 너비 `w` 를 합이 `target` 이 되게 같은 비율로 맞추되, 최소 `min` 에 닿은 열은 멈추고 남은 몫을
/// 나머지 열이 원래 비율로 나눈다. 모든 열이 최소에 닿으면 최소 그대로(합 > target). 너비 0 인 열은 0 그대로.
fn water_fill(w: &[i64], min: &[i64], target: i64) -> Vec<f64> {
    let n = w.len();
    let mut fixed: Vec<bool> = w.iter().map(|&x| x <= 0).collect();
    loop {
        let fixed_sum: i64 = (0..n)
            .filter(|&i| fixed[i])
            .map(|i| if w[i] <= 0 { 0 } else { min[i] })
            .sum();
        let free_old: i64 = (0..n).filter(|&i| !fixed[i]).map(|i| w[i]).sum();
        if free_old <= 0 {
            break;
        }
        let ratio = (target - fixed_sum) as f64 / free_old as f64;
        let mut newly = false;
        for i in 0..n {
            if !fixed[i] && (w[i] as f64) * ratio < min[i] as f64 {
                fixed[i] = true;
                newly = true;
            }
        }
        if !newly {
            return (0..n)
                .map(|i| {
                    if w[i] <= 0 {
                        0.0
                    } else if fixed[i] {
                        min[i] as f64
                    } else {
                        w[i] as f64 * ratio
                    }
                })
                .collect();
        }
    }
    (0..n)
        .map(|i| if w[i] <= 0 { 0.0 } else { min[i] as f64 })
        .collect()
}

/// 누적 좌표를 반올림한 경계 — 나머지는 마지막 칸이 받는다.
fn rounded_boundaries(sizes: &[f64]) -> Vec<i64> {
    let mut out = Vec::with_capacity(sizes.len() + 1);
    let mut acc = 0f64;
    out.push(0);
    for s in sizes {
        acc += s;
        out.push(acc.round() as i64);
    }
    out
}

/// 가장 넓은 줄의 칸 너비 합(HWPUNIT). 합친 칸은 걸친 줄마다 센다.
pub(super) fn widest_row_width(table: &Table) -> i64 {
    let rows = usize::from(table.row_count);
    let mut row_w = vec![0i64; rows];
    for cell in &table.cells {
        let r0 = usize::from(cell.row).min(rows);
        let r1 = (r0 + usize::from(cell.row_span.max(1))).min(rows);
        for w in &mut row_w[r0..r1] {
            *w += i64::from(cell.width);
        }
    }
    row_w.into_iter().max().unwrap_or(0)
}

/// 칸 너비 합을 `target`(HWPUNIT)으로 비례 조절한다. 칸마다 너비 변화량을 돌려준다(바뀐 것이 없으면 `None`).
///
/// 줄마다 경계가 같은 표(`Table::column_bounds`)는 열 단위 물 채우기(한/글 실측 규칙). 줄마다 경계가 다른 표는
/// 실측이 없어 줄마다 경계 좌표를 같은 비율로 옮기고 칸마다 최소만 지킨다.
pub(super) fn scale_widths(table: &mut Table, target: i64) -> Option<Vec<i64>> {
    let target = target.max(1);
    let padding = table.padding;
    let mut deltas = vec![0i64; table.cells.len()];
    if let Some(xs) = table.column_bounds() {
        let cols = usize::from(table.col_count);
        let w: Vec<i64> = (0..cols).map(|c| xs[c + 1] - xs[c]).collect();
        // 열 최소 = 그 열을 지나는 칸들의 「한 열 몫 최소」 중 가장 큰 값(합친 칸은 최소 / 열 수).
        let mut min = vec![0i64; cols];
        for cell in &table.cells {
            let span = usize::from(cell.col_span.max(1));
            let per_col = min_cell_width(cell, &padding) / span as i64;
            for m in min
                .iter_mut()
                .skip(usize::from(cell.col))
                .take(span.min(cols.saturating_sub(usize::from(cell.col))))
            {
                *m = (*m).max(per_col);
            }
        }
        let nx = rounded_boundaries(&water_fill(&w, &min, target));
        for (i, cell) in table.cells.iter().enumerate() {
            let c0 = usize::from(cell.col).min(cols);
            let c1 = (usize::from(cell.col) + usize::from(cell.col_span.max(1))).min(cols);
            deltas[i] = (nx[c1] - nx[c0]).max(0) - i64::from(cell.width);
        }
    } else {
        let widest = widest_row_width(table);
        if widest <= 0 {
            return None;
        }
        let ratio = target as f64 / widest as f64;
        let rows = usize::from(table.row_count);
        // 칸마다 제 첫 줄에서의 시작 x(위에서 내려온 합친 칸도 그 줄 x 에 들어간다).
        let mut starts = vec![0i64; table.cells.len()];
        for r in 0..rows {
            let mut covering: Vec<usize> = (0..table.cells.len())
                .filter(|&i| {
                    let c = &table.cells[i];
                    usize::from(c.row) <= r
                        && r < usize::from(c.row) + usize::from(c.row_span.max(1))
                })
                .collect();
            covering.sort_by_key(|&i| table.cells[i].col);
            let mut x = 0i64;
            for i in covering {
                if usize::from(table.cells[i].row) == r {
                    starts[i] = x;
                }
                x += i64::from(table.cells[i].width);
            }
        }
        for (i, cell) in table.cells.iter().enumerate() {
            let x0 = starts[i];
            let x1 = x0 + i64::from(cell.width);
            let new_w = ((x1 as f64 * ratio).round() as i64 - (x0 as f64 * ratio).round() as i64)
                .max(min_cell_width(cell, &padding));
            deltas[i] = new_w - i64::from(cell.width);
        }
    }
    if deltas.iter().all(|&d| d == 0) {
        return None;
    }
    for (cell, &d) in table.cells.iter_mut().zip(&deltas) {
        if d == 0 {
            continue;
        }
        cell.width = (i64::from(cell.width) + d).clamp(0, i64::from(u32::MAX)) as u32;
        // HWP 저장의 텍스트 영역 폭도 같은 변화량으로 옮긴다(`apply_cell_resize_updates` 와 같음).
        cell.shift_text_area_width(d);
    }
    Some(deltas)
}

/// 줄 선언 높이 `D[r]` — 한 줄짜리 칸의 최대. 한 줄짜리 칸이 없는 줄은 걸친 칸에서 거꾸로 푼다(못 풀면 0).
fn declared_rows(table: &Table) -> Vec<i64> {
    let rows = usize::from(table.row_count);
    let mut d: Vec<Option<i64>> = vec![None; rows];
    for cell in &table.cells {
        if cell.row_span <= 1 && usize::from(cell.row) < rows {
            let r = usize::from(cell.row);
            d[r] = Some(d[r].unwrap_or(0).max(i64::from(cell.height)));
        }
    }
    // 여러 줄 칸에서 모르는 줄이 하나뿐이면 푼다 — 더 못 풀 때까지.
    loop {
        let mut progressed = false;
        for cell in &table.cells {
            let r0 = usize::from(cell.row);
            let r1 = (r0 + usize::from(cell.row_span.max(1))).min(rows);
            if r1 <= r0 + 1 {
                continue;
            }
            let unknown: Vec<usize> = (r0..r1).filter(|&r| d[r].is_none()).collect();
            if unknown.len() == 1 {
                let known: i64 = (r0..r1).filter_map(|r| d[r]).sum();
                d[unknown[0]] = Some((i64::from(cell.height) - known).max(0));
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
    d.into_iter().map(|v| v.unwrap_or(0)).collect()
}

/// 줄 높이 합을 `target`(HWPUNIT, 그려진 높이)으로 비례 조절한다. 바뀐 것이 없으면 false.
///
/// - `drawn_rows` = 끌기 전 그려진 줄 높이(내용에 밀려 선언보다 긴 줄 포함).
/// - `floors[i]` = 칸 `i` 자기 내용 높이(줄일 때만 쓴다, 늘릴 때는 비어 있어도 된다).
pub(super) fn scale_heights(
    table: &mut Table,
    target: i64,
    drawn_rows: &[i64],
    floors: &[i64],
) -> bool {
    let rows = usize::from(table.row_count);
    if rows == 0 {
        return false;
    }
    let d = declared_rows(table);
    let excess: Vec<i64> = (0..rows)
        .map(|r| (drawn_rows.get(r).copied().unwrap_or(d[r]) - d[r]).max(0))
        .collect();
    let s0: i64 = d.iter().sum();
    if s0 <= 0 {
        return false;
    }
    let s1 = (target - excess.iter().sum::<i64>()).max(0);
    let ratio = s1 as f64 / s0 as f64;
    let mut ys = Vec::with_capacity(rows + 1);
    let mut acc = 0i64;
    ys.push(0i64);
    for &h in &d {
        acc += h;
        ys.push(acc);
    }
    // 반올림 나머지는 마지막 줄이 받는다(마지막 경계 = s1).
    let ny: Vec<i64> = ys
        .iter()
        .enumerate()
        .map(|(k, &y)| {
            if k == rows {
                s1
            } else {
                (y as f64 * ratio).round() as i64
            }
        })
        .collect();
    let shrinking = ratio < 1.0;
    let mut changed = false;
    for i in 0..table.cells.len() {
        let (r0, r1, h) = {
            let c = &table.cells[i];
            let r0 = usize::from(c.row).min(rows);
            let r1 = (usize::from(c.row) + usize::from(c.row_span.max(1))).min(rows);
            (r0, r1, i64::from(c.height))
        };
        if r1 <= r0 {
            continue;
        }
        let span_old = ys[r1] - ys[r0];
        // 줄 높이를 정하는 칸이면 경계 차, 같은 줄에서 더 낮던 칸이면 제 높이에 비율.
        let base = if h + SAME_BOUNDARY_HU >= span_old {
            ny[r1] - ny[r0]
        } else {
            (h as f64 * ratio).round() as i64
        };
        let mut new_h = base + excess[r0..r1].iter().sum::<i64>();
        if shrinking {
            if let Some(&floor) = floors.get(i) {
                new_h = new_h.max(floor);
            }
        }
        let new_h = new_h.clamp(1, i64::from(u32::MAX));
        if new_h != h {
            table.cells[i].height = new_h as u32;
            changed = true;
        }
    }
    changed
}
