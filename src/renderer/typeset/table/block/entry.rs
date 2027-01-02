//! 기존 호출 순서와 조기 반환을 보존하는 통째 표 배치 시도.

use crate::renderer::typeset::{
    controls, hwpunit_to_px, is_page_bottom_fixed_float, is_para_topbottom_float,
    is_synthetic_line_seg, line_seg_visible_bounds_px,
    native_hwp5_saved_rowbreak_tail_frame_matches, para_has_non_whitespace_text,
    para_has_visible_text, raw_table_ctrl_height_px, rowbreak_table_has_internal_saved_vpos_reset,
    saved_bounds_overlap_current_flow, signed_hwpunit, single_line_visible_bounds_px, table,
    Control, PageItem, TypesetEngine, TypesetState, SINGLE_ROW_DECLARED_TRUST_MAX_RATIO,
};

use super::{BlockTableInput, HostPlacementConstraint, SplitTableEntry};

impl TypesetEngine {
    /// 저장 줄만 앞 쪽에 남기고 새 쪽 위에서 함께 쌓이는 자리차지 표 묶음의 첫 문단.
    /// 저장 조판을 그대로 쓰는 한 단 흐름에서만 원본 사다리를 근거로 삼는다.
    pub(in crate::renderer::typeset) fn stored_relocated_stack_start(
        &self,
        st: &TypesetState,
        paragraphs: &[crate::model::paragraph::Paragraph],
        para_idx: usize,
        table: &crate::model::table::Table,
    ) -> Option<usize> {
        (st.col_count == 1
            && !st.profile.session_edited()
            && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            && !self.render_normalization.table_text_reflowed(table))
        .then(|| {
            crate::renderer::float_placement::stored_empty_host_frame::stored_relocated_table_stack(
                paragraphs, para_idx,
            )
        })
        .flatten()
        .map(|(start, _)| start)
    }

    /// 앞 문단 어울림 개체(`side_wrap_exclusions`)와 겹치는 문단 기준 자리차지 표의 배치.
    ///
    /// 표 바깥 상자의 위끝을 겹치는 어울림 상자 아래끝으로 내리고, host 글줄이 모두 그 위에
    /// 들면 글줄은 문단 원점에 둔다(`Exclusion` 흐름 — 표 띠는 뒤 줄의 배제 영역이 된다).
    /// 글줄이 내려간 표 위에 들지 못하면 기존 경로에 맡긴다.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn square_side_pushed_placement(
        &self,
        st: &TypesetState,
        para: &crate::model::paragraph::Paragraph,
        para_idx: usize,
        table: &crate::model::table::Table,
        fmt: &crate::renderer::typeset::paragraph::metrics::FormattedParagraph,
        para_start_height: f64,
        table_height: f64,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        use crate::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertRelTo};
        if table.common.treat_as_char
            || !matches!(table.common.text_wrap, TextWrap::TopAndBottom)
            || !matches!(table.common.vert_rel_to, VertRelTo::Para)
            || (st.side_wrap_exclusions.is_empty() && st.unstored_square_boxes.is_empty())
            || !crate::renderer::para_has_no_stored_line_segs(para)
        {
            return None;
        }
        let dpi = self.dpi;
        let column = st.inline_flow_column();
        let text_origin = para_start_height
            + if para_start_height > 0.0 {
                fmt.spacing_before
            } else {
                0.0
            };
        let offset = hwpunit_to_px(
            crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset),
            dpi,
        );
        let outer_top = hwpunit_to_px(i32::from(table.outer_margin_top), dpi);
        let outer_bottom = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
        let natural_outer_top = text_origin + offset;
        let natural_outer_bottom = natural_outer_top + outer_top + table_height + outer_bottom;
        // 가로 범위: 단·문단 기준 왼쪽 정렬만 오프셋으로 잡고, 그 밖은 단 전체로 본다.
        let width = hwpunit_to_px(table.common.width as i32, dpi)
            + hwpunit_to_px(i32::from(table.outer_margin_left), dpi)
            + hwpunit_to_px(i32::from(table.outer_margin_right), dpi);
        let (x0, x1) = if matches!(
            table.common.horz_rel_to,
            HorzRelTo::Column | HorzRelTo::Para
        ) && matches!(table.common.horz_align, HorzAlign::Left)
        {
            let left = column.x
                + hwpunit_to_px(
                    crate::renderer::float_placement::signed_hwpunit(
                        table.common.horizontal_offset,
                    ),
                    dpi,
                );
            (left, left + width)
        } else {
            (column.x, column.x + column.width)
        };
        let mut pushed_outer_top = natural_outer_top;
        for (&(owner, _), exclusion) in st.side_wrap_exclusions.iter() {
            if owner >= para_idx {
                continue;
            }
            let ex_x0 = hwpunit_to_px(exclusion.horizontal.start, dpi);
            let ex_x1 = hwpunit_to_px(exclusion.horizontal.end, dpi);
            let ex_top = hwpunit_to_px(exclusion.vertical.start, dpi) - column.y;
            let ex_bottom = hwpunit_to_px(exclusion.vertical.end, dpi) - column.y;
            let overlaps_x = ex_x0 < x1 - 0.5 && x0 < ex_x1 - 0.5;
            let overlaps_y =
                ex_top < natural_outer_bottom - 0.5 && pushed_outer_top < ex_bottom - 0.5;
            if overlaps_x && overlaps_y {
                pushed_outer_top = pushed_outer_top.max(ex_bottom);
            }
        }
        for &(page, col, owner, bx0, bx1, btop, bbottom) in st.unstored_square_boxes.iter() {
            if page != st.pages.len() || col != st.current_column || owner >= para_idx {
                continue;
            }
            let overlaps_x = bx0 < x1 - 0.5 && x0 < bx1 - 0.5;
            let overlaps_y = btop < natural_outer_bottom - 0.5 && pushed_outer_top < bbottom - 0.5;
            if overlaps_x && overlaps_y {
                pushed_outer_top = pushed_outer_top.max(bbottom);
            }
        }
        if pushed_outer_top <= natural_outer_top + 0.5 {
            return None;
        }
        let lines = fmt.computed_host_lines.as_ref();
        let host_end = lines
            .and_then(|lines| {
                lines
                    .iter()
                    .map(|line| line.top + line.height)
                    .reduce(f64::max)
            })
            .unwrap_or_else(|| fmt.line_heights.first().copied().unwrap_or(0.0));
        if text_origin + host_end > pushed_outer_top + 0.5 {
            return None;
        }
        let table_top = pushed_outer_top + outer_top;
        Some(crate::renderer::float_placement::ParagraphFloatPlacement {
            flow: crate::renderer::float_placement::ParagraphFloatFlow::Exclusion,
            anchor_y: text_origin,
            stored_host_origin: Some(text_origin),
            stored_successor_line_origin: None,
            table_left: None,
            table_top,
            occupied_bottom: table_top + table_height + outer_bottom,
        })
    }

    pub(super) fn prepare_block_table_entry<'a>(
        &self,
        st: &mut TypesetState,
        mut input: BlockTableInput<'a>,
    ) -> Option<SplitTableEntry<'a>> {
        // 앞 문단 표의 이어지는 조각 바로 뒤 문단 기준 표 host 는 문단 위 간격이 조각 띠와
        // 겹친다. 배치(`HeightCursor::vpos_adjust`)와 같은 등식으로 문단 상단을 올린다.
        if !st.profile.session_edited()
            && matches!(st.current_items.last(), Some(PageItem::PartialTable {
                para_index, is_continuation: true, ..
            }) if input.para_idx.checked_sub(1) == Some(*para_index))
        {
            if let Some(lift) =
                crate::renderer::float_placement::split_successor_float_host_origin_lift(
                    input.para,
                    st.current_height,
                    input.fmt.spacing_before,
                    self.dpi,
                )
            {
                st.align_flow_to(st.current_height - lift);
                input.para_start_height -= lift;
                input.budget_para_start_height -= lift;
            }
        }
        // 앞 빈 앵커 표의 확정 상자가 이 문단의 줄에서 닫혔으면 흐름은 문단 윗변보다 앞 간격만큼
        // 아래에 있다. 확정 상자가 없을 때의 `HostSpacing::after` 와 같은 원점으로 맞춘다.
        if !st.profile.session_edited() && input.ft.host_spacing.stacked_picture_frame.is_none() {
            let lift = input.para_idx.checked_sub(1).and_then(|owner| {
                let previous = input.paragraphs_all.get(owner)?;
                // 글 있는 host 는 표 항목 뒤에 자기 글줄 항목을 둔다.
                let host_line_after = matches!(st.current_items.last(),
                    Some(PageItem::PartialParagraph { para_index, .. }
                        | PageItem::FullParagraph { para_index }) if *para_index == owner);
                let Some(PageItem::Table {
                    para_index,
                    control_index,
                }) = st
                    .current_items
                    .iter()
                    .rev()
                    .nth(usize::from(host_line_after))
                else {
                    return None;
                };
                let Some(Control::Table(table)) = previous.controls.get(*control_index) else {
                    return None;
                };
                let line = st
                    .paragraph_float_placements
                    .get(&(owner, *control_index))?
                    .stored_successor_line_origin?;
                if *para_index != owner || (line - st.current_height).abs() > self.dpi / 7200.0 {
                    return None;
                }
                if host_line_after {
                    let spacing = input.fmt.spacing_before.max(0.0);
                    if !crate::renderer::float_placement::is_para_topbottom_float(
                        &input.table.common,
                    ) || hwpunit_to_px(
                        signed_hwpunit(input.table.common.vertical_offset),
                        self.dpi,
                    ) < spacing
                    {
                        return None;
                    }
                    // 상자 끝은 이 문단의 줄이고, 표의 세로 오프셋은 줄보다 앞 간격만큼 위인 문단
                    // 윗변에서 잰다(문서 #583 166쪽 문단 78: 줄 52420 − 앞 간격 350 + 오프셋 1874).
                    // 앞 문단의 글줄과 표 사이 틈에서 잰 시작점은 쓰지 않는다.
                    input.para_start_height = line;
                    input.budget_para_start_height = line;
                    return Some(spacing);
                }
                crate::renderer::stored_float_anchor::closed_stack_successor_lift_px(
                    previous,
                    input.para,
                    table,
                    input.styles,
                    self.dpi,
                )
            });
            if let Some(lift) = lift {
                st.align_flow_to(st.current_height - lift);
                input.para_start_height -= lift;
                input.budget_para_start_height -= lift;
            }
        }
        // 저장할 때는 쪽 끝에서 나뉜 표도, 앞 내용이 앞쪽으로 당겨져 이제 통째로 들어가면 나누지
        // 않는다. 그때 표에 밀린 빈 기준 줄이 본문을 넘으면 기준 줄이 다음 쪽으로 가고 표도 따라간다.
        // 한/글 2020 Print(문서 #652 31쪽): 쪽 첫 제목이 앞쪽으로 가 남은 390.7px 에 표 상자
        // 384.5px 는 들지만 그 아래 기준 줄 16px 는 들지 않아, 표가 32쪽 맨 위에서 시작한다.
        // 저장할 때 표와 기준 줄이 함께 새 쪽을 연 자리도 같다(문서 #731 44·45쪽).
        let stored_host_opened_page = input
            .para_idx
            .checked_sub(1)
            .and_then(|index| input.paragraphs_all.get(index))
            .is_some_and(|previous| {
                crate::renderer::stored_float_anchor::stored_host_line_closes_table_at_page_top(
                    previous,
                    input.para,
                    input.table,
                    crate::renderer::px_to_hwpunit(input.ft.effective_height, self.dpi),
                )
            });
        let pulled_up_table = input.table.common.flow_with_text
            && input.table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
            && rowbreak_table_has_internal_saved_vpos_reset(input.table);
        let pushed_host_line_opens_next_page = input.is_first_placed
            && input.is_last_placed
            && st.col_count == 1
            && !st.current_items.is_empty()
            && !st.profile.session_edited()
            && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && !para_has_non_whitespace_text(input.para)
            && input.para.controls.len() == 1
            && !input.para.stored_text_partition_is_dirty()
            && !input.para.cell_format_vpos_dirty
            && (stored_host_opened_page || input.table.caption.is_none())
            && input.ft.table_footnotes.is_empty()
            && crate::renderer::float_placement::is_para_topbottom_float(&input.table.common)
            && matches!(input.para.line_segs.as_slice(), [line] if !is_synthetic_line_seg(line) && {
                let px = |value: i32| hwpunit_to_px(value, self.dpi);
                let top = input.para_start_height
                    + input.fmt.spacing_before
                    + px(signed_hwpunit(input.table.common.vertical_offset).max(0))
                    + px(i32::from(input.table.outer_margin_top));
                let bottom = top
                    + input.ft.effective_height
                    + px(i32::from(input.table.outer_margin_bottom));
                // 저장할 때의 기준 자리보다 위에 있어야 저장된 나눔이 옛 기록이다.
                let pulled_up = input
                    .para_idx
                    .checked_sub(1)
                    .and_then(|index| input.paragraphs_all.get(index)?.line_segs.last())
                    .is_some_and(|previous| {
                        previous.vertical_pos > line.vertical_pos
                            && input.para_start_height + 1.0
                                < px(previous
                                    .vertical_pos
                                    .saturating_add(previous.line_height)
                                    .saturating_add(previous.line_spacing))
                    });
                (stored_host_opened_page || (pulled_up_table && pulled_up))
                    && bottom <= st.available_height()
                    && bottom + px(line.line_height) > st.available_height() + 0.5
            });
        if pushed_host_line_opens_next_page {
            st.advance_column_or_new_page();
            input.para_start_height = st.current_height;
            input.budget_para_start_height = st.current_height;
            if !stored_host_opened_page {
                st.set_flow_shifted_from_stored_pages(true);
            }
        }
        // 앵커 줄이 이 쪽에 들어가지 않으면 문단과 표는 함께 새 쪽에서 시작한다. 앞 쪽 끝
        // 원점으로 상자를 잡으면 통째 수용이 거부되고, 표만 새 쪽에 순차로 쌓여 표 위 틈에
        // 저장된 뒤 문단이 표 높이를 한 번 더 더한다(결재문서 36425171 4쪽 문단 16~18).
        let anchor_line_starts_next_page = input.is_first_placed
            && st.col_count == 1
            && !st.current_items.is_empty()
            && !st.profile.session_edited()
            && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && input.fmt.computed_host_lines.is_none()
            && !st.pre_emitted_host_paras.contains(&input.para_idx)
            && para_has_non_whitespace_text(input.para)
            && crate::renderer::float_placement::ParagraphFloatPlacement::stored_host_lines_are_valid(
                input.para,
                input.table,
                input.ctrl_idx,
            )
            // 저장 좌표가 앞 문단에서 되감긴 앵커 줄은 이미 새 쪽의 자리이고 그 안에 표
            // 점유가 들어 있다(#9698: 표가 쪽을 열고 앵커 줄은 표 아래).
            && input
                .para_idx
                .checked_sub(1)
                .and_then(|index| input.paragraphs_all.get(index)?.line_segs.last())
                .zip(input.para.line_segs.first())
                .is_some_and(|(previous, host)| previous.vertical_pos < host.vertical_pos)
            && input.fmt.line_heights.first().is_some_and(|height| {
                input.para_start_height + input.fmt.spacing_before + height
                    > st.available_height() + 0.5
            });
        // 저장 줄만 앞 쪽 사다리에 남기고 표들이 새 쪽 위에서 함께 쌓이는 묶음은 첫 표부터
        // 새 쪽에서 시작한다(문서 이슈 #890 111쪽).
        let relocated_stack_starts_next_page = input.ctrl_idx == 0
            && !st.current_items.is_empty()
            && self.stored_relocated_stack_start(
                st,
                input.paragraphs_all,
                input.para_idx,
                input.table,
            ) == Some(input.para_idx)
            && input.para_start_height + input.ft.host_spacing.before + input.ft.effective_height
                > st.available_height() + 0.5;
        if anchor_line_starts_next_page || relocated_stack_starts_next_page {
            st.advance_column_or_new_page();
            input.para_start_height = st.current_height;
            input.budget_para_start_height = st.current_height;
        }
        // A saved opening fragment can establish its column frame through
        // the independently known body boundary. The object-only anchor,
        // saved object height and closing outside margin must close that
        // boundary in original integer units; no missing origin defaults to
        // zero. The same accepted origin then feeds scan and table paint.
        if st.col_count == 1
            && st.vpos_page_base.is_none()
            && st.vpos_lazy_base.is_none()
            && !st.profile.session_edited()
            && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && input.ft.table_footnotes.is_empty()
            && input.table.caption.is_none()
            && input.table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
            && !input.table.common.treat_as_char
            && input.table.common.vert_rel_to == crate::model::shape::VertRelTo::Para
            && signed_hwpunit(input.table.common.vertical_offset) == 0
            && input.para.text.is_empty()
            && matches!(input.para.controls.as_slice(), [Control::Table(_)])
            && !input.para.stored_text_partition_is_dirty()
            && !input.para.cell_format_vpos_dirty
            && !self.render_normalization.table_text_reflowed(input.table)
            && input.table.cells.iter().all(|cell| {
                !cell.dirty_flag
                    && cell.paragraphs.iter().all(|paragraph| {
                        !paragraph.stored_text_partition_is_dirty()
                            && !paragraph.cell_format_vpos_dirty
                    })
            })
        {
            if let [line] = input.para.line_segs.as_slice() {
                let body_hu = crate::renderer::px_to_hwpunit(st.base_available_height(), self.dpi);
                let closing_hu = i64::from(line.vertical_pos)
                    + i64::from(input.table.common.height)
                    + i64::from(input.table.outer_margin_top)
                    + i64::from(input.table.outer_margin_bottom);
                let anchor = hwpunit_to_px(line.vertical_pos, self.dpi);
                let later_frame = input
                    .paragraphs_all
                    .get(input.para_idx + 1)
                    .and_then(|next| next.line_segs.first())
                    .is_some_and(|next| {
                        !is_synthetic_line_seg(next)
                            && next.vertical_pos > 0
                            && i64::from(next.vertical_pos) < closing_hu
                    });
                if line.vertical_pos > 0
                    && line.segment_width == 0
                    && !is_synthetic_line_seg(line)
                    && input
                        .para
                        .source_line_seg_vertical_pos
                        .as_ref()
                        .is_none_or(|source| source.as_slice() == [line.vertical_pos])
                    && input.table.common.height > 0
                    && input.ft.effective_height
                        > hwpunit_to_px(input.table.common.height as i32, self.dpi)
                    && (closing_hu - i64::from(body_hu)).abs() <= 2
                    && st.current_height <= anchor
                    && later_frame
                {
                    let delta = anchor - st.current_height;
                    st.record_vpos_column_anchor(0.0);
                    st.record_vpos_page_origin(Some(0));
                    st.record_vpos_origin_provenance(true);
                    st.align_flow_to(anchor);
                    input.para_start_height += delta;
                    input.budget_para_start_height += delta;
                }
            }
        }
        let BlockTableInput {
            para_idx,
            ctrl_idx,
            para,
            table,
            ft,
            fmt,
            mt,
            styles,
            para_start_height,
            budget_para_start_height,
            is_first_placed,
            is_last_placed,
            paragraphs_all,
            composed_all,
            ..
        } = input;
        // [#10691] 다른 표의 띠를 위에서 가로지르는 표는 띠 아래에서 시작한다. 이월과 예산이 같은
        // 자리를 쓴다.
        let below_crossed_band = st.crossed_table_band_bottom(
            para_idx,
            table,
            hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi).max(0.0),
            ft.effective_height,
            paragraphs_all,
        );
        if super::deferred_float::try_defer(st, input, below_crossed_band, self.dpi) {
            return None;
        }
        // 표의 글자가 이미 다시 조판됐으면 저장 줄과 상자의 등식이 성립하지 않는다.
        if !self.render_normalization.table_lines_reflowed(table)
            && (super::rewound_host::try_place(st, input, self.dpi)
                || super::rewound_host::try_stack_below_moved_table(st, input, self.dpi))
        {
            return None;
        }
        if is_first_placed
            && is_last_placed
            && !self.render_normalization.table_text_reflowed(table)
            && self.open_page_for_oversized_moved_float(
                st,
                para_idx,
                para,
                fmt,
                table,
                ft.effective_height,
                paragraphs_all,
                composed_all,
                styles,
            )
        {
            let top = st.current_height;
            self.typeset_block_table(
                st,
                para_idx,
                ctrl_idx,
                para,
                table,
                ft,
                fmt,
                mt,
                styles,
                top,
                top,
                is_first_placed,
                is_last_placed,
                paragraphs_all,
                composed_all,
                false,
            );
            return None;
        }
        // 원본 개체의 다음 쪽 상자와 본문 재시작은 같은 계획을 소비한다.
        // 현재 호스트를 flush하지 않아 앞쪽에 속한 뒤 글줄을 보존한다.
        if st.col_count == 1
            && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && !st.profile.session_edited()
            && ft.table_footnotes.is_empty()
            && !self.render_normalization.table_text_reflowed(table)
            && !(para_has_visible_text(para) && rowbreak_table_has_internal_saved_vpos_reset(table))
        {
            if let Some((placement, following_body, host_precedes_inline)) =
                crate::renderer::float_placement::stored_table_next_page_placement(
                    para,
                    &paragraphs_all[para_idx + 1..],
                    table,
                    styles,
                    ft.effective_height,
                    st.vpos_page_base.unwrap_or(0),
                    para_start_height,
                    st.available_height(),
                    self.dpi,
                )
                // 재시작 문단은 표와 같은 다음 쪽에서 시작한다(저장 사다리의 쪽 되감김).
                .map(|(placement, reset)| {
                    (
                        placement,
                        reset.map(|index| (index, Some(st.pages.len() + 1))),
                        false,
                    )
                })
                .or_else(|| {
                    crate::renderer::float_placement::stored_whole_header_next_page_placement(
                        para,
                        &paragraphs_all[para_idx + 1..],
                        table,
                        ft.effective_height,
                        st.vpos_page_base.unwrap_or(0),
                        para_start_height,
                        st.available_height(),
                        self.dpi,
                    )
                    .map(|(placement, following)| {
                        (placement, following.map(|index| (index, None)), true)
                    })
                })
            {
                // 저장 사다리가 뒤 inline 표의 시작을 호스트 줄 다음으로 인증하면,
                // 빈 호스트도 현재 쪽의 점유다. 문자가 없다고 줄 높이까지 이월하지 않는다.
                // 가시 호스트도 현재 쪽에서 한 번 소비하고 표만 다음 쪽으로 넘긴다.
                // 기존 소비 표시를 사용해 출력 단계의 호스트 중복을 막는다.
                if (!para_has_visible_text(para) && !host_precedes_inline)
                    || self.pre_emit_deferred_host_lines(
                        st,
                        para_idx,
                        para,
                        composed_all,
                        styles,
                        false,
                    )
                {
                    st.defer_stored_frame(crate::renderer::typeset::DeferredStoredFrameControl {
                        target_page: following_body.and_then(|(_, page)| page),
                        kind: crate::renderer::typeset::DeferredStoredFrameKind::Table,
                        para_index: para_idx,
                        control_index: ctrl_idx,
                        placement,
                        following_body_para_index: following_body
                            .map(|(index, _)| para_idx + 1 + index),
                    });
                    return None;
                }
            }
        }
        // 떠 있는 표의 호스트가 검증된 이월 상자 뒤에서 재개하면, 표의
        // 통째 fit으로 앞쪽 글줄까지 이월하지 않는다. 일반 글줄 분할과
        // 실제 표 출력이 같은 저장 원점을 소비하고 어울림 띠만 예약한다.
        if para.controls.len() == 1
            && !table.common.treat_as_char
            && table.common.allow_overlap
            && matches!(
                table.common.text_wrap,
                crate::model::shape::TextWrap::Square
            )
            && matches!(
                table.common.vert_rel_to,
                crate::model::shape::VertRelTo::Para
            )
            && matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
            && table.caption.is_none()
            && ft.table_footnotes.is_empty()
            && !self.render_normalization.table_text_reflowed(table)
        {
            let boundary = crate::renderer::typeset::paragraph::prepare_forced_page_boundary(
                st,
                para_idx,
                para,
                fmt,
                paragraphs_all,
                st.available_height(),
                &crate::renderer::typeset::notes::footnotes::measure::BodyFootnoteMeasure {
                    engine: self,
                    styles,
                },
            );
            if let Some(break_line) = boundary.forced_page_break_line.filter(|&line| {
                para.line_segs[line].vertical_pos > 0
                    && crate::renderer::typeset::stored_body_reset_fragment_matches_current_flow(
                        st,
                        para,
                        0,
                        line,
                        boundary.current_page_vpos_base.unwrap_or(0),
                        fmt.spacing_before,
                        self.dpi,
                    )
            }) {
                let origin = hwpunit_to_px(para.line_segs[break_line].vertical_pos, self.dpi);
                self.typeset_paragraph(st, para_idx, para, fmt, paragraphs_all, styles, false);
                let top = origin
                    + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi)
                    + hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
                let bottom = top
                    + ft.effective_height
                    + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
                st.record_paragraph_float_placement(
                    (para_idx, ctrl_idx),
                    crate::renderer::float_placement::ParagraphFloatPlacement {
                        flow: crate::renderer::float_placement::ParagraphFloatFlow::Exclusion,
                        anchor_y: origin,
                        stored_host_origin: None,
                        stored_successor_line_origin: None,
                        table_left: None,
                        table_top: top,
                        occupied_bottom: bottom,
                    },
                );
                st.append_item(PageItem::Table {
                    para_index: para_idx,
                    control_index: ctrl_idx,
                });
                return None;
            }
        }
        // 마지막 줄에 앵커된 어울림 표가 다음 문단을 바깥 상자 아래로 민 저장 사다리: 글줄은
        // 일반 문단으로 나뉘고(각주·쪽 경계 포함) 표는 앵커 줄 자리 + 세로 오프셋에 놓인다.
        if st.col_count == 1
            && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && !st.profile.session_edited()
            && is_first_placed
            && is_last_placed
            && ft.table_footnotes.is_empty()
            && !self.render_normalization.table_text_reflowed(table)
        {
            if let Some(anchor_line) =
                crate::renderer::stored_float_anchor::stored_square_band_after_last_anchor_line(
                    para,
                    paragraphs_all.get(para_idx + 1),
                    table,
                    ctrl_idx,
                )
                .filter(|&line| line + 1 == fmt.line_count())
            {
                self.typeset_paragraph(st, para_idx, para, fmt, paragraphs_all, styles, false);
                let anchor_top =
                    st.current_height - fmt.spacing_after - fmt.line_advance(anchor_line);
                let outer_top = anchor_top
                    + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi);
                let top = outer_top + hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
                let bottom = top
                    + ft.effective_height
                    + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
                st.record_paragraph_float_placement(
                    (para_idx, ctrl_idx),
                    crate::renderer::float_placement::ParagraphFloatPlacement {
                        flow: crate::renderer::float_placement::ParagraphFloatFlow::Exclusion,
                        anchor_y: anchor_top,
                        stored_host_origin: None,
                        stored_successor_line_origin: None,
                        table_left: None,
                        table_top: top,
                        occupied_bottom: bottom,
                    },
                );
                st.append_item(PageItem::Table {
                    para_index: para_idx,
                    control_index: ctrl_idx,
                });
                if bottom > st.current_height {
                    st.advance_flow_by(bottom - st.current_height);
                }
                return None;
            }
        }
        // [#6764] 다른 문단이 남긴 자리차지 밴드를 표 높이로 먼저 짚는다 — 예산은
        // 밴드 아래에서 시작한다. HWPX 는 문단 프로브가 이미 같은 일을 하므로 제외. 다만 그 프로브는
        // 표 문단을 높이 0 으로 짚어, 위에서 가로지르는 표의 밴드를 놓친다(#10691).
        let flow_before_float_band = st.current_height;
        if !st.profile.hwpx_stored_layout() {
            st.apply_float_band_before_block_table(para_idx, ft.effective_height);
        } else if let Some(band_bottom) = below_crossed_band {
            st.align_flow_to(band_bottom);
        }
        let float_band_clearance = st.current_height - flow_before_float_band;
        // 표 내 각주를 고려한 가용 높이 계산 (Paginator engine.rs:583-586 동일)
        let mut total_footnote =
            st.projected_footnote_height(ft.table_footnote_height, ft.table_footnote_count);
        // 나누지 않는 자리차지 표가 빈 쪽에는 들어가지만 자기 각주까지는 어느 쪽에도 함께 들어가지
        // 못하면, 한/글은 표를 통째로 두고 각주 본문을 다음 쪽으로 넘긴다(문서 #626 1~2쪽).
        // 각주를 예산에서 빼면 나누지 않는 표가 나뉜다.
        if Self::unsplit_float_sends_notes_forward(
            st,
            table,
            ft.effective_height + ft.host_spacing.before,
            total_footnote,
        ) {
            total_footnote = st.projected_footnote_height(0.0, 0);
        }
        // [#1921 d=+1] 다음 문단의 stored LINE_SEG 가 새 쪽 시작(vpos≤500)을 명시하는
        // tail-before-vpos-reset 표를 구분한다.
        let table_anchor_vpos = para
            .line_segs
            .iter()
            .find(|ls| !is_synthetic_line_seg(ls))
            .map(|ls| ls.vertical_pos)
            .unwrap_or(0);
        let next_starts_new_page = table_anchor_vpos > 0
            && paragraphs_all
                .get(para_idx + 1)
                .and_then(|p| p.line_segs.iter().find(|ls| !is_synthetic_line_seg(ls)))
                .is_some_and(|ls| ls.vertical_pos <= 500 && ls.vertical_pos < table_anchor_vpos);
        // 저장된 다음 문단의 첫 vpos가 표 anchor보다 위로 되감기면, 이 RowBreak
        // 표의 다음 조각은 새 physical page에서 시작한다. p90 표 27처럼 한글이
        // 기존 각주 구분선 바로 위까지 마지막 온전한 행을 두는 계약을 좁혀
        // 식별하는 신호다. `<=500`인 새 쪽 상단 형상보다 넓지만, 아래의 native
        // HWP5·비-TAC·ordinary-row·기존 각주 조건과 함께만 사용한다.
        let next_rewinds_after_table = table_anchor_vpos > 0
            && paragraphs_all
                .get(para_idx + 1)
                .and_then(|p| p.line_segs.iter().find(|ls| !is_synthetic_line_seg(ls)))
                .is_some_and(|ls| ls.vertical_pos < table_anchor_vpos);
        // [#3738 Stage 15] HWP5 RowBreak 표의 cell 내부 vpos reset은 같은 row의
        // 앞부분을 현재 쪽, reset 뒤 tail을 다음 쪽에 둔 저장 경계다. 이 구조에서
        // footnote safety margin까지 유지하면 p76 표 24의 앞 3줄이 1줄로 줄어들고
        // p77에는 row 전체가 재배치되어 그림 51이 별도 page로 밀린다. native HWP5의
        // 비-TAC TopAndBottom RowBreak 표, 기존 각주, 표 자체 각주 없음, 실제 cell
        // reset이라는 네 축이 모두 있을 때만 실제 FootnoteArea 직전까지의 공간을 쓴다.
        // 원본 HWPX도 한 셀 문단 안에 같은 물리 재시작을 저장할 수 있다.
        // 문단 내부의0 원점만으로는 이를 입증할 수 없다.
        // 편집·재조판·여러 행에 걸친 셀 경로에는 이 저장 계약을 적용하지 않는다.
        let hwpx_stored_cell_page_reset =
            st.profile.hwpx_stored_layout()
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
                && table.cells.iter().all(|cell| cell.row_span == 1)
                && table.cells.iter().any(|cell| {
                    cell.paragraphs.iter().any(|paragraph| {
                        paragraph.line_segs.first().is_some_and(|line| {
                            line.vertical_pos == 0 && !is_synthetic_line_seg(line)
                        }) && paragraph.line_segs.windows(2).any(|lines| {
                            !is_synthetic_line_seg(&lines[0])
                                && !is_synthetic_line_seg(&lines[1])
                                && lines[0].vertical_pos > 0
                                && lines[1].vertical_pos == 0
                        })
                    })
                });
        let internal_reset_tail_uses_actual_footnote_boundary =
            (st.profile.hwp5_stored_pagination_layout() || hwpx_stored_cell_page_reset)
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && ft.table_footnotes.is_empty()
                && st.current_footnote_height > 0.0
                && (rowbreak_table_has_internal_saved_vpos_reset(table)
                    || (!st.profile.session_edited()
                        && !self.render_normalization.table_text_reflowed(table)
                        && paragraphs_all.get(para_idx + 1).is_some_and(|next| {
                            crate::renderer::float_placement::stored_single_cell_closing_frame_height(
                                para, next, table, self.dpi,
                            )
                            .is_some()
                                && crate::renderer::float_placement::stored_two_frame_successor_origin_hu(
                                    table, next,
                                )
                                .is_some()
                        })));
        let host_spacing_total = ft.host_spacing.before + ft.host_spacing.after_for_fit;
        let mut table_total = ft.effective_height + host_spacing_total;
        let native_single_rowbreak_full_table_fits_actual_footnote_boundary =
            st.profile.hwp5_stored_pagination_layout()
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && !para_has_visible_text(para)
                && table.row_count == 1
                && table.col_count == 1
                && table.cells.len() == 1
                && ft.table_footnotes.is_empty()
                && st.current_footnote_height > 0.0
                && st.current_height + table_total
                    <= (st.base_available_height() - total_footnote - st.current_zone_y_offset)
                        .max(0.0)
                        + 0.5;
        // [#3738 Stage 31] 표 27처럼 일반 행으로만 이루어진 native HWP5
        // TopAndBottom RowBreak 표는 저장된 후속 본문이 anchor보다 위로 되감길 때,
        // 마지막 온전한 행을 기존 FootnoteArea 바로 위까지 둔다. 일반 40px safety
        // margin은 p90의 30.7px relationship row를 p91로 과도하게 밀었다. 표 셀
        // 각주/rowspan/중간 reset 표는 각자 별도 계약을 가지므로 제외하고, 낮은
        // 본문 위치에서 실제 다음-쪽 되감김이 확인된 ordinary-row 형상만 첫 조각
        // scan에 실제 footnote boundary를 준다. scan은 그 경계를 넘어 행을 자르지
        // 않으므로 각주와의 물리 overlap을 허용하지 않는다.
        // 원본 HWPX도 후속 문단의 저장 되감김으로 같은 물리 분할 경계를 입증한다.
        // 편집·재조판·합성 줄은 이 저장 계약의 근거가 아니므로 기존 예산을 유지한다.
        let original_hwpx_ordinary_rowbreak = st.profile.hwpx_stored_layout()
            && !st.profile.session_edited()
            && st.col_count == 1
            && !self.render_normalization.table_text_reflowed(table)
            && !para.stored_text_partition_is_dirty()
            && !para.line_segs.is_empty()
            && para
                .line_segs
                .iter()
                .all(|line| !is_synthetic_line_seg(line));
        let stored_ordinary_rowbreak_rewind_uses_actual_footnote_boundary =
            (st.profile.hwp5_stored_pagination_layout() || original_hwpx_ordinary_rowbreak)
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && table.row_count > 1
                && ft.table_footnotes.is_empty()
                && st.current_footnote_height > 0.0
                && st.current_height >= st.base_available_height() * 0.5
                && table.cells.iter().all(|cell| cell.row_span == 1)
                && next_rewinds_after_table;
        // 기존 각주 영역에는 분리선·각주 간격·내용이 이미 예약돼 있다.
        // 표가 새 각주를 추가하지 않으면 같은 물리 경계를 통째 fit과 행 스캔이
        // 소비한다. 고정 안전 여유를 다시 빼서 마지막 행을 이월하지 않는다.
        let uses_reserved_footnote_boundary =
            ft.table_footnote_count == 0 && st.current_footnote_height > 0.0;
        let mut available =
            (st.base_available_height() - total_footnote - st.current_zone_y_offset).max(0.0);

        let declared_object_total = raw_table_ctrl_height_px(table, self.dpi)
            .unwrap_or_else(|| hwpunit_to_px(table.common.height as i32, self.dpi).max(0.0))
            + host_spacing_total;
        let declared_empty_para_float_total = if !st.profile.hwpx_stored_layout()
            && !table.common.treat_as_char
            && is_para_topbottom_float(&table.common)
            && !para_has_visible_text(para)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            ) {
            let declared_height = hwpunit_to_px(table.common.height as i32, self.dpi).max(0.0);
            (declared_height > 0.0).then_some(declared_height + host_spacing_total)
        } else {
            None
        };
        // 앞 표의 끝 조각이 저장 때보다 길어져 앵커가 내려온 쪽에서는 저장 위치가 통째 이월이나
        // 독립 프레임의 근거가 아니다. 한/글은 남은 자리에서 행 나눔 표를 나눈다
        // (문서 이슈 #711 108쪽).
        let anchor_moved_below_stored_line =
            matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            ) && crate::renderer::typeset::controls::empty_float::page_left_stored_ladder(
                &st.current_items,
                paragraphs_all,
            ) && crate::renderer::float_placement::stored_anchor_displacement(
                para_idx
                    .checked_sub(1)
                    .and_then(|index| paragraphs_all.get(index)),
                para,
                st.current_height,
                st.vpos_page_base.unwrap_or(0),
                self.dpi,
            )
            .is_some();
        let mut reserve_declared_table_total = false;
        let mut native_hwp5_internal_reset_rewind_needs_anchor_resync = false;
        let mut native_hwp5_multirow_internal_reset_needs_anchor_resync = false;

        // [Task #1046 Stage 1] 표 측정 드리프트 진단: 페이지네이터 effective_height vs
        // MeasuredTable 행높이 합(+cell_spacing). RHWP_TABLE_DRIFT=1 시 출력.
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            let (mt_sum, mt_rows, mt_cs) = match mt {
                Some(m) => {
                    let cs_total = m.cell_spacing * (m.row_heights.len() as f64 + 1.0);
                    (
                        m.row_heights.iter().sum::<f64>() + cs_total,
                        m.row_heights.len(),
                        m.cell_spacing,
                    )
                }
                None => (f64::NAN, 0, 0.0),
            };
            eprintln!(
                "TABLE_DRIFT: pi={} sec={} eff_h={:.1} host_sp={:.1} table_total={:.1} mt_sum={:.1} mt_rows={} cs={:.1} cur_h={:.1} tac={} rows={} avail={:.1} base={:.1} fn={:.1} zone={:.1} declared={:.1} pb={:?} mt_row_heights={:?}",
                para_idx, st.section_index, ft.effective_height, host_spacing_total, table_total,
                mt_sum, mt_rows, mt_cs, st.current_height, table.common.treat_as_char, table.row_count,
                available, st.base_available_height(), total_footnote, st.current_zone_y_offset,
                declared_object_total, table.layout_page_break(),
                mt.map(|m| m.row_heights.clone()).unwrap_or_default(),
            );
        }
        // [Task #1027 Stage E1] treat_as_char 인라인 표 advance 정합.
        // 렌더러는 글자처럼취급 표를 호스트 문단의 한 LINE_SEG(line_height+line_spacing)로
        // advance 하나(=fmt.total_height), 페이지네이터는 측정된 표 effective_height 만
        // 더해 ~수십px 과소측정 → 표 이후 콘텐츠가 렌더러보다 위에 fit 판정되어 overflow
        // (Stage D 조사: p71 pi=349 +16.9px). 호스트가 표 한 줄로 구성된 경우(line==1)
        // 렌더러 advance(fmt.total_height)로 정합한다.
        if table.common.treat_as_char
            && fmt.line_heights.len() == 1
            && fmt.total_height > table_total
        {
            table_total = fmt.total_height;
        }

        // Task #321 v5: Paper-anchored TopAndBottom block 표는 절대 좌표로 그려지므로
        // cur_h advance 에 표 effective_height 를 그대로 더하면 본문 LINE_SEG vpos 와
        // mismatch (= 21_언어 page 1 col 0 의 +76 px drift). 본문 좌표계와 동기화 하기
        // 위해 host paragraph 의 first_vpos 만큼 cur_h 를 미리 jump 하고 표 advance 를
        // 본문 라인 만큼으로 축소.
        use crate::model::shape::{TextWrap, VertRelTo};
        // [#1994] Paper(용지)-앵커 부동 표는 절대 좌표로 그려지므로 flow 를 소비하지 않고 절대
        // 배치해야 한다. 기존에는 자리차지(TopAndBottom)만 이 경로를 탔으나, 글뒤로/글앞으로
        // (BehindText/InFrontOfText) Paper-앵커 표도 동일하게 절대 배치 대상이다. 특히
        // RowBreak 속성이 붙은 글뒤로 Paper-앵커 표(20200830 교회주보 pi=34 예배 스케줄,
        // vert=용지 134mm)가 이 경로를 놓치면 아래 RowBreak 분할로 빠져 흐름 상단에 컬럼분할
        // 배치되어 앞선 글뒤로 표(pi=33 교역자 명단)와 겹친다(#1994).
        let is_paper_floating_block = !table.common.treat_as_char
            && matches!(
                table.common.text_wrap,
                TextWrap::TopAndBottom | TextWrap::BehindText | TextWrap::InFrontOfText
            )
            && matches!(table.common.vert_rel_to, VertRelTo::Paper);
        // 글뒤로/글앞으로는 본문 위/아래에 겹쳐 그려지며 본문 텍스트를 밀어내지 않는다
        // (자리차지와 달리 current_height sync 로 후속 흐름을 끌어내리면 안 됨).
        let is_paper_behind_infront = !table.common.treat_as_char
            && matches!(
                table.common.text_wrap,
                TextWrap::BehindText | TextWrap::InFrontOfText
            )
            && matches!(table.common.vert_rel_to, VertRelTo::Paper);
        if is_paper_floating_block && st.current_column == 0 {
            if let Some(first_seg) = para.line_segs.first() {
                let target_y =
                    crate::renderer::hwpunit_to_px(first_seg.vertical_pos as i32, self.dpi);
                // 종이 기준 표는 본문 위에 그려져도 호스트가 저장 글줄 상자를 소유할 수 있다.
                // 다음 저장 글줄이 그 상자 바로 뒤에서 시작하면
                // 호스트 줄높이를 흐름에 보존한다.
                // 표의 배치 하단만으로 끝내면 너무 일찍 종료된다.
                let saved_host_line_end = (st.profile.hwpx_stored_layout()
                    && !is_paper_behind_infront
                    && is_first_placed
                    && !para_has_visible_text(para))
                .then(|| {
                    crate::renderer::float_placement::stored_host_line_end_hu(
                        para,
                        paragraphs_all.get(para_idx + 1),
                    )
                })
                .flatten()
                .map(|end| hwpunit_to_px(end, self.dpi));
                // 호스트 본문 lines + 표는 절대 좌표 → cur_h 는 first_vpos + host lines 만 진행.
                let pre_lines_h = fmt.line_advances_sum(0..fmt.line_heights.len());
                let can_sync = target_y > st.current_height && target_y + pre_lines_h <= available;
                // [Task #1858] Paper 앵커 자리차지 표는 절대좌표(table_layout vert=Paper)로
                // 그려지며 flow 를 소비하지 않는다. 첫 박스는 host vpos 로 current_height 를
                // sync 해 본문 텍스트를 정렬하지만, 같은 host 문단에 co-anchored 된 후속 Paper
                // 박스는 target_y(=동일 host vpos)가 이미 sync 된 current_height 이하라 기존
                // 가드(target_y > current_height)를 통과하지 못하고 flow 경로로 빠져 각 박스가
                // 높이를 소비 → 페이지가 폭발했다(3143097: 용지앵커 서식상자 22개가 모두 1쪽
                // 용지좌표에 있는데 한컴 1쪽 대비 rhwp 3~4쪽). 후속 co-anchored Paper 박스도
                // 절대배치(0 flow)한다. 단독 Paper 박스(선행 없음·sync 불가)는 기존대로 flow.
                let has_preceding_paper_float = para.controls.iter().take(ctrl_idx).any(|c| {
                    matches!(c, Control::Table(t)
                        if !t.common.treat_as_char
                            && matches!(t.common.text_wrap,
                                TextWrap::TopAndBottom
                                    | TextWrap::BehindText
                                    | TextWrap::InFrontOfText)
                            && matches!(t.common.vert_rel_to, VertRelTo::Paper))
                });
                // 글뒤로/글앞으로는 sync 없이도 절대배치(0 flow)한다 — RowBreak 분할·flow 배치를
                // 막아 절대 좌표(vert=용지)에 통째로 그려지게 한다.
                if can_sync || has_preceding_paper_float || is_paper_behind_infront {
                    if can_sync && !is_paper_behind_infront {
                        st.align_flow_to(target_y);
                    }
                    // table_total = 0: 표 자체는 cur_h advance 에 영향 없음 (Paper-absolute).
                    // 호스트 본문 lines 만 place_table_with_text 가 pre_height 로 추가(첫 박스만).
                    self.place_table_with_text(
                        st,
                        para_idx,
                        ctrl_idx,
                        para,
                        table,
                        fmt,
                        para_start_height,
                        0.0,
                        is_first_placed,
                        is_last_placed,
                        ft.strict_following_plain_text_fit,
                        styles,
                    );
                    if let Some(end) = saved_host_line_end {
                        st.align_flow_to(end);
                    }
                    return None;
                }
            }
        }

        // fits: 전체가 현재 페이지에 들어가는가?
        let is_rowbreak_para_topbottom_block = !table.common.treat_as_char
            && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
            && matches!(table.common.vert_rel_to, VertRelTo::Para)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && table.cells.iter().any(|cell| {
                cell.paragraphs.iter().any(|p| {
                    !p.text.trim().is_empty()
                        && p.controls
                            .iter()
                            .any(|c| matches!(c, crate::model::control::Control::Table(_)))
                })
            });
        if is_rowbreak_para_topbottom_block {
            if let Some(first_seg) = para.line_segs.first() {
                // 저장 줄 위치는 문단 앞 간격을 이미 지났다. 세로 오프셋은 문단 위끝에서 재므로
                // 오프셋이 있는 표는 그 간격을 뺀 자리로 맞춘다(문서 이슈 #837 60쪽).
                let spacing_before = if signed_hwpunit(table.common.vertical_offset) > 0 {
                    fmt.spacing_before
                } else {
                    0.0
                };
                // 쪽 첫머리가 저장 쪽 중간의 이어진 글줄이면 저장 자리는 그 줄에서 잰다. 앞쪽에
                // 글줄이 더 들어간 만큼 이 쪽의 저장 사다리가 위로 당겨진다(문서 #851 23쪽).
                let page_origin = crate::renderer::pagination::continued_opening_line_origin_hu(
                    &st.current_items,
                    paragraphs_all,
                );
                let target_y = crate::renderer::hwpunit_to_px(
                    first_seg.vertical_pos.saturating_sub(page_origin),
                    self.dpi,
                ) - spacing_before;
                let previous_item_is_continued_paragraph = matches!(
                    st.current_items.last(),
                    Some(PageItem::PartialParagraph { start_line, .. }) if *start_line > 0
                );
                // 저장 줄이 표보다 **앞선** 줄일 때만 snap 한다. host 문단의 단일
                // lineseg 가 표 **아래**의 꼬리 줄(vpos ≈ 표 하단)인 문서에서 그
                // vpos 로 snap 하면 표 배치 전에 페이지가 소진돼(잔여 ≈ 꼬리 여백)
                // whole-fit 이 깨지고, 선언높이가 본문에 들어가는 표가 행 단위로
                // 과분할된다 (#6271: 1쪽 문서가 2쪽, 1쪽에는 머리 행 조각만 잔존).
                let snap_keeps_table_fitting = target_y + declared_object_total <= available;
                if !previous_item_is_continued_paragraph
                    && target_y > st.current_height
                    && target_y < available
                    && snap_keeps_table_fitting
                {
                    st.align_flow_to(target_y);
                }
            }
        }

        // [Task #1611] PAGE-앵커(vert=쪽) + valign=Bottom 자리차지 표(발신명의 footer 등)는
        // 한컴이 stored vpos 위치에 두고, 본문 누적이 그 위치+높이를 넘기면 블록을 통째로
        // 다음 쪽에 단독 배치한다. Paper-앵커(절대좌표, 위 10440)와 달리 페이지네이션에
        // 참여하므로 cur_h 를 stored vpos 로 끌어올린 뒤(본문 흐름이 vpos 보다 짧을 때) fit 을
        // 판정한다. 동기화하지 않으면 footer 가 flowed cur_h(vpos 보다 ~수십px 낮음)에 배치되어
        // page-fit 이 과소되고 footer 가 본문 페이지에 흡수된다(−1쪽 갭 요인 B).
        let is_page_bottom_topbottom_block = is_page_bottom_fixed_float(&table.common);
        // 쪽 하단 고정 개체는 어느 단에서 만나도 본문 순서로 높이를 소비하지 않는다.
        // 현재 단의 하단 배타 영역과 호스트 글줄은 같은 기존 계약으로 예약한다.
        if is_page_bottom_topbottom_block {
            if let Some(first_seg) = para.line_segs.first() {
                // 한컴은 고정크기 자리차지 블록을 **선언 높이**(common.height)로 렌더·예약한다.
                // 페이지네이터의 effective_height 는 셀 내용 기반 측정치라 선언보다 작을 수 있어
                // (footer 351.4px 선언 vs 302.3px 측정) fit 이 과소된다 → 선언 높이로 판정·예약.
                let declared_px =
                    crate::renderer::hwpunit_to_px(table.common.height as i32, self.dpi);
                // [#8525] 띠(하단 배타 영역)는 쪽 아래에 절대 배치되는 표 상자 자체다. host
                // 문단 간격(`host_spacing`)은 host 글줄의 흐름 몫이라 띠에 넣지 않는다 — 한/글
                // Print 의 틀 높이는 그린 표 높이와 같다(36443518: 101.27px ≈ 선언 101.24px. host
                // 간격 100HU 를 더한 102.57px 띠가 마지막 글줄을 다음 쪽으로 밀었다). 저장 사다리
                // 롤백(`consumed`)은 저장 vpos 가 누적한 몫이라 종전 값(`ladder_block_height`)을 둔다.
                let block_height = ft.effective_height.max(declared_px);
                let ladder_block_height = table_total.max(declared_px);
                // [Task #1658 v3] 한글 실측(stage1): 하단 고정 틀은 본문 하단에
                // 절대배치(다수 시 서로 겹침 허용)되고 본문 텍스트는 하단 배타 영역
                // (= 최대 블록 높이) 위까지만 흐른다 — flow 소비 모델이 아니다
                // (관악 36389312: 틀 2개 합 604px 가 flow 소비되면 한글 1쪽이 2쪽으로
                // over-pagination). 저장 vpos 는 하단 틀도 문서순 누적하므로, 같은
                // 페이지에 이미 예약된 틀의 소비분을 차감해 본문 텍스트 끝을 복원한다.
                // [#2098] 앵커 저장 vpos=0(쪽 기준 절대배치 산물, opengov 결재문서 계열)
                // 이면 직전 본문 문단의 저장 흐름 하단(prev_body_bottom_vpos)으로 본문
                // 끝을 복원해 fit 을 판정한다. flowed cur_h 는 누적 드리프트로 과소될
                // 수 있다 — 36387725: cur_h 578px vs 저장 640.7px → 한글은 분할(2쪽),
                // 36358528: 저장 586.1px ≤ 배타 638.8px → 한글은 흡수(1쪽).
                let anchor_vpos = first_seg.vertical_pos;
                let flow_end_vpos = if anchor_vpos <= 0 {
                    st.prev_body_bottom_vpos.unwrap_or(anchor_vpos)
                } else {
                    anchor_vpos
                };
                // 복원한 본문 끝은 원시 구역 좌표가 아니라 현재 단의 좌표다.
                // 활성 기준에는 앞 표의 소비분도 반영되므로 다시 차감하지 않는다.
                // 양수 쪽 앵커는 본문 흐름 좌표가 아니므로 기존 절대 판정을 유지한다.
                let target_y = if anchor_vpos <= 0 {
                    if let Some(base) = st.vpos_page_base.or(st.vpos_lazy_base) {
                        let anchor = if st.vpos_page_base.is_some() {
                            st.vpos_col_anchor
                        } else {
                            0.0
                        };
                        anchor
                            + crate::renderer::hwpunit_to_px(
                                flow_end_vpos.saturating_sub(base),
                                self.dpi,
                            )
                            - st.vpos_compacted_stored_delta
                    } else {
                        crate::renderer::hwpunit_to_px(flow_end_vpos, self.dpi)
                            - st.bottom_fixed_consumed_flow
                    }
                } else {
                    crate::renderer::hwpunit_to_px(flow_end_vpos, self.dpi)
                        - st.bottom_fixed_consumed_flow
                };
                // [Task #1624] footer stored vpos 가 흐름 cur_h 보다 footer 한 개 높이 이상 위에
                // 있으면(본문이 짧은데 vpos 가 page-bottom 앵커/누적 노이즈), vpos 동기화는
                // 본문 직후에 들어갈 footer 를 spurious 하게 다음 쪽으로 민다(+1쪽 over-push).
                // vpos 가 흐름을 plausibly 따를 때(cur_h + block_height 이내)만 동기화한다.
                // [#2279 footer-오염] 같은 쪽에 PAGE-앵커 Top 절대배치 표가 있으면
                // 저장 누적이 절대 위치 산물로 부풀어(36496000 pi3: 저장 스텝
                // +482px vs 흐름 +143px) target_y 가 본문 끝이 아니다 — 동기화를
                // 건너뛰고 흐름 좌표로 판정한다(한글 PDF 본문 끝 ~520px = 흐름
                // 517.3px 실측 일치, stored 861.2px 는 허상. 한글 1쪽 vs +1 유령).
                // [#6535] 이 블록 **자신**이 쪽-앵커면 그 host 문단의 저장 vpos 도 절대 위치
                // 산물이다 — 위 `page_has_page_abs_top_table` 이 "같은 쪽의 **다른** 절대배치
                // 표"에 대해 편 논리와 같은 것이고, 블록 자신에게 적용하지 않을 이유가 없다.
                //
                // 실측(36404612 pi=4, `vert=쪽(0)` 발신명의 틀): 흐름 542.80px 인데 저장
                // vpos 49154 = 655.39px 로 **112.6px** 상향돼 배타 잔여 638.87 을 넘어(slack
                // -16.52) 틀이 통째로 2쪽에 단독 배치됐다 — 본문 없는 빈 쪽이 생기고 한/글은
                // 1쪽이다. 동기화를 건너뛰면 slack +96.07 로 같은 쪽에 흡수된다.
                //
                // `anchor_vpos <= 0` 인 경우는 위에서 이미 `prev_body_bottom_vpos`(직전 본문
                // 문단의 저장 흐름 하단)로 복원한 **본문 좌표**라 이 예외 대상이 아니다.
                let block_anchor_vpos_is_absolute = anchor_vpos > 0
                    && matches!(
                        table.common.vert_rel_to,
                        crate::model::shape::VertRelTo::Page
                    );
                let sync_h = if !st.page_has_page_abs_top_table
                    && !block_anchor_vpos_is_absolute
                    && target_y <= st.current_height + block_height
                {
                    st.current_height.max(target_y)
                } else {
                    st.current_height
                };
                let v_off = hwpunit_to_px(
                    signed_hwpunit(table.common.vertical_offset).max(0),
                    self.dpi,
                );
                // [#8864] 배치는 표를 세로 오프셋과 아래 바깥 여백 위에 놓는다. 띠 위끝이 실제 표 위끝과
                // 같은 좌표여야 표와 겹치는 글 끝을 가려낸다(36338125 `pi=23 ci=2`: 여백 140HU 를
                // 빼면 여유 +0.77px 로 1쪽에 남고, 넣으면 −1.09px 로 한/글처럼 2쪽으로 넘어간다).
                let bottom_margin_px = hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
                let prospective_excl = st
                    .current_bottom_fixed_exclusion
                    .max(block_height + v_off + bottom_margin_px);
                // available(12359)은 배타 영역 미차감 값(base - 각주 - zone)이다. 이 블록
                // 편입 후의 배타 영역(prospective_excl)을 차감해 "본문 텍스트 끝이 배타
                // 영역을 침범하는가"를 판정한다. [Issue #1920] 종전 `available +
                // current_excl - prospective_excl` 은 available 이 이미 차감됐다는 잘못된
                // 가정으로, 같은 쪽 두 번째 틀에서 기존 배타분만큼 과관용해져 한글이
                // 다음 쪽으로 넘기는 틀을 현재 쪽에 흡수했다(36373162 pi16, 2쪽→1쪽).
                let avail_after = available - prospective_excl;
                // [#2098 재보정, r12] 앵커 vpos≤0(절대배치 산물)의 저장-흐름-끝 복원
                // fit 은 경계 케이스에서 과관용 — 10k r12 재검에서 결재문서 60건이
                // 흡수돼 한글(분할)과 어긋났다. 10k 슬랙 실측: 분할 정답군 3.4~52.1px,
                // 흡수 정답군 {37.1, 39.6, 67.7, 72.9}px 로 **중첩** — 슬랙 스칼라로는
                // 완전 분리 불가(진짜 판별 신호는 후속 조사). 53px 마진은 분할군
                // 전건(≤52.1)을 한글처럼 분할하고 고슬랙 흡수(67.7/72.9)를 유지하는
                // 순최적점. 저슬랙 흡수 2건(37.1/39.6)은 기지 한계(r11 동일).
                // [#2138 재보정] warm PDF 권위 재확정: 분할 정답군 슬랙 3.4~61.3px
                // (36394733 61.3 포함 — 53px 마진이 이를 흡수해 신규 회귀), 흡수
                // 정답군 {37.1, 39.6, 67.7, 72.9}. 최적 스칼라 구간 [61.3, 67.7) 의
                // 62px 채택 — 잔여 오류는 저슬랙 흡수 2건(36358528/36477251, r11 동일
                // 기지 한계). 부수 발견: 한글 자체가 fresh-open/warm-open 에 따라
                // 같은 문서를 1쪽/2쪽으로 다르게 레이아웃(PDF 포함) — 권위 판정은
                // warm PDF 로 통일(#2138 stage1).
                // [#2279 성분②] 재구성 사다리의 host 줄박스 정합으로 본문 흐름
                // 좌표가 om_bottom(~11.4px)만큼 전진 — 압축-사다리 좌표계 기준이던
                // 62px 를 같은 폭만큼 하향(50). 코호트 재판정: 분할 정답 최대 슬랙
                // 42.5(36395825) < 50 < 흡수 정답 최소 슬랙 56.4(36376848) 로
                // 62 시절의 기지 한계(저슬랙 흡수 2건) 외 오분류 없음.
                // [#2098 마진의 적용 조건] 이 마진이 보정하는 불확실성은 "앵커 vpos≤0 이라
                // 본문 끝을 저장 vpos(prev_body_bottom_vpos)에서 **복원**했다"는 사실 자체에서
                // 온다 — 복원값이 흐름 cur_h 를 실제로 끌어올렸을 때만 판정이 복원에 의존한다
                // (36387725: cur_h 578 → 복원 640.7 로 상향, 이 상향분이 과관용의 근원).
                // 복원이 판정을 바꾸지 않았다면(sync_h == cur_h: 복원값이 흐름 이하이거나
                // #2279 처럼 동기화를 건너뛴 경우) 남은 불확실성이 없는데도 마진이 흐름 좌표
                // 기준 fit 을 일률적으로 깎아, 여유가 실재하는 쪽을 분할한다
                // (task2098/page_bottom_fixed_anchor_margin_split: cur_h == 복원 754.67,
                // 배타 잔여 800.24 → 한글 2020 정본 1쪽인데 rhwp 는 2쪽).
                // 복원이 실제로 상향한 경우에만 마진을 건다 — 코호트 재판정 신호(슬랙 스칼라)는
                // 그대로 두고 적용 범위만 좁힌다.
                let restoration_raised_fit = sync_h > st.current_height;
                // [#6535] 마진을 거는 세 번째 조건 — **흐름 좌표가 실제로 뒤처져 있을 때만**.
                //
                // 슬랙 스칼라로는 두 코호트가 갈리지 않는다는 것이 이 마진의 기지 한계였다.
                // 경합 구간을 전수 재 보니 갈리는 것은 슬랙이 아니라 `flow_underrun` 이다 —
                // 이 단의 문단 place 가 트림한 `(total_height − advance)` 누계로, 0 보다
                // 크면 `cur_h` 가 실제 내용 하단을 **과소**하게 들고 있다는 뜻이다. 마진이
                // 보정하려던 불확실성이 바로 그것이다.
                //
                //   흡수 정답(한글 1쪽, rhwp 2쪽): slack 25.0 / 25.8 / 31.6 / 35.7 / 37.8
                //                                  underrun **전부 0.00**
                //   분할 정답(한글 2쪽)          : slack 42.5  underrun **37.60**
                //
                // 슬랙은 25.0~42.5 로 완전히 겹치는데 `underrun` 은 0 vs 37.60 으로 갈린다.
                let flow_lags_behind_content = st.flow_underrun > 0.5;
                let uncertain_anchor_margin =
                    if anchor_vpos <= 0 && restoration_raised_fit && flow_lags_behind_content {
                        50.0
                    } else {
                        0.0
                    };
                // [#2279 진단] footer 흡수/분할 판정 변수 분해 — 동작 불변.
                // underrun = 이 단의 문단 place 가 트림한 (total_height − advance) 누계
                // (렌더/한글 좌표와의 발산 중 문단-sa 성분; 표 place 성분은 미포함).
                if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                    eprintln!(
                        "DIAG_SCAN FOOTER pi={} anchor_vpos={} cur_h={:.2} target_y={:.2} sync_h={:.2} \
                         block_h={:.2} v_off={:.2} avail={:.2} avail_after={:.2} slack_code={:.2} margin={:.1} underrun={:.2} base={:?} lazy={:?} compacted={:.2}",
                        para_idx,
                        anchor_vpos,
                        st.current_height,
                        target_y,
                        sync_h,
                        block_height,
                        v_off,
                        available,
                        avail_after,
                        avail_after - sync_h,
                        uncertain_anchor_margin,
                        st.flow_underrun,
                        st.vpos_page_base,
                        st.vpos_lazy_base,
                        st.vpos_compacted_stored_delta,
                    );
                }
                // [#8467] 결재란 앵커 문단 자신의 글줄(높이 + 줄 간격)도 배타 영역 위에 들어가야
                // 한다. 한/글 2020·2022·2024 Print 는 이 줄이 띠를 침범하면 결재란을 다음 쪽으로
                // 넘긴다 — 10k 결재문서 1482건 중 흡수 54건을 실제 레이아웃 본문 끝 기준으로 재면
                // 분할 47건은 모두 `본문 끝 + 앞 줄 간격 + 앵커 줄(lh+ls)` 가 띠 위끝을 넘고(최대 -0.9px),
                // 흡수 4건은 모두 들어간다(0.0~10.1px). 앞 줄 간격은 cur_h 가 이미 담고 있다.
                // 한/글 2020·2024(MCP)와 2022(오라클) Print 의 쪽수가 판정 문서 12건에서 모두 같다.
                // 같은 문단의 둘째 결재란은 그 줄을 첫 결재란과 공유하므로 다시 세지 않는다
                // (36373027 ci0·ci2, 한/글 1쪽).
                let first_footer_of_host = !para.controls[..ctrl_idx].iter().any(|control| {
                    matches!(control, Control::Table(t) if is_page_bottom_fixed_float(&t.common))
                });
                // 저장 줄 없이 합성한 줄도 그리는 표 높이를 담는다(#8507). 그 문단이 있는 쪽도
                // 같은 흐름 좌표로 판정한다.
                let host_line_advance = first_footer_of_host
                    .then(|| crate::renderer::layout::control_line_seg_index(para, ctrl_idx))
                    .flatten()
                    .and_then(|line| para.line_segs.get(line))
                    .filter(|seg| !crate::renderer::typeset::is_synthetic_line_seg(seg))
                    .map(|seg| {
                        hwpunit_to_px(seg.line_height.max(0) + seg.line_spacing.max(0), self.dpi)
                    })
                    .unwrap_or(0.0);
                if sync_h + host_line_advance + uncertain_anchor_margin <= avail_after {
                    // 현재 쪽 하단에 배치 — 본문 흐름은 vpos 동기 위치까지만 전진.
                    st.align_flow_to(sync_h);
                } else if !st.current_items.is_empty() {
                    // 배타 영역 침범 → 발신명의 블록을 통째로 다음 쪽에 단독 배치(분할 부적절).
                    if std::env::var("RHWP_DIAG_SPLITSCAN").is_ok() {
                        eprintln!(
                            "DIAG_ADVA pi={} sec={} cur_h={:.1}",
                            para_idx, st.section_index, st.current_height
                        );
                    }
                    st.advance_column_or_new_page();
                }
                // 하단 고정 표 본체는 절대배치되고 호스트 글줄은 본문 흐름을
                // 소비한다. 본체 높이를 넣고 전부 롤백하면 함께 방출한 공백 줄도 잃는다.
                self.place_table_with_text(
                    st,
                    para_idx,
                    ctrl_idx,
                    para,
                    table,
                    fmt,
                    para_start_height,
                    0.0,
                    is_first_placed,
                    is_last_placed,
                    ft.strict_following_plain_text_fit,
                    styles,
                );
                // 저장 사다리에서 뺄 몫도 절대배치 본체만이다. 호스트 글줄의
                // 전진은 위에서 발행한 PartialParagraph의 같은 메트릭을 유지한다.
                let consumed = ladder_block_height.max(0.0);
                st.reserve_bottom_fixed_flow(
                    consumed,
                    st.current_bottom_fixed_exclusion.max(block_height + v_off),
                    available - v_off,
                );
                // [Issue #1920] 후속 일반 문단의 vpos 캘리브레이션(vpos_snap_current_height)은
                // 저장 flow 좌표를 그대로 따라간다. 한글 저장 vpos 는 하단 고정 틀의 높이도
                // 문서순 누적하므로, 스냅이 틀 높이만큼 전진한 좌표로 이동한 뒤 배타 영역
                // 차감(available)과 이중 계산되어 문단이 다음 쪽으로 밀린다(결재문서본문
                // 36373162 pi15: 694→935px 스냅 + 247px 배타 → 한글 p1 이 p2 로, d=+1).
                // 롤백한 소비분만큼 활성 vpos base 를 전진시켜 후속 문단의 저장→flow 변환을
                // 본문 흐름 좌표계에 정렬한다(후속 틀의 target_y 보정과 동일 원리).
                if consumed > 0.0 {
                    let consumed_hu = (consumed / self.dpi * 7200.0).round() as i32;
                    if consumed_hu > 0 {
                        if let Some(base) = st.vpos_page_base {
                            st.record_vpos_page_origin(Some(base + consumed_hu));
                        } else if let Some(base) = st.vpos_lazy_base {
                            st.record_vpos_lazy_origin(Some(base + consumed_hu));
                        }
                    }
                }
                return None;
            }
        }

        // 같은 host 문단에 co-anchored 된 *후속* 자리차지(TopAndBottom, vert=문단) RowBreak
        // 표의 orphan 제어: 현재 페이지 잔여 공간엔 표 전체가 안 들어가지만 새(fresh) 페이지엔
        // 통째로 들어가면, 행 단위로 쪼개 머리 일부(예: 결재 헤더 행)만 현재 페이지에 남기지
        // 않고 표 전체를 다음 페이지로 이월한다. 한컴은 선행 자리차지 표가 페이지를 채운 뒤의
        // 후속 co-anchored 자리차지 표를 분할하지 않고 통째로 다음 페이지에 둔다(검증점검표에서
        // 결재 헤더가 본문과 다른 페이지로 분리되던 회귀).
        //
        // 단독 anchored 자리차지 표(host 의 첫/유일 float)는 본문 흐름에 따라 행 단위로 정상
        // 분할되어야 하므로(한컴 기준) 제외한다 — has_preceding_coanchored_float 로, 같은 host
        // 의 *앞선* 컨트롤에 다른 자리차지 표가 있을 때(= co-anchored 그룹의 2번째 이후)로
        // 한정한다. table_total <= available(= 한 페이지에 통째로 들어감)일 때만 이월하므로,
        // 한 페이지보다 큰 표는 이 가드를 통과하지 못하고 아래 행 분할 경로로 빠져 무한 push 가
        // 발생하지 않는다.
        let has_preceding_coanchored_float = para
            .controls
            .iter()
            .take(ctrl_idx)
            .any(|c| matches!(c, Control::Table(t) if is_para_topbottom_float(&t.common)));
        // [#2813] 빈 host 문단의 유일한 저장 앵커 줄이 float 스택 아래(현재 흐름
        // 꼬리 이후)이자 본문 안에 들어가는 위치를 인코딩하면, 한글은 이 스택과
        // 앵커 줄을 현재 쪽에 통째 배치한 것이다 — para-relative TopAndBottom
        // 스택에서 앵커 줄 vpos 는 스택 하단 이후를 기록한다(36352939: 저장 줄
        // 666.7+13.3=680.0px ≤ 본문 680.3px 로 한글 1쪽 razor-fit, rhwp 는 셀
        // 실측 팽창으로 naive fit 697.8px 실패 → 표2 이월 +1 과분할). 아래 5축
        // saved_span(개체가 줄 아래 모델)과 반대 형상이라 별도 판별자가 필요하다.
        let has_following_coanchored_float = para
            .controls
            .iter()
            .skip(ctrl_idx + 1)
            .any(|c| matches!(c, Control::Table(t) if is_para_topbottom_float(&t.common)));
        // 스택(같은 host 에 자리차지 float 표 ≥2) 형상의 임의 표에서 참 — 단일
        // float host 는 제외한다: 그 표는 한글도 행 분할하므로(issue #1488 pi=28,
        // 3쪽 분할) 통째-배치 구제 대상이 아니다.
        let host_line_trails_float_stack = is_para_topbottom_float(&table.common)
            && (has_preceding_coanchored_float || has_following_coanchored_float)
            && !para_has_non_whitespace_text(para)
            && single_line_visible_bounds_px(para, st.vpos_page_base.unwrap_or(0), self.dpi)
                .is_some_and(|bounds| {
                    // 줄이 현재 흐름 꼬리보다 자기 줄높이 이상 아래 = 앵커 줄이
                    // 스택 뒤를 인코딩(선두-줄 host 의 vpos 0/흐름-일치 저장은 제외).
                    let line_h = (bounds.1 - bounds.0).max(0.0);
                    bounds.0 > st.current_height + line_h + 16.0
                        // 일반 tail helper는 line이 현재 flow와 겹칠 때만 쓴다.
                        // 여기서는 바로 위 조건이 line이 float stack 뒤에 있음을
                        // 이미 증명하므로, 같은 physical body의 하단 안에 있는지만
                        // source frame으로 확인한다.
                        && bounds.1 <= available
                });
        // 통째-배치 구제는 스택의 2번째 이후 표(선행 co-anchored 존재)이면서
        // 표 자체가 한 쪽에 들어갈 때만 — 첫 표는 정상 fit/분할 경로를 그대로
        // 타고, 쪽보다 큰 표는 한글도 분할하므로(20320575 별표 24쪽: 통째-배치
        // 시 27→8쪽 붕괴 실측) 구제 대상이 아니다.
        // [#6795] 앞 co-anchored 표가 쪽에 걸쳐 쪼개져 **이 쪽이 그 조각으로 시작**하면,
        // 저장 앵커 줄 vpos 는 이 쪽이 아니라 문단이 시작한 쪽의 좌표다. 그 값을 근거로
        // "한글이 스택을 통째로 이 쪽에 놓았다"고 보면, 조각이 이미 차지한 자리에 뒤 표를
        // 겹쳐 놓는다(1341000-201100013 31쪽 548.0 × 401.9px, 아래 표 401.9px 소실).
        // [#3587] 이 원칙은 앞 문단의 연속 조각에도 동일하다. 재편집으로 앞 표가
        // 늘어나 다음 host가 연속 쪽으로 밀렸다면, 다음 host의 저장 앵커 역시 현재
        // 쪽의 잔여 공간을 증명하지 않는다. 소유 문단 일치가 아니라 현재 흐름 프레임의
        // 연속 조각 존재로 판정해야 뒤 스택을 앞 조각/헤더 위에 강제로 겹치지 않는다.
        let page_has_table_continuation = st.current_items.iter().any(|item| {
            matches!(
                item,
                PageItem::PartialTable {
                    is_continuation: true,
                    ..
                }
            )
        });
        // 저장 앵커는 스택 전체의 source frame이다. 셀 실측 때문에 앞 표 높이가
        // 늘어나는 #2813 구제는 보존하되, 앞 문단에 밀려 host 시작점 자체가 옮겨진
        // 경우까지 같은 frame으로 간주하지 않는다. 현재 표만 current_height에 더하면
        // 실측 팽창과 host 이동을 구분하지 못하므로 선언 스택 전체와 host 원점을 쓴다.
        let saved_stack_fits_host_origin = host_line_trails_float_stack
            && single_line_visible_bounds_px(para, st.vpos_page_base.unwrap_or(0), self.dpi)
                .is_some_and(|bounds| {
                    let declared_stack_height: f64 = para
                        .controls
                        .iter()
                        .filter_map(|control| match control {
                            Control::Table(t) if is_para_topbottom_float(&t.common) => {
                                Some(raw_table_ctrl_height_px(t, self.dpi).unwrap_or_else(|| {
                                    hwpunit_to_px(t.common.height as i32, self.dpi).max(0.0)
                                }))
                            }
                            _ => None,
                        })
                        .sum();
                    declared_stack_height > 0.0
                        && para_start_height + declared_stack_height <= bounds.0
                });
        let placed_sibling_exceeds_saved_cell = || {
            st.current_items.iter().any(|item| {
                matches!(item, PageItem::Table { para_index, control_index }
                    | PageItem::PartialTable { para_index, control_index, .. }
                    if *para_index == para_idx && *control_index != ctrl_idx
                        && matches!(&para.controls[*control_index], Control::Table(sibling)
                            if is_para_topbottom_float(&sibling.common)
                                && sibling.common.flow_with_text
                                && !sibling.common.allow_overlap
                                && crate::renderer::float_placement::table_cell_lines_exceed_frame(sibling)))
            })
        };
        let saved_host_line_after_stack_fits = saved_stack_fits_host_origin
            && has_preceding_coanchored_float
            && table_total <= available
            && !page_has_table_continuation
            // 저장 앵커는 옛 스택을 증명한다. 현재 표의 칸이 커졌거나
            // 같은 단에서 앞 형제가 이미 늘어난 공간을 소비한 경우에는
            // 실제로 남은 예산을 넘겨 통째 수용하는 데 사용할 수 없다.
            && !(st.current_height + table_total > available
                && table.common.flow_with_text
                && !table.common.allow_overlap
                && (crate::renderer::float_placement::table_cell_lines_exceed_frame(table)
                    || placed_sibling_exceeds_saved_cell()));
        if std::env::var("RHWP_DIAG_2813").is_ok() {
            eprintln!(
                "DIAG_2813 pi={} ci={} float={} vis_text={} segs={} real_segs={} bounds={:?} cur_h={:.1} avail={:.1} verdict={}",
                para_idx,
                ctrl_idx,
                is_para_topbottom_float(&table.common),
                para_has_visible_text(para),
                para.line_segs.len(),
                para.line_segs.iter().filter(|ls| !is_synthetic_line_seg(ls)).count(),
                single_line_visible_bounds_px(para, st.vpos_page_base.unwrap_or(0), self.dpi),
                st.current_height,
                available,
                saved_host_line_after_stack_fits,
            );
        }
        // [#2439] 아래 orphan 가드가 새 페이지/단으로 이월한 뒤에도 원 페이지의
        // para_start_height 를 visible-float placement/exclusion 에 넘기면, 새 페이지의
        // 배타영역이 이전 페이지 시작 높이만큼 아래에서 시작한다. 후속 문단은 실제 표를
        // 건너뛰지 못하고 typeset/layout 좌표가 벌어져 본문 하단 overflow 로 이어진다.
        // 이월이 실제 발생한 경우에만 placement 기준을 fresh page-local current_height 로
        // 재설정한다. #1860 의 budget_para_start_height 는 별도 예산 계약이므로 불변이다.
        let mut placement_para_start_height = para_start_height;
        let mut sibling_anchor_stays_in_previous_column = false;
        // 선언 상자가 앞 형제와 겹쳐 그 아래로 밀린 표는 세로 오프셋을 밀림에 이미 썼고,
        // 윗변은 흐름 커서가 아니라 이 단에 놓인 앞 형제의 점유 끝이다. 통째 이월 판정은
        // 그 끝에서 오프셋을 뺀 상자로 한다(성북구 자원순환집행계획 pi261 ci2: 1×1 표 아래
        // 5×2 표가 한/글 2020 Print 22쪽에 함께 놓인다).
        // 글 있는 host 는 host 글줄이 앵커 쪽에 남는 별도 경로(`prepare` 의 밀린 표 fit)가
        // 판정한다(85쪽 문단 707 표 2: '2.3 성상별 전망' 줄은 84쪽, 표만 85쪽 위끝).
        let (stack_top, pushed_below_sibling_total) = if !para_has_visible_text(para)
            && crate::renderer::typeset::controls::order::declared_float_band_overlaps_preceding(
                para, ctrl_idx,
            ) {
            (
                st.pushed_stack_top(para_idx, ctrl_idx),
                table_total
                    - hwpunit_to_px(
                        signed_hwpunit(table.common.vertical_offset).max(0),
                        self.dpi,
                    ),
            )
        } else {
            (st.current_height, table_total)
        };
        if is_para_topbottom_float(&table.common)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && has_preceding_coanchored_float
            && !st.current_items.is_empty()
            && stack_top + pushed_below_sibling_total > available
            && table_total <= available
            && !saved_host_line_after_stack_fits
        {
            // [#3674 진단] 통짜 이월 분기 발동 기록 — 동작 불변.
            if std::env::var("RHWP_DIAG_SPLITSCAN").is_ok() {
                eprintln!(
                    "DIAG_2439_DEFER pi={} cur_h={:.1} total={:.1} avail={:.1} coanchor={}",
                    para_idx,
                    st.current_height,
                    table_total,
                    available,
                    has_preceding_coanchored_float,
                );
            }
            if std::env::var("RHWP_DIAG_SPLITSCAN").is_ok() {
                eprintln!(
                    "DIAG_ADVB pi={} sec={} cur_h={:.1}",
                    para_idx, st.section_index, st.current_height
                );
            }
            let anchor_line =
                crate::renderer::float_placement::rowbreak_float_anchor_line(para, ctrl_idx);
            let placed_sibling_owns_anchor = anchor_line.is_some_and(|line| {
                st.current_items.iter().any(|item| {
                    matches!(item, PageItem::Table { para_index, control_index }
                        | PageItem::PartialTable { para_index, control_index, .. }
                        if *para_index == para_idx && *control_index != ctrl_idx
                            && crate::renderer::float_placement::rowbreak_float_anchor_line(
                                para, *control_index,
                            ) == Some(line))
                })
            });
            sibling_anchor_stays_in_previous_column = !para_has_visible_text(para)
                && table.common.flow_with_text
                && !table.common.allow_overlap
                && (placed_sibling_owns_anchor || placed_sibling_exceeds_saved_cell());
            st.advance_column_or_new_page();
            placement_para_start_height = st.current_height;
        }

        let stored_first_frame = ((st.profile.hwp5_stored_pagination_layout()
            || st.profile.hwpx_stored_layout())
            && !st.profile.session_edited()
            && !self.render_normalization.table_text_reflowed(table))
        .then(|| {
            crate::renderer::stored_float_anchor::stored_single_cell_first_frame_height_hu(
                para,
                paragraphs_all.get(para_idx + 1),
                table,
            )
        })
        .flatten();
        let single_row_object_declared_fits_current = stored_first_frame.is_none()
            && !table.common.treat_as_char
            && table.row_count == 1
            && table.col_count == 1
            && table.cells.len() == 1
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && signed_hwpunit(table.common.vertical_offset) <= 0
            && !para.line_segs.is_empty()
            && !para_has_visible_text(para)
            && declared_object_total > 0.0
            && table_total > declared_object_total
            // [#3236] 선언 신뢰는 측정 초과가 폰트 대체 팽창으로 설명되는 범위까지만.
            // 실측 팽창은 인접 가드들 기준 10~20% 수준이라 1.5배를 넘는 초과는 셀
            // 내용이 진짜로 큰 것이다 — 한컴도 이 경우 쪽 경계에서 셀을 분할한다
            // (issue3236 fixture: 선언 322.6px vs 측정 910.8px(2.82배), 한컴 PDF 가
            // p2 로 셀 내용을 이어 배치). 상한 없이는 통짜 배치 후 쪽 밖 clip 으로
            // 내용이 소실된다.
            && table_total <= declared_object_total * SINGLE_ROW_DECLARED_TRUST_MAX_RATIO
            && st.current_height + declared_object_total <= available;

        // The emitted inline line already advanced the cursor. Fit its
        // sibling float from that line's original pen and reserve only the
        // float's own outside margins. Use the accepted frame for paint too.
        if declared_empty_para_float_total.is_some()
            && st.col_count == 1
            && st.profile.hwp5_stored_pagination_layout()
            && !ft.strict_following_plain_text_fit
            && ft.table_footnotes.is_empty()
            && table.caption.is_none()
            && table.common.flow_with_text
            && table.common.vert_align == crate::model::shape::VertAlign::Top
            && table.outer_margin_top >= 0
            && table.outer_margin_bottom >= 0
            && !table.common.allow_overlap
            && !self.render_normalization.table_text_reflowed(table)
            && !crate::renderer::stored_float_anchor::stored_single_cell_continues_past_object(
                table,
            )
            && (ft.effective_height - hwpunit_to_px(signed_hwpunit(table.common.height), self.dpi))
                .abs()
                <= self.dpi / 7200.0
        {
            if let [PageItem::Table {
                para_index,
                control_index,
            }] = st.current_items.as_slice()
            {
                let origin = (*para_index == para_idx && *control_index != ctrl_idx)
                    .then(|| st.inline_placements.get(&(*para_index, *control_index)))
                    .flatten()
                    .map(|inline| inline.y);
                if let Some(frame) =
                    crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_inline_host(
                        para,
                        table,
                        origin,
                        ft.effective_height,
                        hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi),
                        hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi),
                        self.dpi,
                    )
                    .filter(|frame| {
                        frame.table_top >= st.current_height && frame.occupied_bottom <= available
                    })
                {
                    st.record_paragraph_float_placement((para_idx, ctrl_idx), frame);
                    self.place_table_with_text(
                        st,
                        para_idx,
                        ctrl_idx,
                        para,
                        table,
                        fmt,
                        frame.anchor_y,
                        frame.occupied_bottom - st.current_height,
                        is_first_placed,
                        is_last_placed,
                        ft.strict_following_plain_text_fit,
                        styles,
                    );
                    // The paragraph's inline height cap must retain the body
                    // reservation that the accepted title line also anchors.
                    st.record_inline_flow_bottom(
                        st.inline_box_flow_bottom.max(frame.occupied_bottom),
                    );
                    return None;
                }
            }
        }

        let mut source_anchor_splits_here = false;
        if let Some(declared_total) = declared_empty_para_float_total {
            // 빈 host 문단의 자리차지 RowBreak 표는 렌더러가 문서에 저장된 표 선언
            // 높이를 하한으로 그린다. 저장 LineSeg가 있는 HWP5 문서는 이 선언 높이가
            // 원본 흐름 경계와 함께 쓰이므로 선언 기준으로 이월한다. LineSeg가 없는
            // HWP5-origin 계열은 셀 내용 측정 흐름을 우선하되, 측정치로는 fit 이지만
            // 선언 높이로는 현재 쪽 하단과 겹치는 경우만 선언 기준으로 이월한다.
            // 단, 1행 표의 저장 object height 는 현재 쪽 하단 tolerance 안에 맞고
            // cell 내용 측정치만 크게 나온 경우에는 한컴이 현재 쪽 하단까지 한 덩어리로
            // 배치하므로 아래 object-height fit 경로를 우선한다.
            const DECLARED_FLOAT_FIT_TOLERANCE_PX: f64 = 1.0;
            let has_internal_saved_vpos_reset = rowbreak_table_has_internal_saved_vpos_reset(table);
            let measured_fits_current = st.current_height + table_total <= available;
            // 첫 행이 남은 칸에 들어가는가 — RowBreak 표를 이 자리에서 나눌 수 있는 최소 조건.
            // 위 캡션은 첫 조각 앞에 놓이므로 캡션과 캡션 간격도 함께 들어가야 한다
            // (prepare 의 `caption_overhead` 와 같은 정의).
            let top_caption_px = table
                .caption
                .as_ref()
                .filter(|caption| {
                    matches!(
                        caption.direction,
                        crate::model::shape::CaptionDirection::Top
                    )
                })
                .map_or(0.0, |caption| {
                    ft.caption_height + hwpunit_to_px(caption.spacing as i32, self.dpi)
                });
            let first_row_fits_current = mt
                .and_then(|m| m.row_heights.first().copied())
                .is_some_and(|first_row| {
                    // 첫 행을 줄여 첫 조각으로 저장한 표는 그 저장 높이가 들어가면 여기서 나눈다.
                    let first_row = self
                        .stored_truncated_head_row_px(st, table)
                        .unwrap_or(first_row);
                    st.current_height + ft.host_spacing.before + top_caption_px + first_row
                        <= available
                });
            // 저장 단 첫 글줄이 현재 단의 실제 점유 뒤로 밀리면 그 줄에 이어진
            // 표의 선언 높이도 원래 축에 있다. 한 쪽을 넘는 표가 첫 행을
            // 수용할 수 있을 때 실제 조각의 범위는 분할 스캔에서 결정한다.
            let first_row_after_displaced_reset = first_row_fits_current
                && table_total > available
                && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
                && st.displaced_stored_successor(paragraphs_all, para_idx, self.dpi);
            let declared_overflows_current = st.current_height + declared_total > available;
            let measured_declared_excess = (table_total - declared_total).max(0.0);
            // [#5941] `anchor_delay <= measured_declared_excess` 는 둘 다 0 인 정상 형상에서
            // **부동소수점 1 ULP** 로 뒤집힌다. 실측(1130000-200900012 pi=1):
            //
            //     anchor = 42.93333333333333   cur_h = 42.93333333333334
            //     delay  = 7.105427357601002e-15   excess = 0.0   → 판정 false
            //
            // 저장 하단(881.39px)이 본문(895.73px)에 들어가는데도 표가 제 쪽으로 밀려
            // 2쪽 문서가 3쪽이 됐다(한/글 2쪽). 두 값 모두 HWPUNIT→px 나눗셈 산물이라
            // 비트 일치를 요구할 수 없다 — 픽셀 이하 오차 폭을 준다. 실제 지연(≥0.01px)
            // 은 종전대로 걸러진다.
            const ANCHOR_DELAY_FLOAT_EPS_PX: f64 = 1e-6;
            // 저장된 LineSeg와 객체 높이가 현재 쪽 본문 하단 안에 들어간다고 말하려면,
            // anchor 지연이 실제 measured excess로 설명되어야 한다.
            let saved_span = para
                .line_segs
                .iter()
                .find(|ls| !is_synthetic_line_seg(ls))
                .map(|seg| {
                    let base = st.vpos_page_base.unwrap_or(0);
                    let v_off = signed_hwpunit(table.common.vertical_offset);
                    // The stored LineSeg is the flow anchor. A positive table
                    // offset moves only the painted object top below that
                    // anchor; using the painted top as the fit anchor rejects
                    // source-owned body-top fragments by exactly that inset.
                    let anchor_hu = seg.vertical_pos.saturating_sub(base);
                    let top_hu = anchor_hu.saturating_add(v_off.max(0));
                    let bottom_hu =
                        top_hu.saturating_add(table.common.height.min(i32::MAX as u32) as i32);
                    (
                        hwpunit_to_px(anchor_hu, self.dpi),
                        hwpunit_to_px(top_hu, self.dpi),
                        hwpunit_to_px(bottom_hu, self.dpi),
                    )
                });
            // #8627: 연속된 자리차지 표에서 뒤의 그림 행은 저장된 첫
            // 프레임과 양쪽 바깥 여백이 모두 들어가야 이 쪽에서 시작한다.
            // 그림 앞의 라벨 줄만 들어가는 것은 이 프레임의 수용 근거가 아니다.
            let stacked_picture_frame = ft
                .host_spacing
                .stacked_picture_frame
                .filter(|_| !has_internal_saved_vpos_reset)
                .zip(saved_span)
                .filter(|(_, (anchor, _, _))| {
                    (anchor - st.current_height).abs() <= ANCHOR_DELAY_FLOAT_EPS_PX
                })
                .map(|(height, (anchor, _, _))| anchor + height);
            // 나뉜 표의 첫 조각은 쪽 끝에서 끝나므로 1HU 안의 계산 오차는 어긋남이나 넘침이 아니다.
            let one_hu = self.dpi / 7200.0;
            let saved_object_bottom_fits_current =
                saved_span.is_some_and(|(anchor_px, _top_px, bottom_px)| {
                    let anchor_delay = (st.current_height - anchor_px).max(0.0);
                    anchor_px <= st.current_height + one_hu
                        && anchor_delay <= measured_declared_excess + ANCHOR_DELAY_FLOAT_EPS_PX
                        && stacked_picture_frame.map_or(bottom_px <= available + one_hu, |end| {
                            end <= available + ANCHOR_DELAY_FLOAT_EPS_PX
                        })
                });
            // Native HWP5 can carry a complete multi-row RowBreak object frame
            // at the end of a stored page even when sequential host-spacing
            // accounting has drifted a few pixels past its saved anchor.  If the
            // object itself still ends inside the body and the next host rewinds,
            // preserve that source frame for the whole-fit path below instead of
            // deferring the table before it can resynchronize to the saved top.
            let native_hwp5_saved_rowbreak_object_frame_fits = st.profile.native_hwp5_layout()
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && table.row_count > 1
                && para.controls.len() == 1
                && !para_has_visible_text(para)
                && ft.table_footnotes.is_empty()
                && signed_hwpunit(table.common.vertical_offset) <= 0
                && next_rewinds_after_table
                && !has_internal_saved_vpos_reset
                && saved_span.is_some_and(|(_anchor_px, top_px, bottom_px)| {
                    native_hwp5_saved_rowbreak_tail_frame_matches(
                        top_px,
                        bottom_px,
                        st.current_height,
                        available,
                    )
                });
            // [#2097] 저장 앵커가 현재 흐름 위치와 정합하는데 저장 하단이 쪽 본문을
            // 넘으면, 원본 한글 레이아웃은 이월이 아니라 이 지점에서 표를 분할했다
            // (2572521 pi36: 앵커 11000HU=146.7px == cur_h, 선언 839.8px 로 하단
            // 986px 초과 — 저장 p3 만충 914.7px 실측, 이월 시 7쪽으로 +1). 이
            // 형상은 선언-기준 이월을 건너뛰고 분할 경로로 보낸다.
            let saved_anchor_overlaps_current_flow = para
                .line_segs
                .iter()
                .find(|seg| !is_synthetic_line_seg(seg))
                .and_then(|seg| {
                    line_seg_visible_bounds_px(seg, st.vpos_page_base.unwrap_or(0), self.dpi)
                })
                .is_some_and(|bounds| {
                    // 저장 줄 윗변은 호스트 위 간격을 지난 자리다. 흐름이 아직 그 간격 앞에
                    // 있으면(쪽 첫 줄이 아니어서 간격이 적용될 자리) 간격을 더한 흐름으로도 대조한다
                    // (1613000 188쪽: 앞 문단 끝 88 + 위 간격 40 = 저장 줄 128, 한/글은 여기서 분할).
                    // 뒤 문단의 저장 줄이 되감기면 원본은 표 뒤에서 새 쪽을 시작했다 — 표를 통째
                    // 넘긴 증거와 구별되지 않으므로 이 보조 대조를 쓰지 않는다(hwpspec 표 40: 한/글은
                    // 다음 쪽 맨 위에 통째).
                    saved_bounds_overlap_current_flow(bounds, st.current_height)
                        || (!st.current_items.is_empty()
                            && !next_rewinds_after_table
                            && fmt.spacing_before > 0.0
                            && saved_bounds_overlap_current_flow(
                                bounds,
                                st.current_height + fmt.spacing_before,
                            ))
                });
            let saved_anchor_splits_here = stacked_picture_frame.is_none()
                && st.has_stored_line_segs
                // HWPX stores the source anchor as the physical fragment
                // owner. Native HWP needs the visible-bounds check because a
                // positive paint inset can put its object below that anchor.
                && (st.profile.hwpx_stored_layout() || saved_anchor_overlaps_current_flow)
                && saved_span.is_some_and(|(_anchor_px, _top_px, bottom_px)| {
                    bottom_px > available
                });
            source_anchor_splits_here = saved_anchor_splits_here;
            // [#3820 Stage 7] 표 44(pi=1778)는 앞선 표의 row-internal tail 뒤에서
            // host anchor가 흐름보다 19.1px 앞선다. 저장된 object bottom 자체는
            // 현재 body 안에 있지만, 일반 declared-height defer gate가 그 19.1px을
            // "이미 지나간 anchor"로 보고 표 전체를 다음 page로 보낸다. 한컴은 이
            // 경우 첫 fragment를 현 page에 둔 뒤 다음 page에서 이어 그린다.
            //
            // 일반 anchor tolerance를 넓히면 page-tail float를 통째로 남기는
            // document-wide 회귀가 생길 수 있다. native HWP5, non-TAC, paragraph
            // TopAndBottom, RowBreak, 다행 표, table-footnote 없음, 다음 source
            // paragraph의 vpos rewind라는 저장 계약을 모두 만족하고, saved object
            // bottom이 body 안에 드는 경우에만 declared defer를 건너뛰어 아래
            // fragment scan에 맡긴다. ordinary-row 표는 #4763처럼 delayed flow가
            // measured growth로 전부 설명될 때만 허용한다. rowspan 표는 cell 내부
            // 저장 reset이 있어 scanner가 블록 안의 실제 hard-break를 제시할 때만
            // 24px의 fragment-local anchor drift를 허용한다.
            const NATIVE_HWP5_NEAR_ANCHOR_ROWBREAK_FRAGMENT_TOLERANCE_PX: f64 = 24.0;
            let has_rowspan = table.cells.iter().any(|cell| cell.row_span > 1);
            let native_hwp5_near_anchor_rowbreak_needs_fragment_scan =
                st.profile.hwp5_stored_pagination_layout()
                    && !table.common.treat_as_char
                    && is_para_topbottom_float(&table.common)
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && table.row_count > 1
                    && ft.table_footnotes.is_empty()
                    && (!has_rowspan || has_internal_saved_vpos_reset)
                    && next_rewinds_after_table
                    && saved_span.is_some_and(|(_anchor_px, top_px, bottom_px)| {
                        let flow_overrun = st.current_height - top_px;
                        let measured_excess = (table_total - declared_total).max(0.0);
                        let allowed_flow_overrun = if has_rowspan {
                            NATIVE_HWP5_NEAR_ANCHOR_ROWBREAK_FRAGMENT_TOLERANCE_PX
                        } else {
                            measured_excess
                        };
                        let bottom_tolerance = if has_rowspan {
                            DECLARED_FLOAT_FIT_TOLERANCE_PX
                        } else {
                            0.0
                        };
                        top_px <= st.current_height
                            && flow_overrun <= allowed_flow_overrun
                            && bottom_px <= available + bottom_tolerance
                    });
            // native HWP의 저장 object는 host LineSeg의 시작보다 약간 뒤에서 paint될 수
            // 있다. 현재 flow가 그 host line 안에 있고 object top도 같은 line 안에 있으며,
            // object bottom과 다음 source reset이 현재 물리 page를 증명하면 declared
            // overrun으로 표 전체를 이월하지 않는다. 이 경우 RowBreak scanner가 저장
            // frame의 실제 행 prefix를 현재 page owner로 확정한다.
            let native_hwp5_anchor_line_rowbreak_needs_fragment_scan =
                st.profile.hwp5_stored_pagination_layout()
                    && !table.common.treat_as_char
                    && is_para_topbottom_float(&table.common)
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && !para_has_visible_text(para)
                    && table.row_count > 1
                    && ft.table_footnotes.is_empty()
                    && next_rewinds_after_table
                    && !rowbreak_table_has_internal_saved_vpos_reset(table)
                    && saved_span.is_some_and(|(_anchor_px, top_px, bottom_px)| {
                        bottom_px <= available
                            && para
                                .line_segs
                                .iter()
                                .find(|seg| !is_synthetic_line_seg(seg))
                                .and_then(|seg| {
                                    line_seg_visible_bounds_px(
                                        seg,
                                        st.vpos_page_base.unwrap_or(0),
                                        self.dpi,
                                    )
                                })
                                .is_some_and(|(line_top, line_bottom)| {
                                    saved_bounds_overlap_current_flow(
                                        (line_top, line_bottom),
                                        st.current_height,
                                    ) && st.current_height <= top_px
                                        && top_px <= line_bottom
                                })
                    });
            // [#3820 Stage 11] 1×1 빈-host RowBreak 표도 cell 안의 저장 vpos reset이
            // 있으면, 선언 common.height는 첫 physical fragment의 높이이고 실제 cell
            // 측정치는 다음 쪽 tail까지 합친 값이다. 앞선 out-of-flow 표의 측정 팽창이
            // current_height에 누적되면 이 표의 저장 anchor보다 아래로 흘러 declared
            // defer가 표 전체를 다음 쪽에 보내 버린다. 기준 PDF p172의 `<BTS>` 표처럼
            // reset 전 prefix와 기존 각주 사이의 fragment가 사라지고 후속 전체가 +1쪽
            // 밀리는 결과다.
            //
            // 일반 1×1 표의 anchor를 되감으면 float overlap을 만들 수 있으므로, native
            // HWP5·빈 host·비-TAC·TopAndBottom·RowBreak, cell 내부 reset, 후속 source
            // rewind, 기존 각주라는 저장 계약을 모두 요구한다. 또한 저장 객체 하단이
            // 실제 footnote boundary 안에 있고, 현재 flow의 초과분이 해당 표의
            // `measured - declared` 팽창으로 설명될 때만 anchor를 복원한다. 이 경우에만
            // 첫 fragment scan은 reset 전 cell tail을 현 페이지에 남길 수 있다.
            native_hwp5_internal_reset_rewind_needs_anchor_resync =
                st.profile.hwp5_stored_pagination_layout()
                    && !table.common.treat_as_char
                    && is_para_topbottom_float(&table.common)
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && !para_has_visible_text(para)
                    && table.row_count == 1
                    && table.col_count == 1
                    && table.cells.len() == 1
                    && ft.table_footnotes.is_empty()
                    && st.current_footnote_height > 0.0
                    && has_internal_saved_vpos_reset
                    && next_rewinds_after_table
                    && saved_span.is_some_and(|(_anchor_px, top_px, bottom_px)| {
                        let flow_overrun = st.current_height - top_px;
                        let measured_excess = (table_total - declared_total).max(0.0);
                        top_px <= st.current_height
                            && top_px <= available
                            && bottom_px <= available
                            && flow_overrun <= measured_excess
                    });
            // [#3931 Stage 2] 다행 RowBreak 표도 cell 문단 경계의 저장 vpos reset과
            // 후속 source 문단의 되감김이 함께 있으면, 선언 common.height는 첫
            // physical fragment의 span이고 측정 table_total은 다음 쪽 tail까지 합친
            // 높이다. 빈 host 줄과 그 spacing을 flow가 먼저 소비한 경우 current_height가
            // 저장 anchor보다 조금 아래로 밀려 declared defer가 12+4 저장 분할을
            // 통째 이월로 바꾼다.
            //
            // 일반 anchor tolerance는 넓히지 않는다. native HWP5·빈 host·비-TAC·
            // TopAndBottom·다행 RowBreak·표/현재 쪽 각주 없음·내부 reset·후속 rewind를
            // 모두 요구하고, 저장 object 하단이 실제 body 안에 있으며 flow 초과분
            // 전부가 host line + host spacing 소비로 설명될 때만 anchor를 복원한다.
            // 저장 span이 현재 flow와 이미 맞거나 declared가 넘치지 않는 경우에는
            // 동작하지 않는다.
            native_hwp5_multirow_internal_reset_needs_anchor_resync =
                st.profile.hwp5_stored_pagination_layout()
                    && !table.common.treat_as_char
                    && is_para_topbottom_float(&table.common)
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && !para_has_visible_text(para)
                    && table.row_count > 1
                    && ft.table_footnotes.is_empty()
                    && st.current_footnote_height <= 0.5
                    && declared_overflows_current
                    && !saved_object_bottom_fits_current
                    && has_internal_saved_vpos_reset
                    && next_rewinds_after_table
                    && saved_span.is_some_and(|(anchor_px, _top_px, bottom_px)| {
                        // #4763 이후 saved span은 flow anchor와 paint top을 따로
                        // 보존한다. 다행 표 재동기화는 vertical offset이 적용되기
                        // 전의 source flow anchor를 사용한다.
                        let vertical_offset_px = hwpunit_to_px(
                            signed_hwpunit(table.common.vertical_offset).max(0),
                            self.dpi,
                        );
                        let flow_overrun = st.current_height - anchor_px;
                        let host_consumption =
                            fmt.total_height + host_spacing_total + vertical_offset_px;
                        anchor_px < st.current_height
                            && bottom_px <= available + DECLARED_FLOAT_FIT_TOLERANCE_PX
                            && flow_overrun <= host_consumption + DECLARED_FLOAT_FIT_TOLERANCE_PX
                    });
            if native_hwp5_internal_reset_rewind_needs_anchor_resync
                || native_hwp5_multirow_internal_reset_needs_anchor_resync
            {
                let (anchor_px, top_px, _) =
                    saved_span.expect("resync requires stored table anchor");
                let flow_top = if native_hwp5_multirow_internal_reset_needs_anchor_resync {
                    anchor_px
                } else {
                    top_px
                };
                st.align_flow_to(flow_top);
                placement_para_start_height = flow_top;
            }
            // [#3820 Stage 11] native HWP5의 빈-host 1×1 RowBreak 표가 자체 각주를
            // 여러 개 갖고 실제 셀 내용이 선언 높이보다 크게 자랐을 때, 첫 fragment에
            // 포함되지 않을 **자체 각주 전체**를 먼저 예약하면 선언 높이가 현재 물리
            // 본문에는 들어가도 표 전체가 다음 쪽으로 defer된다. p174 표 46은 이
            // 경우다: p174에는 표 prefix가, p175에는 continuation과 223~231 각주가
            // 있어야 한다. 이후의 `table_fn_reserved` 재스캔은 첫 fragment에 footnote
            // anchor가 없음을 확인한 경우에만 예약을 풀어 실제 첫 조각 경계를 정한다.
            // 따라서 이 분기는 그 안전한 재스캔 경로에 *진입*시키는 역할만 한다.
            let native_hwp5_own_footnote_fragment_can_start_before_reservation =
                st.profile.hwp5_stored_pagination_layout()
                    && !table.common.treat_as_char
                    && is_para_topbottom_float(&table.common)
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && !para_has_visible_text(para)
                    && table.row_count == 1
                    && table.col_count == 1
                    && table.cells.len() == 1
                    && ft.table_footnotes.len() >= 2
                    && st.current_footnote_height <= 0.5
                    && table_total > declared_total * SINGLE_ROW_DECLARED_TRUST_MAX_RATIO
                    && st.current_height > 0.5
                    && st.current_height + declared_total
                        <= st.base_available_height()
                            - st.current_zone_y_offset
                            - st.current_bottom_fixed_exclusion;
            if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                eprintln!(
                    "DIAG_SCAN DECL_DEFER? pi={} cur_h={:.1} declared={:.1} avail={:.1} host_h={:.1} host_before={:.1} v_off={:.1} outer_top={:.1} saved={:?} bottom_fits={} splits_here={} near_anchor_fragment={} internal_reset={} next_rewind={} internal_reset_resync={} multirow_internal_reset_resync={} own_fn_fragment={}",
                    para_idx,
                    st.current_height,
                    declared_total,
                    available,
                    fmt.total_height,
                    ft.host_spacing.before,
                    hwpunit_to_px(
                        signed_hwpunit(table.common.vertical_offset).max(0),
                        self.dpi,
                    ),
                    hwpunit_to_px(table.outer_margin_top as i32, self.dpi),
                    saved_span,
                    saved_object_bottom_fits_current,
                    saved_anchor_splits_here,
                    native_hwp5_near_anchor_rowbreak_needs_fragment_scan,
                    has_internal_saved_vpos_reset,
                    next_rewinds_after_table,
                    native_hwp5_internal_reset_rewind_needs_anchor_resync,
                    native_hwp5_multirow_internal_reset_needs_anchor_resync,
                    native_hwp5_own_footnote_fragment_can_start_before_reservation,
                );
            }
            // [#2279 5축] 선언-이월의 저장 증거는 **host 문단 단위**(saved_span)로
            // 판정한다. 종전 구역 전역 st.has_stored_line_segs 는 구역 내 다른
            // 문단의 LS 만으로 no-LS host 의 RowBreak float 까지 통째 이월시켰다
            // — 한글은 이 형상(86712 pi=30: 4×3 RowBreak, saved=None, 측정 비적합
            // 980.8>971.3)을 행 분할해 현재 쪽에 머리 행들을 남긴다(p10/p11).
            // 위 주석의 원 의도("LS 없는 계열은 측정 fit 일 때만 선언 이월")와 정합.
            // native HWP의 1x1 RowBreak 표에서 실제 셀 본문이 declared object
            // height의 신뢰 상한을 넘으면, declared height로 통째 이월할 수 없다.
            // 이 형상은 현재 쪽에서 cell-unit fragment scan을 시작해야 하며, 그렇지
            // 않으면 p4처럼 첫 fragment 전체가 불필요하게 다음 쪽으로 밀린다.
            let native_hwp5_large_single_cell_rowbreak_needs_fragment_scan =
                st.profile.hwp5_stored_pagination_layout()
                    && !table.common.treat_as_char
                    && table.row_count == 1
                    && table.col_count == 1
                    && table.cells.len() == 1
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && !para_has_visible_text(para)
                    && declared_object_total > 0.0
                    && table_total > declared_object_total * SINGLE_ROW_DECLARED_TRUST_MAX_RATIO;
            // 빈 host의 native HWP5 RowBreak 표가 셀 안에 명시적 저장 frame
            // reset을 가지면, declared object bottom만으로 통째 이월할 수 없다.
            // row-cut scanner가 source-owned frame prefix를 확정해야 한다.
            let native_hwp5_stored_rowbreak_needs_fragment_scan =
                st.profile.hwp5_stored_pagination_layout()
                    && !table.common.treat_as_char
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && !para_has_visible_text(para)
                    && (rowbreak_table_has_internal_saved_vpos_reset(table) || {
                        let engine = crate::renderer::layout::LayoutEngine::new(self.dpi);
                        self.prime_section_cell_context(&engine);
                        engine.set_layout_profile(st.profile);
                        engine.set_render_normalization_overlay(std::sync::Arc::clone(
                            &self.render_normalization,
                        ));
                        engine.native_stored_table_has_text_frame_boundaries(table, styles)
                    });
            if !st.current_items.is_empty()
                && !ft.strict_following_plain_text_fit
                && (declared_overflows_current || stacked_picture_frame.is_some_and(|end| end > available + ANCHOR_DELAY_FLOAT_EPS_PX))
                && !first_row_after_displaced_reset
                && !saved_object_bottom_fits_current
                && !saved_anchor_splits_here
                && !native_hwp5_near_anchor_rowbreak_needs_fragment_scan
                && !native_hwp5_anchor_line_rowbreak_needs_fragment_scan
                && !native_hwp5_internal_reset_rewind_needs_anchor_resync
                && !native_hwp5_multirow_internal_reset_needs_anchor_resync
                && !native_hwp5_own_footnote_fragment_can_start_before_reservation
                && !saved_host_line_after_stack_fits
                && !native_hwp5_saved_rowbreak_object_frame_fits
                && !single_row_object_declared_fits_current
                && !native_hwp5_large_single_cell_rowbreak_needs_fragment_scan
                && !native_hwp5_stored_rowbreak_needs_fragment_scan
                && !anchor_moved_below_stored_line
                // 저장 프레임이 그 쪽 본문을 넘으면 원본도 그 자리에서 행을 나눈 것이라 통째
                // 이월의 근거가 아니다. 한/글은 RowBreak 표를 남은 칸에 첫 행이 들어가는 한 그
                // 자리에서 나누고, 첫 행도 못 들어갈 때만 통째 넘긴다(#8149 headerrow H04).
                // 원본 프레임의 본문 경계에는 이미 놓인 각주만 예약한다. 아직 어떤
                // 조각에 속할지 결정하지 않은 표 각주 전체를 빼면, 다음 쪽에 이어지는
                // 각주 때문에 원래 들어가는 첫 프레임을 본문 밖으로 오판한다.
                // 새 각주의 실제 수용은 뒤 조각 스캔·각주 예약이 그대로 판정한다.
                && (saved_span.is_some_and(|(_, _, bottom_px)| {
                    bottom_px <= (st.base_available_height()
                        - st.current_footnote_height
                        - st.current_zone_y_offset
                        - st.current_bottom_fixed_exclusion).max(0.0)
                        + DECLARED_FLOAT_FIT_TOLERANCE_PX
                        || !first_row_fits_current
                        || matches!(
                            table.layout_page_break(),
                            crate::model::table::TablePageBreak::None
                        )
                })
                    || measured_fits_current)
                && declared_total <= available
                // [편집 세션] 이 통째-이월(keep-together)의 근거(saved_span:
                // 저장에서 한 쪽에 있었음)는 편집으로 앞 내용이 밀리면 낡는다 —
                // 한글은 RowBreak(행 경계 나눔) 표를 잔여에 행 단위로 채우고
                // 넘친 행만 다음 쪽에 둔다(셀 Enter 재현 오라클: 마지막 행만
                // 다음 쪽). 분할 스캐너가 경계를 정하게 한다.
                && !(self.profile.get().session_edited()
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    ))
            {
                if std::env::var("RHWP_DIAG_SPLITSCAN").is_ok() {
                    eprintln!(
                        "DIAG_ADVC pi={} sec={} cur_h={:.1}",
                        para_idx, st.section_index, st.current_height
                    );
                }
                st.advance_column_or_new_page();
                reserve_declared_table_total = true;
            }
        }
        if reserve_declared_table_total {
            if let Some(declared_total) = declared_empty_para_float_total {
                table_total = table_total.max(declared_total);
            }
        }
        // [#8149] host 문단 앞 간격은 표를 실제로 여는 자리에서 정한다. 앞 쪽에서 포맷한 표를
        // 선언 높이 이월 등으로 새 단 첫머리에 두면 앞 간격 없이 바깥 위 여백만 쓴다 —
        // 한글문서파일형식 47쪽 표 297(앞 간격 6.7px 만큼 표와 뒤 표들이 내려갔다).
        let host_spacing_before = if st.flow_table_column_top() {
            ft.host_spacing
                .before
                .min(ft.host_spacing.column_top_before)
        } else {
            ft.host_spacing.before
        };

        let mut original_control_frame = self.query_original_control_table_frame(
            st,
            paragraphs_all,
            para_idx,
            ctrl_idx,
            table,
            ft.effective_height,
            fmt.spacing_before,
            styles,
        );
        // 저장 때 통째 있던 표가 나뉘어 이 쪽을 열었으면 저장된 쪽 바꿈 자리는 이미 지났다.
        // 남은 자리에 들어가는 표는 한/글도 그 자리에 둔다(문서 이슈 #711 109쪽).
        let stored_break_already_passed = st.current_height + table_total <= available
            && crate::renderer::typeset::controls::empty_float::page_opens_with_stored_whole_table(
                &st.current_items,
                paragraphs_all,
            );
        if anchor_moved_below_stored_line || stored_break_already_passed {
            original_control_frame = None;
        }
        crate::renderer::typeset::stored_reset_ownership::record_consumed_prefix_origin(
            st,
            paragraphs_all,
            para_idx,
            original_control_frame,
        );
        // 독립 저장 프레임은 이미 흐름을 차지한 다른 호스트의 표 안으로
        // 되돌아갈 수 없다. 다음 쪽에서 같은 프레임을 다시 조회해 예약과
        // 실제 배치가 함께 그 원점을 소비하도록 한다.
        // 빈 표 호스트의 후행 줄간격은 다음 표가 차지할 수 있는 물리 틈이다.
        // 앞 표만 이 쪽에 이월됐고 저장된 다음 표가 그 간격 안에서 시작하면,
        // 흐름 커서와의 역전만으로 별도 쪽을 열지 않는다. 앞 표의 선언 높이와
        // 실제 커서 차이가 위 여백+후행 줄간격과 맞는 경우만 이 근거를 쓴다.
        let preceding_host_tail_is_free = original_control_frame.is_some_and(|placement| {
            let Some(PageItem::Table {
                para_index: previous_index,
                control_index: previous_control,
            }) = st.current_items.as_slice().first()
            else {
                return false;
            };
            if st.current_items.len() != 1
                || !st.profile.hwp5_stored_pagination_layout()
                || st.profile.session_edited()
                || st.current_zone_y_offset.abs() > 0.5
                || *previous_index + 1 != para_idx
            {
                return false;
            }
            let Some(previous) = paragraphs_all.get(*previous_index) else {
                return false;
            };
            let Some(Control::Table(previous_table)) = previous.controls.get(*previous_control)
            else {
                return false;
            };
            let Some(previous_line) = previous
                .line_segs
                .first()
                .filter(|line| !is_synthetic_line_seg(line))
            else {
                return false;
            };
            let Some(current_line) = para
                .line_segs
                .first()
                .filter(|line| !is_synthetic_line_seg(line))
            else {
                return false;
            };
            if previous.text.trim().is_empty()
                && previous.controls.len() == 1
                && previous_table.common.flow_with_text
                && !previous_table.common.allow_overlap
                && !previous_table.common.treat_as_char
                && is_para_topbottom_float(&previous_table.common)
                && previous_line.line_spacing > 0
                && previous_line.vertical_pos > current_line.vertical_pos
                && previous_table.common.vertical_offset == 0
                && previous_table.common.height <= i32::MAX as u32
            {
                let tail = hwpunit_to_px(previous_line.line_spacing, self.dpi);
                let saved_painted_end =
                    hwpunit_to_px(previous_table.common.height as i32, self.dpi)
                        + hwpunit_to_px(previous_table.outer_margin_top as i32, self.dpi);
                (st.current_height - tail - saved_painted_end).abs() <= 0.5
                    && placement.table_top >= st.current_height - tail
                    && placement.table_top < st.current_height
                    && placement.occupied_bottom <= available
            } else {
                false
            }
        });
        let precedes_reserved_table_flow = original_control_frame.is_some_and(|placement| {
            let preceding_text_clears = st.current_items.iter().all(|item| {
                let (previous_index, end_line) = match item {
                    PageItem::FullParagraph { para_index } => (
                        *para_index,
                        paragraphs_all
                            .get(*para_index)
                            .map_or(0, |previous| previous.line_segs.len()),
                    ),
                    PageItem::PartialParagraph {
                        para_index,
                        end_line,
                        ..
                    } => (*para_index, *end_line),
                    _ => return true,
                };
                let Some(previous) = paragraphs_all.get(previous_index) else {
                    return false;
                };
                !para_has_non_whitespace_text(previous)
                    || st
                        .paragraph_fragment_content_bottoms
                        .get(&(previous_index, end_line))
                        .is_some_and(|bounds| bounds.content_bottom <= placement.table_top)
            });
            // 저장 원점과 흐름 커서가 같은 자리면 역전이 아니다. 더한 순서가 다른 두 값은
            // 1 HWPUNIT 안에서 어긋날 수 있다.
            placement.table_top + self.dpi / 7200.0 < st.current_height
                && !preceding_host_tail_is_free
                && table.common.flow_with_text
                && !table.common.allow_overlap
                && st.current_items.iter().enumerate().any(|(position, item)| {
                    let (PageItem::Table {
                        para_index,
                        control_index,
                    }
                    | PageItem::PartialTable {
                        para_index,
                        control_index,
                        ..
                    }) = item
                    else {
                        return false;
                    };
                    // 흐름 커서에는 표 뒤의 글줄·간격도 포함된다. 이미 확정한
                    // 표의 점유 끝을 넘는 저장 원점은 앞 표와 충돌하지 않는다.
                    // 배치 계획이 없는 표는 기존의 보수적인 이월 판정을 유지한다.
                    // 앞 표 아래에 놓인 글이 모두 저장 원점 위에서 끝났으면 그 글보다 위에 있는
                    // 표(배치 계획이 없는 이어받은 조각 포함)도 저장 원점과 만나지 않는다.
                    let text_below_clears = preceding_text_clears
                        && st.current_items[position + 1..].iter().any(|below| {
                            let (PageItem::FullParagraph { para_index: below }
                            | PageItem::PartialParagraph {
                                para_index: below, ..
                            }) = below
                            else {
                                return false;
                            };
                            *below > *para_index
                                && paragraphs_all
                                    .get(*below)
                                    .is_some_and(para_has_non_whitespace_text)
                        });
                    *para_index != para_idx
                        && !text_below_clears
                        && !(preceding_text_clears
                            && st
                                .paragraph_float_placements
                                .get(&(*para_index, *control_index))
                                .is_some_and(|previous| {
                                    previous.occupied_bottom <= placement.table_top
                                }))
                        && (paragraphs_all
                            .get(*para_index)
                            .and_then(|host| host.controls.get(*control_index))
                            .is_some_and(|control| {
                                matches!(control, Control::Table(previous)
                                    if is_para_topbottom_float(&previous.common)
                                        && previous.common.flow_with_text
                                        && !previous.common.allow_overlap)
                            })
                            || stored_frame_inside_tac_host_line(
                                paragraphs_all.get(*para_index),
                                *control_index,
                                para,
                            ))
                })
        });
        // 전체 실측 상자가 저장 후속 줄을 새 쪽 원점에서 정확히 닫으면,
        // 앞 내용이 표인지 일반 본문인지와 관계없이 같은 쪽 전이를 적용한다.
        // 단순 되감김이나 첫 조각 선언은 이 공통 조회 결과를 만들지 못한다.
        let complete_source_frame_restarts_page = next_rewinds_after_table
            && st.current_height > 0.5
            && !st.current_items.is_empty()
            && original_control_frame.is_some_and(|placement| {
                placement.anchor_y == 0.0
                    && placement.stored_successor_line_origin == Some(placement.occupied_bottom)
            });
        // 쪽을 여는 표와 그 아래 host 줄이 원본에서 닫혔는데 앞 내용 뒤에 표가 들어가지 않으면,
        // 행 스캐너로 넘기기 전에 쪽을 넘겨 새 쪽에서 같은 프레임을 조회한다.
        let opening_host_frame_restarts_page = original_control_frame.is_none()
            && st.current_height + ft.effective_height > available
            && self.stored_opening_host_frame_restarts_page(
                st,
                paragraphs_all,
                para_idx,
                ctrl_idx,
                table,
                ft.effective_height,
            );
        if complete_source_frame_restarts_page
            || precedes_reserved_table_flow
            || opening_host_frame_restarts_page
        {
            st.advance_column_or_new_page();
            original_control_frame = self.query_original_control_table_frame(
                st,
                paragraphs_all,
                para_idx,
                ctrl_idx,
                table,
                ft.effective_height,
                fmt.spacing_before,
                styles,
            );
            crate::renderer::typeset::stored_reset_ownership::record_consumed_prefix_origin(
                st,
                paragraphs_all,
                para_idx,
                original_control_frame,
            );
        }
        // 유효 전체 저장 프레임은 실제 각주 경계로 수용 여부를 확인한다.
        // 안전 여유 때문에 원점을 버리고 표를 위로 당기는 폴백으로 바꾸지 않는다.
        let actual_footnote_boundary =
            (st.base_available_height() - total_footnote - st.current_zone_y_offset).max(0.0);
        let closed_source_frame_key = (
            st.pages.len(),
            st.current_column,
            st.current_zone_y_offset.to_bits(),
        );

        let super::whole_fit::WholeFit {
            para_has_stored_line_seg,
            fits_after_overlay_shapes,
            stored_rewinding_rowbreak_uses_painted_row_footprint,
            whole_fit_table_total,
            hwpx_noninline_tac_measured_fit,
            declared_table_whole_fits,
            saved_table_source_frame,
            closed_source_frame_placement,
        } = self.query_whole_table_fit(
            st,
            input,
            super::whole_fit::WholeFitInput {
                next_starts_new_page,
                next_rewinds_after_table,
                host_spacing_total,
                table_total,
                available,
                declared_object_total,
                single_row_object_declared_fits_current,
            },
        );
        let closed_source_frame_placement = closed_source_frame_placement
            .filter(|_| !anchor_moved_below_stored_line && !stored_break_already_passed);
        if let Some((source_top, _)) = saved_table_source_frame {
            st.align_flow_to(source_top);
            placement_para_start_height = source_top;
        }
        if host_line_trails_float_stack {
            // [#2813] 앵커 줄 아이템을 float 스택 뒤로 이연(한글 문서순) —
            // 스택 첫 표 배치 전에 걸려야 렌더 순서가 표→줄로 나온다.
            st.defer_host_line(Some(para_idx));
        }
        // 호스트 줄을 앞 쪽에 두고 넘어온 표 묶음은 새 쪽 위에서 바깥 상자끼리 쌓인다.
        let relocated_stack_placement = self
            .stored_relocated_stack_start(st, paragraphs_all, para_idx, table)
            .and_then(|start| {
                // 이 단이 묶음의 앞 표들로만 채워졌을 때만 저장 원점과 같은 자리다.
                let above = (start..para_idx)
                    .flat_map(|host| {
                        (0..paragraphs_all[host].controls.len()).map(move |control| (host, control))
                    })
                    .chain((0..ctrl_idx).map(|control| (para_idx, control)));
                let stacked = st
                    .current_items
                    .iter()
                    .map(|item| match item {
                        PageItem::Table {
                            para_index,
                            control_index,
                        } => Some((*para_index, *control_index)),
                        _ => None,
                    })
                    .eq(above.map(Some));
                if !stacked || (st.current_items.is_empty() && st.current_height > 0.5) {
                    return None;
                }
                // 호스트의 공백 줄은 앞 쪽 사다리의 것이다. 새 쪽에서 표 뒤 글줄로 다시 내지 않는다.
                st.mark_pre_emitted_host(para_idx);
                let table_top =
                    st.current_height + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi);
                Some(crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: st.current_height,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top,
                    occupied_bottom: table_top
                        + ft.effective_height
                        + hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi),
                })
            });
        let captioned_column_placement = self
            .query_captioned_column_rowbreak_placement(
                st,
                para,
                table,
                host_spacing_before,
                ft.effective_height,
                false,
            )
            .filter(|_| relocated_stack_placement.is_none());
        let consumed_whole_anchor = self
            .query_stored_whole_flow_anchor(
                st,
                para_idx,
                ctrl_idx,
                para,
                table,
                ft.effective_height,
            )
            .or(relocated_stack_placement);
        // [#7687] 빈 공동 앵커 host 의 자리차지 표도 글이 있는 host 와 같은 visible float
        // 배치를 탄다. 그 배치는 표 원점에 바깥 위 여백을, 흐름 끝·배제 띠 끝에 바깥 아래
        // 여백을 스스로 더하므로 여기서는 표 상자 높이만 넘긴다.
        let coanchored_visible_float = is_para_topbottom_float(&table.common)
            && crate::renderer::float_placement::is_textless_coanchored_float_host(para);
        let whole_placement_height = if let Some(placement) = closed_source_frame_placement
            .or(captioned_column_placement)
            .or(consumed_whole_anchor)
        {
            placement.occupied_bottom - st.current_height
        } else if let Some((source_top, source_bottom)) = saved_table_source_frame {
            source_bottom - source_top
        } else if is_para_topbottom_float(&table.common)
            && (para_has_non_whitespace_text(para)
                || coanchored_visible_float
                || crate::renderer::float_placement::whitespace_host_line_below_float(para)
                || hwpx_noninline_tac_measured_fit)
        {
            ft.effective_height
        } else {
            table_total
        };
        // 같은 저장 단의 첫 줄 원점은 글줄과 표가 함께 소비한다.
        // 단을 여는 완전한 TAC 표도 저장 프레임이며, 재조판/분할 원점과 섞지 않는다.
        let mut source_table_before_line = None;
        let source_host_frame = (st.col_count == 1
            && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && (!st.vpos_ladder_dirty
                || st.current_items.first().is_some_and(|item| {
                    matches!(item, PageItem::FullParagraph { para_index }
                        if st.stored_column_top_spacings.contains_key(para_index))
                }))
            && (!st.profile.session_edited() || fmt.computed_host_lines.is_none()))
        .then(|| {
            let first = match st.current_items.first()? {
                PageItem::FullParagraph { para_index } => *para_index,
                PageItem::Table {
                    para_index,
                    control_index,
                } => {
                    let first_para = paragraphs_all.get(*para_index)?;
                    let Control::Table(first_table) = first_para.controls.get(*control_index)?
                    else {
                        return None;
                    };
                    let accepted_float_frame = st
                        .paragraph_float_placements
                        .get(&(*para_index, *control_index))
                        .is_some_and(|placement| {
                            placement.flow
                                == crate::renderer::float_placement::ParagraphFloatFlow::Exclusion
                                && paragraphs_all
                                    .get(*para_index + 1)
                                    .and_then(|next| next.line_segs.first())
                                    .is_some_and(|next| {
                                        let source_end = st.vpos_col_anchor
                                            + hwpunit_to_px(next.vertical_pos, self.dpi);
                                        (placement.occupied_bottom - source_end).abs()
                                            <= self.dpi / 7200.0
                                    })
                        })
                        && crate::renderer::layout::stored_first_margin_is_page_relative(
                            first_para,
                            paragraphs_all.get(*para_index + 1),
                            styles,
                            self.dpi,
                        );
                    if first_para.line_segs.len() != 1
                        || (!first_table.common.treat_as_char && !accepted_float_frame)
                    {
                        return None;
                    }
                    *para_index
                }
                _ => return None,
            };
            let chain = paragraphs_all.get(first..=para_idx)?;
            let mut source_pictures = st.current_items.iter().filter_map(|item| match item {
                PageItem::Shape { para_index, control_index } => Some((*para_index, *control_index)),
                _ => None,
            });
            let primary_picture = source_pictures.next();
            // 저장 줄과 완전한 빈 호스트 표 상자가 닫힐 때는, 이미 위에서
            // 끝난 그림이 같은 단의 저장 좌표계를 무효화하지 않는다.
            let saved_picture_prefix = primary_picture.is_some()
                && st.profile.hwp5_stored_pagination_layout()
                && !st.profile.session_edited()
                && !st.vpos_ladder_dirty
                && !self.render_normalization.table_text_reflowed(table);
            let saved_table_top = saved_picture_prefix
                .then(|| {
                    let host = para.line_segs.first()?;
                    crate::renderer::float_placement::ParagraphFloatPlacement::from_empty_stored_ladder_host(
                        para,
                        paragraphs_all.get(para_idx + 1)?,
                        table,
                        hwpunit_to_px(host.vertical_pos, self.dpi) - fmt.spacing_before,
                        fmt.spacing_before,
                        ft.effective_height,
                        false,
                        self.dpi,
                    )
                    .map(|frame| i64::from(crate::renderer::px_to_hwpunit(frame.anchor_y, self.dpi)))
                })
                .flatten();
            let body_top = st.inline_flow_column().y;
            let saved_before_line = (saved_picture_prefix
                && !para.text.is_empty()
                && para.text.trim().is_empty()
                && source_pictures.next().is_none()
                && st.vpos_page_base == Some(0)
                && st.vpos_col_anchor == 0.0
                && st.vpos_rejected_gap_hu == 0
                && ft.table_footnotes.is_empty())
            .then(|| {
                let (picture_owner, control) = primary_picture?;
                if !(first..para_idx).contains(&picture_owner) {
                    return None;
                }
                let picture_bottom = crate::renderer::stored_page_origin::stored_picture_bottom_in_body_hu(
                    paragraphs_all.get(picture_owner)?, control, styles, body_top, self.dpi,
                )?;
                let prev = paragraphs_all.get(para_idx.checked_sub(1)?)?;
                let prev_style = styles.para_styles.get(prev.para_shape_id as usize)?;
                let prev_bottom = i64::from(crate::renderer::composer::paragraph_flow_end(prev)?)
                    + i64::from(crate::renderer::px_to_hwpunit(prev_style.spacing_after, self.dpi));
                super::host_placement::saved_table_before_whitespace_line(
                    para, paragraphs_all.get(para_idx + 1)?, table, picture_bottom.max(prev_bottom),
                    ft.effective_height, styles, self.dpi,
                )
                .filter(|frame| {
                    frame.stored_successor_line_origin.is_some_and(|next| next <= available)
                        && frame.occupied_bottom + 0.5 >= st.current_height
                })
            })
            .flatten();
            let paper_picture_closes_first_line = saved_table_top.is_some()
                && first == primary_picture.map_or(usize::MAX, |(owner, _)| owner)
                && crate::renderer::stored_page_origin::stored_first_paper_picture_is_page_relative(
                    chain.first()?, chain.get(1), styles, body_top, self.dpi,
                );
            // A continuous saved ladder can start after a page break. Its
            // certified column frame owns the retained first-line before-space;
            // zero is only the special case of a page-relative source ladder.
            let frame_origin = if paper_picture_closes_first_line {
                0
            } else if let Some(frame) = st.stored_column_top_spacings.get(&first) {
                frame.source_origin_hu
            } else if chain.first()?.line_segs.first()?.vertical_pos == 0
                || crate::renderer::layout::stored_first_margin_is_page_relative(
                    chain.first()?,
                    chain.get(1),
                    styles,
                    self.dpi,
                )
            {
                0
            } else {
                return None;
            };
            if st.current_items.iter().any(|item| match item {
                PageItem::PartialTable { .. } => true,
                PageItem::Shape { para_index, control_index } => {
                    frame_origin != 0
                        || (saved_before_line.is_none() && !saved_table_top.is_some_and(|top| {
                            paragraphs_all.get(*para_index).is_some_and(|host| {
                                (first..para_idx).contains(para_index)
                                    && crate::renderer::stored_page_origin::stored_picture_bottom_in_body_hu(
                                        host, *control_index, styles, body_top, self.dpi,
                                    )
                                    .is_some_and(|bottom| bottom <= top)
                            })
                        }))
                }
                _ => false,
            }) {
                return None;
            }
            let mut previous = None;
            for (host_index, host) in chain.iter().enumerate() {
                if host.stored_text_partition_is_dirty() || host.line_segs.is_empty() {
                    return None;
                }
                // 다른 문단의 편집은 이 단의 유효한 원본 프레임을 폐기하지 않는다.
                if st.profile.session_edited()
                    && (!crate::renderer::float_placement::stored_line_origins_are_current(host)
                        || host.controls.iter().any(|control| matches!(control,
                            Control::Table(source_table)
                            if self.render_normalization.table_text_reflowed(source_table)
                                || !crate::renderer::float_placement::stored_plain_table_source_is_current(source_table))))
                {
                    return None;
                }
                for line in &host.line_segs {
                    if is_synthetic_line_seg(line)
                        || previous.is_some_and(|(vpos, column_start, previous_host)| {
                            line.vertical_pos < vpos
                                || (line.vertical_pos == vpos
                                    && (previous_host != host_index
                                        || line.column_start == column_start))
                        })
                    {
                        return None;
                    }
                    // 같은 원점은 같은 문단의 수평 분할 줄에서만 연속이다.
                    // 문단마다 0으로 리셋한 생성본은 단 전체의 저장 사다리가 아니다.
                    previous = Some((line.vertical_pos, line.column_start, host_index));
                }
            }
            // 흐름을 차지하는 표 본체는 호스트 문단 상단(앞 문단의 저장 흐름 끝)과 다음 문단
            // 첫 줄 사이에 놓인다. 한컴 저장본은 앵커 줄을 표 위에 두든 아래에 두든 이 사이를
            // 표 높이 이상 띄운다. 편집 재계산(`recalculate_section_vpos`)은 표 호스트를 한 줄
            // 높이로만 이으므로, 그보다 좁은 사다리는 저장 프레임이 아니다.
            let mut host_top = 0;
            for pair in chain.windows(2) {
                let (host, next) = (&pair[0], &pair[1]);
                let room = i64::from(next.line_segs.first()?.vertical_pos)
                    - i64::from(host_top.min(host.line_segs.first()?.vertical_pos));
                if host.controls.iter().any(|control| {
                    matches!(control, Control::Table(table)
                        if is_para_topbottom_float(&table.common)
                            && table.common.vert_align == crate::model::shape::VertAlign::Top
                            && signed_hwpunit(table.common.vertical_offset) >= 0
                            && room < i64::from(table.common.height))
                }) {
                    return None;
                }
                host_top = crate::renderer::composer::paragraph_flow_end(host)?;
            }
            if frame_origin == 0 {
                source_table_before_line = saved_before_line;
            }
            Some((
                first,
                st.vpos_col_anchor
                    + hwpunit_to_px(
                        para.line_segs
                            .first()?
                            .vertical_pos
                            .checked_sub(frame_origin.checked_add(st.vpos_rejected_gap_hu)?)?,
                        self.dpi,
                    ),
            ))
        })
        .flatten();
        let source_host_origin = source_host_frame.map(|(_, origin)| origin);
        // 글줄은 구성 결과와 저장 줄이 같을 때만 이 원점을 소비한다.
        // 글줄이 없는 개체 앵커는 아래에서 같은 저장 프레임 원점을 직접 쓴다.
        let source_text_origin = source_host_origin.filter(|_| {
            fmt.computed_host_lines.is_none() && fmt.line_heights.len() == para.line_segs.len()
        });
        let unconstrained_host_placement = para_has_non_whitespace_text(para)
            .then(|| {
                let para_text_origin = placement_para_start_height
                    + if placement_para_start_height > 0.0 {
                        fmt.spacing_before
                    } else {
                        0.0
                    };
                let text_origin = source_text_origin.unwrap_or(para_text_origin);
                // [#8156] 문단 기준 세로 오프셋은 문단 원점에서 잰다. 같은 문단의 앞
                // 자리차지 표가 흐름을 소비하면 저장 첫 줄은 그 띠 아래로 밀려 저장된다.
                // 글줄은 그 저장 원점을 따르지만, 표 앵커는 앞 표와 같은 문단 원점을 쓴다.
                let anchor_text_origin = if has_preceding_coanchored_float {
                    para_text_origin
                } else {
                    text_origin
                };
                let paragraph_top_proof = (fmt.computed_host_lines.is_none()
                    && !has_preceding_coanchored_float
                    && placement_para_start_height > 0.0)
                    .then(|| {
                        stored_successor_proves_paragraph_top_offset(
                            para,
                            paragraphs_all.get(para_idx + 1),
                            table,
                            fmt.spacing_before,
                            styles,
                            self.dpi,
                        )
                    })
                    .flatten();
                if let Some(lines) = &fmt.computed_host_lines {
                    crate::renderer::float_placement::ParagraphFloatPlacement::from_computed_host(
                        para,
                        table,
                        ctrl_idx,
                        text_origin,
                        lines,
                        whole_placement_height,
                        self.dpi,
                    )
                    .or_else(|| {
                        crate::renderer::float_placement::ParagraphFloatPlacement::from_computed_head_host(
                        para,
                        table,
                        ctrl_idx,
                        if has_preceding_coanchored_float && para.line_segs.is_empty() {
                            // 앞 표와 같은 글 앞 앵커는 문단 흐름 원점을 공유한다.
                            // 문단 앞 간격은 형제 표마다 다시 적용하지 않는다.
                            placement_para_start_height
                        } else {
                            text_origin
                        },
                        lines,
                        whole_placement_height,
                        self.dpi,
                    )
                    .filter(|placement| {
                        // 글 앞의 형제 표는 같은 문단 원점을 공유하고 뒤 글줄은
                        // 모든 표의 점유를 소비한다. 첫 표만 독립 흐름으로 확정하면
                        // 뒤 표 원점에 문단 앞 간격이 더해지고 글이 표 사이에 남는다.
                        // 글 뒤 형제의 CoanchoredTable 소유는 그대로 유지한다.
                        !(input.is_first_placed
                            && para.line_segs.is_empty()
                            && placement.flow == crate::renderer::float_placement::ParagraphFloatFlow::CoanchoredTable)
                    })
                    })
                } else {
                    crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_host(
                        para,
                        table,
                        ctrl_idx,
                        // 저장 사다리가 표 바깥 상자를 문단 앞 간격 앞의 문단 위끝에서 잰 자리로
                        // 증언하면 그 원점을 쓴다. 07612 66쪽 문단 386: 첫 줄 19916 − 앞 간격 1200
                        // + 오프셋 4076 + 바깥 285 + 표 21920 + 바깥 285 = 다음 문단 45282
                        // (한/글 2020 Print 표 위끝도 같은 자리). 증언이 없으면 종전처럼 글줄
                        // 위끝에서 잰다(03575 28쪽 문단 313 등).
                        // 문단 기준 오프셋은 제어문자가 놓인 앵커 줄에서 잰다. 앵커 줄이 첫 줄이면
                        // 그 줄 상자는 문단 앞 간격을 포함한 문단 위끝에서 시작한다(성북구
                        // 자원순환집행계획 64·84·147쪽: 한 줄 host, 한/글 2020 Print 표가 앞 간격만큼
                        // 위). 앞 줄이 있는 앵커 줄은 그 줄 위끝이다(issue6718 27469 4쪽 문단 23:
                        // 셋째 줄 앵커, 문단 위끝으로 재면 한/글보다 위).
                        if paragraph_top_proof.is_some()
                            || (!has_preceding_coanchored_float
                                && placement_para_start_height > 0.0
                                && fmt.spacing_before > 0.0
                                && crate::renderer::layout::control_line_seg_index(para, ctrl_idx)
                                    == Some(0))
                        {
                            anchor_text_origin - fmt.spacing_before
                        } else {
                            anchor_text_origin
                        },
                        whole_placement_height,
                        self.dpi,
                    )
                    .map(|mut placement| {
                        // 다음 문단 첫 줄이 바깥 상자 아래끝에서 시작한다는 증언은 그 끝을
                        // 후속 줄 원점으로 넘긴다. 호스트 뒤 간격과 다음 문단 앞 간격을 그
                        // 끝 아래에 다시 더하지 않는다(성북구 자원순환집행계획 147쪽 문단
                        // 1379 → 1380: 저장 40969 = 표 바깥 아래끝, 한/글 2020 Print 같은 자리).
                        // 통째로 이 단에 들어갈 때만이다. 나뉘는 표의 바깥 아래끝은 이 단의
                        // 좌표가 아니다(85쪽 문단 707: 84쪽에서 시작해 85쪽으로 이어진다).
                        if paragraph_top_proof == Some(true)
                            && placement.occupied_bottom <= st.available_height() + 0.5
                        {
                            placement.stored_successor_line_origin = Some(placement.occupied_bottom);
                        }
                        placement
                    })
                    .or_else(|| {
                        crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_head_host(
                            para,
                            table,
                            ctrl_idx,
                            if has_preceding_coanchored_float {
                                placement_para_start_height
                            } else {
                                source_text_origin.map_or(placement_para_start_height, |origin| {
                                    origin - if placement_para_start_height > 0.0 { fmt.spacing_before } else { 0.0 }
                                })
                            },
                            whole_placement_height,
                            self.dpi,
                        )
                    })
                    .or_else(|| {
                        // 한 개의 표가 글 중간에 있어도 모든 저장 호스트 줄이 표 앞에
                        // 놓이면 중첩 표와 동일한 앵커를 쓴다.
                        if st.profile.session_edited()
                            || !(st.profile.hwpx_stored_layout()
                                || st.profile.hwp5_stored_pagination_layout())
                            || has_preceding_coanchored_float
                            || para.controls.iter().filter(|control| {
                                matches!(control, Control::Table(_))
                            }).count() != 1
                        {
                            return None;
                        }
                        crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_inner_host(
                            para, table, ctrl_idx, source_text_origin?,
                            whole_placement_height, self.dpi,
                        )
                    })
                    .map(|mut placement| {
                        placement.stored_host_origin = source_text_origin;
                        placement
                    })
                }
            })
            .flatten()
            .map(|placement| {
                // 글 앞 제어문자는 마지막 글줄의 남은 폭을 소유하지 않는다.
                // 글 끝 제어문자만 그 폭으로 표를 후행 흐름 상자로 바꿀 수 있다.
                let placement = if para.control_text_positions().get(ctrl_idx).copied()
                    == Some(para.text.chars().count())
                {
                    placement.with_tail_line_space(fmt.tail_line_remaining_width, table, self.dpi)
                } else {
                    placement
                };
                let placement = stored_successor_at_float_bottom(
                    placement,
                    para,
                    paragraphs_all.get(para_idx + 1..).unwrap_or(&[]),
                    table,
                    // 쪽 맨 위 호스트의 첫 저장 줄은 쪽 기준 좌표다(성북구 148쪽 문단 1388:
                    // vpos 500HU, 한/글 2020 Print 제목 줄도 본문 위 + 6.7px).
                    if placement_para_start_height > 0.0 {
                        placement_para_start_height + fmt.spacing_before
                    } else {
                        para.line_segs
                            .first()
                            .map_or(0.0, |line| hwpunit_to_px(line.vertical_pos.max(0), self.dpi))
                    },
                    st.available_height(),
                    self.dpi,
                );
                if placement.stored_host_origin.is_some() {
                    return placement;
                }
                // 저장 사다리는 현재 단에서 입증된 원점만 사용한다.
                // 추정0이나 이미 그린 노드로 복원한 기준은 사용하지 않는다.
                let frame = (para.line_segs.len() == 1
                    && para.controls.len() == 1
                    && st.col_count == 1
                    && !st.vpos_ladder_dirty
                    && !st.profile.session_edited()
                    && fmt.computed_host_lines.is_none())
                .then(|| {
                    let PageItem::FullParagraph { para_index: first } = st.current_items.first()?
                    else {
                        return None;
                    };
                    let chain = paragraphs_all.get(*first..=para_idx)?;
                    let mut previous = None;
                    for host in chain {
                        if host.stored_text_partition_is_dirty() || host.line_segs.is_empty() {
                            return None;
                        }
                        for line in &host.line_segs {
                            if is_synthetic_line_seg(line)
                                || previous.is_some_and(|vpos| line.vertical_pos < vpos)
                            {
                                return None;
                            }
                            previous = Some(line.vertical_pos);
                        }
                    }
                    // 이어받은 조각에는 이 프레임의 완전한 문단 원점이 없다.
                    if st.current_items.iter().any(|item| {
                        matches!(item, PageItem::PartialTable { .. } | PageItem::Shape { .. })
                    }) {
                        return None;
                    }
                    Some(chain.first()?.line_segs.first()?.vertical_pos)
                })
                .flatten();
                match (frame, paragraphs_all.get(para_idx + 1)) {
                    (Some(base), Some(next)) => placement.with_stored_band_origin(
                        para,
                        next,
                        base,
                        st.vpos_col_anchor,
                        self.dpi,
                    ),
                    _ => placement,
                }
            })
            .or_else(|| {
                // 저장 형식과 무관하게 같은 저장 줄 등식이 표 앞 띠의 소유를 증언한다. HWP5 에서
                // 통째로 드는 표는 틈의 본문을 받는 흐름(#8859)이 같은 띠를 이미 소유하므로,
                // 첫 조각의 예산이 띠를 빼야 하는 나뉘는 표에만 쓴다.
                let splits_here = placement_para_start_height
                    + hwpunit_to_px(
                        crate::renderer::float_placement::signed_hwpunit(
                            table.common.vertical_offset,
                        ),
                        self.dpi,
                    )
                    + whole_placement_height
                    > st.available_height() + 0.5;
                if st.profile.session_edited()
                    || !(st.profile.hwpx_stored_layout()
                        || (st.profile.hwp5_stored_pagination_layout() && splits_here))
                    || self.render_normalization.table_text_reflowed(table)
                {
                    return None;
                }
                use crate::renderer::float_placement::ParagraphFloatPlacement;
                if !ParagraphFloatPlacement::stored_empty_offset_host_owns_line(
                    para, table, ctrl_idx, paragraphs_all.get(para_idx + 1)?,
                ) {
                    return None;
                }
                let origin = source_text_origin?;
                let mut placement = ParagraphFloatPlacement::from_empty_stored_offset_host(
                    para, table, ctrl_idx, origin, whole_placement_height, self.dpi,
                )?;
                placement.stored_host_origin = Some(origin);
                Some(placement)
            })
            .or_else(|| {
                if !st.profile.hwp5_stored_pagination_layout()
                    || st.profile.session_edited()
                    || st.col_count != 1
                    || st.vpos_ladder_dirty
                    || !st.vpos_page_base_stored
                    || self.render_normalization.table_text_reflowed(table)
                {
                    return None;
                }
                let previous_index = para_idx.checked_sub(1)?;
                if !matches!(st.current_items.last(), Some(PageItem::FullParagraph { para_index })
                    if *para_index == previous_index)
                {
                    return None;
                }
                crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_empty_host_after_line(
                    paragraphs_all.get(previous_index)?,
                    para,
                    table,
                    styles,
                    st.vpos_page_base?,
                    st.vpos_col_anchor,
                    st.current_height,
                    ft.effective_height,
                    self.dpi,
                )
            });
        // 저장 줄 없는 문단과 계산 줄은 같은 format 결과를 소비한다. 뒤의
        // 저장 호스트 복원 경로가 계산한 빈 줄 높이를 덮어쓰지 않게 한다.
        let unconstrained_host_placement = super::computed_host_frame::resolve(
            input,
            placement_para_start_height,
            st.available_height(),
            self.dpi,
        )
        .or(source_table_before_line)
        .or(unconstrained_host_placement);
        // 줄 나눔 뒤 줄에 앵커된 글자 없는 host 의 표는 앵커 줄 자리(앞 줄들의 끝)에서
        // 시작한다. 앞 줄은 글자가 없어도 자기 줄 높이와 줄간격을 점유한다.
        let unconstrained_host_placement = unconstrained_host_placement.or_else(|| {
            if !st.profile.hwp5_stored_pagination_layout()
                || st.profile.session_edited()
                || self.render_normalization.table_text_reflowed(table)
            {
                return None;
            }
            let lead = crate::renderer::stored_float_anchor::stored_line_break_lead_offset_hu(
                para, table, ctrl_idx,
            )?;
            let table_top = st.current_height
                + host_spacing_before
                + hwpunit_to_px(lead, self.dpi)
                + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi);
            Some(crate::renderer::float_placement::ParagraphFloatPlacement {
                flow: crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost,
                anchor_y: st.current_height,
                stored_host_origin: None,
                stored_successor_line_origin: None,
                table_left: None,
                table_top,
                occupied_bottom: table_top
                    + ft.effective_height
                    + hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi)
                    + fmt.spacing_after,
            })
        });
        // 첫 줄을 채운 글자처럼 취급 표 뒤, 둘째 줄에 걸린 표는 그 줄의 자연 위끝에서 오프셋을 잰다.
        // 흐름 커서는 이미 첫 줄을 지났으므로 첫 줄에 놓인 표의 자리를 원점으로 쓴다.
        let unconstrained_host_placement = unconstrained_host_placement.or_else(|| {
            if !st.profile.hwp5_stored_pagination_layout()
                || st.profile.session_edited()
                || self.render_normalization.table_text_reflowed(table)
                || !matches!(st.current_items.last(), Some(PageItem::Table { para_index, control_index: 0 })
                    if *para_index == para_idx)
            {
                return None;
            }
            let lead = crate::renderer::float_placement::stored_float_line_top_below_inline_table(
                para, table,
            )?;
            // 첫 줄이 이 단에 온전히 놓였을 때만 문단 시작을 원점으로 쓴다.
            let origin = para_start_height;
            if origin + hwpunit_to_px(lead, self.dpi) > st.current_height + 1.0 {
                return None;
            }
            let table_top = origin
                + hwpunit_to_px(lead, self.dpi)
                + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi)
                + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi);
            Some(crate::renderer::float_placement::ParagraphFloatPlacement {
                flow: crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost,
                anchor_y: origin,
                stored_host_origin: None,
                stored_successor_line_origin: None,
                table_left: None,
                table_top,
                occupied_bottom: table_top
                    + ft.effective_height
                    + hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi)
                    + fmt.spacing_after,
            })
        });
        let unconstrained_host_placement = unconstrained_host_placement
            .or_else(|| {
                // 공백 호스트 줄도 표 뒤에서 자기 줄 상자를 점유할 수 있다.
                // 앞·현재·뒤 저장 줄이 닫는 같은 프레임을 중첩 셀과 공유한다.
                let (frame_start, origin) = source_host_frame?;
                let mut placement =
                    crate::renderer::float_placement::stored_table_before_host_frame(
                        paragraphs_all.get(frame_start..)?,
                        para_idx.checked_sub(frame_start)?,
                        table,
                        ctrl_idx,
                        origin - fmt.spacing_before,
                        ft.effective_height,
                        styles,
                        self.dpi,
                    )?;
                // 이 전체 프레임은 뒤 호스트 줄까지 현재 단에 들어갈 때만 쓴다.
                // 부분 조각의 컷·줄 소유를 전체 선언 상자로 대신하지 않는다.
                let host_end = placement.occupied_bottom
                    + fmt.line_advances_sum(0..fmt.line_count())
                    + fmt.spacing_after;
                if host_end > available {
                    return None;
                }
                placement.stored_host_origin = Some(placement.occupied_bottom);
                Some(placement)
            })
            .or_else(|| {
                // 새 쪽을 여는 빈 호스트의 표는 앞 줄이 없어도 표 끝과 자기 줄·뒤 줄이 프레임을 닫는다.
                if st.col_count != 1
                    || !st.current_items.is_empty()
                    || st.current_height > 0.5
                    || st.current_endnote_flow
                    || st.profile.session_edited()
                    || !st.profile.hwp5_stored_pagination_layout()
                    || self.render_normalization.table_text_reflowed(table)
                    || fmt.computed_host_lines.is_some()
                {
                    return None;
                }
                let mut placement =
                    crate::renderer::float_placement::stored_opening_table_before_blank_host_frame(
                        para,
                        paragraphs_all.get(para_idx + 1)?,
                        table,
                        ctrl_idx,
                        ft.effective_height,
                        styles,
                        self.dpi,
                    )?;
                let end = placement.occupied_bottom
                    + fmt.line_advances_sum(0..fmt.line_count())
                    + fmt.spacing_after;
                if end > available {
                    return None;
                }
                // 빈 호스트 줄은 표 아래에서 한 번 나아간다. 후속 줄 원점은 뒤 문단 앞 간격 뒤다.
                let successor_before = paragraphs_all
                    .get(para_idx + 1)
                    .and_then(|next| styles.para_styles.get(next.para_shape_id as usize))
                    .map_or(0.0, |style| style.spacing_before.max(0.0));
                placement.stored_successor_line_origin = Some(end + successor_before);
                Some(placement)
            })
            .or_else(|| {
                // 단 앞의 독립 장식과 별개로, 실제 직전 글줄·표·뒤 글줄이
                // 닫는 로컬 프레임을 쓴다. 빈 호스트 줄도 표 뒤 공간을 점유한다.
                if st.col_count != 1
                    || st.vpos_ladder_dirty
                    || st.current_endnote_flow
                    || st.profile.session_edited()
                    || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                    || self.render_normalization.table_text_reflowed(table)
                    || fmt.computed_host_lines.is_some()
                {
                    return None;
                }
                let previous = para_idx.checked_sub(1)?;
                if !matches!(st.current_items.last(), Some(PageItem::FullParagraph { para_index })
                    if *para_index == previous)
                {
                    return None;
                }
                let outer = hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi)
                    + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi)
                    + ft.effective_height
                    + hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi);
                let closing_page = || {
                    // [#8481] 뒤 문단이 새 쪽에서 시작하면 host 줄이 프레임을 닫는다.
                    crate::renderer::float_placement::stored_table_before_page_closing_host_frame(
                        paragraphs_all.get(previous..)?, 1, table, ctrl_idx,
                        placement_para_start_height + outer, ft.effective_height, styles, self.dpi,
                    )
                };
                let between = crate::renderer::float_placement::stored_table_before_host_frame(
                    paragraphs_all.get(previous..)?, 1, table, ctrl_idx,
                    placement_para_start_height + outer, ft.effective_height, styles, self.dpi,
                );
                let closes_page = between.is_none();
                let mut placement = between.or_else(closing_page)?;
                let [host] = para.line_segs.as_slice() else { return None; };
                let end = placement.occupied_bottom
                    + hwpunit_to_px(host.line_height.checked_add(host.line_spacing)?, self.dpi)
                    + fmt.spacing_after;
                if end > available { return None; }
                placement.stored_host_origin = Some(placement.occupied_bottom);
                // [#8481] 후속 「줄」 원점은 뒤 문단 앞 간격 뒤다(위 프레임 등식이 `host 줄 끝 +
                // host 뒤 간격 + 뒤 문단 앞 간격 == 뒤 저장 줄` 을 확인했다). host 줄 끝을 줄
                // 원점으로 넘기면 소비 쪽(`stored_frame_successor_shared_spacing_px`)이 앞 간격을
                // 한 번 더 빼 뒤 줄이 그만큼 위로 간다(1613000-202500122 81쪽 소제목 16.7px).
                let successor_before = paragraphs_all
                    .get(para_idx + 1)
                    .and_then(|next| styles.para_styles.get(next.para_shape_id as usize))
                    .map_or(0.0, |style| style.spacing_before.max(0.0));
                // 쪽을 닫는 host 의 뒤 문단은 다음 쪽 사다리에 있다 — 이 쪽의 후속 줄이 아니다.
                placement.stored_successor_line_origin =
                    (!closes_page).then_some(end + successor_before);
                Some(placement)
            })
            .or_else(|| {
                // 저장 사다리가 빈 host 의 앞·뒤 간격과 줄 상자를 싣지 않았다고 증언하면
                // 그 상자로 수용·전진하고, 렌더도 같은 원점을 소비한다.
                ((st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                    && (!st.profile.session_edited()
                        || (fmt.computed_host_lines.is_none()
                            && crate::renderer::float_placement::stored_plain_table_source_is_current(table)
                            && paragraphs_all.get(para_idx + 1).is_some_and(|next| {
                                next.controls.is_empty()
                                    && [para, next].iter().all(|host| {
                                        host.line_segs.len() == 1
                                            && host.line_segs[0].vertical_pos >= 0
                                            && host.line_segs[0].line_height > 0
                                            && host.line_segs[0].line_spacing >= 0
                                            && host.source_line_seg_vertical_pos.as_ref().is_none_or(|source| {
                                                source.as_slice() == [host.line_segs[0].vertical_pos]
                                            })
                                    })
                            })))
                    && !st.vpos_ladder_dirty
                    && st.col_count == 1
                    && !self.render_normalization.table_text_reflowed(table))
                .then(|| {
                    crate::renderer::float_placement::ParagraphFloatPlacement::from_empty_stored_ladder_host(
                        para,
                        paragraphs_all.get(para_idx + 1)?,
                        table,
                        // 검증된 저장 단의 줄 원점은 앞 간격 뒤에 있다.
                        // 표 프레임은 그 간격 전 원점을 fit·점유·paint가 공유한다.
                        source_host_origin.map_or_else(
                            || {
                                placement_para_start_height
                                    - crate::renderer::spacing_before_absorbed_by_previous_band_px(
                                        para_idx
                                            .checked_sub(1)
                                            .and_then(|previous| paragraphs_all.get(previous)),
                                        para,
                                        fmt.spacing_before,
                                    )
                            },
                            |origin| origin - fmt.spacing_before,
                        ),
                        // 저장 vpos는 문단 앞 간격 뒤의 줄 원점이다. 표 바깥
                        // 여백을 빼면 같은 프레임을 다른 원점으로 인증하게 된다.
                        fmt.spacing_before,
                        (table_total - host_spacing_total).max(0.0),
                        // [#8149] 바로 앞 항목이 앞 문단(빈 host)의 자리차지 표 상자이고
                        // 커서가 그 끝에 있을 때만 이 host 의 앞 간격 흡수를 인정한다.
                        para_idx.checked_sub(1).is_some_and(|previous| {
                            matches!(st.current_items.last(),
                                Some(PageItem::Table { para_index, .. } | PageItem::PartialTable { para_index, .. })
                                    if *para_index == previous)
                                && paragraphs_all.get(previous).is_some_and(|host| {
                                    !para_has_visible_text(host)
                                        && host.controls.iter().any(|control| matches!(control,
                                            Control::Table(t) if is_para_topbottom_float(&t.common)))
                                })
                        }),
                        self.dpi,
                    )
                })
                .flatten()
            })
            .or_else(|| {
                // 공백 호스트 줄도 표 뒤에서 자기 줄 상자를 점유할 수 있다.
                // 앞·현재·뒤 저장 줄이 닫는 같은 프레임을 중첩 셀과 공유한다.
                let (frame_start, origin) = source_host_frame?;
                let mut placement =
                    crate::renderer::float_placement::stored_table_before_host_frame(
                        paragraphs_all.get(frame_start..)?,
                        para_idx.checked_sub(frame_start)?,
                        table,
                        ctrl_idx,
                        origin - fmt.spacing_before,
                        ft.effective_height,
                        styles,
                        self.dpi,
                    )?;
                // 이 전체 프레임은 뒤 호스트 줄까지 현재 단에 들어갈 때만 쓴다.
                // 부분 조각의 컷·줄 소유를 전체 선언 상자로 대신하지 않는다.
                let host_end = placement.occupied_bottom
                    + fmt.line_advances_sum(0..fmt.line_count())
                    + fmt.spacing_after;
                if host_end > available {
                    return None;
                }
                placement.stored_host_origin = Some(placement.occupied_bottom);
                Some(placement)
            });
        let unconstrained_host_placement = unconstrained_host_placement
            .or_else(|| {
                // 저장 사다리가 표 공간을 담지 않는 빈 앵커는 옛 안내 줄의 꼬리 간격을
                // 포함한 saved-host 포맷보다 현재 개체 상자가 우선한다. 다음 문단의
                // 빈 줄·텍스트는 이 상자 뒤에서 자기 줄 상자를 소비한다.
                let next = paragraphs_all.get(para_idx + 1);
                (crate::renderer::float_placement::empty_table_anchor_ladder_lacks_outer_box(
                    para, table, next,
                ) || (!st.profile.session_edited()
                    && !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && !self.render_normalization.table_text_reflowed(table)
                    && crate::renderer::float_placement::native_empty_rowbreak_before_stored_float_stack(
                        st.profile.hwp5_stored_pagination_layout(), para, table, next,
                    )))
                .then(|| {
                    let table_top = st.current_height
                        + host_spacing_before
                        + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi);
                    crate::renderer::float_placement::ParagraphFloatPlacement {
                        flow: crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost,
                        anchor_y: st.current_height,
                        stored_host_origin: None,
                        stored_successor_line_origin: None,
                        table_left: None,
                        table_top,
                        occupied_bottom: table_top
                            + ft.effective_height
                            + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi)
                            + fmt.spacing_after,
                    }
                })
            })
            .or_else(|| {
                (st.profile.hwp5_stored_pagination_layout()
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table))
            .then(|| {
                crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_inline_host(
                    para,
                    table,
                    source_host_origin,
                    ft.effective_height,
                    ft.host_spacing.before,
                    ft.host_spacing.after,
                    self.dpi,
                )
            })
            .flatten()
            });
        let unconstrained_host_placement = unconstrained_host_placement.or_else(|| {
            let lines = fmt.computed_host_lines.as_ref()?;
            let text_origin = placement_para_start_height
                + if placement_para_start_height > 0.0 {
                    fmt.spacing_before
                } else {
                    0.0
                };
            crate::renderer::float_placement::ParagraphFloatPlacement::from_computed_whitespace_host(
                para,
                table,
                ctrl_idx,
                text_origin,
                lines,
                ft.effective_height,
                self.dpi,
            )
        });
        let unconstrained_host_placement = unconstrained_host_placement.or_else(|| {
            crate::renderer::float_placement::ParagraphFloatPlacement::from_empty_reflow_host(
                para,
                table,
                st.current_height,
                source_host_origin,
                if placement_para_start_height > 0.0 {
                    fmt.spacing_before
                } else {
                    0.0
                },
                ft.effective_height,
                host_spacing_before,
                ft.host_spacing.after,
                self.dpi,
            )
        });
        let empty_sibling_placement = (|| {
            // 뒤 호스트 줄이 저장 스택 전체의 현재 프레임을 증명하면 그 계약을
            // 보존한다. 그 외의 빈 형제 호스트는 가상의 글줄 원점보다 개체 상자가 우선한다.
            if saved_host_line_after_stack_fits
                || para_has_visible_text(para)
                || !is_para_topbottom_float(&table.common)
                || !(has_preceding_coanchored_float || has_following_coanchored_float)
            {
                return None;
            }
            // 현재 쪽의 앞 형제 원점을 소비한다. 이어받기 쪽에는 앞 쪽의
            // 호스트 거리가 없으며, 이 쪽에서 시작한 호스트는 현재 흐름이 원점이다.
            let host_origin = if st.current_items.iter().any(|item| {
                matches!(item, PageItem::PartialTable { para_index, is_continuation: true, .. }
                    if *para_index == para_idx)
            }) {
                0.0
            } else {
                // 형제 표는 세로 오프셋 순서로 놓이므로 컨트롤 순서가 뒤인 형제가 먼저
                // 이 쪽에 놓였을 수 있다. 이 쪽에 이미 놓인 형제의 문단 원점을 공유한다.
                st.paragraph_float_placements
                    .iter()
                    .filter(|((owner, control), _)| {
                        *owner == para_idx
                            && *control != ctrl_idx
                            && st.current_items.iter().any(|item| {
                                matches!(item, PageItem::Table { para_index, control_index }
                                    | PageItem::PartialTable { para_index, control_index, .. }
                                    if *para_index == para_idx && control_index == control)
                            })
                    })
                    .min_by_key(|((_, control), _)| *control)
                    .map_or(st.current_height, |(_, placement)| placement.anchor_y)
            };
            // 다음 단을 이 표만으로 열면 앞 단의 형제 원점에서 쟀던
            // 오프셋은 이미 소비됐다.
            let vertical_offset =
                if sibling_anchor_stays_in_previous_column && st.current_items.is_empty() {
                    0.0
                } else {
                    hwpunit_to_px(
                        signed_hwpunit(table.common.vertical_offset).max(0),
                        self.dpi,
                    )
                };
            let natural_top = host_origin + vertical_offset;
            crate::renderer::float_placement::ParagraphFloatPlacement::from_empty_sibling_box(
                para,
                table,
                st.current_height.max(natural_top),
                host_origin,
                ft.effective_height,
                ft.host_spacing.before,
                ft.host_spacing.after,
                self.dpi,
            )
        })();
        let unconstrained_host_placement = empty_sibling_placement.or(unconstrained_host_placement);
        // 앞 문단의 어울림 개체 상자와 겹치는 문단 기준 자리차지 표는 표만 그 상자 아래로
        // 내려가고, host 글줄은 어울림 개체 옆 제자리에 남는다(웹기안기 실측: 앞 문단 어울림 표
        // 아래 바깥 여백 + 자기 위 바깥 여백 뒤에서 시작, 뒤 문단도 표 띠 위 빈 자리를 쓴다).
        let square_side_push = self.square_side_pushed_placement(
            st,
            para,
            para_idx,
            table,
            fmt,
            placement_para_start_height,
            ft.effective_height,
        );
        let unconstrained_host_placement = match (square_side_push, unconstrained_host_placement) {
            (Some(pushed), Some(existing)) if existing.table_top >= pushed.table_top => {
                Some(existing)
            }
            (Some(pushed), _) => Some(pushed),
            (None, existing) => existing,
        };
        let closed_previous_box_bottom = ((st.profile.hwp5_stored_pagination_layout()
            || st.profile.hwpx_stored_layout())
            && para_idx > 0)
            .then(|| paragraphs_all.get(para_idx - 1))
            .flatten()
            .and_then(|previous| {
                let previous_spacing_before = styles
                    .para_styles
                    .get(previous.para_shape_id as usize)
                    .map_or(0, |style| {
                        i64::from(crate::renderer::px_to_hwpunit(style.spacing_before, self.dpi))
                    });
                previous.controls.iter().position(|control| {
                    matches!(control, Control::Table(previous_table)
                        if crate::renderer::stored_float_anchor::stored_empty_anchor_stack_closes_at_outer_box(
                            previous, para, previous_table, previous_spacing_before,
                        ))
                })
            })
            .map(|control| {
                // 앞 표가 같은 단에서 후속 저장 줄까지 예약했다면 그 바깥 상자 끝이
                // 이미 줄 원점이다. 현재 커서에 앞 간격을 다시 더하지 않는다.
                st.paragraph_float_placements
                    .get(&(para_idx - 1, control))
                    .filter(|frame| frame.stored_successor_line_origin.is_some())
                    .filter(|_| st.current_items.iter().any(|item| {
                        matches!(item, PageItem::Table { para_index, control_index }
                            if *para_index == para_idx - 1 && *control_index == control)
                    }))
                    .map_or(st.current_height + fmt.spacing_before, |frame| frame.occupied_bottom)
            });
        let constrain_host_placement = HostPlacementConstraint {
            table,
            has_preceding_coanchored_float,
            closed_previous_box_bottom,
            dpi: self.dpi,
        };
        // 후속 쪽과 원본 개체가 소유한 완전한 저장 프레임이 실측 본체를
        // 정확히 닫으면, 호스트 글줄의 뒤 간격을 다시 예약하지 않는다.
        // source frame은 위의 whole 수용 높이뿐 아니라 실제 배치도 소유한다.
        // 첫 조각만 선언한 다쪽 표는 실측 본체와 닫힘이 다르므로 비대상이다.
        let saved_whole_body_placement = saved_table_source_frame.and_then(|(top, bottom)| {
            if self.render_normalization.table_text_reflowed(table) {
                return None;
            }
            let placement = crate::renderer::float_placement::ParagraphFloatPlacement::from_saved_whole_empty_host(
                para,
                table,
                Some(top),
                0.0,
                ft.effective_height,
                0.0,
                self.dpi,
            )?;
            ((placement.occupied_bottom - bottom).abs() <= bottom.abs().max(1.0) * 1e-9)
                .then_some(placement)
        });
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            eprintln!("TABLE_SAVED_WHOLE_FRAME pi={para_idx} source={saved_table_source_frame:?} placement={saved_whole_body_placement:?}");
        }
        let resolved_host_placement = closed_source_frame_placement
            .or(captioned_column_placement)
            .or(consumed_whole_anchor)
            .or(saved_whole_body_placement)
            .or_else(|| {
                unconstrained_host_placement.map(|p| constrain_host_placement.constrain(p, st))
            })
            .or_else(|| {
                // 저장 표 속성과 공통 글자취급 속성이 달라 블록 경로로 온 표도
                // 앞 표의 밴드를 피한 원점을 paint와 공유해야 한다. 소비한 여백을
                // 저장 문단 앵커로 되돌리면 측정은 아래, 출력은 위에 놓인다.
                (table.common.treat_as_char && float_band_clearance > 0.0).then_some(
                    crate::renderer::float_placement::ParagraphFloatPlacement {
                        flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                        anchor_y: st.current_height,
                        stored_host_origin: None,
                        stored_successor_line_origin: None,
                        table_left: None,
                        table_top: st.current_height
                            + hwpunit_to_px(table.outer_margin_top as i32, self.dpi),
                        occupied_bottom: st.current_height + whole_fit_table_total,
                    },
                )
            });
        // Rows, caption and closing outer space must fit as one accepted frame.
        // Keep the existing source anchor when present; a missing source plan
        // uses sequential flow, rather than accepting the row declaration alone.
        let captioned_frame = self
            .query_captioned_rowbreak_frame(
                st,
                para,
                table,
                host_spacing_before,
                ft.effective_height,
                resolved_host_placement,
                false,
            )
            .filter(|_| relocated_stack_placement.is_none());
        // Without an authenticated mid-column origin, the frame still rejects
        // a row-only fit, but cannot replace paint's original anchor contract.
        let resolved_host_placement = captioned_frame
            .filter(|_| resolved_host_placement.is_some() || st.current_items.is_empty())
            .or(resolved_host_placement);
        let complete_caption_fits =
            captioned_frame.is_none_or(|frame| frame.occupied_bottom <= available);
        // [#7390] 저장 RowBreak 개체의 선언 높이는 첫 물리 조각만 나타낼 수 있다.
        // 현재 흐름 위치에서 측정 행을 그렸을 때 종이 경계를 넘는다면
        // 그 선언값이 표 전체의 소유를 보장하지 않는다.
        // 이 경우 행 스캐너가 컷을 선택하고 렌더러도 같은 조각을 소비해야 한다.
        // 표 전체를 본문 위로 강제로 옮겨 앞 텍스트·캡션 위에 포개지 않는다.
        // 이 값은 배치 하단의 하한이다. 양수 앵커 오프셋은 표를 더 아래로만 옮긴다.
        // 호스트 뒤 간격은 그려지는 표에 포함되지 않는다.
        // 측정 행이 물리 종이 안에 들어가는 개체는
        // 기존 본문 여백 침범 허용을 유지한다.
        let below_body_slack =
            (st.layout.page_height - (st.layout.body_area.y + st.layout.body_area.height)).max(0.0);
        let painted_rowbreak_exceeds_paper = st.profile.hwpx_stored_layout()
            && !table.common.treat_as_char
            && is_para_topbottom_float(&table.common)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && table.row_count > 1
            && table.cells.iter().all(|cell| cell.row_span == 1)
            && total_footnote <= 0.0
            && st.current_height + (table_total - host_spacing_total).max(0.0)
                > available + below_body_slack + 0.5;
        let stored_completed_row_frames = (st.col_count == 1
            && (st.profile.hwp5_stored_pagination_layout()
                || (st.profile.hwpx_stored_layout() && stored_first_frame.is_some()))
            && table.row_count == 1
            && table
                .cells
                .iter()
                .any(|cell| cell.height > table.common.height)
            && ft.table_footnotes.is_empty())
        .then(|| paragraphs_all.get(para_idx + 1))
        .flatten()
        .and_then(|next| {
            let engine = crate::renderer::layout::LayoutEngine::new(self.dpi);
            self.prime_section_cell_context(&engine);
            engine.set_layout_profile(st.profile);
            engine.set_render_normalization_overlay(std::sync::Arc::clone(
                &self.render_normalization,
            ));
            engine.stored_completed_row_frames(
                para,
                next,
                table,
                styles,
                st.layout.body_area.height,
            )
        });
        let stored_host_suffix_requires_split = st.profile.hwp5_stored_pagination_layout()
            && !st.profile.session_edited()
            && st.col_count == 1
            && !self.render_normalization.table_text_reflowed(table)
            && paragraphs_all.get(para_idx + 1).is_some_and(|next| {
                crate::renderer::float_placement::same_host_rowbreak_suffix_start(para, next, table)
                    .is_some()
            });
        let stored_cell_frames_require_split = stored_completed_row_frames.is_some()
            || stored_host_suffix_requires_split
            || self.stored_cell_page_frames_require_split(table, styles);
        let legacy_whole_fits = !painted_rowbreak_exceeds_paper
            && !stored_cell_frames_require_split
            && (st.current_height + whole_fit_table_total <= available
                || fits_after_overlay_shapes
                || declared_table_whole_fits
                || saved_host_line_after_stack_fits
                || saved_table_source_frame.is_some());
        // 예약 구간의 하단으로 fit을 판정한다. current_height는 앵커 줄이
        // 아니므로 여기에 표 높이만 더하면 뒤 줄의 앵커 거리가 예산에서 빠진다.
        // 유효한 저장 단의 완전한 개체는 기존 whole-fit과 같은 종이 경계를 쓴다.
        // 본문 하단 여백을 허용하던 경로도 확정 원점 이후의 실제 하단을 검사한다.
        // 각주 예약과 재조판 높이는 저장 개체 프레임으로 대체하지 않는다.
        // 확정된 닫힌 저장 프레임은 본문 예산으로 검사한다. 일반 저장 줄의
        // 종이 아래 여백 허용을 여기까지 전달하면 분할할 두 행을 통째 수용한다.
        let whole_frame_budget = if closed_source_frame_placement.is_none()
            && source_text_origin.is_some()
            // A text origin does not certify that common.height describes the
            // whole table. It may describe an opening fragment. Only a saved
            // object frame covering the actual measured rows can retain the
            // legacy paper-margin budget; otherwise scan the body-sized cut.
            && signed_hwpunit(table.common.height) > 0
            && ft.effective_height
                <= hwpunit_to_px(signed_hwpunit(table.common.height), self.dpi)
                    + self.dpi / 7200.0
            && legacy_whole_fits
            && ft.table_footnotes.is_empty()
            && st.current_footnote_height <= 0.0
            && !self.render_normalization.table_text_reflowed(table)
        {
            available + below_body_slack
        } else {
            available
        };
        // 저장 호스트가 표 뒤에 있는 상자는 현재 pen에서 같은 상대 프레임을 쓴다.
        // 앞 문단·표 외곽·호스트 줄·다음 줄이 모두 닫히고 통째 수용될 때만 발행한다.
        let resolved_host_placement = resolved_host_placement.or_else(|| {
            (legacy_whole_fits
                && unconstrained_host_placement.is_none()
                && !ft.strict_following_plain_text_fit
                && !st.profile.session_edited()
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout()))
            .then(|| {
                crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_tail_host(
                    paragraphs_all.get(para_idx.checked_sub(1)?)?,
                    para,
                    paragraphs_all.get(para_idx + 1)?,
                    table,
                    placement_para_start_height,
                    ft.effective_height,
                    self.dpi,
                )
            })
            .flatten()
            .filter(|placement| placement.occupied_bottom <= whole_frame_budget)
        });
        // [#7620] 쪽 경계 나눔은 분할을 허용할 뿐이다. 빈 개체 앵커 표가 기존 whole-fit 판정으로
        // 통째 들어가면 저장 원점에서 세운 상자를 조판·배치가 공유한다(바깥 여백 위·아래 포함).
        // 상자는 문단 윗변에서 시작하고 문단 아래 간격을 포함하지 않는다(글줄 경로와 같은
        // 위 간격 규칙). 들어가지 않는 표는 아래 분할 경로가 원본 조각의 컷·높이 계약을
        // 그대로 소유한다. #2439 양수 오프셋 RowBreak 의 host 줄 꼬리(`strict_following_plain_text_fit`)는
        // 별도 계약이라 제외한다.
        let resolved_host_placement = resolved_host_placement.or_else(|| {
            (table.layout_page_break() != crate::model::table::TablePageBreak::None
                && unconstrained_host_placement.is_none()
                && !ft.strict_following_plain_text_fit
                && legacy_whole_fits)
                .then(|| {
                    let applied_spacing_before = if placement_para_start_height > 0.0 {
                        fmt.spacing_before
                    } else {
                        0.0
                    };
                    crate::renderer::float_placement::ParagraphFloatPlacement::from_saved_whole_empty_host(
                        para,
                        table,
                        // [#8149] 저장 단 원점을 세우지 못한 쪽(앞이 저장 줄 없는 제목·이어지는
                        // 표 조각)에서도 한/글은 표를 문단 위끝 + 바깥 위 여백에 둔다. 조판 커서가
                        // 문단 위끝이므로 거기에 적용한 앞 간격을 더한 줄 위치를 원점으로 쓴다
                        // (한글문서파일형식 13쪽 표 51: 종전 줄 + 위 여백으로 +6.7px).
                        // 세로 오프셋이 있는 표는 오프셋이 가리키는 상자 원점이 다른 계약(#4068)이라
                        // 이 대체 원점을 쓰지 않는다. 커서가 문단 위끝이라는 근거는 host 저장 줄이
                        // `커서 + 앞 간격`(앞 간격 적용) 또는 `커서`(앞 간격 소비, 43쪽 표 275)에
                        // 있을 때뿐이다 — 앞 문단 꼬리 줄간격이 커서에 없으면 (hcar-001 1쪽 pi=2:
                        // 커서 51.5, 저장 줄 56.3) 표가 그만큼 올라간다.
                        source_host_origin.or_else(|| {
                            let line_top = placement_para_start_height + applied_spacing_before;
                            (signed_hwpunit(table.common.vertical_offset) == 0
                                && para.line_segs.first().is_some_and(|line| {
                                    let stored = hwpunit_to_px(line.vertical_pos, self.dpi);
                                    (stored - line_top).abs() <= 1.0
                                        || (stored - placement_para_start_height).abs() <= 1.0
                                }))
                            .then_some(line_top)
                        }),
                        applied_spacing_before,
                        ft.effective_height,
                        // [#8149] 글 없이 표 하나만 든 host 의 줄간격은 저장 상자에 들지 않는다.
                        // 저장 사다리가 다음 빈 host 표의 줄을 `표 + 캡션 + 바깥 아래 여백` 바닥에
                        // 둔다(한글문서파일형식 33쪽 표 202→203: 다음 줄 vpos 45542 = 상자 바닥,
                        // host 줄간격 600HU 를 더하면 표 203 이 8.0px 내려간다). 저장 사다리 경로
                        // (`from_stored_ladder`, 52쪽 표 335~337)도 같은 상자를 쓴다.
                        ft.host_spacing.after
                            - ft.host_spacing.spacing_after_only
                            - if crate::renderer::float_placement::textless_single_float_host(
                                para, table,
                            ) {
                                ft.host_spacing.host_line_spacing
                            } else {
                                0.0
                            },
                        self.dpi,
                    )
                })
                .flatten()
                .map(|p| constrain_host_placement.constrain(p, st))
                // 아래 판정과 같은 예산을 쓴다. 바깥 여백까지 들어가지 않으면 배치를 기록하지 않아
                // 종전 whole-fit 판정(흐름 전용 바깥 여백 아래 면제)이 그대로 결정한다.
                .filter(|p| p.occupied_bottom <= whole_frame_budget)
        });
        let resolved_host_placement = resolved_host_placement.or_else(|| {
            crate::renderer::stored_empty_square_successor_strip(
                para,
                paragraphs_all.get(para_idx + 1),
                st.layout.column_width_hu(),
            )
            .map(|_| {
                let top = placement_para_start_height
                    + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi)
                    + hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
                crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::StoredSquareWrap,
                    anchor_y: placement_para_start_height,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top
                        + ft.effective_height
                        + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi),
                }
            })
        });
        // 혼합 호스트의 현재 줄 컷과 물리 상자는 통째 수용 경로에서 함께 발행한다.
        // 미수용 표의 분할 경로에는 통째 상자의 컷을 넘기지 않는다.
        let resolved_host_placement = resolved_host_placement.or_else(|| {
            // 이 후보는 단일 표의 앞·뒤 글줄 계획이다. 배치 함수가 거부한
            // 공동 앵커 후보를 아래 whole-fit 경로로 다시 전달하지 않는다.
            if !input.is_first_placed || !input.is_last_placed {
                return None;
            }
            if let Some(placement) = self.rewound_stored_host_plan(
                st,
                input,
                placement_para_start_height,
                whole_placement_height,
            ) {
                return Some(placement);
            }
            fmt.host_composition.as_ref()?;
            let lines = fmt.computed_host_lines.as_deref()?;
            crate::renderer::float_placement::ParagraphFloatPlacement::from_split_computed_host(
                para,
                table,
                ctrl_idx,
                placement_para_start_height + fmt.spacing_before,
                lines,
                whole_placement_height,
                self.dpi,
            )
            .map(|placement| constrain_host_placement.constrain(placement, st))
        });
        // 저장 줄이 표 앞뒤로 나뉘어 있으면 같은 계획으로 앞 글줄·표·뒤 글줄을 놓는다.
        // 표와 뒤 글줄이 이 쪽에 모두 들어갈 때만 저장 순서를 이 쪽의 것으로 읽는다.
        let resolved_host_placement = resolved_host_placement.or_else(|| {
            if !input.is_first_placed
                || !input.is_last_placed
                || fmt.host_composition.is_some()
                || st.profile.session_edited()
                || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                || fmt.line_count() != para.line_segs.len()
            {
                return None;
            }
            crate::renderer::float_placement::ParagraphFloatPlacement::from_split_stored_host(
                para,
                table,
                ctrl_idx,
                placement_para_start_height + fmt.spacing_before,
                ft.effective_height,
                self.dpi,
            )
            .filter(|placement| {
                placement.split_host_prefix().is_some_and(|prefix| {
                    placement.occupied_bottom
                        + fmt.line_content_height(prefix..fmt.line_count(), 0.0)
                        <= whole_frame_budget
                })
            })
        });
        // 글자 없는 기준 줄과 뒤 빈 줄이 오프셋이 만든 표 위 틈에 저장된 표.
        let resolved_host_placement = resolved_host_placement.or_else(|| {
            if !legacy_whole_fits
                || !is_first_placed
                || !is_last_placed
                || st.col_count != 1
                || st.profile.session_edited()
                || fmt.spacing_before > 0.0
                || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            {
                return None;
            }
            super::super::deferred_float_flow::stored_gap_host_placement(
                paragraphs_all,
                para_idx,
                para,
                table,
                placement_para_start_height,
                ft.effective_height,
                self.dpi,
            )
            .filter(|placement| placement.occupied_bottom <= whole_frame_budget)
        });
        let own_frame_budget = whole_frame_budget - placement_para_start_height;
        let unrestricted_whole_object = super::unrestricted_float::owns_whole_object(
            input,
            own_frame_budget,
            st.base_available_height(),
        );
        let resolved_host_placement = resolved_host_placement.or_else(|| {
            (!legacy_whole_fits && unrestricted_whole_object)
                .then(|| {
                    super::unrestricted_float::missing_frame(
                        input,
                        placement_para_start_height,
                        self.dpi,
                        own_frame_budget,
                        st.base_available_height(),
                    )
                })
                .flatten()
                .map(|placement| constrain_host_placement.constrain(placement, st))
        });
        let mut computed_host_tail = None;
        let mut split_host_fragment = None;
        if let Some(handoff) = resolved_host_placement.and_then(|placement| {
            self.place_computed_split_host(st, input, placement, whole_frame_budget)
        }) {
            match handoff {
                super::split_host::SplitHostHandoff::Placed => return None,
                super::split_host::SplitHostHandoff::Fragment {
                    placement,
                    tail,
                    available: limit,
                } => {
                    split_host_fragment = Some(placement);
                    computed_host_tail = Some(*tail);
                    available = limit;
                    total_footnote = st.projected_footnote_height(
                        ft.table_footnote_height,
                        ft.table_footnote_count,
                    );
                }
            }
        }
        // 확정 원점이 없는 표도 paint 는 문단 윗변에서 양수 세로 오프셋만큼 내려 그린다.
        // 그 거리를 빼고 수용하면 표가 본문 아래로 넘치고, 페인터가 쪽 안으로 되밀어
        // 위 캡션을 덮는다.
        let unplaced_offset = if is_para_topbottom_float(&table.common) {
            hwpunit_to_px(
                signed_hwpunit(table.common.vertical_offset).max(0),
                self.dpi,
            )
        } else {
            0.0
        };
        let unplaced_whole_fits = legacy_whole_fits
            && (st.current_height + unplaced_offset + whole_fit_table_total <= available
                || fits_after_overlay_shapes
                || declared_table_whole_fits
                || saved_host_line_after_stack_fits
                || saved_table_source_frame.is_some());
        if split_host_fragment.is_none()
            && !stored_cell_frames_require_split
            && (unrestricted_whole_object
                || (!painted_rowbreak_exceeds_paper
                    && complete_caption_fits
                    && resolved_host_placement.map_or(unplaced_whole_fits, |p| {
                        p.occupied_bottom <= whole_frame_budget
                    // None split 개체의 본체는 종이 안에 들어가면 body 아래 여백을
                    // 사용할 수 있다. 뒤 바깥 여백은 후속 흐름에 예약하지만 본체를
                    // 다음 쪽으로 밀 이유가 아니다(독립 Print의 작은 용지 대조).
                    || (p.flow == crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost
                        && matches!(table.layout_page_break(), crate::model::table::TablePageBreak::None)
                        && ft.table_footnotes.is_empty()
                        && st.current_footnote_height <= 0.0
                        && p.table_top + ft.effective_height <= available + below_body_slack)
                    })))
        {
            if let Some(placement) = resolved_host_placement {
                st.record_paragraph_float_placement((para_idx, ctrl_idx), placement);
                // 통째 들어가는 표도 같은 선행 글줄과 자리차지 띠를 공유한다.
                // 원본이 표 앞에 둔 후속 줄은 표를 처리하기 전에 한 번 소비한다.
                let first_gap_successor = para.line_segs.first().zip(paragraphs_all.get(para_idx + 1))
                    .is_some_and(|(host, next)| {
                        super::super::deferred_float_flow::stored_paragraph_fits_float_gap(
                            next, host.vertical_pos, signed_hwpunit(table.common.vertical_offset),
                        )
                    });
                let whole_gap_successor = first_gap_successor
                    && !st.profile.session_edited()
                    && placement.stored_host_origin.is_some();
                let partial_gap_successor = st.profile.hwp5_stored_pagination_layout()
                    && crate::renderer::float_placement::ParagraphFloatPlacement::stored_head_host_lines_are_valid(
                        para, table, ctrl_idx,
                    )
                    && paragraphs_all.get(para_idx + 1).is_some_and(|next| {
                        next.line_segs.windows(2).any(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
                    });
                if is_first_placed
                    && is_last_placed
                    && matches!(placement.flow,
                        crate::renderer::float_placement::ParagraphFloatFlow::Exclusion
                            | crate::renderer::float_placement::ParagraphFloatFlow::NextLine)
                    && crate::renderer::float_placement::ParagraphFloatPlacement::stored_host_lines_are_valid(
                        para, table, ctrl_idx,
                    )
                    && st.defer_host_line_item_para != Some(para_idx)
                    && (whole_gap_successor || partial_gap_successor)
                    && self.pre_emit_deferred_host_lines(st, para_idx, para, composed_all, styles, false)
                {
                    if whole_gap_successor {
                        self.fill_float_band_gap_successors(
                            st, para_idx, para, table, placement.table_top, paragraphs_all,
                            composed_all, styles,
                        );
                        // 표 위에 놓은 호스트의 빈 줄은 표 아래에서 다시 세지 않는다.
                        let mut placement = placement;
                        placement.occupied_bottom = placement.occupied_bottom.min(
                            placement.table_top + ft.effective_height + ft.host_spacing.after
                                - ft.host_spacing.host_line_tail,
                        );
                        st.record_paragraph_float_placement((para_idx, ctrl_idx), placement);
                    } else {
                        // 표가 통째로 들어와도 표 앞 컷과 남은 본문 줄의 소유는 같다.
                        self.prefill_stored_float_text_prefix(
                            st, para_idx, para_idx + 1, paragraphs_all, composed_all, styles, placement,
                        );
                    }
                }
            }
            // RowBreak 표를 통째 수용해도 빈 호스트의 흐름 전용 하단여백은
            // 사라지지 않는다. fit에서는 면제하되, 별도 프레임이 소유하지 않는
            // 순차 배치에서는 마지막 조각과 같이 후속 흐름에 한 번 전달한다.
            // [#8888] 다음 문단에 저장 줄이 없으면 저장 사다리가 이 여백을 복원할
            // 수 없다. 쪽나눔 종류와 관계없이 같은 여백을 후속 흐름에 전달한다
            // (36384898: 다음 문단 위끝 = 위 여백 + 표 + 아래 여백 17645HU).
            let next_cannot_restore_flow_tail = paragraphs_all
                .get(para_idx + 1)
                .is_some_and(crate::renderer::para_has_no_stored_line_segs);
            // host 줄이 표 바깥 상자 아래로 밀려 저장됐으면(앞 문단 끝 + 아래 간격 + 바깥 상자 =
            // host 줄) 그 줄의 저장 위치가 아래 여백을 이미 복원한다(06879 199쪽: 37940 + 500 +
            // 283 + 13717 + 283 = host 52723).
            let stored_pushed_host_restores_tail = st.profile.hwp5_stored_pagination_layout()
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
                && crate::renderer::stored_float_anchor::stored_pushed_host_float_top_hu(
                    para_idx.checked_sub(1).and_then(|prev| paragraphs_all.get(prev)),
                    para_idx
                        .checked_sub(1)
                        .and_then(|prev| paragraphs_all.get(prev))
                        .and_then(|prev| styles.para_styles.get(prev.para_shape_id as usize))
                        .map_or(0, |style| {
                            crate::renderer::px_to_hwpunit(style.spacing_after, self.dpi)
                        }),
                    para,
                    table,
                )
                .is_some();
            // 표와 기준 줄이 함께 연 쪽에서는 기준 줄이 표 바깥 상자 바로 아래에 저장되고, 뒤 문단은
            // 그 줄 끝에서 이어진다. 쪽 원점을 흐름으로 다시 세우므로 아래 여백을 되찾아 줄 저장
            // 위치가 없다(문서 #731 45쪽: 14032 + 1020 + 920 = 뒤 문단 15972HU).
            let stored_host_closes_table_on_new_page = st.current_items.is_empty()
                && st.col_count == 1
                && !st.profile.session_edited()
                && para_idx
                    .checked_sub(1)
                    .and_then(|index| paragraphs_all.get(index))
                    .is_some_and(|previous| {
                        crate::renderer::stored_float_anchor::stored_host_line_closes_table_at_page_top(
                            previous,
                            para,
                            table,
                            crate::renderer::px_to_hwpunit(ft.effective_height, self.dpi),
                        )
                    });
            let unreserved_flow_tail = if resolved_host_placement.is_none()
                && !coanchored_visible_float
                && saved_table_source_frame.is_none()
                && !stored_pushed_host_restores_tail
                && (next_cannot_restore_flow_tail
                    || stored_host_closes_table_on_new_page
                    || matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    ))
            {
                // 공백뿐인 기준 줄이 표 아래에서 문단을 닫으면 문단 아래 간격은 그 줄 뒤에 한 번 붙는다.
                // 표 끝의 몫에서 빼지 않으면 두 번 센다(문서 #606 16쪽: 19237 + 1400 + 100 + 800 = 21537HU).
                let after_host_line =
                    if crate::renderer::float_placement::whitespace_host_line_below_float(para) {
                        ft.host_spacing.spacing_after_only
                    } else {
                        0.0
                    };
                (ft.host_spacing.after - ft.host_spacing.after_for_fit - after_host_line).max(0.0)
            } else {
                0.0
            };
            // [#3674 진단] fit 분기 발동 사유 — 동작 불변.
            if std::env::var("RHWP_DIAG_SPLITSCAN").is_ok() {
                eprintln!(
                    "DIAG_FIT pi={} sec={} plain={} overlay={} declared={} saved={} cur_h={:.1} total={:.1} avail={:.1}",
                    para_idx, st.section_index,
                    st.current_height + whole_fit_table_total <= available,
                    fits_after_overlay_shapes,
                    declared_table_whole_fits,
                    saved_host_line_after_stack_fits,
                    st.current_height, whole_fit_table_total, available,
                );
            }
            // 새 쪽을 여는 빈 호스트의 저장 줄이 표 바깥 상자 바로 아래에서 시작하고 다음 문단이
            // 그 줄 끝 뒤에 저장돼 있으면, 앞 쪽에 남은 줄이 아니라 이 쪽에서 자리를 차지하는
            // 줄이다. 그 저장 끝을 흐름에 넘긴다.
            let host_line_below_opening_table = (st.current_items.is_empty()
                && st.current_height < 0.5
                && st.col_count == 1
                && resolved_host_placement.is_none_or(|p| p.stored_host_origin.is_none())
                && !st.profile.session_edited()
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !self.render_normalization.table_text_reflowed(table)
                && !st.pre_emitted_host_paras.contains(&para_idx)
                && !para_has_visible_text(para))
            .then(|| {
                let previous = paragraphs_all.get(para_idx.checked_sub(1)?);
                crate::renderer::float_placement::stored_empty_host_frame::stored_page_opening_host_below_table(
                    para, previous, table,
                )
                .filter(|offset| *offset == 0)?;
                let last = para.line_segs.last()?;
                let end = last.vertical_pos + last.line_height + last.line_spacing.max(0);
                let next = paragraphs_all.get(para_idx + 1)?.line_segs.first()?;
                (next.vertical_pos >= end).then(|| hwpunit_to_px(end, self.dpi))
            })
            .flatten();
            self.place_table_with_text(
                st,
                para_idx,
                ctrl_idx,
                para,
                table,
                fmt,
                placement_para_start_height,
                whole_placement_height + unreserved_flow_tail,
                is_first_placed,
                is_last_placed,
                ft.strict_following_plain_text_fit,
                styles,
            );
            if unreserved_flow_tail > 0.0 {
                st.record_stored_paragraph_flow_end(para_idx, st.current_height);
            }
            if let Some(end) = host_line_below_opening_table {
                // 표 뒤로 밀린 빈 호스트 줄은 표 바깥 상자 바로 아래에서 시작하고, 흐름은 그 줄
                // 끝에서 잇는다. 넘어온 조각의 첫 통째 표와 같은 계약으로 표의 확정 원점과 바깥
                // 아래 여백을 배치에 넘긴다.
                if end > st.current_height + 0.5 {
                    let outer_bottom =
                        hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi);
                    let table_top = hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi);
                    st.record_paragraph_float_placement(
                        (para_idx, ctrl_idx),
                        crate::renderer::float_placement::ParagraphFloatPlacement {
                            flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                            anchor_y: 0.0,
                            stored_host_origin: None,
                            stored_successor_line_origin: None,
                            table_left: None,
                            table_top,
                            occupied_bottom: hwpunit_to_px(
                                para.line_segs[0].vertical_pos,
                                self.dpi,
                            ),
                        },
                    );
                    st.record_float_pushed_line_spacing(para_idx, outer_bottom);
                    st.append_item(PageItem::PartialParagraph {
                        para_index: para_idx,
                        start_line: 0,
                        end_line: para.line_segs.len(),
                    });
                    st.align_flow_to(end);
                }
            }
            return None;
        }

        // [Task #991] 1행짜리 글자처럼취급(treat_as_char) 표는 페이지 경계에서
        // 분할하지 않고 통째로 다음 페이지/단으로 이동한다.
        //
        // 표 분할은 행 경계 분할이 기본이고, 행 경계가 없는 1행 표는 셀 내용을
        // 페이지 중간에서 자르는 인트라-셀 분할만 가능하다. 글자처럼취급 표는
        // 본문 흐름 안의 한 글자 같은 인라인 개체이므로 인트라-셀 분할은 부적절하다
        // (한컴은 통째로 다음 페이지로 넘김). 다행(多行) tac 표는 행 경계 분할이
        // 가능하므로 기존 로직을 유지하고, 1행 tac 표만 통째 이동시킨다.
        // 한 페이지에도 안 들어가는 초대형 표는 분할 외 방법이 없으므로 폴백한다.
        if table.common.treat_as_char && table.row_count <= 1 && table_total <= available {
            if !st.current_items.is_empty() {
                st.advance_column_or_new_page();
            }
            self.place_table_with_text(
                st,
                para_idx,
                ctrl_idx,
                para,
                table,
                fmt,
                para_start_height,
                table_total,
                is_first_placed,
                is_last_placed,
                ft.strict_following_plain_text_fit,
                styles,
            );
            return None;
        }

        // MeasuredTable이 없거나 행이 없으면 강제 배치
        let mt = match mt {
            Some(m) if !m.row_heights.is_empty() => m,
            _ => {
                if !st.current_items.is_empty() {
                    st.advance_column_or_new_page();
                }
                st.append_item(PageItem::Table {
                    para_index: para_idx,
                    control_index: ctrl_idx,
                });
                st.advance_flow_by(if ft.strict_following_plain_text_fit {
                    ft.total_height
                } else {
                    ft.effective_height
                });
                if ft.strict_following_plain_text_fit && is_last_placed {
                    st.require_strict_following_text_fit();
                }
                return None;
            }
        };
        // HWPX의 빈 1×1 wrapper는 측정기와 renderer가 모두 내부 표를 행 기하로
        // 사용한다. native HWP5에서 바깥 clip/frame 소유가 필요한 경우도 실제
        // 1×1 RowBreak wrapper뿐이다. 모든 native 표에 바깥 행 기하를 적용하면
        // 일반 중첩 표의 행 cursor가 달라져 59043 pagination이 39 -> 41쪽으로
        // 회귀한다. 따라서 physical continuation 계약이 있는 wrapper로만 좁힌다.
        let effective_row_geometry_table = mt.row_geometry_table(table);
        let hwp5_single_cell_rowbreak_wrapper = (st.profile.hwp5_stored_pagination_layout()
            || st.profile.hwp5_origin_hwpx())
            && table.row_count == 1
            && table.col_count == 1
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && effective_row_geometry_table.row_count == 1
            && effective_row_geometry_table.col_count == 1;
        let row_geometry_table = if hwp5_single_cell_rowbreak_wrapper {
            table
        } else {
            effective_row_geometry_table
        };

        let declared_table_height = (declared_object_total - host_spacing_total).max(0.0);
        let declared_table_does_not_fit_remaining =
            declared_table_height > 0.0 && st.current_height + declared_table_height > available;
        let single_cell_uses_table_padding_center = table.cells.first().is_some_and(|cell| {
            !cell.apply_inner_margin
                && matches!(
                    cell.vertical_align,
                    crate::model::table::VerticalAlign::Center
                )
        });
        if !table.common.treat_as_char
            && table.row_count == 1
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && !para_has_stored_line_seg
            && !para_has_visible_text(para)
            && single_cell_uses_table_padding_center
            && declared_table_does_not_fit_remaining
            && !st.current_items.is_empty()
            && st.current_height + table_total > available
            && table_total <= available
            // 글이 남은 자리에 다 들어가면 한/글은 넘기지 않고 쪽 끝에서 자른다.
            && !{
                let rest = (available - st.current_height - ft.host_spacing.before).max(0.0);
                let engine = crate::renderer::layout::LayoutEngine::new(self.dpi);
                self.prime_section_cell_context(&engine);
                engine.set_layout_profile(st.profile);
                engine.set_render_normalization_overlay(std::sync::Arc::clone(
                    &self.render_normalization,
                ));
                let (cut, _) =
                    engine.advance_row_cut_for_physical_band(table, 0, &[], rest, styles);
                cut.fully_consumed
                    && !cut.end_cut.is_empty()
                    && engine.row_content_fits_page_rest(
                        cut.consumed_height + mt.max_padding_for_row(0),
                        rest,
                    )
            }
        {
            st.advance_column_or_new_page();
            // 통째 이월해도 fit에서 면제한 아래 바깥여백·뒤 간격은 뒤 흐름에
            // 전달한다. 저장 줄 없는 1칸 중첩 표는 새 단에서 이 여백을 복원할
            // 원본 줄이 없어 같은 쪽의 다음 표가 위로 밀린다(#8466).
            let unreserved_flow_tail =
                (ft.host_spacing.after - ft.host_spacing.after_for_fit).max(0.0);
            self.place_table_with_text(
                st,
                para_idx,
                ctrl_idx,
                para,
                table,
                fmt,
                para_start_height,
                table_total + unreserved_flow_tail,
                is_first_placed,
                is_last_placed,
                ft.strict_following_plain_text_fit,
                styles,
            );
            if unreserved_flow_tail > 0.0 {
                st.record_stored_paragraph_flow_end(para_idx, st.current_height);
            }
            return None;
        }

        // [#2097] 쪽나눔=None 표는 fresh 쪽보다 커도 행 분할하지 않는다 — 한글은
        // 통째 배치 후 본문 아래(꼬리말·하단 여백)로 오버플로한다 (3023771 위촉장:
        // 선언=실측 1005px > 본문 933.5px 인 4x2/3x1 표 2건, 한글 PDF 각 1쪽 통째
        // + 하단 오버플로 실측 — rhwp 는 3조각 분할로 2→6쪽). 오버플로가 본문 하단
        // 아래 물리 슬랙(용지 경계)을 넘는 극단 형상은 미관측이라 기존 분할 폴백을
        // 유지한다(보수 가드). 판정은 host 스페이싱을 뺀 순수 표 높이 — 스페이싱
        // 포함 판정은 fresh 쪽에 들어가는 표(1220000-201800008: 표 920.8px ≤ 본문
        // 933.5px, 스페이싱 포함 934.4px)를 쪽-초과로 오판해 기존 분할(2쪽)을
        // 통째+후행 문단 밀림(3쪽)으로 회귀시킨다.
        let below_body_slack =
            (st.layout.page_height - (st.layout.body_area.y + st.layout.body_area.height)).max(0.0);
        let table_only_height = (table_total - host_spacing_total).max(0.0);
        if matches!(
            table.layout_page_break(),
            crate::model::table::TablePageBreak::None
        ) && table_only_height > st.base_available_height()
            && table_only_height <= st.base_available_height() + below_body_slack
        {
            if !st.current_items.is_empty() {
                st.advance_column_or_new_page();
            }
            self.place_table_with_text(
                st,
                para_idx,
                ctrl_idx,
                para,
                table,
                fmt,
                para_start_height,
                table_total,
                is_first_placed,
                is_last_placed,
                ft.strict_following_plain_text_fit,
                styles,
            );
            return None;
        }

        Some(SplitTableEntry {
            computed_host_tail,
            total_footnote,
            next_starts_new_page,
            next_rewinds_after_table,
            host_spacing_total,
            table_total,
            stored_ordinary_rowbreak_rewind_uses_actual_footnote_boundary,
            available,
            declared_object_total,
            native_hwp5_internal_reset_rewind_needs_anchor_resync,
            placement_para_start_height,
            source_host_origin,
            source_anchor_splits_here,
            stored_rewinding_rowbreak_uses_painted_row_footprint,
            closed_source_frame_placement,
            closed_source_frame_key,
            unconstrained_host_placement: split_host_fragment.or(unconstrained_host_placement),
            constrain_host_placement,
            mt,
            row_geometry_table,
            declared_table_height,
            stored_completed_row_frames,
        })
    }
}

/// 앞 글자처럼 취급 표의 host 글줄은 저장 사다리에서 표 높이만큼 흐름을 차지한다.
/// 뒤 문단의 저장 원점이 그 글줄이 끝나기 전이면 같은 쪽의 프레임이 아니다
/// (한/글은 vpos 를 되감아 새 쪽에서 시작한다).
fn stored_frame_inside_tac_host_line(
    host: Option<&crate::model::paragraph::Paragraph>,
    control_index: usize,
    para: &crate::model::paragraph::Paragraph,
) -> bool {
    let Some(host) = host else {
        return false;
    };
    if !matches!(host.controls.get(control_index),
        Some(Control::Table(table)) if table.common.treat_as_char)
        || host.line_segs.is_empty()
        || host.line_segs.iter().any(is_synthetic_line_seg)
    {
        return false;
    }
    let Some(origin) = para
        .line_segs
        .first()
        .filter(|line| !is_synthetic_line_seg(line))
        .map(|line| line.vertical_pos)
    else {
        return false;
    };
    host.line_segs
        .iter()
        .map(|line| line.vertical_pos.saturating_add(line.line_height))
        .max()
        .is_some_and(|host_end| origin < host_end)
}

/// 표만 가진 글 문단의 저장 사다리가 문단 기준 세로 오프셋의 원점을 문단 앞 간격 앞의
/// 문단 위끝으로 증언하는가. 다음 문단의 저장 첫 줄(자기 앞 간격 제외)이 그 원점에서 잰
/// 표 바깥 상자 아래끝과 같고, 글줄 위끝에서 잰 자리와는 다를 때만 참이다.
/// 저장 다음 문단이 표 바깥 상자를 문단 위끝(앞 간격 앞)에서 잰 자리로 증언하는가.
/// `Some(true)` 는 다음 문단이 자기 앞 간격을 표 아래 띠에 흡수해 바깥 상자 아래끝에서
/// 첫 줄을 시작한다는 증언이다.
fn stored_successor_proves_paragraph_top_offset(
    para: &crate::model::paragraph::Paragraph,
    next: Option<&crate::model::paragraph::Paragraph>,
    table: &crate::model::table::Table,
    spacing_before_px: f64,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> Option<bool> {
    use crate::model::paragraph::LineSeg;
    let next = next?;
    let valid = |p: &crate::model::paragraph::Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p.line_segs.is_empty()
            && p.line_segs
                .iter()
                .all(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
    };
    if !valid(para)
        || !valid(next)
        || para.line_segs.len() != 1
        || para.controls.len() != 1
        || table.common.treat_as_char
        || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || spacing_before_px.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || !dpi.is_finite()
        || dpi <= 0.0
    {
        return None;
    }
    let to_hu = |px: f64| (px * 7200.0 / dpi).round() as i64;
    let first = i64::from(para.line_segs[0].vertical_pos);
    let next_first = i64::from(next.line_segs[0].vertical_pos);
    if next_first <= first {
        return None;
    }
    let next_spacing = styles
        .para_styles
        .get(next.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_before.max(0.0));
    // 위·아래 캡션은 표 바깥 상자 안에서 캡션 띠와 캡션-틀 간격을 차지한다. 선언 높이는
    // 격자만 담으므로 그 띠를 더해야 저장 다음 문단과 닫힌다(성북구 자원순환집행계획
    // 64쪽 문단 563: 46518 − 400 + 2196 + 283 + 5529 + 283 + 캡션 9827 = 다음 문단 64236).
    let caption_hu = table.caption.as_ref().map_or(0, |caption| {
        use crate::model::shape::CaptionDirection;
        if matches!(
            caption.direction,
            CaptionDirection::Top | CaptionDirection::Bottom
        ) {
            to_hu(crate::renderer::composer::caption_height_px_in_context(
                &table.caption,
                Some(styles),
                dpi,
            )) + i64::from(caption.spacing)
        } else {
            0
        }
    });
    let box_hu = i64::from(crate::renderer::float_placement::signed_hwpunit(
        table.common.vertical_offset,
    )) + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + caption_hu
        + i64::from(table.outer_margin_bottom);
    let from_para_top = first - to_hu(spacing_before_px) + box_hu;
    let from_line_top = first + box_hu;
    // 다음 문단은 표 바깥 상자 아래에서 자기 앞 간격을 더해 시작하거나, 그 간격을 표 아래
    // 띠에 흡수해 바로 시작한다(위 64쪽 문단 564: 앞 간격 400 없이 64236). 어느 쪽이든
    // 문단 위끝 증언이 글줄 위끝 증언과 갈릴 때만 문단 위끝을 쓴다.
    let proves = |successor: i64| {
        (successor - from_para_top).abs() <= 2 && (successor - from_line_top).abs() > 2
    };
    if proves(next_first - to_hu(next_spacing)) {
        Some(false)
    } else if proves(next_first) {
        Some(true)
    } else {
        None
    }
}

/// 글 있는 호스트의 자리차지 표가 글줄 아래에 놓이고, 다음 문단 첫 저장 줄이 호스트 첫 줄에서
/// 잰 표 바깥 아래끝과 같으면 그 끝이 후속 줄 원점이다. 호스트 아래 간격과 다음 문단 앞 간격을
/// 다시 더하지 않는다(성북구 자원순환집행계획 140쪽 문단 1310 → 1311: 호스트 첫 줄 3056,
/// 다음 문단 29785, 차 356.4px = 표 바깥 아래끝 − 첫 줄 원점, 한/글 2020 Print 같은 자리).
/// 글줄이 표 아래로 이어지거나 저장 줄이 합성·편집된 문단은 증언으로 쓰지 않는다.
/// 저장 사다리가 호스트와 표 위끝 사이 틈에 둔 문단은 표보다 앞 흐름이라 건너뛰고,
/// 그 뒤 첫 문단을 후속 문단으로 본다(168쪽 문단 1558: 틈의 빈 문단 1559 를 지나
/// 문단 1560 저장 29229 = [표 7-1] 바깥 아래끝, 한/글 2020 Print 같은 자리).
fn stored_successor_at_float_bottom(
    mut placement: crate::renderer::float_placement::ParagraphFloatPlacement,
    para: &crate::model::paragraph::Paragraph,
    following: &[crate::model::paragraph::Paragraph],
    table: &crate::model::table::Table,
    host_text_top: f64,
    available_height: f64,
    dpi: f64,
) -> crate::renderer::float_placement::ParagraphFloatPlacement {
    use crate::model::paragraph::LineSeg;
    let offset = signed_hwpunit(table.common.vertical_offset);
    let host_vpos = para.line_segs.first().map(|line| line.vertical_pos);
    let Some(next) = following.iter().find(|next| {
        !host_vpos.is_some_and(|host| {
            super::super::deferred_float_flow::stored_paragraph_fits_float_gap(next, host, offset)
        })
    }) else {
        return placement;
    };
    let valid = |p: &crate::model::paragraph::Paragraph| {
        !p.stored_text_partition_is_dirty()
            && !p.cell_format_vpos_dirty
            && !p.line_segs.is_empty()
            && p.line_segs
                .iter()
                .all(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0)
    };
    if placement.stored_successor_line_origin.is_some()
        || !para_has_visible_text(para)
        || !valid(para)
        || !valid(next)
        // 뒤 문단이 자기 자리차지 표를 달고 있어도 첫 줄은 앞 표 바깥 아래끝에서 시작한다
        // (문서 #583 166쪽: 47763 − 앞 간격 350 + 오프셋 1425 + 표 상자 3582 = 뒤 줄 52420).
        || !next.controls.iter().all(|control| matches!(control, Control::Table(next_table)
            if crate::renderer::float_placement::is_para_topbottom_float(&next_table.common)))
        || table.common.treat_as_char
        || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        || placement.occupied_bottom > available_height + 0.5
    {
        return placement;
    }
    let first = para.line_segs[0].vertical_pos;
    let last = &para.line_segs[para.line_segs.len() - 1];
    let next_first = next.line_segs[0].vertical_pos;
    if next_first <= last.vertical_pos {
        return placement;
    }
    let host_bottom = host_text_top
        + hwpunit_to_px(
            last.vertical_pos
                .saturating_add(last.line_height.max(0))
                .saturating_sub(first),
            dpi,
        );
    let successor = host_text_top + hwpunit_to_px(next_first.saturating_sub(first), dpi);
    // 글줄과 표 사이 틈에 뒤 문단의 줄이 들어가면 그 문단은 틈에서 시작한다. 자기 표를 단 뒤
    // 문단의 줄이 표 아래에 기록돼 있어도 그 표의 기준이 되지 않는다(#11107: 세로 오프셋 4070 인
    // 표의 틈에 1000 줄이 놓이고 그 문단의 표는 다음 쪽으로 간다).
    if !next.controls.is_empty()
        && host_bottom
            + hwpunit_to_px(
                last.line_spacing.max(0) + next.line_segs[0].line_height.max(0),
                dpi,
            )
            <= placement.table_top + 0.5
    {
        return placement;
    }
    if host_bottom <= placement.table_top + 0.5
        && (successor - placement.occupied_bottom).abs() <= hwpunit_to_px(2, dpi)
    {
        placement.stored_successor_line_origin = Some(placement.occupied_bottom);
    }
    placement
}
