//! 이월한 부동 표의 호스트 글줄과 먼저 채운 본문을 같은 포맷 결과로 배치한다.

use crate::model::control::Control;
use crate::model::paragraph::ColumnBreakType;
use crate::renderer::float_placement::ParagraphFloatPlacement;
use crate::renderer::typeset::paragraph::metrics::FormattedParagraph;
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
        next_index: usize,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        placement: ParagraphFloatPlacement,
    ) {
        self.prefill_stored_text_prefix(
            st, host_index, next_index, paragraphs, composed, styles, placement, false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn prefill_stored_text_prefix(
        &self,
        st: &mut TypesetState,
        host_index: usize,
        next_index: usize,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        placement: ParagraphFloatPlacement,
        cut_at_bottom: bool,
    ) {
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
            cut_at_bottom,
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

    /// 한 쪽보다 큰 쪽 경계 나눔 표가 기준 문단의 쪽에서 시작하지 않고 통째로 다음 쪽부터 놓인
    /// 저장 형상이면, 기준 문단과 뒤 글줄을 이 쪽에 먼저 놓고 새 쪽을 연다.
    ///
    /// 표가 이 쪽에서 시작하면 그 띠에 걸친 줄은 표 아래로 밀린다. 기준 문단과 뒤 문단의 저장
    /// 줄이 그 띠를 지나 쪽 끝까지 끊김 없이 이어지고, 이어지는 문단의 어느 줄이 새 쪽의 0보다
    /// 큰 자리에서 되감기면 그 위를 차지한 개체는 이 표뿐이다(문서 #592 25~27쪽, 한/글 2020 Print:
    /// 기준 두 줄 51040·52800, 빈 줄 54560, 다음 문단 56320 → 47875, 표는 26쪽 맨 위에서 시작).
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn open_page_for_oversized_moved_float(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        fmt: &FormattedParagraph,
        table: &crate::model::table::Table,
        effective_height: f64,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
    ) -> bool {
        if st.col_count != 1
            || st.current_items.is_empty()
            || st.profile.session_edited()
            || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            || st.pre_emitted_host_paras.contains(&para_idx)
            || st.current_footnote_height > 0.0
            || !is_para_topbottom_float(&table.common)
            || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
            || table.common.vert_align != crate::model::shape::VertAlign::Top
            || !para_has_non_whitespace_text(para)
            || para.line_segs.len() != fmt.line_count()
            || para
                .controls
                .iter()
                .filter(|control| {
                    !crate::renderer::float_placement::control_leaves_table_anchor_empty(control)
                })
                .count()
                != 1
        {
            return false;
        }
        let px = |value: i32| crate::renderer::hwpunit_to_px(value, self.dpi);
        let outer_top = i32::from(table.outer_margin_top);
        if px(outer_top + i32::from(table.outer_margin_bottom)) + effective_height
            <= st.base_available_height()
            || crate::renderer::float_placement::stored_box_fills_page(
                para,
                table,
                st.base_available_height(),
                self.dpi,
            )
        {
            return false;
        }
        let real = |p: &Paragraph| {
            !p.stored_text_partition_is_dirty()
                && !p.cell_format_vpos_dirty
                && !p.line_segs.is_empty()
                && p.line_segs.iter().all(|line| {
                    !is_synthetic_line_seg(line) && line.vertical_pos >= 0 && line.line_height > 0
                })
        };
        if !real(para) {
            return false;
        }
        let gap = |before: &Paragraph, after: &Paragraph| {
            let style = |p: &Paragraph| styles.para_styles.get(p.para_shape_id as usize);
            Some(crate::renderer::px_to_hwpunit(
                style(before)?.spacing_after + style(after)?.spacing_before,
                self.dpi,
            ))
        };
        let end = |line: &crate::model::paragraph::LineSeg| {
            i64::from(line.vertical_pos)
                + i64::from(line.line_height)
                + i64::from(line.line_spacing)
        };
        let host = &para.line_segs[0];
        let base = st.vpos_page_base.or(st.vpos_lazy_base).unwrap_or(0);
        let origin = st.vpos_col_anchor + px(host.vertical_pos.saturating_sub(base));
        if (origin - st.current_height - fmt.spacing_before).abs() > self.dpi / 7200.0
            || para
                .line_segs
                .windows(2)
                .any(|pair| end(&pair[0]) != i64::from(pair[1].vertical_pos))
        {
            return false;
        }
        // 이 쪽에 남는 마지막 저장 줄과 되감기는 (문단, 줄)을 찾는다.
        let mut last = &para.line_segs[para.line_segs.len() - 1];
        let mut restart = None;
        for index in para_idx + 1..paragraphs.len().min(para_idx + 1 + MAX_PREFILL) {
            let next = &paragraphs[index];
            if !real(next) || !next.controls.is_empty() || next.column_type != ColumnBreakType::None
            {
                return false;
            }
            let first = &next.line_segs[0];
            if first.vertical_pos < last.vertical_pos {
                restart = Some((index, 0, first.vertical_pos));
                break;
            }
            if gap(&paragraphs[index - 1], next).map(i64::from)
                != Some(i64::from(first.vertical_pos) - end(last))
            {
                return false;
            }
            let broken = (1..next.line_segs.len()).find(|&line| {
                let (above, here) = (&next.line_segs[line - 1], &next.line_segs[line]);
                end(above) != i64::from(here.vertical_pos)
            });
            if let Some(line) = broken {
                let here = next.line_segs[line].vertical_pos;
                if here >= next.line_segs[line - 1].vertical_pos {
                    return false;
                }
                last = &next.line_segs[line - 1];
                restart = Some((index, line, here));
                break;
            }
            last = &next.line_segs[next.line_segs.len() - 1];
        }
        let Some((restart_index, restart_line, restart_vpos)) = restart else {
            return false;
        };
        // 둘째 줄 뒤에 앵커한 표는 그 줄에서 오프셋을 잰다(문서 #888 45쪽).
        let anchor = para
            .controls
            .iter()
            .position(
                |control| matches!(control, Control::Table(t) if std::ptr::eq(t.as_ref(), table)),
            )
            .and_then(|index| crate::renderer::layout::control_line_seg_index(para, index))
            .and_then(|line| para.line_segs.get(line))
            .unwrap_or(host);
        let table_top = anchor.vertical_pos
            + crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset)
            + outer_top;
        // 표가 이 쪽에 있었다면 남은 줄과 겹친다. 기준 줄 하나만 남으면 그 줄이 표 아래로 밀렸는지
        // 저장값으로 가릴 수 없고, 뒤 문단의 되감김은 표 끝 조각 아래의 자리일 수 있다
        // (pr-1674 5·7쪽: 기준 줄 27633, 다음 문단 25749, 표는 5쪽에서 시작).
        if restart_vpos <= 0
            || last.vertical_pos <= host.vertical_pos
            || table_top >= last.vertical_pos + last.line_height
            || !self.pre_emit_deferred_host_lines(st, para_idx, para, composed, styles, false)
        {
            return false;
        }
        for index in para_idx + 1..restart_index {
            if !self.try_append_prefilled_paragraph(st, index, paragraphs, composed, styles) {
                break;
            }
        }
        if restart_line > 0 && st.prefilled_paras.contains(&(restart_index - 1))
            || restart_index == para_idx + 1 && restart_line > 0
        {
            let page_end = st.available_height();
            self.prefill_stored_text_prefix(
                st,
                para_idx,
                restart_index,
                paragraphs,
                composed,
                styles,
                ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost,
                    anchor_y: origin,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: page_end,
                    occupied_bottom: page_end,
                },
                true,
            );
        }
        st.advance_column_or_new_page();
        true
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
        // [#10555] 앞 쪽에서 나뉘어 이 쪽에서 끝나는 표 조각 바로 뒤의 앵커는 이 쪽에 남고,
        // 다음 쪽으로 넘어간 문단 기준 표의 세로 오프셋은 이 앵커에서 쓰였다(#9060 규약).
        // 같은 쪽에서 시작한 표 뒤에서 넘친 앵커는 한/글이 표와 함께 다음 쪽 위끝으로 옮겨
        // 오프셋을 거기서 적용한다. 한/글 2020 대조(공개 보도자료 156555538 13쪽): 원본은
        // 표 위 선이 본문 위끝 + 바깥 여백 + 오프셋 2.1px 이고, 앞 표(pi=17)만 두 쪽에 걸치게
        // 늘린 변형은 오프셋 156·788HU 모두에서 본문 위끝 + 바깥 여백으로 붙는다.
        let follows_split_table_tail = matches!(
            st.current_items.last(),
            Some(PageItem::PartialTable {
                is_continuation: true,
                ..
            })
        );
        st.append_item(PageItem::PartialParagraph {
            para_index: para_idx,
            start_line: 0,
            end_line: host_lines,
        });
        st.advance_flow_by(host_h);
        st.mark_pre_emitted_host(para_idx);
        if follows_split_table_tail {
            st.mark_offset_spent_host(para_idx);
        }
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
            if st.prefilled_paras.contains(&next_idx) {
                continue;
            }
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

    /// 저장 줄 없는 빈 호스트의 표 위 틈에 호스트 줄과 다음 글 문단이 함께 들어가는지.
    pub(in crate::renderer::typeset) fn computed_empty_host_gap_takes_successor(
        &self,
        st: &TypesetState,
        para_idx: usize,
        placement: &ParagraphFloatPlacement,
        paragraphs_all: &[Paragraph],
        composed_all: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
    ) -> bool {
        let crate::renderer::float_placement::ParagraphFloatFlow::ComputedEmptyHost {
            line_advance,
            outer_box_top,
        } = placement.flow
        else {
            return false;
        };
        let next_idx = para_idx + 1;
        let Some(next) = paragraphs_all.get(next_idx) else {
            return false;
        };
        if st.col_count != 1
            || st.profile.session_edited()
            || !next.controls.is_empty()
            || next.column_type != ColumnBreakType::None
            || !crate::renderer::para_has_no_stored_line_segs(next)
            || !para_has_visible_text(next)
        {
            return false;
        }
        let format = self.format_paragraph(
            next,
            composed_all.get(next_idx),
            styles,
            Some(st.inline_flow_column().width),
        );
        placement.anchor_y + line_advance + format.height_for_fit <= outer_box_top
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

/// 글자 없는 기준 줄과 뒤 빈 줄이 오프셋이 만든 표 위 틈에 저장된 표의 배치.
/// 틈 다음 문단의 저장 줄이 `기준 줄 + 오프셋 + 바깥 상자` 에 있을 때만 인정한다.
pub(in crate::renderer::typeset) fn stored_gap_host_placement(
    paragraphs: &[Paragraph],
    para_idx: usize,
    para: &Paragraph,
    table: &crate::model::table::Table,
    origin: f64,
    measured_height: f64,
    dpi: f64,
) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
    let host = para.line_segs.first()?.vertical_pos;
    let offset = crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset);
    let following = paragraphs.get(para_idx + 1..)?;
    let gap = following
        .iter()
        .take(MAX_PREFILL)
        .take_while(|next| stored_paragraph_fits_float_gap(next, host, offset))
        .count();
    if gap == 0 {
        return None;
    }
    crate::renderer::float_placement::ParagraphFloatPlacement::from_gap_host(
        para,
        following.get(gap)?,
        table,
        origin,
        measured_height,
        dpi,
    )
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
