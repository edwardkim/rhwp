//! 같은 쪽에서 다음 단 정의가 닫는 다단 구역의 단 나눔.
//!
//! 한글은 단 종류(신문형·배분)와 관계없이, 쪽 중간에서 새 단 정의로 끝나는 구역의 줄을 단마다
//! 고르게 나눈다(한글 2020 인쇄: 2단 구역의 한 줄 문단 다섯 개가 세 개와 두 개로 나뉘고, 뒤 구역은
//! 긴 단 바로 아래에서 시작한다). 한글이 저장한 줄은 단이 바뀌는 곳에서 세로 위치가 되감기므로,
//! 되감김이 없이 한 줄로 이어진 구역만 여기서 나눈다.
use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo};
use crate::renderer::float_placement::signed_hwpunit;
use crate::renderer::page_layout::LayoutRect;
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::typeset::{
    hwpunit_to_px, para_has_visible_text, ColumnBreakType, Control, Paragraph,
};

/// 고르게 나눈 구역에서 새 단을 여는 문단과 가장 긴 단의 높이(px).
pub(super) struct BalancedColumns {
    pub column_openers: Vec<usize>,
    pub height: f64,
}

fn column_definition(para: &Paragraph) -> bool {
    para.controls
        .iter()
        .any(|control| matches!(control, Control::ColumnDef(_)))
}

/// 글 없이 흐름을 밀지 않는 떠 있는 개체만 든 한 줄 문단인가.
fn floating_host_line(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para.line_segs.len() == 1
        && !para.controls.is_empty()
        && crate::renderer::layout::para_is_floating_overlay_anchor(para)
}

/// `opener`의 단 정의 뒤 첫 문단이 글이나 떠 있는 개체만 든 한 줄이면 그 줄 높이(HWPUNIT).
pub(super) fn single_line_zone(paragraphs: &[Paragraph], opener: usize) -> Option<i32> {
    if para_has_visible_text(&paragraphs[opener]) {
        return None;
    }
    let first = paragraphs.get(opener + 1)?;
    (first.column_type == ColumnBreakType::None
        && first.line_segs.len() == 1
        && (first.controls.is_empty() || floating_host_line(first)))
    .then(|| first.line_segs[0].line_height)
    .filter(|height| *height > 0)
}

/// 용지 왼쪽 위에서 잰 자리에 놓여 글을 밀어내는 통과 개체의 상자(px).
pub(super) fn paper_through_object(control: &Control, dpi: f64) -> Option<LayoutRect> {
    let common = match control {
        Control::Shape(shape) => shape.common(),
        Control::Picture(picture) => &picture.common,
        Control::Table(table) => &table.common,
        _ => return None,
    };
    (!common.treat_as_char
        && common.text_wrap == TextWrap::Through
        && common.vert_rel_to == VertRelTo::Paper
        && common.horz_rel_to == HorzRelTo::Paper
        && common.vert_align == VertAlign::Top
        && common.horz_align == HorzAlign::Left)
        .then(|| LayoutRect {
            x: hwpunit_to_px(signed_hwpunit(common.horizontal_offset), dpi),
            y: hwpunit_to_px(signed_hwpunit(common.vertical_offset), dpi),
            width: hwpunit_to_px(common.width as i32, dpi),
            height: hwpunit_to_px(common.height as i32, dpi),
        })
}

/// 고르게 나눈 단 하나가 갖는 가장 작은 높이(HWPUNIT). 한글 2020 인쇄에서 높이 240 인 줄은 셋이나
/// 넷이면 한 단에 남고, 아홉이면 다섯과 넷으로 나뉜다.
const MIN_BALANCED_COLUMN_HU: i32 = 1000;

/// `inside`가 든 구역을 `columns`개 단에 나눈다. 구역이 한 줄 문단만으로 이루어지고 같은 쪽의
/// 단 정의로 닫히며 `room` 안에 들 때만 답한다.
pub(super) fn balanced_closed_zone(
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    inside: usize,
    columns: usize,
    room: f64,
    dpi: f64,
) -> Option<BalancedColumns> {
    if columns < 2 {
        return None;
    }
    let opener = paragraphs[..=inside].iter().rposition(column_definition)?;
    let first = opener + usize::from(!para_has_visible_text(&paragraphs[opener]));
    let mut heights = Vec::new();
    let mut previous_end = i32::MIN;
    let mut closed = false;
    for (index, para) in paragraphs.iter().enumerate().skip(first) {
        if index > opener && column_definition(para) {
            closed = matches!(
                para.column_type,
                ColumnBreakType::Column | ColumnBreakType::MultiColumn
            );
            break;
        }
        let [line] = para.line_segs.as_slice() else {
            return None;
        };
        if (index > opener
            && (para.column_type != ColumnBreakType::None
                || !(para.controls.is_empty() || floating_host_line(para))))
            || !(para_has_visible_text(para) || floating_host_line(para))
            || line.vertical_pos < previous_end
        {
            return None;
        }
        previous_end = line.vertical_pos.saturating_add(line.line_height);
        let style = styles.para_styles.get(para.para_shape_id as usize)?;
        let height = style.spacing_before
            + hwpunit_to_px(line.line_height.saturating_add(line.line_spacing), dpi)
            + style.spacing_after;
        heights.push((height, hwpunit_to_px(line.line_spacing.max(0), dpi)));
        if heights.iter().map(|(height, _)| height).sum::<f64>() > room * columns as f64 {
            return None;
        }
    }
    if !closed || heights.len() < 2 {
        return None;
    }
    // 단 높이를 가장 큰 문단에서 시작해, 단 수에 들 때까지 다음 문단이 드는 높이로 늘린다.
    let floor = hwpunit_to_px(MIN_BALANCED_COLUMN_HU, dpi);
    let mut limit = heights
        .iter()
        .map(|(height, _)| *height)
        .fold(0.0, f64::max);
    loop {
        let mut column_openers = Vec::new();
        let mut filled: f64 = 0.0;
        let mut tallest: f64 = 0.0;
        let mut next_limit = f64::INFINITY;
        for (offset, (height, trailing)) in heights.iter().enumerate() {
            if filled >= floor && filled + height > limit + 1e-6 {
                next_limit = next_limit.min(filled + height);
                column_openers.push(first + offset);
                filled = 0.0;
            }
            filled += height;
            // 단의 마지막 줄 간격은 다음 구역을 밀지 않는다(한글 2020 인쇄: 줄 간격 160%, 고정
            // 30pt 모두 다음 구역은 마지막 글자 높이 바로 아래에서 시작한다).
            tallest = tallest.max(filled - trailing);
        }
        if column_openers.len() < columns {
            return (tallest <= room).then_some(BalancedColumns {
                column_openers,
                height: tallest,
            });
        }
        limit = next_limit;
    }
}
