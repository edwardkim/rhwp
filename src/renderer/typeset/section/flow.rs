//! 구역 문단 처리의 place_paragraph_flow 단계. 조건·예약·발행 순서를 유지한다.
use crate::renderer::typeset::{
    controls::wrap_flow, hwpunit_to_px, is_synthetic_line_seg,
    native_hwp5_first_footnote_overlap_break_line, next_paragraph_stored_origin, notes,
    original_hwpx_tac_filled_page_keeps_short_trail, synth_square_wrap_rects, ComposedParagraph,
    Control, Issue2424TypesetProfile, MeasuredTable, PageDef, PageItem, Paragraph,
    ResolvedStyleSet, TypesetEngine, TypesetState,
};
/// A blank following a page-anchored table still needs a physical writing
/// lane. The saved host does not reserve a table placed near the column bottom.
/// Use the measured table frame when neither side can hold even one glyph.
pub(super) fn trailing_blank_after_full_column_square_table(
    st: &TypesetState,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    measured: &[MeasuredTable],
    dpi: f64,
) -> Option<f64> {
    use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
    use crate::renderer::page_layout::LayoutRect;
    if !st.profile.hwp5_stored_pagination_layout()
        || st.profile.session_edited()
        || st.col_count < 2
        || !para.text.is_empty()
        || !para.controls.is_empty()
        || para.stored_text_partition_is_dirty()
    {
        return None;
    }
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    if is_synthetic_line_seg(line) || line.line_height <= 0 {
        return None;
    }
    let last = st.current_items.iter().rev().find(|item| {
        !matches!(item, PageItem::FullParagraph { para_index } if paragraphs.get(*para_index)
            .is_some_and(|p| p.text.is_empty() && p.controls.is_empty()))
    })?;
    let PageItem::Table {
        para_index,
        control_index,
    } = *last
    else {
        return None;
    };
    let host = paragraphs.get(para_index)?;
    let Control::Table(table) = host.controls.get(control_index)? else {
        return None;
    };
    let common = &table.common;
    if !host.text.is_empty()
        || host.stored_text_partition_is_dirty()
        || common.treat_as_char
        || common.text_wrap != TextWrap::Square
        || !matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
        || common.vert_align != VertAlign::Top
        || table.caption.is_some()
    {
        return None;
    }
    let column = st.inline_flow_column();
    let paper = LayoutRect {
        x: 0.0,
        y: 0.0,
        width: st.layout.page_width,
        height: st.layout.page_height,
    };
    let frame = crate::renderer::float_placement::ObjectPlacementFrame {
        container: &column,
        column: &column,
        body: &st.layout.body_area,
        paper: &paper,
        paragraph_y: column.y,
        alignment: crate::model::style::Alignment::Left,
        dpi,
        page_number: 0,
    }
    .page_anchored_square_table_exclusion(table)?;
    let hu = |px| crate::renderer::px_to_hwpunit(px, dpi);
    let (left, right) = (hu(column.x), hu(column.x + column.width));
    if frame.horizontal.start - left >= line.line_height
        || right - frame.horizontal.end >= line.line_height
    {
        return None;
    }
    let mt = measured
        .iter()
        .find(|m| m.para_index == para_index && m.control_index == control_index)?;
    let growth = (mt.total_height - hwpunit_to_px(common.height as i32, dpi)).max(0.0);
    Some(hwpunit_to_px(frame.vertical.end, dpi) - column.y + growth)
}

/// 쪽 시작의 단 설정·책갈피 문단은 쪽과 단을 여는 데만 쓰일 수 있다.
/// 저장 행과 고정 줄 간격이 모두 0이면 글자 모양의 대체 높이를 더하지 않는다.
/// 단 나누기, 편집한 문단, 글이나 장식이 있는 문단은 본문 흐름에 남긴다.
fn zero_height_page_marker(para: &Paragraph, styles: &ResolvedStyleSet) -> bool {
    use crate::model::paragraph::ColumnBreakType;
    use crate::model::style::{BorderLineType, HeadType, LineSpacingType};

    if para.column_type != ColumnBreakType::Page
        || para.page_break_synthesized
        || !para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || !para
            .controls
            .iter()
            .any(|c| matches!(c, Control::ColumnDef(_)))
        || !para.controls.iter().all(|c| {
            matches!(
                c,
                Control::SectionDef(_) | Control::ColumnDef(_) | Control::Bookmark(_)
            )
        })
    {
        return false;
    }
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    let Some(style) = styles.para_styles.get(para.para_shape_id as usize) else {
        return false;
    };
    !is_synthetic_line_seg(line)
        && line.text_start == 0
        && line.vertical_pos == 0
        && line.column_start == 0
        && line.segment_width == 0
        && line.line_height == 0
        && line.text_height == 0
        && line.baseline_distance == 0
        && line.line_spacing == 0
        && style.line_spacing_type == LineSpacingType::Fixed
        && style.line_spacing == 0.0
        && style.spacing_before == 0.0
        && style.spacing_after == 0.0
        && style.head_type == HeadType::None
        && (style.border_fill_id == 0
            || styles
                .border_styles
                .get(style.border_fill_id as usize - 1)
                .is_some_and(|border| {
                    border
                        .borders
                        .iter()
                        .all(|line| line.line_type == BorderLineType::None)
                        && border.fill_color.is_none()
                        && border.pattern.is_none()
                        && border.gradient.is_none()
                        && border.image_fill.is_none()
                }))
}

impl TypesetEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_paragraph_flow_with_storage<S: crate::storage::Storage>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        measured_tables: &[MeasuredTable],
        page_def: &PageDef,
        has_table: bool,
        issue2424_ts_enabled: bool,
        issue2424_prof: &mut Issue2424TypesetProfile,
        storage: &S,
    ) -> Result<Option<notes::footnotes::boundary::NativeHwp5FootnoteBreak>, S::Error> {
        if st.profile.hwpx_stored_layout()
            && !st.profile.session_edited()
            && st.col_count == 1
            && st.current_items.is_empty()
            && st.current_height == 0.0
            && zero_height_page_marker(para, styles)
        {
            // 앞 단계의 쪽 나누기와 문단 주소는 유지하고 편집용 부호만 남긴다.
            st.hide_empty_paragraph_with_storage(para_idx, storage)?;
            st.append_item_with_storage(
                PageItem::FullParagraph {
                    para_index: para_idx,
                },
                storage,
            )?;
            return Ok(None);
        }
        let issue2424_branch_started = issue2424_ts_enabled.then(std::time::Instant::now);
        let mut native_hwp5_footnote_break = None;
        if !has_table {
            // --- 핵심: format → fits → place/split ---
            let col_w = st
                .layout
                .column_areas
                .get(st.current_column as usize)
                .map(|a| a.width)
                .unwrap_or(st.layout.body_area.width);
            // NO_LS 문서의 Square 그림 어울림 합성.
            // 저장 lineseg 가 없으면 어울림 기계(저장 cs/sw 매칭)가 서지 않아 텍스트가
            // 그림 위로 흐른다. 그림 사각형을 페이지 공간으로 기억해 두고(가로
            // 오프셋으로 앵커 단 밖에 놓이는 형상 포함), 현재 단과 교차하는 NO_LS
            // 문단을 감폭으로 측정하고 wrap_anchors 로 성형한다.
            let para_no_ls = !para.line_segs.iter().any(|seg| {
                seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            });
            let mut col_w = col_w;
            let synth_col_area = st
                .layout
                .column_areas
                .get(st.current_column as usize)
                .map(|a| (a.x, a.width));
            if st.profile.hwp5_stored_pagination_layout() && para_no_ls {
                if let Some((cax, _)) = synth_col_area {
                    let rects = synth_square_wrap_rects(para, cax, st.current_height, self.dpi);
                    st.extend_synthetic_wrap_rects(rects);
                }
                if let Some((cax, caw)) = synth_col_area {
                    if !st.wrap_synth_rects.is_empty() {
                        let cur = st.current_height;
                        let mut cs_px: f64 = 0.0;
                        let mut right_cut: f64 = caw;
                        for &(x0, x1, top, bottom) in &st.wrap_synth_rects {
                            // 시작 판정은 한 줄 높이(24px)까지 선행 허용 — 앵커 문단과
                            // 옆 단 텍스트의 y 가 정확히 일치하지 않는 저작 형상에서
                            // 항목 첫 줄이 미성형으로 그림과 겹치던 잔차 완화. 그보다
                            // 아래에서 시작하는 개체는 줄 단위 밴드 배제(아래 post-format
                            // 등록)가 담당한다 — 문단 전체 감폭은 첫 줄까지 밀어낸다.
                            // 소형 아이콘이 문단 첫 줄보다 아래에서 시작하면 문단
                            // 전체 감폭이 첫 줄까지 밀어낸다 — 줄 단위 밴드 배제
                            // (post-format 등록)가 담당하도록 여기서는 제외한다.
                            if bottom - top <= 40.0 && top > cur + 8.0 {
                                continue;
                            }
                            // 대형 개체는 문단 시작이 개체보다 위면 감폭하지 않는다 —
                            // 개체 위에 있는 제목 줄 문단이 개체 옆으로 밀리는 오폭 방지
                            // (선행 허용 창은 판정/그리기 눈금 오차보다 커서 위험).
                            if bottom - top > 40.0 && top > cur {
                                continue;
                            }
                            if cur + 40.0 < top || cur >= bottom - 1.0 {
                                continue;
                            }
                            let ox0 = x0.max(cax);
                            let ox1 = x1.min(cax + caw);
                            if ox1 - ox0 < 8.0 {
                                continue;
                            }
                            let left_gap = ox0 - cax;
                            let right_gap = cax + caw - ox1;
                            // 사각형은 원본의 좌우 바깥 여백까지 이미 포함한다.
                            // 별도 고정 간격을 얹으면 원점과 가용 폭이 함께
                            // 달라져 같은 배제 경계를 측정·paint에서 잃는다.
                            if right_gap >= left_gap {
                                cs_px = cs_px.max(ox1 - cax);
                            } else {
                                right_cut = right_cut.min(left_gap);
                            }
                        }
                        let sw_px = (right_cut - cs_px).max(0.0);
                        if (cs_px > 0.5 || right_cut < caw - 0.5) && sw_px >= caw * 0.25 {
                            st.register_following_wrap_anchor(
                                para_idx,
                                crate::renderer::pagination::WrapAnchorRef {
                                    anchor_para_index: para_idx,
                                    anchor_cs: crate::renderer::px_to_hwpunit(cs_px, self.dpi),
                                    anchor_sw: crate::renderer::px_to_hwpunit(sw_px, self.dpi),
                                    band_y_range: None,
                                    host_line_start: None,
                                },
                            );
                            let margin_left = styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |style| style.margin_left);
                            col_w = crate::renderer::synthetic_wrap_column_width(
                                col_w,
                                margin_left,
                                st.current_column_wrap_anchors.get(&para_idx),
                                self.dpi,
                            );
                        }
                    }
                }
            }
            // 현재 쪽에 방출한 그림이 저장 줄의 좁은 차선을 증명하면 구성과 paint가
            // 동일한 원본 줄을 소비한다. 다른 쪽/단의 그림이나 NO_LS host는 증거가 아니다.
            st.register_stored_side_wrap_anchor_with_storage(para_idx, para, storage)?;
            // [#6175] devel 의 known-square-band 인자를 그대로 전달한다 —
            // 위에서 좁힌 col_w(합성 어울림 감폭)와 함께 쓴다.
            self.format_next_stored_vpos.set(
                paragraphs
                    .get(para_idx + 1)
                    .and_then(|next| next_paragraph_stored_origin(para, next, styles, self.dpi)),
            );
            let formatted = self.format_paragraph_with_known_square_band_with_storage(
                para,
                composed.get(para_idx),
                styles,
                Some(col_w),
                st.wrap_around_derived_band
                    || st.current_column_wrap_anchors.contains_key(&para_idx),
                storage,
            );
            self.format_next_stored_vpos.set(None);
            let mut formatted = formatted?;
            // HWP5 컨테이너는 파서의 raw 출처 봉인으로 편집 여부를 확인할 수 있다.
            // HWPX/원본 HWP3는 같은 출처 봉인이 없으므로 이 저장 증언 경로에 넣지 않는다.
            // 편집 중 복제한 줄을 정상 저장 원점으로 믿지 않고 기존 소유자에 남긴다.
            if let Some(plan) = (st.profile.hwp5_container() && !st.profile.session_edited())
                .then(|| {
                    crate::renderer::inline_flow::plan_stored_empty_square_host(
                        para,
                        paragraphs.get(para_idx + 1),
                        st.host_wrap_column_width_hu(),
                        styles,
                        self.dpi,
                    )
                })
                .flatten()
            {
                formatted.use_square_host_plan(plan, self.dpi);
            }
            // 줄 단위 어울림 배제: 문단 시작은 개체 위이지만 뒷줄이 개체 사각형과
            // 교차하는 형상(출석부) — 문단 전체 감폭 대신 교차 y 밴드를 anchor 에
            // 실어 layout 이 교차하는 줄만 감폭한다.
            if st.profile.hwp5_stored_pagination_layout()
                && para_no_ls
                && !st.current_column_wrap_anchors.contains_key(&para_idx)
                && !st.wrap_synth_rects.is_empty()
            {
                if let Some((cax, caw)) = synth_col_area {
                    let cur = st.current_height;
                    let para_bottom = cur + formatted.height_for_fit;
                    for &(x0, x1, top, bottom) in &st.wrap_synth_rects {
                        // 소형 아이콘이 문단 첫 줄보다 아래에서 시작해 문단 안에서
                        // 끝나는 형상만 — 문단 전체 감폭 판정과 상보.
                        if bottom - top > 40.0 || top <= cur + 8.0 || top >= para_bottom {
                            continue;
                        }
                        let ox0 = x0.max(cax);
                        let ox1 = x1.min(cax + caw);
                        if ox1 - ox0 < 8.0 {
                            continue;
                        }
                        let left_gap = ox0 - cax;
                        let right_gap = cax + caw - ox1;
                        if right_gap < left_gap {
                            continue; // 우측 개체 형상은 미지원(현행 유지)
                        }
                        let cs_px = ox1 - cax;
                        let sw_px = caw - cs_px;
                        if sw_px < caw * 0.25 {
                            continue;
                        }
                        st.register_following_wrap_anchor(
                            para_idx,
                            crate::renderer::pagination::WrapAnchorRef {
                                anchor_para_index: para_idx,
                                anchor_cs: crate::renderer::px_to_hwpunit(cs_px, self.dpi),
                                anchor_sw: crate::renderer::px_to_hwpunit(sw_px, self.dpi),
                                band_y_range: Some((top - cur, bottom - cur)),
                                host_line_start: None,
                            },
                        );
                        break;
                    }
                }
            }
            native_hwp5_footnote_break =
                native_hwp5_first_footnote_overlap_break_line(&st, para, &formatted, self.dpi);
            let is_last_in_section = para_idx + 1 == paragraphs.len();
            // [Task #1027 Stage D] fit 직전 vpos 스냅으로 누적 drift 제거 (렌더러 정합).
            self.vpos_snap_current_height_with_storage(
                st,
                para_idx,
                paragraphs,
                composed,
                styles,
                formatted.spacing_before,
                storage,
            )?;
            // 높이 없는 쪽 부호 바로 뒤에 본문이 오면 본문도 단 상단에서 시작한다.
            // 저장 첫 줄이 용지의 본문 위끝과 앞 간격을 합한 위치면 그 간격을
            // 배치에도 전달한다. 중간에 단 나누기나 개체가 있으면 기존 흐름을 따른다.
            if st.current_height == 0.0
                && st.profile.hwpx_stored_layout()
                && !st.profile.session_edited()
                && matches!(st.current_items.as_slice(), [PageItem::FullParagraph { para_index }]
                    if *para_index + 1 == para_idx && st.hidden_empty_paras.contains(para_index)
                    && paragraphs[*para_index].column_type == crate::model::paragraph::ColumnBreakType::Page)
                && formatted.spacing_before > 0.0
                && !para.text.is_empty()
                && para.controls.is_empty()
                && !para.stored_text_partition_is_dirty()
                && matches!(para.line_segs.first(), Some(line) if !is_synthetic_line_seg(line)
                    && line.line_height > 0
                    && (hwpunit_to_px(line.vertical_pos, self.dpi) - st.layout.body_area.y
                        - formatted.spacing_before).abs() <= self.dpi / 7200.0)
            {
                let frame = crate::renderer::float_placement::StoredColumnTopSpacing {
                    before: formatted.spacing_before,
                    source_origin_hu: crate::renderer::px_to_hwpunit(
                        st.layout.body_area.y,
                        self.dpi,
                    ),
                };
                st.record_stored_column_top_spacing_with_storage(para_idx, frame, storage)?;
            }
            // 단 첫 줄이 완전한 자리차지 상자 뒤에 저장됐으면, 상자와 줄의
            // 닫힌 경계가 쪽 축 0을 인증한다. 그 줄의 양수 vpos를 쪽 원점으로
            // 빼면 뒤 본문이 올라가고 문단 내부의 다음 쪽 reset도 사라진다.
            let opening_float_line = (st.col_count == 1
                && st.current_items.is_empty()
                && !st.profile.session_edited()
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout()))
            .then(|| {
                let body = &st.layout.body_area;
                let paper = crate::renderer::page_layout::LayoutRect {
                    x: 0.0,
                    y: 0.0,
                    width: st.layout.page_width,
                    height: st.layout.page_height,
                };
                let frame = crate::renderer::float_placement::ObjectPlacementFrame {
                    container: body,
                    column: body,
                    body,
                    paper: &paper,
                    paragraph_y: body.y,
                    alignment: crate::model::style::Alignment::Left,
                    dpi: self.dpi,
                    page_number: 0,
                };
                frame.stored_topbottom_host_line_origin(para)
            })
            .flatten()
            .filter(|origin| {
                *origin >= formatted.spacing_before
                    && *origin + formatted.total_height - formatted.spacing_before
                        <= st.available_height()
            });
            let opening_page = (st.pages.len(), st.current_column);
            if let Some(origin) = opening_float_line {
                st.align_flow_to(origin - formatted.spacing_before);
                st.record_vpos_page_origin(Some(0));
                st.record_vpos_lazy_origin(None);
                st.record_vpos_column_anchor(0.0);
                st.record_stored_column_origin(Some((0, 0.0)));
                st.record_vpos_origin_provenance(true);
            }
            if let Some(crate::model::control::Control::Table(prev_table)) =
                st.current_items.last().and_then(|item| match item {
                    PageItem::Table {
                        para_index,
                        control_index,
                    } => paragraphs
                        .get(*para_index)
                        .and_then(|p| p.controls.get(*control_index)),
                    _ => None,
                })
            {
                let next_h = paragraphs.get(para_idx + 1).map(|next| {
                    next.line_segs
                        .iter()
                        .map(|s| {
                            hwpunit_to_px(
                                s.line_height.saturating_add(s.line_spacing) as i32,
                                self.dpi,
                            )
                        })
                        .sum::<f64>()
                });
                let remaining = st.available_height() - st.current_height;
                let table_h = hwpunit_to_px(prev_table.common.height as i32, self.dpi);
                if original_hwpx_tac_filled_page_keeps_short_trail(
                    !st.profile.hwp5_stored_pagination_layout(),
                    prev_table,
                    table_h,
                    st.layout.body_area.height,
                    remaining,
                    formatted.height_for_fit.max(formatted.total_height),
                    next_h.unwrap_or(0.0),
                ) {
                    st.advance_column_or_new_page_with_storage(storage)?;
                }
            }
            let body_row_after_square = wrap_flow::empty_body_row_after_square(
                st,
                para_idx,
                para,
                composed.get(para_idx),
                styles,
                formatted.spacing_before,
            );
            if !self.typeset_inline_flow_with_storage(
                st,
                para_idx,
                para,
                styles,
                measured_tables,
                storage,
            )? {
                self.typeset_paragraph_with_storage(
                    st,
                    para_idx,
                    para,
                    &formatted,
                    paragraphs,
                    styles,
                    is_last_in_section,
                    storage,
                )?;
            }
            if let Some((composed, body_box)) = body_row_after_square.filter(|_| {
                !st.hidden_empty_paras.contains(&para_idx)
                    && matches!(st.current_items.last(), Some(PageItem::FullParagraph { para_index })
                        if *para_index == para_idx)
            }) {
                st.record_square_blank_body_row(para_idx, composed, body_box, storage)?;
            }
            if let Some(origin) = opening_float_line.filter(|_| {
                opening_page == (st.pages.len(), st.current_column)
                    && matches!(st.current_items.first(), Some(PageItem::FullParagraph { para_index })
                        if *para_index == para_idx)
            }) {
                // 실제 fit이 수용한 같은 원점·끝을 paint에도 전달한다.
                st.record_paragraph_origin_with_storage(crate::renderer::pagination::ParagraphOrigin {
                    paragraph_index: para_idx,
                    spacing_before: formatted.spacing_before,
                    source_vpos_base: 0,
                    flow_start: origin - formatted.spacing_before,
                    flow_end: st.current_height,
                }, storage)?;
            }
            if let Some(mut plan) = formatted
                .square_host_plan
                .clone()
                .filter(|plan| plan.stored_empty_host)
            {
                // fit 후 실제 같은 단에 수용한 전체 줄 결과만 게시한다.
                // 이월·숨김·분할 경로를 소유했다고 추정하지 않는다.
                if !st.hidden_empty_paras.contains(&para_idx) && st.current_items.iter().any(|item| {
                    matches!(item, PageItem::FullParagraph { para_index } if *para_index == para_idx)
                }) {
                    let origin = st.current_height - (plan.end - plan.start);
                    plan.relative_to(0.0, -origin);
                    st.record_square_host_flow(para_idx, plan);
                }
            }
            // HWPX가 수식 인라인 개체를 포함한 문단의 line_seg 높이를 실제
            // 조판보다 작게 저장하는 경우, 다음 문단의 양수 VPOS가 같은 물리
            // 쪽의 정확한 흐름 끝을 가리킨다. 일반 문단과 표에는 적용하지 않고,
            // 수식 전용 host가 같은 본문 영역의 다음 앵커를 넘겨 소비했을
            // 때에만 source flow 끝으로 되돌린다.
            let saved_equation_host_next_anchor = st.profile.hwpx_stored_layout()
                && st.col_count == 1
                && !para.controls.is_empty()
                && para
                    .controls
                    .iter()
                    .all(|ctrl| matches!(ctrl, Control::Equation(_)));
            if saved_equation_host_next_anchor {
                // 수식 host의 조판 높이를 다음 저장 VPOS로 되돌릴 근거는
                // 수식 control과 같은 위치의 source LineSeg가 서로 다른 높이를
                // 기록한 경우다. 두 높이가 일치하면 다음 앵커는 일반 본문 흐름의
                // 정상 간격이므로 이를 압축하면 후속 쪽 owner를 앞당긴다.
                let saved_equation_line_height_mismatch = para.line_segs.len()
                    == para.controls.len()
                    && para
                        .line_segs
                        .iter()
                        .zip(&para.controls)
                        .any(|(seg, ctrl)| {
                            matches!(ctrl, Control::Equation(equation)
                                if !is_synthetic_line_seg(seg)
                                    && seg.line_height > 0
                                    && equation.common.height > 0
                                    && seg.line_height != equation.common.height as i32)
                        });
                let source_host = para
                    .line_segs
                    .iter()
                    .rev()
                    .find(|seg| !is_synthetic_line_seg(seg));
                let source_next = paragraphs.get(para_idx + 1).and_then(|next| {
                    next.line_segs
                        .iter()
                        .find(|seg| !is_synthetic_line_seg(seg))
                });
                if let (Some(base), Some(source_host), Some(source_next)) =
                    (st.vpos_page_base, source_host, source_next)
                {
                    let source_host_y = st.vpos_col_anchor
                        + hwpunit_to_px(
                            (source_host.vertical_pos as i64 - base as i64) as i32,
                            self.dpi,
                        );
                    let source_next_y = st.vpos_col_anchor
                        + hwpunit_to_px(
                            (source_next.vertical_pos as i64 - base as i64) as i32,
                            self.dpi,
                        );
                    if saved_equation_line_height_mismatch
                        && source_next.vertical_pos > source_host.vertical_pos
                        && source_host_y >= 0.0
                        && source_next_y <= st.base_available_height() + 0.5
                        && st.current_height > source_next_y
                    {
                        st.align_flow_to(source_next_y);
                    }
                }
            }
        } else {
            // 쪽 첫 저장 줄이 제목 표(쪽·종이 기준 어울림 표) 바깥 아래에서 시작한 쪽은, 한/글처럼
            // 그 줄부터 저장 위치에 둔다. 쪽 원점은 0 이다. 제목 표 host 가 쪽을 열었든, 앞의
            // 빈 문단 뒤에 오든 같다. 흐름은 host 를 배치한 뒤 그 저장 줄 아래끝으로 맞춘다.
            // 미리 내리면 쪽을 거의 채운 어울림 표가 내려간 흐름 아래에서 자리를 못 찾아 쪼개진다.
            let page_opener = st
                .current_items
                .first()
                .and_then(crate::renderer::typeset::page_item_para_index)
                .unwrap_or(para_idx);
            let title_page = st.col_count == 1
                && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
                && crate::renderer::layout::stored_page_square_preserves_source_origin(
                    paragraphs,
                    page_opener,
                    &st.layout,
                    self.dpi,
                );
            let title_page_start = title_page && st.current_items.is_empty();
            if title_page_start {
                st.record_vpos_column_anchor(st.current_height);
                st.record_vpos_page_origin(Some(0));
                st.record_vpos_lazy_origin(None);
                st.record_vpos_origin_provenance(true);
                // 원점만 바로잡는다. 이 쪽의 저장 사다리는 지금까지처럼 앞 간격 회수나
                // 뒤로 스냅하는 근거로 쓰지 않는다(그리는 쪽의 순차 흐름과 같게).
                st.record_vpos_ladder_validity(true);
            }
            // 절대 위치 표의 앵커 줄 뒤 TAC도 일반 글줄과 같은 저장 원점을
            // 소비한다. 앵커가 옆 차선에 남으면 그 줄의 끝과 표 아래의 다음
            // 저장 줄 사이에 빈 밴드가 있다. 이 간격을 paint에서 따로 더하지
            // 않고 공통 HeightCursor를 통해 fit와 실제 배치에 함께 전달한다.
            if title_page
                && !title_page_start
                && para.controls.iter().any(|control| {
                    matches!(control, Control::Table(table) if table.common.treat_as_char)
                })
                && !para.controls.iter().any(|control| {
                    matches!(control, Control::Table(table)
                        if !table.common.treat_as_char
                            && matches!(table.common.vert_rel_to,
                                crate::model::shape::VertRelTo::Page | crate::model::shape::VertRelTo::Paper))
                })
            {
                let spacing_before = styles
                    .para_styles
                    .get(para.para_shape_id as usize)
                    .map_or(0.0, |style| style.spacing_before);
                self.vpos_snap_current_height_with_storage(
                    st, para_idx, paragraphs, composed, styles, spacing_before, storage,
                )?;
            }
            if super::page_table_host::place_page_table_before_host_page(
                st, para_idx, para, paragraphs, self.dpi,
            ) {
                return Ok(None);
            }
            // 표 문단: Phase 2에서 전환 예정. 현재는 기존 방식 호환용 stub.
            self.typeset_table_paragraph_with_storage(
                st,
                para_idx,
                para,
                composed.get(para_idx),
                paragraphs.get(para_idx + 1),
                styles,
                measured_tables,
                page_def,
                paragraphs,
                composed,
                storage,
            )?;
            if self.table_call_suspended() {
                return Ok(None);
            }
            // 그 쪽 제목 표 host 의 저장 줄(제목 표 앵커만 든 줄 포함)도 흐름을 차지한다. 그리는
            // 쪽은 이 줄을 그린 뒤 다음 문단을 잇는다.
            if title_page
                && st.current_items.iter().any(|item| {
                    matches!(item, PageItem::Table { para_index, control_index }
                        if *para_index == para_idx
                            && matches!(para.controls.get(*control_index),
                                Some(Control::Table(table))
                                    if !table.common.treat_as_char
                                        && matches!(table.common.text_wrap, crate::model::shape::TextWrap::Square)
                                        && matches!(table.common.vert_rel_to,
                                            crate::model::shape::VertRelTo::Page | crate::model::shape::VertRelTo::Paper)))
                })
            {
                if let Some(last) = para.line_segs.last() {
                    let bottom = last
                        .vertical_pos
                        .saturating_add(last.line_height)
                        .saturating_add(last.line_spacing);
                    let host_bottom = st.vpos_col_anchor + hwpunit_to_px(bottom, self.dpi);
                    if host_bottom > st.current_height {
                        st.align_flow_to(host_bottom);
                    }
                }
            }
        }
        Issue2424TypesetProfile::add(
            if has_table {
                &mut issue2424_prof.table_para
            } else {
                &mut issue2424_prof.text_para
            },
            issue2424_branch_started,
        );

        Ok(native_hwp5_footnote_break)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    use crate::model::style::LineSpacingType;
    use crate::renderer::style_resolver::ResolvedParaStyle;

    #[test]
    fn page_marker_requires_an_explicit_empty_stored_line_and_fixed_zero_spacing() {
        let mut styles = ResolvedStyleSet::default();
        styles.para_styles.push(ResolvedParaStyle {
            line_spacing_type: LineSpacingType::Fixed,
            line_spacing: 0.0,
            ..Default::default()
        });
        let mut para = Paragraph {
            column_type: ColumnBreakType::Page,
            controls: vec![Control::ColumnDef(Default::default())],
            line_segs: vec![LineSeg::default()],
            ..Default::default()
        };
        assert!(zero_height_page_marker(&para, &styles));
        para.column_type = ColumnBreakType::Column;
        assert!(!zero_height_page_marker(&para, &styles));
        para.column_type = ColumnBreakType::Page;
        para.page_break_synthesized = true;
        assert!(!zero_height_page_marker(&para, &styles));
        para.page_break_synthesized = false;
        styles.para_styles[0].line_spacing = 1.0;
        assert!(!zero_height_page_marker(&para, &styles));
        styles.para_styles[0].line_spacing = 0.0;
        para.line_segs[0].tag = LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        assert!(!zero_height_page_marker(&para, &styles));
        para.line_segs[0].tag = 0;
        para.line_segs[0].line_height = 1;
        assert!(!zero_height_page_marker(&para, &styles));
        para.line_segs[0].line_height = 0;
        para.text.push('가');
        assert!(!zero_height_page_marker(&para, &styles));
        para.text.clear();
        para.controls.clear();
        assert!(!zero_height_page_marker(&para, &styles));
    }
}
