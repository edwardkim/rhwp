//! 원본에 저장된 다음 문단의 위치로 표가 실제로 글을 밀었는지 본다.

use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::VertRelTo;
use crate::model::table::Table;
use crate::renderer::float_placement::{float_table_crosses_band, is_para_topbottom_float};
use crate::renderer::hwpunit_to_px;

const TOLERANCE_HU: i32 = 60;

/// 원본의 다음 문단이 표 위 빈 공간에 놓여 표가 글을 밀지 않았으면 참이다.
/// 글줄이 표 아래에 저장된 문단은 다음 문단이 그 줄에 바로 이어지므로 제외한다.
/// 빈 공간을 채운 문단 뒤의 글이 표 아래끝에 이어지면 표가 그 글을 민 것이므로 거짓이다.
pub(super) fn next_line_sits_above_table(
    table: &Table,
    previous_end: Option<i32>,
    host_first: Option<i32>,
    following: &[Option<(i32, i32)>],
) -> bool {
    let (Some(host_first), Some(&Some((next_first, next_end)))) = (host_first, following.first())
    else {
        return false;
    };
    if table.common.vert_rel_to != VertRelTo::Para || next_first <= host_first {
        return false;
    }
    let offset = table.common.vertical_offset as i32;
    let margins = i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom);
    let declared = offset
        .saturating_add(table.common.height as i32)
        .saturating_add(margins);
    // 첫 줄만 표 위 틈에 놓이고 같은 문단의 끝 줄은 이미 다음 쪽에서 시작한다.
    // 이 경우 표가 다음 줄을 밀었으므로 표의 전진을 생략할 수 없다.
    if next_end < next_first {
        return false;
    }
    let line_is_below_table =
        previous_end.is_some_and(|end| (host_first - end - declared).abs() <= TOLERANCE_HU);
    let table_top = host_first.saturating_add(offset);
    let text_resumes_below_table = following
        .iter()
        .map_while(|span| span.map(|(first, _)| first))
        .find(|&first| first < host_first || first > table_top)
        .is_some_and(|first| (first - host_first - declared).abs() <= TOLERANCE_HU);
    !line_is_below_table && next_first <= table_top && !text_resumes_below_table
}

/// 표의 외곽 높이를 저장 글줄에 미리 더하면 안 되는 단독 표 문단이다.
/// 뒤 문단의 저장 위치가 있고 실제 행 배치나 쪽 넘김이 전진을 소유하는 경우만 고른다.
pub(super) fn uses_laid_out_height(
    host: &Paragraph,
    previous_table: Option<&Table>,
    spans: &[Option<(i32, i32)>],
    index: usize,
    body_height: i32,
    dpi: f64,
) -> bool {
    let [Control::Table(table)] = host.controls.as_slice() else {
        return false;
    };
    let (Some((first, end)), Some(&Some((after, _)))) = (spans[index], spans.get(index + 1)) else {
        return false;
    };
    if !is_para_topbottom_float(&table.common)
        || table.common.vertical_offset != 0
        || table.caption.is_some()
        || !host.text.trim().is_empty()
        || first >= end
        || end >= after
    {
        return false;
    }
    let outer_height = |t: &Table| {
        i64::from(t.common.height)
            + i64::from(t.outer_margin_top)
            + i64::from(t.outer_margin_bottom)
    };
    let height = outer_height(table);
    // #10425 걸침 셀만 있는 행을 포함한 표에서 뒤 글이 선언 상자 안에 저장되면
    // 실제 행 높이를 따른다. 원본 외곽 높이는 그대로 저장한다.
    if !table.common.size_protect
        && i64::from(after) - i64::from(first) + i64::from(TOLERANCE_HU) < height
        && table.cells.iter().any(|cell| cell.row_span > 1)
        && table.get_raw_row_heights().contains(&0)
    {
        return true;
    }
    // #10691 앞 표의 영역을 가로지르는 표가 그 아래에 들어가지 않아
    // 다음 쪽으로 넘어가도 글은 앞 표 바로 아래에 남는다. 원래 저장 위치가
    // 두 표를 쌓은 아래끝이라는 증거가 있어야 한다.
    if index == 0 || after <= body_height {
        return false;
    }
    let (Some((previous, _)), Some(owner)) = (spans[index - 1], previous_table) else {
        return false;
    };
    if !is_para_topbottom_float(&owner.common) || owner.caption.is_some() {
        return false;
    }
    let top = previous.saturating_add(owner.common.vertical_offset as i32);
    let bottom = i64::from(top) + outer_height(owner);
    bottom < i64::from(body_height)
        && (i64::from(after) - bottom - height).abs() <= i64::from(TOLERANCE_HU)
        && float_table_crosses_band(
            table,
            owner,
            hwpunit_to_px(first, dpi),
            hwpunit_to_px(table.common.height as i32, dpi),
            hwpunit_to_px(top, dpi),
        )
}
