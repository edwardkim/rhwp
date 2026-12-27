//! 칸 안 저장 줄 사다리가 현재 내용과 끊어진 자리를 찾는다.
//!
//! 칸을 여러 쪽에 나눠 저장한 문서는 쪽마다 줄 위치가 맨 위로 되감긴다. 그런데 저장한 뒤 앞쪽에
//! 문단이 끼어들면 되감긴 줄이 쪽 맨 위가 아니라 같은 쪽의 이미 쓴 줄 자리로 돌아간다. 그 줄
//! 앞에는 쪽 경계가 없고, 뒤에 남은 되감김도 끼어들기 전 쪽의 끝이라 현재 쪽을 닫지 못한다.

use super::CellUnit;
use crate::model::{
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
    table::Cell,
};

/// 문단 첫 줄이 같은 저장 쪽의 앞선 줄 자리로 되돌아간 첫 문단.
fn first_paragraph_reusing_a_line_position(paragraphs: &[Paragraph]) -> Option<usize> {
    // 현재 저장 쪽에서 지나온 줄 위치. 쪽 첫 줄로 되감기면 새로 센다.
    let mut frame: Vec<i32> = Vec::new();
    for (index, para) in paragraphs.iter().enumerate() {
        // 개체 줄은 글줄 사다리가 아니라 개체 자리를 따를 수 있다.
        if !para.controls.is_empty()
            || para.line_segs.is_empty()
            || para
                .line_segs
                .iter()
                .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        {
            frame.clear();
            continue;
        }
        for (line, seg) in para.line_segs.iter().enumerate() {
            let position = seg.vertical_pos;
            match (frame.first(), frame.last()) {
                (Some(&first), Some(&last)) if position < last => {
                    if line == 0 && position > first && frame[..frame.len() - 1].contains(&position)
                    {
                        return Some(index);
                    }
                    frame.clear();
                    frame.push(position);
                }
                _ => frame.push(position),
            }
        }
    }
    None
}

/// 사다리가 끊어진 뒤의 저장 되감김에서 쪽 경계 표식을 거둔다. 문서가 직접 지정한 쪽·단
/// 나누기는 그대로 둔다.
pub(super) fn release_stale_frame_starts(cell: &Cell, units: &mut [CellUnit]) {
    if !units
        .iter()
        .any(|unit| unit.hard_break_before || unit.stored_frame_break_before)
    {
        return;
    }
    let Some(broken) = first_paragraph_reusing_a_line_position(&cell.paragraphs) else {
        return;
    };
    for unit in units.iter_mut().filter(|unit| {
        unit.para_idx >= broken
            && cell.paragraphs[unit.para_idx].column_type == ColumnBreakType::None
    }) {
        unit.hard_break_before = false;
        unit.stored_frame_break_before = false;
        unit.page_frame_reset_before = false;
    }
}
