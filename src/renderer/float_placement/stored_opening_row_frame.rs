//! 첫 개체 상자가 완결 행의 빈 띠에서 닫히는 원본 그리드.

use super::{is_para_topbottom_float, stored_complete_column_frame, stored_plain_cell_ink_height};
use crate::model::table::{Table, TablePageBreak};

pub(crate) struct StoredOpeningRowFrame {
    /// 첫 조각에서 내용과 여백을 인증한 행만 포함한다.
    pub row_heights: Vec<i32>,
    pub end_row: usize,
}

impl StoredOpeningRowFrame {
    /// 인증하지 않은 이후 행은 실제 내용으로 측정한 높이를 유지한다.
    pub fn apply_to(&self, rows: &mut [f64], dpi: f64) {
        for (target, source) in rows.iter_mut().zip(&self.row_heights) {
            *target = crate::renderer::hwpunit_to_px(*source, dpi);
        }
    }
}

/// 개체 높이는 첫 조각, 칸 높이는 보조 행 상자일 수 있다. 선택 행의 저장 줄과
/// 활성 여백이 실제 개체 안에 들어갈 때만 마지막 빈 띠를 그 경계에서 닫는다.
/// 호출자는 원본 저장 프로필과 해당 표의 재조판 여부를 별도로 확인한다.
///
/// 병합 칸은 닫는 경계를 가로지르지 않을 때만 인증하고, 걸친 행들의 합 안에서 잉크를
/// 대조한다. 글자처럼 취급하는 개체·수식은 저장 줄 상자가 그 높이를 이미 품으므로
/// 같은 줄 사다리로 잰다. 마지막 행 안에서 닫히는 개체는 표 전체가 첫 조각이다.
pub(crate) fn stored_plain_opening_row_frame(table: &Table) -> Option<StoredOpeningRowFrame> {
    let count = usize::from(table.row_count);
    if count < 2
        || table.common.treat_as_char
        || table.common.size_protect
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !is_para_topbottom_float(&table.common)
        || table.common.height == 0
        || table.common.height > i32::MAX as u32
        || !stored_complete_column_frame(table)
    {
        return None;
    }
    let has_spans = table.cells.iter().any(|cell| cell.row_span != 1);
    let mut rows = table
        .get_raw_row_heights()
        .into_iter()
        .map(|height| i32::try_from(height).ok().filter(|height| *height > 0))
        .collect::<Option<Vec<_>>>()?;
    if rows.len() != count {
        return None;
    }
    let mut prefix = i64::from(table.outer_cell_spacing_hu());
    // 병합 없는 표의 마지막 행은 종전처럼 후보에서 제외한다.
    let candidates = if has_spans { count } else { count - 1 };
    for last in 0..candidates {
        prefix += i64::from(rows[last]);
        if last > 0 {
            prefix += i64::from(table.cell_spacing);
        }
        let surplus = prefix - i64::from(table.common.height);
        if surplus == 0 {
            // 원래 행 경계에서 정확히 닫히는 기존 계약은 보조 높이를 바꾸지 않는다.
            return None;
        }
        if surplus < 0 {
            continue;
        }
        let closing = i32::try_from(i64::from(rows[last]) - surplus).ok()?;
        if closing <= 0 {
            return None;
        }
        rows[last] = closing;
        for cell in table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) <= last)
        {
            let top = usize::from(cell.row);
            let end = top + usize::from(cell.row_span.max(1));
            // 닫는 경계를 가로지르는 병합 칸의 상자는 경계 앞뒤를 함께 소유한다.
            if end > last + 1 {
                return None;
            }
            let ink = if has_spans {
                stored_line_owned_cell_ink_height(cell)?
            } else {
                stored_plain_cell_ink_height(cell)?
            };
            let padding = cell.effective_padding(&table.padding);
            let frame = rows[top..end]
                .iter()
                .map(|row| i64::from(*row))
                .sum::<i64>()
                + table.inner_cell_spacing_hu(end - top);
            if padding.top < 0
                || padding.bottom < 0
                || i64::from(ink) + i64::from(padding.top) + i64::from(padding.bottom) > frame
            {
                return None;
            }
        }
        rows.truncate(last + 1);
        return Some(StoredOpeningRowFrame {
            row_heights: rows,
            end_row: last + 1,
        });
    }
    None
}

/// 저장 줄 상자가 높이를 품는 개체만 가진 칸의 잉크 끝.
/// 자리차지·어울림 개체는 줄 사다리 밖의 상자를 가지므로 인증하지 않는다.
fn stored_line_owned_cell_ink_height(cell: &crate::model::table::Cell) -> Option<i32> {
    cell.paragraphs
        .iter()
        .all(crate::renderer::cell_paragraph_keeps_stored_line_frame)
        .then(|| super::stored_cell_ink_height(cell, 0, false, |_| Some(0)))
        .flatten()
}
