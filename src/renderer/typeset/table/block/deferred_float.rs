//! 쪽 제한을 켠 나누지 않는 표, 첫 조각에 실을 내용이 없는 쪽 경계 나눔 표와 앞쪽에 남는
//! 호스트 글줄을 분리한다.

use super::BlockTableInput;
use crate::model::table::TablePageBreak;
use crate::renderer::float_placement::{
    computed_empty_table_host, control_leaves_table_anchor_empty, is_para_topbottom_float,
    signed_hwpunit, ParagraphFloatFlow, ParagraphFloatPlacement,
};
use crate::renderer::hwpunit_to_px;
use crate::renderer::pagination::PageItem;
use crate::renderer::typeset::{DeferredStoredFrameControl, DeferredStoredFrameKind, TypesetState};

pub(super) fn try_defer(
    st: &mut TypesetState,
    input: BlockTableInput<'_>,
    below_crossed_band: Option<f64>,
    dpi: f64,
) -> bool {
    let BlockTableInput {
        para,
        table,
        ft,
        fmt,
        para_idx,
        ctrl_idx,
        ..
    } = input;
    if defer_filled_square(st, input, dpi) {
        return true;
    }
    // 나누지 않는 개체가 현재 글줄 사이에 들어가지 않으면 글줄은 현재 쪽에서
    // 계속 흐르고 개체만 다음 쪽 상단을 소유한다. 저장 좌표 대신 현재 구성을 쓴다.
    let computed_visible_host = fmt.host_composition.is_some()
        && input.is_first_placed
        && input.is_last_placed
        && fmt.computed_host_lines.as_deref().is_some_and(|lines| {
            ParagraphFloatPlacement::from_split_computed_host(
                para,
                table,
                ctrl_idx,
                st.current_height + fmt.spacing_before,
                lines,
                ft.effective_height,
                dpi,
            )
            .is_some()
        });
    // [#7620] 쪽 경계 나눔(RowBreak) 표도 첫 조각에 실을 내용이 하나도 없으면 나누지 않는다.
    // 바깥 위 여백 + 첫 행의 첫 줄과 안 여백 + 바깥 아래 여백이 현재 쪽에 들어가지 않고 표 상자
    // 전체는 새 쪽에 들어가면, 한/글은 표만 다음 쪽 위로 옮기고 표 문단과 뒤 글줄은 현재 쪽에
    // 계속 흘린다. 이때는 쪽 영역 제한 여부와 무관하다(한컴독스 Print, 생성 대조군
    // `samples/issue7620/b-rowbreak-bottom-margin-overflow.hwp` 1쪽 뒤 문단 · 2쪽 표).
    // 한 행이라도 들어가면 기존 분할 경로가 행 경계에서 나눈다(같은 대조 40행 표).
    let table_top = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let bottom =
        table_top + ft.effective_height + hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let restarted_below = saved_successor_restarts_below_frame(st, input, bottom, dpi);
    let saved_host = saved_host_matches_current_frame(st, input, dpi) || restarted_below;
    // 글이 없는 호스트의 표는 문단 위 간격 없이 현재 흐름 위치에 바로 놓인다.
    let host_spacing = if computed_empty_table_host(para, table) {
        0.0
    } else {
        fmt.spacing_before
    };
    let defer_rowbreak = table.layout_page_break() == TablePageBreak::RowBreak
        && input.mt.is_some_and(|mt| {
            let outer_top = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
            let outer_bottom = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
            let first_unit = mt.min_first_line_height_for_row(0, 0.0) + mt.max_padding_for_row(0);
            let whole = outer_top + ft.effective_height + outer_bottom;
            let first_unit_does_not_fit = first_unit > 0.0
                && st.current_height + host_spacing + outer_top + first_unit + outer_bottom
                    > st.available_height();
            // 저장 사다리가 호스트 줄 바로 뒤에 본문이 같은 쪽에 남았음을 증명하면
            // 첫 행만 들어가더라도 개체 전체가 다음 쪽을 소유한다 (#9387).
            let stored_body_follows_host = saved_host
                && input
                    .paragraphs_all
                    .get(para_idx + 1)
                    .is_some_and(crate::renderer::layout::para_has_non_whitespace_text)
                && !crate::renderer::typeset::rowbreak_table_has_internal_saved_vpos_reset(table);
            (first_unit_does_not_fit || stored_body_follows_host || restarted_below)
                && whole <= st.base_available_height()
        });
    // [#10691] 다른 표의 띠 아래로 내려간 표가 남은 자리에 들지 않으면, 한/글은 나눔 속성과 세로
    // offset 에 상관없이 표 전체를 다음 쪽 위로 옮기고 호스트와 뒤 글줄은 현재 쪽에 계속 흘린다.
    // 한 쪽보다 큰 표는 이월 상자로 나눌 수 없어 띠 아래에서 나누는 기존 경로에 둔다.
    let below_crossed_band = below_crossed_band.filter(|_| {
        input.is_first_placed
            && input.is_last_placed
            && para
                .controls
                .iter()
                .filter(|control| !control_leaves_table_anchor_empty(control))
                .count()
                == 1
            && bottom <= st.base_available_height()
    });
    // [#8651] 문단 기준 세로 offset 은 개체가 호스트와 같은 쪽에 있을 때의 원점이다.
    // 저장 사다리가 뒤 본문을 호스트 줄 바로 다음에 둔 경우(= 개체가 이 쪽 흐름을 밀지
    // 않고 다음 쪽으로 이월됨)에만 양수 offset 을 허용한다. 이월된 표는 offset 을 버리고
    // 다음 쪽 본문 위 + 바깥 위 여백에 놓인다(docs#817, 한/글 2024 13.0.0.4225 Print:
    // offset 1450HU=19.3px 표의 괘선이 rhwp 의 offset 적용 위치보다 20px 위, 괘선 간격 동일).
    // 음수 offset 과 계산 호스트 경로의 offset 은 독립 근거가 없어 기존처럼 제외한다.
    let vertical_offset = signed_hwpunit(table.common.vertical_offset);
    let current_page_offset = if below_crossed_band.is_some() {
        0.0
    } else if vertical_offset > 0 && saved_host {
        hwpunit_to_px(vertical_offset, dpi)
    } else if vertical_offset == 0 {
        0.0
    } else {
        return false;
    };
    if st.col_count != 1
        || !(table.layout_page_break() == TablePageBreak::None && table.common.flow_with_text
            || defer_rowbreak
            || below_crossed_band.is_some())
        || !is_para_topbottom_float(&table.common)
        || table.common.vert_align != crate::model::shape::VertAlign::Top
        || !(computed_empty_table_host(para, table)
            || saved_host
            || computed_visible_host
            || below_crossed_band.is_some())
        || table.caption.is_some()
        || !ft.table_footnotes.is_empty()
        || fmt.line_count() == 0
    {
        return false;
    }
    // 호스트의 문단 간격·빈 줄은 현재 쪽의 점유다. 다음 쪽의 표 프레임에
    // 다시 더하지 않으며, 그 쪽은 표의 바깥 여백과 실제 셀 상자를 소유한다.
    let available = st.available_height();
    // 현재 쪽에 들어가는지는 offset 이나 띠를 적용한 실제 현재 쪽 위치로 판정한다.
    let current_page_top = below_crossed_band.unwrap_or(st.current_height + current_page_offset);
    if !bottom.is_finite()
        || (!restarted_below && current_page_top + bottom <= available)
        || st.current_height + fmt.height_for_fit > available
    {
        return false;
    }
    // 저장 사다리가 앞 쪽에 남는 빈 문단 뒤의 문단을 이 상자 아래끝에서 새 쪽으로 다시
    // 시작하면, 그 문단이 이월 상자의 재시작 줄을 소유한다(`stored_table_next_page_placement`
    // 와 같은 계약). 그 문단의 앞 간격은 상자 아래끝에 다시 붙지 않는다(#8997 식량안보
    // 보고서 s2 문단 893 → 896: 빈 문단 894·895 는 89쪽, 896 의 저장 줄 22586HU = 상자 높이).
    // 띠 아래에서 통째로 넘어가 새 쪽 맨 위를 차지하는 표도 같은 등식으로 재시작 문단을 정한다.
    // 그 빈 문단이 다음 자리차지 표를 앵커해도 줄의 저장 시작은 앞 표의 바깥 아래끝이다. 이를
    // 묶지 않으면 다음 표까지 이월돼 두 표가 새 쪽 맨 위에 겹친다(docs#897 문단 598 → 599:
    // 67805 = 141 + 67523 + 141).
    let (stacked_page, stacked_top) = if below_crossed_band.is_some() {
        slot_below_deferred_frames(st, bottom)
    } else {
        (None, 0.0)
    };
    let restart_para = ((saved_host || below_crossed_band.is_some())
        && stacked_top == 0.0
        && !st.profile.session_edited()
        && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout()))
    .then(|| {
        let frame_hu = (bottom * 7200.0 / dpi).round() as i64;
        let following = input.paragraphs_all.get(para_idx + 1..)?;
        let blanks = following
            .iter()
            .take_while(|next| {
                next.controls.is_empty()
                    && !crate::renderer::layout::para_has_non_whitespace_text(next)
            })
            .count();
        let anchors_float = following.get(blanks).is_some_and(|next| {
            below_crossed_band.is_some()
                && !crate::renderer::layout::para_has_non_whitespace_text(next)
                && next.controls.iter().all(|control| {
                    matches!(control, crate::model::control::Control::Table(float)
                        if is_para_topbottom_float(&float.common))
                })
        });
        (para_idx + 1..para_idx + 1 + blanks + usize::from(anchors_float)).find(|&index| {
            input.paragraphs_all[index]
                .line_segs
                .first()
                .is_some_and(|line| i64::from(line.vertical_pos) == frame_hu)
                && crate::renderer::height_cursor::stored_frame_successor(
                    para_idx,
                    index,
                    input.paragraphs_all,
                    bottom,
                    dpi,
                )
        })
    })
    .flatten();
    if computed_visible_host {
        st.record_host_text_fragment(para_idx, 0..fmt.line_count(), para, fmt, dpi);
    }
    defer_box(st, input, stacked_page, stacked_top, restart_para, dpi);
    true
}

/// 호스트 글줄을 현재 쪽에 두고 표 상자만 이월한다.
fn defer_box(
    st: &mut TypesetState,
    input: BlockTableInput<'_>,
    stacked_page: Option<usize>,
    stacked_top: f64,
    restart_para: Option<usize>,
    dpi: f64,
) {
    let BlockTableInput {
        table,
        ft,
        fmt,
        para_idx,
        ctrl_idx,
        ..
    } = input;
    let table_top = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
    let bottom =
        table_top + ft.effective_height + hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    st.append_item(PageItem::PartialParagraph {
        para_index: para_idx,
        start_line: 0,
        end_line: fmt.line_count(),
    });
    st.advance_flow_by(fmt.total_height);
    st.mark_pre_emitted_host(para_idx);
    st.defer_stored_frame(DeferredStoredFrameControl {
        // 재시작 문단은 표와 같은 다음 쪽에서 시작한다(`entry` 의 저장 이월 경로와 같다).
        target_page: stacked_page.or(restart_para.map(|_| st.pages.len() + 1)),
        kind: DeferredStoredFrameKind::Table,
        para_index: para_idx,
        control_index: ctrl_idx,
        placement: ParagraphFloatPlacement {
            // 재시작 줄을 소유한 이월 상자는 다음 줄 흐름이다(`entry` 저장 이월 경로와 같다).
            flow: if restart_para.is_some() {
                ParagraphFloatFlow::NextLine
            } else {
                ParagraphFloatFlow::EmptyHost
            },
            anchor_y: 0.0,
            stored_host_origin: None,
            stored_successor_line_origin: restart_para.map(|_| bottom),
            table_left: None,
            table_top: stacked_top + table_top,
            occupied_bottom: stacked_top + bottom,
        },
        following_body_para_index: restart_para,
    });
}

/// 단 너비를 채우는 어울림 표도 저장 사다리가 뒤 줄을 호스트 쪽에 남겼으면 상자만 다음 쪽을
/// 소유한다. 위 캡션은 상자의 일부로 함께 옮긴다(문서 이슈 #786 225·226쪽).
fn defer_filled_square(st: &mut TypesetState, input: BlockTableInput<'_>, dpi: f64) -> bool {
    let BlockTableInput {
        para,
        table,
        ft,
        fmt,
        para_idx,
        ..
    } = input;
    if st.profile.session_edited()
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || !input.is_first_placed
        || !input.is_last_placed
        || st.col_count != 1
        || !(table.layout_page_break() == TablePageBreak::RowBreak
            || (table.layout_page_break() == TablePageBreak::None && table.common.flow_with_text))
        || !ft.table_footnotes.is_empty()
        || fmt.line_count() == 0
    {
        return false;
    }
    let stays = input.paragraphs_all.get(para_idx + 1).is_some_and(|next| {
        crate::renderer::float_placement::stored_square_successor_stays_on_host_page(
            para,
            next,
            table,
            crate::renderer::px_to_hwpunit(st.inline_flow_column().width, dpi),
            crate::renderer::px_to_hwpunit(st.base_available_height(), dpi),
        )
    });
    let bottom = hwpunit_to_px(i32::from(table.outer_margin_top), dpi)
        + ft.effective_height
        + hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let available = st.available_height();
    if !stays
        || !bottom.is_finite()
        || bottom > st.base_available_height()
        || st.current_height + bottom <= available
        || st.current_height + fmt.height_for_fit > available
    {
        return false;
    }
    defer_box(st, input, None, 0.0, None, dpi);
    true
}

/// [#10691] 먼저 다음 쪽으로 넘긴 상자와 겹치지 않는 자리. 그 아래에 들지 않으면 그다음 쪽 맨 위다.
/// 쪽 번호 `None` 은 바로 다음 쪽이다.
fn slot_below_deferred_frames(st: &TypesetState, height: f64) -> (Option<usize>, f64) {
    let next_page = st.pages.len() + 1;
    let frames = || {
        st.deferred_next_page_stored_frames
            .iter()
            .filter(|frame| frame.placement.occupied_bottom > 0.0)
            .map(|frame| {
                (
                    frame.target_page.unwrap_or(next_page),
                    frame.placement.occupied_bottom,
                )
            })
    };
    let page = frames().map(|(page, _)| page).fold(next_page, usize::max);
    let top = frames()
        .filter(|(frame_page, _)| *frame_page == page)
        .map(|(_, bottom)| bottom)
        .fold(0.0, f64::max);
    if top > 0.0 && top + height > st.base_available_height() {
        (Some(page + 1), 0.0)
    } else {
        ((page > next_page).then_some(page), top)
    }
}

/// 저장 호스트 글줄이 모두 현재 쪽에 남고, 뒤 문단이 표 바깥 상자의 높이에서 새 쪽을 다시
/// 시작하는지. 표만 남은 자리를 넘겨 새 쪽 맨 위를 차지했다는 기록이다. 표 상자 하나는 남은
/// 자리에 들어가더라도 글줄과 함께는 들어가지 않을 때만 성립한다(문서 #879 20·21쪽:
/// 11658 = 283 + 11092 + 283, 한/글 2020 Print 는 호스트 아홉 줄 뒤 표만 21쪽 맨 위에 둔다).
fn saved_successor_restarts_below_frame(
    st: &TypesetState,
    input: BlockTableInput<'_>,
    frame: f64,
    dpi: f64,
) -> bool {
    let para = input.para;
    if st.profile.session_edited()
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || !input.is_first_placed
        || !input.is_last_placed
        || !crate::renderer::layout::para_has_non_whitespace_text(para)
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .controls
            .iter()
            .filter(|control| !control_leaves_table_anchor_empty(control))
            .count()
            != 1
        || para.line_segs.len() != input.fmt.line_count()
        || st.current_height + input.fmt.height_for_fit + frame <= st.available_height()
    {
        return false;
    }
    let real_line = |line: &crate::model::paragraph::LineSeg| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.vertical_pos >= 0
            && line.line_height > 0
    };
    let Some(next) = input.paragraphs_all.get(input.para_idx + 1) else {
        return false;
    };
    let (Some(first), Some(restart)) = (para.line_segs.first(), next.line_segs.first()) else {
        return false;
    };
    let base = st.vpos_page_base.or(st.vpos_lazy_base).unwrap_or(0);
    let Some(host_vpos) = first.vertical_pos.checked_sub(base) else {
        return false;
    };
    let host_origin = st.vpos_col_anchor + hwpunit_to_px(host_vpos, dpi);
    para.line_segs.iter().all(real_line)
        && real_line(restart)
        && para.line_segs.windows(2).all(|pair| {
            i64::from(pair[1].vertical_pos)
                == i64::from(pair[0].vertical_pos)
                    + i64::from(pair[0].line_height)
                    + i64::from(pair[0].line_spacing)
        })
        && restart.vertical_pos < first.vertical_pos
        && i64::from(restart.vertical_pos) == (frame * 7200.0 / dpi).round() as i64
        && next.column_type == crate::model::paragraph::ColumnBreakType::None
        && !next.stored_text_partition_is_dirty()
        && !next.cell_format_vpos_dirty
        && (host_origin - st.current_height - input.fmt.spacing_before).abs() <= dpi / 7200.0
}

/// 저장 호스트와 뒤 본문이 같은 쪽의 연속 글줄임을 실제 저장 사다리로 확인한다.
/// 개체만 이월될 때에도 이 줄들은 현재 쪽에 남는다. 계산 줄을 저장 줄로 간주하지 않는다.
/// 호스트 줄의 보이는 글자 여부는 이 연속성 증명과 무관하다(#8651: 「<서식1>」 호스트).
fn saved_host_matches_current_frame(
    st: &TypesetState,
    input: BlockTableInput<'_>,
    dpi: f64,
) -> bool {
    let para = input.para;
    if st.profile.session_edited()
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .controls
            .iter()
            .filter(|c| !control_leaves_table_anchor_empty(c))
            .count()
            != 1
    {
        return false;
    }
    let ([host], Some(next)) = (
        para.line_segs.as_slice(),
        input.paragraphs_all.get(input.para_idx + 1),
    ) else {
        return false;
    };
    let Some(line) = next.line_segs.first() else {
        return false;
    };
    let real_line = |line: &crate::model::paragraph::LineSeg| {
        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && line.vertical_pos >= 0
            && line.line_height > 0
    };
    let Some(style) = input.styles.para_styles.get(next.para_shape_id as usize) else {
        return false;
    };
    let base = st.vpos_page_base.or(st.vpos_lazy_base).unwrap_or(0);
    let Some(host_vpos) = host.vertical_pos.checked_sub(base) else {
        return false;
    };
    let Some(next_bottom) = line
        .vertical_pos
        .saturating_add(line.line_height)
        .checked_sub(base)
    else {
        return false;
    };
    let host_origin = st.vpos_col_anchor + hwpunit_to_px(host_vpos, dpi);
    let next_end = st.vpos_col_anchor + hwpunit_to_px(next_bottom, dpi);
    let gap = crate::renderer::px_to_hwpunit(input.fmt.spacing_after + style.spacing_before, dpi);
    // 세로 오프셋이 커서 뒤 글줄이 표 위 빈 자리에 들어가면, 그 줄은 표가 이 쪽에 있어도 호스트 줄
    // 바로 뒤에 놓인다. 표가 다음 쪽으로 넘어갔다는 근거가 되지 않는다. 오프셋은 문단 위 간격 앞에서
    // 잰다.
    let host_top = i64::from(host.vertical_pos)
        - i64::from(crate::renderer::px_to_hwpunit(
            input.fmt.spacing_before,
            dpi,
        ));
    let next_fits_above_table = i64::from(line.vertical_pos) + i64::from(line.line_height)
        <= host_top + i64::from(signed_hwpunit(input.table.common.vertical_offset));
    if next_fits_above_table {
        return false;
    }
    real_line(host)
        && real_line(line)
        && next.controls.is_empty()
        && !next.stored_text_partition_is_dirty()
        && !next.cell_format_vpos_dirty
        && next.column_type == crate::model::paragraph::ColumnBreakType::None
        && input.fmt.line_count() == 1
        && (host_origin - st.current_height - input.fmt.spacing_before).abs() <= dpi / 7200.0
        && (input.fmt.line_advances_sum(0..1)
            - hwpunit_to_px(host.line_height.saturating_add(host.line_spacing), dpi))
        .abs()
            <= dpi / 7200.0
        && next_end <= st.base_available_height()
        && i64::from(line.vertical_pos)
            == i64::from(host.vertical_pos)
                + i64::from(host.line_height)
                + i64::from(host.line_spacing)
                + i64::from(gap)
}
