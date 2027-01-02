//! 소유 문단의 컨트롤 배치 순서와 첫/마지막 표 조회.
//! 문서 배열을 바꾸지 않고 기존 정렬 인덱스만 반환한다. 페이지·배치 상태는 읽거나 쓰지 않는다.

use super::super::paragraph::metrics::FormattedParagraph;
use super::super::{is_para_topbottom_float, signed_hwpunit};
use super::tac_flow::TacFlowQuery;
use crate::model::{control::Control, paragraph::Paragraph, table::Table};
use crate::renderer::{height_measurer::MeasuredTable, hwpunit_to_px};

/// 저장 줄의 분할 불가 흐름 표가 초기 오프셋 상자로 한 단을 넘는지 조회한다.
/// 한 줄의 공동 앵커를 유지하며, 편집·합성 줄·겹침·절대 배치는 제외한다.
pub(in crate::renderer::typeset) fn stored_cross_column_flow_line(
    para: &Paragraph,
    ctrl_idx: usize,
    column_height: f64,
    dpi: f64,
) -> Option<usize> {
    if para.stored_text_partition_dirty
        || para.empty_control_stream_position(0).is_none()
        || para.line_segs.is_empty()
        || para
            .line_segs
            .iter()
            .any(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let line = crate::renderer::layout::control_line_seg_index(para, ctrl_idx)?;
    let Control::Table(current) = para.controls.get(ctrl_idx)? else {
        return None;
    };
    if !is_whole_flow_table(current) {
        return None;
    }
    para.controls
        .iter()
        .enumerate()
        .any(|(ci, ctrl)| {
            matches!(ctrl, Control::Table(table)
            if is_whole_flow_table(table)
                && crate::renderer::layout::control_line_seg_index(para, ci) == Some(line)
                && whole_flow_offset_frame(table, dpi) > column_height)
        })
        .then_some(line)
}

fn is_whole_flow_table(table: &crate::model::table::Table) -> bool {
    is_para_topbottom_float(&table.common)
        && table.common.flow_with_text
        && !table.common.allow_overlap
        && table.layout_page_break() == crate::model::table::TablePageBreak::None
        && table.common.vert_align == crate::model::shape::VertAlign::Top
        && table.caption.is_none()
        && table.common.height > 0
        && table.common.height < 0x8000_0000
        && signed_hwpunit(table.common.vertical_offset) >= 0
}

fn whole_flow_offset_frame(table: &crate::model::table::Table, dpi: f64) -> f64 {
    crate::renderer::hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), dpi)
        + crate::renderer::hwpunit_to_px(table.common.height as i32, dpi)
        + crate::renderer::hwpunit_to_px(
            i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
            dpi,
        )
}

/// 문단 기준 자리차지 표와 보이는 글이 함께 있는 문단에서, 글줄 안에 놓이는 글자처럼 취급한 표인가.
///
/// 이런 표는 글줄이 소유한다. 자리차지 표와 같은 차례로 따로 놓으면 먼저 놓인 자리차지 표 때문에
/// 첫 표가 아니게 되어, 표가 든 줄까지의 글을 아무도 내보내지 않는다(#10916). 줄이 하나뿐인 문단은
/// 표 줄과 글줄이 같아 기존 배치가 이미 그 줄을 내보낸다. 쪽 나눔과 그리기가 함께 쓴다. 두 판정이
/// 어긋나면 표를 두 번 그리거나 그리지 않는다.
pub(crate) fn table_rides_float_host_text(
    para: &Paragraph,
    table: &Table,
    line_count: usize,
    column_width: i32,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
) -> bool {
    table.common.treat_as_char
        && line_count > 1
        && super::super::para_has_non_whitespace_text(para)
        && para.controls.iter().any(
            |control| matches!(control, Control::Table(float) if is_para_topbottom_float(&float.common)),
        )
        && crate::renderer::height_measurer::is_tac_table_inline_in_styled_para(
            table,
            para.line_segs
                .first()
                .map(|line| line.segment_width)
                .filter(|&width| width > 0)
                .unwrap_or(column_width),
            para,
            Some(styles),
        )
}

pub(in crate::renderer::typeset) struct ControlPlacementOrder {
    pub ctrl_order: Vec<usize>,
    pub first_placed_table: Option<usize>,
    pub last_placed_table: Option<usize>,
}

struct RowbreakFloatStack<'a> {
    anchor: usize,
    controls: Vec<usize>,
    height: f64,
    min_offset: f64,
    earliest_outer_height: f64,
    has_caption: bool,
    first: &'a Table,
    first_measurement: &'a MeasuredTable,
    first_opening_overhead: f64,
}

pub(super) struct RowbreakStackInput<'a> {
    pub para_index: usize,
    pub measured: &'a [MeasuredTable],
    pub column_height: f64,
    pub remaining: f64,
    pub dpi: f64,
}

/// 같은 앵커와 가로 위치에서 물리적으로 이어지는 표들만 저장 순서로 배치한다.
pub(super) fn rowbreak_float_stacks_in_storage_order<S: crate::storage::Storage>(
    para: &Paragraph,
    input: RowbreakStackInput<'_>,
    first_cut_fits: impl Fn(&Table, &MeasuredTable, f64) -> bool,
    storage: &S,
) -> Result<Vec<Vec<usize>>, S::Error> {
    use crate::renderer::float_placement::rowbreak_float_anchor_line;

    if para.controls.len() < 2 {
        return Ok(Vec::new());
    }
    let mut stacks: Vec<RowbreakFloatStack<'_>> = storage.vec(0)?;
    for (index, control) in para.controls.iter().enumerate() {
        if crate::renderer::float_placement::control_leaves_table_anchor_empty(control) {
            continue;
        }
        let (Control::Table(table), Some(anchor)) =
            (control, rowbreak_float_anchor_line(para, index))
        else {
            // 다른 종류의 개체와 배치하는 경로는 기존 문단 순서를 사용한다.
            return Ok(Vec::new());
        };
        let common = &table.common;
        let offset = signed_hwpunit(common.vertical_offset);
        if common.width == 0 || offset < 0 {
            return Ok(Vec::new());
        }
        let Some(measurement) = measured_body_table(&input, index) else {
            return Ok(Vec::new());
        };
        let margins = i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom);
        let margin_height = hwpunit_to_px(margins, input.dpi);
        let outer_height = measurement.total_height + margin_height;
        let offset = hwpunit_to_px(offset, input.dpi);
        let stack = stacks.iter_mut().find(|stack| {
            let first = &stack.first.common;
            stack.anchor == anchor
                && first.horz_rel_to == common.horz_rel_to
                && first.horz_align == common.horz_align
                && first.horizontal_offset == common.horizontal_offset
        });
        if let Some(stack) = stack {
            storage.push(&mut stack.controls, index)?;
            stack.height += outer_height;
            if offset < stack.min_offset {
                stack.min_offset = offset;
                stack.earliest_outer_height = outer_height;
            }
            stack.has_caption |= table.caption.is_some();
        } else {
            let controls = storage.collect(std::iter::once(index))?;
            storage.push(
                &mut stacks,
                RowbreakFloatStack {
                    anchor,
                    controls,
                    height: outer_height,
                    min_offset: offset,
                    earliest_outer_height: outer_height,
                    has_caption: table.caption.is_some(),
                    first: table,
                    first_measurement: measurement,
                    first_opening_overhead: margin_height + offset,
                },
            )?;
        }
    }
    let mut protected = storage.vec(0)?;
    for stack in stacks
        .into_iter()
        .filter(|stack| stack.controls.len() > 1 && !stack.has_caption)
    {
        let first_offset = hwpunit_to_px(
            signed_hwpunit(stack.first.common.vertical_offset),
            input.dpi,
        );
        // 오프셋 순서의 첫 표는 이 단에 들어가지만, 저장 순서의 첫 표는
        // 원점부터 단 밖에 있다. 뒤 표를 앞 단에 먼저 놓으면 순서가 역전된다.
        let offset_order_crosses_column = stack.min_offset < input.remaining
            && stack.min_offset + stack.earliest_outer_height <= input.remaining
            && first_offset >= input.remaining;
        // 같은 가로 위치의 표는 가장 이른 오프셋부터 쌓여도 이 높이보다 작을 수 없다.
        // 저장 순서의 첫 표가 실제로 이 단을 열 수 있는지도 따로 확인한다.
        let crosses_column = stack.height > input.column_height || offset_order_crosses_column || {
            let physical_budget = input.remaining - stack.first_opening_overhead;
            stack.height + stack.min_offset > input.remaining
                && physical_budget > 0.0
                && (stack.first_measurement.total_height <= physical_budget
                    || first_cut_fits(stack.first, stack.first_measurement, physical_budget))
        };
        if crosses_column {
            storage.push(&mut protected, stack.controls)?;
        }
    }
    Ok(protected)
}

fn measured_body_table<'a>(
    input: &RowbreakStackInput<'a>,
    index: usize,
) -> Option<&'a MeasuredTable> {
    input.measured.iter().find(|entry| {
        entry.para_index == input.para_index
            && entry.control_index == index
            && entry.unwrapped_table_depth == 0
            && entry.total_height.is_finite()
            && entry.total_height > 0.0
    })
}

/// 이월한 첫 표의 잔여 행과 두 번째 표가 같은 새 쪽에서 host 줄을 닫는지 확인한다.
/// 줄의 저장 좌표가 새 쪽의 합을 증언하면 두 표의 오프셋은 같은 축의 정렬 키가 아니다.
pub(super) fn stored_split_float_pair_closes_host(
    para: &Paragraph,
    para_index: usize,
    measured: &[MeasuredTable],
    available: f64,
    dpi: f64,
) -> bool {
    use crate::model::{shape::VertAlign, table::TablePageBreak};
    let [Control::Table(first), Control::Table(second)] = para.controls.as_slice() else {
        return false;
    };
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    if para.empty_control_stream_position(0).is_none()
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || line.vertical_pos <= 0
        || super::super::is_synthetic_line_seg(line)
        || first.common.width != second.common.width
        || first.common.vertical_offset as i32 <= 0
        || second.common.vertical_offset != 0
        || first.row_count <= 1
        || [first, second].iter().any(|table| {
            !is_para_topbottom_float(&table.common)
                || !table.common.flow_with_text
                || table.common.allow_overlap
                || table.common.vert_align != VertAlign::Top
                || table.layout_page_break() != TablePageBreak::RowBreak
                || table.caption.is_some()
                || table.repeat_header
                || table.cell_spacing != 0
                || table.outer_margin_top < 0
                || table.outer_margin_bottom < 0
                || table.common.height == 0
                || table.common.height > i32::MAX as u32
                || table
                    .cells
                    .iter()
                    .any(|cell| cell.dirty_flag || cell.row_span != 1)
        })
    {
        return false;
    }

    let rows = |index| {
        measured
            .iter()
            .find(|table| table.para_index == para_index && table.control_index == index)
            .map(|table| table.row_heights.as_slice())
    };
    let (Some(first_rows), Some(second_rows)) = (rows(0), rows(1)) else {
        return false;
    };
    if first_rows.len() != usize::from(first.row_count)
        || second_rows.len() != usize::from(second.row_count)
    {
        return false;
    }
    let px = |hu| hwpunit_to_px(hu, dpi);
    let margins = |table: &crate::model::table::Table| {
        px(i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom))
    };
    let opening = px(first.common.height as i32);
    let head_offset = px(first.common.vertical_offset as i32);
    let first_height: f64 = first_rows.iter().sum();
    let second_height: f64 = second_rows.iter().sum();
    let roundoff = f64::EPSILON
        * first_height.max(second_height)
        * (first_rows.len() + second_rows.len() + 6) as f64;
    let opening_follows_row = first_rows
        .iter()
        .take(first_rows.len() - 1)
        .scan(0.0, |height, &row| {
            *height += row;
            Some(*height)
        })
        .any(|height| (height - opening).abs() <= roundoff);
    let closing_host = first_height - opening + margins(first) + second_height + margins(second);
    opening_follows_row
        && (second_height - px(second.common.height as i32)).abs() <= roundoff
        && opening + head_offset + margins(first) <= available + roundoff
        && first_height + head_offset + margins(first) > available + roundoff
        && (closing_host - px(line.vertical_pos)).abs() <= roundoff
}

/// 공백과 표의 원시 슬롯이 문단을 빠짐없이 소유할 때만 저장 줄 순서를 쓴다.
pub(in crate::renderer::typeset) fn complete_whitespace_table_stream(para: &Paragraph) -> bool {
    match complete_whitespace_table_stream_with_storage(para, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

fn complete_whitespace_table_stream_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    storage: &S,
) -> Result<bool, S::Error> {
    if para.text.is_empty()
        || !para.text.chars().all(char::is_whitespace)
        || para.text.chars().count() != para.char_offsets.len()
        || !para
            .controls
            .iter()
            .all(|control| matches!(control, Control::Table(_)))
        || !para.title_marks.is_empty()
        || !para.field_ranges.is_empty()
        || !para.orphan_field_ends.is_empty()
    {
        return Ok(false);
    }
    let slots = para.control_utf16_positions_with_storage(storage)?;
    if slots.len() != para.controls.len() {
        return Ok(false);
    }
    let mut ranges = storage.vec(para.char_offsets.len().saturating_add(slots.len()))?;
    for (start, ch) in para.char_offsets.iter().copied().zip(para.text.chars()) {
        let Some(end) = start.checked_add(Paragraph::char_stream_len(ch)) else {
            return Ok(false);
        };
        storage.push(&mut ranges, (start, end))?;
    }
    for start in slots {
        let Some(end) = start.checked_add(crate::model::control::CTRL_CHAR_CODE_UNITS) else {
            return Ok(false);
        };
        storage.push(&mut ranges, (start, end))?;
    }
    storage.stable_sort_by(&mut ranges, |a, b| a.0.cmp(&b.0))?;
    Ok(ranges
        .into_iter()
        .try_fold(0, |end, (start, next)| {
            (start == end && next > start).then_some(next)
        })
        .and_then(|end| end.checked_add(1))
        == Some(para.char_count))
}

/// 겹침을 허용하지 않는(HWP 5.0 표 70 bit 14 = 0) 문단 기준 자리차지 표의 선언 상자
/// (바깥 여백 포함, 문단 원점 기준 HWPUNIT).
fn declared_float_table_band(ctrl: &Control) -> Option<(i64, i64)> {
    match ctrl {
        Control::Table(t)
            if is_para_topbottom_float(&t.common)
                && !t.common.allow_overlap
                && t.common.height > 0
                && t.common.height < 0x8000_0000 =>
        {
            let offset = i64::from(signed_hwpunit(t.common.vertical_offset));
            Some((
                offset - i64::from(t.outer_margin_top),
                offset + i64::from(t.common.height) + i64::from(t.outer_margin_bottom),
            ))
        }
        _ => None,
    }
}

/// 문단 위쪽을 기준으로 놓는 어울림 표의 선언 상자(바깥 여백 포함, HWPUNIT).
fn declared_square_table_band(ctrl: &Control) -> Option<(i64, i64)> {
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    let Control::Table(table) = ctrl else {
        return None;
    };
    let common = &table.common;
    let offset = i64::from(signed_hwpunit(common.vertical_offset));
    (!common.treat_as_char
        && common.text_wrap == TextWrap::Square
        && common.vert_rel_to == VertRelTo::Para
        && common.vert_align == VertAlign::Top
        && !common.allow_overlap
        && offset >= 0
        && common.height > 0
        && common.height < 0x8000_0000)
        .then(|| {
            (
                offset - i64::from(table.outer_margin_top),
                offset + i64::from(common.height) + i64::from(table.outer_margin_bottom),
            )
        })
}

/// 같은 기준에서 왼쪽 정렬된 두 표가 좌우로 떨어져 나란히 놓이는가.
fn declared_tables_stand_apart(first: &Control, second: &Control) -> bool {
    let (Control::Table(first), Control::Table(second)) = (first, second) else {
        return false;
    };
    let span = |table: &crate::model::table::Table| {
        let left = i64::from(signed_hwpunit(table.common.horizontal_offset));
        (left, left + i64::from(table.common.width))
    };
    let (a, b) = (span(first), span(second));
    first.common.horz_rel_to == second.common.horz_rel_to
        && [first, second]
            .iter()
            .all(|table| table.common.horz_align == crate::model::shape::HorzAlign::Left)
        && (a.1 <= b.0 || b.1 <= a.0)
}

/// 이 어울림 표의 선언 상자 위쪽에 같은 문단의 다른 어울림 표가 온전히 놓이는가.
/// 그러면 두 표는 같은 문단 원점에서 각자의 세로 오프셋으로 놓이고, 위 표가 전진시킨
/// 흐름은 아래 표의 원점이 아니다.
pub(in crate::renderer::typeset) fn square_table_shares_para_origin_below_sibling(
    para: &Paragraph,
    table: &crate::model::table::Table,
) -> bool {
    if para.line_segs.len() > 1 {
        return false;
    }
    let Some(at) = para.controls.iter().position(
        |ctrl| matches!(ctrl, Control::Table(other) if std::ptr::eq(other.as_ref(), table)),
    ) else {
        return false;
    };
    let Some(own) = declared_square_table_band(&para.controls[at]) else {
        return false;
    };
    let bands = |controls: &[Control]| -> Vec<(i64, i64)> {
        controls
            .iter()
            .filter_map(declared_square_table_band)
            .collect()
    };
    let (earlier, later) = (bands(&para.controls[..at]), bands(&para.controls[at + 1..]));
    // 앞에 선언된 표와 겹치면 이 표가 밀린다. 뒤에 선언된 표와 겹치면 그 표가 밀린다.
    earlier.iter().chain(&later).any(|band| band.1 <= own.0)
        && !earlier.iter().any(|band| band.0 < own.1 && own.0 < band.1)
}

/// 이 어울림 표의 선언 상자가 같은 문단에서 먼저 선언된 어울림 표와 겹치는가.
/// 겹치면 한/글은 이 표를 앞 표 뒤로 민다. 그 밀림이 다음 쪽까지 이어지면 문단 기준
/// 세로 오프셋은 앞 쪽에서 쓰인 거리이고, 새 쪽의 표는 본문 위끝에서 바깥 위 여백만 연다.
pub(in crate::renderer::typeset) fn square_table_follows_overlapping_sibling(
    para: &Paragraph,
    control_index: usize,
) -> bool {
    para.line_segs.len() <= 1
        && para
            .controls
            .get(control_index)
            .and_then(declared_square_table_band)
            .is_some_and(|own| {
                para.controls[..control_index].iter().any(|earlier| {
                    declared_square_table_band(earlier)
                        .is_some_and(|band| band.0 < own.1 && own.0 < band.1)
                        && !declared_tables_stand_apart(earlier, &para.controls[control_index])
                })
            })
}

/// 같은 줄에 고정된 어울림 표가 앞 컨트롤 표의 위쪽 빈 자리에 온전히 들어가면 먼저 놓는다.
///
/// 세로 위치는 선언 순서가 아니라 문단 기준 오프셋이 정한다. 앞 표가 여러 쪽으로 나뉘면
/// 선언 순서로 놓은 뒤 표는 문단이 있는 쪽이 아니라 마지막 조각 뒤로 밀린다(18248495:
/// 6933 에서 시작하는 18행 표가 먼저, 1940..6182 의 제목 표가 뒤에 선언됐고 한/글 Print 는
/// 제목을 1쪽 표 위에 그린다). 앞 표와 선언 상자가 겹치는 표는 종전 순서를 지킨다.
fn move_square_tables_into_gap_above(para: &Paragraph, order: &mut Vec<usize>) {
    if para.line_segs.len() > 1 {
        return;
    }
    for pos in 1..order.len() {
        let Some(band) = declared_square_table_band(&para.controls[order[pos]]) else {
            continue;
        };
        let earlier: Vec<_> = order[..pos]
            .iter()
            .enumerate()
            .filter_map(|(at, &ci)| {
                declared_square_table_band(&para.controls[ci]).map(|frame| (at, frame))
            })
            .collect();
        if earlier
            .iter()
            .any(|(_, frame)| frame.0 < band.1 && band.0 < frame.1)
        {
            continue;
        }
        if let Some(&(at, _)) = earlier.iter().find(|(_, frame)| band.1 <= frame.0) {
            let moved = order.remove(pos);
            order.insert(at, moved);
        }
    }
}

/// 이 컨트롤의 선언 상자가 앞 컨트롤 중 하나의 선언 상자와 겹치는가. 겹치면 한/글은
/// 이 표를 선언 위치가 아니라 앞 표 아래로 민다 — 세로 오프셋은 그 밀림에 소비된다.
pub(in crate::renderer::typeset) fn declared_float_band_overlaps_preceding(
    para: &Paragraph,
    control_index: usize,
) -> bool {
    let Some(band) = para
        .controls
        .get(control_index)
        .and_then(declared_float_table_band)
    else {
        return false;
    };
    para.controls[..control_index]
        .iter()
        .filter_map(declared_float_table_band)
        .any(|earlier| earlier.0 < band.1 && band.0 < earlier.1)
}

/// 글자처럼 취급 표의 줄 다음 줄에 앵커된 자리차지 표가 그 두 줄 사이를 정확히 채우는가.
///
/// 저장 줄 `n + 1` 의 시작이 `앞 줄 끝 + 표 틀(선언 오프셋·높이·바깥여백)` 과 같으면 한/글이
/// 표를 앞 줄 아래에 놓고 글을 그 밑으로 내린 결과다. 글자가 있는 문단도 이때는 표를 앞 줄의
/// 글자처럼 취급 표보다 먼저 놓을 수 없다.
pub(super) fn stored_line_follows_float_below_inline_table(para: &Paragraph) -> bool {
    para.controls.iter().enumerate().any(|(index, control)| {
        let Control::Table(table) = control else {
            return false;
        };
        if !is_para_topbottom_float(&table.common)
            || signed_hwpunit(table.common.vertical_offset) < 0
        {
            return false;
        }
        let Some(line) =
            crate::renderer::layout::control_line_seg_index(para, index).filter(|&line| line > 0)
        else {
            return false;
        };
        let (Some(above), Some(own)) = (para.line_segs.get(line - 1), para.line_segs.get(line))
        else {
            return false;
        };
        let above_holds_inline_table = para.controls[..index].iter().enumerate().any(|(ci, c)| {
            matches!(c, Control::Table(inline) if inline.common.treat_as_char)
                && crate::renderer::layout::control_line_seg_index(para, ci) == Some(line - 1)
        });
        let frame = i64::from(signed_hwpunit(table.common.vertical_offset))
            + i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom);
        let above_end = i64::from(above.vertical_pos)
            + i64::from(above.line_height)
            + i64::from(above.line_spacing);
        above_holds_inline_table && (i64::from(own.vertical_pos) - above_end - frame).abs() <= 2
    })
}

/// 세로 오프셋 키가 꺼져도 기존 TAC/비-TAC 보조 키는 유지한다.
/// 같은 키의 선언 순서는 sort_by_key의 안정 정렬로 보존한다.
pub(in crate::renderer::typeset) fn for_paragraph(
    para: &Paragraph,
    fmt: &FormattedParagraph,
    flow: TacFlowQuery<'_>,
    column_height: f64,
) -> ControlPlacementOrder {
    match for_paragraph_with_storage(
        para,
        fmt,
        flow,
        column_height,
        false,
        &[],
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(in crate::renderer::typeset) fn for_paragraph_with_storage<S: crate::storage::Storage>(
    para: &Paragraph,
    fmt: &FormattedParagraph,
    flow: TacFlowQuery<'_>,
    column_height: f64,
    preserve_float_order: bool,
    rowbreak_stacks_in_storage_order: &[Vec<usize>],
    storage: &S,
) -> Result<ControlPlacementOrder, S::Error> {
    // 각 컨트롤에 대해 format → fits → place/split
    // [참고2 순서 역전 fix] 빈 host 문단의 para-relative float 표(비-TAC,
    // wrap=위아래, vert=문단)는 흐름과 무관하게 vertical_offset 위치에 배치되는
    // out-of-flow 개체다. 빈 host 에서는 para.controls 배열 순서가 시각적 위·아래
    // 순서와 다를 수 있어 vertical_offset 오름차순 안정정렬을 유지한다(#986/#1088).
    //
    // [Issue #1510] 실제 비공백 텍스트가 있는 host 문단은 한컴이 문서/control 순서와
    // 선언된 절대 위치를 함께 보존한다. 여기서 vertical_offset 순으로 재정렬하면
    // 제목 텍스트와 co-anchored float 표의 순서가 뒤집히므로 정렬 대상에서 제외한다.
    // 공백-only host 는 기존 TopAndBottom empty/float 흐름을 유지한다(#157).
    // [Issue #1639] 빈 host 라도 para-relative float 표 중 음수 vertical_offset 이
    // 하나라도 있으면, 아래 vertical_offset 오름차순 정렬이 음수 표를 양수/0 형제
    // 앞으로 끌어와 문서/배열 순서를 역전시킨다(설명 표가 본문 표 뒤로 밀리는 실문서
    // 회귀). 한컴은 음수가 섞이면 표를 문서/앵커 순서대로 배치하므로, 음수 혼재
    // 빈 host 는 재정렬을 끄고 배열 순서를 보존한다. 양수 전용 빈 host 의
    // vertical_offset 재정렬(#986/#1088)은 그대로 유지한다.
    // 경계: `signed_hwpunit < 0` 인 음수만 트리거하며, offset == 0 은 음수가 아니므로
    // 양수와 함께 정렬을 유지한다(0/양수=정렬 ON, 음수 혼재=정렬 OFF).
    let has_negative_para_float = para.controls.iter().any(|ctrl| {
        matches!(
            ctrl,
            Control::Table(t)
                if is_para_topbottom_float(&t.common)
                    && signed_hwpunit(t.common.vertical_offset) < 0
        )
    });
    // [#2287 후속/1.hwpx p58] 문단 내부 저장 vpos 리셋(ls[k] vpos<=0, 직전
    // vpos>5000)이 있는 host 는 컨트롤이 서로 다른 쪽의 저장 줄에 앉는
    // 구조 — v_off 오름차순 정렬(#986/#1088)이 저장 줄 순서를 뒤집으면
    // (1.hwpx pi=322: TAC(v_off 0)가 자리차지(v_off 1768) 앞으로) 리셋
    // 경계 배치가 무너져 두 표가 같은 쪽에 겹친다. #1639 음수-혼재와
    // 동일하게 정렬을 끄고 배열(저장) 순서를 보존한다.
    let has_mid_para_vpos_reset = para
        .line_segs
        .windows(2)
        .any(|w| crate::renderer::typeset::stored_line_restarts_page(&w[0], &w[1]));
    // [#5807] 자리차지(양수 v_off) 표와 TAC 표가 한 host 에 co-anchored 되면
    // 아래 정렬 키가 TAC 에 0 을 주어 TAC 가 float **앞**으로 온다. 한글의 실제
    // 배치는 선언 위치의 겹침 여부로 갈린다:
    // - float v_off 가 TAC 호스트 줄 높이보다 **작으면**(겹침) float 가 그 자리를
    //   차지하고 TAC 줄이 아래로 밀린다 — float 먼저 (1880690: v_off 937 <
    //   TAC 줄 28024, 뒤집히면 2쪽 354.6px 넘침. 저장 배열 순서·TAC 저장 줄
    //   vpos 12924 도 float 먼저).
    // - float v_off 가 TAC 줄 높이 **이상이면**(비겹침) TAC 는 문단 상단에
    //   남는다 — TAC 먼저 (rowbreak-problem-pages s1 p28: v_off 9188 ≥ TAC 줄
    //   8041, 기존 정렬이 이미 한글 18쪽과 일치 — #1488 핀).
    // 겹침 케이스만 #1639/#2287 과 같이 정렬을 끄고 배열(저장) 순서를 보존한다.
    // v_off 0/음수 float 와의 혼재(tiebreak 로 float 앞세움)는 종전 유지.
    let tac_host_line_height_hu = para
        .controls
        .iter()
        .filter_map(|c| match c {
            Control::Table(t) if flow.is_effective_tac_table(para, t, fmt) => {
                // 소속 줄 매칭이 실패하는 단일 줄 host 는 ls[0] 이 곧 TAC 줄이다
                // (1880690: ls[0] lh=28024 = 표높이 27744+바깥여백).
                let li = flow.tac_table_line_index(para, t, fmt).unwrap_or(0);
                para.line_segs.get(li).map(|ls| ls.line_height)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0);
    // [#6879] `v_off` 의 기준점은 문단 상단이 아니라 **앵커 줄**(그 개체의 제어
    // 문자가 실린 저장 줄)이다. 문단 상단 기준으로 견주면 TAC 줄 **뒤**에 앵커된
    // float 이 "겹침"으로 오판되어 TAC 앞으로 나가고, TAC 라벨이 흐름 끝까지
    // 밀린다 (156767332 7쪽 pi=73: TAC 줄0 lh 3580 · float 앵커 줄1 vpos 4060 ·
    // v_off 2512 → 문단 상단 기준 2512 < 3580 "겹침"이지만 앵커 기준 6572 ≥ 3580
    // 으로 비겹침이고, 한글도 TAC 라벨을 쪽 상단에 둔다).
    //
    // `stored_float_anchor_offset_hu` 는 앵커가 첫 줄이거나 저장 줄이 개체 아래로
    // 가는 형상이면 0 을 돌려주므로, `#5807` 의 두 핀은 값이 그대로다
    // (1880690: 앵커 줄0 → 937 < 28024 겹침 유지 / s1 p28: 9188 ≥ 8041 비겹침 유지).
    let has_tac_overlapped_by_positive_float = tac_host_line_height_hu > 0
        && para.controls.iter().enumerate().any(|(ctrl_index, c)| {
            matches!(c, Control::Table(t)
            if is_para_topbottom_float(&t.common)
                && {
                    let v_off = signed_hwpunit(t.common.vertical_offset);
                    let anchor_top = crate::renderer::layout::stored_float_anchor_offset_hu(
                        para, t, ctrl_index,
                    );
                    v_off > 0 && anchor_top.saturating_add(v_off) < tac_host_line_height_hu
                })
        });
    // 서로 다른 쪽의 문단 상대 위치는 같은 쪽의 세로 순서가 아니다.
    // 원본의 분할 불가 흐름 표가 오프셋 프레임으로 한 단을 넘으면,
    // fit/이월이 원문 소유 순서를 결정해야 한다. 같은 단 안의 float 정렬은 유지한다.
    let has_cross_column_flow_table = !flow.session_edited()
        && !para.stored_text_partition_dirty
        && !para.line_segs.is_empty()
        && para.line_segs.iter().all(|seg| {
            seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        })
        && para.controls.iter().any(|ctrl| {
            matches!(ctrl, Control::Table(table)
                if is_para_topbottom_float(&table.common)
                    && table.common.flow_with_text
                    && !table.common.allow_overlap
                    && table.layout_page_break() == crate::model::table::TablePageBreak::None
                    && table.common.height > 0
                    && table.common.height < 0x8000_0000
                    && crate::renderer::hwpunit_to_px(
                        signed_hwpunit(table.common.vertical_offset).max(0), flow.dpi(),
                    ) + crate::renderer::hwpunit_to_px(table.common.height as i32, flow.dpi())
                        + crate::renderer::hwpunit_to_px(
                            i32::from(table.outer_margin_top)
                                + i32::from(table.outer_margin_bottom), flow.dpi(),
                        ) > column_height)
        });
    // 저장 줄 없는 공백 host 는 줄 배치만 글자 host 와 같다. 글자가 없으므로 [#1510] 의
    // 제목 글·공동 앵커 표 순서 문제가 없고, 흐름 개체가 하나뿐이라 이 정렬이 바꾸는 것은
    // 글자처럼 취급 표와 그 줄 아래에서 시작하는 양수 오프셋 표의 순서뿐이다(TAC 먼저).
    let host_has_real_text = para
        .text
        .chars()
        .any(|c| c > '\u{001F}' && c != '\u{FFFC}' && !c.is_whitespace());
    // 겹침을 허용하지 않는(HWP 5.0 표 70 bit 14 = 0) 문단 기준 자리차지 표의 선언 상자가
    // 서로 겹치면 선언 위치에 함께 놓일 수 없다. 한/글은 앞 컨트롤을 먼저 놓고 뒤 컨트롤을
    // 그 아래로 민다 — 세로 오프셋 순서가 아니라 배열 순서다(성북구 자원순환집행계획
    // pi261: 오프셋 309·133·2392 의 5×3·1×1·5×2 표를 한/글 2020 Print 는 5×3(20·21쪽) →
    // 1×1 → 5×2(22쪽) 순으로 놓는다). 겹치지 않는 선언 상자는 위치가 곧 순서이므로 종전
    // 정렬(#986/#1088)을 유지한다.
    let has_overlapping_declared_float_tables =
        (0..para.controls.len()).any(|index| declared_float_band_overlaps_preceding(para, index));
    let should_sort_para_float_tables = !host_has_real_text
        && !preserve_float_order
        && !has_overlapping_declared_float_tables
        && !has_negative_para_float
        && !has_mid_para_vpos_reset
        && !has_tac_overlapped_by_positive_float
        && !has_cross_column_flow_table;
    let float_table_voffset = |ctrl: &Control| -> i32 {
        match ctrl {
            Control::Table(t)
                if should_sort_para_float_tables && is_para_topbottom_float(&t.common) =>
            {
                t.common.vertical_offset as i32
            }
            // 글자처럼 취급한 표의 줄 아래에서 시작하는 문단 기준 어울림 표도 그 줄 뒤에 놓는다
            // (문서 #812 8쪽: 오프셋 5618 ≥ 제목 표 줄 5198).
            Control::Table(t)
                if !host_has_real_text
                    && !has_mid_para_vpos_reset
                    && !t.common.treat_as_char
                    && t.common.text_wrap == crate::model::shape::TextWrap::Square
                    && t.common.vert_rel_to == crate::model::shape::VertRelTo::Para
                    && t.common.vert_align == crate::model::shape::VertAlign::Top
                    && tac_host_line_height_hu > 0
                    && signed_hwpunit(t.common.vertical_offset) >= tac_host_line_height_hu =>
            {
                signed_hwpunit(t.common.vertical_offset)
            }
            _ => 0,
        }
    };
    // 자리차지 개체는 서로 겹치지 않는다. 먼저 선언된 표가 제 오프셋 자리를 차지하고, 뒤 표는
    // 그 프레임과 겹치면 아래로 밀린다. 뒤 표가 앞 표 위에 들어가면(참고2: 라벨 0 + 줄 높이
    // ≤ 표 3063) 오프셋 정렬대로 앞으로 오고, 겹쳐 밀린 표는 자기를 민 앞 표들 뒤에 둔다
    // (#10071 성북구 pi=261: 0.5mm 그림 상자 87.6mm 가 1.1mm 표 227.7mm 와 겹침,
    // issue1639 양수 fixture: 0.2mm 표가 0.7mm 표와 겹침 — 한/글 2020 Print 는 선언 순서).
    // 글자처럼 취급 표와의 순서는 위 정렬 키가 그대로 정한다.
    let float_must_follow: Vec<Vec<usize>> = {
        let mut placed: Vec<(usize, i64, i64)> = Vec::new();
        para.controls
            .iter()
            .enumerate()
            .map(|(ci, ctrl)| match ctrl {
                Control::Table(t)
                    if should_sort_para_float_tables && is_para_topbottom_float(&t.common) =>
                {
                    let frame = (i64::from(t.common.height)
                        + i64::from(t.outer_margin_top)
                        + i64::from(t.outer_margin_bottom))
                    .max(1);
                    let raw = i64::from(signed_hwpunit(t.common.vertical_offset));
                    let mut top = raw;
                    while let Some(&(_, _, bottom)) = placed
                        .iter()
                        .filter(|&&(_, start, end)| top < end && start < top + frame)
                        .max_by_key(|&&(_, _, end)| end)
                    {
                        top = bottom;
                    }
                    let pushers = if top > raw {
                        placed
                            .iter()
                            .filter(|&&(_, start, _)| start <= top)
                            .map(|&(earlier, _, _)| earlier)
                            .collect()
                    } else {
                        Vec::new()
                    };
                    placed.push((ci, top, top + frame));
                    pushers
                }
                _ => Vec::new(),
            })
            .collect()
    };
    let table_flow_tiebreak = |ctrl: &Control| -> u8 {
        match ctrl {
            Control::Table(t) if !flow.is_effective_tac_table(para, t, fmt) => 0,
            Control::Table(t) if flow.is_effective_tac_table(para, t, fmt) => 1,
            _ => 1,
        }
    };
    let mut ctrl_order: Vec<usize> = storage.collect(0..para.controls.len())?;
    // 원본 빈 carrier의 서로 다른 저장 줄은 같은 앵커가 아니다. TAC 보조 키가
    // 앞 줄의 표를 뒤 줄 float 뒤로 보내지 않도록 paint와 같은 줄 소속을 먼저 쓴다.
    // 같은 줄 안의 기존 정렬과 편집·합성 줄의 기존 경로는 유지한다.
    let stored_control_lines = if !para.stored_text_partition_dirty
        && ((!flow.session_edited() && para.empty_control_stream_position(0).is_some())
            || (!flow.session_edited() && stored_line_follows_float_below_inline_table(para))
            || (!flow.session_edited() && crate::renderer::float_placement::stored_float_line_opens_page_after_inline_table(para))
            || (!has_negative_para_float
                && !para.cell_format_vpos_dirty
                && fmt.computed_host_lines.is_none()
                && !para.line_segs.is_empty()
                && complete_whitespace_table_stream_with_storage(para, storage)?))
        && para
            .line_segs
            .iter()
            .all(|seg| seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
    {
        let mut lines = storage.vec(ctrl_order.len())?;
        let mut complete = true;
        for &ci in &ctrl_order {
            if let Some(line) = crate::renderer::layout::control_line_seg_index(para, ci) {
                storage.push(&mut lines, line)?;
            } else {
                complete = false;
                break;
            }
        }
        complete.then_some(lines)
    } else {
        None
    };
    storage.stable_sort_by(&mut ctrl_order, |&a, &b| {
        let key = |i: usize| {
            (
                stored_control_lines.as_ref().map_or(0, |lines| lines[i]),
                float_table_voffset(&para.controls[i]),
                table_flow_tiebreak(&para.controls[i]),
            )
        };
        key(a).cmp(&key(b))
    })?;
    let mut pos = 0;
    while pos < ctrl_order.len() {
        let ci = ctrl_order[pos];
        let last_pusher = float_must_follow[ci]
            .iter()
            .filter_map(|pusher| ctrl_order.iter().position(|&c| c == *pusher))
            .max();
        if let Some(last) = last_pusher.filter(|&last| last > pos) {
            let moved = ctrl_order.remove(pos);
            ctrl_order.insert(last, moved);
        } else {
            pos += 1;
        }
    }
    move_square_tables_into_gap_above(para, &mut ctrl_order);
    for stack in rowbreak_stacks_in_storage_order {
        let mut declared = stack.iter().copied();
        for control in &mut ctrl_order {
            if stack.binary_search(control).is_ok() {
                *control = declared.next().expect("stack retains its slots");
            }
        }
    }
    // 공동 앵커의 첫 오프셋 상자에 들어가지 않는 개체는 뒤의 첫 수용 가능한
    // 형제에게 그 자리를 넘긴다. 이후 형제는 이미 소비한 앵커를 공유하므로
    // 높이 정렬을 반복하지 않는다. 앞쪽 끝에서 소진된 오프셋에는 적용하지 않는다.
    if !flow.session_edited() && stored_control_lines.is_some() {
        let mut opened_lines = std::collections::HashSet::new();
        for pos in 0..ctrl_order.len() {
            let ci = ctrl_order[pos];
            let Some(line) = stored_cross_column_flow_line(para, ci, column_height, flow.dpi())
            else {
                continue;
            };
            if !storage.insert_set(&mut opened_lines, line)? {
                continue;
            }
            let Control::Table(first) = &para.controls[ci] else {
                continue;
            };
            if crate::renderer::float_placement::para_offset_consumed_by_page_break(
                para,
                first,
                column_height,
                flow.dpi(),
            ) || whole_flow_offset_frame(first, flow.dpi()) <= column_height
            {
                continue;
            }
            if let Some(next) = (pos + 1..ctrl_order.len()).find(|&next| {
                let ci = ctrl_order[next];
                stored_cross_column_flow_line(para, ci, column_height, flow.dpi()) == Some(line)
                    && matches!(&para.controls[ci], Control::Table(table)
                        if whole_flow_offset_frame(table, flow.dpi()) <= column_height)
            }) {
                let fitting = ctrl_order.remove(next);
                ctrl_order.insert(pos, fitting);
            }
        }
    }
    // 자리차지 표 때문에 블록 경로에 들어와도, 글과 줄을 나누는 표의 소유자는
    // 글줄이다. 이 표까지 독립 항목으로 내보내면 뒤 본문이 표 줄 다음부터 시작한다.
    ctrl_order.retain(|&i| !crate::renderer::height_measurer::shares_host_text_line(para, i));
    // is_first_table/is_last_table 는 배열순서가 아닌 "놓이는 순서(ctrl_order)"
    // 기준으로 잡아, pre/post 텍스트와 spacing 이 실제 배치 첫/마지막 표에 붙도록 한다.
    // 쪽·종이 기준 비-TAC 표는 host 줄 흐름 밖에 놓여 표 앞 줄을 소유하지 않는다.
    // 같은 저장 줄에서 먼저 정렬돼도 앞 줄(누름틀 줄 등)은 흐름에 참여하는 첫 표가
    // 내보낸다(결재문서: 쪽 기준 발신명의 상자 + 누름틀 뒤 다음 줄로 넘긴 TAC 표).
    let is_table = |i: usize| matches!(para.controls[i], Control::Table(_));
    let flows_with_host = |i: usize| match &para.controls[i] {
        Control::Table(table) => {
            table.common.treat_as_char
                || matches!(
                    table.common.vert_rel_to,
                    crate::model::shape::VertRelTo::Para
                )
        }
        _ => false,
    };
    let first_placed_table = ctrl_order
        .iter()
        .copied()
        .find(|&i| flows_with_host(i))
        .or_else(|| ctrl_order.iter().copied().find(|&i| is_table(i)));
    let last_placed_table = ctrl_order
        .iter()
        .copied()
        .rev()
        .find(|&i| matches!(para.controls[i], Control::Table(_)));

    Ok(ControlPlacementOrder {
        ctrl_order,
        first_placed_table,
        last_placed_table,
    })
}
