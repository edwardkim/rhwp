//! 쪽 기준 자리차지 표는 앞 쪽에 남고 그 호스트 글줄만 다음 쪽 첫 줄이 된 저장 조판을 배치한다.
use crate::model::control::Control;
use crate::model::paragraph::{ColumnBreakType, Paragraph};
use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
use crate::renderer::float_placement::signed_hwpunit;
use crate::renderer::typeset::{
    hwpunit_to_px, is_synthetic_line_seg, para_has_visible_text, PageItem, TypesetState,
};

/// 저장 사다리가 표와 호스트 글줄의 서로 다른 쪽 소속을 증명하는가.
/// 앞 문단의 줄은 표 아래끝(`오프셋 + 바깥여백 + 높이`)으로 밀렸고, 그 뒤에 들어가지 못한
/// 호스트 줄은 새 쪽 원점 0에서 시작하며 다음 문단이 그 줄의 끝에서 이어진다.
fn host_line_restarts_after_page_table(
    previous: &Paragraph,
    host: &Paragraph,
    next: &Paragraph,
    body_height_hu: i32,
) -> bool {
    let [Control::Table(table)] = host.controls.as_slice() else {
        return false;
    };
    let common = &table.common;
    if common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Page
        || common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || host.column_type != ColumnBreakType::None
        || !para_has_visible_text(host)
        || !previous.controls.is_empty()
        || [previous, host, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
    {
        return false;
    }
    let ([.., before], [first, ..], [.., last], [after, ..]) = (
        previous.line_segs.as_slice(),
        host.line_segs.as_slice(),
        host.line_segs.as_slice(),
        next.line_segs.as_slice(),
    ) else {
        return false;
    };
    if [before, first, last, after]
        .iter()
        .any(|line| is_synthetic_line_seg(line))
    {
        return false;
    }
    let end = |line: &crate::model::paragraph::LineSeg| {
        i64::from(line.vertical_pos) + i64::from(line.line_height) + i64::from(line.line_spacing)
    };
    let table_bottom = i64::from(signed_hwpunit(common.vertical_offset))
        + i64::from(table.outer_margin_top)
        + i64::from(common.height)
        + i64::from(table.outer_margin_bottom);
    first.vertical_pos == 0
        && (i64::from(before.vertical_pos) - table_bottom).abs() <= 2
        && end(before) + i64::from(first.line_height) > i64::from(body_height_hu)
        && i64::from(after.vertical_pos) == end(last)
}

/// 표를 현재 쪽에 두고 호스트 글줄을 다음 쪽 첫 줄로 옮긴다. 배치했으면 참.
pub(super) fn place_page_table_before_host_page(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    dpi: f64,
) -> bool {
    let Some((previous, next)) = para_idx
        .checked_sub(1)
        .and_then(|index| paragraphs.get(index))
        .zip(paragraphs.get(para_idx + 1))
    else {
        return false;
    };
    let previous_owns_flow = matches!(
        st.current_items.last(),
        Some(PageItem::FullParagraph { para_index }) if *para_index + 1 == para_idx
    );
    if st.col_count != 1
        || st.profile.session_edited()
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || !previous_owns_flow
        || !host_line_restarts_after_page_table(
            previous,
            para,
            next,
            crate::renderer::px_to_hwpunit(st.layout.body_area.height, dpi),
        )
    {
        return false;
    }
    st.append_item(PageItem::Table {
        para_index: para_idx,
        control_index: 0,
    });
    st.force_new_page();
    st.record_vpos_column_anchor(st.current_height);
    st.record_vpos_page_origin(Some(0));
    st.record_vpos_lazy_origin(None);
    st.record_vpos_origin_provenance(true);
    st.append_item(PageItem::PartialParagraph {
        para_index: para_idx,
        start_line: 0,
        end_line: para.line_segs.len(),
    });
    let height: i32 = para
        .line_segs
        .iter()
        .map(|line| line.line_height + line.line_spacing)
        .sum();
    st.align_flow_to(st.current_height + hwpunit_to_px(height, dpi));
    st.mark_pre_emitted_host(para_idx);
    true
}
