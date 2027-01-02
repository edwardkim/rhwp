//! 구역 문단 처리의 place_paragraph_controls 단계. 조건·예약·발행 순서를 유지한다.
use crate::renderer::typeset::{
    body_pile_stays_on_anchor_page, estimate_footnote_note_height, flow_noninline_picture,
    has_majority_fullpage_images, hwpunit_to_px, notes, Control, DeferredSquarePictureControl,
    FootnoteRef, FootnoteSource, PageItem, Paragraph, ResolvedStyleSet, TypesetEngine,
    TypesetState,
};
impl TypesetEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_paragraph_controls(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        composed: &[crate::renderer::composer::ComposedParagraph],
        measured_tables: &[crate::renderer::height_measurer::MeasuredTable],
        section_index: usize,
        has_table: bool,
        picture_host_origin: (usize, u16, f64, bool),
        native_hwp5_footnote_break: Option<notes::footnotes::boundary::NativeHwp5FootnoteBreak>,
    ) {
        match self.place_paragraph_controls_with_storage(
            st,
            para_idx,
            para,
            paragraphs,
            styles,
            composed,
            measured_tables,
            section_index,
            has_table,
            picture_host_origin,
            native_hwp5_footnote_break,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn place_paragraph_controls_with_storage<S: crate::storage::Storage>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        composed: &[crate::renderer::composer::ComposedParagraph],
        measured_tables: &[crate::renderer::height_measurer::MeasuredTable],
        section_index: usize,
        has_table: bool,
        picture_host_origin: (usize, u16, f64, bool),
        native_hwp5_footnote_break: Option<notes::footnotes::boundary::NativeHwp5FootnoteBreak>,
        storage: &S,
    ) -> Result<(), S::Error> {
        // [#8795] 그림을 다음 쪽으로 미루는지 판정할 때의 앵커 문단 시작은 저장 vpos
        // 스냅(VPOS_CORR)을 마친 위치다. 스냅 전 측정 누적에는 앞 문단의 trailing_ls 등
        // drift 가 남는다(1351000-201500141 pi969: 786.67 ↔ 저장 59600 = 794.67).
        // 이 값은 저장 사다리가 그림을 다음 쪽에 둔 경우에만 앵커 원점이다 — 그때 앵커의
        // 첫 저장 줄 앞에는 자기 개체가 없다. 그림이 같은 쪽에 남으면 첫 저장 줄은 자기
        // 그림 아래로 밀린 본문 위치이므로(1351000-201800239 pi838: 48506 = 19380 + 654 +
        // 28472) 같은 쪽 배치는 스냅 전 원점을 그대로 쓴다.
        let deferral_host_y = match (st.vpos_snapped_flow_start, st.vpos_snapped_flow_page) {
            (Some((snapped, y)), Some(page))
                if snapped == para_idx
                    && page == (picture_host_origin.0, picture_host_origin.1) =>
            {
                y
            }
            _ => picture_host_origin.2,
        };
        // [#1995] 한 문단에 근접-전면(near-full-page) non-TAC 그림이 여러 장이면
        // (임베드 매뉴얼을 페이지 이미지로 삽입한 경우 등) 각 이미지는 공존 불가하므로
        // 각각 한 페이지에 단독 배치해야 한다. 미수정 시 96장이 한 앵커에 스택되어
        // 문서가 과소 페이지가 된다(오라클 268 vs rhwp 174). 한 문단에 본문높이의
        // 60% 이상인 non-TAC 그림이 2장 이상일 때만 발동(정상 단일 그림 문단 불변).
        // 글뒤로/글앞으로 그림은 후보·분모 모두에서 제외한다(#6511, `flow_noninline_picture`).
        let fullpage_img_body_h = st.base_available_height();
        let fullpage_img_ctrls: Vec<usize> = if fullpage_img_body_h > 0.0 && !has_table {
            storage.collect(para.controls.iter().enumerate().filter_map(|(ci, c)| {
                let pic = flow_noninline_picture(c)?;
                let h = hwpunit_to_px(pic.common.height as i32, self.dpi);
                (h >= fullpage_img_body_h * 0.6).then_some(ci)
            }))?
        } else {
            Vec::new()
        };
        // [#4654] 낱장 배치는 **전면 크기가 과반**인 문단에만 — 디자인
        // 보드형 pile(체육대회 4510000-202300010: 한 문단 그림 210장 중
        // 전면 ~15장, 한글은 쪽당 60여 장 통 적재에 전면 그림도 포함)에서
        // 소수 전면 그림이 낱장으로 탈출해 +12쪽이 됐다. #1995 원 취지
        // (임베드 매뉴얼: 전량 전면 96장, 오라클 268 vs 174 과소)는 과반
        // 조건으로 그대로 보존된다.
        let noninline_pic_count = para
            .controls
            .iter()
            .filter(|c| flow_noninline_picture(c).is_some())
            .count();
        // [#4770] #2004 본문 정규화와 같은 엄격한 저장 스택 계약을 쓴다. 즉 빈
        // 문단의 비-TAC Square·겹침불허 그림/그림-도형이 같은 세로 band에 있고,
        // 저장 첫 줄이 그림 폭 이상 오른쪽에서 시작하며, 그림 하단이 본문 하단 절대
        // 좌표 안에 있을 때만 #1995 낱장 배치를 억제한다. 일반 TopAndBottom·서로
        // 다른 anchor·본문 텍스트 문단은 기존 분산을 유지한다.
        let fullpage_img_min_height_hu =
            (crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi) / 2).max(1);
        let fullpage_img_body_bottom_hu = crate::renderer::px_to_hwpunit(
            st.layout.body_area.y + st.layout.body_area.height,
            self.dpi,
        );
        let stored_line_beside_pile = body_pile_stays_on_anchor_page(
            para,
            fullpage_img_min_height_hu,
            fullpage_img_body_bottom_hu,
        );
        let is_multi_fullpage_img_para = !stored_line_beside_pile
            && has_majority_fullpage_images(fullpage_img_ctrls.len(), noninline_pic_count);

        // [#2097] 이 문단의 TopAndBottom 자리차지 float pushdown 가로 컬럼
        // (h_left, h_right, 스택_높이) px — 가로 겹침으로 스택/나란히 판별.
        let mut topbottom_cols: Vec<(f64, f64, f64)> = Vec::new();
        // [#2814] 이 문단의 pushdown 대상(비-TAC TopAndBottom vert=Para) 그림/도형 수.
        // 3장 이상이 세로로 스택되면 쪽 용량 기반 분배 대상(아래 overflow 이월).
        let pushdown_topbottom_ctrl_count = para
            .controls
            .iter()
            .filter(|c| match c {
                Control::Picture(pic) => {
                    !pic.common.treat_as_char
                        && matches!(
                            pic.common.text_wrap,
                            crate::model::shape::TextWrap::TopAndBottom
                        )
                        && matches!(pic.common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                }
                Control::Shape(s) => {
                    !s.common().treat_as_char
                        && matches!(
                            s.common().text_wrap,
                            crate::model::shape::TextWrap::TopAndBottom
                        )
                        && matches!(s.common().vert_rel_to, crate::model::shape::VertRelTo::Para)
                }
                _ => false,
            })
            .count();

        // 인라인 컨트롤 처리: 도형/그림/수식/각주 (Paginator engine.rs:509-525 동일)
        // [#7860] 표 셀(중첩 표 포함) 안 미주도 소유 경로와 함께 문서 순서로 모은다.
        let endnote_refs = crate::renderer::pagination::paragraph_endnote_refs_with_storage(
            section_index,
            para_idx,
            para,
            storage,
        )?;
        for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
            // 확정 inline plan이 이미 등록한 도형은 같은 개체/흐름을
            // 기존 control 경로에서 다시 등록하지 않는다.
            if st.inline_flow_plans.get(&para_idx).is_some_and(|plan| {
                plan.floating_shapes
                    .iter()
                    .any(|item| item.control == ctrl_idx)
            }) {
                continue;
            }
            // [Task #836] 미주 수집 — 문서 끝에 모아서 렌더
            for (en_ref, _) in endnote_refs
                .iter()
                .filter(|(en_ref, _)| en_ref.control_index == ctrl_idx)
            {
                st.collect_endnote(en_ref.clone());
            }
            // 앵커 쪽에 남는 겹침 불허 무리(#4770)는 첫 그림만 이 쪽에 두고 나머지는
            // 새 쪽마다 하나씩 맨 위로 옮긴다. 앞 그림과 겹칠 수 없는데 쪽에 둘이 들어가지
            // 않는다 — 1351000-201800239 s2/pi1007 그림 24장(150×212mm)은 한/글 2020
            // Print 211~234쪽에 한 장씩이고, 뒤 빈 문단 저장 줄도 쪽마다 그림 옆(cs 42520)이다.
            if stored_line_beside_pile && ctrl_idx > 0 {
                st.queue_cascaded_pile_picture(para_idx, ctrl_idx);
                continue;
            }
            // [#1995] 다수 전면 이미지: 각 전면 그림을 새 페이지에 단독 배치.
            if is_multi_fullpage_img_para && fullpage_img_ctrls.contains(&ctrl_idx) {
                st.force_new_page_with_storage(storage)?;
                st.append_item_with_storage(
                    PageItem::Shape {
                        para_index: para_idx,
                        control_index: ctrl_idx,
                    },
                    storage,
                )?;
                // 페이지를 채워 후속 그림/문단이 다음 페이지로 밀리도록.
                st.align_flow_to(fullpage_img_body_h);
                continue;
            }
            match ctrl {
                // 인라인 TAC 표 줄 옆의 글 앞·뒤 장식 표는 블록 표 경로를 타지 않는다
                // (`decoration_table_beside_inline_row`).
                // 표 경로와 같은 장식 배치를 쓰되, 앵커는 흐름이 이미 문단 끝까지 전진했으므로
                // 문단 시작 원점(같은 쪽·단일 때)이다.
                Control::Table(table)
                    if !has_table
                        && crate::renderer::height_measurer::is_non_flow_decoration_table(
                            table,
                        ) =>
                {
                    let anchor_origin = ((st.pages.len(), st.current_column)
                        == (picture_host_origin.0, picture_host_origin.1))
                        .then_some(picture_host_origin.2);
                    let next_para = paragraphs.get(para_idx + 1);
                    crate::renderer::typeset::controls::place_decoration_table_with_storage(
                        st,
                        para_idx,
                        ctrl_idx,
                        para,
                        table,
                        next_para,
                        paragraphs,
                        self.dpi,
                        anchor_origin,
                        |is_column_top| {
                            self.format_table_with_storage(
                                para,
                                para_idx,
                                ctrl_idx,
                                table,
                                measured_tables,
                                styles,
                                composed.get(para_idx),
                                para_idx.checked_sub(1).and_then(|i| paragraphs.get(i)),
                                next_para,
                                is_column_top,
                                storage,
                            )
                        },
                        self,
                        styles,
                        storage,
                    )?;
                }
                // [#6266] 비-TAC 양식 개체는 자기 배치(기준·정렬·오프셋)를 갖는
                // 개체다. 종전에는 IR 에 배치가 없어 무조건 인라인으로 흘렀고,
                // 쪽 하단 가운데 서식 번호가 제목 줄 안에 그려졌다.
                Control::Form(form) if !form.common.treat_as_char => {
                    st.append_item_with_storage(
                        PageItem::Shape {
                            para_index: para_idx,
                            control_index: ctrl_idx,
                        },
                        storage,
                    )?;
                }
                Control::Shape(_) | Control::Picture(_) | Control::Equation(_) => {
                    // [#6146] 저장 리셋 경계에서 떠나는 쪽의 흐름 말미에 이미 흘려
                    // 놓은 자리차지 밴드는 다시 배치하지 않는다.
                    if st.page_tail_spilled_floats.contains(&(para_idx, ctrl_idx)) {
                        continue;
                    }
                    if !has_table {
                        // 원본 HWP3의 호스트는 앞 쪽에 남아도 그림 틀이 넘치고
                        // 다음 쪽 저장 줄이 그 밴드를 예약했다면 그림만 이월한다.
                        if st.col_count == 1
                            && self.profile.get().hwp3_native_layout()
                            && !self.profile.get().session_edited()
                            && (st.pages.len(), st.current_column)
                                == (picture_host_origin.0, picture_host_origin.1)
                        {
                            if let Some(placement) = crate::renderer::float_placement::hwp3_square_picture_before_page_break_placement(
                                para, &paragraphs[para_idx + 1..],
                                st.vpos_page_base.unwrap_or(0), picture_host_origin.2,
                                st.available_height(), self.dpi,
                            ) {
                                st.defer_stored_frame(crate::renderer::typeset::DeferredStoredFrameControl {
                                    target_page: None,
                                    following_body_para_index: None,
                                    kind: crate::renderer::typeset::DeferredStoredFrameKind::Picture,
                                    para_index: para_idx,
                                    control_index: ctrl_idx,
                                    placement,
                                });
                                continue;
                            }
                        }
                        // 다음 본문이 그림 전체 높이에서 시작하는 저장 이월은 호스트와
                        // 개체의 쪽 소유를 분리한다. 현재 쪽 하단을 clamp해 그림을 끼우지 않는다.
                        if st.col_count == 1
                            && (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                            && !self.profile.get().session_edited()
                            && (st.pages.len(), st.current_column)
                                == (picture_host_origin.0, picture_host_origin.1)
                        {
                            if let Some(placements) = crate::renderer::float_placement::stored_picture_group_next_page_placements(
                                para, &paragraphs[para_idx + 1..], st.vpos_page_base.unwrap_or(0),
                                deferral_host_y, st.available_height(), self.dpi,
                            ) {
                                let placement = placements[ctrl_idx];
                                st.defer_stored_frame(crate::renderer::typeset::DeferredStoredFrameControl {
                                    target_page: None,
                                    following_body_para_index: None,
                                    kind: crate::renderer::typeset::DeferredStoredFrameKind::Picture,
                                    para_index: para_idx,
                                    control_index: ctrl_idx,
                                    placement,
                                });
                                continue;
                            }
                            let blocked_by_opening_stack =
                                para_idx.checked_sub(1).and_then(|owner| {
                                    let previous = paragraphs.get(owner)?;
                                    let index = previous.controls.len().checked_sub(1)?;
                                    if !st.current_items.iter().any(|item| {
                                        matches!(item,
                                            PageItem::Shape { para_index, control_index }
                                            if *para_index == owner && *control_index == index
                                        )
                                    }) {
                                        return None;
                                    }
                                    crate::renderer::float_placement::picture_after_opening_stack(
                                        previous,
                                        para,
                                        paragraphs.get(para_idx + 1)?,
                                        *st.paragraph_float_placements.get(&(owner, index))?,
                                        crate::renderer::px_to_hwpunit(
                                            st.inline_flow_column().width,
                                            self.dpi,
                                        ),
                                        st.available_height(),
                                        self.dpi,
                                    )
                                });
                            if let Some(placement) = blocked_by_opening_stack {
                                // 앞 호스트가 소유한 그림 무리는 2행을 같은 쪽에 쌓고,
                                // 이 그림과 뒤 빈 문단은 다음 물리 쪽에 둔다(#9698).
                                st.defer_stored_frame(crate::renderer::typeset::DeferredStoredFrameControl {
                                    target_page: Some(st.pages.len() + 1),
                                    following_body_para_index: Some(para_idx + 1),
                                    kind: crate::renderer::typeset::DeferredStoredFrameKind::Picture,
                                    para_index: para_idx,
                                    control_index: ctrl_idx,
                                    placement,
                                });
                                continue;
                            }
                            // [#8732] 다음 쪽 저장 재시작 문단은 그림과 같은 쪽에서 시작한다.
                            // 빈 문단의 되감김도 이 등식이 쪽 소유를 증명하므로 명시한다.
                            let preceding_frame =
                                st.deferred_next_page_stored_frames.iter().rev().find_map(
                                    |frame| {
                                        if !matches!(
                                        frame.kind,
                                        crate::renderer::typeset::DeferredStoredFrameKind::Picture
                                    ) {
                                            return None;
                                        }
                                        let reset = frame.following_body_para_index?;
                                        (reset > para_idx).then_some((reset, frame.target_page?))
                                    },
                                );
                            if let Some((placement, following_body_para_index)) =
                                crate::renderer::float_placement::stored_picture_next_page_placement(
                                    para,
                                    &paragraphs[para_idx + 1..],
                                    crate::renderer::float_placement::StoredColumnFrame {
                                        source_origin_hu: st.vpos_page_base.unwrap_or(0),
                                        column_anchor_y: st.vpos_col_anchor,
                                    },
                                    preceding_frame.map(|(reset, _)| reset - para_idx - 1),
                                    deferral_host_y,
                                    styles
                                        .para_styles
                                        .get(para.para_shape_id as usize)
                                        .map_or(0.0, |style| style.spacing_before),
                                    st.available_height(),
                                    self.dpi,
                                )
                                .map(|(placement, reset)| (placement, Some(para_idx + 1 + reset)))
                                .or_else(|| crate::renderer::float_placement::stored_background_picture_next_page_placement(
                                    para, &paragraphs[para_idx + 1..],
                                    st.vpos_page_base.unwrap_or(0), deferral_host_y,
                                    st.available_height(), self.dpi).map(|placement| (placement, None)))
                            {
                                let target_page = following_body_para_index.map(|index| {
                                    preceding_frame.filter(|(reset, _)| *reset < index)
                                        .map_or(st.pages.len() + 1, |(_, page)| page + 1)
                                });
                                st.defer_stored_frame(
                                    crate::renderer::typeset::DeferredStoredFrameControl {
                                        target_page,
                                        following_body_para_index,
                                        kind: crate::renderer::typeset::DeferredStoredFrameKind::Picture,
                                        para_index: para_idx,
                                        control_index: ctrl_idx,
                                        placement,
                                    },
                                );
                                continue;
                            }
                        }
                        // [#3738 Stage 22] page-tail Square picture는 anchor 본문을
                        // 현재 쪽에 남기되 그림만 다음 physical page의 narrow wrap
                        // band에 배치한다. p155 그림 64처럼 현재 PageItem에 넣으면
                        // caption이 기존 FootnoteArea와 겹친다.
                        if let Some((wrap_target_para_indices, wrap_anchor)) = self
                            .stored_square_picture_next_page_owner(
                                &st, para_idx, para, paragraphs, ctrl, styles,
                            )
                        {
                            st.defer_square_picture(DeferredSquarePictureControl {
                                para_index: para_idx,
                                control_index: ctrl_idx,
                                wrap_target_para_indices,
                                wrap_anchor,
                            });
                            continue;
                        }
                        // [Issue #476/#4092] treat_as_char 그림/도형은 박스가 속한 line 이 라우팅된
                        // 페이지/단에 등록. paragraph 가 페이지 분할되면 이 시점의
                        // st.current_items 는 마지막 페이지 상태이므로, 그대로 push 하면
                        // 박스가 잘못된 페이지에 떠 있게 된다.
                        // [#5941] `treat_as_char` 뿐 아니라 **비-TAC 그림/도형**도 앵커 줄이
                        // 라우팅된 쪽에 등록한다. 바로 위 `#476/#4092` 주석이 적은 실패 모드
                        // ("paragraph 가 페이지 분할되면 … 박스가 잘못된 페이지에 떠 있게 된다")
                        // 는 TAC 여부와 무관한데 적용 범위가 TAC 으로 좁아, 자리차지/어울림
                        // 개체가 **문단이 끝난 쪽**에 붙었다.
                        //
                        // 실측 `1490000-201600081_roadmap_research.hwp` `pi=23`(용지 기준
                        // 자리차지 묶음, 앵커 줄 0): 문단이 161~162쪽으로 나뉘어 개체가 162쪽에
                        // 붙고, 비워진 161쪽을 본문 34줄이 채워 하단을 555.8px 넘겼다.
                        // 한/글 정본(`Hancom PDF 1.3.0.534`)은 그 그림을 **161쪽**에 둔다.
                        //
                        // 넓혀도 안전하다 — 앵커 줄이 현재 쪽에 있으면
                        // `find_inline_control_target_page` 의 `in_current` 검사가 `None` 을
                        // 돌려주므로 제자리 개체는 하나도 움직이지 않는다. 같은 문서의
                        // `pi=25` 가 그 경우다(`would_route=None`).
                        // [#8660] 쪽 영역 안으로 제한한 문단 기준 개체가 본문 아래 끝을 넘으면
                        // 한컴은 개체만 다음 쪽 본문 맨 위에 그린다(기준 문단은 남는다). 같은 쪽
                        // 아래 끝으로 끌어올리는 그리기 단계 제한(#2032·#2075)보다 먼저 쪽을 정한다.
                        if st.col_count == 1
                            && (st.pages.len(), st.current_column)
                                == (picture_host_origin.0, picture_host_origin.1)
                        {
                            if let Some(placement) = st
                                .restricted_object_host_top(para_idx, para, picture_host_origin.2, self.dpi)
                                .and_then(|host_top| {
                                    crate::renderer::float_placement::overflow_para_object_next_page_placement(
                                        ctrl,
                                        host_top,
                    para.text.is_empty()
                                            && para.controls.iter().all(|c| matches!(c, Control::ColumnDef(_) | Control::SectionDef(_) | Control::Picture(_)))
                                            && paragraphs.get(para_idx + 1).is_some_and(|next| {
                                                next.text.is_empty() && matches!(next.controls.as_slice(), [Control::Table(_)])
                                            }),
                                        st.available_height(),
                                        self.dpi,
                                    )
                                })
                            {
                                let (placement, target_page) = st.place_with_deferred_frames(
                                    paragraphs,
                                    (para_idx, ctrl_idx),
                                    placement,
                                    styles,
                                    self.dpi,
                                );
                                if target_page.is_none() && !st.profile.session_edited() {
                                    if let Some(band) = crate::renderer::typeset::controls::deferred_picture::stored_overflow_picture_band(
                                        para_idx, paragraphs, ctrl, self.dpi,
                                    ) {
                                        st.defer_wrap_band(band);
                                    }
                                }
                                st.defer_stored_frame(
                                    crate::renderer::typeset::DeferredStoredFrameControl {
                                        following_body_para_index: None,
                                        kind: crate::renderer::typeset::DeferredStoredFrameKind::Picture,
                                        para_index: para_idx,
                                        control_index: ctrl_idx,
                                        placement,
                                        target_page,
                                    },
                                );
                                continue;
                            }
                        }
                        // 넘치지 않아도 뒤 저장 줄이 그림을 다음 쪽 맨 위에 두었으면 그림만 넘긴다.
                        if st.col_count == 1
                            && !st.profile.session_edited()
                            && (st.profile.hwp5_stored_pagination_layout()
                                || st.profile.hwpx_stored_layout())
                            && (st.pages.len(), st.current_column)
                                == (picture_host_origin.0, picture_host_origin.1)
                            && st.deferred_next_page_stored_frames.is_empty()
                        {
                            if let Some((placement, band)) = crate::renderer::typeset::controls::deferred_picture::stored_right_picture_next_page(
                                para_idx, paragraphs, ctrl, self.dpi,
                            ) {
                                st.defer_wrap_band(band);
                                st.defer_stored_frame(
                                    crate::renderer::typeset::DeferredStoredFrameControl {
                                        following_body_para_index: None,
                                        kind: crate::renderer::typeset::DeferredStoredFrameKind::Picture,
                                        para_index: para_idx,
                                        control_index: ctrl_idx,
                                        placement,
                                        target_page: None,
                                    },
                                );
                                continue;
                            }
                        }
                        // 저장 되감김으로 나뉜 문단의 자리차지 그림은 저장 줄이 가리키는 쪽에 놓는다.
                        let split_picture = (!st.profile.session_edited()
                            && (st.profile.hwp5_stored_pagination_layout()
                                || st.profile.hwpx_stored_layout())
                            && st.col_count == 1
                            && matches!(
                                st.current_items.as_slice(),
                                [PageItem::PartialParagraph { para_index, start_line, .. }]
                                    if *para_index == para_idx && *start_line > 0
                            ))
                        .then(|| {
                            crate::renderer::typeset::controls::shape_flow::stored_split_host_picture(
                                para,
                                ctrl_idx,
                                paragraphs.get(para_idx + 1),
                                crate::renderer::px_to_hwpunit(st.base_available_height(), self.dpi),
                            )
                        })
                        .flatten();
                        match split_picture {
                            Some(crate::renderer::typeset::controls::shape_flow::SplitHostPicture::OpeningPage) => {
                                if let Some((page_idx, col_idx)) =
                                    crate::renderer::pagination::find_inline_line_target_page(
                                        &st.pages, &st.current_items, para_idx, 0,
                                    )
                                {
                                    st.append_routed_item(
                                        page_idx,
                                        col_idx,
                                        PageItem::Shape {
                                            para_index: para_idx,
                                            control_index: ctrl_idx,
                                        },
                                    );
                                    continue;
                                }
                            }
                            Some(crate::renderer::typeset::controls::shape_flow::SplitHostPicture::ContinuedPage(anchor)) => {
                                st.record_paragraph_float_placement_with_storage(
                                    (para_idx, ctrl_idx),
                                    crate::renderer::float_placement::ParagraphFloatPlacement {
                                        flow: crate::renderer::float_placement::ParagraphFloatFlow::Exclusion,
                                        anchor_y: hwpunit_to_px(anchor, self.dpi),
                                        stored_host_origin: Some(0.0),
                                        stored_successor_line_origin: None,
                                        table_left: None,
                                        table_top: 0.0,
                                        occupied_bottom: 0.0,
                                    },
                                    storage,
                                )?;
                            }
                            None => {}
                        }
                        let routed = match ctrl {
                            // 수식의 원시 제어 슬롯을 저장/재조판 줄 경계에 투영한다.
                            // ComposedParagraph.inline_controls의 line_index는 모든
                            // 개체가 0인 미계산 값이므로 실제 소유 줄로 쓸 수 없다.
                            Control::Equation(eq) if eq.common.treat_as_char => {
                                crate::renderer::pagination::find_inline_control_target_page_with_storage(
                                    &st.pages, &st.current_items, para_idx, ctrl_idx, para, storage,
                                )?
                            }
                            // 앵커 줄만 되감긴 어울림 개체는 문단이 시작한 쪽이 소유한다.
                            _ if !st.profile.session_edited()
                                && st.profile.hwp5_stored_pagination_layout()
                                && crate::renderer::typeset::controls::shape_flow::square_shape_stays_with_paragraph_start(
                                    para, ctrl_idx, &paragraphs[para_idx + 1..],
                                ) =>
                            {
                                crate::renderer::pagination::find_inline_line_target_page(
                                    &st.pages, &st.current_items, para_idx, 0,
                                )
                            }
                            _ if crate::renderer::pagination::is_routable_anchored_picture_or_shape(ctrl) => {
                                crate::renderer::pagination::find_inline_control_target_page_with_storage(
                                    &st.pages, &st.current_items, para_idx, ctrl_idx, para, storage,
                                )?
                            }
                            _ => None,
                        };
                        let item = PageItem::Shape {
                            para_index: para_idx,
                            control_index: ctrl_idx,
                        };
                        match routed {
                            Some((page_idx, col_idx)) => {
                                st.append_routed_item(page_idx, col_idx, item);
                            }
                            None => {
                                st.append_item_with_storage(item, storage)?;
                            }
                        }
                        // [Task #1052] 글상자 내 각주 수집 (engine.rs:1376-1398 동등)
                        // 저장 첫 줄과 배치 전 펜이 같은 원점을 증명하고 같은 쪽/단에
                        // 수용된 host도 확정 원점을 전달한다. 소유 줄이 다른 쪽으로
                        // 옮겨진 그림의 위치를 원시 vpos만으로 추정하지 않는다.
                        let host_top = ((para.line_segs.is_empty() || picture_host_origin.3)
                            && (st.pages.len(), st.current_column)
                                == (picture_host_origin.0, picture_host_origin.1))
                            .then_some(picture_host_origin.2);
                        st.register_side_wrap_picture(para_idx, ctrl_idx, para, host_top, styles);
                        st.register_page_anchored_topbottom_band(para_idx, ctrl_idx, para);
                        // 뒤 저장 어울림 줄이 소유 줄의 그림 프레임을 증명한 경우,
                        // 예약과 실제 출력이 같은 앵커 계획을 소비한다.
                        if !self.profile.get().session_edited()
                            && (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                            && (st.pages.len(), st.current_column)
                                == (picture_host_origin.0, picture_host_origin.1)
                            && st.current_items.iter().any(|item| {
                                matches!(item, PageItem::FullParagraph { para_index } if *para_index == para_idx)
                            })
                        {
                            if let Some(placement) = paragraphs.get(para_idx + 1).and_then(|next| {
                                crate::renderer::float_placement::stored_tail_square_picture_placement(
                                    para, next, ctrl_idx, picture_host_origin.2, self.dpi,
                                )
                            }) {
                                st.record_paragraph_float_placement_with_storage((para_idx, ctrl_idx), placement, storage)?;
                                st.register_side_wrap_picture(para_idx, ctrl_idx, para, Some(placement.anchor_y), styles);
                            }
                        }
                        // 이 쪽 맨 위로 이월한 왼쪽 그림과 겹치는 자기 그림은 그 아래에 둔다.
                        if let Some(anchor_y) = (st.pages.len(), st.current_column)
                            .eq(&(picture_host_origin.0, picture_host_origin.1))
                            .then(|| {
                                st.anchor_below_page_start_picture(
                                    paragraphs,
                                    (para_idx, ctrl_idx),
                                    picture_host_origin.2,
                                    self.dpi,
                                )
                            })
                            .flatten()
                        {
                            st.record_paragraph_float_placement_with_storage(
                                (para_idx, ctrl_idx),
                                crate::renderer::float_placement::ParagraphFloatPlacement {
                                    flow: crate::renderer::float_placement::ParagraphFloatFlow::Exclusion,
                                    anchor_y,
                                    stored_host_origin: Some(picture_host_origin.2),
                                    stored_successor_line_origin: None,
                                    table_left: None,
                                    table_top: 0.0,
                                    occupied_bottom: 0.0,
                                },
                                storage,
                            )?;
                            st.register_side_wrap_picture(
                                para_idx,
                                ctrl_idx,
                                para,
                                Some(anchor_y),
                                styles,
                            );
                        }
                        // 빈 저장 호스트 앞을 같은 앵커의 겹침 금지 그림들이 닫으면,
                        // 측정한 전체 프레임 예약과 각 그림의 개별 원점을 함께 발행한다.
                        let opening_picture_stack = st.col_count == 1
                            && st.current_start_height == 0.0
                            && st.current_zone_y_offset == 0.0
                            && matches!(st.current_items.first(),
                                Some(PageItem::FullParagraph { para_index })
                                if *para_index == para_idx);
                        if !self.profile.get().session_edited()
                            && (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                            && (opening_picture_stack
                                || (st.pages.len(), st.current_column)
                                    == (picture_host_origin.0, picture_host_origin.1))
                        {
                            if let Some(placement) =
                                crate::renderer::float_placement::trailing_picture_gap_placement(
                                    para,
                                    &paragraphs[para_idx + 1..],
                                    ctrl_idx,
                                    picture_host_origin.2,
                                    self.dpi,
                                )
                                .filter(|p| {
                                    p.occupied_bottom <= st.available_height()
                                        && p.table_top >= st.current_height
                                })
                            {
                                st.record_paragraph_float_placement_with_storage(
                                    (para_idx, ctrl_idx),
                                    placement,
                                    storage,
                                )?;
                                st.add_visible_float_exclusion(
                                    super::super::VisibleFloatExclusion {
                                        para_index: para_idx,
                                        table_index: None,
                                        top: placement.table_top,
                                        bottom: placement.occupied_bottom,
                                    },
                                );
                                continue;
                            }
                            let host_style = styles.para_styles.get(para.para_shape_id as usize);
                            if let Some(placements) =
                                crate::renderer::float_placement::stored_picture_stack_before_host(
                                    para,
                                    if opening_picture_stack {
                                        0
                                    } else {
                                        st.vpos_page_base.unwrap_or(0)
                                    },
                                    if opening_picture_stack {
                                        0.0
                                    } else {
                                        picture_host_origin.2
                                    },
                                    host_style.map_or(0.0, |s| s.margin_left),
                                    host_style.map_or(0.0, |s| s.spacing_after),
                                    opening_picture_stack.then(|| {
                                        crate::renderer::px_to_hwpunit(
                                            st.inline_flow_column().width,
                                            self.dpi,
                                        )
                                    }),
                                    self.dpi,
                                )
                            {
                                if let Some((_, selected)) = placements
                                    .iter()
                                    .find(|(index, _)| *index == ctrl_idx)
                                    .copied()
                                    .filter(|(_, p)| {
                                        p.paragraph_end(st.current_height, 0.0)
                                            <= st.available_height()
                                    })
                                {
                                    for (index, placement) in placements {
                                        st.record_paragraph_float_placement_with_storage(
                                            (para_idx, index),
                                            placement,
                                            storage,
                                        )?;
                                    }
                                    st.align_flow_to(
                                        st.current_height
                                            .max(selected.paragraph_end(st.current_height, 0.0)),
                                    );
                                    continue;
                                }
                            }
                        }
                        // 저장된 그림 앞 공간과 뒤 호스트 줄을 하나의 프레임으로 예약한다.
                        // HWP3 변환본도 원본 줄의 앞·개체·뒤 경계가 모두 닫히면 같은 프레임이다.
                        // 현재 단에서만 확정하고 편집 흐름에는 적용하지 않는다.
                        if (self.profile.get().hwp5_stored_pagination_layout()
                            || self.profile.get().hwpx_stored_layout()
                            || self.profile.get().hwp3_layout())
                            && !self.profile.get().session_edited()
                            && (st.pages.len(), st.current_column)
                                == (picture_host_origin.0, picture_host_origin.1)
                            && st.current_items.iter().any(|item| {
                                matches!(item, PageItem::FullParagraph { para_index } if *para_index == para_idx)
                            })
                        {
                            if st.paragraph_float_placements.get(&(para_idx, ctrl_idx))
                                .is_some_and(|placement| matches!(placement.flow,
                                    crate::renderer::float_placement::ParagraphFloatFlow::StoredPictureGroup { .. }))
                            {
                                continue;
                            }
                            let grouped = para_idx.checked_sub(1).and_then(|previous| {
                                let previous = paragraphs.get(previous)?;
                                let next = paragraphs.get(para_idx + 1)?;
                                let host_style = styles.para_styles.get(para.para_shape_id as usize)?;
                                let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
                                crate::renderer::float_placement::stored_picture_group_before_host_placement(
                                    previous, para, next, host_style.spacing_after,
                                    next_style.spacing_before, st.vpos_page_base.unwrap_or(0),
                                    picture_host_origin.2, self.dpi,
                                )
                            });
                            if let Some(placements) = grouped {
                                if let Some(selected) = placements.get(ctrl_idx).copied().filter(|p| {
                                    p.paragraph_end(st.current_height, 0.0) <= st.available_height()
                                        && p.paragraph_end(st.current_height, 0.0) >= st.current_height
                                }) {
                                    for (index, placement) in placements.into_iter().enumerate() {
                                        st.record_paragraph_float_placement_with_storage((para_idx, index), placement, storage)?;
                                    }
                                    st.align_flow_to(selected.paragraph_end(st.current_height, 0.0));
                                    continue;
                                }
                            }
                            let saved = para_idx.checked_sub(1).and_then(|previous| {
                                let previous = paragraphs.get(previous)?;
                                let next = paragraphs.get(para_idx + 1)?;
                                let host_style = styles.para_styles.get(para.para_shape_id as usize)?;
                                let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
                                let previous_spacing_after = styles.para_styles
                                    .get(previous.para_shape_id as usize)
                                    .map_or(0.0, |style| style.spacing_after);
                                crate::renderer::float_placement::stored_picture_before_host_placement(
                                    previous, para, next, previous_spacing_after, host_style.spacing_after,
                                    next_style.spacing_before, st.vpos_page_base.unwrap_or(0),
                                    picture_host_origin.2, self.dpi,
                                ).or_else(|| crate::renderer::float_placement::stored_picture_empty_host_placement(
                                    previous, para, next, next_style.spacing_before,
                                    st.vpos_page_base.unwrap_or(0), picture_host_origin.2, self.dpi,
                                ))
                            });
                            if let Some(placement) = saved.filter(|p| {
                                p.paragraph_end(st.current_height, 0.0) <= st.available_height()
                                    && p.paragraph_end(st.current_height, 0.0) >= st.current_height
                            }) {
                                st.record_paragraph_float_placement_with_storage((para_idx, ctrl_idx), placement, storage)?;
                                st.align_flow_to(placement.paragraph_end(st.current_height, 0.0));
                                continue;
                            }
                        }
                        if (self.profile.get().hwp5_stored_pagination_layout()
                                || self.profile.get().hwpx_stored_layout())
                                && !self.profile.get().session_edited()
                                && (st.pages.len(), st.current_column)
                                    == (picture_host_origin.0, picture_host_origin.1)
                                && st.current_items.iter().any(|item| {
                                    matches!(item, PageItem::FullParagraph { para_index } if *para_index == para_idx)
                                })
                            {
                                // 같은 호스트의 계획 묶음은 한 번에 발행했다. 형제 그림이
                                // 이미 전환한 흐름 원점을 이전 page 원점으로 다시 바꾸지 않는다.
                                if st.paragraph_float_placements.get(&(para_idx, ctrl_idx))
                                    .is_some_and(|placement| matches!(placement.flow,
                                        crate::renderer::float_placement::ParagraphFloatFlow::StoredPictureGroup { .. }))
                                {
                                    continue;
                                }
                                let saved = crate::storage::with_optional(|failure| paragraphs.get(para_idx + 1).and_then(|next| {
                                    // 앞 그림의 측정 흐름이 저장 원점과 다르면 중간부터
                                    // 절대 저장 좌표를 재개해 선행 본문을 덮지 않는다.
                                    let unresolved_picture_flow = st.current_items.iter().any(|item| {
                                        let PageItem::Shape { para_index: owner, control_index } = item else { return false; };
                                        if *owner == para_idx { return false; }
                                        let Some(Control::Picture(picture)) = paragraphs.get(*owner).and_then(|p| p.controls.get(*control_index)) else { return false; };
                                        !picture.common.treat_as_char
                                            && picture.common.text_wrap == crate::model::shape::TextWrap::TopAndBottom
                                            && !st.paragraph_float_placements.get(&(*owner, *control_index)).is_some_and(|placement| matches!(placement.flow, crate::renderer::float_placement::ParagraphFloatFlow::StoredPicture { .. } | crate::renderer::float_placement::ParagraphFloatFlow::StoredPictureGroup { .. }))
                                    });
                                    if unresolved_picture_flow { return None; }
                                    let host_style = styles.para_styles.get(para.para_shape_id as usize)?;
                                    let next_style = styles.para_styles.get(next.para_shape_id as usize)?;
                                    // 단 상단 첫 저장 줄의 앞 간격은 inset이며
                                    // 원본 저장 좌표계의 원점으로 빼지 않는다.
                                    let first_para = st.current_items.iter().find_map(|item| {
                                        match item {
                                            PageItem::FullParagraph { para_index } => paragraphs.get(*para_index),
                                            _ => None,
                                        }
                                    })?;
                                    let first_before = styles.para_styles.get(first_para.para_shape_id as usize)?.spacing_before;
                                    let base = st.vpos_page_base.unwrap_or(0);
                                    let retained_before = first_before.max(0.0).min(hwpunit_to_px(base.max(0), self.dpi));
                                    let frame_vpos = base - crate::renderer::px_to_hwpunit(retained_before, self.dpi);
                                    // 실제 앞 커서는 저장 vpos 스냅(VPOS_CORR)을 마친 문단 시작이다.
                                    // 스냅 전 측정 누적에는 앞 문단의 sb·trailing_ls drift 가 남는다.
                                    // 스냅 좌표계는 `base` 원점이므로 `frame_vpos` 원점으로 옮긴다.
                                    let actual_host_flow_y = match st.vpos_snapped_flow_start {
                                        Some((snapped, y)) if snapped == para_idx => {
                                            y + hwpunit_to_px(base - frame_vpos, self.dpi)
                                        }
                                        _ => picture_host_origin.2,
                                    };
                                    let following = paragraphs.get(para_idx + 2).and_then(|f| {
                                        let sb = styles.para_styles.get(f.para_shape_id as usize)?.spacing_before;
                                        Some((f, sb))
                                    });
                                    if let Some(placements) = crate::renderer::float_placement::stored_picture_group_frame_placement(
                                        para, next, host_style.spacing_before,
                                        next_style.spacing_before, frame_vpos, actual_host_flow_y, self.dpi,
                                    ) {
                                        let selected = *placements.get(ctrl_idx)?;
                                        if selected.occupied_bottom <= st.available_height()
                                            && selected.anchor_y <= st.current_height
                                        {
                                            for (index, placement) in placements.into_iter().enumerate() {
                                                crate::storage::optional(st.record_paragraph_float_placement_with_storage((para_idx, index), placement, storage), failure)?;
                                            }
                                            // 계획의 본문 좌표와 다음 실제 커서가 같은 축을 쓴다.
                                            st.record_vpos_page_origin(Some(frame_vpos));
                                            st.record_vpos_lazy_origin(None);
                                            st.record_vpos_snapped_flow_start(para_idx, selected.anchor_y);
                                            return Some(selected);
                                        }
                                    }
                                    crate::renderer::float_placement::stored_picture_successor_with_following_placement(
                                        para, next, following, host_style.spacing_before,
                                        host_style.spacing_after, next_style.spacing_before,
                                        frame_vpos, actual_host_flow_y,
                                        Some(st.current_height + hwpunit_to_px(base - frame_vpos, self.dpi)),
                                        self.dpi,
                                    )
                                }))?;
                                if let Some(placement) = saved.filter(|p| {
                                    p.occupied_bottom <= st.available_height()
                                        && p.anchor_y <= st.current_height
                                }) {
                                    st.record_paragraph_float_placement_with_storage((para_idx, ctrl_idx), placement, storage)?;
                                    st.align_flow_to(placement.paragraph_end(st.current_height, 0.0));
                                    continue;
                                }
                            }
                        // 독립 글상자와 묶음 안 글상자 모두 같은 쪽의 각주 영역에 등록한다.
                        if let Control::Shape(shape_obj) = ctrl {
                            crate::renderer::pagination::visit_shape_textbox_footnotes(
                                shape_obj,
                                |textbox_index, tb_para_index, tb_control_index, note| {
                                    if !st.pages.is_empty() {
                                        st.record_current_footnote_with_storage(
                                            FootnoteRef {
                                                column_index: 0,
                                                number: note.number,
                                                source: FootnoteSource::ShapeTextBox {
                                                    para_index: para_idx,
                                                    shape_control_index: ctrl_idx,
                                                    textbox_index,
                                                    tb_para_index,
                                                    tb_control_index,
                                                },
                                                fragment: None,
                                            },
                                            storage,
                                        )?;
                                        st.add_footnote_height(estimate_footnote_note_height(
                                            note, self.dpi,
                                        ));
                                    }
                                    Ok(())
                                },
                            )?;
                        }
                        // Task #409 v2: 비-TAC TopAndBottom + vert=Para Picture/Shape 는
                        // layout 에서 picture_footnote.rs:356 의 `y_offset + total_height`
                        // 패턴으로 후속 콘텐츠를 개체 높이만큼 밀어냄. 하지만 paragraph
                        // line_seg 의 lh 는 텍스트 baseline 만 반영하므로 페이지네이션의
                        // current_height 가 개체 높이만큼 부족하게 누적되어 page packing
                        // 시 layout 실제 y 와 어긋남 (21페이지: pagination used=803px vs
                        // layout y=1275px → pi=192 가 21페이지에 packing 되었다가
                        // overflow 로 잘림). pagination 측에서도 layout 과 동일하게
                        // 개체 높이를 current_height 에 누적.
                        use crate::model::shape::{TextWrap, VertRelTo};
                        let host_spacing_before = styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before);
                        let host_spacing_after = styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_after);
                        // (obj_h, extra=obj_h+margin_bottom, h_left, h_right px)
                        let pushdown_h: Option<(f64, f64, f64, f64)> = match ctrl {
                            Control::Picture(pic)
                                if !pic.common.treat_as_char
                                    && matches!(pic.common.text_wrap, TextWrap::TopAndBottom)
                                    && matches!(pic.common.vert_rel_to, VertRelTo::Para) =>
                            {
                                let h = crate::renderer::composer::captioned_picture_height_px(
                                    pic, self.dpi,
                                );
                                let mb = hwpunit_to_px(pic.common.margin.bottom as i32, self.dpi);
                                let hl =
                                    hwpunit_to_px(pic.common.horizontal_offset as i32, self.dpi);
                                let hr = hl + hwpunit_to_px(pic.common.width as i32, self.dpi);
                                // [#7470] 그림 띠에 흡수된 빈 host 줄은 이미 흐름에 더한 문단
                                // 높이에서 돌려준다(배치 `layout_shape_item` #683 과 같은 판별).
                                let absorbed_host_line =
                                    crate::renderer::absorbed_host_line_return_px(
                                        para,
                                        &pic.common,
                                        host_spacing_before,
                                        host_spacing_after,
                                        self.dpi,
                                    );
                                let host_line = hwpunit_to_px(
                                    crate::renderer::hwp3_caption_host::line_advance_hwp(
                                        para,
                                        pic,
                                        self.profile.get(),
                                        paragraphs.get(para_idx + 1),
                                    ),
                                    self.dpi,
                                );
                                let source_end = ((st.pages.len(), st.current_column)
                                    == (picture_host_origin.0, picture_host_origin.1))
                                    .then(|| {
                                        crate::renderer::hwp3_caption_host::stored_flow_end_px(
                                            para,
                                            pic,
                                            self.profile.get(),
                                            paragraphs.get(para_idx + 1),
                                            picture_host_origin.2,
                                            self.dpi,
                                        )
                                    })
                                    .flatten()
                                    .filter(|end| *end <= st.available_height());
                                // 띠가 줄 상자 아래에서 시작하는 글 없는 host 는 줄이 띠 위에
                                // 따로 있다 — 다음 문단은 문단 시작 + 오프셋 + 띠에서 시작한다
                                // (배치 `layout_shape_item` 과 같은 판정).
                                let absorbed_next_spacing = (pic.caption.is_none()
                                    && (st.pages.len(), st.current_column)
                                        == (picture_host_origin.0, picture_host_origin.1))
                                    .then(|| {
                                        if crate::renderer::textless_host_line_above_topbottom_float(
                                            paragraphs,
                                            para_idx,
                                            &pic.common,
                                        ) {
                                            return Some(0.0);
                                        }
                                        if st.profile.session_edited()
                                            || !(st.profile.hwp5_stored_pagination_layout()
                                                || st.profile.hwpx_stored_layout())
                                        {
                                            return None;
                                        }
                                        let next = paragraphs.get(para_idx + 1);
                                        crate::renderer::stored_text_host_line_above_topbottom_float(
                                            para,
                                            next,
                                            &pic.common,
                                            host_spacing_before,
                                            next.and_then(|next| {
                                                styles.para_styles.get(next.para_shape_id as usize)
                                            })
                                            .map_or(0.0, |style| style.spacing_before),
                                            self.dpi,
                                        )
                                    })
                                    .flatten();
                                let band_end_above_line = absorbed_next_spacing.map(|absorbed| {
                                    picture_host_origin.2
                                        + hwpunit_to_px(
                                            crate::renderer::float_placement::signed_hwpunit(
                                                pic.common.vertical_offset,
                                            ),
                                            self.dpi,
                                        )
                                        + h
                                        + mb
                                        - absorbed
                                });
                                // 음수 오프셋으로 문단 위끝 위에 걸친 몫은 흐름을 밀지 않는다
                                // (빈 host 위에 통째로 올라간 머리 배너는 0 — 다음 문단 저장 vpos 가
                                // host 줄 바로 뒤다, `topbottom_picture_overhang_above_para_px`).
                                let overhang =
                                    crate::renderer::float_placement::topbottom_picture_overhang_above_para_px(
                                        &pic.common,
                                        self.dpi,
                                    );
                                // 호스트 글줄은 이미 current_height에 들어 있다. 문단
                                // 앵커에서 계산한 실제 끝까지 남은 띠만 예약한다.
                                let advance = source_end.or(band_end_above_line).map_or(
                                    (h + mb - overhang - absorbed_host_line).max(0.0) + host_line,
                                    |end| (end - st.current_height).max(0.0),
                                );
                                Some((h, advance, hl, hr))
                            }
                            Control::Shape(s)
                                if !s.common().treat_as_char
                                    && matches!(s.common().text_wrap, TextWrap::TopAndBottom)
                                    && matches!(s.common().vert_rel_to, VertRelTo::Para) =>
                            {
                                let cm = s.common();
                                let h = hwpunit_to_px(
                                    s.restricted_textbox_table_height_hu()
                                        .map_or(cm.height as i32, |h| h.max(cm.height as i32)),
                                    self.dpi,
                                );
                                let mb = hwpunit_to_px(cm.margin.bottom as i32, self.dpi);
                                let hl = hwpunit_to_px(cm.horizontal_offset as i32, self.dpi);
                                let hr = hl + hwpunit_to_px(cm.width as i32, self.dpi);
                                // 도형 띠에 흡수된 빈 host 줄도 그림과 같은 판별을 쓴다.
                                // 문단 측정이 이미 소비한 줄을 다시 예약하면 배치의
                                // layout_shape_item보다 뒤 콘텐츠의 예산이 작아진다.
                                let absorbed_host_line =
                                    crate::renderer::absorbed_host_line_return_px(
                                        para,
                                        cm,
                                        host_spacing_before,
                                        host_spacing_after,
                                        self.dpi,
                                    );
                                // 글 없는 host 의 줄 아래에서 시작하는 도형 띠는 그림과 같이 문단
                                // 위끝 + 오프셋에서 잰다(배치 `layout_shape_item` 과 같은 판정).
                                let band_below_line = crate::renderer::composer::shape_caption_for_layout(s)
                                    .is_none()
                                    && (st.pages.len(), st.current_column)
                                        == (picture_host_origin.0, picture_host_origin.1)
                                    && crate::renderer::textless_host_line_above_topbottom_float(
                                        paragraphs, para_idx, cm,
                                    );
                                let extra = if band_below_line {
                                    picture_host_origin.2
                                        + hwpunit_to_px(
                                            crate::renderer::float_placement::signed_hwpunit(
                                                cm.vertical_offset,
                                            ),
                                            self.dpi,
                                        )
                                        + h
                                        + mb
                                        - st.current_height
                                } else {
                                    h + mb - absorbed_host_line
                                };
                                Some((h, extra.max(0.0), hl, hr))
                            }
                            _ => None,
                        };
                        if let Some((obj_h, extra, h_left, h_right)) = pushdown_h {
                            // [Task #1079] 파일 vpos 가 이미 그림 공간을 반영(그림 para 줄
                            // 앞 gap ≥ 그림 높이)하면 VPOS_CORR sync 가 그 공간을 따르므로
                            // pushdown 가산은 이중 계상. gap 이 그림 높이 미만(파일 vpos
                            // 미반영, Task #409 계열)일 때만 가산. gap 이 개체의 오프셋 + 높이를
                            // 담는지는 배치와 같은 공용 판정을 쓴다.
                            // 편집으로 밀린 문단이 이 쪽을 열었으면 저장 gap 은 앞 쪽에 있던 자리라
                            // 이 쪽 흐름에는 그림 높이가 들어 있지 않다.
                            let opens_page = para.stored_flow_shifted
                                && st
                                    .current_items
                                    .first()
                                    .and_then(crate::renderer::typeset::page_item_para_index)
                                    == Some(para_idx);
                            // 그때 글줄은 그림 상자 끝에서 시작하고, 상자는 문단 위 간격을 품는다.
                            let extra = opens_page
                                .then(|| {
                                    crate::renderer::composer::page_opening_table_lead(
                                        paragraphs, para_idx, styles, self.dpi,
                                    )
                                })
                                .flatten()
                                .map_or(extra, |lead| hwpunit_to_px(lead, self.dpi));
                            let already_accounted = !opens_page
                                && match ctrl {
                                    Control::Picture(pic) => {
                                        crate::renderer::stored_gap_holds_own_topbottom_object(
                                            paragraphs,
                                            para_idx,
                                            &pic.common,
                                            obj_h,
                                            self.dpi,
                                        )
                                    }
                                    Control::Shape(s) => {
                                        crate::renderer::stored_gap_holds_own_topbottom_object(
                                            paragraphs,
                                            para_idx,
                                            s.common(),
                                            obj_h,
                                            self.dpi,
                                        )
                                    }
                                    _ => false,
                                };
                            // [#6888] 자기 앵커보다 아래로 떨어진 개체는 뒤따르는
                            // 문단을 밀지 않는다 — 판별은 공용 헬퍼에 둔다(배치와
                            // 같은 답을 써야 `#409` 가 막으려던 desync 가 안 생긴다).
                            let displaced_below_following_flow = match ctrl {
                                Control::Picture(pic) => {
                                    crate::renderer::topbottom_float_displaced_below_following_flow(
                                        para,
                                        paragraphs.get(para_idx + 1),
                                        &pic.common,
                                        self.dpi,
                                    )
                                }
                                Control::Shape(s) => {
                                    crate::renderer::topbottom_float_displaced_below_following_flow(
                                        para,
                                        paragraphs.get(para_idx + 1),
                                        s.common(),
                                        self.dpi,
                                    )
                                }
                                _ => false,
                            };
                            if !already_accounted && !displaced_below_following_flow {
                                // [#2814] 절반쪽급 그림이 한 문단에 여럿 스택되면 한컴은
                                // 흐름처럼 쪽을 채우며 다음 쪽으로 넘긴다(창조경제 보고서:
                                // 절반쪽 그림 37장 = 쪽당 2장 × ~19쪽; #1995 의 전면 그림
                                // 1장/쪽과 별개 축). 이 그림을 더하면 스택 하단이 본문을
                                // 넘고 현재 쪽에 이미 다른 항목이 있으면, 방금 push 한 이
                                // Shape 항목을 새 쪽으로 이월하고 스택을 리셋한다.
                                // 발동은 3장 이상으로 한정 — 2장 스택은 한컴이 razor-full
                                // 페이지에 압축 유지하는 실측 반례(1051000-201800093 p60,
                                // 158쪽 정답 유지)가 있어 제외한다.
                                // [#7470] 그림 1장: 한/글은 문단 기준 그림의 **실제 하단**(문단 시작
                                // + 세로 오프셋 + 높이)이 본문을 넘으면 host 줄은 두고 그림만 다음 쪽
                                // 맨 위로 넘긴다(memo_field pi335: 887 + 775 > 971). 흐름 누적이 아니라
                                // 그림 위치로 판정한다(issue5595: 문단 시작 0 + 506 < 548 이면 유지).
                                // 단 맨 위에서 시작한 host 는 넘겨도 다음 쪽에서 같은 높이로 넘치므로
                                // 그대로 둔다(156634833 2쪽: 쪽 맨 위 그림, 한/글도 그 쪽에 둠).
                                // 그림 뒤 흐름이 다음 쪽에서 시작한다는 저장 사다리의 증언(다음 문단
                                // vpos 되감김)이 있을 때만 넘긴다. 다음 문단이 같은 쪽 사다리를 이으면
                                // 한/글은 그림만 다음 쪽 맨 위로 미루고 흐름은 이 쪽에서 계속한다
                                // (task1725 문단 1402→1403) — 그 이월은 이 경로가 표현하지 못한다.
                                // 쪽 영역 제한을 끈 그림은 넘겨지지 않고 본문 아래로 나간 채 그 쪽에 남는다.
                                let single_picture_overflows = pushdown_topbottom_ctrl_count == 1
                                    && picture_host_origin.0 == st.pages.len()
                                    && picture_host_origin.1 == st.current_column
                                    && deferral_host_y > 1.0
                                    && stored_ladder_restarts_after(
                                        para,
                                        paragraphs.get(para_idx + 1),
                                    )
                                    && match ctrl {
                                        Control::Picture(pic) if pic.common.flow_with_text => {
                                            let v_off = hwpunit_to_px(
                                                crate::renderer::float_placement::signed_hwpunit(
                                                    pic.common.vertical_offset,
                                                )
                                                .max(0),
                                                self.dpi,
                                            );
                                            deferral_host_y + v_off + obj_h
                                                > st.available_height() + 0.5
                                        }
                                        _ => false,
                                    };
                                if pushdown_topbottom_ctrl_count >= 3 || single_picture_overflows {
                                    let ovl_base = topbottom_cols
                                        .iter()
                                        .filter(|c| c.1 > h_left && c.0 < h_right)
                                        .map(|c| c.2)
                                        .fold(0.0_f64, f64::max);
                                    let before_max =
                                        topbottom_cols.iter().map(|c| c.2).fold(0.0_f64, f64::max);
                                    let delta = (ovl_base + extra - before_max).max(0.0);
                                    let self_is_last = matches!(
                                        st.current_items.last(),
                                        Some(PageItem::Shape { para_index: p, control_index: c })
                                            if *p == para_idx && *c == ctrl_idx
                                    );
                                    if delta > 0.0
                                        && st.current_height + delta > st.available_height() + 0.5
                                        && self_is_last
                                        && st.current_items.len() > 1
                                    {
                                        st.remove_last_item();
                                        st.advance_column_or_new_page_with_storage(storage)?;
                                        st.append_item_with_storage(
                                            PageItem::Shape {
                                                para_index: para_idx,
                                                control_index: ctrl_idx,
                                            },
                                            storage,
                                        )?;
                                        topbottom_cols.clear();
                                    }
                                }
                                // [#2097] 같은 문단의 TopAndBottom float pushdown 을 가로
                                // 컬럼 모델로 예약한다. 판별 축은 세로 offset 이 아니라 가로
                                // 겹침 — 가로로 겹치는 float 은 세로로 스택되어 합산
                                // (1342000 취업정책연구: 큰 그림 4장이 같은 단 off≈0 에 스택,
                                // 세로 offset 은 작아 offset-union 은 오병합), 가로로 분리된
                                // float 은 나란히라 같은 세로 band 를 공유해 max 예약
                                // (17809123 자원봉사증: 좌우 그림 2장 h-range 분리). 예약
                                // 총량 = max(컬럼별 스택 높이). 새 float 이 겹치는 컬럼(들)에
                                // 스택되면 그 컬럼 높이에 extra 가산, 안 겹치면 새 컬럼. 단일
                                // float 은 컬럼 1개=extra 라 동작 불변.
                                let overlapping: Vec<usize> = storage.collect(
                                    topbottom_cols
                                        .iter()
                                        .enumerate()
                                        .filter(|(_, c)| c.1 > h_left && c.0 < h_right)
                                        .map(|(i, _)| i),
                                )?;
                                let applied_before =
                                    topbottom_cols.iter().map(|c| c.2).fold(0.0_f64, f64::max);
                                if overlapping.is_empty() {
                                    storage.push(&mut topbottom_cols, (h_left, h_right, extra))?;
                                } else {
                                    let base = overlapping
                                        .iter()
                                        .map(|&i| topbottom_cols[i].2)
                                        .fold(0.0_f64, f64::max);
                                    let new_l = overlapping
                                        .iter()
                                        .map(|&i| topbottom_cols[i].0)
                                        .fold(h_left, f64::min);
                                    let new_r = overlapping
                                        .iter()
                                        .map(|&i| topbottom_cols[i].1)
                                        .fold(h_right, f64::max);
                                    for &i in overlapping.iter().rev() {
                                        topbottom_cols.remove(i);
                                    }
                                    storage
                                        .push(&mut topbottom_cols, (new_l, new_r, base + extra))?;
                                }
                                let applied_after =
                                    topbottom_cols.iter().map(|c| c.2).fold(0.0_f64, f64::max);
                                st.advance_flow_by((applied_after - applied_before).max(0.0));
                            }
                        }
                    }
                }
                Control::Footnote(_)
                    if st.line_registered_notes.contains(&(para_idx, ctrl_idx)) =>
                {
                    // 분할 조각 확정 때 참조 줄의 쪽에 이미 등록했다.
                }
                Control::Footnote(fn_ctrl) => {
                    self.register_body_footnote(
                        st,
                        para_idx,
                        para,
                        paragraphs,
                        ctrl_idx,
                        fn_ctrl,
                        styles,
                        native_hwp5_footnote_break,
                    );
                    self.reserve_current_body_note_area(st, paragraphs, styles);
                }
                _ => {}
            }
        }
        // #6950: text and its tail table may be emitted in paint order rather
        // than logical order. Finish the paragraph after ALL its controls;
        // post-text must not return flow to a position above its own table.
        let spacing_after = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_after);
        let stored_ladder_is_source = (st.profile.hwp5_stored_pagination_layout()
            || st.profile.hwpx_stored_layout())
            && !st.profile.session_edited();
        let spacing_after = crate::renderer::float_placement::paragraph_float_closing_spacing_after(
            stored_ladder_is_source,
            para,
            paragraphs.get(para_idx + 1),
            spacing_after,
        );
        let closed_stack_lift = stored_ladder_is_source
            .then(|| {
                crate::renderer::stored_float_anchor::closed_stack_paragraph_end_lift_px(
                    para,
                    paragraphs.get(para_idx + 1),
                    styles,
                    self.dpi,
                )
            })
            .flatten();
        st.finish_paragraph_float_flow(para_idx, spacing_after, closed_stack_lift);

        Ok(())
    }
}

/// [#7470] 저장 사다리가 이 문단 뒤에서 되감기는가 — 다음 문단이 새 쪽에서 시작한다는 한/글의 증언.
fn stored_ladder_restarts_after(para: &Paragraph, next: Option<&Paragraph>) -> bool {
    let stored = |seg: &&crate::model::paragraph::LineSeg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    };
    match (
        para.line_segs.first().filter(stored),
        next.and_then(|n| n.line_segs.first()).filter(stored),
    ) {
        (Some(cur), Some(next)) => next.vertical_pos < cur.vertical_pos,
        _ => false,
    }
}
