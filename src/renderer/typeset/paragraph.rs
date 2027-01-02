//! 문단 조판의 책임 경계.
//!
//! 구성된 줄 조회, 문단 구성 결과의 높이 조회, 저장 줄 간격 판정을 소유한다.
//! 문단 구성은 필요한 관측값을 읽고 결과만 반환한다.
//! fit 예산의 읽기 전용 계산은 fit에, 1회성 보정 소비는 state에 있다.
//! 줄 후보 계산은 scan, 그 뒤의 경계 보정은 split에 있다.
//! 진입 예산과 전체/넘침/빈 구성 결과 배치, 분할 진입·페이지 전환을 조정한다.
//! flow는 일반 문단의 최상위 순서를, controls::paragraph_flow는 표 소유 문단을 조정한다.
//! 강제 경계 후보의 우선순위와 전체 fit 선택·호환성 spill을 조정한다.
//! 하위 Query는 원본 IR이나 페이지 상태를 변경하지 않으며, 확정 조각 적용은 state가 맡는다.

pub(super) mod boundary;
mod columns;
mod content;
pub(super) use content::initialize_first_paragraph_origin;
pub(super) mod context;
pub(super) mod empty;
mod entry;
pub(super) mod fit;
mod float_tail;
pub(super) mod flow;
mod forced_boundary;
pub(super) use forced_boundary::prepare_forced_page_boundary;
pub(super) mod format;
pub(super) mod line_queries;
pub(super) mod metrics;
pub(super) mod overflow;
pub(super) mod placement;
pub(super) mod scan;
pub(super) mod spacing;
pub(super) mod split;
pub(super) mod split_entry;
pub(super) mod stored_lines;
mod whole_decision;
pub(super) mod whole_fit;
pub(super) use whole_decision::decide_whole_fit;

use super::{
    is_synthetic_line_seg, missing_lineseg_trailing_line_break,
    native_hwp5_existing_footnote_reset_boundary, native_hwp5_first_footnote_overlap_break_line,
    native_hwp5_text_reset_before_large_tac_topbottom_picture_break_line, page_item_vpos_base,
    para_has_non_whitespace_text, para_has_visible_text, para_is_treat_as_char_picture_only,
    preceding_stored_vpos, stored_body_reset_fragment_matches_current_flow, stored_vpos_rewinds,
    TypesetState,
};
use crate::model::paragraph::Paragraph;
use crate::renderer::hwpunit_to_px;
use crate::renderer::pagination::PageItem;
use crate::renderer::style_resolver::ResolvedStyleSet;
use metrics::FormattedParagraph;
use stored_lines::{next_boundary_reverts_spacing_trim, spacing_trim_restorable};

/// 단에 실제로 수용한 본문 줄을 각주 등록과 그리기가 같은 문자 컷으로 소비한다.
fn record_note_body_rows<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    fmt: &FormattedParagraph,
    storage: &S,
) -> Result<(), S::Error> {
    if let Some(composed) = fmt
        .computed_paragraph
        .as_ref()
        .filter(|rows| !rows.footnote_positions.is_empty())
    {
        st.record_computed_paragraph(para_idx, composed, storage)?;
    }
    Ok(())
}

/// 다단 fit은 단별 저장 줄 축에서 후행 간격을 별도로 계상한다.
/// 전역 본문 축이 없다는 이유만으로 그 간격을 다시 더하면 단이 조기에 닫힌다.
/// 실제 dirty 사다리·빈 float lane·후속 스냅 철회는 여전히 복원 불가로 소비한다.
/// Once a reduced Square frame has required physical reflow, an overlong
/// original column ladder cannot authorize dropping its trailing line gaps.
fn stored_column_source_exceeds_body(
    paragraphs: &[Paragraph],
    start: usize,
    body_height: f64,
    dpi: f64,
) -> bool {
    let body_end = crate::renderer::px_to_hwpunit(body_height, dpi);
    let mut previous = None;
    for (index, para) in paragraphs.iter().enumerate().skip(start) {
        if (index != start && para.column_type != crate::model::paragraph::ColumnBreakType::None)
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para.line_segs.is_empty()
        {
            return false;
        }
        for line in &para.line_segs {
            if super::is_synthetic_line_seg(line)
                || line.line_height <= 0
                || previous.is_some_and(|last| line.vertical_pos < last)
            {
                return false;
            }
            if line.vertical_pos.saturating_add(line.line_height) > body_end {
                return true;
            }
            previous = Some(line.vertical_pos);
        }
    }
    false
}

fn spacing_restoration_unavailable(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    para_idx: usize,
    dpi: f64,
) -> bool {
    st.vpos_ladder_dirty
        // The shared Square band shortened both physical columns. Stored
        // column resets in the old full-height frame cannot restore trimmed
        // line gaps during fitting; consume those gaps once in the flow.
        || (st.stored_square_section_flow && st.col_count > 1
            && (st.pending_body_wide_top_reserve > 0.0
                || stored_column_source_exceeds_body(paragraphs, para_idx, st.base_available_height(), dpi)))
        || (st.col_count == 1 && st.vpos_page_base.or(st.vpos_lazy_base).is_none())
        || !spacing_trim_restorable(paragraphs, para_idx)
        || next_boundary_reverts_spacing_trim(
            st.profile.hwpx_stored_layout() && !st.profile.hwp3_layout(),
            paragraphs,
            styles,
            para_idx,
            dpi,
        )
}

fn record_stored_column_top_spacing(
    st: &mut TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    fmt: &FormattedParagraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    match record_stored_column_top_spacing_with_storage(
        st,
        paragraphs,
        para_idx,
        fmt,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

fn record_stored_column_top_spacing_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    fmt: &FormattedParagraph,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<(), S::Error> {
    if !st.current_items.is_empty()
        || (st.current_height - st.current_start_height).abs() > dpi / 7200.0
        || st.current_start_height.abs() > dpi / 7200.0
        || st.current_endnote_flow
        || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || fmt.line_count() != paragraphs[para_idx].line_segs.len()
    {
        return Ok(());
    }
    // 편집으로 옮긴 문단의 저장 위치는 쪽 위 간격을 증언하지 않는다. 한/글은 쪽을 새로 여는 문단에도
    // 위 간격을 두므로 편집 중에는 그 간격을 바로 쓴다. 다시 연 화면은 저장한 위치에서 같은 값을 얻는다.
    // 줄 높이를 정하는 개체가 있는 문단은 편집 중에도 저장 줄이 간격을 증언할 때만 남긴다.
    let edited = (st.profile.session_edited() || paragraphs[para_idx].stored_flow_shifted)
        .then(|| {
            crate::renderer::float_placement::edited_column_top_spacing_before(
                &paragraphs[para_idx],
                fmt.spacing_before,
                dpi,
            )
        })
        .flatten();
    let spacing = edited.or_else(|| {
        crate::renderer::float_placement::stored_column_top_spacing_before(
            paragraphs,
            para_idx,
            fmt.spacing_before,
            styles,
            dpi,
        )
    });
    if let Some(before) = spacing {
        st.record_stored_column_top_spacing_with_storage(para_idx, before, storage)?;
    }
    Ok(())
}

/// 진입 fit에서 소비한 여백과 쪽 전환 뒤의 기본 여백을 구분한다.
/// 저장 앵커나 한 번만 적용하는 면제를 다음 쪽까지 이어받지 않는다.
#[derive(Clone, Copy)]
pub(super) struct SplitSafety {
    pub entry: f64,
    pub continuation: f64,
}

/// 진입 fit 판단 뒤의 줄 분할을 조정한다. 쪽 전환 후 후보를 다시 계산하며,
/// 전체 문단 재시도와 조각 배치 후 이월을 구분한다. 진입 시 고정한 기준 예산은 유지한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_split_paragraph(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    line_count: usize,
    base_available: f64,
    safety: SplitSafety,
    forced_page_break_line: Option<usize>,
    native_hwp5_existing_footnote_boundary: Option<
        super::notes::footnotes::boundary::NativeHwp5FootnoteBodyBoundary,
    >,
    current_page_vpos_base: Option<i32>,
    is_tac_picture_stack: bool,
    require_full_advance: bool,
    engine: &super::TypesetEngine,
) {
    match place_split_paragraph_with_storage(
        st,
        para_idx,
        para,
        fmt,
        paragraphs,
        styles,
        line_count,
        base_available,
        safety,
        forced_page_break_line,
        native_hwp5_existing_footnote_boundary,
        current_page_vpos_base,
        is_tac_picture_stack,
        require_full_advance,
        st.inline_flow_column().width,
        engine,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn place_split_paragraph_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    entry_line_count: usize,
    base_available: f64,
    safety: SplitSafety,
    forced_page_break_line: Option<usize>,
    native_hwp5_existing_footnote_boundary: Option<
        super::notes::footnotes::boundary::NativeHwp5FootnoteBodyBoundary,
    >,
    current_page_vpos_base: Option<i32>,
    is_tac_picture_stack: bool,
    require_full_advance: bool,
    mut formatted_width: f64,
    engine: &super::TypesetEngine,
    storage: &S,
) -> Result<(), S::Error> {
    let dpi = engine.dpi;
    let mut destination_format = None;
    // 목적지 단의 가용 폭으로 다시 조판하면 그 단에서 소비할 줄 수가 달라진다.
    let mut line_count = entry_line_count;
    // 줄 단위 분할 루프
    let mut cursor_line = st.take_prefilled_line_prefix(para_idx);
    let mut on_entry_page = true;
    let _: () = while cursor_line < line_count {
        let width = st.inline_flow_column().width;
        if cursor_line == 0 && width != formatted_width {
            destination_format =
                columns::refold_unplaced_note_host(para, engine, styles, width, storage)?;
            let destination = destination_format.as_ref();
            line_count = destination.map_or(entry_line_count, FormattedParagraph::line_count);
            flow::collect_own_line_notes(
                st,
                engine,
                para_idx,
                para,
                destination.unwrap_or(fmt),
                styles,
            );
            formatted_width = width;
        }
        let fmt = destination_format.as_ref().unwrap_or(fmt);
        let confirmed = spacing::confirmed_format(st, para_idx, fmt, paragraphs);
        let fmt = confirmed.as_ref().unwrap_or(fmt);
        let reserve = if on_entry_page {
            safety.entry
        } else {
            safety.continuation
        };
        let page_avail = if cursor_line == 0 || on_entry_page {
            // 저장 HWPX의 실제 FootnoteArea 경계를 진입 fit과 공유한다.
            // 여기서 별도 각주 높이와 40px 여백을 다시 빼면 물리적으로
            // 들어가는 본문 줄이 다음 쪽으로 밀린다. 다른 profile은 기존
            // 분할 예산을 유지한다.
            if st.current_footnote_body_bottom_reserved
                || (st.profile.hwpx_stored_layout()
                    && st.deferred_hwpx_note_body
                    && st.current_footnote_height > 0.0)
            {
                (st.available_height() - reserve - st.current_height).max(0.0)
            } else {
                (base_available
                    - reserve
                    - st.current_footnote_height
                    - st.current_height
                    - st.current_zone_y_offset)
                    .max(0.0)
            }
        } else {
            // 앞 쪽에서 넘어온 각주(쪽 전환 때 이 쪽 각주 영역에 먼저 놓인다)는
            // 이어받은 본문 줄보다 먼저 쪽 아래를 차지한다.
            (base_available - reserve - st.current_footnote_height).max(0.0)
        };

        let sp_b = if cursor_line == 0 {
            fmt.spacing_before
        } else {
            0.0
        };
        // 진입 fit의 실제 여백 또는 이월 뒤 기본 여백은 위 예산에서 한 번만 뺀다.
        let avail_for_lines = (page_avail - sp_b).max(0.0);

        // A continuation opens a new column whose source origin is selected
        // from its first item, just as paint selects the PartialParagraph slot.
        // The entry page's lazy origin must not leak into later fragments.
        let fragment_page_vpos_base = if on_entry_page {
            current_page_vpos_base
        } else {
            st.vpos_page_base
                .or(st.vpos_lazy_base)
                .or_else(|| {
                    st.current_items
                        .first()
                        .and_then(|item| page_item_vpos_base(item, paragraphs))
                })
                .or_else(|| {
                    para.line_segs
                        .get(cursor_line)
                        .map(|line| line.vertical_pos)
                })
        };
        if std::env::var("RHWP_DIAG_SPLIT_BUDGET").is_ok() {
            eprintln!(
                "DIAG_SPLIT_BUDGET pi={para_idx} page={} line={cursor_line} entry={on_entry_page} reserve={reserve} available={avail_for_lines} current={}",
                st.pages.len(), st.current_height,
            );
        }

        // 이어지는 쪽에서도 같은 문단의 다음 저장 reset 은 물리 쪽 경계다. 첫 조각과
        // 같은 원본·흐름 일치 근거(`stored_body_reset_fragment_matches_current_flow`)로
        // 확인한 다음 reset 만 이 조각의 경계로 쓴다(합성 `cont_reset_F20_L70_N4`: 23줄째와 59줄째 reset).
        let mut line_scan_page = st.paragraph_line_scan_page();
        line_scan_page.counts_lines_on_earlier_page =
            stored_lines::page_counts_lines_left_earlier(st, paragraphs, para_idx);
        // 앞 조각이 저장 reset 에서 끝났을 때(이 조각 첫 줄이 reset 줄)만 저장 사다리가 쪽
        // 경계로 확인된 것이다. 예산으로 끊긴 조각의 다음 쪽은 원본 쪽 소속이 다르다.
        let continuation_reset_line = (!on_entry_page
            && cursor_line > 0
            && para
                .line_segs
                .get(cursor_line)
                .is_some_and(|line| line.vertical_pos == 0)
            && para.line_segs[cursor_line - 1].vertical_pos > 0
            && !st.profile.session_edited()
            && para_has_visible_text(para)
            && fmt.line_heights.len() == para.line_segs.len())
        .then(|| {
            (cursor_line + 1..line_count).find(|&line| {
                para.line_segs[line].vertical_pos < para.line_segs[line - 1].vertical_pos
            })
        })
        .flatten()
        .filter(|&break_line| {
            scan::stored_body_reset_fragment_matches_current_flow(
                &line_scan_page,
                para,
                cursor_line,
                break_line,
                fragment_page_vpos_base.unwrap_or(0),
                0.0,
                dpi,
            )
        });
        let fragment_forced_break_line = forced_page_break_line
            .filter(|&line| line > cursor_line)
            .or(continuation_reset_line);

        // 전체 fit 판정과 같은 근거로, 넘침이 사라진 되감김은 뒤의 저장 경계 보정에서도 뺀다.
        let vanished_reset_line = stored_lines::vanished_reset_line(
            st,
            para_idx,
            para,
            fmt,
            paragraphs,
            cursor_line,
            st.current_height + page_avail,
            dpi,
        );
        let base_available_height = st.base_available_height();
        let hwp5_stored_pagination = st.profile.hwp5_stored_pagination_layout();
        let widow_orphan = para.controls.is_empty()
            && styles
                .para_styles
                .get(para.para_shape_id as usize)
                .is_some_and(|style| style.widow_orphan);
        let scan_with = |avail: f64, cap: Option<usize>| {
            let forced = match (fragment_forced_break_line, cap) {
                (Some(line), Some(cap)) => Some(line.min(cap)),
                (line, cap) => line.or(cap),
            };
            let scan::LineScanResult {
                end_line,
                cumulative,
                used_saved_tail_vpos_fit,
            } = scan::scan_lines(
                para,
                fmt,
                paragraphs,
                para_idx,
                cursor_line,
                line_count,
                avail,
                forced,
                native_hwp5_existing_footnote_boundary,
                fragment_page_vpos_base,
                vanished_reset_line,
                is_tac_picture_stack,
                &line_scan_page,
                dpi,
            );
            // 앞 표가 저장 쪽 경계를 지나갔고 현재 문단의 좌표가 조각 원점보다
            // 앞서면, 다음 표도 이미 지난 쪽 배치에 고정하지 않는다.
            // 이 조각이 저장된 쪽 끝을 넘겨 줄을 담았을 때도 같다(문서 #592 30쪽 문단 341: 둘째 줄 뒤에서
            // 되감기지만 셋째 줄까지 둔다).
            let shifted_past_anchor = st.flow_shifted_from_stored_pages.get()
                && (fragment_page_vpos_base
                    .zip(para.line_segs.first())
                    .is_some_and(|(base, first)| first.vertical_pos < base)
                    || para
                        .line_segs
                        .get(cursor_line..end_line)
                        .is_some_and(|lines| {
                            lines
                                .windows(2)
                                .any(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
                        }));
            let mut boundary = split::refine_split_boundary(
                para,
                fmt,
                paragraphs.get(para_idx + 1),
                cursor_line,
                line_count,
                avail,
                base_available_height,
                hwp5_stored_pagination,
                dpi,
                vanished_reset_line,
                shifted_past_anchor,
                split::SplitBoundary {
                    end_line,
                    cumulative,
                },
            );
            if std::env::var("RHWP_DIAG_SPLIT_BUDGET").is_ok() {
                eprintln!(
                    "DIAG_SPLIT_LINES pi={para_idx} scan={end_line} end={} avail={avail} forced={forced:?} shifted={} past={shifted_past_anchor}",
                    boundary.end_line,
                    st.flow_shifted_from_stored_pages.get(),
                );
            }
            if widow_orphan
                && forced.is_none()
                && boundary.end_line + 1 == line_count
                && boundary.end_line > cursor_line + 1
            {
                boundary.end_line -= 1;
                boundary.cumulative = fmt.line_advances_sum(cursor_line..boundary.end_line);
            }
            (boundary, used_saved_tail_vpos_fit)
        };
        // 이 조각의 앞 줄이 참조한 각주는 뒤 줄보다 먼저 쪽 아래를 차지한다.
        // 비용은 각주 참조 줄에서만 바뀌므로, 앞 k개 참조 줄의 각주를 넣은 예산마다
        // 끝 줄을 다음 참조 줄 바로 뒤까지로 제한해 훑고 가장 긴 유효 조각을 고른다.
        let mut pending_notes: Vec<_> = st
            .own_line_notes
            .iter()
            .filter(|note| {
                note.para_index == para_idx
                    && note.line >= cursor_line
                    && note.line < line_count
                    && !st
                        .line_registered_notes
                        .contains(&(para_idx, note.control_index))
            })
            .cloned()
            .collect();
        pending_notes.sort_by_key(|note| (note.line, note.number));
        let note_levels = st.own_line_note_levels(&pending_notes, |line| {
            avail_for_lines
                - fmt.line_advances_sum(cursor_line..line)
                - fmt.line_heights.get(line).copied().unwrap_or(0.0)
        });
        let mut fragment_avail = avail_for_lines;
        let (mut boundary, mut used_saved_tail_vpos_fit) = scan_with(fragment_avail, None);
        if !note_levels.is_empty() {
            let mut best: Option<(f64, split::SplitBoundary, bool)> = None;
            for level in 0..=note_levels.len() {
                let previous = level.checked_sub(1).map(|index| note_levels[index]);
                let cap = note_levels.get(level).map(|next| next.line + 1);
                let level_avail =
                    (avail_for_lines - previous.map_or(0.0, |previous| previous.cost)).max(0.0);
                let (candidate, used) = scan_with(level_avail, cap);
                let valid = previous.is_none_or(|previous| candidate.end_line >= previous.line + 2);
                if std::env::var_os("RHWP_DIAG_OWN_NOTES").is_some() {
                    eprintln!(
                        "DIAG_OWN_NOTES pi={para_idx} cursor={cursor_line} level={level} cap={cap:?} avail={level_avail:.1} end={} valid={valid}",
                        candidate.end_line
                    );
                }
                let reached_cap = cap.is_some_and(|cap| candidate.end_line >= cap);
                if valid
                    && best
                        .as_ref()
                        .is_none_or(|(_, kept, _)| candidate.end_line > kept.end_line)
                {
                    best = Some((level_avail, candidate, used));
                }
                if !reached_cap {
                    break;
                }
            }
            if let Some((level_avail, chosen, used)) = best {
                fragment_avail = level_avail;
                boundary = chosen;
                used_saved_tail_vpos_fit = used;
            }
        }
        let avail_for_lines = fragment_avail;
        let split::SplitBoundary {
            end_line,
            cumulative,
        } = boundary;
        // 본문 항목이 아직 없는 쪽을 앞 쪽에서 이어받은 각주가 채웠고, 그 각주만 없으면
        // 이 조각이 들어갈 자리라면 본문은 다음 쪽에서 시작한다(한/글 2020 Print #9014 2쪽).
        // 쪽마다 이어받은 각주 줄이 한 줄 이상 소비되므로 이월은 끝난다.
        let carried_notes_hold_body = st.current_items.is_empty()
            && st.current_footnote_height > 0.0
            && cumulative
                <= (st.base_available_height()
                    - reserve
                    - st.current_height
                    - st.current_zone_y_offset
                    - st.current_bottom_fixed_exclusion
                    - sp_b)
                    + 0.5;

        // Deferred stored frames are materialized only when the column is
        // flushed. Their occupied height still prevents a first body line
        // from being forced onto an effectively full page (#9094).
        let carried_frame_holds_body = st.current_items.is_empty()
            && !st.page_start_stored_frames.is_empty()
            && st.current_height > 0.0
            && cumulative <= st.base_available_height() - reserve - sp_b + 0.5;
        let Some(mut fragment) = placement::plan_fragment(
            fmt,
            para_idx,
            cursor_line,
            line_count,
            sp_b,
            avail_for_lines,
            split::SplitBoundary {
                end_line,
                cumulative,
            },
            used_saved_tail_vpos_fit,
            require_full_advance,
            &st.current_items,
            carried_notes_hold_body || carried_frame_holds_body,
        ) else {
            st.advance_column_or_new_page_with_storage(storage)?;
            if cursor_line == 0
                && try_absorb_empty_page_start_with_storage(
                    st, para_idx, para, paragraphs, storage,
                )?
            {
                return Ok(());
            }
            if cursor_line == 0 {
                // 첫 줄을 새 쪽으로 넘겼으면 그 쪽의 자기 개체 밴드로 시작을 다시 짚는다.
                st.register_own_page_anchored_topbottom_bands(para_idx, para);
                st.register_stored_later_host_page_anchored_bands(para_idx, paragraphs);
                st.apply_visible_float_exclusions_absorbing(
                    fit::exclusion_probe_height(fmt),
                    page_band_absorbed_spacing_before(st, para, fmt),
                    Some(para_idx),
                );
            }
            on_entry_page = false;
            continue;
        };
        if matches!(&fragment.item, PageItem::FullParagraph { .. }) {
            let _ = initialize_first_paragraph_origin(st, para_idx, paragraphs, styles, dpi);
        }
        if cursor_line == 0 {
            record_stored_column_top_spacing_with_storage(
                st, paragraphs, para_idx, fmt, styles, dpi, storage,
            )?;
            // 통째 fit 실패 뒤 새 단에서 전체 문단을 수용하는 재시도도
            // 같은 첫 줄 계약을 쓴다. 항목 이름이 FullParagraph여도
            // 이 경로는 place_fitted_paragraph를 통과하지 않는다.
            if st.starts_after_float_with_reserved_spacing(paragraphs, para_idx, sp_b, dpi) {
                st.record_float_pushed_line_spacing(para_idx, sp_b);
            }
        }
        content::record_first_fragment_origin(st, &fragment.item, paragraphs);
        if std::env::var("RHWP_DIAG_SPLIT_BUDGET").is_ok() {
            eprintln!(
                "DIAG_FRAGMENT_COMMIT pi={} current={} height={} content={:?} item={:?}",
                para_idx,
                st.current_height,
                fragment.height,
                fragment.content_height,
                fragment.item,
            );
        }
        if matches!(fragment.item, PageItem::FullParagraph { .. }) {
            if let Some(content_height) = fragment.content_height {
                st.record_paragraph_content_bottom_with_storage(
                    (para_idx, end_line),
                    content_height,
                    fragment.height,
                    fragment.last_line_spacing,
                    storage,
                )?;
            }
        }
        let mut tail = if cursor_line == 0 && end_line == 1 && end_line < line_count {
            float_tail::plan(st, para_idx, paragraphs, &fragment, styles, engine)
        } else {
            None
        };
        if let Some(tail) = &mut tail {
            tail.open(st, &mut fragment, storage)?;
        }
        let fragment_slack = fragment
            .content_height
            .map_or(0.0, |content| (fragment.height - content).max(0.0));
        record_note_body_rows(st, para_idx, fmt, storage)?;
        st.commit_split_paragraph_fragment_with_storage(fragment, storage)?;
        st.register_own_line_notes_with_storage(
            para_idx,
            cursor_line..end_line,
            fragment_slack,
            storage,
        )?;
        if continuation_reset_line == Some(end_line) {
            st.record_stored_reset_note_fragment_with_storage(para_idx, cursor_line, storage)?;
        }

        if end_line >= line_count {
            break;
        }

        // move: 나머지 줄 → 다음 단/페이지
        st.advance_column_or_new_page_with_storage(storage)?;
        if let Some(tail) = tail {
            tail.resume(st, storage)?;
        }
        cursor_line = end_line;
        on_entry_page = false;
    };
    Ok(())
}

/// 저장된 다음 문단의 쪽 되감김 앞 줄만 떠 있는 표 위 공간에 선행 배치한다.
/// 줄 끝 컷과 실제 문단 조각을 함께 생산해 다음 쪽에서 이미 소비한 줄을 다시 그리지 않는다.
/// `cut_at_bottom` 이면 한계를 넘는 줄 앞에서 끊고, 아니면 앞 줄이 모두 들어갈 때만 배치한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn plan_stored_float_text_prefix(
    host: &Paragraph,
    next: &Paragraph,
    fmt: &FormattedParagraph,
    next_idx: usize,
    float: crate::renderer::float_placement::ParagraphFloatPlacement,
    current_height: f64,
    cut_at_bottom: bool,
    dpi: f64,
) -> Option<placement::ParagraphFragment> {
    if !next.controls.is_empty()
        || next.column_type != crate::model::paragraph::ColumnBreakType::None
        || next.stored_text_partition_is_dirty()
        || next.cell_format_vpos_dirty
        || next.line_segs.len() != fmt.line_count()
        || next.line_segs.iter().any(|line| {
            is_synthetic_line_seg(line) || line.line_height <= 0 || line.vertical_pos < 0
        })
    {
        return None;
    }
    let base = host.line_segs.first()?.vertical_pos;
    let mut end_line = next
        .line_segs
        .windows(2)
        .position(|pair| pair[1].vertical_pos < pair[0].vertical_pos)?
        + 1;
    let first_top = float.anchor_y
        + hwpunit_to_px(next.line_segs.first()?.vertical_pos.checked_sub(base)?, dpi);
    // 현재 줄 구성의 원점과 저장 프레임이 같은 원본 정수 단위에 있어야 한다.
    // 실제 글줄 높이까지만 fit하며 마지막 줄 뒤 간격은 개체 위 빈 띠와 겹칠 수 있다.
    if (first_top - current_height - fmt.spacing_before).abs() > dpi / 7200.0 {
        return None;
    }
    let mut top = current_height + fmt.spacing_before;
    for (idx, line) in next.line_segs[..end_line].iter().enumerate() {
        let saved_top = float.anchor_y + hwpunit_to_px(line.vertical_pos.checked_sub(base)?, dpi);
        if (saved_top - top).abs() > dpi / 7200.0 {
            return None;
        }
        if top + fmt.line_heights[idx] > float.table_top {
            // 본문을 넘게 저장된 줄은 한/글 인쇄에서도 다음 조각의 몫이다.
            if !cut_at_bottom || idx == 0 {
                return None;
            }
            end_line = idx;
            break;
        }
        top += fmt.line_advance(idx);
    }
    placement::plan_fragment(
        fmt,
        next_idx,
        0,
        fmt.line_count(),
        fmt.spacing_before,
        (float.table_top - current_height - fmt.spacing_before).max(0.0),
        split::SplitBoundary {
            end_line,
            cumulative: fmt.line_advances_sum(0..end_line),
        },
        false,
        false,
        &[],
        false,
    )
}

/// 진입 fit을 통과한 전체 문단을 배치한다. 항목 순서 확정 뒤 흐름 메트릭을 계산한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_fitted_paragraph(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    trim_spacing_before_for_flow: bool,
    trimmed_sb_gate: f64,
    body_bottom_vpos: Option<i32>,
    dpi: f64,
) {
    match place_fitted_paragraph_with_storage(
        st,
        para_idx,
        para,
        fmt,
        paragraphs,
        styles,
        trim_spacing_before_for_flow,
        trimmed_sb_gate,
        body_bottom_vpos,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn place_fitted_paragraph_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    trim_spacing_before_for_flow: bool,
    trimmed_sb_gate: f64,
    body_bottom_vpos: Option<i32>,
    dpi: f64,
    storage: &S,
) -> Result<(), S::Error> {
    let confirmed = spacing::confirmed_format(st, para_idx, fmt, paragraphs);
    let fmt = confirmed.as_ref().unwrap_or(fmt);
    let defer_preceding_float =
        placement::defer_preceding_float(&st.current_items, paragraphs, para_idx, para);
    // [#8859] 표 위 틈을 채운 본문 뒤의 흐름은 표 아래에서 이어진다. 조판은 이 표를 host 줄
    // 바로 뒤에 예약했으므로(양수 오프셋 미가산), 실제 표 아래끝은 그 예약 끝보다
    // `오프셋 − host 줄 전진` 만큼 아래다. 틈의 본문이 그보다 짧으면 표 아래끝이 하한이다.
    let confirmed_gap_span = defer_preceding_float
        .then(|| placement::deferred_float_confirmed_span(st, paragraphs, para, dpi))
        .flatten();
    let deferred_float_floor = (defer_preceding_float && confirmed_gap_span.is_none())
        .then(|| placement::deferred_float_flow_floor(&st.current_items, paragraphs, para, dpi))
        .flatten()
        .map(|extra| st.current_height + extra);
    let split_float_spacing_before = match st.current_items.last() {
        _ if confirmed.is_some() => None,
        Some(PageItem::PartialTable {
            para_index,
            is_continuation: true,
            ..
        }) => paragraphs.get(*para_index).and_then(|host| {
            crate::renderer::float_placement::split_float_successor_spacing_before(
                host,
                para,
                st.current_start_height,
                fmt.spacing_before,
                st.current_height,
            )
            .or_else(|| {
                if !st.profile.hwpx_stored_layout()
                    || st.profile.session_edited()
                    || *para_index + 1 != para_idx
                {
                    return None;
                }
                crate::renderer::float_placement::split_hwpx_blank_successor_spacing(
                    host,
                    para,
                    paragraphs.get(para_idx + 1)?,
                    st.current_start_height,
                    (fmt.spacing_before, fmt.spacing_after),
                    st.current_height,
                    dpi,
                )
            })
        }),
        _ => None,
    };
    record_stored_column_top_spacing_with_storage(
        st, paragraphs, para_idx, fmt, styles, dpi, storage,
    )?;
    let after_float_with_reserved_spacing =
        st.starts_after_float_with_reserved_spacing(paragraphs, para_idx, fmt.spacing_before, dpi);
    record_note_body_rows(st, para_idx, fmt, storage)?;
    st.insert_fitted_paragraph_with_storage(para_idx, defer_preceding_float, storage)?;
    let stored_successor_flow =
        content::stored_successor_flow(st, para, fmt, paragraphs, styles, para_idx, dpi);
    if let Some(end) = stored_successor_flow.and_then(|flow| flow.paint_end) {
        st.record_stored_paragraph_flow_end_with_storage(para_idx, end, storage)?;
    }
    // [Task #391] 다단/단단 분기:
    //   - 단단 (col_count == 1): total_height (k-water-rfp p3 311px drift 차단, #359)
    //   - 다단 (col_count > 1): height_for_fit (exam_eng 8p 정상 단 채움 복원)
    // 다단에서는 layout 이 vpos 기반으로 항목을 단별로 stacking 하므로
    // typeset 누적 시 trailing_ls 인플레이션이 단을 조기 종료시킴.
    let stored_guide_advance = content::stored_overlay_guide_advance(st, fmt, paragraphs, para_idx);
    let advance = stored_successor_flow
        .map(|flow| flow.advance_end - st.current_height)
        .or(stored_guide_advance)
        .unwrap_or_else(|| {
            fmt.flow_advance_height(
                para,
                st.col_count,
                trim_spacing_before_for_flow,
                spacing_restoration_unavailable(st, paragraphs, styles, para_idx, dpi),
                st.vpos_page_base.is_none(),
            )
        });
    // 앞 단의 표 또는 표 뒤 글줄 다음에 새로 수용한 앞 간격이다. 이전 단의 저장 vpos를
    // 새 단의 원점으로 해석하거나 출력 단계의 상단 트림으로 버리지 않는다.
    // 흐름이 이미 이 간격을 포함하므로 다시 더하지 않고 확정값만 공유한다.
    if after_float_with_reserved_spacing
        && stored_successor_flow.is_none()
        && stored_guide_advance.is_none()
        && advance + dpi / 7200.0 >= fmt.total_height
    {
        st.record_float_pushed_line_spacing(para_idx, fmt.spacing_before);
    }
    // 분할 자리차지 표 조각이 앞 간격을 품었으면 흐름에서 그만큼 덜 전진하고, 출력에
    // 같은 확정 앞 간격을 넘긴다. 트림·저장 끝이 이미 정한 전진은 건드리지 않는다.
    let absorbed_spacing_before = split_float_spacing_before
        .filter(|_| {
            stored_successor_flow.is_none()
                && stored_guide_advance.is_none()
                && advance + 0.5 >= fmt.total_height
        })
        .map(|spacing| {
            st.record_float_pushed_line_spacing(para_idx, spacing);
            (fmt.spacing_before - spacing).max(0.0)
        })
        .unwrap_or(0.0);
    let advance = advance - absorbed_spacing_before;
    // 표 위 틈에 든 본문은 표 아래끝까지 이미 전진한 흐름을 더 밀지 않는다.
    let advance = confirmed_gap_span.map_or(advance, |(line_top, float_bottom)| {
        (line_top + advance).max(float_bottom) - st.current_height
    });
    if std::env::var("RHWP_DIAG_ADV").is_ok() {
        eprintln!(
            "DIAG_ADV pi={} adv={:.1} total={:.1} h4f={:.1} sb={:.1} sa={:.1} cur={:.1} columns={} page_base={:?} lazy_base={:?} dirty={} trim_before={} stored_successor={:?} stored_guide={:?}",
            para_idx,
            advance,
            fmt.total_height,
            fmt.height_for_fit,
            fmt.spacing_before,
            fmt.spacing_after,
            st.current_height,
            st.col_count,
            st.vpos_page_base,
            st.vpos_lazy_base,
            st.vpos_ladder_dirty,
            trim_spacing_before_for_flow,
            stored_successor_flow,
            stored_guide_advance,
        );
    }
    let trimmed_spacing_before =
        if stored_successor_flow.is_some() || stored_guide_advance.is_some() {
            0.0
        } else {
            trimmed_sb_gate
                * fmt.flow_trimmed_spacing_before(
                    para,
                    st.col_count,
                    trim_spacing_before_for_flow,
                    spacing_restoration_unavailable(st, paragraphs, styles, para_idx, dpi),
                    st.vpos_page_base.is_none(),
                )
        };
    // 다음 저장 표가 이 문단의 후행 간격을 사용할 수는 있어도
    // 실제 글줄 안으로 들어오면 안 된다. 수용에 쓴 구성 높이를 공유한다.
    if super::controls::stored_tac::text_controls_share_line(para)
        && fmt.line_count() > 0
        && (para_has_non_whitespace_text(para) || stored_guide_advance.is_none())
    {
        st.record_paragraph_content_bottom_with_storage(
            (para_idx, fmt.line_count()),
            stored_successor_flow.map_or_else(
                || {
                    content::stored_content_bottom(st, para, fmt, paragraphs, styles, dpi)
                        .map(|bottom| bottom - st.current_height)
                        .unwrap_or_else(|| {
                            fmt.line_content_height(
                                0..fmt.line_count(),
                                fmt.spacing_before - trimmed_spacing_before,
                            )
                        })
                },
                |flow| flow.content_bottom - st.current_height,
            ),
            advance,
            fmt.line_tail_spacing(fmt.line_count()),
            storage,
        )?;
        // 단일 텍스트 영역을 닫는 재조판 줄은 같은 확정 구성을 다음 배치에 전달한다.
        // 일반 본문의 재조판 선택을 바꾸지 않고, 실제 영역 전환에서만 꼬리 간격을 인증한다.
        let next_index = para_idx + 1;
        if st.col_count == 1
            && paragraphs.get(next_index).is_some_and(|next| {
                next.column_type == crate::model::paragraph::ColumnBreakType::MultiColumn
                    || next.controls.iter().any(|control| {
                        matches!(control, crate::model::control::Control::ColumnDef(_))
                    })
            })
            && crate::renderer::plain_text_column_zone(
                paragraphs,
                next_index,
                crate::renderer::declared_column_type_at(paragraphs, para_idx),
                styles,
            )
        {
            if let Some(composed) = fmt.computed_paragraph.as_ref() {
                st.record_computed_paragraph(para_idx, composed, storage)?;
            }
        }
    }
    st.apply_full_paragraph_flow(
        advance,
        if stored_successor_flow.is_some() {
            advance
        } else {
            fmt.total_height - absorbed_spacing_before
        },
        trimmed_spacing_before,
        body_bottom_vpos,
    );
    // 위의 KoPub 양쪽 정렬 재조판만 의도적으로 저장 줄 위치 관계를 무효화한다.
    // HWP3에서 변환한 HWPX를 포함한 다른 문서는 별도 이유로 조판 줄 수가 줄 수 있다.
    // 그 저장 높이를 모든 뒤 vpos에서 빼면
    // 내용이 물리 쪽 경계를 넘어 당겨진다.
    let compacted_kopub_justified = st.profile.hwpx_stored_layout()
        && para.controls.iter().any(|control| {
            matches!(control, crate::model::control::Control::Picture(picture)
                if picture.common.treat_as_char)
        })
        && styles
            .para_styles
            .get(para.para_shape_id as usize)
            .is_some_and(|style| style.alignment == crate::model::style::Alignment::Justify)
        && para.char_shapes.iter().any(|reference| {
            styles
                .char_styles
                .get(reference.char_shape_id as usize)
                .is_some_and(|style| {
                    style.font_families.iter().any(|face| {
                        face.contains("KoPub돋움체")
                            || face.contains("KoPub바탕체")
                            || face.to_lowercase().contains("kopub dotum")
                            || face.to_lowercase().contains("kopub batang")
                    })
                })
        });
    // 그리지 않는 번호의 거리까지 채워 줄이 줄어든 문단도 뒤 저장 위치에 옛 줄 수가 남아 있다
    // (문서 #652 21쪽: 다섯 줄 → 네 줄, 다음 문단 첫 줄이 그 한 줄 자리에 들어간다).
    let filled_empty_number = !st.profile.session_edited()
        && para.controls.is_empty()
        && crate::renderer::composer::has_empty_number(para);
    let _: () = if (compacted_kopub_justified || filled_empty_number)
        && para.line_segs.len() > fmt.line_heights.len()
        && para
            .line_segs
            .iter()
            .all(|seg| !super::is_synthetic_line_seg(seg))
    {
        let stored_lines_height: f64 = para
            .line_segs
            .iter()
            .map(|seg| hwpunit_to_px(seg.line_height.saturating_add(seg.line_spacing), dpi))
            .sum();
        let compacted_lines_height = fmt.line_advances_sum(0..fmt.line_heights.len());
        st.record_compacted_stored_rows(stored_lines_height - compacted_lines_height);
    };
    if let Some(floor) = deferred_float_floor.filter(|floor| *floor > st.current_height) {
        st.align_flow_to(floor);
    }
    Ok(())
}

/// 일반 fit 실패 뒤 atomic → tail 순서로 시도한다. 성공 시 호출자는 즉시 반환한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn try_place_overflow_paragraph(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    trim_spacing_before_for_flow: bool,
    body_bottom_vpos: Option<i32>,
    available: f64,
    forced_page_break_line: Option<usize>,
    stored_page_boundary_break: bool,
    current_page_vpos_base: Option<i32>,
    dpi: f64,
) -> bool {
    match try_place_overflow_paragraph_with_storage(
        st,
        para_idx,
        para,
        fmt,
        paragraphs,
        styles,
        trim_spacing_before_for_flow,
        body_bottom_vpos,
        available,
        forced_page_break_line,
        stored_page_boundary_break,
        current_page_vpos_base,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn try_place_overflow_paragraph_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    trim_spacing_before_for_flow: bool,
    body_bottom_vpos: Option<i32>,
    available: f64,
    forced_page_break_line: Option<usize>,
    stored_page_boundary_break: bool,
    current_page_vpos_base: Option<i32>,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    let confirmed = spacing::confirmed_format(st, para_idx, fmt, paragraphs);
    let fmt = confirmed.as_ref().unwrap_or(fmt);
    let page = st.paragraph_overflow_page(current_page_vpos_base);
    if overflow::atomic_overflow_fits(
        para,
        fmt,
        paragraphs,
        para_idx,
        &page,
        available,
        stored_page_boundary_break,
        dpi,
    ) {
        st.begin_atomic_overflow_paragraph_with_storage(para_idx, storage)?;
        let stored_flow =
            content::stored_successor_flow(st, para, fmt, paragraphs, styles, para_idx, dpi);
        if let Some(end) = stored_flow.and_then(|flow| flow.paint_end) {
            st.record_stored_paragraph_flow_end_with_storage(para_idx, end, storage)?;
        }
        let advance = stored_flow.map_or_else(
            || {
                fmt.flow_advance_height(
                    para,
                    st.col_count,
                    trim_spacing_before_for_flow,
                    spacing_restoration_unavailable(st, paragraphs, styles, para_idx, dpi),
                    false,
                )
            },
            |flow| flow.advance_end - st.current_height,
        );
        st.advance_atomic_overflow_paragraph(
            advance,
            if stored_flow.is_some() {
                advance
            } else {
                fmt.total_height
            },
            body_bottom_vpos,
        );
        return Ok(true);
    }
    let tail_allowance = overflow::tail_overflow_candidate(
        para,
        fmt,
        paragraphs,
        para_idx,
        &page,
        forced_page_break_line,
        dpi,
    );
    if tail_allowance.allowed {
        let first_line_advance = fmt.line_advance(0);
        // 다음 문단이 어차피 쪽나누기로 페이지를 끝내므로, 다음 페이지 layout clamp 를
        // 막으려던 LAYOUT_DRIFT_SAFETY_PX(현재 페이지 한정) 여유는 이 경우 의미가 없다.
        // 따라서 safety 를 뺀 `available` 이 아니라 진짜 본문 하단(각주/존 차감 포함)인
        // available_height() 를 기준으로 초과량을 잰다.
        let true_available = st.available_height();
        // 초과량이 한 줄 미만(폰트 drift)일 때만 통째 배치.
        // (full-place 체크를 이미 통과 못 했으므로 overflow > -safety. 진짜 본문 하단
        //  기준으로 한 줄 미만 초과면 마지막 줄 spill 대신 통째 배치.)
        let overflow = st.current_height + fmt.height_for_fit - true_available;
        // [#7429] 문서 근거 없는 잉크 없는 꼬리는 줄이 **온전히** 들어가야 한다 — 한/글은
        // +100 HWPUNIT(1.3px)만 넘쳐도 다음 쪽으로 넘긴다. drift 안전마진을 뺀 `available`
        // 대신 진짜 본문 하단으로 재는 것은 그대로 두어, 줄이 들어가는 빈 꼬리는 마진 때문에
        // 밀리지 않는다.
        let within_limit = if tail_allowance.requires_whole_line {
            overflow <= 0.0
        } else {
            // 글자 있는 마지막 줄의 시작점도 본문 안에 있어야 한다. 줄간격을
            // 포함한 한 걸음보다 초과량이 작아도 새 줄 전체가 밖에서 시작할 수
            // 있다. 그 줄은 글꼴 잉크의 미세한 spill이 아니라 다음 쪽 소속이다.
            // 잉크 없는 꼬리의 별도 저장 경계 계약은 유지한다.
            let last_line_starts_inside = para.text.trim().is_empty()
                || fmt.line_count().checked_sub(1).is_some_and(|last| {
                    st.current_height + fmt.spacing_before + fmt.line_advances_sum(0..last)
                        < true_available
                });
            overflow < first_line_advance && last_line_starts_inside
        };
        if within_limit {
            st.commit_tail_overflow_paragraph_with_storage(
                para_idx,
                fmt.total_height,
                body_bottom_vpos,
                storage,
            )?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// 일반 fit/넘침 허용 실패 뒤 빈 구성 결과 또는 분할 진입을 조정한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_after_failed_fit(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    trim_spacing_before_for_flow: bool,
    trimmed_sb_gate: f64,
    body_bottom_vpos: Option<i32>,
    available: f64,
    require_full_advance: bool,
    mut safety: SplitSafety,
    stored_vpos_rewind_break: bool,
    stored_vpos_rewind_overflow_break: bool,
    forced_page_break_line: Option<usize>,
    native_hwp5_existing_footnote_boundary: Option<
        super::notes::footnotes::boundary::NativeHwp5FootnoteBodyBoundary,
    >,
    current_page_vpos_base: Option<i32>,
    engine: &super::TypesetEngine,
) {
    match place_after_failed_fit_with_storage(
        st,
        para_idx,
        para,
        fmt,
        paragraphs,
        styles,
        trim_spacing_before_for_flow,
        trimmed_sb_gate,
        body_bottom_vpos,
        available,
        require_full_advance,
        safety,
        stored_vpos_rewind_break,
        stored_vpos_rewind_overflow_break,
        forced_page_break_line,
        native_hwp5_existing_footnote_boundary,
        current_page_vpos_base,
        engine,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn place_after_failed_fit_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    styles: &ResolvedStyleSet,
    trim_spacing_before_for_flow: bool,
    trimmed_sb_gate: f64,
    body_bottom_vpos: Option<i32>,
    available: f64,
    require_full_advance: bool,
    mut safety: SplitSafety,
    stored_vpos_rewind_break: bool,
    stored_vpos_rewind_overflow_break: bool,
    forced_page_break_line: Option<usize>,
    native_hwp5_existing_footnote_boundary: Option<
        super::notes::footnotes::boundary::NativeHwp5FootnoteBodyBoundary,
    >,
    current_page_vpos_base: Option<i32>,
    engine: &super::TypesetEngine,
    storage: &S,
) -> Result<(), S::Error> {
    let dpi = engine.dpi;
    let formatted_width = st.inline_flow_column().width;
    let original_fmt = fmt;
    let confirmed = spacing::confirmed_format(st, para_idx, fmt, paragraphs);
    let fmt = confirmed.as_ref().unwrap_or(fmt);
    // split: 줄 단위 분할
    let line_count = fmt.line_heights.len();
    // [#2004] tac(글자처럼) 전면 그림이 줄마다 하나씩 쌓인 "이미지 스택" 문단은 저장
    // LINE_SEG 가 각 줄 vpos=0(각자 쪽 상단)으로 인코딩되어, 아래 hwp_authoritative
    // (다음 줄 vpos==0 이고 현재 줄 bottom 이 본문 안이면 현재 쪽 유지) 가 모든 줄을 한
    // 쪽에 쌓아 버린다. 이 문단만 hwp_authoritative 를 끄고 줄별 fit 분할(쪽당 1장)로
    // 되돌린다. 게이트는 formatter 의 stacked_tac_picture_heights 와 동일 의미.
    let tac_picture_only_para = para_is_treat_as_char_picture_only(para);
    let is_tac_picture_stack = tac_picture_only_para
        && line_count >= 2
        && fmt
            .line_heights
            .iter()
            .all(|h| *h > st.base_available_height() * 0.5);
    if line_count == 0 {
        st.begin_empty_line_paragraph_with_storage(para_idx, storage)?;
        // [Task #391] 다단/단단 분기:
        //   - 단단 (col_count == 1): total_height (k-water-rfp p3 311px drift 차단, #359)
        //   - 다단 (col_count > 1): height_for_fit (exam_eng 8p 정상 단 채움 복원)
        // 다단에서는 layout 이 vpos 기반으로 항목을 단별로 stacking 하므로
        // typeset 누적 시 trailing_ls 인플레이션이 단을 조기 종료시킴.
        let advance = fmt.flow_advance_height(
            para,
            st.col_count,
            trim_spacing_before_for_flow,
            spacing_restoration_unavailable(st, paragraphs, styles, para_idx, dpi),
            false,
        );
        let trimmed_spacing_before = trimmed_sb_gate
            * fmt.flow_trimmed_spacing_before(
                para,
                st.col_count,
                trim_spacing_before_for_flow,
                spacing_restoration_unavailable(st, paragraphs, styles, para_idx, dpi),
                false,
            );
        st.apply_full_paragraph_flow(
            advance,
            fmt.total_height,
            trimmed_spacing_before,
            body_bottom_vpos,
        );
        return Ok(());
    }

    let base_available = st.base_available_height();

    let entry_fit = split_entry::inspect_entry(
        para,
        fmt,
        paragraphs,
        styles,
        para_idx,
        line_count,
        available,
        &st.paragraph_split_entry_page(),
        stored_lines::stored_frame_prefix_consumed_before_page(st, paragraphs, para_idx, styles),
        dpi,
    );
    if entry_fit.hangul2024_split_refit && !para_has_visible_text(para) && para.controls.is_empty()
    {
        st.mark_blank_paragraph_spill(para_idx);
    }
    if split_entry::should_advance(
        para,
        &entry_fit,
        available,
        stored_vpos_rewind_break,
        stored_vpos_rewind_overflow_break,
        &st.paragraph_split_entry_page(),
        dpi,
    ) {
        if entry_fit.empty_zone_first_line_overflows {
            // 부분 쪽의 어느 단에도 첫 줄이 들어가지 않으면 다음 쪽에서 시작한다.
            let opening_zone = st.current_column == 0;
            let opening_spacing = st.current_zone_design_spacing_px / 2.0;
            st.force_new_page_with_storage(storage)?;
            if opening_zone {
                st.align_zone_origin(opening_spacing);
                st.restart_zone_columns();
            }
        } else {
            st.advance_column_or_new_page_with_storage(storage)?;
        }
        if try_absorb_empty_page_start_with_storage(st, para_idx, para, paragraphs, storage)? {
            return Ok(());
        }
        // 새 쪽에서도 자기 쪽·종이 기준 자리차지 개체의 밴드가 첫 줄을 민다. 넘기기 전 판정은
        // 떠나는 쪽 흐름 위치로 했으므로 새 쪽 시작에서 다시 짚는다(6500000-201700118 부록
        // 271쪽: 앵커 빈 문단 저장 vpos 57964 = 그림 밴드 아래끝).
        st.register_own_page_anchored_topbottom_bands(para_idx, para);
        st.register_stored_later_host_page_anchored_bands(para_idx, paragraphs);
        st.apply_visible_float_exclusions_absorbing(
            fit::exclusion_probe_height(fmt),
            page_band_absorbed_spacing_before(st, para, fmt),
            Some(para_idx),
        );
        safety.entry = safety.continuation;
    }

    place_split_paragraph_with_storage(
        st,
        para_idx,
        para,
        original_fmt,
        paragraphs,
        styles,
        line_count,
        base_available,
        safety,
        forced_page_break_line,
        native_hwp5_existing_footnote_boundary,
        current_page_vpos_base,
        is_tac_picture_stack,
        require_full_advance,
        formatted_width,
        engine,
        storage,
    )?;

    Ok(())
}

/// 띠 아래로 보낸 첫 줄이 띠 안에서 흡수하는 앞 간격. fit 예산과 쪽 넘김 뒤 재판정이
/// 같은 조건을 쓴다.
fn page_band_absorbed_spacing_before(
    st: &TypesetState,
    para: &Paragraph,
    fmt: &FormattedParagraph,
) -> f64 {
    if st.profile.hwp5_stored_pagination_layout()
        || crate::renderer::para_has_no_stored_line_segs(para)
    {
        fmt.spacing_before.max(0.0)
    } else {
        0.0
    }
}

/// 문단 진입 조정과 1회성 fit 예산 소비 결과. 실제 분할 경계는 이후에 계산한다.
pub(super) struct FitBudget {
    pub strict_after_empty_host_float: bool,
    pub layout_drift_safety_px: f64,
    pub split_safety: SplitSafety,
    pub prev_is_partial_table: bool,
    pub available: f64,
}

/// 저장 꼬리 → 진단 → 편집 그림 이월 → 보정 소비 → float 배제 → 예산 순서를 보존한다.
pub(super) fn prepare_fit_budget(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    session_edited: bool,
    dpi: f64,
) -> FitBudget {
    match prepare_fit_budget_with_storage(
        st,
        para_idx,
        para,
        fmt,
        paragraphs,
        session_edited,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn prepare_fit_budget_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    paragraphs: &[Paragraph],
    session_edited: bool,
    dpi: f64,
    storage: &S,
) -> Result<FitBudget, S::Error> {
    if entry::stored_tail_fills_page(
        para_idx,
        para,
        paragraphs,
        st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout(),
        st.current_height,
        crate::renderer::pagination::continued_opening_line_origin_hu(
            &st.current_items,
            paragraphs,
        ),
        dpi,
        || st.available_height(),
    ) {
        st.fill_paragraph_entry_page_tail();
    }

    // 표 편집으로 함께 옮긴 저장 줄은 앞 문단 뒤의 실제 간격도 보존한다.
    // paint가 그 원점을 쓰므로 fit도 같은 단 좌표에서 검사한다.
    if para.stored_flow_shifted
        && st.col_count == 1
        && !st.vpos_ladder_dirty
        && st.current_zone_y_offset == 0.0
        && para.controls.is_empty()
        && para.column_type == crate::model::paragraph::ColumnBreakType::None
        && matches!(st.current_items.last(), Some(crate::renderer::pagination::PageItem::FullParagraph { para_index })
             if *para_index + 1 == para_idx && paragraphs[*para_index].stored_flow_shifted)
    {
        // 쪽 원점은 그 원점을 잡은 높이에서, 뒤늦게 구한 원점은 단 위에서 잰다.
        let axis = st
            .vpos_page_base
            .map(|base| (base, st.vpos_col_anchor))
            .or_else(|| st.vpos_lazy_base.map(|base| (base, 0.0)));
        if let (Some((base, anchor)), [line]) = (axis, para.line_segs.as_slice()) {
            // 저장 줄 위치에는 문단 위 간격이 들어 있고, 그 간격은 문단을 놓을 때 더한다.
            let origin = anchor + hwpunit_to_px(line.vertical_pos.saturating_sub(base), dpi)
                - fmt.spacing_before;
            if !super::is_synthetic_line_seg(line) && origin > st.current_height {
                st.align_flow_to(origin);
            }
        }
    }
    // [#2243 진단] 문단 진입 시 누적 높이 — 항목별 실소비 델타 추적용. 동작 불변.
    if std::env::var("RHWP_DIAG_FLOW").is_ok() {
        eprintln!(
            "DIAG_FLOW pi={} cur_h={:.1} page={} items={} ct={:?} col={} start={} anchor={} page_base={:?} lazy_base={:?} stored={} dirty={} first={:?}",
            para_idx,
            st.current_height,
            st.pages.len(),
            st.current_items.len(),
            para.column_type,
            st.current_column,
            st.current_start_height,
            st.vpos_col_anchor,
            st.vpos_page_base,
            st.vpos_lazy_base,
            st.vpos_page_base_stored,
            st.vpos_ladder_dirty,
            st.current_items.first(),
        );
        eprintln!(
            "DIAG_FLOW_METRICS pi={} heights={:?} spacings={:?} total={} fit={} before={} after={}",
            para_idx,
            fmt.line_heights,
            fmt.line_spacings,
            fmt.total_height,
            fmt.height_for_fit,
            fmt.spacing_before,
            fmt.spacing_after,
        );
    }

    if entry::edited_picture_requires_transition(
        para,
        fmt,
        session_edited,
        !st.current_items.is_empty(),
        st.current_height,
        dpi,
        || st.available_height(),
        |control| {
            st.col_count == 1
                && st
                    .restricted_object_host_top(para_idx, para, st.current_height, dpi)
                    .and_then(|host_top| {
                        crate::renderer::float_placement::overflow_para_object_next_page_placement(
                            control,
                            host_top,
                            false,
                            st.available_height(),
                            dpi,
                        )
                    })
                    .is_some()
        },
    ) {
        st.advance_column_or_new_page_with_storage(storage)?;
    }

    let strict_after_empty_host_float = st.take_strict_paragraph_fit(para);
    // 같은 재조판 글줄 상자를 fit과 배치가 소비하면 별도 drift를 예약하지 않는다.
    // 개체의 명시적 점유·각주·float 배제는 아래 실제 예산에서 계속 차감한다.
    let layout_drift_safety_px = if fmt.exact_reflow_text_box && !strict_after_empty_host_float {
        0.0
    } else {
        fit::paragraph_layout_drift_safety_px(paragraphs, para)
    };
    let prev_is_partial_table =
        matches!(st.current_items.last(), Some(PageItem::PartialTable { .. }));
    let safety = st.take_paragraph_safety_margin(
        strict_after_empty_host_float,
        prev_is_partial_table,
        layout_drift_safety_px,
    );
    // 한글은 아래끝이 본문 끝과 꼭 같은 줄을 다음 쪽에 둔다(#9704). 저장된 쪽 시작이 있으면 그
    // 기록을 따르고, 편집으로 옮긴 문단에는 기록이 없으므로 여기서 가른다. 1 HWPUNIT라도
    // 남으면 들어간다.
    let touching_bottom = if para.stored_flow_shifted {
        dpi / 14400.0
    } else {
        0.0
    };
    let safety = safety.max(touching_bottom);
    let layout_drift_safety_px = layout_drift_safety_px.max(touching_bottom);
    let exclusion_probe_height = fit::exclusion_probe_height(fmt);
    // [#7687] 띠 아래로 보낸 첫 줄은 앞 간격을 띠 안에서 흡수한다 — 저장 사다리가 있는 HWP5
    // (#6761 90/90)와 저장 줄이 없어 재조판하는 문단(합성 H6 정본). 저장 줄이 있는 HWPX 는
    // 생성기별로 갈려 종전(미흡수)을 유지한다. 배치 `band_absorbed_spacing_before` 와 같은 조건.
    let absorbed_spacing_before = page_band_absorbed_spacing_before(st, para, fmt);
    st.register_own_page_anchored_topbottom_bands(para_idx, para);
    st.register_stored_later_host_page_anchored_bands(para_idx, paragraphs);
    let before_bands = st.current_height;
    st.apply_visible_float_exclusions_absorbing(
        exclusion_probe_height,
        absorbed_spacing_before,
        Some(para_idx),
    );
    // 표 띠가 밀어낸 첫 줄이 쪽 원점 축의 저장 좌표에 꼭 놓이면, 띠를 건너기 전 흐름에서
    // 역산한 기준은 틀린 값이다. 그대로 두면 뒤 문단이 그 차이만큼 되감긴다(문서 #542 139쪽).
    if st.current_height > before_bands
        && st.vpos_page_base.is_none()
        && st.vpos_lazy_base.is_some_and(|base| base != 0)
        && st.col_count == 1
        && st.current_start_height == 0.0
        && st.current_zone_y_offset == 0.0
        && !st.vpos_ladder_dirty
        && !st.profile.session_edited()
        && para.line_segs.first().is_some_and(|line| {
            !super::is_synthetic_line_seg(line)
                && (line.vertical_pos
                    - crate::renderer::px_to_hwpunit(st.current_height + fmt.spacing_before, dpi))
                .abs()
                    <= 2
        })
    {
        st.record_vpos_lazy_origin(Some(0));
    }
    // 쪽 첫 줄을 밀어낸 띠는 이 쪽의 저장 좌표에도 들어 있다. 첫 줄의 저장 자리가 띠 아래와 꼭
    // 같으면 그 값은 본문 위에서 잰 거리이므로 기준은 0이다. 첫 줄 자체를 기준으로 삼으면 뒤
    // 문단의 간격이 줄 때마다 흐름이 띠 높이까지 되감긴다(문서 #752 5쪽: 첫 줄 4255).
    if st.current_height > before_bands
        && before_bands == 0.0
        && st.current_items.is_empty()
        && st.col_count == 1
        && st.current_start_height == 0.0
        && st.current_zone_y_offset == 0.0
        && !st.vpos_ladder_dirty
        && !st.profile.session_edited()
        && para.line_segs.first().is_some_and(|line| {
            !super::is_synthetic_line_seg(line)
                && line.vertical_pos != 0
                && st.vpos_page_base == Some(line.vertical_pos)
                && (line.vertical_pos
                    - crate::renderer::px_to_hwpunit(st.current_height + fmt.spacing_before, dpi))
                .abs()
                    <= 2
        })
    {
        st.record_vpos_page_origin(Some(0));
    }
    // 배제 처리가 저장된 표 끝으로 커서를 다시 옮긴 경우에도 동일한
    // 원본 후속 줄 계약을 소비한다. paint는 같은 공유 간격을 적용한다.
    let shared = crate::renderer::float_placement::stored_visible_host_successor_spacing(
        &st.current_items,
        paragraphs,
        para_idx,
        fmt.spacing_before,
        (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && !st.profile.session_edited(),
        st.current_height,
        dpi,
    );
    st.reclaim_flow_by(shared.min(st.current_height));
    st.resolve_computed_float_first_line(para_idx, fmt);
    st.release_bottom_fixed_exclusion_below_band();
    let tail_overflow =
        st.take_paragraph_tail_overflow(strict_after_empty_host_float, fmt.height_for_fit);
    let available = (st.available_height() - safety + tail_overflow).max(0.0);

    Ok(FitBudget {
        strict_after_empty_host_float,
        layout_drift_safety_px,
        split_safety: SplitSafety {
            entry: safety,
            continuation: layout_drift_safety_px,
        },
        prev_is_partial_table,
        available,
    })
}

/// 다단 분기 전에만 검사한다. 흡수 시 항목이나 숨김 횟수를 추가하지 않는다.
pub(super) fn try_absorb_rowbreak_guide(
    st: &mut TypesetState,
    prev_is_partial_table: bool,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    para_idx: usize,
    spacing_before: f64,
    dpi: f64,
) -> bool {
    match try_absorb_rowbreak_guide_with_storage(
        st,
        prev_is_partial_table,
        para,
        paragraphs,
        para_idx,
        spacing_before,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn try_absorb_rowbreak_guide_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    prev_is_partial_table: bool,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    para_idx: usize,
    spacing_before: f64,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    // 본문 시작을 공유하는 저장 축만 빈 줄의 원점과 비교한다. 재조판·다른
    // zone/부분 단의 커서를 원본 쪽 좌표와 직접 비교하지 않는다.
    let stored_frame_base = ((st.profile.hwp5_stored_pagination_layout()
        || st.profile.hwpx_stored_layout())
        && !st.profile.session_edited()
        && st.vpos_page_base_stored
        && !st.vpos_ladder_dirty
        && st.current_start_height == 0.0
        && st.current_zone_y_offset == 0.0)
        .then_some(st.vpos_page_base)
        .flatten();
    // 저장 때 통째 놓인 표가 나뉘어 이 쪽을 열었으면, 표 아래 빈 줄은 안내 줄이 아니라 표
    // 꼬리를 따라 넘어온 줄이다(문서 이슈 #711 114쪽).
    let guide_after_stored_split = prev_is_partial_table
        && !super::controls::empty_float::page_opens_with_stored_whole_table(
            &st.current_items,
            paragraphs,
        );
    if empty::hide_rowbreak_guide(
        guide_after_stored_split,
        para,
        paragraphs,
        para_idx,
        st.current_height,
        spacing_before,
        dpi,
        stored_frame_base,
    ) {
        st.hide_empty_paragraph_with_storage(para_idx, storage)?;
        return Ok(true);
    }
    Ok(false)
}

/// 저장 줄 상자가 본문 높이를 넘으면 빈 꼬리 흡수에서 보존한다.
/// Enter 재조판은 쪽 경계에서 vpos를 되감지 않으므로 이 줄은 실제 흐름을 점유한다.
pub(super) fn stored_line_overflows_body(para: &Paragraph, body_height: f64, dpi: f64) -> bool {
    let body_height_hu = crate::renderer::px_to_hwpunit(body_height, dpi);
    para.line_segs
        .first()
        .is_some_and(|ls| ls.vertical_pos.saturating_add(ls.line_height) > body_height_hu)
}

/// 다단 조판의 조기 반환 뒤에서만 실행한다. 숨김 옵션의 페이지 수명과 구역 끝 처리를 구분한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn try_absorb_empty_paragraph(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    fmt: &FormattedParagraph,
    is_last_in_section: bool,
    available: f64,
    layout_drift_safety_px: f64,
) -> bool {
    match try_absorb_empty_paragraph_with_storage(
        st,
        para_idx,
        para,
        paragraphs,
        fmt,
        is_last_in_section,
        available,
        layout_drift_safety_px,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn try_absorb_empty_paragraph_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    fmt: &FormattedParagraph,
    is_last_in_section: bool,
    available: f64,
    layout_drift_safety_px: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    // [Task #362] 한컴 빈 줄 감추기 (SectionDef bit 19, hide_empty_line):
    // 빈 paragraph 가 현재 공간을 overflow 시키면 height=0 으로 처리 (페이지 당 최대 2개).
    // Paginator (engine.rs:85-106) 와 동일 시멘틱.
    // (kps-ai p67~70 case: PartialTable 후속 빈 paragraphs 가 다수 발생, 한컴은 표시 안 함.)
    if st.hide_empty_line {
        if try_absorb_empty_page_start_with_storage(st, para_idx, para, paragraphs, storage)? {
            return Ok(true);
        }
        if empty::hide_overflowing_empty(
            para,
            fmt,
            !st.current_items.is_empty(),
            st.current_height,
            available,
            st.hidden_empty_lines,
        ) {
            st.commit_counted_hidden_paragraph_with_storage(para_idx, storage)?;
            return Ok(true);
        }
    }
    // 마지막 빈 문단도 유효한 줄 상자를 소유한다. 저장 줄이 이미 본문 밖에
    // 있으면 미세 drift용 Unadvanced 처리로 그 소유를 없애지 않는다.
    if stored_line_overflows_body(para, st.layout.body_area.height, st.layout.dpi) {
        return Ok(false);
    }
    Ok(
        match empty::trailing_disposition(
            para,
            fmt,
            is_last_in_section,
            available,
            layout_drift_safety_px,
            &st.paragraph_empty_tail_page(),
        ) {
            empty::TailDisposition::Continue => false,
            empty::TailDisposition::Unadvanced => {
                st.place_unadvanced_empty_paragraph_with_storage(para_idx, storage)?;
                true
            }
        },
    )
}

/// 쪽 진입 후 재시도에서도 첫 빈 줄 감추기를 동일하게 적용한다.
fn try_absorb_empty_page_start_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    paragraphs: &[Paragraph],
    storage: &S,
) -> Result<bool, S::Error> {
    if !st.hide_empty_line {
        return Ok(false);
    }
    st.begin_empty_paragraph_page();
    // [#8997] 앞 쪽에서 넘어온 저장 상자(표·그림)가 이 쪽 맨 위를 차지하면 뒤 빈 문단은 쪽
    // 첫 줄이 아니다. 한/글은 그 빈 줄을 감추지 않고 상자 아래에 둔다(1543000-202100035
    // s2 pi896: 표 바깥 상자 아래끝 22586HU 에서 줄 하나 뒤 pi897 저장 vpos 24616).
    if st.hidden_empty_lines < 2
        && st.page_start_stored_frames.is_empty()
        && crate::renderer::pagination::page_starts_with_hidden_empty_lines(
            para,
            &st.current_items,
            &st.hidden_empty_paras,
            !st.profile.session_edited()
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && crate::renderer::pagination::has_two_suppressed_before(
                    paragraphs,
                    para_idx,
                    crate::renderer::px_to_hwpunit(st.layout.body_area.height, st.layout.dpi),
                ),
            st.stored_ladder_keeps_empty_line,
        )
    {
        st.commit_counted_hidden_paragraph_with_storage(para_idx, storage)?;
        st.set_hidden_line_reflow_active(true);
        return Ok(true);
    }
    Ok(false)
}

pub(super) struct WholeFitDecision {
    pub fits: bool,
    pub stored_vpos_rewind_break: bool,
    pub stored_vpos_rewind_overflow_break: bool,
}

/// 기존 각주 경계는 선택된 강제 경계와 별도로 후속 줄 스캔에서도 소비한다.
pub(super) struct ForcedPageBoundary {
    pub native_hwp5_existing_footnote_boundary:
        Option<super::notes::footnotes::boundary::NativeHwp5FootnoteBodyBoundary>,
    pub current_page_vpos_base: Option<i32>,
    pub forced_page_break_line: Option<usize>,
    pub anchored_stored_body_reset_line: Option<usize>,
}

/// 기존 각주 경계를 먼저 조회하고, 저장/각주/그림 후보를 원래 단락 순서로 선택한다.
/// 이 조정자는 읽기 전용이다. 각주 측정 helper의 좁은 관측 경계 분리는 R4에 남긴다.
/// 일반 줄 분할과 구분되는 저장 다단 경로. 선택된 경계가 있으면 기존처럼 이 경로가
/// 문단을 소비한다. 유효 조각이 없어 루프를 종료해도 일반 fit 경로로 재진입하지 않는다.
pub(super) fn try_place_multicolumn_paragraph(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    dpi: f64,
) -> bool {
    match try_place_multicolumn_paragraph_with_storage(
        st,
        para_idx,
        para,
        fmt,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn try_place_multicolumn_paragraph_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    dpi: f64,
    storage: &S,
) -> Result<bool, S::Error> {
    let col_breaks = columns::detect_breaks_with_storage(
        para,
        st.col_count,
        st.current_column,
        st.current_endnote_flow,
        st.base_available_height(),
        dpi,
        storage,
    )?;
    if col_breaks.len() <= 1 {
        return Ok(false);
    }
    let line_count = fmt.line_heights.len();
    for (bi, &break_start) in col_breaks.iter().enumerate() {
        let break_end = if bi + 1 < col_breaks.len() {
            col_breaks[bi + 1]
        } else {
            line_count
        };
        let Some(fragment) =
            columns::plan_fragment(para_idx, fmt, break_start, break_end, line_count)
        else {
            break;
        };
        st.commit_multicolumn_paragraph_fragment_with_storage(fragment, storage)?;
        // 마지막 조각이 아니면 다음 단으로 진행.
        if bi + 1 < col_breaks.len() {
            st.advance_after_multicolumn_fragment_with_storage(storage)?;
        }
    }
    Ok(true)
}
