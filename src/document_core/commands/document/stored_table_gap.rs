//! 원본에 저장된 다음 문단의 위치로 표가 실제로 글을 밀었는지 본다.

use crate::model::shape::VertRelTo;
use crate::model::table::Table;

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
    let (Some(host_first), Some(&Some((next_first, _)))) = (host_first, following.first()) else {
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
