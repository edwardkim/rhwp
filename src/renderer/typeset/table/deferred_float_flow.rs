//! 이월한 부동 표의 호스트 글줄과 먼저 채운 본문을 같은 포맷 결과로 배치한다.

use crate::model::paragraph::ColumnBreakType;
use crate::renderer::float_placement::ParagraphFloatPlacement;
use crate::renderer::typeset::{
    is_para_topbottom_float, is_synthetic_line_seg, next_boundary_reverts_spacing_trim,
    para_has_non_whitespace_text, para_has_visible_text, para_near_rowbreak_table,
    spacing_trim_restorable, ComposedParagraph, PageItem, Paragraph, ResolvedStyleSet,
    TypesetEngine, TypesetState,
};

pub(in crate::renderer::typeset) const MAX_PREFILL: usize = 8;

impl TypesetEngine {
    pub(in crate::renderer::typeset) fn prefill_stored_float_text_prefix(
        &self,
        st: &mut TypesetState,
        host_index: usize,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        placement: ParagraphFloatPlacement,
    ) {
        let next_index = host_index + 1;
        let Some(next) = paragraphs.get(next_index) else {
            return;
        };
        let style_id = composed
            .get(next_index)
            .map_or(next.para_shape_id, |para| para.para_style_id);
        if st.prefilled_line_prefixes.contains_key(&next_index)
            || st.prefilled_paras.contains(&next_index)
            || styles
                .para_styles
                .get(style_id as usize)
                .is_some_and(|style| style.page_break_before)
        {
            return;
        }
        let format = self.format_paragraph(
            next,
            composed.get(next_index),
            styles,
            Some(st.inline_flow_column().width),
        );
        let Some(prefix) = crate::renderer::typeset::paragraph::plan_stored_float_text_prefix(
            &paragraphs[host_index],
            next,
            &format,
            next_index,
            placement,
            st.current_height,
            self.dpi,
        ) else {
            return;
        };
        let PageItem::PartialParagraph { end_line, .. } = prefix.item else {
            return;
        };
        st.record_prefilled_line_prefix(next_index, end_line);
        st.commit_split_paragraph_fragment(prefix);
    }

    pub(in crate::renderer::typeset) fn pre_emit_deferred_host_lines(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        composed_all: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        allow_empty_column: bool,
    ) -> bool {
        self.pre_emit_deferred_host_lines_until(
            st,
            para_idx,
            para,
            composed_all,
            styles,
            allow_empty_column,
            None,
        )
    }

    /// `moved_table`: 표만 다음 쪽으로 넘기는 호출자의 표다. 저장 사다리가 호스트의 줄 `k` 에서
    /// vpos 를 되감고 그 줄이 새 쪽에서 표 바깥 상자(위 여백 + 높이 + 아래 여백) 아래에서
    /// 시작하면, 줄 `k..` 는 한/글이 넘긴 표 아래에 둔 줄이다. 그 앞 줄만 이 쪽에 내고 판정하며,
    /// 남은 줄은 표를 놓은 뒤 낸다(#9698). 되감긴 줄이 표 위에 있으면 이 분할을 하지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn pre_emit_deferred_host_lines_until(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        composed_all: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        allow_empty_column: bool,
        moved_table: Option<&crate::model::table::Table>,
    ) -> bool {
        if st.col_count != 1 || (!allow_empty_column && st.current_items.is_empty()) {
            return false;
        }
        if st.pre_emitted_host_paras.contains(&para_idx) {
            return true;
        }
        let already_emitted = st.current_items.iter().any(|item| {
            matches!(item, PageItem::FullParagraph { para_index }
                | PageItem::PartialParagraph { para_index, start_line: 0, .. }
                if *para_index == para_idx)
        });
        if already_emitted {
            st.mark_pre_emitted_host(para_idx);
            return true;
        }
        let col_w = st
            .layout
            .column_areas
            .get(st.current_column as usize)
            .map(|a| a.width)
            .unwrap_or(st.layout.body_area.width);
        let host_fmt = self.format_paragraph(para, composed_all.get(para_idx), styles, Some(col_w));
        let all_lines = host_fmt.line_heights.len();
        let stored_ladder = (st.profile.hwp5_stored_pagination_layout()
            || st.profile.hwpx_stored_layout())
            && !st.profile.session_edited()
            && !para.stored_text_partition_is_dirty()
            && para.line_segs.len() == all_lines
            && para.line_segs.iter().all(|seg| !is_synthetic_line_seg(seg));
        let stored_rewind = moved_table.filter(|_| stored_ladder).and_then(|table| {
            let line = (1..all_lines).find(|&line| {
                para.line_segs[line].vertical_pos < para.line_segs[line - 1].vertical_pos
            })?;
            let table_box = i64::from(table.outer_margin_top)
                + i64::from(table.common.height)
                + i64::from(table.outer_margin_bottom);
            (i64::from(para.line_segs[line].vertical_pos) >= table_box).then_some(line)
        });
        let host_lines = stored_rewind.unwrap_or(all_lines);
        let host_h = host_fmt.line_advances_sum(0..host_lines);
        // [Task #1763] 저장 flow 로 같은 쪽 후보임이 확인된 경우와 동일하게, host
        // 줄 자체는 추가 안전마진 없이 본문 가용 높이로 판정한다.
        //
        // [#6184] 단 **fit 판정에는 말미 줄간격을 빼고** 잰다 — 쪽 마지막 줄 뒤에는
        // 다음 줄이 없으므로 그 간격은 쪽을 채우지 않는다(#359 의 `height_for_fit`
        // 규약이고, 바로 아래 후속 문단 루프도 이미 그 값을 쓴다). 포함해서 재면
        // 156489124 pi=324 가 24.0px 로 잡혀 잔여 16.6px 를 넘겨 탈락하고, 줄이
        // 표와 함께 다음 쪽으로 밀려 그 쪽 흐름표 위에 겹쳐 그려진다. 한글은 같은
        // 줄을 1031.2..1047.2 로 본문 하단(1046.9)을 0.3px 넘겨 놓는다 — 말미
        // 간격을 요구하지 않는다는 뜻이다. 누적(advance)은 종전대로 전량.
        // [#8997] 글자가 없는(공백뿐인) host 줄은 그린 높이가 없어 쪽 아래 띠와 겹치지 않는다
        // (한/글 쪽 아래 판정은 줄 상자가 아니라 그린 글자 아래끝). 줄 전진은 그대로 소비한다
        // (1543000-202100035 s2 pi893: 공백 한 칸 host 줄 [710.7, 725.0] 이 89쪽에 남고 뒤 빈
        // 문단 pi894 저장 vpos 55334 = host 53304 + 줄 하나).
        let host_fit = if !para_has_non_whitespace_text(para) {
            0.0
        } else if stored_rewind.is_some() {
            host_h
                - host_fmt
                    .line_spacings
                    .get(host_lines.saturating_sub(1))
                    .copied()
                    .unwrap_or(0.0)
                    .max(0.0)
        } else {
            host_fmt.height_for_fit.min(host_h)
        };
        if host_lines == 0 || st.current_height + host_fit > st.available_height() {
            return false;
        }
        st.append_item(PageItem::PartialParagraph {
            para_index: para_idx,
            start_line: 0,
            end_line: host_lines,
        });
        st.advance_flow_by(host_h);
        st.mark_pre_emitted_host(para_idx);
        if stored_rewind.is_some() {
            // 되감긴 줄은 넘긴 표 아래에서 시작한다. 이 쪽에 남은 앞 줄 높이는 표 쪽의 오프셋
            // 감액(#2015)·쪽 경계 오프셋 소진 판정 근거가 아니다(#9060 과 같은 계약).
            st.record_pre_emitted_host_tail(para_idx, (host_lines, all_lines));
            return true;
        }
        // [#2015] vert_offset 이중계상 보정용 host 높이 기록.
        let host_trailing_spacing = host_fmt
            .line_spacings
            .last()
            .copied()
            .unwrap_or(0.0)
            .max(0.0);
        st.record_pre_emitted_host_height(para_idx, host_h, host_h - host_trailing_spacing);
        true
    }

    /// 저장 사다리가 없는 빈 호스트도 자신의 글줄을 현재 쪽에 남긴다.
    /// 부모 셀의 원자 밴드 또는 계산된 자리차지 표의 첫 내용이 실제 이월되는 경로에서만 사용한다.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn prefill_computed_deferred_float(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs_all: &[Paragraph],
        composed_all: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        allow_empty_column: bool,
    ) {
        if para_has_visible_text(para)
            || !crate::renderer::para_has_no_stored_line_segs(para)
            || !self.pre_emit_deferred_host_lines(
                st,
                para_idx,
                para,
                composed_all,
                styles,
                allow_empty_column,
            )
        {
            return;
        }
        self.prefill_computed_float_successors(
            st,
            para_idx,
            para,
            paragraphs_all,
            composed_all,
            styles,
        );
    }

    /// 호스트 프레임은 남고 독립 자식만 전량 이월될 때도 같은 후속 흐름을 채운다.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn prefill_computed_float_successors(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs_all: &[Paragraph],
        composed_all: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
    ) -> bool {
        if st.col_count != 1
            || st.current_items.is_empty()
            || para_has_visible_text(para)
            || !crate::renderer::para_has_no_stored_line_segs(para)
        {
            return false;
        }
        for next_idx in (para_idx + 1)..paragraphs_all.len().min(para_idx + 1 + MAX_PREFILL) {
            let next = &paragraphs_all[next_idx];
            if !next.controls.is_empty()
                || next.column_type != ColumnBreakType::None
                || !crate::renderer::para_has_no_stored_line_segs(next)
                || !self.try_append_prefilled_paragraph(
                    st,
                    next_idx,
                    paragraphs_all,
                    composed_all,
                    styles,
                )
            {
                break;
            }
        }
        true
    }

    /// 문단 기준 위아래 배치 표의 첫 조각 위 빈 공간에 들어가는 후속 문단을 먼저 채운다.
    ///
    /// 위아래 배치 개체는 자기 세로 띠와 겹치는 줄만 띠 아래로 보낸다. 표가 host 줄에서
    /// 양수 오프셋만큼 아래에서 시작하면, 저장 줄이 그 띠 위끝 전에 끝나는 후속 문단은
    /// host 와 표 사이에 놓인다. 순차 조판은 표 조각을 먼저 내보내므로, 표가 나뉘는
    /// 경우 그 문단들이 다음 쪽 이어진 조각 뒤로 밀린다. 여기서 같은 쪽에 먼저 내보내고,
    /// 채운 높이를 host 선방출 높이에 더해 표 예산·배치의 오프셋 감액이 같은 원점을 쓴다.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn fill_float_band_gap_successors(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        table: &crate::model::table::Table,
        table_top: f64,
        paragraphs_all: &[Paragraph],
        composed_all: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
    ) {
        let v_off = crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset);
        if st.col_count != 1
            || st.profile.session_edited()
            || table.common.treat_as_char
            || !is_para_topbottom_float(&table.common)
            || v_off <= 0
            || !table_top.is_finite()
        {
            return;
        }
        // 저장 줄이 있는 host 는 저장 사다리가, 저장 줄이 없는 host 는 지금 조판한 줄 높이가
        // 「후속 문단이 띠 위끝 전에 끝난다」의 근거다. 두 근거를 섞지 않는다.
        let host_stored = para
            .line_segs
            .iter()
            .find(|ls| !is_synthetic_line_seg(ls))
            .map(|seg| seg.vertical_pos);
        if host_stored.is_some()
            && !(st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
        {
            return;
        }
        let col_w = st
            .layout
            .column_areas
            .get(st.current_column as usize)
            .map(|a| a.width)
            .unwrap_or(st.layout.body_area.width);
        let start = st.current_height;
        let mut last_trailing_spacing = 0.0;
        let end = paragraphs_all.len().min(para_idx + 1 + MAX_PREFILL);
        for next_idx in (para_idx + 1)..end {
            let next = &paragraphs_all[next_idx];
            if !next.controls.is_empty() || next.column_type != ColumnBreakType::None {
                break;
            }
            if let Some(host_vpos) = host_stored {
                if !stored_paragraph_fits_float_gap(next, host_vpos, v_off) {
                    break;
                }
            } else if !crate::renderer::para_has_no_stored_line_segs(next)
                || !para_has_visible_text(next)
            {
                // 저장 줄 없는 host 뒤에는 저장 줄 없는 글 문단만 지금 높이로 틈에 넣는다.
                break;
            }
            let fmt_n =
                self.format_paragraph(next, composed_all.get(next_idx), styles, Some(col_w));
            if st.current_height + fmt_n.height_for_fit > table_top {
                break;
            }
            if !self.try_append_prefilled_paragraph(
                st,
                next_idx,
                paragraphs_all,
                composed_all,
                styles,
            ) {
                break;
            }
            last_trailing_spacing = fmt_n.line_spacings.last().copied().unwrap_or(0.0).max(0.0);
        }
        let filled = st.current_height - start;
        if filled > 0.0 {
            let host_h = st
                .pre_emitted_host_heights
                .get(&para_idx)
                .copied()
                .unwrap_or(0.0);
            // 마지막 채운 줄의 말미 간격은 표 위 여백을 점유하지 않는다.
            let content_h = host_h + filled - last_trailing_spacing;
            st.record_pre_emitted_host_height(para_idx, host_h + filled, content_h);
        }
    }

    /// 저장/재조판 경로가 같은 포맷·말미 간격·실제 본문 전진을 소비한다.
    pub(in crate::renderer::typeset) fn try_append_prefilled_paragraph(
        &self,
        st: &mut TypesetState,
        next_idx: usize,
        paragraphs_all: &[Paragraph],
        composed_all: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let next = &paragraphs_all[next_idx];
        let col_w = st
            .layout
            .column_areas
            .get(st.current_column as usize)
            .map(|a| a.width)
            .unwrap_or(st.layout.body_area.width);
        let fmt_n = self.format_paragraph(next, composed_all.get(next_idx), styles, Some(col_w));
        if st.current_height + fmt_n.height_for_fit > st.available_height() {
            return false;
        }
        let trim_sb =
            !st.profile.hwp3_layout() && !para_near_rowbreak_table(paragraphs_all, next_idx);
        st.append_item(PageItem::FullParagraph {
            para_index: next_idx,
        });
        st.advance_flow_by(fmt_n.flow_advance_height(
            next,
            st.col_count,
            trim_sb,
            st.vpos_ladder_dirty
                || st.vpos_page_base.or(st.vpos_lazy_base).is_none()
                || !spacing_trim_restorable(paragraphs_all, next_idx)
                || next_boundary_reverts_spacing_trim(
                    st.profile.hwpx_stored_layout() && !st.profile.hwp3_layout(),
                    paragraphs_all,
                    styles,
                    next_idx,
                    self.dpi,
                ),
            false,
        ));
        st.mark_prefilled_paragraph(next_idx);
        true
    }
}

/// 저장 글줄 끝이 원본 호스트 뒤, 자리차지 표의 위끝 앞에 속하는지 확인한다.
pub(in crate::renderer::typeset) fn stored_paragraph_fits_float_gap(
    paragraph: &Paragraph,
    host_vpos: i32,
    offset: i32,
) -> bool {
    if !paragraph.controls.is_empty()
        || paragraph.column_type != ColumnBreakType::None
        || paragraph.stored_text_partition_is_dirty()
        || paragraph.cell_format_vpos_dirty
        || paragraph.line_segs.iter().any(is_synthetic_line_seg)
        || paragraph
            .line_segs
            .windows(2)
            .any(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
    {
        return false;
    }
    paragraph
        .line_segs
        .first()
        .zip(paragraph.line_segs.last())
        .is_some_and(|(first, last)| {
            first.vertical_pos > host_vpos
                && !first.is_first_line_of_page()
                && !first.is_first_line_of_column()
                && last.vertical_pos.saturating_add(last.line_height)
                    <= host_vpos.saturating_add(offset)
        })
}

impl TypesetEngine {
    /// [#9833] 문단 기준 양수 오프셋의 어울림(Square) 표가 첫 조각에서 쪽 끝을 만나면,
    /// 원본이 그 조각 옆 좁은 차선에 저장한 뒤 문단은 같은 쪽에 남는다.
    ///
    /// 한/글은 어울림 표로 흐름을 밀지 않고 표 옆 공간에 줄을 좁혀 둔다(저장 LineSeg 가 그 결과).
    /// 저장 줄이 host 뒤로 끊김 없이 이어지고(되감김 없음), 모든 줄이 「단 폭 − 표 폭」 이하의
    /// 차선이며 현재 쪽 본문 안에서 끝날 때만 그 문단을 현재 쪽 항목으로 확정한다. 쪽을 넘기기
    /// 직전이므로 흐름은 전진시키지 않는다(농업 직업교육 07362 62쪽 문단 205·206: sw 1606·2606,
    /// 표 폭 35402 / 단 폭 39232, 다음 문단 207 은 저장 vpos 0 의 새 쪽).
    pub(in crate::renderer::typeset) fn keep_square_fragment_lane_successors(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        table: &crate::model::table::Table,
        paragraphs_all: &[Paragraph],
    ) {
        if !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            || st.profile.session_edited()
            || st.col_count != 1
            || table.common.text_wrap != crate::model::shape::TextWrap::Square
            || crate::renderer::layout::table_layout::para_relative_float_table_lead(
                table, self.dpi,
            ) <= 0.0
            || para.stored_text_partition_is_dirty()
            || para.line_segs.is_empty()
            || para.line_segs.iter().any(is_synthetic_line_seg)
        {
            return;
        }
        let col_w = st
            .layout
            .column_areas
            .get(st.current_column as usize)
            .map(|a| a.width)
            .unwrap_or(st.layout.body_area.width);
        let column_hu = i64::from(crate::renderer::px_to_hwpunit(col_w, self.dpi));
        let base = i64::from(st.vpos_page_base.or(st.vpos_lazy_base).unwrap_or(0));
        let body_end = base
            + i64::from(crate::renderer::px_to_hwpunit(
                st.layout.body_area.height,
                self.dpi,
            ));
        let Some(mut previous) = para.line_segs.last().map(|line| line.vertical_pos) else {
            return;
        };
        let end = paragraphs_all.len().min(para_idx + 1 + MAX_PREFILL);
        for next_idx in (para_idx + 1)..end {
            let next = &paragraphs_all[next_idx];
            let lane_lines = !next.line_segs.is_empty()
                && next.controls.is_empty()
                && next.column_type == ColumnBreakType::None
                && !next.stored_text_partition_is_dirty()
                && !next.cell_format_vpos_dirty
                && next.line_segs.iter().all(|line| {
                    let ok = !is_synthetic_line_seg(line)
                        && line.vertical_pos > previous
                        && crate::renderer::float_placement::square_offset_table_lane_line(
                            table, line, column_hu, self.dpi,
                        )
                        && i64::from(line.vertical_pos) + i64::from(line.line_height) <= body_end;
                    previous = line.vertical_pos;
                    ok
                });
            if !lane_lines {
                break;
            }
            st.append_item(PageItem::FullParagraph {
                para_index: next_idx,
            });
            st.mark_prefilled_paragraph(next_idx);
        }
    }
}

impl TypesetEngine {
    /// [#9833] 표 옆 차선의 뒤 문단을 첫 조각 쪽에 남긴 어울림 표는, 이어지는 쪽에서도
    /// 흐름을 밀지 않는 띠다. 이어진 조각만 놓인 쪽에서 다음 저장 문단이 vpos 0(새 쪽
    /// 원점)과 표 옆 차선으로 시작하면, 한/글처럼 그 문단을 쪽 위끝의 저장 원점에 두고
    /// 이어진 조각은 배타 띠로만 남긴다(07362 63쪽: 조각 옆 문단 207~209 sw 2606, 211 제목은
    /// 저장 vpos 16424 = 본문 위끝 + 219.0px).
    pub(in crate::renderer::typeset) fn rebase_square_continuation_band(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        table: &crate::model::table::Table,
        paragraphs_all: &[Paragraph],
    ) {
        if !st.prefilled_paras.contains(&(para_idx + 1))
            || !matches!(
                st.current_items.as_slice(),
                [PageItem::PartialTable { para_index, is_continuation: true, .. }]
                    if *para_index == para_idx
            )
        {
            return;
        }
        let Some(next) = ((para_idx + 1)..paragraphs_all.len())
            .find(|index| !st.prefilled_paras.contains(index))
            .and_then(|index| paragraphs_all.get(index))
        else {
            return;
        };
        let col_w = st
            .layout
            .column_areas
            .get(st.current_column as usize)
            .map(|a| a.width)
            .unwrap_or(st.layout.body_area.width);
        let column_hu = i64::from(crate::renderer::px_to_hwpunit(col_w, self.dpi));
        if !crate::renderer::float_placement::square_continuation_band_successor(
            table, next, column_hu, self.dpi,
        ) {
            return;
        }
        let band_bottom = st.current_height;
        st.register_square_band(0.0, band_bottom);
        st.align_flow_to(0.0);
        st.record_vpos_page_origin(Some(0));
        st.record_vpos_origin_provenance(true);
    }
}
