//! 저장 글줄과 병합 셀의 물리 높이 제약으로 닫힌 표의 행.

use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{SizeCriterion, VertAlign};
use crate::model::style::{BorderLineType, CenterLine, HeadType};
use crate::model::table::{Cell, Table};
use crate::renderer::style_resolver::{ResolvedBorderStyle, ResolvedStyleSet};

use super::complete_declared_column_grid;

// 텍스트만 있는 칸의 높이는 글꼴 교체로 달라질 수 있다. 마지막 줄의
// 그림이 행의 아래끝을 확정할 때만 그 그림까지의 저장 줄을 보존한다.
fn ends_in_inline_picture(cell: &Cell) -> bool {
    let Some(last) = cell.paragraphs.last() else {
        return false;
    };
    last.controls
        .iter()
        .any(|control| matches!(control, Control::Picture(_)))
        && super::stored_control_line_indices(last).is_some_and(|owners| {
            last.controls.iter().zip(owners).any(|(control, line)| {
                matches!(control, Control::Picture(_)) && line + 1 == last.line_segs.len()
            })
        })
}

fn saved_cell_floor(table: &Table, cell: &Cell) -> Option<i32> {
    let declared = i32::try_from(cell.height).ok()?;
    let padding = cell.effective_padding(&table.padding);
    if padding.top < 0 || padding.bottom < 0 {
        return None;
    }
    let picture_end = ends_in_inline_picture(cell);
    // 글자처럼 놓인 그림의 점유 높이가 소속 줄과 같으면 줄 끝에 이미 포함돼 있다.
    // 떠 있는 그림이나 크기가 달라진 그림은 이 행의 높이를 증명하지 못한다.
    let ink_end = super::stored_cell_ink_height(cell, 0, false, |para| {
        (para.controls.is_empty()
            || (picture_end
                && super::stored_row_picture_frame::controls_preserve_stored_picture_lines(para)))
        .then_some(0)
    })?;
    let content = ink_end
        .checked_add(i32::from(padding.top))?
        .checked_add(i32::from(padding.bottom))?;
    Some(declared.max(content))
}

/// #8481 병합 셀이 걸친 표에서는 단일 행의 줄 수만 바꿔 높이를 다시 정할 수 없다.
/// 저장 줄 끝과 여백이 선언보다 큰 행 높이를 결정하고 표 전체 높이까지
/// 일치할 때만 그 줄 구성을 렌더 사본에 표시한다. 독립 행의 재조판은 유지한다.
pub(crate) fn mark_stored_row_owners<S: crate::storage::Storage>(
    table: &mut Table,
    storage: &S,
) -> Result<bool, S::Error> {
    if !table.common.treat_as_char
        || !table.cells.iter().any(|cell| cell.row_span > 1)
        || !table.cells.iter().any(ends_in_inline_picture)
    {
        return Ok(false);
    }
    storage.bytes(usize::from(table.row_count) * std::mem::size_of::<i32>())?;
    let Some(rows) = closed_row_heights(table) else {
        return Ok(false);
    };
    let mut changed = false;
    for index in 0..table.cells.len() {
        let cell = &table.cells[index];
        if cell.row_span != 1 || cell.line_wrap != 0 || !ends_in_inline_picture(cell) {
            continue;
        }
        // closed_row_heights가 단일 행 셀의 행 번호와 높이를 검증했다.
        let height = rows[usize::from(cell.row)];
        if i64::from(height) <= i64::from(cell.height)
            || saved_cell_floor(table, cell) != Some(height)
        {
            continue;
        }
        for paragraph in &mut table.cells[index].paragraphs {
            if paragraph.line_segs.len() > 1 {
                paragraph.layout_owns_row_height = true;
                changed = true;
            }
        }
    }
    Ok(changed)
}

/// 단일 행 셀의 높이 하한 합이 저장 개체를 정확히 닫고,
/// 같은 행들을 걸치는 셀의 글줄과 선언도 각각 그 안에 들어야 한다.
pub(super) fn closed_row_heights(table: &Table) -> Option<Vec<i32>> {
    let row_count = usize::from(table.row_count);
    if !table.common.treat_as_char
        || row_count < 2
        || row_count > table.cells.len()
        || table.cell_spacing < 0
    {
        return None;
    }
    let mut rows = vec![0_i32; row_count];
    for cell in table.cells.iter().filter(|cell| cell.row_span == 1) {
        let row = rows.get_mut(usize::from(cell.row))?;
        *row = (*row).max(saved_cell_floor(table, cell)?);
    }
    let physical_height = rows.iter().map(|&height| i64::from(height)).sum::<i64>()
        + table.inner_cell_spacing_hu(row_count)
        + i64::from(table.outer_cell_spacing_hu());
    if rows.contains(&0)
        || physical_height != i64::from(table.common.height)
        || !complete_declared_column_grid(table)
    {
        return None;
    }
    for cell in table.cells.iter().filter(|cell| cell.row_span > 1) {
        let start = usize::from(cell.row);
        let span = usize::from(cell.row_span);
        let supported_height = rows
            .get(start..start + span)?
            .iter()
            .map(|&height| i64::from(height))
            .sum::<i64>()
            + table.inner_cell_spacing_hu(span);
        if supported_height < i64::from(saved_cell_floor(table, cell)?) {
            return None;
        }
    }
    Some(rows)
}

pub(crate) enum SparseTextRows {
    /// 저장 격자와 표 높이가 일치해 행별 경계를 그대로 쓸 수 있다.
    Closed(Vec<i32>),
    /// 원본 셀의 행 합이 표보다 커서 열 때와 같은 높이 맞춤이 필요하다.
    Overfull,
}

pub(crate) fn closed_sparse_text_rows(table: &Table) -> Option<Vec<i32>> {
    match sparse_text_rows(table)? {
        SparseTextRows::Closed(rows) => Some(rows),
        SparseTextRows::Overfull => None,
    }
}

/// A saved text grid may contain rows that are wholly covered by merged cells.
/// The stored line ends and cell declarations still define its earliest
/// boundaries, including zero-height rows. Only a grid that closes within HU
/// rounding supplies row boxes. A shorter declaration can still require fitting.
pub(crate) fn sparse_text_rows(table: &Table) -> Option<SparseTextRows> {
    let rows = solve_sparse_text_rows(table)?;
    let target = f64::from(i32::try_from(table.common.height).ok()?);
    if target < rows.iter().sum::<f64>() {
        if let Some(padded) = padded_sparse_text_rows(table) {
            return Some(SparseTextRows::Closed(padded));
        }
        // 편집 명령이 저장 태그를 유지하며 새 줄을 발행한 셀은 제외한다. 안 여백 편집도
        // 글줄을 다시 짜므로 여기서 걸린다. 저장값만으로는 열 때부터 넘치던 칸과 구분할 수 없다.
        return table
            .cells
            .iter()
            .flat_map(|cell| &cell.paragraphs)
            .all(|p| !p.cell_lines_edited && p.layout_space_metrics.is_empty())
            .then_some(SparseTextRows::Overfull);
    }
    close_sparse_rows(rows, target).map(SparseTextRows::Closed)
}

/// 칸 여백을 편집한 뒤에도 종전 본체 높이가 남아 있는 문서.
fn padded_sparse_text_rows(table: &Table) -> Option<Vec<i32>> {
    if !table.common.treat_as_char
        || table.cell_spacing != 0
        || table.common.size_protect
        || table.common.height == 0
        || table.caption.is_some()
    {
        return None;
    }
    let mut padded = table.cells.iter().filter_map(|cell| {
        let pad = cell.effective_vertical_padding_hu(&table.padding);
        (pad > 0).then_some(pad)
    });
    let delta = u32::try_from(padded.next()?).ok()?;
    if padded.next().is_some() {
        return None;
    }
    let total = table.common.height.checked_add(delta)?;
    sparse_text_rows_at_height(table, total)
        .or_else(|| sparse_text_rows_at_height(table, total.checked_sub(1)?))
}

/// 저장된 본체 또는 본체를 단독으로 담은 줄의 높이와 칸 경계를 대조한다.
pub(crate) fn sparse_text_rows_at_height(table: &Table, height: u32) -> Option<Vec<i32>> {
    close_sparse_rows(
        solve_sparse_text_rows(table)?,
        f64::from(i32::try_from(height).ok()?),
    )
}

fn close_sparse_rows(mut rows: Vec<f64>, target: f64) -> Option<Vec<i32>> {
    let remainder = target - rows.iter().sum::<f64>();
    if !(0.0..=1.0).contains(&remainder) {
        return None;
    }
    *rows.iter_mut().rev().find(|height| **height > 0.0)? += remainder;
    Some(rows.into_iter().map(|height| height as i32).collect())
}

/// 표 높이와 비교하기 전의 행. 칸을 편집한 직후에는 표 높이가 옛 값이라 행만 쓴다.
pub(crate) fn solve_sparse_text_rows(table: &Table) -> Option<Vec<f64>> {
    let row_count = usize::from(table.row_count);
    if !table.common.treat_as_char
        || table.cell_spacing != 0
        || row_count < 2
        || !table.cells.iter().any(|cell| cell.row_span > 1)
        || !complete_declared_column_grid(table)
    {
        return None;
    }
    let mut rows = vec![0.0; row_count];
    let mut constraints = Vec::with_capacity(table.cells.len());
    for cell in &table.cells {
        let padding = cell.effective_padding(&table.padding);
        if padding.top < 0 || padding.bottom < 0 {
            return None;
        }
        let first_origin = cell.paragraphs.first()?.line_segs.first()?.vertical_pos;
        if first_origin < 0 {
            return None;
        }
        let ink_end = super::stored_cell_ink_height(cell, first_origin, false, |para| {
            para.controls.is_empty().then_some(0)
        })?;
        let floor = ink_end
            .checked_add(i32::from(padding.top))?
            .checked_add(i32::from(padding.bottom))?
            .max(i32::try_from(cell.height).ok()?);
        constraints.push((
            usize::from(cell.row),
            usize::from(cell.row_span),
            f64::from(floor),
        ));
    }
    (super::super::height_measurer::solve_rowspan_row_heights(&constraints, &mut rows)
        && rows.contains(&0.0))
    .then_some(rows)
}

/// 보이는 행 경계가 개체 높이와 병합 칸의 저장 높이로 확정된 그림 표를 보존한다.
pub(super) fn closed_picture_row_heights(
    table: &Table,
    styles: &ResolvedStyleSet,
) -> Option<Vec<i32>> {
    let row_count = usize::from(table.row_count);
    if !table.common.treat_as_char
        || table.common.width_criterion != SizeCriterion::Absolute
        || table.common.height_criterion != SizeCriterion::Absolute
        || table.cell_spacing != 0
        || !table.zones.is_empty()
        || row_count < 2
        || row_count > table.cells.len()
        || !table.cells.iter().any(|cell| {
            cell.paragraphs.iter().any(|para| {
                para.controls
                    .iter()
                    .any(|c| matches!(c, Control::Picture(_)))
            })
        })
    {
        return None;
    }
    let mut spans = vec![Vec::new(); row_count];
    for cell in &table.cells {
        let start = usize::from(cell.row);
        let end = start + usize::from(cell.row_span);
        let height = i32::try_from(cell.height).ok()?;
        if end <= start || end > row_count || height <= 0 {
            return None;
        }
        spans[start].push((end, height));
    }
    let target = i32::try_from(table.common.height).ok()?;
    let (lower, upper) = closed_boundary_ranges(&spans, target)?;
    if !complete_declared_column_grid(table) {
        return None;
    }
    for row in 1..row_count {
        if lower[row] != upper[row] && !invisible_boundary(table, styles, row as u16) {
            return None;
        }
    }
    for cell in &table.cells {
        let start = usize::from(cell.row);
        let end = start + usize::from(cell.row_span);
        let allocated = lower[end] - lower[start];
        let padding = cell.effective_padding(&table.padding);
        if padding.top < 0 || padding.bottom < 0 {
            return None;
        }
        let content = picture_cell_end(cell)?
            .checked_add(i32::from(padding.top))?
            .checked_add(i32::from(padding.bottom))?;
        if content > allocated {
            return None;
        }
    }
    Some(lower.windows(2).map(|pair| pair[1] - pair[0]).collect())
}

/// 각 셀 h는 그 셀이 걸친 행 경계들 사이의 최소 거리이다.
fn closed_boundary_ranges(
    spans: &[Vec<(usize, i32)>],
    target: i32,
) -> Option<(Vec<i32>, Vec<i32>)> {
    let mut lower = vec![0_i32; spans.len() + 1];
    for (start, outgoing) in spans.iter().enumerate() {
        // 저장 높이를 가진 단일 행 셀이 없으면 경계 사이의 순서를 보증할 수 없다.
        if !outgoing.iter().any(|&(end, _)| end == start + 1) {
            return None;
        }
        for &(end, height) in outgoing {
            lower[end] = lower[end].max(lower[start].checked_add(height)?);
        }
    }
    if lower[spans.len()] != target {
        return None;
    }
    let mut upper = vec![target; spans.len() + 1];
    for (start, outgoing) in spans.iter().enumerate().rev() {
        for &(end, height) in outgoing {
            upper[start] = upper[start].min(upper[end].checked_sub(height)?);
        }
    }
    Some((lower, upper))
}

fn picture_cell_end(cell: &Cell) -> Option<i32> {
    let text_end = super::stored_cell_ink_height(cell, 0, false, |_| Some(0))?;
    let mut controls = cell
        .paragraphs
        .iter()
        .enumerate()
        .flat_map(|(index, para)| para.controls.iter().map(move |control| (index, control)))
        .filter(|(index, control)| !line_holds_inline_picture(&cell.paragraphs[*index], control));
    let Some((index, control)) = controls.next() else {
        return Some(text_end);
    };
    let Control::Picture(picture) = control else {
        return None;
    };
    let common = &picture.common;
    let [owner] = cell.paragraphs[index].line_segs.as_slice() else {
        return None;
    };
    let height = super::picture_flow_frame_size_hu(picture)
        .1
        .max(super::signed_hwpunit(common.height));
    if controls.next().is_some()
        || !super::is_para_topbottom_float(common)
        || common.width_criterion != SizeCriterion::Absolute
        || common.height_criterion != SizeCriterion::Absolute
        || !common.flow_with_text
        || common.allow_overlap
        || common.vert_align != VertAlign::Top
        || common.margin.top != 0
        || common.margin.bottom != 0
        || picture.caption.is_some()
        || picture.shape_attr.rotation_angle.rem_euclid(360) != 0
        || super::topbottom_host_line_below(owner, common)
        || height <= 0
    {
        return None;
    }
    // 첫 그림의 기본 배치와 뒤 호스트가 소비하는 저장 프레임을 각각 확인한다.
    // 저장 원점보다 앞에 다시 걸리는 그림도 같은 칸 안에서 점유하도록
    // 회수되지 않은 양수 전진까지 포함해 상한을 잡는다.
    let flow_end = owner
        .vertical_pos
        .checked_add(super::topbottom_flow_vertical_offset_hu(common))?
        .checked_add(height)?;
    if index == 0 {
        if owner.vertical_pos != 0 || super::signed_hwpunit(common.vertical_offset) < 0 {
            return None;
        }
        return Some(text_end.max(flow_end));
    }
    let shared = super::stored_cell_flow_picture_frame(&cell.paragraphs, index, picture, true)?;
    Some(text_end.max(flow_end).max(shared.bottom_hu))
}

/// 글자처럼 놓인 그림 하나를 저장 줄이 온전히 담으면 그 줄의 끝이 그림의 끝이다.
fn line_holds_inline_picture(para: &Paragraph, control: &Control) -> bool {
    let (Control::Picture(picture), [_], [line]) =
        (control, para.controls.as_slice(), para.line_segs.as_slice())
    else {
        return false;
    };
    picture.common.treat_as_char
        && picture.caption.is_none()
        && picture.shape_attr.rotation_angle.rem_euclid(360) == 0
        && i64::from(line.line_height)
            >= i64::from(picture.common.height)
                + i64::from(picture.common.margin.top)
                + i64::from(picture.common.margin.bottom)
}

/// 병합 칸이 가린 경계에 빈 칸의 같은 세로선만 남으면 안쪽 행 분배는
/// 그림이나 괘선 위치에 영향을 주지 않는다.
fn invisible_boundary(table: &Table, styles: &ResolvedStyleSet, row: u16) -> bool {
    (0..table.col_count).all(|col| {
        let (Some(above), Some(below)) = (table.cell_at(row - 1, col), table.cell_at(row, col))
        else {
            return false;
        };
        if std::ptr::eq(above, below) {
            return true;
        }
        let spacer_style = above
            .border_fill_id
            .checked_sub(1)
            .and_then(|index| styles.border_styles.get(usize::from(index)));
        above.col == below.col
            && above.col_span == below.col_span
            && above.width == below.width
            && above.border_fill_id == below.border_fill_id
            && spacer_style.is_some_and(|style| {
                unfilled(style)
                    && style.borders[2..]
                        .iter()
                        .all(|line| line.line_type == BorderLineType::None)
                    && style.borders[..2].iter().all(|line| {
                        matches!(line.line_type, BorderLineType::None | BorderLineType::Solid)
                    })
            })
            && [above, below].iter().all(|cell| {
                cell.paragraphs.iter().all(|para| {
                    para.text.is_empty()
                        && para.controls.is_empty()
                        && styles
                            .para_styles
                            .get(usize::from(para.para_shape_id))
                            .is_some_and(|style| {
                                style.head_type == HeadType::None
                                    && (style.border_fill_id == 0
                                        || styles
                                            .border_styles
                                            .get(usize::from(style.border_fill_id) - 1)
                                            .is_some_and(|border| {
                                                unfilled(border)
                                                    && border.borders.iter().all(|line| {
                                                        line.line_type == BorderLineType::None
                                                    })
                                            }))
                            })
                })
            })
    })
}

fn unfilled(style: &ResolvedBorderStyle) -> bool {
    style.fill_color.is_none()
        && style.pattern.is_none()
        && style.gradient.is_none()
        && style.image_fill.is_none()
        && style.diagonal_attr & 0xfc == 0
        && style.center_line == CenterLine::None
}
