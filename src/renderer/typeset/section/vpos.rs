//! 구역 vpos 책임. 기존 조건과 호출 순서를 보존한다.
use crate::renderer::typeset::{
    stored_ladder_encodes_spacing_before, ComposedParagraph, HeightCursor, Paragraph,
    ResolvedStyleSet, TypesetEngine, TypesetState,
};
/// 순차 흐름이 저장 원점보다 늦은 양이 바로 앞 문단의 글줄 전진 차이뿐인가.
///
/// 한/글은 문단 안 다음 줄을 글자 높이(`th`) + 줄간격 자리에 놓는다(#6656). 쪽 나눔은 줄 상자를
/// 예약하므로 상자가 `th` 보다 높은 글줄마다 그 차이만큼 늦다. 앞 문단의 저장 줄이 모두 닫혀
/// 이 문단의 저장 원점에 이어지고, 늦은 양이 그 합과 같으면 표가 민 거리가 아니다.
fn previous_text_rows_explain_rewind(
    st: &TypesetState,
    para_idx: usize,
    paragraphs: &[Paragraph],
    composed: &[ComposedParagraph],
    rewind: f64,
    dpi: f64,
) -> bool {
    let Some(previous) = para_idx.checked_sub(1) else {
        return false;
    };
    if rewind <= 0.0
        || !st.profile.hwpx_stored_layout()
        || st.profile.session_edited()
        || st.vpos_ladder_dirty
        || st.vpos_prev_layout_para != Some(previous)
        || st
            .paragraph_float_placements
            .iter()
            .any(|(&(owner, _), placement)| {
                owner == previous && placement.advances_paragraph_flow()
            })
    {
        return false;
    }
    let (Some(para), Some(rows), Some(next)) = (
        paragraphs.get(previous),
        composed.get(previous),
        paragraphs.get(para_idx),
    ) else {
        return false;
    };
    let (Some(last), Some(first)) = (para.line_segs.last(), next.line_segs.first()) else {
        return false;
    };
    if [para, next]
        .iter()
        .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        || para.line_segs.iter().any(super::is_synthetic_line_seg)
        || super::is_synthetic_line_seg(first)
        || rows.lines.len() != para.line_segs.len()
        || i64::from(first.vertical_pos)
            != i64::from(last.vertical_pos)
                + i64::from(last.line_height)
                + i64::from(last.line_spacing)
    {
        return false;
    }
    let mut late = 0i64;
    for (pair, row) in para.line_segs.windows(2).zip(&rows.lines) {
        let (line, following) = (&pair[0], &pair[1]);
        let step = i64::from(following.vertical_pos) - i64::from(line.vertical_pos);
        if step <= 0 {
            return false;
        }
        let has_text = row
            .runs
            .iter()
            .flat_map(|run| run.text.chars())
            .any(|c| c > '\u{001F}' && c != '\u{FFFC}' && !c.is_whitespace());
        // 흐름이 예약한 높이는 조합 줄의 상자다. 조합이 이미 글자 높이로 줄인 줄은 늦지 않는다.
        let reserved = i64::from(row.line_height);
        let text = i64::from(line.text_height);
        if has_text && text > 0 && text < reserved && step == text + i64::from(line.line_spacing) {
            late += reserved - text;
        }
    }
    late > 0 && (rewind - late as f64 * dpi / 7200.0).abs() <= dpi / 7200.0
}

/// 단을 연 이어받은 표의 확정한 끝(바깥여백·호스트 줄 포함)이 측정 흐름을 되돌린 상자 바닥보다
/// 아래인가. 배치는 확정한 끝에서 잇는다(06665 10쪽: 346.2 / 333.0px).
fn opening_table_end_is_short(st: &TypesetState) -> bool {
    let Some(crate::renderer::typeset::PageItem::PartialTable {
        para_index,
        control_index,
        is_continuation: true,
        ..
    }) = st.current_items.first()
    else {
        return false;
    };
    st.stored_paragraph_flow_ends
        .get(para_index)
        .zip(
            st.paragraph_float_placements
                .get(&(*para_index, *control_index)),
        )
        .is_some_and(|(end, placement)| *end > placement.occupied_bottom + 0.5)
}

/// 글자처럼 취급한 표 하나가 전부인 문단에서 표의 바깥 상자가 채운 그 저장 줄.
fn closed_table_line(
    para: &Paragraph,
    control_index: usize,
) -> Option<&crate::model::paragraph::LineSeg> {
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let crate::renderer::typeset::Control::Table(table) = para.controls.get(control_index)? else {
        return None;
    };
    let outer = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    (para.text.is_empty()
        && para.controls.len() == 1
        && !para.stored_text_partition_is_dirty()
        && !super::is_synthetic_line_seg(line)
        && table.common.treat_as_char
        && table.caption.is_none()
        && (outer - i64::from(line.line_height)).abs() <= 1)
        .then_some(line)
}

/// 쪽을 연 문단의 첫 글줄이 저장 사다리에서 쪽 맨 위의 자기 그림이나 표 바로 아래에 있고, 쪽 원점이
/// 아직 그 글줄의 자리로 잡혀 있는가. 그대로 두면 뒤 문단의 저장 자리가 개체 높이만큼 위로 읽힌다.
fn opened_below_own_float(st: &TypesetState, paragraphs: &[Paragraph]) -> bool {
    use crate::renderer::typeset::PageItem;
    let (para_index, table) = match st.current_items.first() {
        Some(PageItem::FullParagraph { para_index }) => (para_index, false),
        Some(PageItem::Table { para_index, .. }) => (para_index, true),
        _ => return false,
    };
    !st.profile.session_edited()
        && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        && st.current_start_height == 0.0
        && paragraphs.get(*para_index).is_some_and(|para| {
            st.vpos_page_base == para.line_segs.first().map(|line| line.vertical_pos)
                && if table {
                    crate::renderer::layout::stored_own_table_box_opens_page(para)
                } else {
                    crate::renderer::layout::stored_own_band_first_line_origin_hu(para) == Some(0)
                }
        })
}

impl TypesetEngine {
    fn source_height_cursor(
        &self,
        st: &TypesetState,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
    ) -> HeightCursor {
        HeightCursor {
            dpi: self.dpi,
            col_area_y: 0.0,
            col_area_height: st.base_available_height(),
            col_anchor_y: st.vpos_col_anchor,
            vpos_page_base: st.vpos_page_base,
            vpos_lazy_base: st.vpos_lazy_base,
            opening_table_end_is_short: opening_table_end_is_short(st),
            stored_column_origin: st.vpos_stored_column_origin.or_else(|| {
                // A complete TAC table at the physical column origin can
                // certify its source frame even if the legacy table path did
                // not publish an inline placement. Only use a closed outer
                // line whose full advance has actually been consumed.
                use crate::renderer::typeset::PageItem;
                let [PageItem::Table {
                    para_index,
                    control_index,
                }] = st.current_items.as_slice()
                else {
                    return None;
                };
                if !st.profile.hwpx_stored_layout()
                    || st.profile.session_edited()
                    || st.vpos_prev_layout_para != Some(*para_index)
                {
                    return None;
                }
                let para = paragraphs.get(*para_index)?;
                let line = closed_table_line(para, *control_index)?;
                let advance = super::hwpunit_to_px(
                    line.line_height.saturating_add(line.line_spacing),
                    self.dpi,
                );
                ((st.current_height - st.current_start_height - advance).abs() <= self.dpi / 7200.0)
                    .then_some((line.vertical_pos, st.current_start_height))
            }),
            column_continues_table: crate::renderer::height_cursor::continues_table(
                st.current_items.first(),
            ),
            moved_column_origin: crate::renderer::height_cursor::moved_column_origin(
                st.current_items.first(),
                paragraphs,
                styles,
                st.vpos_col_anchor,
                self.dpi,
            ),
            below_carried_picture: None,
            prev_layout_para: st.vpos_prev_layout_para,
            prev_item_was_partial_table: st.vpos_prev_partial_table,
            skip_spacing_before_prededuct: st.skip_spacing_before_prededuct,
            trimmed_prev_spacing_before_px: st.vpos_prev_trimmed_sb_px,
            allow_vpos_rewind: false,
            allow_start_height_backtrack: false,
            suppress_large_forward_jump: false,
            suppress_hwpx_stale_forward: st.profile.hwpx_stored_layout(),
            rejected_stored_forward_origin: None,
            rebased_after_unstored_forward: false,
            stored_equation_reflow: st.profile.hwp5_container(),
            prev_reissued_equation_rows: st
                .vpos_prev_layout_para
                .and_then(|index| paragraphs.get(index).zip(composed.get(index)))
                .is_some_and(|(source, actual)| {
                    crate::renderer::composer::stored_row_projection::reissued_equation_rows(
                        source, actual,
                    )
                }),
            uniform_filler_ladder: self.uniform_filler_ladder.get(),
            endnote_between_notes_hu: 0,
            prev_item_content_bottom_y: None,
            // 빈 글줄 역시 수용한 구성의 점유 끝을 가진다. 저장 vpos만으로
            // 간격 소비를 추정하지 않고 실제 fit에서 보존한 끝을 전달한다.
            prev_item_flow_line_bottom_y: st.vpos_prev_layout_para.and_then(|previous| {
                let para = paragraphs.get(previous)?;
                // 이어진 표 다음에 온 글자처럼 취급 표 문단은 표가 줄 전체라 흐름이 줄간격까지 쓴 자리에 있다.
                if let [crate::renderer::typeset::PageItem::PartialTable {
                    is_continuation: true,
                    ..
                }, .., crate::renderer::typeset::PageItem::Table {
                    para_index,
                    control_index,
                }] = st.current_items.as_slice()
                {
                    if let Some(line) =
                        closed_table_line(para, *control_index).filter(|_| *para_index == previous)
                    {
                        return Some(
                            st.current_height - super::hwpunit_to_px(line.line_spacing, self.dpi),
                        );
                    }
                }
                (para.controls.is_empty() && para.line_segs.len() == 1)
                    .then(|| {
                        st.paragraph_fragment_content_bottoms
                            .get(&(previous, 1))
                            .map(|bounds| bounds.content_bottom)
                    })
                    .flatten()
            }),
            owned_origin: None,
            last_compacted_endnote_title_gap: false,
            min_flow_floor: f64::MIN,
            stored_boundary_spacing_before: 0.0,
            session_edited: self.profile.get().session_edited(),
            curr_item_is_table_fragment: false,
            // 본문 조판: 미주 제목 갈래는 `suppress_large_forward_jump` 아래에서만 발화한다.
            endnote_note_first_paras: Default::default(),
            endnote_tail_leading_hu: Default::default(),
            seed_lazy_base_from_next_stored: false,
            synthetic_forward_rejected_hu: 0,
            accepted_forward: None,
        }
    }

    /// 저장 TAC 단축도 일반 paint와 같은 vpos 판정을 조회한다. 거절된 source만
    /// 전달하고, 정상 개체 줄의 독립 저장 원점/예약 높이는 이 조회에서 바꾸지 않는다.
    pub(in crate::renderer::typeset) fn observe_stored_table_origin(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
    ) {
        if st.col_count != 1 || !st.profile.hwpx_stored_layout() {
            return;
        }
        let mut hc = self.source_height_cursor(st, paragraphs, composed, styles);
        if hc
            .bind_stored_frame_successor(
                st.current_height,
                para_idx,
                paragraphs,
                styles,
                &st.paragraph_float_placements,
            )
            .is_none()
            && !hc.bind_computed_paragraph_successor(
                st.current_height,
                para_idx,
                paragraphs,
                styles,
                &st.paragraph_origins,
            )
        {
            let y = hc.vpos_adjust(st.current_height, para_idx, paragraphs, styles);
            // 앞 글줄의 상자 예약이 남긴 차이는 표의 점유가 아니므로 표도 저장 원점에서 시작한다.
            if previous_text_rows_explain_rewind(
                st,
                para_idx,
                paragraphs,
                composed,
                st.current_height - y,
                self.dpi,
            ) {
                st.align_flow_to(y);
            }
        }
        st.record_rejected_stored_forward_origin(
            hc.rejected_stored_forward_origin
                .map(|source| (para_idx, source)),
        );
        st.record_rebased_after_unstored_forward(hc.rebased_after_unstored_forward);
    }

    /// 렌더러 `build_single_column` 의 inter-item VPOS_CORR(Stage C `HeightCursor::vpos_adjust`)
    /// 를 페이지네이터에서도 적용해, 단락마다 `+= total_height` 로 누적된 sb·trailing_ls
    /// drift 를 다음 항목 진입 시 제거한다(렌더러와 동일 측정). 단단(col_count==1) 전용 —
    /// 다단/flow-around 는 Stage E.
    ///
    /// HeightCursor 는 `current_height` 상대공간(col_area_y=0)에서 구동한다.
    pub(in crate::renderer::typeset) fn vpos_snap_current_height(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        spacing_before_px: f64,
    ) {
        match self.vpos_snap_current_height_with_storage(
            st,
            para_idx,
            paragraphs,
            composed,
            styles,
            spacing_before_px,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn vpos_snap_current_height_with_storage<
        S: crate::storage::Storage,
    >(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        paragraphs: &[Paragraph],
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        spacing_before_px: f64,
        storage: &S,
    ) -> Result<(), S::Error> {
        if st.col_count != 1 {
            return Ok(()); // 다단은 Stage E
        }
        let first_item_stored_top = super::super::paragraph::initialize_first_paragraph_origin(
            st, para_idx, paragraphs, styles, self.dpi,
        );
        if let Some(origin) = st.moved_origin_below_carried_frames(paragraphs, styles, self.dpi) {
            st.record_vpos_page_origin(Some(origin));
        }
        st.drop_spacing_below_carried_picture(paragraphs, styles, self.dpi);
        // 자기 그림이나 표 아래의 글줄로 쪽을 연 문단은 그 줄이 아니라 개체의 위끝이 쪽 원점이다.
        if opened_below_own_float(st, paragraphs) {
            st.record_vpos_page_origin(Some(0));
        }
        // [#7824] 합성 줄(`TAG_IMPLEMENTATION_PROPERTY`)만 가진 문단이 흐름에 들어오면 이 쪽의
        // 사다리는 한/글 사다리가 아니다 — 로드 재구성이 그 문단에 rhwp 의 누적 좌표를 주므로,
        // 뒤 저장 문단의 쪽-상대 vpos 와 같은 좌표계가 아니다. 그러면 뒤 저장 문단의 스냅이
        // 성립하지 않아, 스냅이 되돌려 준다는 전제의 간격 트림(`flow_advance_height`)분이 흐름에서
        // 그냥 사라진다(HWP5-nopassword 14쪽: 트림 8회 ≈125px, 그리기는 본문 아래 100px 넘침).
        // `#2279 ①-2` 가 말하는 «합성 혼합 사다리» 를 여기서 표시한다.
        if paragraphs.get(para_idx).is_some_and(|para| {
            !para.line_segs.is_empty()
                && para.line_segs.iter().all(|seg| {
                    seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                })
        }) {
            st.mark_vpos_ladder_dirty();
        }
        let mut hc = self.source_height_cursor(st, paragraphs, composed, styles);
        let bound_successor = hc
            .bind_stored_frame_successor(
                st.current_height,
                para_idx,
                paragraphs,
                styles,
                &st.paragraph_float_placements,
            )
            .or_else(|| {
                hc.bind_computed_paragraph_successor(
                    st.current_height,
                    para_idx,
                    paragraphs,
                    styles,
                    &st.paragraph_origins,
                )
                .then_some(st.current_height)
            });
        let mut y = if let Some(start) = bound_successor {
            st.record_vpos_column_anchor(0.0);
            st.record_vpos_origin_provenance(true);
            start
        } else {
            hc.vpos_adjust(st.current_height, para_idx, paragraphs, styles)
        };
        if let Some(top) = first_item_stored_top {
            y = y.max(top);
        }
        // 재조판된 저장 문단이 행을 줄였으면 후속 저장 사다리의 절대 vpos는
        // 옛 행 수를 담고 있다. 동일 쪽에서 회수한 높이를 뺀 뒤 흐름 뒤로만 스냅한다.
        if (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && st.vpos_compacted_stored_delta > 0.0
            && y > st.current_height
        {
            y = (y - st.vpos_compacted_stored_delta).max(st.current_height);
        }
        // [#5699 H1] 저장 사다리가 자리차지 표 밴드를 계상하지 않은 문서: 흐름이
        // 계상 교정으로 확보한 표 밴드 위로 저장 vpos 스냅으로 되감기지 못한다.
        // 저장 경계가 위 간격을 이미 소유하면 실제 글줄은 그 간격 뒤에 있다.
        // 논리 문단 상단을 표 밴드 안쪽 잉크로 오인해 같은 간격을 다시 더하지 않는다.
        if y + hc.stored_boundary_spacing_before < st.ladder_band_floor {
            y = st.ladder_band_floor - hc.stored_boundary_spacing_before;
        }
        // 렌더의 min_flow_floor는 floor뿐 아니라 직전 순차 cursor도 보호한다.
        // 회피한 표 이후 분할기만 저장 vpos로 되감으면 쪽 fit와 출력이 갈라진다.
        if (!st.inline_placements.is_empty()
            || !st.inline_flow_plans.is_empty()
            || st
                .paragraph_float_placements
                .iter()
                .any(|(&(owner, _), placement)| {
                    owner < para_idx && placement.advances_paragraph_flow()
                }))
            && !previous_text_rows_explain_rewind(
                st,
                para_idx,
                paragraphs,
                composed,
                st.current_height - y,
                self.dpi,
            )
        {
            y = y.max(st.current_height - hc.stored_boundary_spacing_before);
        }
        // [#2243] dirty 저장-앵커 사다리의 역스냅 금지 — 저장 lineseg 누락 문단의
        // fresh 재계산 성장분을 낡은 기계 v0 가 되돌리지 못하게 한다(전방만 허용).
        // [#2279 OMIT-sa] spacing-누락 문서군은 합성(비저장) base 사다리도 동일 —
        // 사다리 자체가 spacing 을 누락하므로 dirty 성장분의 역스냅을 base 저장
        // 여부와 무관하게 금지한다 (36392557 p4: pi61 저장 anchor 로의 역스냅이
        // sa 성장분 +20.1px 를 되감아 페이지 경계를 한 문단 뒤로 밀던 형상).
        if st.vpos_ladder_dirty
            && (st.vpos_page_base_stored || st.omit_fresh_recalc_doc)
            && y < st.current_height
        {
            y = st.current_height;
        }
        // [#2279 OMIT-sa] 합성(비저장) lineseg 경계의 후방 스냅량이 직전 문단의
        // spacing_after 와 일치(±2px)하면 합성 사다리의 sa-누락이다 — 한글
        // fresh 는 sa 를 가산하므로 되감지 않는다 (36392557 p4 pi42/43/44
        // sa 6.7px ×3, 한글 PDF 절대좌표 +20.1px 실측). OMIT 문서군 + 합성
        // seg 직전 문단 한정. 이후 저장 anchor 역스냅이 성장분을 되돌리지
        // 못하게 dirty 처리(위 #2243 확장과 짝).
        if st.omit_fresh_recalc_doc && y < st.current_height && para_idx > 0 {
            let prev = &paragraphs[para_idx - 1];
            let prev_synthetic = !prev.line_segs.is_empty()
                && prev.line_segs.iter().all(|s| {
                    s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                });
            let prev_sa = styles
                .para_styles
                .get(prev.para_shape_id as usize)
                .map(|s| s.spacing_after)
                .unwrap_or(0.0);
            if prev_synthetic && prev_sa > 0.5 && (st.current_height - y - prev_sa).abs() < 2.0 {
                y = st.current_height;
                st.mark_vpos_ladder_dirty();
            }
        }
        // [#2279 ladder-sb] 후방 스냅량이 이 문단의 spacing_before 와 정확히
        // 일치(±2px)하고, **저장 ladder 스텝 자체가 sb 를 누락**했으면 생성기
        // ladder 의 sb-누락이다 — 한글 fresh 는 sb 를 가산하므로(서브픽셀
        // 하니스 실측: 36398709 문단당 −5.0pt 균일 = sb 6.7px) 스냅으로 되감지
        // 않는다. 스텝-검사 없이 ±2px 우연 일치만으로 스킵하면 sb-포함 정상
        // ladder 에서 이중 가산(+1쪽 과다, issue_1853 실측 반증)이 난다.
        if st.profile.hwpx_stored_layout()
            && spacing_before_px > 0.5
            && y < st.current_height
            && (st.current_height - y - spacing_before_px).abs() < 2.0
        {
            y = st.current_height;
        }
        // [#6031] sb-누락 ladder 는 경계 하나가 아니라 **문서 전체 서명**이다 —
        // 위 ±2px 일치 스킵만으로는 누락분이 다음 sb=0 경계의 후방 스냅으로
        // 흘러가 되감긴다(3249937 p3: pi=36 스킵분 −6.7px 가 pi=37 스냅으로
        // 제거, 쪽 말미 누적 +53.3px 를 typeset 만 안 본다). 렌더는 후방 스냅
        // 상한(8px)으로 이 되감김을 거부하므로 판정 좌표와 배치 좌표가 갈라져
        // 쪽-말미 줄이 본문 하단 밖에 그려진다(#5801 코어). 경계 검사
        // (`stored_ladder_encodes_spacing_before`)가 누락을 확정하면 남은 열의
        // 후방 스냅·트림을 dirty 로 철회해 두 좌표계를 일치시킨다 — 한글
        // fresh 도 sb 를 가산한 흐름으로 쪽을 끊는다(p3 말미 810.7px 실측
        // = 한글 809.7pt 정합, 꼬리 '바.' 줄은 한글도 4쪽 첫 줄).
        if st.profile.hwpx_stored_layout()
            && !st.profile.hwp3_layout()
            && spacing_before_px > 5.0
            && !st.vpos_ladder_dirty
            && !stored_ladder_encodes_spacing_before(
                paragraphs,
                para_idx,
                spacing_before_px,
                self.dpi,
            )
        {
            st.mark_vpos_ladder_dirty();
            if y < st.current_height {
                y = st.current_height;
            }
        }
        // [#7552] 글자 없는 자리차지 표 host(세로 오프셋 0)는 스냅이 미리 뺀 앞 간격을 다시
        // 더하는 글줄이 없다. 후방 이동이 정확히 그 앞 간격뿐이면 흐름 커서를 유지한다 —
        // 렌더의 `empty_float_vpos_snap_flow_top` 과 같은 판정이고, 조판은 표 위 바깥 여백을
        // 이미 예약하므로 두 경로 모두 표 윗변이 흐름 + 바깥 위 여백이 된다(hwpspec 50쪽
        // pi=327 정본 713.8, 그 뒤 pi=328 이 같은 흐름에서 이어진다).
        if spacing_before_px > 0.5
            && y < st.current_height
            && (st.current_height - y - spacing_before_px).abs() <= 0.5
            && paragraphs.get(para_idx).is_some_and(|para| {
                !crate::renderer::typeset::para_has_visible_text(para)
                    && para.controls.len() == 1
                    && matches!(&para.controls[0], crate::model::control::Control::Table(table)
                        if !table.common.treat_as_char
                            && table.common.vertical_offset == 0
                            && crate::renderer::float_placement::is_para_topbottom_float(&table.common))
            })
        {
            y = st.current_height;
        }
        // 배치가 버릴 스냅을 측정이 따르면 그리지 않는 높이로 쪽을 넘긴다. 같은 판정을 쓰고
        // 뒤 문단의 상대 간격을 위해 사다리 원점도 함께 옮긴다.
        if st.profile.hwpx_stored_layout() {
            let previous_line_owner = st.current_items.last().and_then(|item| match item {
                crate::renderer::typeset::PageItem::FullParagraph { para_index }
                | crate::renderer::typeset::PageItem::PartialParagraph { para_index, .. } => {
                    Some(*para_index)
                }
                _ => None,
            });
            let keeps_gap = paragraphs.get(para_idx).is_some_and(|para| {
                crate::renderer::height_cursor::stale_snap_stays_above_band(
                    para,
                    para_idx,
                    st.current_height,
                    y,
                    st.visible_float_exclusions
                        .iter()
                        .map(|zone| (zone.para_index, zone.top)),
                    previous_line_owner,
                    self.dpi,
                )
            });
            if keeps_gap {
                hc.shift_vpos_base_for_rendered_backtrack(y - st.current_height);
                st.record_rejected_gap_snap(crate::renderer::px_to_hwpunit(
                    y - st.current_height,
                    self.dpi,
                ));
                y = st.current_height;
            }
        }
        // 쪽 나누기 앞의 한 줄 문단은 저장 위치도 순차 흐름도 이 쪽 안인데, 앞쪽의 저장 줄이 빠져
        // 다시 세운 기준의 저장 간격만 이 줄을 쪽 밖으로 밀 수 있다. 그 이동은 두 근거와
        // 모두 어긋나므로 버린다(결재문서 36395236 4쪽 문단 16, 한/글은 빈 쪽을 만들지 않는다).
        if st.profile.hwpx_stored_layout()
            && !st.profile.session_edited()
            && y > st.current_height
            && break_tail_snap_leaves_stored_page(
                paragraphs,
                para_idx,
                st.current_height + spacing_before_px,
                y + spacing_before_px,
                st.available_height(),
                self.dpi,
            )
        {
            hc.shift_vpos_base_for_rendered_backtrack(y - st.current_height);
            y = st.current_height;
        }
        // 페이지 배분이 확정한 단 상대 흐름 경계는 배치도 그대로 소비한다.
        // 앞 문단을 완전히 수용한 같은 단에서 다음 시작으로 이동했으면 그
        // 위치가 앞 문단의 흐름 끝이다. 글자 유무·TAC·개체 조합으로 저장 줄을
        // 다시 판정하거나 paint에서 별도의 높이를 누적하지 않는다.
        // 다른 단의 항목이나 부분 문단은 이 전체 문단 완료의 소유자가 아니다.
        // 같은 원본 HU 좌표의 변환·누적 오차는 흐름 이동이 아니다. f64의
        // 끝자리 차이로 완료 경계를 새로 기록하면 실제 이동이 없는 문단까지
        // 다른 저장 원점의 절대 끝으로 되감는다.
        let flow_moved = crate::renderer::px_to_hwpunit(y, self.dpi)
            != crate::renderer::px_to_hwpunit(st.current_height, self.dpi);
        // lazy 역산은 현재 순차 흐름에 저장 사다리를 맞춘 값일 뿐, 단의 실제
        // 원점을 인증하지 않는다. 수용한 줄/개체가 고정한 축이 있는 경우만
        // 절대 종료값으로 전달해야 paint의 다른 실제 프레임을 덮어쓰지 않는다.
        let owns_column_axis = hc.vpos_page_base.is_some()
            || hc
                .stored_column_origin
                .is_some_and(|(base, _)| hc.vpos_lazy_base == Some(base));
        if flow_moved && owns_column_axis && y >= 0.0 && y <= st.available_height() {
            if let Some(crate::renderer::typeset::PageItem::FullParagraph {
                para_index: previous,
            }) = st.current_items.last()
            {
                let previous = *previous;
                if previous != para_idx && st.vpos_prev_layout_para == Some(previous) {
                    st.record_stored_paragraph_flow_end_with_storage(previous, y, storage)?;
                }
            }
        }
        // 재조판 뒤 저장 줄의 원점 연결과 지연 기준 산출을 모두 회수한다.
        st.record_vpos_page_origin(hc.vpos_page_base);
        st.record_vpos_lazy_origin(hc.vpos_lazy_base);
        st.record_synthetic_forward_rejected(hc.synthetic_forward_rejected_hu);
        st.record_stored_column_origin(hc.stored_column_origin);
        st.record_vpos_column_anchor(hc.col_anchor_y);
        st.align_flow_to(y);
        st.record_vpos_snapped_flow_start(para_idx, y);
        st.record_rejected_stored_forward_origin(
            hc.rejected_stored_forward_origin
                .map(|source| (para_idx, source)),
        );
        st.record_rebased_after_unstored_forward(hc.rebased_after_unstored_forward);

        Ok(())
    }
}

/// 쪽 나누기 앞의 한 줄 문단을 전방 스냅이 쪽 밖으로 미는가. 저장 원본 좌표가 앞 문단과 같은 쪽의
/// 본문 안이고 순차 흐름의 줄도 본문에 들어갈 때만 참이다.
fn break_tail_snap_leaves_stored_page(
    paragraphs: &[Paragraph],
    para_idx: usize,
    flow_line_top: f64,
    snapped_line_top: f64,
    available_height: f64,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::ColumnBreakType;
    let Some(para) = paragraphs.get(para_idx) else {
        return false;
    };
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    let source = |para: &Paragraph, last: bool| {
        let positions = para.source_line_seg_vertical_pos.as_deref();
        let lines = &para.line_segs;
        let index = if last { lines.len().checked_sub(1)? } else { 0 };
        let line = lines.get(index)?;
        (!super::is_synthetic_line_seg(line)).then(|| {
            positions
                .and_then(|p| p.get(index))
                .copied()
                .unwrap_or(line.vertical_pos)
        })
    };
    let Some((current, previous)) = source(para, false).zip(
        para_idx
            .checked_sub(1)
            .and_then(|index| paragraphs.get(index))
            .and_then(|para| source(para, true)),
    ) else {
        return false;
    };
    let height = super::hwpunit_to_px(line.line_height, dpi);
    para.controls.is_empty()
        && paragraphs.get(para_idx + 1).is_some_and(|next| {
            matches!(
                next.column_type,
                ColumnBreakType::Page | ColumnBreakType::Section
            )
        })
        && current > previous
        && super::hwpunit_to_px(current, dpi) + height <= available_height
        && flow_line_top + height <= available_height
        && snapped_line_top + height > available_height
}
