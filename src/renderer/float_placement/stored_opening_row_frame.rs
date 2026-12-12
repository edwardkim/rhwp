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
///
/// 병합 칸 인증은 칸 안 중첩 표(`cell_hosted`)에만 쓴다. 본문에 직접 놓인 병합 표의 첫 조각은
/// 본문 쪽 나눔의 행 이월·빈 띠 계약이 소유하며, 개체 높이로 행 상자를 다시 닫으면 그 계약과
/// 어긋난다(`rowbreak_carried_row_band`, `rowbreak_short_row_whole_carry`,
/// `issue_7732_rowbreak_page_end_rows` 의 한/글 대조 쪽 경계).
pub(crate) fn stored_plain_opening_row_frame(
    table: &Table,
    cell_hosted: bool,
) -> Option<StoredOpeningRowFrame> {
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
    if has_spans && !cell_hosted {
        return None;
    }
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
        let before = prefix;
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
        let mut closed = rows.clone();
        closed[last] = closing;
        if cells_fit_stored_rows(table, &closed, last + 1, has_spans) {
            closed.truncate(last + 1);
            return Some(StoredOpeningRowFrame {
                row_heights: closed,
                end_row: last + 1,
            });
        }
        // 닫는 행의 칸이 남은 띠에 들어가지 않으면 그 행은 다음 조각에서 시작하고, 첫 조각은
        // 앞 행 경계와 빈 띠로 닫힌다. 병합 칸 선언의 잉여를 끝 행에 더한 높이로는 저장 개체
        // 상자에 들어가지 않으므로, 앞 행들은 원래 행 높이를 쓴다(조달청 설계 평가지침 대비표
        // 33쪽 개정안 열: 개체 34383HU = 행 0~2 34073HU + 310HU, 한/글 2024 Print 는 행 2 를
        // 3482HU 로 그리고 쪽 프레임 안에서 닫는다).
        if !has_spans || last == 0 {
            return None;
        }
        let band = i32::try_from(i64::from(table.common.height) - before).ok()?;
        // 닫는 행의 모든 칸이 첫 저장 줄을 남은 띠에 놓을 수 있으면 그 행은 이 조각에서 열려
        // 줄 단위로 나뉜다. 한 칸이라도 첫 줄을 놓지 못할 때만 행 전체가 다음 조각으로 간다
        // (`samples/inner-table-01.hwp` 중첩 표: 띠 34378HU 에 행 6 의 첫 줄 1582HU 가 들어가
        // 행 6 이 쪽을 넘어 나뉜다).
        let row_opens_in_band = table
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == last)
            .all(|cell| {
                let padding = cell.effective_padding(&table.padding);
                cell.paragraphs
                    .first()
                    .and_then(|para| para.line_segs.first())
                    .is_some_and(|line| {
                        i64::from(padding.top)
                            + i64::from(line.line_height)
                            + i64::from(padding.bottom)
                            <= i64::from(band)
                    })
            });
        if row_opens_in_band {
            return None;
        }
        let mut opened = rows.clone();
        opened[last - 1] = opened[last - 1].checked_add(band)?;
        if !cells_fit_stored_rows(table, &opened, last, true) {
            return None;
        }
        opened.truncate(last);
        return Some(StoredOpeningRowFrame {
            row_heights: opened,
            end_row: last,
        });
    }
    None
}

/// `end` 행 앞의 칸이 모두 그 경계 안에서 끝나고, 저장 줄 잉크와 안여백이 걸친 행 합에 든다.
fn cells_fit_stored_rows(table: &Table, rows: &[i32], end: usize, has_spans: bool) -> bool {
    table
        .cells
        .iter()
        .filter(|cell| usize::from(cell.row) < end)
        .all(|cell| {
            let top = usize::from(cell.row);
            let bottom = top + usize::from(cell.row_span.max(1));
            // 닫는 경계를 가로지르는 병합 칸의 상자는 경계 앞뒤를 함께 소유한다.
            if bottom > end {
                return false;
            }
            let ink = if has_spans {
                stored_line_owned_cell_ink_height(cell)
            } else {
                stored_plain_cell_ink_height(cell)
            };
            let Some(ink) = ink else {
                return false;
            };
            let padding = cell.effective_padding(&table.padding);
            let frame = rows[top..bottom]
                .iter()
                .map(|row| i64::from(*row))
                .sum::<i64>()
                + table.inner_cell_spacing_hu(bottom - top);
            padding.top >= 0
                && padding.bottom >= 0
                && i64::from(ink) + i64::from(padding.top) + i64::from(padding.bottom) <= frame
        })
}

/// 저장 줄 상자가 높이를 품는 개체만 가진 칸의 잉크 끝.
/// 자리차지·어울림 개체는 줄 사다리 밖의 상자를 가지므로 인증하지 않는다.
fn stored_line_owned_cell_ink_height(cell: &crate::model::table::Cell) -> Option<i32> {
    cell.paragraphs
        .iter()
        .all(crate::renderer::cell_paragraph_is_line_box_owned)
        .then(|| super::stored_cell_ink_height(cell, 0, false, |_| Some(0)))
        .flatten()
}
