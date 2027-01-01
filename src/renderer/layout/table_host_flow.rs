//! 분할 표 종료 뒤 저장 호스트 줄의 전진량을 조판과 실제 배치에서 공유한다.

use crate::model::{control::Control, paragraph::Paragraph, table::Table};
use crate::renderer::{layout::LayoutEngine, px_to_hwpunit, style_resolver::ResolvedStyleSet};

impl LayoutEngine {
    /// 바로 앞 문단의 나뉜 표가 끝난 뒤, 저장 사다리가 입증한 호스트 줄이 흐름에 남아 있는가.
    /// 그 줄은 실제 글줄 자리이므로 이 문단의 표가 여백처럼 회수하지 않는다.
    pub(super) fn previous_split_table_owns_host_line(
        &self,
        paragraphs: &[Paragraph],
        para_index: usize,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let Some((prev_index, prev)) = para_index
            .checked_sub(1)
            .and_then(|index| Some((index, paragraphs.get(index)?)))
        else {
            return false;
        };
        let style = |index: usize| {
            styles
                .para_styles
                .get(paragraphs.get(index)?.para_shape_id as usize)
        };
        prev.controls.iter().any(|control| {
            matches!(control, Control::Table(table)
                if stored_unconsumed_rowbreak_host_advance_hu(
                    self.profile.get().hwp5_stored_pagination_layout(),
                    prev,
                    table,
                    prev_index.checked_sub(1).and_then(|index| paragraphs.get(index)),
                    paragraphs.get(para_index),
                    false,
                    true,
                    style(prev_index)
                        .map_or(0, |style| px_to_hwpunit(style.spacing_after, self.dpi)),
                    style(para_index)
                        .map_or(0, |style| px_to_hwpunit(style.spacing_before, self.dpi)),
                )
                .is_some())
        })
    }
}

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
    host_spacing_after_hu: i32,
    next_spacing_before_hu: i32,
) -> Option<i32> {
    // 표 제어만 있는 줄의 전진은 머리 조각의 앵커가 소비한다.
    // 실제 공백 문자를 저장한 줄은 이어받는 조각 뒤에도 별도 흐름을 소유할 수 있다.
    // 글자 없는 host 라도 저장 줄이 앞 문단 줄보다 위로 되감겨 있으면 그 줄은 머리
    // 조각의 쪽이 아니라 꼬리 조각이 끝나는 쪽에 저장된 것이다(156403546 pi=5: 앞 문단 vpos
    // 22923, host vpos 17787 = 2쪽 꼬리 조각 끝, 다음 문단 20923 = host + lh 1900 + ls 1236).
    // 한/글 2020 Print 2쪽: 꼬리 조각 아래끝 뒤 41.8px 에서 다음 문단 표가 시작한다.
    let host_line_rewinds_to_tail_page = prev_para.is_some_and(|prev| {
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
    let host_line_follows_tail = host_line_rewinds_to_tail_page
        || prev_para.is_some_and(|prev| host_line_is_stored_inside_split_table(prev, para, table));
    if host_line_consumed
        || (is_continuation
            && !host_line_follows_tail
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
            next_spacing_before_hu,
            host_line_follows_tail,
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

/// 나뉜 표의 호스트 줄이 앞 문단 끝과 표 전체 높이 사이에 저장돼 있는가.
///
/// 문단 위 끝에 놓인 자리차지 표의 호스트 줄은 표 아래에 온다. 표가 나뉘지 않았으면 그 줄은
/// 앞 문단 끝에서 표 높이 이상 떨어지고, 머리 조각과 같은 쪽의 표 앞 줄이면 앞 문단 끝에
/// 붙는다. 그 사이의 저장 위치는 다음 쪽에서 끝난 꼬리 조각의 아래끝이다.
fn host_line_is_stored_inside_split_table(
    prev: &Paragraph,
    para: &Paragraph,
    table: &Table,
) -> bool {
    use crate::model::paragraph::LineSeg;
    if prev.stored_text_partition_is_dirty()
        || prev.cell_format_vpos_dirty
        || table.common.vertical_offset != 0
        || !prev.controls.is_empty()
    {
        return false;
    }
    let (Some(before), Some(host)) = (prev.line_segs.last(), para.line_segs.first()) else {
        return false;
    };
    if (before.tag | host.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 {
        return false;
    }
    let before_end = i64::from(before.vertical_pos)
        + i64::from(before.line_height)
        + i64::from(before.line_spacing);
    let gap = i64::from(host.vertical_pos) - before_end;
    gap > i64::from(host.line_height) + i64::from(host.line_spacing)
        && gap < i64::from(table.common.height)
}
