//! 저장 글줄과 병합 셀의 물리 높이 제약으로 닫힌 표의 행.

use crate::model::control::Control;
use crate::model::shape::{SizeCriterion, VertAlign};
use crate::model::style::{BorderLineType, CenterLine, HeadType};
use crate::model::table::{Cell, Table};
use crate::renderer::style_resolver::{ResolvedBorderStyle, ResolvedStyleSet};

use super::{complete_declared_column_grid, stored_plain_cell_ink_height};

fn saved_cell_floor(table: &Table, cell: &Cell) -> Option<i32> {
    let declared = i32::try_from(cell.height).ok()?;
    let padding = cell.effective_padding(&table.padding);
    if padding.top < 0 || padding.bottom < 0 {
        return None;
    }
    let ink_end = stored_plain_cell_ink_height(cell)?;
    let content = ink_end
        .checked_add(i32::from(padding.top))?
        .checked_add(i32::from(padding.bottom))?;
    Some(declared.max(content))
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
        .flat_map(|(index, para)| para.controls.iter().map(move |control| (index, control)));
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
