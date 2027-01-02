//! 글줄이 두 쪽에 걸친 문단에서 새 쪽 줄에 걸린 자리차지 표를 그 줄 기준으로 놓는다.

use super::BlockTableInput;
use crate::model::control::Control;
use crate::model::paragraph::{ColumnBreakType, LineSeg};
use crate::model::shape::VertAlign;
use crate::renderer::float_placement::{
    control_leaves_table_anchor_empty, is_para_topbottom_float, signed_hwpunit, ParagraphFloatFlow,
    ParagraphFloatPlacement,
};
use crate::renderer::hwpunit_to_px;
use crate::renderer::pagination::PageItem;
use crate::renderer::typeset::TypesetState;

/// 저장 줄이 쪽 경계에서 되감기고 표의 앵커가 새 쪽 줄에 있으면, 표는 그 줄의 위끝 + 세로
/// 오프셋에서 시작한다. 표가 남은 줄 아래에 놓이고 뒤 문단의 저장 줄이 표 바깥 상자 끝과 정확히
/// 같을 때만 성립한다(문서 #1150 문단 8: 7980 + 7060 + 141 + 18024 + 141 = 33346).
fn stored_rewound_host_float(input: BlockTableInput<'_>) -> Option<(usize, i64, i64)> {
    let BlockTableInput {
        para,
        table,
        fmt,
        para_idx,
        ctrl_idx,
        ..
    } = input;
    let real = |line: &LineSeg| {
        line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.vertical_pos >= 0
            && line.line_height > 0
    };
    let lines = para.line_segs.as_slice();
    let next = input.paragraphs_all.get(para_idx + 1)?;
    let successor = next.line_segs.first()?;
    if !input.is_first_placed
        || !input.is_last_placed
        || lines.len() != fmt.line_count()
        || !lines.iter().all(real)
        || !real(successor)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
        || next.column_type != ColumnBreakType::None
        || !crate::renderer::layout::para_has_non_whitespace_text(para)
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || para
            .controls
            .iter()
            .filter(|control| !control_leaves_table_anchor_empty(control))
            .count()
            != 1
    {
        return None;
    }
    let line_end = |line: &LineSeg| {
        i64::from(line.vertical_pos) + i64::from(line.line_height) + i64::from(line.line_spacing)
    };
    let restart = (1..lines.len()).find(|&i| lines[i].vertical_pos < lines[i - 1].vertical_pos)?;
    let contiguous = lines
        .windows(2)
        .enumerate()
        .all(|(i, pair)| i + 1 == restart || i64::from(pair[1].vertical_pos) == line_end(&pair[0]));
    let anchor = crate::renderer::layout::control_line_seg_index(para, ctrl_idx)?;
    if !contiguous || lines[restart].vertical_pos != 0 || anchor < restart {
        return None;
    }
    let outer_top = i64::from(lines[anchor].vertical_pos)
        + i64::from(signed_hwpunit(table.common.vertical_offset));
    let table_top = outer_top + i64::from(table.outer_margin_top);
    let bottom = table_top + i64::from(table.common.height) + i64::from(table.outer_margin_bottom);
    let last = lines.last()?;
    (outer_top >= i64::from(last.vertical_pos) + i64::from(last.line_height)
        && i64::from(successor.vertical_pos) == bottom)
        .then_some((restart, table_top, bottom))
}

/// 앞 쪽에는 되감기 전 줄만 남기고, 새 쪽에 나머지 줄과 표를 놓는다.
pub(super) fn try_place(st: &mut TypesetState, input: BlockTableInput<'_>, dpi: f64) -> bool {
    if st.col_count != 1
        || st.current_items.is_empty()
        || st.profile.session_edited()
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || !input.ft.table_footnotes.is_empty()
        || st.pre_emitted_host_paras.contains(&input.para_idx)
    {
        return false;
    }
    let Some((restart, table_top, bottom)) = stored_rewound_host_float(input) else {
        return false;
    };
    let px = |hu: i64| hu as f64 * dpi / 7200.0;
    let (table_top, bottom) = (px(table_top), px(bottom));
    let fmt = input.fmt;
    let measured_bottom = table_top
        + input.ft.effective_height
        + hwpunit_to_px(i32::from(input.table.outer_margin_bottom), dpi);
    if (measured_bottom - bottom).abs() > 1.0
        || bottom > st.base_available_height()
        || st.current_height + fmt.spacing_before + fmt.line_content_height(0..restart, 0.0)
            > st.available_height()
    {
        return false;
    }
    let para_index = input.para_idx;
    st.append_item(PageItem::PartialParagraph {
        para_index,
        start_line: 0,
        end_line: restart,
    });
    st.advance_flow_by(fmt.spacing_before + fmt.line_advances_sum(0..restart));
    st.advance_column_or_new_page();
    st.append_item(PageItem::PartialParagraph {
        para_index,
        start_line: restart,
        end_line: fmt.line_count(),
    });
    st.mark_pre_emitted_host(para_index);
    st.record_paragraph_float_placement(
        (para_index, input.ctrl_idx),
        ParagraphFloatPlacement {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: 0.0,
            stored_host_origin: None,
            stored_successor_line_origin: Some(bottom),
            table_left: None,
            table_top,
            occupied_bottom: bottom,
        },
    );
    st.append_item(PageItem::Table {
        para_index,
        control_index: input.ctrl_idx,
    });
    st.advance_flow_by(bottom - st.current_height);
    true
}

/// 앞 표가 기준 줄을 앞 쪽에 두고 이 쪽을 열었으면, 바로 뒤 빈 앵커의 표는 그 표의 바깥 상자
/// 아래에서 시작한다. 셋째 문단의 저장 줄이 두 바깥 상자 높이의 합과 같을 때만 성립한다(문서
/// #652 76쪽 문단 850~852: 61206, 63366, 64328 = (141 + 51880 + 141) + (283 + 11600 + 283)).
/// 쪽을 연 표의 세로 오프셋은 앞 쪽 기준이라 들어가지 않는다.
fn stored_box_below_moved_table(input: BlockTableInput<'_>) -> Option<(i64, i64)> {
    let index = input.para_idx;
    let paragraphs = input.paragraphs_all;
    let previous = paragraphs.get(index.checked_sub(1)?)?;
    let next = paragraphs.get(index + 1)?;
    fn line(para: &crate::model::paragraph::Paragraph) -> Option<&LineSeg> {
        let [line] = para.line_segs.as_slice() else {
            return None;
        };
        (line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.vertical_pos >= 0
            && line.line_height > 0
            && para.column_type == ColumnBreakType::None
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty)
            .then_some(line)
    }
    let outer_box = |para: &crate::model::paragraph::Paragraph| {
        let [Control::Table(table)] = para.controls.as_slice() else {
            return None;
        };
        (para.text.trim().is_empty()
            && is_para_topbottom_float(&table.common)
            && table.common.vert_align == VertAlign::Top
            && table.caption.is_none())
        .then(|| {
            i64::from(table.outer_margin_top)
                + i64::from(table.common.height)
                + i64::from(table.outer_margin_bottom)
        })
    };
    let (before, host, after) = (line(previous)?, line(input.para)?, line(next)?);
    let first = outer_box(previous)?;
    let end = first + outer_box(input.para)?;
    let host_step = i64::from(before.line_height) + i64::from(before.line_spacing);
    (input.is_first_placed
        && input.is_last_placed
        && signed_hwpunit(input.table.common.vertical_offset) == 0
        && i64::from(host.vertical_pos) - i64::from(before.vertical_pos) == host_step
        && i64::from(after.vertical_pos) == end)
        .then(|| (first + i64::from(input.table.outer_margin_top), end))
}

/// 쪽을 연 표 바로 아래에 둘째 표를 저장된 상자 자리대로 놓는다.
pub(super) fn try_stack_below_moved_table(
    st: &mut TypesetState,
    input: BlockTableInput<'_>,
    dpi: f64,
) -> bool {
    let para_index = input.para_idx;
    if st.col_count != 1
        || st.profile.session_edited()
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || !input.ft.table_footnotes.is_empty()
        || !matches!(
            st.current_items.as_slice(),
            [PageItem::Table { para_index: owner, .. }]
                if owner + 1 == para_index && st.pre_emitted_host_paras.contains(owner)
        )
    {
        return false;
    }
    let Some((table_top, bottom)) = stored_box_below_moved_table(input) else {
        return false;
    };
    let px = |hu: i64| hu as f64 * dpi / 7200.0;
    let (table_top, bottom) = (px(table_top), px(bottom));
    let measured_bottom = table_top
        + input.ft.effective_height
        + hwpunit_to_px(i32::from(input.table.outer_margin_bottom), dpi);
    if (measured_bottom - bottom).abs() > 1.0 || bottom > st.base_available_height() {
        return false;
    }
    st.record_paragraph_float_placement(
        (para_index, input.ctrl_idx),
        ParagraphFloatPlacement {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: table_top,
            stored_host_origin: None,
            stored_successor_line_origin: Some(bottom),
            table_left: None,
            table_top,
            occupied_bottom: bottom,
        },
    );
    st.append_item(PageItem::Table {
        para_index,
        control_index: input.ctrl_idx,
    });
    st.align_flow_to(bottom);
    true
}
