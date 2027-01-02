//! 저장 줄이 어울림 개체의 띠를 그대로 지나가는 칸 문단.

use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{CommonObjAttr, TextWrap, VertAlign, VertRelTo};

use super::cell_object_detached_from_cell_flow;

/// 저장 줄 원점이 이어졌다고 보는 오차.
const LADDER_EPSILON_HU: i64 = 2;

fn side_wrapped(control: &Control) -> Option<&CommonObjAttr> {
    let common = match control {
        Control::Picture(picture) => &picture.common,
        Control::Shape(shape) => shape.common(),
        _ => return None,
    };
    (!common.treat_as_char
        && matches!(
            common.text_wrap,
            TextWrap::Square | TextWrap::Tight | TextWrap::Through
        )
        && !cell_object_detached_from_cell_flow(common))
    .then_some(common)
}

/// 저장 줄이 문단의 어울림 개체를 모두 그대로 지나갔으면, 개체가 칸의 마지막 줄
/// 아래로 내려간 길이(HWPUNIT, 없으면 0)를 돌려준다.
///
/// 개체가 칸 밖에 놓이면 한글은 칸의 글을 개체가 없는 것처럼 흘린다. 그 결과는 저장 줄에
/// 남는다. 문단 시작부터 개체의 아래끝까지, 또는 칸의 끝까지 줄이 모두 칸 폭 전체를 쓰고
/// 빈 곳 없이 이어진다. 개체는 줄을 밀지 않지만 칸의 내용 높이에는 들어가므로, 마지막 줄보다
/// 아래에서 끝나면 그 몫만큼 칸이 길어진다. 세로 위치는 개체를 매단 줄에서 잰다.
///
/// 그 전에 줄이 좁아지거나 끊기거나 쪽을 넘기면 저장 줄이 답하지 못하므로 `None`이고,
/// 개체가 띠를 차지하는 종전 계산을 따른다. 호출자는 원본 저장 줄을 쓰는 문서인지 먼저 본다.
pub(crate) fn stored_cell_passed_float_overhang_hu(
    paragraphs: &[Paragraph],
    para_index: usize,
    inner_width_hu: i32,
) -> Option<i32> {
    let host = paragraphs.get(para_index)?;
    // 글이 없는 문단의 줄은 개체의 닻일 뿐이라 흐름을 증명하지 않는다.
    if host.text.trim().is_empty() {
        return None;
    }
    let positions = host.control_utf16_positions();
    let mut band_end = None;
    for (index, control) in host.controls.iter().enumerate() {
        let Some(common) = side_wrapped(control) else {
            continue;
        };
        if common.vert_rel_to != VertRelTo::Para
            || !matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
            || (common.vertical_offset as i32) < 0
        {
            return None;
        }
        let position = *positions.get(index)?;
        let anchor = host
            .line_segs
            .iter()
            .rfind(|line| line.text_start <= position)?;
        let end = i64::from(anchor.vertical_pos)
            + i64::from(common.vertical_offset as i32)
            + i64::from(common.height as i32);
        band_end = band_end.max(Some(end));
    }
    let band_end = band_end?;

    let mut expected = i64::from(host.line_segs.first()?.vertical_pos);
    let mut last_bottom = expected;
    for paragraph in &paragraphs[para_index..] {
        if paragraph.line_segs.is_empty()
            || paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
        {
            return None;
        }
        for line in &paragraph.line_segs {
            let top = i64::from(line.vertical_pos);
            if (top - expected).abs() > LADDER_EPSILON_HU
                || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.column_start != 0
                || line.segment_width.saturating_add(LADDER_EPSILON_HU as i32) < inner_width_hu
            {
                return None;
            }
            last_bottom = top + i64::from(line.line_height);
            expected = last_bottom + i64::from(line.line_spacing);
            if last_bottom >= band_end {
                return Some(0);
            }
        }
    }
    i32::try_from(band_end - last_bottom).ok()
}
