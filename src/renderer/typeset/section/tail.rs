//! 구역 문단 처리의 absorb_section_tail 단계. 조건·예약·발행 순서를 유지한다.
use crate::renderer::typeset::paragraph::stored_lines::{
    page_opens_with_previous_frame_lines, stored_tail_boundary_invalidated_at_current_flow,
};
use crate::renderer::typeset::{
    hwpunit_to_px, is_para_topbottom_float, is_synthetic_line_seg, para_has_visible_text,
    paragraph_saved_visible_bounds, paragraph_saved_vpos_reset_starts_new_page_after,
    stored_vpos_rewinds, ColumnBreakType, Control, PageItem, Paragraph, ResolvedStyleSet,
    TypesetEngine, TypesetState,
};

/// 끝까지 소비한 이어받기 표 뒤, 다음 표가 한 쪽 전체의 저장 첫 프레임을
/// 소유할 때 원래 앞쪽 하단의 빈 줄을 새 표 앞의 실제 줄로 이월하지 않는다.
fn empty_tail_before_owned_table_frame(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> bool {
    if st.col_count != 1
        || st.profile.session_edited()
        || !st.profile.hwp5_stored_pagination_layout()
    {
        return false;
    }
    let empty_line = |para: &Paragraph| {
        para.text.is_empty()
            && para.controls.is_empty()
            && para.column_type == ColumnBreakType::None
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && matches!(para.line_segs.as_slice(), [line] if !is_synthetic_line_seg(line) && line.line_height > 0)
    };
    if !empty_line(&paragraphs[para_idx]) {
        return false;
    }
    let first = paragraphs[..para_idx]
        .iter()
        .rposition(|para| !empty_line(para))
        .map_or(0, |previous| previous + 1);
    let Some(previous) = first.checked_sub(1) else {
        return false;
    };
    let terminal = st
        .current_items
        .iter()
        .rev()
        .find(|item| item.para_index() < first);
    let Some(PageItem::PartialTable {
        para_index,
        control_index,
        end_row,
        end_cut,
        is_continuation: true,
        row_cursor_is_nested: false,
        remaining_child_row: None,
        ..
    }) = terminal
    else {
        return false;
    };
    let Some(Control::Table(previous_table)) = paragraphs[previous].controls.get(*control_index)
    else {
        return false;
    };
    if *para_index != previous
        || *end_row != usize::from(previous_table.row_count)
        || !end_cut.is_empty()
    {
        return false;
    }
    let Some(next_index) =
        (para_idx + 1..paragraphs.len()).find(|&index| !empty_line(&paragraphs[index]))
    else {
        return false;
    };
    let next = &paragraphs[next_index];
    let [Control::Table(next_table)] = next.controls.as_slice() else {
        return false;
    };
    let Some(successor) = paragraphs.get(next_index + 1) else {
        return false;
    };
    if crate::renderer::float_placement::stored_table_terminal_suffix_start(
        next, successor, next_table,
    )
    .is_none()
    {
        return false;
    }
    let [anchor] = next.line_segs.as_slice() else {
        return false;
    };
    let body = st.available_height();
    let Ok(height) = i32::try_from(next_table.common.height) else {
        return false;
    };
    let frame = hwpunit_to_px(height, dpi)
        + hwpunit_to_px(
            i32::from(next_table.common.margin.top) + i32::from(next_table.common.margin.bottom),
            dpi,
        );
    let first_line = &paragraphs[first].line_segs[0];
    let last_line = &paragraphs[next_index - 1].line_segs[0];
    // 2024 과업지시서 철근·철골 체크리스트: 앞 표가 닫힌 뒤 저장 빈 줄들이
    // 본문 하단에 있고 뒤 표의 첫 행 프레임은 그 빈 줄 하나도 들일 수 없다.
    hwpunit_to_px(first_line.vertical_pos, dpi) > body * 0.9
        && paragraphs[first..next_index]
            .windows(2)
            .all(|pair| pair[0].line_segs[0].vertical_pos <= pair[1].line_segs[0].vertical_pos)
        && anchor.vertical_pos >= last_line.vertical_pos
        && frame <= body
        && frame + hwpunit_to_px(first_line.line_height, dpi) > body
}
/// `from` 뒤의 빈 문단 무리 안에서 쪽 원점이 시작되고, 그 무리가 사용자가 넣은 쪽 나눔 앞에서
/// 끝나는가. 이런 빈 문단은 다음 본문에 흡수될 쪽 꼬리가 아니라 빈 쪽을 이룬다.
///
/// `hides_blank_lines`는 구역의 빈 줄 감추기다. 한글은 그때 쪽 첫머리의 빈 줄을 두 개까지 감추므로, 그보다
/// 많아야 빈 쪽이 남는다.
fn opened_blank_page_follows(
    paragraphs: &[Paragraph],
    from: usize,
    edited: bool,
    hides_blank_lines: bool,
) -> bool {
    const HIDDEN_AT_PAGE_TOP: usize = 2;
    let blank_run = || {
        paragraphs[from..]
            .iter()
            .enumerate()
            .take_while(|(_, para)| para.starts_blank_run_line())
    };
    blank_run()
        .find(|(_, para)| {
            para.line_segs
                .first()
                .is_some_and(|line| line.vertical_pos == 0)
        })
        .is_some_and(|(offset, para)| {
            (edited || para.stored_flow_shifted)
                && !(hides_blank_lines && blank_run().skip(offset).count() <= HIDDEN_AT_PAGE_TOP)
                && crate::model::paragraph::blank_run_ends_at_page_break(paragraphs, from + offset)
        })
}

impl TypesetEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn absorb_section_tail(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        has_table: bool,
        last_content_para_idx: Option<usize>,
        para_style_break: bool,
        force_page_break: bool,
    ) -> bool {
        match self.absorb_section_tail_with_storage(
            st,
            para_idx,
            para,
            paragraphs,
            styles,
            has_table,
            last_content_para_idx,
            para_style_break,
            force_page_break,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn absorb_section_tail_with_storage<S: crate::storage::Storage>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &ResolvedStyleSet,
        has_table: bool,
        last_content_para_idx: Option<usize>,
        para_style_break: bool,
        force_page_break: bool,
        storage: &S,
    ) -> Result<bool, S::Error> {
        if empty_tail_before_owned_table_frame(st, paragraphs, para_idx, self.dpi) {
            st.hide_empty_paragraph_with_storage(para_idx, storage)?;
            st.append_item_with_storage(
                PageItem::FullParagraph {
                    para_index: para_idx,
                },
                storage,
            )?;
            return Ok(true);
        }
        // 조기 흡수 전에 실제 paint와 같은 각주 경계를 조회한다.
        // 원본 프레임의 소속과 현재 fit을 분리하며 뒤 flow도 같은 예약을 소비한다.
        st.prepare_saved_empty_run(para_idx, paragraphs, styles, self.dpi, |st| {
            crate::renderer::typeset::notes::footnotes::measure::BodyFootnoteMeasure {
                engine: self,
                styles,
            }
            .stored_current_area_height(st, paragraphs)
        });
        if st.saved_empty_run_contains(para_idx) {
            // 실제 줄 상자를 fit/이월한다. 저장 reset 앞이라는 이유로
            // 줄의 물리 점유를 감추지 않는다.
            return Ok(false);
        }
        // 이어받기 컷이 이미 다음 쪽을 열었다면 빈 줄도 그 쪽의 점유다.
        // 뒤의 같은 저장 리셋을 앞 쪽 꼬리로 해석해 줄 상자를 숨기지 않는다.
        if para.text.is_empty()
            && para.controls.is_empty()
            && para_idx + 1 < paragraphs.len()
            && st.stored_paragraph_boundary_already_open(paragraphs, para_idx + 1)
        {
            return Ok(false);
        }
        // 편집으로 밀려난 빈 문단이 스스로 한 쪽을 채우면 그 앞의 빈 줄도 이 쪽의 점유다.
        if para.text.is_empty()
            && para.controls.is_empty()
            && opened_blank_page_follows(
                paragraphs,
                para_idx + 1,
                st.profile.session_edited(),
                st.hide_empty_line,
            )
        {
            return Ok(false);
        }
        // [Task #359] 단독 항목 페이지 차단:
        // 다음 pi 가 vpos-reset 가드를 발동할 예정이고 현재 pi 가 잔여 공간 부족으로
        // 새 페이지를 시작하면 단독 항목 페이지가 발생.
        //   - 현재 pi 가 빈 문단이면: skip (한컴은 표시하지 않음)
        //   - 현재 pi 가 일반 텍스트이면: fit 안전마진 (10px) 1회 비활성화
        //     (kps-ai pi=317 case: 0.x px 차이로 fit 실패하여 단독 페이지 35 발생)
        // 가드 제외 조건:
        //   - 다음 pi 가 force_page_break (column_type==Page/Section) 인 경우 발동 안 함
        //     (정상 쪽나누기 신호 — 단독 페이지 발생 안 함, hwp-multi-001 회귀 차단)
        let next_will_vpos_reset = if (!st.current_items.is_empty() || !st.pages.is_empty())
            && para_idx + 1 < paragraphs.len()
        {
            let next_para = &paragraphs[para_idx + 1];
            let next_force_break = next_para.column_type == ColumnBreakType::Page
                || next_para.column_type == ColumnBreakType::Section;
            if next_force_break {
                false
            } else {
                // [Task #470] 다단 섹션에서는 nv == 0 → nv < cl 로 완화 (컬럼 헤더 오프셋).
                // 단일 단에서는 partial-table split 회귀 (issue #418) 회피 위해 nv == 0 유지.
                paragraph_saved_vpos_reset_starts_new_page_after(
                    para,
                    next_para,
                    st.col_count,
                    st.profile.hwp3_layout(),
                ) && !stored_tail_boundary_invalidated_at_current_flow(
                    st,
                    paragraphs,
                    para_idx + 1,
                    styles,
                )
            }
        } else {
            false
        };

        // [Task #1725 v2] 현재 일반텍스트 tail 과 새 페이지(vpos-reset) 사이에 빈 문단이 1개
        // 끼어 immediate-next reset 을 놓치는 각주-tail 케이스(국제고속선기준 pi=537/2378).
        // 이 경우도 tail 로 보고 fit 완화 플래그(각주 버퍼/안전마진)만 켠다. 빈 문단 skip
        // 로직(아래 next_will_vpos_reset 분기)에는 영향 없음.
        let tail_before_break_through_empty = !next_will_vpos_reset
            && !st.current_items.is_empty()
            && para_has_visible_text(para)
            && para.controls.is_empty()
            && para_idx + 2 < paragraphs.len()
            && {
                let mid = &paragraphs[para_idx + 1];
                let after = &paragraphs[para_idx + 2];
                mid.text.trim().is_empty()
                    && mid.controls.is_empty()
                    && after.column_type != ColumnBreakType::Page
                    && after.column_type != ColumnBreakType::Section
                    && paragraph_saved_vpos_reset_starts_new_page_after(
                        mid,
                        after,
                        st.col_count,
                        st.profile.hwp3_layout(),
                    )
                    && !stored_tail_boundary_invalidated_at_current_flow(
                        st,
                        paragraphs,
                        para_idx + 2,
                        styles,
                    )
            };
        if tail_before_break_through_empty {
            st.allow_tail_safety_margin_once();
            st.reserve_saved_tail_bounds(paragraph_saved_visible_bounds(para, 0, self.dpi));
        }

        // [Task #1733] 페이지 하단 빈 줄이 다음 vpos-reset 흐름 앞에 1개 이상 끼는 경우.
        // 기존 가드는 "현재 빈 문단 바로 다음이 reset" 인 경우만 흡수한다. 국제고속선기준은
        // 빈 줄 2개 뒤 본문이 새 쪽 상단으로 reset 되는 형태가 있어 단독 꼬리 쪽이 남는다.
        // 빈 줄 뒤 첫 본문이 소유한 경계만 확인한다. 현재 빈 문단이
        // 이미 페이지 하단 vpos 를 가지고 있고, 뒤쪽 저장 flow 가 reset 을 명확히 보일 때만
        // 0-높이로 흡수한다.
        let empty_tail_bridge_to_reset = !next_will_vpos_reset
            && !st.current_items.is_empty()
            && !st
                .current_items
                .iter()
                .any(|item| matches!(item, PageItem::PartialTable { .. }))
            && para.text.is_empty()
            && para.controls.is_empty()
            && para.line_segs.first().is_some_and(|seg| {
                let body_h_hu =
                    crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi);
                seg.vertical_pos > body_h_hu * 70 / 100
            })
            && {
                let mut idx = para_idx + 1;
                let mut prev = para;
                let mut found = false;
                let mut empty_advance_hu: i32 = para
                    .line_segs
                    .iter()
                    .map(|line| line.line_height.saturating_add(line.line_spacing))
                    .sum();
                let spacing_before = |p: &Paragraph| {
                    styles
                        .para_styles
                        .get(p.para_shape_id as usize)
                        .map_or(0.0, |style| style.spacing_before)
                };
                let mut run_spacing_before_px = spacing_before(para);
                let run_absorbed_before = para_idx > 0
                    && paragraphs[para_idx - 1].text.is_empty()
                    && paragraphs[para_idx - 1].controls.is_empty()
                    && st.hidden_empty_paras.contains(&(para_idx - 1));
                while let Some(next_para) = paragraphs.get(idx) {
                    if next_para.text.is_empty() && next_para.controls.is_empty() {
                        run_spacing_before_px += spacing_before(next_para);
                        empty_advance_hu = empty_advance_hu.saturating_add(
                            next_para
                                .line_segs
                                .iter()
                                .map(|line| line.line_height.saturating_add(line.line_spacing))
                                .sum(),
                        );
                        prev = next_para;
                        idx += 1;
                        continue;
                    }

                    let reset_after_empty_run = paragraph_saved_vpos_reset_starts_new_page_after(
                        prev,
                        next_para,
                        st.col_count,
                        st.profile.hwp3_layout(),
                    );
                    // 글이 있는 문단은 앞 빈 줄의 뒤쪽 경계다. 그 문단 다음의
                    // reset을 앞당겨 적용하면 실제 본문 앞 빈 줄의 점유가 사라진다.
                    found = reset_after_empty_run
                        && !(st.col_count == 1
                            && crate::renderer::pagination::reconsider_synthetic_text_page_break(
                                next_para,
                                &st.current_items,
                                &st.hidden_empty_paras,
                                st.hide_empty_line,
                                st.hidden_line_reflow_active,
                                st.available_height()
                                    - st.current_height
                                    - hwpunit_to_px(empty_advance_hu, self.dpi),
                                self.dpi,
                            ))
                        && !stored_tail_boundary_invalidated_at_current_flow(
                            st, paragraphs, idx, styles,
                        )
                        // [#10224] 흡수는 빈 꼬리 줄만 남는 쪽을 막는 것이다. 빈 줄 묶음이
                        // 남은 본문에 들어가면 그 줄은 원본에서도 이 쪽을 점유하므로 숨기지
                        // 않는다. 숨기면 비운 자리에 reset 뒤 개체가 들어가 앞 쪽에 남는다
                        // (산업안전보건교육 요령 8쪽: 빈 줄 끝 868.8px, 「참고2」 표 47.7px,
                        // 본문 914.7px → 한/글은 표를 다음 쪽에 둔다).
                        // 마지막 줄은 뒤 줄간격이 아니라 줄 높이 끝까지 들어가야 한다
                        // (음수 줄간격 빈 줄: 인구동향 10쪽 끝 939.6 + 줄 높이 13.3 > 948.7).
                        // 흡수는 묶음 단위다. 앞 빈 줄을 이 규칙으로 이미 숨겼으면 뒤
                        // 빈 줄도 남은 묶음만으로 다시 재지 않는다.
                        && (run_absorbed_before
                            || st.current_height
                                + run_spacing_before_px
                                + hwpunit_to_px(
                                    empty_advance_hu.saturating_sub(
                                        prev.line_segs.last().map_or(0, |line| line.line_spacing),
                                    ),
                                    self.dpi,
                                )
                                > st.available_height());
                    break;
                }
                found
            };
        // 다음 문단의 저장 쪽 경계를 글 앞·뒤 표의 조각이 이미 열었으면, 이 빈 줄은 이어진
        // 쪽에 일괄 배치하지 않고 줄 자체의 저장 위치에 따라 표 조각에 거둔다.
        if let Some(anchor_pi) = st.behind_float_table_para.filter(|_| {
            para.text.trim().is_empty()
                && para.controls.is_empty()
                && crate::renderer::typeset::controls::overlay_blank_run::boundary_already_open(
                    st,
                    paragraphs,
                    para_idx + 1,
                )
        }) {
            st.defer_behind_wrap_absorption(anchor_pi, para_idx, paragraphs, self.dpi, storage)?;
            return Ok(true);
        }

        if empty_tail_bridge_to_reset {
            st.hide_empty_paragraph_with_storage(para_idx, storage)?;
            st.append_item_with_storage(
                PageItem::FullParagraph {
                    para_index: para_idx,
                },
                storage,
            )?;
            return Ok(true);
        }

        // [#7288] **앞 프레임에 속한 빈 문단이 새 프레임의 첫 줄을 밀지 않는다.**
        //
        // 저장 사다리가 다음 문단에서 되감기면 그 자리가 새 프레임의 시작이고, 이
        // 빈 문단의 저장 vpos 는 **막 떠난 프레임**의 좌표다. 그런데도 여기서 줄
        // 상자를 주면 새 프레임의 모든 줄이 한 줄씩 밀린다.
        //
        // 증거는 문서가 준다 — `#6900` 과 같은 판별로, **다음 문단의 저장 vpos 가
        // 지금 조판 위치와 정확히 일치**할 때만 거둔다. 그 일치는 사다리가 이 자리를
        // 이미 다음 문단에게 줬다는 뜻이다. 좌표계가 다른 경로(다단·zone 오프셋)는
        // 값이 어긋나 스스로 비켜 간다.
        //
        // 실측 — `samples/task1725/text_footnote_tail_overpagination.hwp` 63쪽,
        // 7x7 «나누지 않음» 표가 통째로 이 쪽에 온 뒤(본문 top 75.6px):
        //
        // ```text
        //   pi=1372 빈 문단  저장 vpos 73300 -> 977.3px  (앞 프레임 바닥)
        //   pi=1373 빈 문단  저장 vpos 19720 -> 262.9px  = 지금 조판 위치
        //   pi=1374 "주) ..."  저장 vpos 21640 -> 288.5px = 한컴 PDF 363.9 - 75.6
        // ```
        //
        // 종전에는 pi=1372 가 25.6px 를 먹어 그 쪽의 마지막 줄이 본문을 12.2px
        // 넘었다. 거둔 뒤 pi=1374 가 사다리·한컴 PDF 와 같은 자리에 선다.
        let stale_frame_empty_absorbed = !st.current_items.is_empty()
            && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            && para.text.is_empty()
            && para.controls.is_empty()
            && !stored_tail_boundary_invalidated_at_current_flow(
                st,
                paragraphs,
                para_idx + 1,
                styles,
            )
            && paragraphs.get(para_idx + 1).is_some_and(|next_para| {
                stored_vpos_rewinds(
                    para.line_segs
                        .iter()
                        .find(|seg| !is_synthetic_line_seg(seg))
                        .map(|seg| seg.vertical_pos),
                    next_para,
                ) && next_para
                    .line_segs
                    .iter()
                    .find(|seg| !is_synthetic_line_seg(seg))
                    .is_some_and(|next_first| {
                        (hwpunit_to_px(next_first.vertical_pos, self.dpi) - st.current_height).abs()
                            <= 0.5
                    })
            });
        if stale_frame_empty_absorbed {
            st.hide_empty_paragraph_with_storage(para_idx, storage)?;
            st.append_item_with_storage(
                PageItem::FullParagraph {
                    para_index: para_idx,
                },
                storage,
            )?;
            return Ok(true);
        }

        if next_will_vpos_reset {
            // [Task #362] 빈 paragraph 가 표/도형/그림 컨트롤을 포함하면 skip 안 함
            // (kps-ai pi=778 case: 빈 텍스트 + 3x3 wrap=Square 표를 가진 paragraph 가
            //  잘못 skip 되어 표 누락).
            let is_empty_no_ctrl = para.text.is_empty() && para.controls.is_empty();
            if is_empty_no_ctrl {
                // 페이지 하단 vpos 를 가진 빈 문단이 다음 vpos=0 본문을 잇는 경우.
                // fit 가능으로 emit 하더라도 뒤쪽 overflow 방어에서 빈 문단 단독 페이지로
                // 이동할 수 있으므로, fit 판정 전에 0-높이로 흡수한다.
                // 쪽 하단이라는 근거는 문서가 적어 둔 줄 위치다. 저장 줄이 없어 합성한
                // 줄의 위치는 그 근거가 아니므로 실제 줄 상자로 fit 을 판정한다.
                let page_bottom_empty_reset_bridge = para.line_segs.first().is_some_and(|seg| {
                    let body_h_hu =
                        crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi);
                    !is_synthetic_line_seg(seg) && seg.vertical_pos > body_h_hu * 70 / 100
                }) && !crate::renderer::typeset::controls::empty_float::page_opens_with_stored_whole_table(
                    // 저장 때 통째 놓인 표가 이 쪽으로 넘어왔으면 빈 줄의 저장 위치는
                    // 앞 쪽 좌표다. 이 쪽 하단이 아니므로 실제 줄 상자로 판정한다.
                    &st.current_items,
                    paragraphs,
                ) && !paragraphs.get(para_idx + 1).is_some_and(|next| {
                    // 다음 되감김이 옛 쪽 끝 기록이면 이 빈 줄 뒤로 글이 이어진다. 쪽 끝 줄이
                    // 아니므로 줄 높이를 그대로 차지한다.
                    let own_height: i32 = para
                        .line_segs
                        .iter()
                        .map(|line| line.line_height.saturating_add(line.line_spacing))
                        .sum();
                    super::stored_reset::reset_belongs_to_shifted_page_end(
                        st,
                        para,
                        next,
                        st.current_height + hwpunit_to_px(own_height, self.dpi),
                        self.dpi,
                    )
                });
                if page_bottom_empty_reset_bridge {
                    st.hide_empty_paragraph_with_storage(para_idx, storage)?;
                    if !st.current_items.is_empty() {
                        st.append_item_with_storage(
                            PageItem::FullParagraph {
                                para_index: para_idx,
                            },
                            storage,
                        )?;
                    }
                    return Ok(true);
                }

                // [#1648] 빈 문단이 현재 페이지에 들어가면 정상 배치한다(한글 동작 —
                //   페이지 하단에 빈 줄 1개). 들어가지 않을 때만 skip 하여 단독 빈 페이지를
                //   차단한다. 종전엔 fit 무검사로 fit 하는 빈 문단까지 드롭하여, 페이지를
                //   채운 TAC 표 직후의 빈 문단이 누락되고 페이지↔PI 가 한글과 어긋났다
                //   (#1643 rhwp_pNone).
                //
                // 1) height fit: 합산 current_height 기준 (종전 #1648 판정).
                let empty_h_px = para
                    .line_segs
                    .first()
                    .map(|s| {
                        hwpunit_to_px(
                            (s.line_height.saturating_add(s.line_spacing)) as i32,
                            self.dpi,
                        )
                    })
                    .unwrap_or(0.0);
                let height_fits = empty_h_px <= st.available_height() - st.current_height;

                // 2) [#1659] vpos fit: 합산 height 는 음수 줄간격 문단에서 실제 vpos 진행을
                //   과소평가 → 페이지 하단 빈 문단을 height fit 으로 오판 emit 하지만 placement
                //   (아래 vpos overflow 가드, ~L2300)는 vpos overflow 로 새 페이지에 단독 배치
                //   → 단독 빈 페이지 +1 회귀(synam-001 35→36). placement(L2333/L2339)와 동일한
                //   page_top_vpos 기준 vpos 판정을 AND 로 더해, height·vpos 둘 다 fit 일 때만
                //   emit. placement 가 height 기반인 다단/wrap 에선 vpos 판정을 생략(true).
                let vpos_fits = if st.col_count == 1 && st.wrap_around_cs < 0 {
                    // 페이지 첫 실 item 의 top vpos. PartialParagraph continuation 은 원
                    //   문단의 첫 줄이 아니라 fragment 시작 줄(start_line)의 vpos 가 페이지
                    //   상단이다 → line_segs[start_line] 사용. 줄 기준 vpos 가 없는 항목
                    //   (PartialTable continuation)은 None 으로 두어 vpos 판정을 보류(height
                    //   fit 에 위임) — 잘못된 baseline 으로 skip/emit 오판 방지(#1659 리뷰).
                    let page_top_vpos =
                        st.current_items
                            .iter()
                            .find(|item| !matches!(item, PageItem::EndnoteSeparator { .. }))
                            .and_then(|item| match item {
                                PageItem::FullParagraph { para_index }
                                | PageItem::Table { para_index, .. }
                                | PageItem::Shape { para_index, .. } => paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.line_segs.first())
                                    .map(|s| s.vertical_pos),
                                PageItem::PartialParagraph {
                                    para_index,
                                    start_line,
                                    ..
                                } => paragraphs
                                    .get(*para_index)
                                    .and_then(|p| p.line_segs.get(*start_line))
                                    .map(|s| s.vertical_pos),
                                // 줄 기준 vpos 없음 → 판정 보류.
                                PageItem::PartialTable { .. }
                                | PageItem::EndnoteSeparator { .. } => None,
                            });
                    match (para.line_segs.last(), page_top_vpos) {
                        (Some(last_seg), Some(top)) => {
                            let body_h_hu = crate::renderer::px_to_hwpunit(
                                st.layout.body_area.height,
                                self.dpi,
                            );
                            let vpos_end =
                                last_seg.vertical_pos.saturating_add(last_seg.line_height);
                            vpos_end <= top + body_h_hu + 283
                        }
                        // vpos 판정 불가 → 제약 없음(height fit 에 위임).
                        _ => true,
                    }
                } else {
                    true
                };

                if !(height_fits && vpos_fits) {
                    // [#1706] 빈 문단이 현재 페이지에 안 들어감.
                    // 종전엔 통째로 drop(continue) → 문단이 모델에서 사라져 한글 대비
                    // 문단→페이지 매핑이 어긋났다(rhwp_pNone; 대형 TAC 표가 페이지를 채운
                    // 직후의 빈 문단). 한글은 이 빈 문단을 현재 페이지 하단의 빈 줄 1개로 유지.
                    // → drop 대신 현재 페이지에 0-높이로 흡수 기록(hide_empty_line 와 동일
                    //   시멘틱). 페이지를 advance 하지 않으므로 단독 빈 페이지 회귀(synam-001
                    //   등)는 발생하지 않는다.
                    st.hide_empty_paragraph_with_storage(para_idx, storage)?;
                    st.append_item_with_storage(
                        PageItem::FullParagraph {
                            para_index: para_idx,
                        },
                        storage,
                    )?;
                    return Ok(true);
                }
                // height·vpos 둘 다 fit → 정상 emit (아래로 진행)
            } else {
                // 일반 텍스트 또는 컨트롤 보유: 안전마진 1회 비활성화 (단독 텍스트 페이지 차단)
                st.allow_tail_safety_margin_once();
                // [Task #1725 v2] 각주 없이 페이지가 수 px over-fill 되어 tail 이 밀리는 경우도
                // 한글은 저장 tail의 본문 하단 좌표를 유지한다. 다음 fit에서 실제
                // 저장 bottom까지의 차이만 허용하도록 bounds를 전달한다.
                //
                // 이 쪽이 앞 저장 쪽의 줄로 시작하면 저장 하단은 그 줄들만큼 실제 흐름보다 위다.
                // 넘친 양은 측정 오차가 아니라 실제 줄이므로 저장 하단으로 되돌리지 않는다
                // (문서 #4 7쪽: 앞 쪽의 한 줄 뒤에 저장 22줄이 이어지고, 한컴 2020 Print는
                // 마지막 줄을 다음 쪽에 놓는다).
                if !page_opens_with_previous_frame_lines(
                    st,
                    paragraphs,
                    para_idx,
                    para.line_segs.len(),
                ) {
                    st.reserve_saved_tail_bounds(paragraph_saved_visible_bounds(para, 0, self.dpi));
                }
            }
        } else if !st.current_items.is_empty() && para_idx + 1 < paragraphs.len() {
            // [Task #967] 빈 paragraph 직후 force page break (쪽나누기) case 가드:
            // 빈 paragraph 가 현재 page 잔여 공간 초과 시 별도 page 분기 →
            // +1 page inflate 회귀 (sample18.hwp 의 pi=27, pi=164).
            // 한컴은 빈 paragraph 를 trailing overflow 로 흡수 + 쪽나누기로 새 page 시작.
            // next_will_vpos_reset 가드는 next_force_break 인 경우 발동 안 함
            // (hwp-multi-001 회귀 차단). 본 추가 가드는 빈 paragraph + 다음 쪽나누기
            // case 중에서 **현재 page 잔여 공간 부족 (overflow) 시에만** skip — 빈
            // paragraph 가 page 에 fit 하면 정상 emit (aift.hwp 의 18 case 회귀 방지).
            let next_para = &paragraphs[para_idx + 1];
            let next_force_break = next_para.column_type == ColumnBreakType::Page
                || next_para.column_type == ColumnBreakType::Section;
            let is_curr_empty = para.text.is_empty() && para.controls.is_empty();
            // [#7429] 흡수는 **문서가 적어 둔 배치**일 때만 한다.
            //
            // 이 가드(#967)는 빈 문단이 잔여에 안 들어가면 쪽을 넘기지 않고 현재 쪽 하단에
            // 0-높이로 거둔다. 그런데 한/글은 그러지 않는다 — 합성 실험
            // (`samples/issue7429/inkless_tail_synthetic`, 한 줄 문단 39개 + 빈 문단 + 쪽 나누기를
            // 블록 14개로 두고 첫 문단 글자 크기로 넘침을 100 HWPUNIT 씩 조절)에서 한/글은 빈
            // 문단 줄이 **온전히** 들어갈 때만(넘침 −0.4 HWPUNIT) 그 쪽에 두고, +100 HWPUNIT
            // (1.3px)만 넘쳐도 다음 쪽으로 넘겨 쪽번호만 남은 빈 쪽을 만든다. 80168 152쪽도
            // 같다(넘침 +7.9px → 한/글 빈 쪽 153).
            //
            // `#967` 의 근거 문서(sample18.hwp pi=27·164)는 저장 사다리가 있는 native HWP5 다 —
            // 그 문서에서는 빈 문단의 자리를 파일이 적어 두었고, 흡수는 그 기록을 따르는 일이다.
            // 사다리가 없어 우리가 합성한 줄에는 그 근거가 없으므로, 추정으로 쪽 경계를 옮기지
            // 않는다. `4859b3b0f`(#7429)가 고친 `tail_overflow_candidate` 는 이 가드가 먼저
            // 결론을 내려 닿지 못했다.
            let empty_tail_placement_is_stored =
                para.line_segs.iter().any(|seg| !is_synthetic_line_seg(seg));
            // [#10389] 흡수는 저장본이 빈 문단을 **앞 쪽에** 적어 둔 경우의 일이다. 빈 문단의
            // 저장 줄 자체가 쪽 머리로 되감겨 있으면(앞 문단 저장 끝보다 작은 vpos) 한/글은
            // 그 줄을 새 쪽에 두었고, 뒤 쪽 나누기로 쪽번호만 남은 빈 쪽이 생긴다(수성문화재단
            // 경영평가 편람 pi=40, vpos 300 → 한컴 2020·2024 Print 모두 빈 3쪽). 현재 흐름이
            // 그 저장 경계와 어긋났으면 기록을 근거로 삼지 않고 종전 흡수를 따른다.
            // 되감긴 첫 줄 vpos 는 쪽 머리의 문단 앞 간격만큼 0 보다 클 수 있어(이 문서 300)
            // 단일 단 `nv == 0` 규칙(#418, 나뉜 표 뒤 문단용)을 쓰지 않고 저장 줄 순서를 본다.
            let empty_first_vpos = para
                .line_segs
                .iter()
                .find(|seg| !is_synthetic_line_seg(seg))
                .map(|seg| seg.vertical_pos);
            let prev_last_vpos = para_idx
                .checked_sub(1)
                .and_then(|prev| {
                    paragraphs[prev]
                        .line_segs
                        .iter()
                        .rev()
                        .find(|seg| !is_synthetic_line_seg(seg))
                })
                .map(|seg| seg.vertical_pos);
            let empty_tail_stored_on_next_page = st.col_count == 1
                && matches!((empty_first_vpos, prev_last_vpos), (Some(nv), Some(cl)) if nv < cl && cl > 5000)
                && !stored_tail_boundary_invalidated_at_current_flow(
                    st, paragraphs, para_idx, styles,
                );
            if next_force_break
                && is_curr_empty
                && empty_tail_placement_is_stored
                && !empty_tail_stored_on_next_page
            {
                // empty paragraph 의 예상 height = first line_seg 의 lh + ls
                let empty_h_px = para
                    .line_segs
                    .first()
                    .map(|s| {
                        hwpunit_to_px(
                            (s.line_height.saturating_add(s.line_spacing)) as i32,
                            self.dpi,
                        )
                    })
                    .unwrap_or(0.0);
                let avail = st.available_height() - st.current_height;
                // 저장 줄 상자가 본문 바닥을 넘어도 저장 원점이 이 쪽이면 한/글은 그 줄을 앞 쪽에
                // 둔다(한/글 2020: 문서 #798 2쪽 — 저장 원점 69434HU + 줄 600HU > 본문 69450HU,
                // 쪽 나누기 앞에 빈 쪽이 없다). 흐름 높이만 보면 들어가는 것으로 보이지만 뒤의 fit
                // 판정은 저장 위치로 넘침을 보므로 여기서 같은 근거로 거둔다.
                let stored_box_overflows_body = st.col_count == 1
                    && para
                        .line_segs
                        .iter()
                        .find(|seg| !is_synthetic_line_seg(seg))
                        .is_some_and(|seg| {
                            let body_h_hu = crate::renderer::px_to_hwpunit(
                                st.layout.body_area.height,
                                self.dpi,
                            );
                            seg.vertical_pos <= body_h_hu
                                && seg.vertical_pos.saturating_add(seg.line_height) > body_h_hu
                        });
                if empty_h_px > avail || stored_box_overflows_body {
                    // [#1706] 빈 paragraph 가 fit 안 됨.
                    // 종전엔 drop(continue) → 문단이 모델에서 사라져 한글 대비 매핑이
                    // 어긋났다(rhwp_pNone). 한컴은 이 빈 문단을 현재 page 하단의 빈 줄로
                    // 흡수(위 주석)하므로, drop 대신 현재 페이지에 0-높이로 흡수 기록한다.
                    // 페이지를 advance 하지 않으므로 단독 page 회귀(sample18 등)는 없다.
                    st.hide_empty_paragraph_with_storage(para_idx, storage)?;
                    st.append_item_with_storage(
                        PageItem::FullParagraph {
                            para_index: para_idx,
                        },
                        storage,
                    )?;
                    return Ok(true);
                }
                // fit 가능 — 정상 emit (기존 동작)
            }
        }

        // co-anchored 자리차지 표가 페이지를 가득 채운 뒤(위 orphan 가드로 통째 이월된
        // 표 등) 오는, 문서 말미의 trailing 빈 문단(텍스트·컨트롤 없음, 뒤에 가시 콘텐츠
        // 없음)이 현재 page 잔여 공간을 초과하면 새 page 를 만들지 않고 skip 한다. 한컴은
        // page 를 채운 자리차지 표 뒤의 빈 문단을 trailing overflow 로 흡수하고 빈 page 를
        // 추가하지 않는다(검증점검표: 결재+점검표 표 뒤 빈 문단 2개로 빈 3쪽이 생기던 회귀).
        // 단독 anchored 표·일반 문단 흐름의 trailing 빈 줄은 정상 페이지네이션을 유지해야
        // 하므로, page 마지막 항목이 co-anchored 자리차지 표일 때로 한정한다(orphan 가드와
        // 동일 신호). 명시적 쪽나누기가 걸린 빈 문단은 사용자 의도이므로 제외한다.
        let last_item_is_coanchored_float_table = match st.current_items.last() {
            Some(PageItem::Table {
                para_index: tpi,
                control_index: tci,
            })
            | Some(PageItem::PartialTable {
                para_index: tpi,
                control_index: tci,
                ..
            }) => paragraphs.get(*tpi).is_some_and(|hp| {
                let this_is_float = hp.controls.get(*tci).is_some_and(
                    |c| matches!(c, Control::Table(t) if is_para_topbottom_float(&t.common)),
                );
                let has_preceding_float =
                    hp.controls.iter().take(*tci).any(
                        |c| matches!(c, Control::Table(t) if is_para_topbottom_float(&t.common)),
                    );
                this_is_float && has_preceding_float
            }),
            _ => false,
        };
        let is_trailing_empty = para.text.is_empty()
            && para.controls.is_empty()
            && last_content_para_idx.is_some_and(|lc| para_idx > lc)
            && last_item_is_coanchored_float_table
            && !force_page_break
            && !para_style_break;
        if is_trailing_empty {
            let empty_h_px = para
                .line_segs
                .first()
                .map(|s| {
                    hwpunit_to_px(
                        (s.line_height.saturating_add(s.line_spacing)) as i32,
                        self.dpi,
                    )
                })
                .unwrap_or(0.0);
            let avail = st.available_height() - st.current_height;
            if empty_h_px > avail {
                return Ok(true);
            }
        }

        // [#1955] 글뒤로/글앞으로 표 직후의 빈 후행 문단 흡수.
        // 이 wrap 은 본문 플로우를 소비하지 않아야 하나(한글 시멘틱) 현재
        // 페이지네이션은 fragment 로 플로우를 소비하므로, 최소한 빈 후행 문단은
        // 저장 쪽에 소급 기록한다. 쪽 경계의 근거가 없으면 첫 조각에 둔다.
        // (조례 [별표] 서식: 표 끝 쪽으로 밀리던 후행 빈 문단 — pi 9쪽 이탈)
        if let Some(anchor_pi) = st.behind_float_table_para {
            if !has_table {
                let is_empty_para = para
                    .text
                    .chars()
                    .all(|ch| ch.is_whitespace() || ch == '\r' || ch == '\n')
                    && para.controls.is_empty();
                if is_empty_para {
                    // 표 fragment 가 지연 flush 라 지금은 anchor 단을 특정할 수
                    // 없다 — 보류 목록에 넣고 페이지 확정 후 일괄 부착.
                    st.defer_behind_wrap_absorption(
                        anchor_pi, para_idx, paragraphs, self.dpi, storage,
                    )?;
                    return Ok(true);
                }
                // 표 밑 빈 줄이 표의 이어진 쪽까지 내려왔으면 본문은 그 저장 위치에서 잇는다.
                let resume =
                    crate::renderer::typeset::controls::overlay_blank_run::stored_resume_top(
                        st, paragraphs, para_idx, self.dpi,
                    )
                    .filter(|top| *top > st.current_height);
                if let Some(top) = resume {
                    st.align_flow_to(top);
                    // 그리기도 표 끝 조각 뒤 흐름을 같은 저장 위치에서 잇는다.
                    st.record_stored_paragraph_flow_end_with_storage(anchor_pi, top, storage)?;
                }
                st.finish_behind_float_absorption();
            } else {
                st.finish_behind_float_absorption();
            }
        }

        Ok(false)
    }
}
