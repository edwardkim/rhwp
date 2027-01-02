//! 구역 문단 처리의 prepare_paragraph_boundary 단계. 조건·예약·발행 순서를 유지한다.
use crate::renderer::typeset::{
    column_def_design_spacing_px, columndef_separator_between_floating_overlays,
    empty_table_carrier_column_break_before_page_table,
    native_hwp5_figure_table_overlay_guide_empty, para_has_visible_text,
    para_is_columndef_only_separator, para_is_non_tac_overlay_table_anchor,
    para_is_post_paper_page_square_table_scaffold, para_is_pre_paper_page_square_table_scaffold,
    ColumnBreakType, ColumnDef, ColumnType, Control, PageDef, PageItem, PageLayoutInfo, Paragraph,
    ResolvedStyleSet, TypesetEngine, TypesetState,
};
pub(super) struct ParagraphBoundary<'a> {
    pub para_style: Option<&'a crate::renderer::style_resolver::ResolvedParaStyle>,
    pub para_style_break: bool,
    pub force_page_break: bool,
    pub reconsider_synthetic_break: bool,
    pub overlay_columndef_separator_break: bool,
}
/// 단 수가 같은 두 단 배치의 단 너비가 다른가.
fn zone_column_widths_differ(next: &PageLayoutInfo, current: &PageLayoutInfo) -> bool {
    next.column_areas.len() == current.column_areas.len()
        && next
            .column_areas
            .iter()
            .zip(&current.column_areas)
            .any(|(a, b)| (a.width - b.width).abs() > 0.5)
}

impl TypesetEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_paragraph_boundary<'a>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &'a ResolvedStyleSet,
        page_def: &PageDef,
        column_def: &ColumnDef,
        profile: crate::model::provenance::LayoutCompatibilityProfile,
        variant_prev_para_idx: Option<usize>,
        body_height_hu_for_variant: i32,
        force_break_before: &std::collections::HashSet<usize>,
        has_table: bool,
    ) -> Option<ParagraphBoundary<'a>> {
        match self.prepare_paragraph_boundary_with_storage(
            st,
            para_idx,
            para,
            paragraphs,
            styles,
            page_def,
            column_def,
            profile,
            variant_prev_para_idx,
            body_height_hu_for_variant,
            force_break_before,
            has_table,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn prepare_paragraph_boundary_with_storage<'a, S: crate::storage::Storage>(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        styles: &'a ResolvedStyleSet,
        page_def: &PageDef,
        column_def: &ColumnDef,
        profile: crate::model::provenance::LayoutCompatibilityProfile,
        variant_prev_para_idx: Option<usize>,
        body_height_hu_for_variant: i32,
        force_break_before: &std::collections::HashSet<usize>,
        has_table: bool,
        storage: &S,
    ) -> Result<Option<ParagraphBoundary<'a>>, S::Error> {
        // [Task #702] 새 ColumnDef 검출. shortcut.hwp p2/p3 파일/미리보기/편집 등은
        // [쪽나누기]+단정의:1단 (header) → [단나누기]+단정의:2단 (content) 패턴 사용.
        // [다단나누기] 외에도 Page/Column break 의 ColumnDef 차이도 zone 재정의 신호로 인식.
        let new_col_def_opt: Option<ColumnDef> = para
            .controls
            .iter()
            .find_map(|c| {
                if let Control::ColumnDef(cd) = c {
                    Some(cd)
                } else {
                    None
                }
            })
            .map(|cd| storage.clone_record(cd))
            .transpose()?;
        let has_diff_col_def = new_col_def_opt
            .as_ref()
            .map(|cd| {
                cd.column_count.max(1) != st.col_count
                    || cd.column_type != st.current_zone_column_type
                    // 단 수가 같아도 단 너비가 다르면 지금 단을 이어 쓰지 않는 새 단 정의다.
                    || zone_column_widths_differ(
                        &PageLayoutInfo::from_page_def(page_def, cd, self.dpi),
                        &st.layout,
                    )
            })
            .unwrap_or(false);

        let is_terminal_empty_para = para_idx + 1 == paragraphs.len()
            && st.col_count == 1
            && !has_diff_col_def
            && para.controls.is_empty()
            && para
                .text
                .chars()
                .filter(|c| !c.is_control())
                .all(char::is_whitespace);
        // 저장 줄이 앞 문단에서 되감겨 쪽 위에서 시작하면 한/글이 실제로 빈 쪽을 연 자리다
        // (문서 #841 4쪽: 64080 → 0).
        let opens_stored_page = !profile.session_edited()
            && para_idx
                .checked_sub(1)
                .and_then(|previous| paragraphs[previous].line_segs.last())
                .zip(para.line_segs.first())
                .is_some_and(|(previous, own)| {
                    !super::super::is_synthetic_line_seg(previous)
                        && !super::super::is_synthetic_line_seg(own)
                        && own.vertical_pos == 0
                        && previous.vertical_pos > 0
                });
        if is_terminal_empty_para
            && para.column_type == ColumnBreakType::Column
            && !opens_stored_page
        {
            // 1단 구역 끝의 빈 단나누기 문단은 다음 단/밴드가 없으므로
            // 별도 빈 페이지를 만들지 않는다.
            return Ok(None);
        }
        // 명시적 쪽 나누기는 빈 마지막 문단도 다음 쪽으로 보낸다.
        // 앞 쪽의 남은 공간만으로 생략하면 실제 한컴 Print의 빈 끝 쪽이 유실된다.

        let is_overlay_guide_empty_para = st.col_count > 1
            && para.column_type == ColumnBreakType::None
            && para.controls.is_empty()
            && !para_has_visible_text(para)
            && para
                .line_segs
                .first()
                .is_some_and(|seg| seg.vertical_pos > 0)
            && (0..para_idx)
                .rev()
                .find(|&idx| {
                    paragraphs
                        .get(idx)
                        .is_some_and(|p| !p.controls.is_empty() || para_has_visible_text(p))
                })
                .and_then(|idx| paragraphs.get(idx))
                .is_some_and(para_is_non_tac_overlay_table_anchor);
        let original_overlay_guide_owns_flow = (profile.hwp5_stored_pagination_layout()
            || profile.hwpx_stored_layout())
            && !profile.session_edited()
            && !self.uniform_filler_ladder.get()
            && !st.vpos_ladder_dirty
            && crate::renderer::float_placement::stored_overlay_guide_owns_flow(
                paragraphs, para_idx,
            );
        if is_overlay_guide_empty_para && !original_overlay_guide_owns_flow {
            // 글앞/글뒤 표 뒤의 빈 guide 줄은 떠 있는 개체의 위치 보조값이며,
            // 다단 flow 높이를 소비하지 않는다.
            return Ok(None);
        }

        let closed_frame_guide = (para.text.is_empty()
            && para.controls.is_empty()
            && st.col_count == 1
            && !profile.session_edited()
            && (profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout()))
        .then(|| {
            (0..para_idx).rev().find_map(|owner| {
                let host = &paragraphs[owner];
                if host.controls.is_empty() && host.text.is_empty() {
                    return None;
                }
                Some((owner, host))
            })
        })
        .flatten()
        .is_some_and(|(owner, host)| {
            let [Control::Table(table)] = host.controls.as_slice() else {
                return false;
            };
            crate::renderer::float_placement::stored_table_frame_with_guides(
                paragraphs, owner, table,
            )
            .is_some_and(|frame| {
                frame.guide_range.contains(&para_idx)
                    && st
                        .paragraph_float_placements
                        .get(&(owner, 0))
                        .is_some_and(|placement| {
                            (placement.table_top
                                - crate::renderer::hwpunit_to_px(frame.top_hu, self.dpi))
                            .abs()
                                <= 0.5
                                && (placement.occupied_bottom
                                    - crate::renderer::hwpunit_to_px(frame.bottom_hu, self.dpi))
                                .abs()
                                    <= 0.5
                        })
            })
        });
        if closed_frame_guide {
            // 표 배치가 이 정확한 원본 프레임을 이미 수용했다.
            // 안내 줄을 두 번 소비하지 않고 문단 출처를 보존한다.
            st.hide_empty_paragraph_with_storage(para_idx, storage)?;
            st.append_item_with_storage(
                PageItem::FullParagraph {
                    para_index: para_idx,
                },
                storage,
            )?;
            return Ok(None);
        }

        let is_native_hwp5_figure_table_overlay_guide_empty = profile
            .hwp5_stored_pagination_layout()
            && native_hwp5_figure_table_overlay_guide_empty(para_idx, para, paragraphs)
            // 표가 쪽을 넘겨 이어졌으면 호스트 줄은 앞 쪽 좌표, 이 빈 줄은 이 쪽 좌표다.
            // 서로 다른 쪽의 저장 위치로 「표 띠 안」을 판정하지 않는다(HACCP 연구보고서
            // 42쪽 pi=654~659: 이어진 조각 끝 622.9px = pi=654 저장 46720HU, 한/글은
            // 빈 줄 여섯을 모두 두고 pi=660 을 저장 58240HU 에 놓는다).
            && !st.current_items.iter().any(|item| {
                matches!(
                    item,
                    PageItem::PartialTable {
                        para_index,
                        is_continuation: true,
                        ..
                    } if *para_index < para_idx
                        && paragraphs[*para_index + 1..para_idx]
                            .iter()
                            .all(|p| p.controls.is_empty() && !para_has_visible_text(p))
                )
            });
        if is_native_hwp5_figure_table_overlay_guide_empty {
            // `그림 67` 같은 2×1 그림 표는 선언한 표 높이로 이미 flow를 예약한다.
            // 표 paint span 내부의 빈 HWP line은 다시 높이를 소비하면 안 되지만,
            // PI↔page 진단에서 문단 자체는 계속 추적 가능해야 하므로 0-height item으로
            // 남긴다.
            st.hide_empty_paragraph_with_storage(para_idx, storage)?;
            st.append_item_with_storage(
                PageItem::FullParagraph {
                    para_index: para_idx,
                },
                storage,
            )?;
            return Ok(None);
        }

        // 다단 나누기
        if para.column_type == ColumnBreakType::MultiColumn {
            self.process_multicolumn_break(st, para_idx, paragraphs, page_def, styles);
        }

        // 단 나누기
        // [#2019 ②] 부동 개체 전용 빈 앵커 문단(별지 서식)의 단나누기(새 ColumnDef 없음)는
        // 무시한다. 흐름 텍스트가 없고 개체가 절대위치 배치이므로, 단일 단에서 단나누기를
        // 페이지 분할로 변환하면 한글과 달리 폼 요소마다 새 쪽이 생겨 과분할된다(74312).
        // 새 ColumnDef 를 동반하는 단나누기(zone 전환)는 ③(process_multicolumn_break)에서 처리.
        //
        // 추가로, 별지 서식은 폼 사이를 "빈 문단 + 단나누기 + (같은 1단) ColumnDef" 구분자로
        // 나눈다. 이 구분자는 has_diff_col_def=false(단 수 불변)라 위 branch 를 타는데, 단일
        // 단에서 페이지 분할로 변환되어 폼마다 허위 페이지가 생긴다. 텍스트 없이 ColumnDef
        // 만 든 단일 단 단나누기도 억제한다(한글은 이 구분자로 쪽을 나누지 않음).
        let columndef_only_break = para_is_columndef_only_separator(para);
        let empty_columndef_only_break =
            !has_diff_col_def && st.col_count <= 1 && columndef_only_break;
        // [#2019 v3] 별지 서식은 같은 2단 ColumnDef 를 중간중간 반복해 부동
        // overlay 글상자 묶음을 구분한다. 앞뒤가 모두 부동 overlay 앵커이면
        // 실제 텍스트 column advance 로 보지 않는다.
        let overlay_columndef_separator_break = !has_diff_col_def
            && columndef_only_break
            && columndef_separator_between_floating_overlays(para_idx, paragraphs);
        let suppress_floating_anchor_column_break = !has_diff_col_def
            && (crate::renderer::layout::para_is_floating_overlay_anchor(para)
                || empty_columndef_only_break
                || overlay_columndef_separator_break
                // 같은 저장 구조를 원본 HWP5 도 갖는다 — 한/글은 형식으로 쪽 구성을 가르지
                // 않는다(편람 hwp·hwpx 정본 모두 구역 12 pi=17 단나누기에 빈 쪽이 없다).
                || ((profile.hwpx_stored_layout() || profile.hwp5_stored_pagination_layout())
                    && empty_table_carrier_column_break_before_page_table(
                        para_idx, para, paragraphs,
                    )));
        if para.column_type == ColumnBreakType::Column && !suppress_floating_anchor_column_break {
            if has_diff_col_def {
                // [Task #702] 단나누기 + 새 ColumnDef = zone 재정의 (MultiColumn 등가 처리)
                self.process_multicolumn_break(st, para_idx, paragraphs, page_def, styles);
            } else if !st.current_items.is_empty()
                // 단 나누기는 앞 문단의 마지막 줄이 놓인 단의 다음 단에서 시작한다. 이 단에
                // 바로 앞 문단의 표가 앞 쪽에서 이어진 조각만 있으면 그 문단의 줄은 앞 단에
                // 있으므로 지금 단이 이미 다음 단이다(한/글은 저장 vpos 를 표 조각 아래에 이어
                // 둔다). 여러 쪽에 걸친 글 문단의 마지막 줄이나, 이 단에 놓인(숨은 빈 문단
                // 포함) 다른 앞 문단은 이 단에 있으므로 종전대로 나눈다.
                && !st.current_items.iter().all(|item| {
                    matches!(
                        item,
                        PageItem::PartialTable {
                            para_index,
                            is_continuation: true,
                            ..
                        } if *para_index + 1 == para_idx
                    )
                })
            {
                // [Task #846] 마지막 단에서 명시적 단나누기 → 새 페이지가 아니라 같은
                // col_count 로 같은 페이지에 새 단-밴드를 시작 (들어갈 공간이 있으면). ≈ #768.
                // [Task #849] 단, 이는 "배분"(Distribute) 단에서만. "일반"(Normal/신문형)
                // 단에서 마지막 단의 단나누기는 같은 페이지 새 밴드를 만들지 않는다 (기존 동작).
                // [Task #866] shortcut.hwp 3쪽 "<편집 화면 분할에서>" pi=94 회귀 수정.
                let is_last_column = st.current_column + 1 >= st.col_count;
                if is_last_column
                    && st.col_count > 1
                    && st.current_zone_column_type == ColumnType::Distribute
                {
                    self.start_new_column_band(st, para_idx, paragraphs);
                } else {
                    st.advance_column_or_new_page_with_storage(storage)?;
                }
            }
        }

        // 단 정의로 닫히는 구역은 줄이 저장된 단 경계를 잃어도 단마다 고르게 나뉜다.
        if para.column_type == ColumnBreakType::None
            && usize::from(st.current_column) + 1 < usize::from(st.col_count)
            && !st.current_items.is_empty()
            && super::closed_zone::balanced_closed_zone(
                paragraphs,
                styles,
                para_idx,
                usize::from(st.col_count),
                st.available_height(),
                self.dpi,
            )
            .is_some_and(|zone| zone.column_openers.contains(&para_idx))
        {
            st.advance_column_or_new_page_with_storage(storage)?;
        }

        // 쪽 나누기
        let reconsider_synthetic_break = st.col_count == 1
            && crate::renderer::pagination::reconsider_synthetic_text_page_break(
                para,
                &st.current_items,
                &st.hidden_empty_paras,
                st.hide_empty_line,
                st.hidden_line_reflow_active,
                st.available_height() - st.current_height,
                self.dpi,
            );
        if matches!(
            para.column_type,
            ColumnBreakType::Page | ColumnBreakType::Section
        ) {
            st.set_hidden_line_reflow_active(reconsider_synthetic_break);
        }
        let force_page_break = (para.column_type == ColumnBreakType::Page
            || para.column_type == ColumnBreakType::Section)
            && !reconsider_synthetic_break;
        let para_style = styles.para_styles.get(para.para_shape_id as usize);
        let para_style_break = para_style.map(|s| s.page_break_before).unwrap_or(false);

        // [Task #1007/#1035 → #1042 narrow v2] Cross-paragraph vpos reset 감지 —
        // heading paragraph (text 있음 + spacing_before ≥ 500 HU + paragraph local
        // vpos reset) 만 인정. content paragraph (spacing_before < 500) 는 skip.
        // sample16-2024 pi=162 (heading, sb=852, vpos=852) trigger ✓
        // sample16-2022 pi=87 (빈 문단, text_len=0) skip ✓
        // sample16-2022 pi=118 (content, sb=284) skip ✓
        // sample16-2022 pi=316 (content, sb=0) skip ✓
        let variant_vpos_reset_break = !reconsider_synthetic_break
            && profile.hwp3_layout()
            && !st.stored_paragraph_boundary_already_open(paragraphs, para_idx)
            && self.judge_hwp3_variant_vpos_reset_break(
                para,
                paragraphs,
                styles,
                para_idx,
                body_height_hu_for_variant,
                variant_prev_para_idx,
            );

        // [#1956] 명시적 쪽나누기 문단부터는 wrap 밴드 무효 — 새 쪽에는 anchor
        // 개체가 없으므로 후속 문단을 옆에 흡수하면 안 된다. current_items 가 비어
        // 있어 force_new_page 를 생략하는 경우에도 사용자 의도(새 쪽)는 동일하므로
        // 밴드는 해제한다. (법령안 신구조문대비표: 쪽나누기 표제가 흡수되어 pi 6쪽 이탈)
        if (force_page_break || para_style_break) && st.wrap_around_cs >= 0 {
            st.finish_stored_wrap_matching();
            st.close_square_band();
        }
        // [#1955] 명시적 쪽나누기부터는 글뒤로 표 후행 흡수도 해제 (사용자 의도 새 쪽).
        if force_page_break || para_style_break {
            st.set_flow_shifted_from_stored_pages(false);
            st.finish_behind_float_absorption();
        }

        if (force_page_break || para_style_break || variant_vpos_reset_break)
            && !st.current_items.is_empty()
        {
            st.force_new_page_with_storage(storage)?;
            // [#8471] 앞 문단이 넘긴 표나 그림이 이 쪽을 차지했으면 쪽 나누기는 그다음 쪽에서 시작한다.
            if force_page_break || para_style_break {
                // 쪽 기준 장식 표의 잔여 행도 앞 문단에 소속된다. 명시적 쪽
                // 나눔은 그 조각을 담은 쪽을 먼저 확정한 뒤 적용한다.
                let owns_page_overlay = st.current_column_overlay_continuations.iter().any(|cont| {
                    cont.para_index < para_idx
                        && matches!(
                            paragraphs.get(cont.para_index)
                                .and_then(|p| p.controls.get(cont.control_index)),
                            Some(Control::Table(table)) if table.common.vert_rel_to == crate::model::shape::VertRelTo::Page
                        )
                });
                if owns_page_overlay {
                    st.flush_column_always_with_storage(storage)?;
                    st.push_new_page_with_storage(storage)?;
                } else if st.page_start_owns_carried_object_before(paragraphs, para_idx) {
                    st.force_new_page_with_storage(storage)?;
                }
            }
            // [Task #702] 쪽나누기 + 새 ColumnDef = 새 페이지에서 col 정의 적용.
            // 단 수·종류가 같아도 단 너비·방향·구분선이 바뀐 정의는 새 쪽부터 그 배치를 쓴다.
            let new_page_columns = new_col_def_opt.as_ref().and_then(|cd| {
                let layout = PageLayoutInfo::from_page_def_for_page(
                    page_def,
                    cd,
                    self.dpi,
                    st.pages.len() as u32,
                );
                (has_diff_col_def || !same_zone_columns(&layout, &st.layout))
                    .then_some((cd, layout))
            });
            if let Some((cd, new_layout)) = new_page_columns {
                st.enter_column_definition(cd.column_count.max(1));
                st.install_page_start_layout(new_layout, cd.column_type);
                // [Task #853] 새 페이지 첫 zone: 디자인 spacing /2 (위쪽 절반)만 추가.
                // (이전 zone 은 이전 페이지에 있었으므로 아래쪽 절반은 더하지 않음.)
                let new_ds = column_def_design_spacing_px(cd, self.dpi);
                st.advance_zone_origin(new_ds / 2.0);
                st.initialize_zone_spacing(new_ds, false);
            }
        }

        // [Task #1046] 사후 reflow 이월: layout 에서 본문 하단 overflow 로 판정된 항목은
        // 현재 페이지에 렌더링하지 않고 다음 페이지로 넘긴다. force_break_before 에 등록된
        // para_idx 가 현재 페이지에 이미 항목이 있으면 새 페이지를 강제 (force_page_break 등가).
        // 빈 셋(reflow hint 없음)이면 무동작 → 기존 출력 불변.
        if force_break_before.contains(&para_idx) && !st.current_items.is_empty() {
            st.force_new_page_with_storage(storage)?;
        }

        if para_is_pre_paper_page_square_table_scaffold(para_idx, paragraphs)
            || para_is_post_paper_page_square_table_scaffold(para_idx, paragraphs)
        {
            // [#2019 v3] Paper/Page 기준 Square 표를 둘러싼 빈 스캐폴드 문단.
            // 쪽나누기/ColumnDef 효과는 위에서 적용하되, PDF 기준으로는 별도 빈 줄을
            // 렌더하거나 본문 흐름 높이를 소비하지 않는다.
            st.hide_empty_paragraph_with_storage(para_idx, storage)?;
            return Ok(None);
        }

        Ok(Some(ParagraphBoundary {
            para_style,
            para_style_break,
            force_page_break,
            reconsider_synthetic_break,
            overlay_columndef_separator_break,
        }))
    }
}

/// 두 단 배치가 같은 단 영역·방향·구분선을 쓰는지. 맞쪽 방향이 쪽마다 뒤집는 단 순서는 보지 않는다.
fn same_zone_columns(a: &PageLayoutInfo, b: &PageLayoutInfo) -> bool {
    let spans = |layout: &PageLayoutInfo| {
        let mut spans: Vec<(f64, f64)> = layout
            .column_areas
            .iter()
            .map(|area| (area.x, area.width))
            .collect();
        spans.sort_by(|p, q| p.0.total_cmp(&q.0));
        spans
    };
    spans(a) == spans(b)
        && (a.column_areas.len() < 2
            || (a.column_direction == b.column_direction
                && (a.separator_type, a.separator_width, a.separator_color)
                    == (b.separator_type, b.separator_width, b.separator_color)))
}
