//! 구역 문단 처리의 finish_paragraph_anchor_state 단계. 조건·예약·발행 순서를 유지한다.
use crate::renderer::typeset::{
    compute_body_wide_top_reserve_for_para, ComposedParagraph, Control, DeferredTableFlushPoint,
    Issue2424TypesetProfile, MeasuredTable, PageDef, PageItem, Paragraph, ResolvedStyleSet,
    TypesetEngine, TypesetState,
};
// 저장된 TAC 줄의 끝뿐 아니라 다음 원본 줄의 앞 간격도 같은 축에서
// 실제 수용 끝을 인증해야 한다. 단순 advance_end는 축 보존의 근거가 아니다.
fn stored_tac_successor_keeps_axis(
    host: &Paragraph,
    next: &Paragraph,
    placement: &crate::renderer::float_placement::InlineBoxPlacement,
    source_base: Option<i32>,
    next_spacing_before: f64,
    current_height: f64,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::LineSeg;
    use crate::renderer::hwpunit_to_px;
    let Some(base) = source_base else {
        return false;
    };
    let ([line], Some(successor)) = (host.line_segs.as_slice(), next.line_segs.first()) else {
        return false;
    };
    let ([Control::Table(table)], [Control::Table(next_table)]) =
        (host.controls.as_slice(), next.controls.as_slice())
    else {
        return false;
    };
    if !table.common.treat_as_char
        || !next_table.common.treat_as_char
        || table.caption.is_some()
        || !host.text.trim().is_empty()
        || !next.text.trim().is_empty()
        || [host, next].iter().any(|para| {
            para.stored_text_partition_is_dirty()
                || para.cell_format_vpos_dirty
                || para
                    .source_line_seg_vertical_pos
                    .as_ref()
                    .is_some_and(|source| {
                        source.first() != para.line_segs.first().map(|seg| &seg.vertical_pos)
                    })
        })
        || [line, successor]
            .iter()
            .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || seg.line_height <= 0)
        || successor.vertical_pos <= line.vertical_pos
        || i64::from(line.line_height)
            != i64::from(table.common.height)
                + i64::from(table.outer_margin_top)
                + i64::from(table.outer_margin_bottom)
        || !next_spacing_before.is_finite()
        || next_spacing_before < 0.0
    {
        return false;
    }
    let host_pen = hwpunit_to_px(line.vertical_pos.saturating_sub(base), dpi);
    let successor_flow =
        hwpunit_to_px(successor.vertical_pos.saturating_sub(base), dpi) - next_spacing_before;
    let epsilon = dpi / 7200.0;
    (host_pen - placement.y).abs() <= epsilon
        && placement.advance_end.is_some_and(|end| {
            (end - current_height).abs() <= epsilon && (successor_flow - end).abs() <= epsilon
        })
}

impl TypesetEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn finish_paragraph_anchor_state(
        &self,
        st: &mut TypesetState,
        composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        measured_tables: &[MeasuredTable],
        page_def: &PageDef,
        para_idx: usize,
        para: &Paragraph,
        paragraphs: &[Paragraph],
        has_table: bool,
        issue2424_ts_enabled: bool,
        issue2424_prof: &mut Issue2424TypesetProfile,
    ) {
        // [Task #1027 Stage D] 항목 배치 후 vpos 커서 prev/base 추적 (렌더러 정합).
        // 렌더러 build_single_column: 매 항목 후 prev_layout_para 갱신, 표/Shape/
        // PartialTable 배치 후 page/lazy base 무효화(LINE_SEG lh 가 개체 높이를
        // 반영 못 해 drift 유발 → 직후 paragraph 는 lazy 역산으로 재산출). 단단 전용.
        if st.col_count == 1 {
            // 단 첫 개체 줄과 같은 문단의 뒤 본문은 이전 쪽 continuation이 아니다.
            // 실제 수용한 첫 pen과 원본 줄이 같은 축을 인증할 때만 보존한다.
            let opening_host_frame = (!st.profile.session_edited()
                && st.profile.hwp5_stored_pagination_layout()
                && st.current_start_height == 0.0
                && !st.current_endnote_flow)
                .then(|| crate::renderer::composer::stored_tac_host_frame(para))
                .flatten()
                .filter(|frame| {
                    matches!(st.current_items.first(), Some(PageItem::Table {
                        para_index: owner, control_index,
                    }) if *owner == para_idx && *control_index == frame.control)
                        && st
                            .inline_placements
                            .get(&(para_idx, frame.control))
                            .is_some_and(|placement| placement.y.abs() <= self.dpi / 7200.0)
                });
            if opening_host_frame.is_some() {
                let origin = para.line_segs[0].vertical_pos;
                st.record_vpos_page_origin(Some(origin));
                st.record_vpos_lazy_origin(None);
                st.record_vpos_column_anchor(0.0);
                st.record_vpos_origin_provenance(true);
                st.record_stored_column_origin(Some((origin, 0.0)));
            }
            let first_continuation = !st.current_endnote_flow
                && matches!(st.current_items.first(),
                    Some(PageItem::PartialParagraph { para_index: owner, start_line, .. })
                        if *owner == para_idx && *start_line > 0)
                && matches!(st.current_items.last(),
                    Some(PageItem::PartialParagraph { para_index: owner, .. })
                        if *owner == para_idx);
            let current_origin_rewinds = st
                .vpos_prev_layout_para
                // A table may have emitted several new columns before this
                // paragraph is finalized. The preceding column's owner is
                // not a predecessor in the accepted continuation column.
                // Paint compares only the owners actually placed together.
                .filter(|previous| {
                    st.current_items
                        .iter()
                        .any(|item| item.para_index() == *previous)
                })
                .and_then(|previous| paragraphs.get(previous))
                .is_some_and(|previous| {
                    crate::renderer::height_cursor::paragraph_origin_rewinds(previous, para)
                });
            if st.reset_vpos_after_queued_table_footnote_page {
                // RowBreak 표가 남은 cell-footnote만 든 fresh page를 만든 경우,
                // 표 host의 저장 VPOS를 이 새 page 본문에 상속하면 빈 첫 문단도
                // 표 높이만큼 forward-snap 된다. 새 page cursor를 보존하고 다음
                // 본문 문단이 자체 stored VPOS에서 시작하게 한다.
                st.reset_vpos_cursor();
                st.acknowledge_queued_footnote_reset(false);
            } else if first_continuation {
                // paint의 첫 continuation은 앞 쪽의 문단을 이전 owner로
                // 이어받지 않는다. 첫 수용 줄의 저장 축은 별도로 보존한다.
                st.record_previous_layout_paragraph(None);
                st.record_vpos_page_origin(None);
                let seed = st.vpos_stored_column_origin.and_then(|(source, anchor)| {
                    source.checked_sub(crate::renderer::px_to_hwpunit(anchor, self.dpi))
                });
                st.record_vpos_lazy_origin(seed);
            } else if current_origin_rewinds {
                // Paint closes the preceding coordinate frame after this
                // owner. Apply the same transition before the next fit;
                // keeping the old page base here makes fit silently trim
                // advances that paint has already preserved.
                st.record_previous_layout_paragraph(None);
                st.record_vpos_page_origin(None);
                st.record_vpos_lazy_origin(None);
            } else {
                st.record_previous_layout_paragraph(Some(para_idx));
                // [#2243] 저장-앵커 사다리 dirty 태깅: 저장 lineseg 없는 문단(생성기
                // 누락)은 한글이 fresh 재계산으로 키울 수 있어, 그 뒤 기계 사다리
                // v0 로의 **역스냅**은 성장분을 뭉갠다 (36398599: p33~36 누락 구간
                // fresh +4320HU → 한글 4쪽 vs 역스냅 3쪽). dirty 이후 스냅은 전방만
                // 허용한다. 합성-앵커(전면 NO_LS 문서)는 자기정합이므로 무관.
                // 다음 원본 줄로 실제 소비를 확인한 경계는 줄 부재만으로 무효화하지 않는다.
                if st.vpos_page_base_stored
                    && !st.paragraph_origins.contains_key(&para_idx)
                    && paragraphs.get(para_idx).is_some_and(|p| {
                        p.line_segs.first().map_or(true, |s| {
                            s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                != 0
                        })
                    })
                {
                    st.mark_vpos_ladder_dirty();
                }
                let after_partial_table = matches!(
                    st.current_items.iter().rev().find(|item| {
                        !crate::renderer::float_placement::is_carried_picture_item(
                            item,
                            &st.paragraph_float_placements,
                        )
                    }),
                    Some(PageItem::PartialTable { .. })
                );
                st.record_previous_partial_table(after_partial_table);
                let last = st.current_items.last();
                if matches!(
                    last,
                    Some(
                        PageItem::Table { .. }
                            | PageItem::PartialTable { .. }
                            | PageItem::Shape { .. }
                    )
                ) {
                    // [#2243] 예외: 표 호스트의 **저장** lineseg lh 가 개체 높이를 온전히
                    // 포함(기계생성 결재문서: lh = 표 + outMargin)하면 저장 사다리가 표
                    // 라인을 관통해 연속이므로 base 를 유지한다. 무효화하면 후속 문단
                    // 스냅이 드리프트를 역산한 lazy base 로 고착 (36395325 p2 +10.7px,
                    // p4 +16.6px 팬텀 → sliver 쪽 +2). lh 가 개체를 못 담는 일반
                    // 케이스는 종전대로 무효화. HWPX(기계생성 결재문서 계열) 한정 —
                    // HWP5 native 는 종전 핀 보존 (issue_1418 2026_oss_rst 6쪽).
                    let host_line_covers_object = st.profile.hwpx_stored_layout()
                        // TAC placement closes the object-derived coordinate frame in
                        // paint. A tall saved line alone cannot keep that frame
                        // alive for subsequent paragraphs.
                        && matches!(last, Some(PageItem::Table { para_index, control_index })
                            if paragraphs.get(*para_index)
                                .and_then(|host| host.controls.get(*control_index))
                                .is_some_and(|control| matches!(control, Control::Table(table)
                                    if !table.common.treat_as_char)))
                        && para.line_segs.first().is_some_and(|s| {
                            s.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                == 0
                        })
                        && {
                            // lh 는 표 + outMargin×2 까지 담아야 사다리 연속이 보장된다
                            // (lh = 표높이만인 기계 사다리는 om 만큼 역스냅 과소 —
                            // 36398599 -1쪽 회귀 차단).
                            let max_tbl_h = para
                                .controls
                                .iter()
                                .filter_map(|c| match c {
                                    Control::Table(t) => Some(
                                        t.common.height as i64
                                            + t.outer_margin_top as i64
                                            + t.outer_margin_bottom as i64,
                                    ),
                                    _ => None,
                                })
                                .max()
                                .unwrap_or(i64::MAX);
                            para.line_segs
                                .iter()
                                .map(|s| s.line_height as i64)
                                .max()
                                .unwrap_or(0)
                                >= max_tbl_h
                        };
                    // 확정 인라인 끝점은 이미 간격을 소비한 현재 흐름과 연결돼 있다.
                    // 후처리에서 그 기준을 지우면 다음 lazy 역산이 같은 간격을 재가산한다.
                    // TAC의 advance_end만으로 다음 원본 축을 인증하지 않는다.
                    // 원본 외곽·수용 pen·다음 TAC의 앞 간격까지 같은 축으로 닫힐
                    // 때만 유지해 후속 paint에도 확정 inline placement를 전달한다.
                    let resolved_inline_end = match last {
                        Some(PageItem::Table {
                            para_index,
                            control_index,
                        }) => paragraphs.get(*para_index).is_some_and(|host| {
                            host.controls.get(*control_index).is_some_and(|control| {
                                let Control::Table(table) = control else {
                                    return false;
                                };
                                st.inline_placements
                                    .get(&(*para_index, *control_index))
                                    .is_some_and(|placement| {
                                        if !table.common.treat_as_char {
                                            return placement.advance_end.is_some_and(|end| {
                                                (end - st.current_height).abs() < 0.01
                                            });
                                        }
                                        !st.profile.session_edited()
                                            && paragraphs.get(*para_index + 1).is_some_and(|next| {
                                                let style_id = composed
                                                    .get(*para_index + 1)
                                                    .map_or(next.para_shape_id as usize, |para| {
                                                        para.para_style_id as usize
                                                    });
                                                let before = styles
                                                    .para_styles
                                                    .get(style_id)
                                                    .map_or(0.0, |style| style.spacing_before);
                                                stored_tac_successor_keeps_axis(
                                                    host,
                                                    next,
                                                    placement,
                                                    st.vpos_page_base.or(st.vpos_lazy_base),
                                                    before,
                                                    st.current_height,
                                                    self.dpi,
                                                )
                                            })
                                    })
                            })
                        }),
                        _ => false,
                    };
                    // 저장 컷으로 본문을 나눈 어울림 표는 마지막 글줄의 실제
                    // 흐름을 보존한다. 표 기하로 기준을 지워 후속 줄을 다시
                    // 역산하면 표 옆의 줄까지 표 하단으로 밀린다.
                    let resolved_stored_wrap_fragment = st.current_items.iter().any(|item| {
                        matches!(item, PageItem::PartialParagraph { para_index, start_line, .. }
                            if *para_index == para_idx && *start_line > 0)
                    }) && st.paragraph_float_placements.iter().any(|(&(owner, _), placement)| {
                        owner == para_idx
                            && placement.flow == crate::renderer::float_placement::ParagraphFloatFlow::Exclusion
                            && para.line_segs.last().is_some_and(|line| {
                                (crate::renderer::hwpunit_to_px(line.vertical_pos, self.dpi)
                                    - placement.anchor_y).abs() <= self.dpi / 7200.0
                            })
                    });
                    // 분할 생산자가 원본 셀의 저장 쪽 재시작으로 확정한 축이다.
                    // 이전 host의 누적 원점과 달리 새 쪽의 0 기준은 후속 줄도 공유한다.
                    let resolved_stored_page_frame = st.profile.hwpx_stored_layout()
                        && st.vpos_page_base_stored
                        && st.vpos_page_base == Some(0)
                        && matches!(last, Some(PageItem::PartialTable {
                            is_continuation: true, start_cut, ..
                        }) if start_cut.len() == 1 && start_cut[0] > 0);
                    // [#7552] 문단 기준 자리차지 표(비-TAC) 뒤에는 렌더(`layout.rs`
                    // `is_para_float_table`)처럼 쪽 저장 기준을 유지한다. 지우면 뒤 문단이 지연
                    // 경로로 가고, 빈 표 host 뒤 스냅을 막는 #2243 규칙 때문에 순차 흐름 오차가
                    // 표마다 쌓여 조판과 렌더가 갈린다(hwpspec 50쪽: 표 다섯 개 −57.8px, 렌더는
                    // 한/글 괘선과 일치).
                    let para_float_table = matches!(last, Some(PageItem::Table {
                        para_index,
                        control_index,
                    }) if paragraphs
                        .get(*para_index)
                        .and_then(|host| host.controls.get(*control_index))
                        .is_some_and(|control| matches!(control, Control::Table(t)
                            if !t.common.treat_as_char
                                && matches!(t.common.text_wrap, crate::model::shape::TextWrap::TopAndBottom)
                                && matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Para))));
                    // 저장 TAC의 수용 계획이 발행한 축을 paint와 같은 후처리에서 보존한다.
                    // 일반 표의 선언 높이만으로 축을 추측하지 않는다.
                    let accepted_tac_frame = match last {
                        Some(PageItem::Table {
                            para_index,
                            control_index,
                        }) => st
                            .inline_placements
                            .get(&(*para_index, *control_index))
                            .and_then(|placement| placement.stored_column_frame),
                        _ => None,
                    };
                    let opening_tac_origin = (st.current_start_height == 0.0
                        && !st.current_endnote_flow
                        && !st.profile.session_edited()
                        && (st.profile.hwp5_stored_pagination_layout()
                            || st.profile.hwpx_stored_layout())
                        && st.page_start_square_pictures.is_empty()
                        && st.page_start_stored_frames.is_empty())
                    .then(|| {
                        crate::renderer::float_placement::restarted_tac::accepted_column_origin(
                            &st.current_items,
                            &st.inline_placements,
                            paragraphs,
                            styles,
                            self.dpi,
                        )
                    })
                    .flatten()
                    .filter(|(owner, _)| *owner == para_idx);
                    if let Some((_, origin)) = opening_tac_origin {
                        // 옛 host vpos는 새 단에서 직전 본문 줄이 아니다.
                        st.record_previous_layout_paragraph(None);
                        st.record_vpos_page_origin(Some(origin));
                        st.record_vpos_lazy_origin(None);
                        st.record_stored_column_origin(Some((origin, 0.0)));
                    }
                    if para_float_table {
                        st.seed_whole_table_column_origin(para_idx, paragraphs, styles);
                    }
                    if let Some(frame) = accepted_tac_frame {
                        st.record_vpos_page_origin(Some(frame.source_origin_hu));
                        st.record_vpos_lazy_origin(None);
                        st.record_vpos_origin_provenance(true);
                        st.record_vpos_column_anchor(frame.column_anchor_y);
                        st.record_stored_column_origin(Some((
                            frame.source_origin_hu,
                            frame.column_anchor_y,
                        )));
                    }
                    if !host_line_covers_object
                        && !resolved_inline_end
                        && !resolved_stored_wrap_fragment
                        && !resolved_stored_page_frame
                        && !para_float_table
                        && opening_tac_origin.is_none()
                        && accepted_tac_frame.is_none()
                    {
                        st.record_vpos_page_origin(None);
                        st.record_vpos_lazy_origin(None);
                    }
                }
            }
        }

        // [Task #362] Square wrap 표 처리 후 wrap zone 활성화.
        // Paginator engine.rs:356-372 동일 시멘틱.
        // 후속 paragraph 가 동일 cs/sw 를 가지면 흡수.
        if has_table {
            {
                let is_wrap_around = para.controls.iter().any(|c| {
                    matches!(c, Control::Table(t)
                        if !t.common.treat_as_char
                            && matches!(t.common.text_wrap, crate::model::shape::TextWrap::Square))
                });
                if is_wrap_around {
                    // [Task #1745] 텍스트 혼합 anchor(첫 LINE_SEG 가 전폭 텍스트 줄)면
                    // anchor LINE_SEG 가 wrap 띠를 인코딩하지 않으므로 표 geometry 로
                    // 띠 (cs, sw) 를 도출해 후속 문단 매칭에 사용 (한글: 후속 문단을
                    // 표 옆 잔여 띠에 배치 — samples/task1745).
                    if let Some((strip_cs, strip_sw)) =
                        crate::renderer::stored_empty_square_successor_strip(
                            para,
                            paragraphs.get(para_idx + 1),
                            st.layout.column_width_hu(),
                        )
                        .or_else(|| {
                            crate::renderer::text_anchor_square_table_left_strip(
                                para,
                                paragraphs.get(para_idx + 1),
                            )
                        })
                        .or_else(|| crate::renderer::text_anchor_square_table_strip(para))
                        .or_else(|| {
                            crate::renderer::empty_host_square_table_left_strip(
                                para,
                                st.layout.column_width_hu(),
                            )
                        })
                    {
                        st.arm_control_wrap(strip_cs, strip_sw, para_idx, false);
                    } else {
                        let anchor_cs = para.line_segs.first().map(|s| s.column_start).unwrap_or(0);
                        let anchor_sw = para
                            .line_segs
                            .first()
                            .map(|s| s.segment_width as i32)
                            .unwrap_or(0);
                        // [#1956] anchor LINE_SEG 가 단 전체 폭이면(표가 본문 폭
                        // 이상 = 옆 공간 없음) 후속 전체 폭 문단들이 전부 오매칭
                        // 되므로 arming 하지 않는다. sw=0 은 기존 sw0_match 담당.
                        let col_w_hu = st.layout.column_width_hu();
                        let band_full_width = anchor_sw > 0 && (anchor_sw - col_w_hu).abs() < 3000;
                        // 줄 기록이 없어 단을 꽉 채운 표의 높이를 흐름에 통째로 예약했으면 옆자리가 없다.
                        // 띠를 열면 기록 없는 뒤 빈 문단을 표 옆 줄로 보고 높이를 버린다.
                        let whole_band_reserved = para.controls.iter().any(|control| {
                            matches!(control, Control::Table(table)
                                if crate::renderer::unstored_empty_square_table_host_geometry_px(
                                    para,
                                    table,
                                    crate::renderer::hwpunit_to_px(col_w_hu, self.dpi),
                                    styles,
                                    styles.para_styles.get(para.para_shape_id as usize),
                                    self.dpi,
                                )
                                .is_some())
                        });
                        if !band_full_width && !whole_band_reserved {
                            st.arm_control_wrap(anchor_cs, anchor_sw, para_idx, false);
                        }
                    }
                }
            }
        }
        if has_table {
            let issue2424_flush_started = issue2424_ts_enabled.then(std::time::Instant::now);
            self.flush_deferred_table_controls(
                st,
                paragraphs,
                composed,
                styles,
                measured_tables,
                DeferredTableFlushPoint::AfterTableParagraph(para_idx),
            );
            Issue2424TypesetProfile::add(
                &mut issue2424_prof.deferred_flush,
                issue2424_flush_started,
            );
            // [#1955] 글뒤로/글앞으로 비-TAC 표 anchor: 후행 빈 문단 흡수 arming.
            let has_behind_float_table = para.controls.iter().any(|c| {
                matches!(c, Control::Table(t)
                        if !t.common.treat_as_char
                            && matches!(t.common.text_wrap,
                                crate::model::shape::TextWrap::BehindText
                                    | crate::model::shape::TextWrap::InFrontOfText))
            });
            // [#4514] 흡수는 표가 fragment 로 흐름을 이미 소비한 앵커(#1955 원
            // 사례 — oversized [별표] 표)에만 정당하다. #703 Shape 단축(흐름 0)
            // 앵커에서 후행 빈 문단까지 흡수하면 저장 사다리의 갭(≈표 높이)이
            // 어느 쪽에도 계상되지 않아 후속 표가 위로 붕괴한다 (sample1-repro
            // 8쪽: 표 4개 최대 555.5px 겹침). shortcut 앵커는 arming 을 생략해
            // 필러가 자기 줄 높이만큼 정상 흐름으로 전진하게 둔다. 한 문단에
            // shortcut 표와 fragment 표가 공존하는 극단 케이스도 생략 쪽을
            // 택한다(공간 이중 계상보다 유실이 드묾).
            // A committed inline plan owns each physical row and its flow end.
            // Its overlay table has no fragmented body flow to compensate, so
            // following empty paragraphs must keep their own line advances.
            if has_behind_float_table
                && st.overlay_shape_shortcut_para != Some(para_idx)
                && !st.inline_flow_plans.contains_key(&para_idx)
            {
                st.arm_behind_float_absorption(Some(para_idx));
            }
        }
        // 비-TAC Picture/Shape Square wrap: engine.rs:380-397 동일 시멘틱.
        // 그림의 첫 lineseg cs가 0일 수 있어 any_seg_matches 허용 플래그 활성화.
        let issue2424_tail_started = issue2424_ts_enabled.then(std::time::Instant::now);
        self.typeset_no_table_paragraph_tail(
            st, page_def, para, paragraphs, composed, styles, para_idx, has_table,
        );
        Issue2424TypesetProfile::add(&mut issue2424_prof.para_tail, issue2424_tail_started);

        // Task #321: col 0 처리 중 body-wide TopAndBottom 표/도형이 발견되면
        // col 1+ advance 시 적용할 current_height 시작값을 미리 등록.
        // layout의 body_wide_reserved와 동일 조건으로 detect.
        if st.col_count > 1 && st.current_column == 0 && st.pending_body_wide_top_reserve == 0.0 {
            let mut reserve = compute_body_wide_top_reserve_for_para(para, &st.layout, self.dpi);
            if reserve > 0.0 {
                // The paint path reserves a stored full-width Square table
                // in the first column as well as every following column.
                // Its host's first line is already below the table, so that
                // band must participate in fitting that column exactly once.
                let mut stored_square = false;
                if st
                    .current_items
                    .iter()
                    .all(|item| item.para_index() == para_idx)
                {
                    // The saved zero-width host of a full-width top/bottom
                    // table has no separate writing row. Both columns must
                    // reserve the same outer frame used by paint.
                    if !st.profile.session_edited() {
                        if let Some((control_index, table, advance)) = para
                            .controls
                            .iter()
                            .enumerate()
                            .find_map(|(control_index, control)| match control {
                                Control::Table(table)
                                    if crate::renderer::hwpunit_to_px(
                                        table.common.width as i32,
                                        self.dpi,
                                    ) >= st.layout.body_area.width * 0.8 =>
                                {
                                    crate::renderer::layout::stored_leading_topbottom_advance(
                                        paragraphs, para_idx, table,
                                    )
                                    .map(|advance| (control_index, table, advance))
                                }
                                _ => None,
                            })
                        {
                            reserve = crate::renderer::hwpunit_to_px(advance, self.dpi);
                            st.align_flow_to(reserve);
                            let offset = crate::renderer::float_placement::signed_hwpunit(
                                table.common.vertical_offset,
                            );
                            if offset < 0 {
                                st.record_stored_paragraph_flow_end(para_idx, reserve);
                                use crate::renderer::float_placement::{
                                    ParagraphFloatFlow, ParagraphFloatPlacement,
                                };
                                st.record_paragraph_float_placement(
                                    (para_idx, control_index),
                                    ParagraphFloatPlacement {
                                        flow: ParagraphFloatFlow::EmptyHost,
                                        anchor_y: 0.0,
                                        stored_host_origin: Some(0.0),
                                        stored_successor_line_origin: Some(reserve),
                                        table_left: None,
                                        table_top: crate::renderer::hwpunit_to_px(
                                            offset + i32::from(table.outer_margin_top),
                                            self.dpi,
                                        ),
                                        occupied_bottom: reserve,
                                    },
                                );
                            }
                        }
                    }
                    let square_reserve = para
                        .controls
                        .iter()
                        .filter_map(|control| {
                            crate::renderer::float_placement::stored_square_top_band(
                                para,
                                control,
                                &st.layout.body_area,
                                self.dpi,
                            )
                        })
                        .map(|bottom| bottom - st.layout.body_area.y)
                        .fold(0.0, f64::max);
                    if square_reserve > 0.0 {
                        st.advance_flow_by(square_reserve);
                        stored_square = true;
                    }
                }
                st.reserve_body_wide_top(reserve, stored_square);
            }
        }
    }
}
