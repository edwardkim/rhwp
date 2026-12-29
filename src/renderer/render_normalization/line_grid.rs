//! 편집 용지의 줄 격자를 쓰는 문단의 줄을 격자 자리로 옮긴다(렌더 사본에서만).
//!
//! 구역에 줄 격자가 있고 문단 모양이 「편집 용지의 줄 격자 사용」(bit 8)이면 한컴은 줄 높이와
//! 줄 간격의 합을 격자 배수로 올려 한 줄의 자리로 삼고 글줄을 그 가운데에 놓는다. 문단은 앞 문단
//! 끝을 격자로 올린 자리에 문단 앞 간격을 더하고 다시 격자로 올린 자리에서 시작한다. 칸의 마지막
//! 줄은 줄 간격을 뺀 줄 높이만 격자 배수로 올려 칸 높이에 든다.
//!
//! 저장 줄의 높이·간격은 글자 크기 그대로이고 세로 위치만 격자를 따른다. 옛 저장본은 가운데로
//! 내린 글줄 위치를, 한컴 2020은 자리의 시작을 적는다. 높이와 간격을 더해 쌓는 측정·배치가 같은
//! 자리를 쓰도록 줄 높이·기준선·간격을 격자 자리로 바꾼다. 글자처럼 취급한 개체의 줄은 개체가 줄
//! 위끝에 놓이므로 줄 자체를 내리고 그만큼을 앞 줄 간격에 싣는다. 글자·칸
//! 격자까지 쓰는 원고지 구역은 `cell_grid`가 맡는다.

use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::style::ParaShape;
use crate::renderer::style_resolver::ResolvedStyleSet;

fn ceil_to(value: i32, grid: i32) -> i32 {
    value
        .saturating_add(grid - 1)
        .div_euclid(grid)
        .saturating_mul(grid)
}

/// 한 줄이 차지하는 격자 자리의 높이와 글줄을 가운데로 내리는 거리.
fn line_slot(height: i32, spacing: i32, grid: i32) -> (i32, i32) {
    let advance = height.saturating_add(spacing);
    let slot = ceil_to(advance.max(1), grid);
    (slot, slot.saturating_sub(advance) / 2)
}

/// 본문 문단의 줄을 격자 자리로 옮긴다. 표 안의 칸도 따로 옮긴다. 바꾼 문단 차례를 돌려준다.
pub(crate) fn project(
    paragraphs: &mut [Paragraph],
    para_shapes: &[ParaShape],
    styles: &ResolvedStyleSet,
    dpi: f64,
    grid: i32,
) -> Vec<usize> {
    project_list(paragraphs, para_shapes, styles, dpi, grid, false)
}

fn project_list(
    paragraphs: &mut [Paragraph],
    para_shapes: &[ParaShape],
    styles: &ResolvedStyleSet,
    dpi: f64,
    grid: i32,
    in_cell: bool,
) -> Vec<usize> {
    let mut changed = Vec::new();
    // 앞 문단이 끝난 자리(옮긴 값과 원래 값)와 앞 문단의 아래 간격.
    let mut previous: Option<(i32, i32, i32)> = None;
    let mut previous_last = 0;
    // 저장 위치가 격자 자리로 증명돼 옮긴 위치와 같은 좌표인가.
    let mut anchored = false;
    for index in 0..paragraphs.len() {
        let mut touched = false;
        for control in &mut paragraphs[index].controls {
            let Control::Table(table) = control else {
                continue;
            };
            for cell in &mut table.cells {
                if cell.text_direction == 0 {
                    touched |=
                        !project_list(&mut cell.paragraphs, para_shapes, styles, dpi, grid, true)
                            .is_empty();
                }
            }
        }
        if touched {
            changed.push(index);
        }
        let (before, after) = styles
            .para_styles
            .get(paragraphs[index].para_shape_id as usize)
            .map_or((0, 0), |style| {
                (
                    crate::renderer::px_to_hwpunit(style.spacing_before, dpi),
                    crate::renderer::px_to_hwpunit(style.spacing_after, dpi),
                )
            });
        let snaps = para_shapes
            .get(paragraphs[index].para_shape_id as usize)
            .is_some_and(|shape| shape.attr1 & (1 << 8) != 0);
        let Some(first) = paragraphs[index].line_segs.first().cloned() else {
            continue;
        };
        let source_end = paragraphs[index].line_segs.last().map_or(0, |line| {
            line.vertical_pos
                .saturating_add(line.line_height)
                .saturating_add(line.line_spacing)
        });
        // 저장 위치가 앞 문단 마지막 줄보다 내려가지 않으면 새 쪽·단이다.
        let restarted = previous.is_some() && first.vertical_pos <= previous_last;
        previous_last = paragraphs[index]
            .line_segs
            .last()
            .map_or(0, |line| line.vertical_pos);
        let flow = previous.filter(|_| !restarted);
        let (_, lead) = line_slot(first.line_height, first.line_spacing, grid);
        // 저장 위치가 격자 자리를 증명하면 그 자리다. 가운데로 내린 위치와 자리의 시작 둘 다 있다.
        let stored_start = [first.vertical_pos.saturating_sub(lead), first.vertical_pos]
            .into_iter()
            .find(|start| *start >= flow.map_or(0, |(end, _, _)| end) && start % grid == 0);
        let natural = match flow {
            Some((end, source_end, _)) => {
                end.saturating_add(first.vertical_pos.saturating_sub(source_end))
            }
            None => first.vertical_pos,
        };
        let start = if !snaps {
            let end = flow.map_or(0, |(end, _, _)| end);
            if (anchored || flow.is_none()) && first.vertical_pos >= end {
                first.vertical_pos
            } else {
                natural
            }
        } else if let Some(stored_start) = stored_start {
            stored_start
        } else if let Some((end, _, gap_after)) = flow {
            let rest = natural.saturating_sub(end).saturating_sub(gap_after).max(0);
            ceil_to(
                ceil_to(end.saturating_add(gap_after), grid).saturating_add(rest),
                grid,
            )
        } else {
            ceil_to(first.vertical_pos.max(0), grid)
        };
        anchored = if snaps {
            stored_start.is_some()
        } else {
            start == first.vertical_pos
        };
        // 개체 줄은 앞 줄이 있을 때만 내릴 수 있다.
        let object_line = snaps
            && paragraphs[index]
                .controls
                .iter()
                .any(Control::is_treat_as_char_object);
        let lowered = if object_line && flow.is_some() {
            lead
        } else {
            0
        };
        // 쪽·칸 맨 앞의 표는 앞 줄이 없으므로 내린 거리를 표의 바깥 위 여백과 줄 높이에 싣는다.
        let mut carried_by_margin = false;
        if object_line && flow.is_none() {
            let paragraph = &mut paragraphs[index];
            if let ([_], Some(table)) = (
                paragraph.line_segs.as_slice(),
                paragraph
                    .controls
                    .iter_mut()
                    .find_map(|control| match control {
                        Control::Table(table) if table.common.treat_as_char => Some(table),
                        _ => None,
                    }),
            ) {
                table.outer_margin_top = table
                    .outer_margin_top
                    .saturating_add(i16::try_from(lead).unwrap_or(0));
                carried_by_margin = true;
            }
        }
        // 문단 간격만으로 쌓는 경로가 격자로 올린 만큼을 놓치지 않게 앞 줄 간격에 싣는다.
        if let Some((end, _, gap_after)) = flow {
            let lift = start
                .saturating_sub(end)
                .saturating_sub(gap_after)
                .saturating_sub(before)
                .saturating_add(lowered);
            if snaps && lift > 0 && lift < grid.saturating_mul(2) {
                if let Some(line) = paragraphs[index - 1].line_segs.last_mut() {
                    line.line_spacing = line.line_spacing.saturating_add(lift);
                }
            }
        }
        let mut y = start;
        let closes_cell = in_cell && index + 1 == paragraphs.len();
        let paragraph = &mut paragraphs[index];
        if snaps {
            // 내린 개체 줄은 다음 줄의 내린 거리까지 제 간격에 싣고 마지막 줄에서 돌려놓는다.
            let mut next_leads: Vec<i32> = Vec::new();
            if lowered > 0 {
                next_leads.extend(
                    paragraph.line_segs[1..]
                        .iter()
                        .map(|line| line_slot(line.line_height, line.line_spacing, grid).1),
                );
                next_leads.push(0);
            }
            let last_line = paragraph.line_segs.len() - 1;
            let mut previous_line = first.vertical_pos;
            for (line_index, line) in paragraph.line_segs.iter_mut().enumerate() {
                let (slot, lead) = line_slot(line.line_height, line.line_spacing, grid);
                // 문단 안에서 쪽·단이 바뀐 줄은 저장 위치의 격자 자리에서 다시 시작한다.
                if line_index > 0 && line.vertical_pos <= previous_line {
                    y = line.vertical_pos.max(0) / grid * grid;
                }
                previous_line = line.vertical_pos;
                if carried_by_margin {
                    line.vertical_pos = y;
                    line.line_height = line.line_height.saturating_add(lead);
                    line.line_spacing = slot.saturating_sub(line.line_height);
                } else if lowered > 0 {
                    line.vertical_pos = y.saturating_add(lead);
                    line.line_spacing = slot
                        .saturating_sub(lead)
                        .saturating_sub(line.line_height)
                        .saturating_add(next_leads[line_index]);
                } else {
                    let height = if closes_cell && line_index == last_line {
                        ceil_to(line.line_height, grid)
                    } else {
                        slot
                    };
                    line.baseline_distance = line.baseline_distance.saturating_add(lead);
                    line.line_height = height;
                    // 칸 마지막 줄은 가운데로 내린 기준선이 줄 높이보다 아래일 수 있다. 기준선이
                    // 글자 높이를 넘은 퇴화 줄로 읽히지 않게 자리 전체를 글자 높이로 둔다.
                    line.text_height = if line.baseline_distance < height {
                        height
                    } else {
                        slot
                    };
                    line.line_spacing = slot.saturating_sub(height);
                    line.vertical_pos = y;
                }
                y = y.saturating_add(slot);
            }
        } else {
            let shift = start.saturating_sub(first.vertical_pos);
            for line in &mut paragraph.line_segs {
                line.vertical_pos = line.vertical_pos.saturating_add(shift);
            }
            y = source_end.saturating_add(shift);
        }
        paragraph.source_line_seg_vertical_pos = None;
        previous = Some((y, source_end, after));
        if !touched {
            changed.push(index);
        }
    }
    changed
}
