//! 표 도메인 조정. 기존 평가·상태 쓰기 순서를 보존한다.

use crate::renderer::typeset::{
    estimate_footnote_note_height, native_hwp5_footnote_reset_fragments, notes, Footnote,
    FootnoteFragment, FootnoteRef, FootnoteSource, PendingTableFootnoteFragment, TableCellFootnote,
    TableContinuationCursor, TypesetEngine, TypesetState,
};

impl TypesetEngine {
    /// fragment queue를 거치지 않는 표 셀 각주 또는 표 host의 Body 형제 각주를
    /// 현재 owner page에 등록한다. 첫 두 stored line이 `vpos=0 -> 0`으로 명시적으로
    /// 재시작하면 prefix만 owner page에 두고 suffix는 다음 physical page에 둔다.
    pub(in crate::renderer::typeset) fn register_unqueued_table_footnote(
        &self,
        st: &mut TypesetState,
        footnote: &Footnote,
        source: FootnoteSource,
        paragraphs: &[crate::model::paragraph::Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) {
        // [#8685] 글자처럼 취급한 표가 이 쪽에 통째로 놓인 뒤, 셀 각주를 더한 각주 영역의
        // 위끝이 그 표의 아래끝보다 위로 올라오면(표를 덮으면) 한/글은 표와 참조를 그대로
        // 두고 각주 본문만 다음 쪽 각주 영역으로 넘긴다(본문 각주의 다음 쪽 이월과 같은
        // lane). 표 아래끝은 흐름 위치에서 호스트 줄의 뒤 줄 간격과 표 바깥 아래 여백을
        // 뺀 자리다 — 그 빈 띠는 각주 영역이 써도 된다. 각주 영역 높이는 RowBreak 셀 각주
        // 큐와 같은 paint 측정을 쓴다. 앞 각주가 이미 이월됐으면 번호 순서를 지키도록 뒤
        // 각주도 같은 lane 에서 이어받는다.
        if st.col_count == 1 {
            let note = |fragment| FootnoteRef {
                column_index: 0,
                number: footnote.number,
                source: source.clone(),
                fragment,
            };
            if st.has_deferred_body_footnotes() {
                st.defer_body_footnote_for_next_page(
                    note(None),
                    estimate_footnote_note_height(footnote, self.dpi),
                );
                return;
            }
            if let Some(table_bottom) = self.whole_table_bottom(st, &source, paragraphs) {
                let physical_capacity = st.base_available_height()
                    - st.current_zone_y_offset
                    - st.current_bottom_fixed_exclusion;
                let projected = |st: &TypesetState, candidate: FootnoteRef| {
                    self.note_area_height_with(st, candidate, paragraphs, styles)
                };
                let whole = projected(st, note(None));
                if whole <= physical_capacity + 0.5
                    && table_bottom + whole > physical_capacity + 0.5
                {
                    // 저장 각주 줄의 vpos 재시작은 한/글이 그 자리에서 각주를 다음 쪽으로
                    // 이은 기록이다. 앞 조각이 표 아래 남은 자리에 들어가면 앞 조각은 이
                    // 쪽, 뒤 조각은 다음 쪽 각주 영역에 둔다. 재시작이 없거나 앞 조각도
                    // 들어가지 않으면 각주 전체를 다음 쪽으로 넘긴다.
                    let split =
                        native_hwp5_footnote_reset_fragments(footnote, self.dpi).filter(|split| {
                            table_bottom + projected(st, note(Some(split.prefix)))
                                <= physical_capacity + 0.5
                        });
                    if let Some(split) = split {
                        st.record_current_footnote(note(Some(split.prefix)));
                        st.add_footnote_fragment_height(
                            split.prefix_height,
                            split.prefix.draw_separator,
                        );
                        st.defer_body_footnote_for_next_page(
                            note(Some(split.suffix)),
                            split.suffix_height,
                        );
                    } else {
                        st.defer_body_footnote_for_next_page(
                            note(None),
                            estimate_footnote_note_height(footnote, self.dpi),
                        );
                    }
                    return;
                }
            }
        }
        // 저장 줄이 없는 호스트의 표도 같은 규칙을 따른다. 나눌 자리를 기록한 저장 각주 줄이 없으므로
        // 각주 전체를 넘긴다.
        if st.col_count == 1 {
            if let Some(table_bottom) =
                self.unlined_tac_table_bottom(st, &source, paragraphs, styles)
            {
                let note = FootnoteRef {
                    column_index: 0,
                    number: footnote.number,
                    source: source.clone(),
                    fragment: None,
                };
                let capacity = st.base_available_height()
                    - st.current_zone_y_offset
                    - st.current_bottom_fixed_exclusion;
                let area = self.note_area_height_with(st, note.clone(), paragraphs, styles);
                if area <= capacity + 0.5 && table_bottom + area > capacity + 0.5 {
                    st.defer_body_footnote_for_next_page(
                        note,
                        estimate_footnote_note_height(footnote, self.dpi),
                    );
                    return;
                }
            }
        }
        // 편집으로 옮긴 표의 각주는 한글이 이 쪽에 저장한 배치가 아니다. 추정값은 각주 안의 줄 간격을
        // 세지 않아, 그대로 쓰면 뒤 본문이 각주 영역까지 내려온다.
        let moved_by_edit = match &source {
            FootnoteSource::TableCell { para_index, .. }
            | FootnoteSource::NestedTableCell { para_index, .. } => paragraphs
                .get(*para_index)
                .is_some_and(|para| para.stored_flow_shifted),
            _ => false,
        };
        self.register_unqueued_table_footnote_with_content_height(
            st,
            footnote,
            source,
            estimate_footnote_note_height(footnote, self.dpi),
        );
        // 원본 HWP5의 줄 정보 없는 각주는 400HU 추정 대신 실제 각주 조판의
        // 폭·줄 높이·빈 문단·구분선 간격을 예약한다. 뒤 본문과 마지막 빈 줄이
        // paint 영역을 다시 사용할 수 없도록 같은 결과를 페이지 예산에 싣는다.
        if st.col_count == 1
            && (moved_by_edit
                || (st.profile.hwp5_stored_pagination_layout()
                    && footnote
                        .paragraphs
                        .iter()
                        .any(|para| para.line_segs.is_empty())))
        {
            let refs = st
                .pages
                .last()
                .map(|page| page.footnotes.as_slice())
                .unwrap_or_default();
            let height = crate::renderer::layout::LayoutEngine::new(self.dpi)
                .estimate_footnote_area_height_with_metrics(
                    refs,
                    paragraphs,
                    styles,
                    st.footnote_area_width(),
                    st.footnote_separator_overhead,
                    st.footnote_between_notes_margin,
                );
            st.reserve_painted_footnote_area(height);
        }
    }

    /// 문단에 걸린, 쪽 경계에서 나누지 않는 자리차지 표인가.
    fn unsplit_paragraph_float(table: &crate::model::table::Table) -> bool {
        !table.common.treat_as_char
            && crate::renderer::typeset::is_para_topbottom_float(&table.common)
            && table.layout_page_break() == crate::model::table::TablePageBreak::None
    }

    /// 나누지 않는 자리차지 표가 혼자서는 현재 쪽에 들어가지만 자기 각주와 함께는 빈 쪽에도
    /// 들어가지 않는가. 참이면 각주는 표의 자리를 줄이지 않고 다음 쪽으로 넘어간다.
    pub(in crate::renderer::typeset) fn unsplit_float_sends_notes_forward(
        st: &TypesetState,
        table: &crate::model::table::Table,
        table_height: f64,
        total_footnote: f64,
    ) -> bool {
        let before = st.projected_footnote_height(0.0, 0);
        let own_notes = total_footnote - before;
        let frame = st.base_available_height() - st.current_zone_y_offset;
        st.col_count == 1
            && own_notes > 0.0
            && Self::unsplit_paragraph_float(table)
            && st.current_height + table_height <= frame - before + 0.5
            && table_height + own_notes > frame + 0.5
    }

    /// [#8685] 각주 출처 표가 현재 쪽에 통째로(분할 없이) 놓인 글자처럼 취급 표이면 그 표의
    /// 흐름상 아래끝(바깥 아래 여백 제외)을 돌려준다. 호스트 문단은 표 한 줄로 끝나며,
    /// 흐름 위치 = 표 줄 끝 + 줄 간격이므로 그 둘을 되돌린다. 나누지 않는 자리차지 표는
    /// 흐름이 바깥 아래 여백까지만 전진하므로 그 여백만 되돌린다. 분할 표처럼 흐름 위치와
    /// 표 아래끝의 관계가 다른 배치는 `None`(종전 등록)이다.
    fn whole_table_bottom(
        &self,
        st: &TypesetState,
        source: &FootnoteSource,
        paragraphs: &[crate::model::paragraph::Paragraph],
    ) -> Option<f64> {
        let (para_index, table_control_index) = match source {
            FootnoteSource::TableCell {
                para_index,
                table_control_index,
                ..
            }
            | FootnoteSource::NestedTableCell {
                para_index,
                table_control_index,
                ..
            } => (*para_index, *table_control_index),
            _ => return None,
        };
        // 자리차지 표의 호스트 글줄은 표 뒤에 배치 항목으로 남으므로 건너뛰고 본다.
        let owner = st.current_items.iter().rev().find(|item| {
            !matches!(
                item,
                crate::renderer::pagination::PageItem::PartialParagraph { para_index: host, .. }
                    if *host == para_index
            )
        });
        let placed_whole = matches!(
            owner,
            Some(crate::renderer::pagination::PageItem::Table {
                para_index: placed_para,
                control_index: placed_control,
                ..
            }) if *placed_para == para_index && *placed_control == table_control_index
        );
        let para = paragraphs.get(para_index)?;
        let crate::model::control::Control::Table(table) =
            para.controls.get(table_control_index)?
        else {
            return None;
        };
        if !placed_whole {
            return None;
        }
        if Self::unsplit_paragraph_float(table) {
            // 양수 오프셋 표는 흐름을 밀지 않고 배제 밴드로만 남는다. 호스트 글줄이 그 밴드
            // 위에 놓이면 흐름 위치는 글줄 끝이므로 표의 밴드 끝을 쓴다(문서 #626 1쪽).
            let band_bottom = st
                .visible_float_exclusions
                .iter()
                .filter(|zone| {
                    zone.para_index == para_index && zone.table_index == Some(table_control_index)
                })
                .map(|zone| zone.bottom)
                .fold(st.current_height, f64::max);
            return Some(
                band_bottom
                    - crate::renderer::typeset::hwpunit_to_px(
                        i32::from(table.outer_margin_bottom),
                        self.dpi,
                    ),
            );
        }
        // 나눌 수 있는 자리차지 표가 통째로 놓이면 글 없는 호스트 줄은 표 아래에 놓이고 흐름은
        // 그 줄 끝까지 전진한다. 각주 영역은 그 줄도 덮지 않는다(문서 #841 128쪽 각주 23).
        if st.profile.hwp5_stored_pagination_layout()
            && crate::renderer::typeset::is_para_topbottom_float(&table.common)
            && !crate::renderer::typeset::para_has_visible_text(para)
            && para.controls.len() == 1
        {
            return Some(st.current_height);
        }
        let last = para.line_segs.last()?;
        let table_is_last = matches!(
            st.current_items.last(),
            Some(crate::renderer::pagination::PageItem::Table { .. })
        );
        if !table_is_last || !table.common.treat_as_char {
            return None;
        }
        Some(
            st.current_height
                - crate::renderer::typeset::hwpunit_to_px(last.line_spacing, self.dpi)
                - crate::renderer::typeset::hwpunit_to_px(
                    i32::from(table.outer_margin_bottom),
                    self.dpi,
                ),
        )
    }

    /// `register_unqueued_table_footnote`와 같은 owner/fragment 계약을 사용하되,
    /// caller가 layout과 같은 composed-line metric으로 잰 content 높이를 예약한다.
    pub(in crate::renderer::typeset) fn register_unqueued_table_footnote_with_content_height(
        &self,
        st: &mut TypesetState,
        footnote: &Footnote,
        source: FootnoteSource,
        content_height: f64,
    ) {
        // 통째 표 등록도 조각 큐와 같은 유효한 저장 각주 영역 경계를 보존한다.
        // 컨테이너 형식은 반복 페이지 시작 줄의 소유를 바꾸지 않는다.
        // 편집된 HWPX에는 이 저장 계약을 적용하지 않는다.
        let saved_note_layout = st.profile.hwp5_stored_pagination_layout()
            || (st.profile.hwpx_stored_layout() && !st.profile.session_edited());
        let split = saved_note_layout
            .then(|| native_hwp5_footnote_reset_fragments(footnote, self.dpi))
            .flatten()
            .filter(|split| split.force_next_page && st.col_count == 1);
        if let Some(split) = split {
            st.record_current_footnote(FootnoteRef {
                column_index: 0,
                number: footnote.number,
                source: source.clone(),
                fragment: Some(split.prefix),
            });
            st.add_footnote_fragment_height(split.prefix_height, split.prefix.draw_separator);
            st.force_new_page();
            st.record_current_footnote(FootnoteRef {
                column_index: 0,
                number: footnote.number,
                source,
                fragment: Some(split.suffix),
            });
            st.add_footnote_fragment_height(split.suffix_height, split.suffix.draw_separator);
            st.request_vpos_reset_after_queued_footnote();
            return;
        }

        st.record_current_footnote(FootnoteRef {
            column_index: 0,
            number: footnote.number,
            source,
            fragment: None,
        });
        st.add_footnote_height(content_height);
    }

    /// RowBreak 표의 cell-footnote queue를 현재 fragment page에 들어가는 만큼만
    /// 등록한다. 마지막 fragment도 capacity를 넘겨 한꺼번에 넣지 않는다. 남은 note는
    /// caller가 다음 physical page로 넘겨 이후 본문과 같은 footnote lane을 공유한다.
    pub(in crate::renderer::typeset) fn register_queued_table_footnotes(
        &self,
        st: &mut TypesetState,
        continuation: &mut TableContinuationCursor,
        notes: &[TableCellFootnote],
        table: &crate::model::table::Table,
        paragraphs_all: &[crate::model::paragraph::Paragraph],
        styles: &crate::renderer::typeset::ResolvedStyleSet,
        layout_engine: &crate::renderer::layout::LayoutEngine,
        end_cut: &[usize],
        para_idx: usize,
        ctrl_idx: usize,
        fragment_start_row: usize,
        fragment_end_row: usize,
        fragment_start_cut: &[usize],
        terminal_fragment: bool,
        table_footnotes_follow_terminal: bool,
        relax_terminal_table_footnote_fit: bool,
        queued_fresh_page: bool,
    ) {
        // A single-column page has one physical footnote lane. Measure that
        // lane through the same paragraph/control layout used by paint for
        // every input container. A format-specific footer reclaim must not
        // admit another note over an already accepted table fragment.
        let body_bottom_queue = st.col_count == 1;
        let note_ref = |note: &TableCellFootnote, fragment| FootnoteRef {
            column_index: 0,
            number: note.number,
            source: FootnoteSource::table_cell_path(para_idx, ctrl_idx, &note.cell_path),
            fragment,
        };
        let painted_height = |st: &TypesetState, candidate: Option<FootnoteRef>| {
            let mut refs = st
                .pages
                .last()
                .map(|page| page.footnotes.clone())
                .unwrap_or_default();
            if let Some(candidate) = candidate {
                refs.push(candidate);
            }
            layout_engine.estimate_footnote_area_height_with_metrics(
                &refs,
                paragraphs_all,
                styles,
                st.footnote_area_width(),
                st.footnote_separator_overhead,
                st.footnote_between_notes_margin,
            )
        };
        // [#8688] 글자처럼 취급하지 않는 표가 이 쪽에서 끝나면 호스트 문단의 글줄은 표 아래에
        // 저장된다. 그 줄도 이 쪽 본문이므로 각주 영역은 그 줄 바닥 아래에만 놓인다.
        // 심결제도 보고서 pi=943: 줄 위 803.9px + 줄 높이 16px. 한/글은 89만 이 쪽에 둔다.
        let host_line_bottom = |st: &TypesetState| {
            if !terminal_fragment || table.common.treat_as_char {
                return None;
            }
            let base = st.vpos_page_base?;
            let line = paragraphs_all.get(para_idx)?.line_segs.last()?;
            let top = crate::renderer::typeset::hwpunit_to_px(line.vertical_pos - base, self.dpi);
            ((top - st.current_height).abs() <= 0.5)
                .then(|| top + crate::renderer::typeset::hwpunit_to_px(line.line_height, self.dpi))
        };
        let note_fits = |st: &TypesetState,
                         note: &TableCellFootnote,
                         fragment: Option<FootnoteFragment>,
                         content_height: f64| {
            if body_bottom_queue {
                let projected = painted_height(st, Some(note_ref(note, fragment)));
                let physical_capacity = st.base_available_height()
                    - st.current_zone_y_offset
                    - st.current_bottom_fixed_exclusion;
                let flow_bottom = host_line_bottom(st)
                    .map_or(st.current_height, |bottom| bottom.max(st.current_height));
                return projected <= physical_capacity + 0.5
                    && flow_bottom + projected <= physical_capacity + 0.5;
            }
            let draw_separator = fragment.map(|f| f.draw_separator).unwrap_or(true);
            // `current_height`는 flow origin 기준이고 FootnoteArea는 page-body 기준으로
            // 내려온다. native HWP5 table fragment에서는 이 두 origin의 차이만큼 table
            // 하단이 separator에 먼저 닿는다. queue 대상에만 32px 물리 guard를 둬
            // 실제 표 bbox와 각주 separator가 겹치지 않게 한다. 일반 footnote 및 HWPX
            // 경로의 기존 pagination 계약은 변경하지 않는다.
            let table_footnote_overlap_guard = if relax_terminal_table_footnote_fit {
                // Table 25의 continuation 페이지는 PDF에서 표 하단과 각주선 사이가
                // 약 한 줄뿐이다. 기존 32px guard는 그 실측 간격보다 커 111번을
                // 다음 page로 잘못 넘겼다.
                12.0
            } else if st.profile.hwp5_stored_pagination_layout() {
                32.0
            } else {
                0.0
            };
            st.footnote_fragment_fits_current_page(
                content_height,
                draw_separator,
                table_footnote_overlap_guard,
            )
        };
        let add_note = |st: &mut TypesetState,
                        note: &TableCellFootnote,
                        fragment: Option<FootnoteFragment>,
                        content_height: f64| {
            st.record_current_footnote(FootnoteRef {
                column_index: 0,
                number: note.number,
                source: FootnoteSource::table_cell_path(para_idx, ctrl_idx, &note.cell_path),
                fragment,
            });
            let draw_separator = fragment
                .map(|fragment| fragment.draw_separator)
                .unwrap_or(true);
            st.add_footnote_fragment_height(content_height, draw_separator);
            if body_bottom_queue {
                let exact_height = painted_height(st, None);
                st.reserve_painted_footnote_area(exact_height);
            }
        };

        // HWP 저장 reset이 있는 table-cell 각주의 tail은 앞 fragment에서 이미 번호가
        // 출력됐으므로, 다음 table fragment page에서 순서상 가장 먼저 등록한다. tail이
        // 새 page의 첫 각주이고 뒤에 새 note가 이어지면 separator는 새 page에 한 번
        // 필요하다. (p66 note 77 → p67 note 78–85)
        if let Some(pending) = continuation.pending_table_footnote_fragment {
            let Some(note) = notes.get(pending.note_index) else {
                continuation.pending_table_footnote_fragment = None;
                return;
            };
            let Some(split) = note.fragment_split else {
                continuation.pending_table_footnote_fragment = None;
                return;
            };
            let mut tail = pending.fragment;
            if st.is_first_footnote_on_page && continuation.next_table_footnote < notes.len() {
                tail.draw_separator = true;
            }
            if !note_fits(st, note, Some(tail), split.suffix_height) {
                return;
            }
            add_note(st, note, Some(tail), split.suffix_height);
            continuation.pending_table_footnote_fragment = None;
        }

        while let Some(note) = notes.get(continuation.next_table_footnote) {
            // A content cut owns the marker before a page budget can own its
            // note. This is the same consumed CellUnit contract for HWP5 and
            // HWPX; container format does not allow future markers to enter
            // an earlier fragment's footnote lane. Keep source order so later
            // notes cannot overtake a marker that is still on a future page.
            if !terminal_fragment
                && !queued_fresh_page
                && !layout_engine.table_footnote_path_precedes_cut(
                    table,
                    styles,
                    &note.cell_path,
                    fragment_end_row,
                    end_cut,
                )
            {
                break;
            }
            // 조각이 다른 행의 중간에서 시작해도 이 표시를 온전히 소유할 수
            // 있다. 전체 조각의 intra-row 여부로 거절하지 않고, paint와 같은
            // CellUnit 컷 사이에 실제 표시가 소비됐는지 조회한다.
            let marker_owned_in_fragment = !queued_fresh_page
                && layout_engine.table_footnote_path_precedes_cut(
                    table,
                    styles,
                    &note.cell_path,
                    fragment_end_row,
                    end_cut,
                )
                && !layout_engine.table_footnote_path_precedes_cut(
                    table,
                    styles,
                    &note.cell_path,
                    fragment_start_row + usize::from(!fragment_start_cut.is_empty()),
                    fragment_start_cut,
                );
            // [#5966] `force_next_page` 는 "이 각주를 다음 물리 쪽에 두라"는 저장
            // 지시다. 큐 소진을 위해 **강제로 연 새 쪽**에서는 이미 충족됐으므로
            // 일반 fit 경로(원자 배치)로 보낸다 — 종전에는 이 단락이 원자 배치를
            // 차단했고, 마커 행이 현재 fragment 밖이면 분할 필터도 기각해 빈 새
            // 쪽에서 진행 불가(디버그 불변식 패닉, 1130000-202100008: note 0
            // h=90.1px 가 avail 876.9px 에 들어가는데도 정지).
            // 표 끝이 소유하는 각주는 표시의 원래 행이 앞 조각에 있어도
            // 이 terminal 영역이 본문을 소유한다. 새 쪽의 pending tail은 먼저 소비한다.
            let terminal_note_owned_here =
                terminal_fragment && table_footnotes_follow_terminal && !queued_fresh_page;
            let note_owned_here = marker_owned_in_fragment || terminal_note_owned_here;
            let force_source_page_split = note_owned_here
                && note.fragment_split.is_some_and(|split| {
                    split.force_next_page || terminal_note_owned_here
                            // 유효한 HWPX 각주 영역 재시작은 표시가 속한
                            // 중간 표 조각 쪽에 속한다. 전체 각주 높이가 수치 예산에
                            // 들어가더라도 저장된 물리 경계를
                            // 수용 공간만으로 없애지 않는다.
                            || (st.profile.hwpx_stored_layout()
                                && !terminal_fragment
                                && note.row >= fragment_start_row
                                && note.row < fragment_end_row)
                });
            if force_source_page_split || !note_fits(st, note, None, note.content_height) {
                // p728 note 77처럼 table cell 안의 stored vpos reset이 실제 footnote
                // page boundary를 명시하고, marker row가 지금 확정한 intermediate
                // fragment에 있을 때만 note를 line fragment로 나눈다. 단순 capacity
                // 부족, multi-column, marker가 다른 fragment인 경우는 종전의 원자
                // queue를 그대로 유지한다. 단, 첫 두 stored line의 `0 -> 0`은 source가
                // 명시한 다음 physical page이므로 terminal table에서도 보존한다
                // (p176 note 234).
                let split = note.fragment_split.filter(|split| {
                    (!terminal_fragment || split.force_next_page || terminal_note_owned_here)
                        && st.col_count == 1
                        && note_owned_here
                        && continuation.pending_table_footnote_fragment.is_none()
                        && (terminal_note_owned_here
                            || (note.row >= fragment_start_row && note.row < fragment_end_row))
                });
                let mut split_registered = false;
                if let Some(split) = split
                    .filter(|split| note_fits(st, note, Some(split.prefix), split.prefix_height))
                {
                    let note_index = continuation.next_table_footnote;
                    add_note(st, note, Some(split.prefix), split.prefix_height);
                    continuation.next_table_footnote += 1;
                    if terminal_fragment && split.force_next_page {
                        st.force_new_page();
                        add_note(st, note, Some(split.suffix), split.suffix_height);
                        // The accepted table belongs to the preceding page.
                        // Preserve this new page's cursor just as the caller
                        // does when it drains a pending suffix onto a fresh page.
                        st.request_vpos_reset_after_queued_footnote();
                    } else {
                        continuation.pending_table_footnote_fragment =
                            Some(PendingTableFootnoteFragment {
                                note_index,
                                fragment: split.suffix,
                            });
                    }
                    split_registered = true;
                }
                if continuation.pending_table_footnote_fragment.is_some()
                    || !split_registered
                    || !(terminal_fragment && force_source_page_split)
                {
                    break;
                }
                continue;
            }
            add_note(st, note, None, note.content_height);
            continuation.next_table_footnote += 1;
        }
    }

    /// 이 쪽의 각주에 `candidate` 를 더했을 때 paint 가 차지할 각주 영역의 높이.
    fn note_area_height_with(
        &self,
        st: &TypesetState,
        candidate: FootnoteRef,
        paragraphs: &[crate::model::paragraph::Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) -> f64 {
        let mut refs = st
            .pages
            .last()
            .map(|page| page.footnotes.clone())
            .unwrap_or_default();
        refs.push(candidate);
        crate::renderer::layout::LayoutEngine::new(self.dpi)
            .estimate_footnote_area_height_with_metrics(
                &refs,
                paragraphs,
                styles,
                st.footnote_area_width(),
                st.footnote_separator_overhead,
                st.footnote_between_notes_margin,
            )
    }

    /// 저장 줄이 없는 호스트에 글자처럼 놓인 표가 이 쪽에 통째로 들어갔으면 그 표의 아래끝
    /// (바깥 아래 여백 제외). 흐름이 표 뒤에 더한 글자 크기 줄간격을 그대로 되돌린다.
    fn unlined_tac_table_bottom(
        &self,
        st: &TypesetState,
        source: &FootnoteSource,
        paragraphs: &[crate::model::paragraph::Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) -> Option<f64> {
        let (FootnoteSource::TableCell {
            para_index,
            table_control_index,
            ..
        }
        | FootnoteSource::NestedTableCell {
            para_index,
            table_control_index,
            ..
        }) = source
        else {
            return None;
        };
        let Some(crate::renderer::pagination::PageItem::Table {
            para_index: placed_para,
            control_index: placed_control,
            ..
        }) = st.current_items.last()
        else {
            return None;
        };
        let para = paragraphs.get(*para_index)?;
        let crate::model::control::Control::Table(table) =
            para.controls.get(*table_control_index)?
        else {
            return None;
        };
        if (placed_para, placed_control) != (para_index, table_control_index)
            || !para.line_segs.is_empty()
            || !table.common.treat_as_char
        {
            return None;
        }
        let trailing_spacing =
            crate::renderer::height_measurer::no_ls_tac_table_host_trailing_spacing_px(
                para, styles, self.dpi,
            )?;
        Some(
            st.current_height
                - trailing_spacing
                - crate::renderer::typeset::hwpunit_to_px(
                    i32::from(table.outer_margin_bottom),
                    self.dpi,
                ),
        )
    }
}

/// 표 칸 각주 앵커 가운데 표 위끝에서 가장 가까운 것의 세로 위치(px).
///
/// 행 위치는 `row_heights`(조각 컷이 쓰는 행 높이)와 칸 간격 `cs` 로 쌓고, 행 안 위치는
/// 레이아웃의 문단 유닛 위치를 쓴다. 각주 앵커가 없거나 하나라도 위치를 잴 수 없으면
/// `None` 이다 — 첫 단위 이월 판정과 첫 조각 재맞춤(#2097 `FN_REFIT`)이 같은 값을 쓴다.
pub(in crate::renderer::typeset) fn first_table_footnote_anchor_offset(
    layout_engine: &crate::renderer::layout::LayoutEngine,
    table: &crate::model::table::Table,
    styles: &crate::renderer::typeset::ResolvedStyleSet,
    row_heights: &[f64],
    cs: f64,
) -> Option<f64> {
    let mut first: Option<f64> = None;
    for cell in &table.cells {
        for (cp_idx, cp) in cell.paragraphs.iter().enumerate() {
            if !cp
                .controls
                .iter()
                .any(|c| matches!(c, crate::model::control::Control::Footnote(_)))
            {
                continue;
            }
            let row = (cell.row as usize).min(row_heights.len().saturating_sub(1));
            let row_prefix: f64 = row_heights[..row].iter().map(|height| height + cs).sum();
            let offset = layout_engine.cell_para_unit_offset(cell, table, styles, cp_idx)?;
            first = Some(first.map_or(row_prefix + offset, |min| min.min(row_prefix + offset)));
        }
    }
    first
}
