//! 분할 표 종료 뒤 저장 호스트 줄의 전진량을 조판과 실제 배치에서 공유한다.

use crate::model::{paragraph::Paragraph, table::Table};

/// 저장 사다리가 입증한 호스트 줄을 분할 종료 뒤 한 번 소비한다.
/// 이미 방출한 줄과 편집으로 무효화한 저장 위치는 종료 여백에 다시 더하지 않는다.
///
/// `is_continuation` 은 이 끝 조각이 앞 쪽에서 이어받은 조각인지다. 여러 쪽으로 나뉜 표의
/// 끝 조각만 #687 의 종료 계약(오프셋·다음 문단 개체 조건 없이 접힌 사다리)을 쓰고,
/// 한 쪽에 통째로 놓인 표는 #2439 계약을 그대로 따른다.
pub(crate) fn stored_unconsumed_rowbreak_host_advance_hu(
    native_stored_layout: bool,
    para: &Paragraph,
    table: &Table,
    prev_para: Option<&Paragraph>,
    next_para: Option<&Paragraph>,
    host_line_consumed: bool,
    is_continuation: bool,
    host_line_at_tail_end: bool,
    host_spacing_after_hu: i32,
) -> Option<i32> {
    // 표 제어만 있는 줄의 전진은 머리 조각의 앵커가 소비한다.
    // 실제 공백 문자를 저장한 줄은 이어받는 조각 뒤에도 별도 흐름을 소유할 수 있다.
    // 글자 없는 host 라도 저장 줄이 앞 문단 줄보다 위로 되감겨 있으면 그 줄은 머리
    // 조각의 쪽이 아니라 꼬리 조각이 끝나는 쪽에 저장된 것이다(156403546 pi=5: 앞 문단 vpos
    // 22923, host vpos 17787 = 2쪽 꼬리 조각 끝, 다음 문단 20923 = host + lh 1900 + ls 1236).
    // 한/글 2020 Print 2쪽: 꼬리 조각 아래끝 뒤 41.8px 에서 다음 문단 표가 시작한다.
    // 꼬리 조각 끝에 저장 host 글줄이 정확히 놓인 경우도 같은 꼬리 쪽 흐름이다.
    let host_line_rewinds_to_tail_page = host_line_at_tail_end || prev_para.is_some_and(|prev| {
        !prev.stored_text_partition_is_dirty()
            && !prev.cell_format_vpos_dirty
            && matches!(
                (prev.line_segs.last(), para.line_segs.first()),
                (Some(before), Some(host))
                    if before.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && host.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                        && host.vertical_pos > 0
                        && host.vertical_pos < before.vertical_pos
            )
    });
    if host_line_consumed
        || (is_continuation
            && !host_line_rewinds_to_tail_page
            && !para
                .text
                .chars()
                .any(|ch| ch > '\u{001f}' && ch != '\u{fffc}'))
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || next_para.is_some_and(|next| {
            next.stored_text_partition_is_dirty() || next.cell_format_vpos_dirty
        })
    {
        return None;
    }
    if is_continuation {
        crate::renderer::float_placement::split_rowbreak_empty_host_terminal_line_advance_hu(
            native_stored_layout,
            para,
            table,
            next_para,
            host_spacing_after_hu,
        )
    } else {
        crate::renderer::float_placement::native_empty_host_rowbreak_line_advance_hu(
            native_stored_layout,
            para,
            table,
            next_para,
        )
    }
}
