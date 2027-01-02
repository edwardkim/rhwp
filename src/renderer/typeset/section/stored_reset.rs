//! 구역 문단 처리의 apply_stored_paragraph_boundary 단계. 조건·예약·발행 순서를 유지한다.
use crate::renderer::typeset::{
    hwpunit_to_px, is_synthetic_line_seg, native_near_top_reset_exceeds_remaining,
    near_top_reset_page_is_barely_started, page_holds_only_fresh_table_continuation,
    page_item_para_index, page_item_vpos_base, para_has_visible_text,
    para_hosts_page_anchored_block, para_is_page_bottom_fixed_table_anchor,
    stored_vpos_top_collision, ColumnBreakType, ColumnType, Control, MeasuredTable, Paragraph,
    ResolvedStyleSet, TypesetEngine, TypesetState,
};
impl TypesetEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn apply_stored_paragraph_boundary(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        has_table: bool,
        hwp3_origin_page_tolerance: bool,
        profile: crate::model::provenance::LayoutCompatibilityProfile,
        body_height_hu_for_variant: i32,
        measured_tables: &[MeasuredTable],
        boundary: &super::entry::ParagraphBoundary<'_>,
    ) {
        match self.apply_stored_paragraph_boundary_with_storage(
            st,
            para_idx,
            para,
            paragraphs,
            styles,
            has_table,
            hwp3_origin_page_tolerance,
            profile,
            body_height_hu_for_variant,
            measured_tables,
            boundary,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn apply_stored_paragraph_boundary_with_storage<S: crate::storage::Storage>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        has_table: bool,
        hwp3_origin_page_tolerance: bool,
        profile: crate::model::provenance::LayoutCompatibilityProfile,
        body_height_hu_for_variant: i32,
        measured_tables: &[MeasuredTable],
        boundary: &super::entry::ParagraphBoundary<'_>,
        storage: &S,
    ) -> Result<(), S::Error> {
        let reset_consumed_by_empty_prefix = st.consume_saved_empty_run_reset(para_idx, paragraphs);
        let para_style = boundary.para_style;
        let overlay_columndef_separator_break = boundary.overlay_columndef_separator_break;
        // Task #321: 문단간 vpos-reset 기반 강제 분할
        // HWP LINE_SEG의 vertical_pos는 페이지 내 흐름 y 좌표.
        // 현재 문단 first_vpos=0이고 직전 문단이 같은 단에 있으며 last_vpos가 충분히 큰 경우,
        // HWP가 pi 경계에서 페이지/단 분할을 의도한 것 → 강제 분할.
        // [Task #362] wrap-around zone 활성 중에는 vpos-reset 가드 무시 (기존).
        // [Task #724] vpos-reset trigger 발동 시 wrap_around 강제 종료 (신규):
        // HWP5 변환본 case 에서 paragraph 442/443 wrap_around 매칭 후 후속 paragraph
        // (예: 599) vpos=0 시점에도 wrap_around active 유지되어 페이지 분할 위반 →
        // vpos-reset trigger 시 wrap_around 강제 종료 + advance_column_or_new_page.
        let _: () = if para_idx > 0 && !st.current_items.is_empty() {
            let prev_para = &paragraphs[para_idx - 1];
            // 재조판 줄의 vpos는 문단 내부 좌표다. 문단 사이의 쪽/단 경계는
            // 양쪽이 실제 저장 줄일 때만 같은 쪽 좌표계의 되감김으로 읽는다.
            let curr_first_vpos = para
                .line_segs
                .first()
                .filter(|s| !is_synthetic_line_seg(s))
                .map(|s| s.vertical_pos);
            // 누락 줄을 재구성한 본문 뒤에도 다음 원본 프레임은 남아 있다.
            // 자기 문단 위 간격에서 재시작하는 미편집 저장 본문을 연결한다.
            // 합성 줄 자체의 vpos를 쪽 경계 신호로 읽지는 않는다.
            let reconstructed_source_vpos = curr_first_vpos.and_then(|cv| {
                let spacing_before = para_style
                    .map(|style| (style.spacing_before * 7200.0 / self.dpi).round() as i32)?;
                if profile.session_edited()
                    || st.col_count != 1
                    || !(profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                    || para.stored_text_partition_is_dirty()
                    || para.cell_format_vpos_dirty
                    || !para.controls.is_empty()
                    || !para_has_visible_text(para)
                    || para.column_type != ColumnBreakType::None
                    || cv <= 0
                    || spacing_before <= 0
                    || (i64::from(cv) - i64::from(spacing_before)).abs() > 1
                    || para.line_segs.iter().any(|line| {
                        is_synthetic_line_seg(line) || line.line_height <= 0
                    })
                {
                    return None;
                }
                crate::renderer::typeset::paragraph::stored_lines::stored_vpos_before_reconstructed_text(
                    &st.current_items, paragraphs, para_idx,
                ).filter(|pv| cv < *pv)
            });
            let prev_last_vpos = prev_para
                .line_segs
                .last()
                .filter(|s| !is_synthetic_line_seg(s))
                .map(|s| s.vertical_pos)
                .or(reconstructed_source_vpos);
            if let (Some(cv), Some(pv)) = (curr_first_vpos, prev_last_vpos) {
                // 저장 쪽 경계는 그 쪽의 줄 구성에 의존한다. 현재 쪽에서
                // 재조판 뒤 빈 저장 줄의 연속성만으로 옛 경계를 복구하지 않는다.
                // 실제 흐름 끝이 저장 끝과 일치하는 경계는 공통 판정에서 보존한다.
                // 명시적 쪽/단 나눔은 entry 단계에서 처리한다.
                let stored_boundary_invalidated_by_reflow =
                    reconstructed_source_vpos.is_none()
                    && crate::renderer::typeset::paragraph::stored_lines::stored_page_boundary_invalidated_by_reflow(
                        profile, st.col_count, &st.current_items, paragraphs,
                        para_idx, st.current_height, self.dpi,
                    ) || crate::renderer::typeset::paragraph::stored_lines::stored_frame_prefix_consumed_before_page(
                        st, paragraphs, para_idx, styles,
                    );
                // 현재 문단의 vpos가 직전 문단의 마지막 vpos보다 작은 경우 — 컬럼/페이지 reset 시그널.
                // - 단일 단: cv == 0 만 인정 (Task #321 보수적 기준 유지).
                //   단일 단에서 cv != 0 의 cv < pv 는 partial-table split 의 LAYOUT 잔재로
                //   해석되어야 함 (issue #418 / hwpspec pi=78→pi=79).
                // - 다단 Normal (NEWSPAPER): cv != 0 도 인정 (Task #470). pv > 5000 임계값 유지.
                // - 다단 Distribute (BalancedNewspaper): 짧은 컬럼 (3+3 분배 등) 에서 pv 가
                //   임계값 미달일 수 있어 pv > 0 으로 완화 (Task #702, shortcut 지우기 6항목 정합).
                //   단일 단/Normal 다단은 영향 없음.
                let is_distribute = st.col_count > 1
                    && matches!(st.current_zone_column_type, ColumnType::Distribute);
                // [Task #853] Distribute 다단의 "1줄짜리 컬럼" 케이스: 직전 문단이
                // 단 1줄(예: vpos=0)이고 현재 문단도 vpos=0 이면 `cv < pv` 가 0<0 으로
                // 거짓이라 컬럼 전환을 못 잡았다(shortcut.hwp 스타일/속성 섹션). 직전 문단의
                // vpos+line_height(=콘텐츠 끝)를 기준으로 비교하면 정상 흐름(cv=pv_end+ls≥pv_end)
                // 은 영향 없고 reset(cv≪pv_end)만 잡힌다.
                let prev_vpos_end = prev_para
                    .line_segs
                    .last()
                    .map(|s| s.vertical_pos.saturating_add(s.line_height))
                    .unwrap_or(pv);
                // [Task #1086 Stage 3] HWP3-origin page tolerance 대상 문서는
                // 새 페이지 첫 문단을 vpos=0 이 아니라 200/500HU 근방으로
                // 인코딩하기도 한다(hwpspec.hwp s2:pi=89, pi=104). 단일 단에서
                // 모든 cv<pv 를 reset 으로 보면 일반 직접 작성 HWP(2022년
                // 국립국어원), partial-table 직후 정상 흐름(hwpspec pi=78→79),
                // 표 host 문단(hwpspec pi=57)을 깨므로, 비영 near-top reset 은
                // 직전 문단이 페이지 하단부에 있고 대상이 텍스트/그림-only 문단일
                // 때만 인정한다.
                // 그림만 든 빈 문단은 한컴이 조금 더 일찍 새 페이지로 넘기는 케이스
                // (hwpspec.hwp s3:pi=93)가 있어 표/텍스트보다 낮은 하단 기준을 쓴다.
                let shape_only_para = para.text.trim().is_empty()
                    && !para.controls.is_empty()
                    && para
                        .controls
                        .iter()
                        .all(|c| matches!(c, Control::Picture(_) | Control::Shape(_)));
                let has_table_control =
                    para.controls.iter().any(|c| matches!(c, Control::Table(_)));
                let near_page_top_reset = hwp3_origin_page_tolerance
                    && cv > 0
                    && ((shape_only_para && cv <= 200 && prev_vpos_end > 52_000)
                        || (!shape_only_para
                            && !has_table_control
                            && cv <= 500
                            && prev_vpos_end > 60_000));
                let para_sb_hu_for_reset = para_style
                    .map(|s| (s.spacing_before * 7200.0 / 96.0) as i32)
                    .unwrap_or(0);
                // 저장 HWP5에서 인라인 묶음 도형만 든 제목 문단은 쪽 첫 줄의
                // vpos를 0 대신 작은 양수로 남길 수 있다. 보통의 shape-only
                // 문단은 쪽-앵커/어울림 좌표일 수 있어 위의 일반 near-top
                // 분기에서 제외하지만, 인라인 도형 한 개가 직전 쪽 하단에서
                // 되감기고 다음 본문 문단도 그 새 좌표에서 이어지면 물리 쪽
                // 경계다. 이 경계를 놓치면 제목 도형만 앞 쪽의 본문 밖에
                // 그려지고 이어지는 본문은 다음 쪽으로 넘어간다.
                let native_inline_shape_reset = !hwp3_origin_page_tolerance
                    && profile.hwp5_stored_pagination_layout()
                    && !profile.session_edited()
                    && shape_only_para
                    && para.controls.len() == 1
                    && matches!(&para.controls[0], Control::Shape(shape) if shape.common().treat_as_char)
                    && cv > 0
                    && cv == para_sb_hu_for_reset
                    && stored_inline_shape_restarts_column(
                        prev_para,
                        para,
                        paragraphs.get(para_idx + 1),
                        crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi),
                    )
                    && !para_is_page_bottom_fixed_table_anchor(para)
                    && !para_hosts_page_anchored_block(para);
                // 글자 없는 표 host 문단(글자처럼 취급하지 않는 문단 기준 자리차지 표만)도
                // 새 쪽 첫 줄의 저장 vpos 를 문단 위 간격으로 적는다. 표 자체는 host 줄 뒤에
                // 놓이므로 host 줄의 원점이 곧 표가 놓인 쪽이다 — 앞 쪽 하단에서 되감긴
                // 이 원점은 쪽 경계다(#1086 의 표 host 는 HWP3 원점 허용 경로).
                let near_top_table_host = has_table_control
                    && !para_has_visible_text(para)
                    && !profile.session_edited()
                    && para.controls.iter().all(|control| match control {
                        Control::Table(table) => {
                            !table.common.treat_as_char
                                && matches!(
                                    table.common.text_wrap,
                                    crate::model::shape::TextWrap::TopAndBottom
                                )
                                && matches!(
                                    table.common.vert_rel_to,
                                    crate::model::shape::VertRelTo::Para
                                )
                        }
                        _ => false,
                    });
                // [#1921 d=-1] 네이티브 HWP5/HWPX 의 비영 near-top reset:
                // 한글은 새 쪽 첫 줄의 stored vpos 를 0 이 아니라 해당 문단의
                // spacing_before 로 기록하기도 한다 (조문별/규제영향분석서 클래스,
                // 예: 86034 pi24 vpos=500 = sb 6.7px). cv==0 전용 트리거가 이를
                // 놓쳐 한 쪽을 과적한다. cv≈sb(±150HU) + 쪽 하단(prev_vpos_end
                // > 60_000) + 텍스트 전용 문단으로 한정해 partial-table 잔재
                // (#418)·표 host(#1086 주석) 케이스와 구분한다.
                let native_near_top_reset = !hwp3_origin_page_tolerance
                        && cv > 0
                        // [#2136] 상한 2000→2500: sb=5000유닛(=2500HU) 문단의 저장
                        // 리셋(cv=2500=sb 정확 일치)이 500HU 차로 배제되어 측정 fit
                        // 과적(148753276 pi46: used 942px > body 933.6px, 한글 p5).
                        // #1750 split-precheck 상한(2500)과 정합. sb 일치 ±150 조건이
                        // 유지되어 오발동 억제.
                        && cv <= 2500
                        && para_sb_hu_for_reset > 0
                        && (cv - para_sb_hu_for_reset).abs() <= 150
                        && !shape_only_para
                        && ((!has_table_control && para_has_visible_text(para))
                            || near_top_table_host)
                        && prev_vpos_end > 60_000
                        // [#5941 축 B] `#5921` 의 완화("이번 쪽 잔여에 들어가면 저장
                        // near-top 리셋을 버린다")를 **네이티브 HWP5 저장 조판 프로파일의
                        // 이미 찬 쪽**에는 걸지 않는다. 그 프로파일에서 저장 사다리는 작성
                        // 엔진의 쪽 배분 자체이고, "이번 잔여에 들어간다" 는 사실이 그
                        // 기록을 이기지 못한다.
                        //
                        // 실측 — 완화가 필요한 문서는 전부 HWPX 컨테이너이거나, HWP5 라도
                        // **쪽이 사실상 비어 있다**:
                        //
                        // ```text
                        //   neartop_reset_sb2500.hwpx        hwpx   채움  2%   #5921 원 픽스처
                        //   issue1880_anchor_stack_sb…hwpx   hwpx   채움 96%   #6063 핀
                        //   hwp3-sample16-hwp5.hwpx          hwpx   채움 70~100%  off_canvas 래칫
                        //   issue5701 …tac_reset_tail.hwp    hwp5   채움  6%   ← 빈 쪽 갈래
                        //   1480000-201900698.hwp            hwp5   채움 74~100% ← 여기만 완화 금지
                        // ```
                        //
                        // 그 마지막 문서는 완화 때문에 리셋 3개가 지워져 202 → 200 이 됐고
                        // 한/글 2024(205)에서 더 멀어졌다(`#5941` 축 B bisect: `12074fbea`).
                        && ((profile.hwp5_stored_pagination_layout()
                            && !near_top_reset_page_is_barely_started(
                                st.current_height,
                                st.available_height(),
                            ))
                            // 실제 흐름이 저장 끝까지 왔다면 HWPX도 같은 쪽
                            // 경계를 소비한다. 잔여 fit만으로 이를 덮지 않는다.
                            || (!profile.session_edited()
                                && crate::renderer::typeset::stored_rewind_boundary_matches_current_flow(
                                    paragraphs, para_idx, &st.current_items, st.current_height, self.dpi,
                                ))
                            || native_near_top_reset_exceeds_remaining(
                                para,
                                para_sb_hu_for_reset,
                                st.current_height,
                                st.available_height(),
                                self.dpi,
                            ));
                // 쪽 첫 줄의 저장 vpos 는 그 문단의 앞 간격 전체다. 간격의 크기나 앞쪽이 찬 정도는
                // 증거가 아니다 — 되감긴 좌표가 앞 간격과 정확히 같고, 앞 줄의 저장 끝이 지금 흐름
                // 자리와 맞으면 사다리가 끊은 바로 그 자리다(#10877: 앞 간격 10000HU 인 제목이
                // 저장 끝 53190HU 뒤에서 vpos 10000 으로 되감긴다).
                let native_near_top_reset = native_near_top_reset
                    || (!hwp3_origin_page_tolerance
                        && st.col_count == 1
                        && profile.hwp5_stored_pagination_layout()
                        && !profile.session_edited()
                        && para_sb_hu_for_reset > 0
                        && (cv - para_sb_hu_for_reset).abs() <= 1
                        // 앞 줄보다 아래면 되감긴 것이 아니다. 줄 전진이 0 인 문단 뒤에서는
                        // 같은 쪽 둘째 문단도 자기 앞 간격에 놓인다.
                        && cv < pv
                        && !has_table_control
                        && para_has_visible_text(para)
                        && crate::renderer::typeset::stored_rewind_boundary_matches_current_flow(
                            paragraphs,
                            para_idx,
                            &st.current_items,
                            st.current_height,
                            self.dpi,
                        ));
                let next_heading_after_top_content_reset =
                    paragraphs.get(para_idx + 1).is_some_and(|next_para| {
                        let next_sb_hu = styles
                            .para_styles
                            .get(next_para.para_shape_id as usize)
                            .map(|ps| (ps.spacing_before * 7200.0 / 96.0) as i32)
                            .unwrap_or(0);
                        next_para.line_segs.len() >= 2
                            && next_para
                                .line_segs
                                .first()
                                .filter(|ls| !is_synthetic_line_seg(ls))
                                .is_some_and(|ls| ls.vertical_pos > 0 && ls.vertical_pos <= 2500)
                            && next_para.controls.is_empty()
                            && para_has_visible_text(next_para)
                            && next_sb_hu >= 500
                    });
                let hwp3_content_vpos_zero_reset = profile.hwp3_layout()
                    && st.col_count == 1
                    && cv == 0
                    && prev_vpos_end > body_height_hu_for_variant * 70 / 100
                    && para_sb_hu_for_reset < 250
                    && para.controls.is_empty()
                    && para_has_visible_text(para)
                    && next_heading_after_top_content_reset;
                // [#5907] 앞뒤 문단이 둘 다 stored vpos 0 을 주장하는 충돌.
                // `pv > 5000` 기준은 "직전 문단이 쪽 하단부에 있었다"를 전제하는데,
                // 한/글이 짧은 문단 하나만 올리고 쪽을 넘긴 경우 pv 는 0 이라 침묵한다.
                // 같은 단 기하 + 어울림 개체 없음 + 문단 자체 나누기 없음으로 좁힌다.
                let stored_top_collision_reset = st.col_count == 1
                    && cv == 0
                    && para.column_type == ColumnBreakType::None
                    && st.wrap_around_cs < 0
                    && !para_is_page_bottom_fixed_table_anchor(para)
                    && stored_vpos_top_collision(prev_para, para);
                // 좌표 축을 닫은 완전한 TAC 표도 원본 쪽 경계는 보존한다.
                // 부분 이어받기는 이 단에 원본 전체 줄을 소비한 증거가 아니다.
                let inline_frame_page_restart = st.col_count == 1
                    && !profile.session_edited()
                    && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                    && matches!(st.current_items.last(), Some(crate::renderer::typeset::PageItem::Table {
                        para_index, control_index: 0,
                    }) if *para_index == para_idx - 1)
                    && crate::renderer::stored_page_origin::stored_inline_frame_restarts_page(
                        prev_para,
                        para,
                        paragraphs.get(para_idx + 1),
                        styles,
                        self.dpi,
                    );
                let source_margin_restart = st.col_count == 1
                    && !profile.session_edited()
                    && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                    && st.vpos_page_base.is_some_and(|origin| {
                        crate::renderer::float_placement::stored_margin_page_restart(
                            prev_para,
                            para,
                            paragraphs.get(para_idx + 1),
                            styles,
                            origin,
                            st.current_height - st.vpos_col_anchor,
                            self.dpi,
                        )
                    });
                // 이미 검증한 그림 행이 재시작 원점을 소유한다. 앞 본문이 실제
                // 저장 끝까지 도달했을 때만 그 행과 본문을 같은 새 쪽에 발행한다.
                let stored_picture_group_reset = st.col_count == 1
                    && !profile.session_edited()
                    && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                    && cv > 0
                    && cv < pv
                    && !para.stored_text_partition_is_dirty()
                    && !prev_para.stored_text_partition_is_dirty()
                    && para.controls.is_empty()
                    && st.has_pending_picture_group_reset(hwpunit_to_px(cv, self.dpi), self.dpi)
                    && prev_para.line_segs.last().is_some_and(|line| {
                        let end = i64::from(line.vertical_pos)
                            + i64::from(line.line_height)
                            + i64::from(line.line_spacing)
                            - i64::from(st.vpos_page_base.unwrap_or(0));
                        (end as f64 * self.dpi / 7200.0 - st.current_height).abs()
                            <= self.dpi / 7200.0
                    });
                // 넘어간 그림의 문단 뒤에도 글이 몇 줄 더 들어간 쪽이다. 새 쪽을 여는 줄은 그 그림 아래끝으로
                // 되돌아가 저장되므로 0이 아니어도 쪽의 시작이다.
                let carried_picture_reset = st.col_count == 1
                    && !profile.session_edited()
                    && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                    && cv > 0
                    && cv < pv
                    && para.column_type == ColumnBreakType::None
                    && !para.stored_text_partition_is_dirty()
                    && !prev_para.stored_text_partition_is_dirty()
                    && st.has_pending_picture_reset(hwpunit_to_px(cv, self.dpi));
                let coanchored_host_reset = st.col_count == 1
                    && !profile.session_edited()
                    && profile.hwp5_stored_pagination_layout()
                    && crate::renderer::float_placement::stored_empty_host_frame::coanchored_host_restarts_page(
                        prev_para,
                        para,
                        crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi),
                    );
                // [#10447] 첫 줄이 자기 자리차지 개체 아래로 밀린 문단은 첫 줄 vpos 가
                // `문단 원점 + 개체 상자` 다. 그 원점이 0 이면 vpos 0 인 첫 줄과 같은 저장
                // 쪽 되감김이다(2006 동해명칭 보고서 문단 561: 22110 = 0 + 4 + 22106,
                // 한/글 2020 Print 는 그림과 캡션 줄을 다음 쪽 맨 위에 둔다).
                // 자리차지 표가 민 줄도 같다(새만금 심의회 안건 7쪽 문단 76: 3296 = 0 + 141 +
                // 표 3014 + 141, 앞 문단 65816. 표만 앞 쪽에 넣으면 그 줄이 본문을 넘친다).
                let own_band_page_restart = st.col_count == 1
                    && !profile.session_edited()
                    && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                    && cv > 0
                    && pv > 5000
                    && para.column_type == ColumnBreakType::None
                    && !para_hosts_page_anchored_block(para)
                    // 큰 개체가 들어가지 않아 앞 쪽이 일찍 끝나면 첫 줄 vpos 가 앞 문단보다 클 수
                    // 있다. 문단 원점 0 은 그때도 앞 문단 끝보다 위다.
                    && (crate::renderer::layout::stored_own_band_first_line_origin_hu(para)
                        == Some(0)
                        || (cv < pv
                            && crate::renderer::layout::stored_own_table_box_opens_page(para)));
                // 직전 저장 리셋 뒤의 사다리가 그 구간 내용의 높이를 담지 못했으면 그 끝의
                // vpos 0 은 이 쪽 기하의 쪽 경계가 아니다(한/글은 다시 흘린다). 증거는 두
                // 가지다: 저장 줄 없는 보이는 문단에 자리를 남기지 않은 사다리, 저장 줄을
                // 대신해 다시 만든 줄 때문에 본문 아래에서 시작하게 된 보이는 글줄.
                let stored_ladder_misses_content = st.col_count == 1
                    && cv == 0
                    && stored_segment_ladder_misses_content(
                        paragraphs,
                        para_idx,
                        crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi),
                    );
                let stale_closed_float_reset = st.col_count == 1
                    && crate::renderer::typeset::stored_reset_ownership::closed_float_reset_is_stale(
                        profile, paragraphs, para_idx, &st.current_items,
                        st.vpos_page_base.or(st.vpos_lazy_base),
                        st.current_height, self.dpi,
                    );
                // #9704: a saved body-start line whose visible bottom would
                // exactly meet the current body bottom belongs to the next page.
                // One HU of remaining space is a different, fitting case.
                let exact_bottom_reset = cv == 0
                    && st.col_count == 1
                    && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout())
                    && !profile.session_edited()
                    && !para.stored_text_partition_is_dirty()
                    && !para.cell_format_vpos_dirty
                    && !para_hosts_page_anchored_block(para)
                    && !para_is_page_bottom_fixed_table_anchor(para)
                    && para.line_segs.first().is_some_and(|line| {
                        let visible =
                            hwpunit_to_px(line.line_height.max(line.text_height), self.dpi);
                        visible > 0.0
                            && (st.current_height + visible - st.available_height()).abs()
                                < self.dpi / 14400.0
                    });
                // 쪽 기준 글앞 표와 글뒤 장식이 같은 빈 호스트를 공유한다.
                // 다음 원본 줄의 연속성과 직전 쪽 하단의 되감김이 모두 확인될 때만
                // 해당 호스트를 새 쪽에 배치한다.
                let overlay_host_page_restart = profile.hwp5_stored_pagination_layout()
                    && !profile.session_edited()
                    && st.col_count == 1
                    && cv > 0
                    && cv == para_sb_hu_for_reset
                    && prev_vpos_end > 60_000
                    && prev_vpos_end >= body_height_hu_for_variant * 95 / 100
                    && para.controls.len() > 1
                    && para.controls.iter().any(|control| matches!(control, Control::Table(table)
                        if matches!(table.common.vert_rel_to, crate::model::shape::VertRelTo::Page | crate::model::shape::VertRelTo::Paper)))
                    && para.controls.iter().all(|control| {
                        use crate::model::shape::{TextWrap, VertRelTo};
                        let common = match control {
                            Control::Table(table) => &table.common,
                            Control::Shape(shape) => shape.common(),
                            _ => return false,
                        };
                        !common.treat_as_char
                            && matches!(common.text_wrap, TextWrap::InFrontOfText | TextWrap::BehindText)
                            && (matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
                                || (matches!(control, Control::Shape(_))
                                    && common.vert_rel_to == VertRelTo::Para
                                    && common.vertical_offset == 0))
                    })
                    && crate::renderer::float_placement::stored_overlay_host_flow_line(
                        para, paragraphs.get(para_idx + 1),
                    ).is_some();
                let trigger = !stale_closed_float_reset
                    && if st.col_count > 1 {
                        if is_distribute {
                            cv < prev_vpos_end && prev_vpos_end > 0
                        } else {
                            // 종이 기준 개체의 자리를 그대로 적은 빈 줄은 글 흐름의 좌표가
                            // 아니다. 개체마다 자리가 오르내려도 단이 끝난 것이 아니다.
                            cv < pv
                                && pv > 5000
                                && !stored_line_is_paper_object_position(para)
                                && !stored_line_is_paper_object_position(prev_para)
                        }
                    } else {
                        // 큰 개체 줄의 끝만으로 다음 vpos=0을 새 쪽으로 추정하지 않는다.
                        // 뒤 글줄이 현재 쪽에 들어가는 정상 인쇄도 있으므로, 저장 줄의
                        // 시작 위치가 충분히 진행한 기존 되감김 조건을 유지한다.
                        (cv == 0
                            && pv > 5000
                            && !stored_ladder_misses_content
                            && !hwp3_content_vpos_zero_reset
                            && !para_is_page_bottom_fixed_table_anchor(para)
                            // [#6535 잔여] 쪽-앵커 블록의 vpos=0 은 절대배치 산물이지
                            // 쪽 리셋 신호가 아니다.
                            && !para_hosts_page_anchored_block(para))
                        || exact_bottom_reset
                        || near_page_top_reset
                        // The accepted column origin can survive a broken
                        // source ladder. Its dirty/provenance flag controls
                        // backward snapping, not ownership of a carried frame.
                        || (native_near_top_reset
                            && !st
                                .vpos_page_base
                                .is_some_and(|origin| cv < origin))
                        || overlay_host_page_restart
                        || native_inline_shape_reset
                        || stored_top_collision_reset
                        || source_margin_restart
                        || inline_frame_page_restart
                        || stored_picture_group_reset
                        || carried_picture_reset
                        || coanchored_host_reset
                        || own_band_page_restart
                        || self.stored_leading_float_frame(st, paragraphs, para_idx, measured_tables, styles)
                            .is_some_and(|frame| frame.restart)
                        || reconstructed_source_vpos.is_some()
                    };
                // [#2279 OMIT-fit] spacing-누락 문서군에서 fresh 재계산이 직전
                // 쪽에서 밀어낸 빈 문단만 담긴 쪽에는 저장 리셋 경계를 적용하지
                // 않는다 — 한글 fresh 는 그 빈 문단을 다음 쪽 상단에 두고
                // 본문을 이어 붙인다 (36392557 pi14+pi15: 한글 PDF p3 상단
                // 36px = pi14 자리, 단독 쪽 아님).
                let omit_pushed_empty_page = st.omit_fresh_recalc_doc
                    && st.current_items.iter().all(|item| {
                        page_item_para_index(item)
                            .and_then(|idx| paragraphs.get(idx))
                            .is_some_and(|p| p.controls.is_empty() && p.text.trim().is_empty())
                    });
                // [compat 2024] (Δ1) 이번 단에서 자리차지 표 앵커 줄을 회수
                // 했거나 앞선 경계를 이미 덮어 저장 경계가 한 발씩 어긋난
                // 상태이고, 이 문단의 **첫 줄**이 잔여 공간에 들어가면 저장
                // vpos 리셋(=2022 조판의 쪽 경계)을 존중하지 않는다 — 문단이
                // 통째로 못 들어가면 일반 분할 경로가 첫 줄부터 채운다(한글
                // 2024 의 fresh 흐름과 같은 결정). 회수도 선행 덮음도 없는
                // 문서/쪽에서는 종전 동작 그대로.
                let hangul2024_refit =
                    st.profile.hangul2024_layout() && st.hangul2024_reclaimed > 0.0 && {
                        // 빈 문단(텍스트·컨트롤 없음)은 한글이 쪽 하단
                        // 여백으로 흘려도 되는 존재라 need=0, 실문단은 첫 줄
                        // (통째로 못 들어가면 일반 분할이 첫 줄부터 채운다 —
                        // 한글 2024 fresh 와 같은 결정). 회귀를 만들던 것은
                        // 이 완화가 아니라 sticky 연쇄였음(라운드 B/C 회귀값
                        // 동일로 판별).
                        let need: f64 = if !para_has_visible_text(para) && para.controls.is_empty()
                        {
                            0.0
                        } else {
                            para.line_segs
                                .first()
                                .map(|s| {
                                    hwpunit_to_px(
                                        s.line_height.saturating_add(s.line_spacing),
                                        self.dpi,
                                    )
                                })
                                .unwrap_or(0.0)
                        };
                        st.current_height + need <= st.available_height() + st.hangul2024_reclaimed
                    };
                if std::env::var("RHWP_DIAG_COMPAT24").is_ok() && trigger {
                    eprintln!(
                        "DIAG_COMPAT24 reset-trigger pi={para_idx} refit={hangul2024_refit} \
                             cur={:.1} reclaimed={:.1}",
                        st.current_height, st.hangul2024_reclaimed,
                    );
                }
                if trigger
                    && hangul2024_refit
                    && !para_has_visible_text(para)
                    && para.controls.is_empty()
                {
                    st.mark_blank_paragraph_spill(para_idx);
                }
                // [#5919] [#2019 v3] 로 명시 단나누기를 억제한 ColumnDef-only
                // overlay 구분자의 lineseg vertpos=0 은 쪽/단 경계 신호가 아니라
                // 마커 문단의 미설정값이다. 이 경계를 저장 vpos 리셋으로 다시
                // 읽으면 억제했던 단나누기가 되살아나 표 격자와 본문을 서로
                // 다른 허위 쪽으로 갈라 놓는다(74312 12쪽).
                // [편집 세션] 저장 vpos 리셋은 저장 시점의 쪽 경계 신호라
                // 편집으로 앞 내용이 늘거나 줄면 낡은 좌표다. 다만 무조건
                // 무시하면 이 쪽 잔여가 몇십 px 뿐일 때 다음 쪽에서 시작하던
                // 표의 머리 행 조각이 잔여에 낑겨 앞 문단과 겹친다(한글
                // 오라클: 잔여가 작으면 표는 통째로 다음 쪽 유지). 그래서
                // 표 host 문단은 잔여에 표 머리(첫 두 행)가 실제로 들어갈
                // 때만 낡은 경계를 무시하고 fresh fit 에 맡긴다.
                let session_stale_reset_override =
                    self.profile.get().session_edited() && !st.current_items.is_empty() && {
                        let first_table_head_px =
                            para.controls
                                .iter()
                                .enumerate()
                                .find_map(|(ci, c)| match c {
                                    Control::Table(_) => measured_tables
                                        .iter()
                                        .find(|m| m.para_index == para_idx && m.control_index == ci)
                                        .map(|m| m.row_heights.iter().take(2).sum::<f64>()),
                                    _ => None,
                                });
                        // 표 없는 문단의 저장 리셋은 단/쪽 경계 인코딩
                        // (#2299 shortcut.hwp: 리셋 76곳 = 다단 밴드)일 수
                        // 있어 존중한다 — 무시 대상은 편집으로 성장하는 표
                        // host 문단의 낡은 경계뿐이다.
                        match first_table_head_px {
                            Some(head) => st.current_height + head <= st.available_height() + 0.5,
                            None => false,
                        }
                    };
                // An automatic HWPX reset cannot own a new page if the
                // complete inline table fits both the actual remaining frame
                // and the preceding source frame. A cumulative source axis
                // outside that frame also cannot certify its page boundary.
                // The latter occurs after another editor saves a section with
                // continuous vertical positions but retains a table's old 0.
                let stale_inline_table_reset = stale_inline_table_reset_at(
                    st,
                    paragraphs,
                    para_idx,
                    measured_tables,
                    st.current_height,
                    self.dpi,
                );
                // Plain-text near-top source resets were evaluated against the
                // accepted stored origin above. Explicit zero/shape/column
                // boundaries retain their separate ownership contracts.
                let stale_continuous_text_reset =
                    crate::renderer::typeset::paragraph::stored_lines::continued_text_reset_is_stale(
                        profile, st.col_count, &st.current_items, paragraphs, para_idx,
                        st.current_height, st.available_height(), self.dpi,
                    );
                // 쪽을 넘긴 표 때문에 저장 좌표의 중간에서 시작한 쪽에서는, 옛 쪽 끝에서 되감긴
                // 글도 자리가 남으면 이어 흐른다.
                let reset_belongs_to_shifted_page_end = reset_belongs_to_shifted_page_end(
                    st,
                    prev_para,
                    para,
                    st.current_height,
                    self.dpi,
                );
                // 자리차지 표를 단 문단의 vpos 0 이 표가 끝난 뒤 글줄의 자리면, 표는 이 쪽의
                // 남은 자리에서 시작한다.
                let reset_belongs_to_line_after_table =
                    crate::renderer::typeset::stored_reset_ownership::reset_belongs_to_line_after_table(
                        paragraphs,
                        para_idx,
                        styles,
                        profile,
                        st.col_count,
                        measured_tables
                            .iter()
                            .find(|table| table.para_index == para_idx && table.control_index == 0),
                        st.available_height() - st.current_height,
                        self.dpi,
                    );
                let trigger = trigger
                    && !reset_belongs_to_line_after_table
                    && !stale_continuous_text_reset
                    && !reset_belongs_to_shifted_page_end
                    && !boundary.reconsider_synthetic_break
                    && !reset_consumed_by_empty_prefix
                    && !st.stored_paragraph_boundary_already_open(paragraphs, para_idx)
                    && !crate::renderer::typeset::controls::overlay_blank_run::boundary_already_open(
                        st, paragraphs, para_idx,
                    )
                    && !(st.stored_boundary_crossed_by_overflow(paragraphs, para_idx, self.dpi)
                        && !(self.profile.get().session_edited()
                            && stored_page_opens_a_split_table(
                                paragraphs,
                                para_idx,
                                measured_tables,
                                st.layout.body_area.height,
                            )))
                    // 넘어간 그림의 아래끝과 맞는 줄은 앞 쪽을 다시 조판했어도 그 그림의 쪽에서 시작한다.
                    && (carried_picture_reset || !stored_boundary_invalidated_by_reflow)
                    && !crate::renderer::typeset::paragraph::stored_lines::stored_blank_prefix_fits_reduced_frame(
                        st, paragraphs, para_idx, styles,
                    )
                    && !omit_pushed_empty_page
                    && !hangul2024_refit
                    && !overlay_columndef_separator_break
                    && !session_stale_reset_override
                    && !stale_inline_table_reset;
                if trigger {
                    // [Task #724] wrap_around active 시 강제 종료 — anchor cs=0
                    // (HWP5 변환본 caption-style) 한정. 일반 wrap_around (anchor cs>0)
                    // 는 기존 동작 (Task #362 vpos-reset 무시) 유지.
                    if st.wrap_around_cs == 0 {
                        st.finish_stored_wrap_matching();
                        st.close_square_band();
                    }
                    if st.wrap_around_cs < 0 {
                        // [#5918] 저장 리셋(cv==0/near-top)이 가리키는 쪽 경계를
                        // block-table continuation 꼬리 조각이 이미 열어 놨으면
                        // 이중으로 쪽을 넘기지 않는다. RowBreak 표의 마지막 조각은
                        // 저장 경계와 무관하게 "앞 조각이 못 들어간" 시점에 새 쪽
                        // 상단에 배출되는데, 그 새 쪽이 곧 저장 사다리의 리셋 지점과
                        // 같은 물리 경계인 경우가 있다(sample1-repro pi=578 꼬리 조각
                        // 쪽 == pi=608 vpos=0 리셋 쪽). 이때 리셋이 한 번 더
                        // advance하면 조각만 남은 근빈 쪽이 생기고 뒤따르는 표가
                        // 남은 공간으로 흐르지 못한다. 현재 쪽이 continuation
                        // 조각(들)과 빈 필러 문단만 담고 있을 때만 건너뛴다 — 실
                        // 내용이 함께 놓인 쪽의 저장 경계는 그대로 존중한다.
                        if !page_holds_only_fresh_table_continuation(&st, paragraphs) {
                            // [#6146] 저장 리셋은 이 문단의 **줄**이 다음 쪽이라는
                            // 신호지 자리차지 밴드까지 옮기라는 신호가 아니다.
                            // 한글은 밴드를 떠나는 쪽의 흐름 말미에 남기고 본문 아래
                            // 여백으로 흘린다.
                            st.spill_page_tail_floats(
                                para_idx,
                                para,
                                Some(prev_para),
                                paragraphs.get(para_idx + 1),
                            );
                            st.advance_column_or_new_page_with_storage(storage)?;
                            st.set_flow_shifted_from_stored_pages(false);
                        }
                    }
                }
            }
        };
        Ok(())
    }
}

/// `para_idx`에서 시작하는 저장 쪽에 여러 쪽으로 나뉘는 자리 차지 표가 있는가.
///
/// 나뉜 표의 첫 조각은 저장된 쪽 위 자리에 놓인다. 앞 내용이 밀려 들어온 쪽에 그 저장 쪽을 이으면 표가 앞
/// 내용과 겹치므로 저장 경계에서 쪽을 넘긴다.
fn stored_page_opens_a_split_table(
    paragraphs: &[Paragraph],
    para_idx: usize,
    measured_tables: &[MeasuredTable],
    body_height: f64,
) -> bool {
    let first = |para: &Paragraph| para.line_segs.first().map(|line| line.vertical_pos);
    let mut previous = None;
    for (index, para) in paragraphs.iter().enumerate().skip(para_idx) {
        let top = first(para);
        if index > para_idx && previous.zip(top).is_some_and(|(before, top)| top < before) {
            return false;
        }
        previous = top.or(previous);
        let splits = para.controls.iter().enumerate().any(|(control, item)| {
            matches!(item, Control::Table(table) if !table.common.treat_as_char)
                && measured_tables.iter().any(|measured| {
                    measured.para_index == index
                        && measured.control_index == control
                        && measured.total_height > body_height
                })
        });
        if splits {
            return true;
        }
    }
    false
}

/// A stored reset for a complete inline table is stale when the same table
/// fits the current physical frame and its earlier source frame. Use the same
/// predicate before absorbing its preceding blank and at the reset itself.
pub(super) fn stale_inline_table_reset_at(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    measured_tables: &[MeasuredTable],
    current_height: f64,
    dpi: f64,
) -> bool {
    let Some(para) = paragraphs.get(para_idx) else {
        return false;
    };
    let Some(prev_para) = para_idx.checked_sub(1).and_then(|i| paragraphs.get(i)) else {
        return false;
    };
    let Some(prev_line) = prev_para.line_segs.last() else {
        return false;
    };
    let prev_vpos_end = prev_line.vertical_pos.saturating_add(prev_line.line_height);
    let Some(cv) = para
        .line_segs
        .first()
        .filter(|s| !is_synthetic_line_seg(s))
        .map(|s| s.vertical_pos)
    else {
        return false;
    };
    st.profile.hwpx_stored_layout()
        && st.col_count == 1
        && cv == 0
        && para.column_type == ColumnBreakType::None
        && !st.current_items.is_empty()
        && para.text.trim().is_empty()
        && matches!(para.controls.as_slice(), [Control::Table(table)] if table.common.treat_as_char && table.caption.is_none())
        && para.line_segs.len() == 1
        && measured_tables
            .iter()
            .find(|table| table.para_index == para_idx && table.control_index == 0)
            .is_some_and(|table| {
                let source_line = &para.line_segs[0];
                let spacing = hwpunit_to_px(source_line.line_spacing.max(0), dpi);
                let required =
                    hwpunit_to_px(source_line.line_height, dpi).max(table.total_height) + spacing;
                let previous_spacing = prev_para
                    .line_segs
                    .last()
                    .map_or(0, |line| line.line_spacing.max(0));
                let source_end = hwpunit_to_px(prev_vpos_end.saturating_add(previous_spacing), dpi);
                let previous_advance = prev_para.line_segs.last().map_or(0.0, |line| {
                    hwpunit_to_px(line.line_height.saturating_add(previous_spacing), dpi)
                });
                // A physical page may have started within an older
                // stored frame after an edited table was reflowed.
                let rebased_source_frame = st
                    .current_items
                    .first()
                    .and_then(|item| page_item_vpos_base(item, paragraphs))
                    .filter(|origin| *origin > 0)
                    .is_some_and(|origin| {
                        let relative_end = source_end - hwpunit_to_px(origin, dpi);
                        (relative_end - current_height).abs() <= previous_advance
                    });
                required.is_finite()
                    && required > 0.0
                    && source_end >= 0.0
                    && current_height + required <= st.available_height()
                    && (source_end + required <= st.available_height()
                        || source_end > st.base_available_height() + previous_advance
                        || rebased_source_frame)
            })
}

/// 문단 사이의 저장 되감김이 저장할 때의 쪽 끝 기록이고, 지금 흐름은 그 쪽 끝에 닿지 않았는가.
/// 문단 안의 되감김과 같은 판정이다(한/글 2020: 국제공동연구 가이드라인 25쪽 — 앞 표의 마지막
/// 행이 넘어와 저장 때보다 흐름이 위에 있고, vpos 0 인 4줄 문단을 모두 둔다. 그래서 밀린 26쪽도
/// 저장 때의 쪽 끝을 지나 각주 앞까지 채운다). `flow_end` 는 `previous` 까지 놓은 흐름의 끝이다.
pub(super) fn reset_belongs_to_shifted_page_end(
    st: &TypesetState,
    previous: &Paragraph,
    para: &Paragraph,
    flow_end: f64,
    dpi: f64,
) -> bool {
    let (Some(last), Some(first)) = (previous.line_segs.last(), para.line_segs.first()) else {
        return false;
    };
    let next = hwpunit_to_px(first.line_height, dpi);
    st.flow_shifted_from_stored_pages.get()
        && st.col_count == 1
        && !st.profile.session_edited()
        && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        && first.vertical_pos == 0
        && !is_synthetic_line_seg(first)
        && !is_synthetic_line_seg(last)
        && para.column_type == ColumnBreakType::None
        && para
            .controls
            .iter()
            .all(|control| matches!(control, Control::Footnote(_) | Control::Endnote(_)))
        && crate::renderer::typeset::stored_table_frame::stored_end_closed_unshifted_page(
            st.vpos_page_base.or(st.vpos_lazy_base).unwrap_or(0),
            last.vertical_pos
                .saturating_add(last.line_height)
                .saturating_add(last.line_spacing),
            next,
            // 이 쪽의 각주가 차지한 자리는 저장할 때의 쪽에도 없었다.
            st.available_height(),
            dpi,
        )
        && flow_end + next <= st.available_height()
}

/// 인라인 도형은 자기 저장 줄 상자를 소유한다. 이전 쪽의 남은 물리 높이에
/// 그 상자가 들어가지 않고 뒤 줄이 새 축에서 이어질 때 저장 재시작을 보존한다.
fn stored_inline_shape_restarts_column(
    previous: &Paragraph,
    current: &Paragraph,
    next: Option<&Paragraph>,
    body_height_hu: i32,
) -> bool {
    let Some(next) = next else {
        return false;
    };
    let (Some(last), [line], Some(after)) = (
        previous.line_segs.last(),
        current.line_segs.as_slice(),
        next.line_segs.first(),
    ) else {
        return false;
    };
    if [previous, current, next]
        .iter()
        .any(|para| para.stored_text_partition_is_dirty() || para.cell_format_vpos_dirty)
        || [last, line, after]
            .iter()
            .any(|seg| is_synthetic_line_seg(seg) || seg.line_height <= 0 || seg.line_spacing < 0)
        || body_height_hu <= 0
    {
        return false;
    }
    let previous_end =
        i64::from(last.vertical_pos) + i64::from(last.line_height) + i64::from(last.line_spacing);
    let current_end =
        i64::from(line.vertical_pos) + i64::from(line.line_height) + i64::from(line.line_spacing);
    line.vertical_pos < last.vertical_pos
        && i64::from(after.vertical_pos) >= current_end
        && i64::from(after.vertical_pos) < previous_end
        && previous_end + i64::from(line.line_height) + i64::from(line.line_spacing)
            > i64::from(body_height_hu)
}

/// `para_idx` 앞의 같은 저장 쪽 구간(직전 vpos 되감김 뒤)의 사다리가 내용의 높이를
/// 담지 못했는지 본다.
///
/// - 저장 줄이 없는 보이는 문단이 있는데, 그 앞뒤 저장 줄 사이에 자리가 남지 않았다
///   (사다리가 그 문단의 높이를 세지 않았다). 자리를 남긴 사다리는 그 문단을 이미 센
///   한/글 저장본이다.
/// - 구간에 다시 만든 줄(구현 속성 표지, 저장 줄을 대신해 재조판한 줄)이 있고, 그 결과
///   보이는 글줄이 본문 높이(`body_hu`) 바깥에서 시작한다. 저장 줄만으로 이어진 사다리가
///   쪽을 넘어 누적되는 것(HWP3 변환본 등)은 한/글도 그 vpos 0 을 쪽 경계로 쓴다.
fn stored_segment_ladder_misses_content(
    paragraphs: &[Paragraph],
    para_idx: usize,
    body_hu: i32,
) -> bool {
    // 저장 줄 없는 보이는 문단 묶음 바로 뒤에 오는 줄의 vpos.
    let mut later_vpos: Option<i32> = None;
    let mut unstored_visible_before_later = false;
    let mut rebuilt_line = false;
    let mut text_line_below_body = false;
    for para in paragraphs[..para_idx].iter().rev() {
        if para.line_segs.is_empty() {
            unstored_visible_before_later |= para_has_visible_text(para);
            continue;
        }
        let visible = para_has_visible_text(para);
        for line in para.line_segs.iter().rev() {
            if let Some(later) = later_vpos {
                if line.vertical_pos > later {
                    return rebuilt_line && text_line_below_body;
                }
                let advance_end = line
                    .vertical_pos
                    .saturating_add(line.line_height)
                    .saturating_add(line.line_spacing);
                if unstored_visible_before_later && later <= advance_end {
                    return true;
                }
            }
            unstored_visible_before_later = false;
            rebuilt_line |= is_synthetic_line_seg(line);
            text_line_below_body |= visible && line.vertical_pos > body_hu;
            later_vpos = Some(line.vertical_pos);
        }
    }
    rebuilt_line && text_line_below_body
}

/// 빈 문단의 저장 줄이 본문을 밀지 않는 종이 기준 개체의 가로·세로 자리와 같은지 본다.
fn stored_line_is_paper_object_position(para: &Paragraph) -> bool {
    use crate::model::shape::{HorzRelTo, TextWrap, VertRelTo};
    use crate::renderer::float_placement::signed_hwpunit;
    let [line] = para.line_segs.as_slice() else {
        return false;
    };
    line.vertical_pos > 0
        && !para_has_visible_text(para)
        && para.controls.iter().any(|control| {
            let common = match control {
                Control::Shape(shape) => shape.common(),
                Control::Picture(picture) => &picture.common,
                Control::Table(table) => &table.common,
                _ => return false,
            };
            !common.treat_as_char
                && common.vert_rel_to == VertRelTo::Paper
                && common.horz_rel_to == HorzRelTo::Paper
                && matches!(
                    common.text_wrap,
                    TextWrap::InFrontOfText | TextWrap::BehindText | TextWrap::Through
                )
                && signed_hwpunit(common.vertical_offset) == line.vertical_pos
                && signed_hwpunit(common.horizontal_offset) == line.column_start
        })
}
