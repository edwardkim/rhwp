//! Prepare the next fragment budget at its current host origin.

use crate::renderer::typeset::{
    controls, hwpunit_to_px, is_synthetic_line_seg, nearest_saved_rowbreak_frame_row_end,
    para_has_non_whitespace_text, para_has_visible_text, paragraph,
    partial_rowbreak_fragment_spacing_px, rowbreak_rows_have_internal_saved_vpos_reset,
    saved_rowbreak_first_fragment_flow_overflow_allowance, table,
    table_declared_object_covers_cell_row_frames, Control, TypesetEngine, TypesetState,
    SINGLE_ROW_DECLARED_TRUST_MAX_RATIO,
};

use super::super::TableContinuationCursor;
use super::{FragmentBudget, FragmentInput, FragmentProfile};
use crate::model::shape::{HorzAlign, HorzRelTo};
use crate::renderer::float_placement::{
    signed_hwpunit, ParagraphFloatFlow, ParagraphFloatPlacement,
};

/// 표 조각 끝에 한/글이 남기는 고정 여유(#2063, #10413).
///
/// rhwp 기하로 잰 실측 한계 (99, 102] HU 안의 값이다. 합성 표 578개를 한/글 2020 으로
/// 인쇄해 대조했을 때 남은 높이가 99 HU 이하면 한/글이 그 행을 다음 쪽으로 넘겼고,
/// 102 HU 이상이면 받았다. 첫 조각도 같은 한계다(남은 높이 93 HU 넘김, 103 HU 받음).
const CELLBREAK_FRAGMENT_BOTTOM_RESERVE_HU: i32 = 100;

/// 행에서 시작하는 칸이 편집되지 않은 원본 글줄만 가진다(표·그림 등 개체 없음).
fn stored_row_owns_only_text_lines(table: &crate::model::table::Table, row: usize) -> bool {
    let mut owners = table
        .cells
        .iter()
        .filter(|cell| usize::from(cell.row) == row)
        .peekable();
    owners.peek().is_some()
        && owners.all(|cell| {
            !cell.dirty_flag
                && cell.paragraphs.iter().all(|para| {
                    para.controls
                        .iter()
                        .all(crate::renderer::composer::control_is_width_neutral_marker)
                        && !para.stored_text_partition_is_dirty()
                        && !para.cell_format_vpos_dirty
                        && !para.line_segs.is_empty()
                        && para
                            .line_segs
                            .iter()
                            .all(|line| !is_synthetic_line_seg(line))
                })
        })
}

/// 첫 줄을 이 쪽에 두고도 다음 쪽에 이을 글줄이 남는 행인지 본다.
///
/// 그런 행은 행 안에서 나뉘므로 첫 줄이 드는 높이면 이 쪽에서 열린다. 칸마다 한 줄뿐인 행은
/// 나눌 것이 없어 통째로 드는지로 정한다.
fn stored_row_continues_after_first_line(table: &crate::model::table::Table, row: usize) -> bool {
    table
        .cells
        .iter()
        .filter(|cell| usize::from(cell.row) == row)
        .any(|cell| {
            cell.paragraphs
                .iter()
                .map(|para| para.line_segs.len())
                .sum::<usize>()
                > 1
        })
}

impl TypesetEngine {
    fn stored_baseline_caption_placement(
        &self,
        st: &TypesetState,
        input: &FragmentInput<'_>,
        caption: f64,
    ) -> Option<ParagraphFloatPlacement> {
        use crate::model::shape::{CaptionDirection, VertAlign};
        use crate::model::table::TablePageBreak;
        use crate::renderer::pagination::PageItem;

        let para = input.source.paragraph;
        let table = input.source.table;
        let [line] = para.line_segs.as_slice() else {
            return None;
        };
        let PageItem::Table {
            para_index,
            control_index,
        } = st.current_items.last()?
        else {
            return None;
        };
        let previous = input.source.paragraphs_all.get(*para_index)?;
        let Control::Table(previous_table) = previous.controls.get(*control_index)? else {
            return None;
        };
        if !st.profile.hwp5_stored_pagination_layout()
            || st.profile.session_edited()
            || st.col_count != 1
            || *para_index + 1 != input.source.para_index
            || previous_table
                .caption
                .as_ref()
                .is_none_or(|c| c.direction != CaptionDirection::Top)
            || previous
                .line_segs
                .last()
                .is_none_or(|l| l.vertical_pos <= line.vertical_pos)
            || !para.text.is_empty()
            || !matches!(para.controls.as_slice(), [Control::Table(_)])
            || para.stored_text_partition_is_dirty()
            || is_synthetic_line_seg(line)
            || line.baseline_distance <= 0
            || !crate::renderer::typeset::is_para_topbottom_float(&table.common)
            || table.common.vert_align != VertAlign::Top
            || table.layout_page_break() != TablePageBreak::RowBreak
            || self.render_normalization.table_text_reflowed(table)
        {
            return None;
        }
        let anchor = hwpunit_to_px(
            line.vertical_pos
                .checked_sub(st.vpos_page_base.unwrap_or(0))?,
            self.dpi,
        );
        let offset = signed_hwpunit(table.common.vertical_offset);
        if (anchor - st.current_height).abs() > hwpunit_to_px(2, self.dpi) || offset <= 0 {
            return None;
        }
        let declared = hwpunit_to_px(i32::try_from(table.common.height).ok()?, self.dpi);
        let rows = &input.prepared.cut_row_heights;
        let spacing = input.prepared.cell_spacing;
        let closes_row = rows
            .iter()
            .take(rows.len().saturating_sub(1))
            .enumerate()
            .scan(0.0, |sum, (index, height)| {
                *sum += height + if index == 0 { 0.0 } else { spacing };
                Some(*sum)
            })
            .any(|height| (height - declared).abs() <= hwpunit_to_px(1, self.dpi));
        let table_top = anchor
            + hwpunit_to_px(
                offset
                    .checked_add(line.baseline_distance)?
                    .checked_add(i32::from(table.outer_margin_top))?,
                self.dpi,
            )
            - caption;
        let bottom = table_top
            + caption
            + declared
            + hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi);
        (closes_row && table_top >= anchor && bottom <= input.prepared.table_available).then_some(
            ParagraphFloatPlacement {
                flow: ParagraphFloatFlow::NextLine,
                anchor_y: anchor,
                stored_host_origin: Some(anchor),
                stored_successor_line_origin: None,
                table_left: None,
                table_top,
                occupied_bottom: bottom,
            },
        )
    }

    pub(super) fn prepare_table_fragment_budget(
        &self,
        st: &mut TypesetState,
        input: FragmentInput<'_>,
    ) -> FragmentBudget {
        let para_idx = input.source.para_index;
        let ctrl_idx = input.source.control_index;
        let para = input.source.paragraph;
        let table = input.source.table;
        let row_geometry_table = input.source.row_geometry_table;
        let mt = input.source.measured_table;
        let prepared = input.prepared;
        let row_count = input.prepared.row_count;
        let cs = input.prepared.cell_spacing;
        let base_available = input.prepared.base_available;
        let table_available = input.prepared.table_available;
        let cut_row_h = &input.prepared.cut_row_heights;
        let first_fragment_painted_row_footer_guard =
            input.prepared.first_fragment_painted_row_footer_guard;
        let caption_is_top = input.prepared.caption_is_top;
        let caption_overhead = input.prepared.caption_overhead;
        let total_rows_h = input.prepared.total_rows_height;
        let total_footnote = input.prepared.total_footnote_height;
        let table_footnotes = &input.prepared.table_footnotes;
        let host_spacing_before = input.prepared.host_spacing_before;
        let strict_following_plain_text_fit = input.prepared.strict_following_plain_text_fit;
        let budget_para_start_height = input.prepared.budget_para_start_height;
        let first_fragment_actual_footnote_boundary =
            input.prepared.first_fragment_actual_footnote_boundary;
        let source_next_positive_rewind = input.prepared.source_next_positive_rewind;
        let cursor_row = input.start.cursor_row;
        let is_continuation = input.start.is_continuation;
        let start_cut = &input.start.start_cut;
        let detached_child_fragment = !input.row_cursor_is_nested
            && prepared
                .layout_engine
                .reflow_unrestricted_fragment_frame(table, start_cut, &[], input.source.styles)
                .is_some_and(|frame| !frame.parent_owned);
        let caption_extra =
            if !is_continuation && cursor_row == 0 && start_cut.is_empty() && caption_is_top {
                caption_overhead
            } else {
                0.0
            };
        // [Task #874 #9] 첫 fragment 의 page_avail 은 host_spacing.before 와
        // 문단 기준 양수 vertical_offset 를 제외해야 한다.
        // layout 은 표를 cur_h + host_spacing.before + v_offset 위치에 배치하지만,
        // typeset 의 page_avail = (table_available - cur_h) 은 두 overhead 를
        // 포함하지 않아 split 결정 시 actual 가용보다 과대 평가됨 → partial 오버플로우.
        // aift.hwp p44 pi=584: 41.6 px split_end → 실제 가용 36 px → overflow 37.6 px.
        // [#7095] 본문을 통째로 담은 1×1 RowBreak 쪽 조각은 쪽마다 바깥 여백(위·아래)을
        // 다시 열고, 비끝 조각 상자는 본문 아래 − 바깥 아래 여백 − 100HU 에서 끝난다
        // (한/글 2020 정본, PDF 쪽 척도 제거 후 두 문서 101~104HU · 돌연변이 7종에서 상수).
        // 렌더러(`table_partial.rs`)가 같은 술어로 상자를 고정하므로 예산도 같이 뺀다.
        //
        // 쪽 **상단**에서 시작하는 조각에만 쓴다. 쪽 중간에서 시작하는 첫 조각에 여백과
        // 100HU 를 빼면 컷이 한 유닛 일러져 한/글보다 쪽이 는다(80168 29쪽 pi226 · 157→158,
        // rowbreak-problem-pages 14쪽 pi16 · 18→19). 렌더러의 상자 고정 조건과 같은 축이다.
        let single_cell_page_fragment =
            crate::renderer::float_placement::native_single_cell_rowbreak_page_fragment(
                self.profile.get().hwp5_stored_pagination_layout(),
                table,
            ) && (is_continuation || st.current_height < 0.5);
        // 저장된 첫 조각의 원점은 paint와 같은 값으로 예약한다.
        // trailing trim으로 얻은 컷만 공유하고 이전 flow 원점을 유지하면
        // 실제 표 상자와 페이지 예산이 서로 다른 높이를 소비한다.
        let accepted_first_fragment_origin = (!is_continuation
            && cursor_row == 0
            && start_cut.is_empty()
            && prepared.host_frame
                == (
                    st.pages.len(),
                    st.current_column,
                    st.current_zone_y_offset.to_bits(),
                ))
            .then_some(prepared.first_fragment_saved_offset)
            .flatten();
        if let Some(offset) = accepted_first_fragment_origin {
            st.align_flow_to(offset);
        }

        // 닫힌 원본 프레임은 안내 줄까지 이미 소유한 전체 물리 상자다.
        // 같은 조회 결과의 원점과 아래 여백을 예산·확정 배치에 함께 전달한다.
        let closed_source_frame_placement =
            (!is_continuation && cursor_row == 0 && start_cut.is_empty())
                .then(|| {
                    self.query_closed_source_frame_placement(
                        st,
                        input.source.paragraphs_all,
                        para_idx,
                        table,
                        total_rows_h,
                        table_available.min(st.available_height()),
                    )
                })
                .flatten();
        let closes_blank_source_row = input.closes_blank_source_row();
        let repeat_fragment_outer_margin = !detached_child_fragment && (
            prepared.computed_host_tail.is_some() ||
            crate::renderer::float_placement::stored_empty_offset_rowbreak_fragment_repeats_outer_margin(
                self.profile.get().hwp5_stored_pagination_layout() || self.profile.get().hwpx_stored_layout(),
                para, table,
            ) || crate::renderer::float_placement::computed_rowbreak_owns_outer_frame(para, table, &start_cut)
                || crate::renderer::float_placement::stored_rowbreak_owns_fragment_outer_frame(para, table));
        let repeated_header_outer_frame =
            crate::renderer::float_placement::stored_repeated_header_rowbreak_outer_frame(
                st.profile, para, table,
            );
        // 통째 표와 같은 빈 호스트 어울림 상자다. 각 쪽의 실제 조각도 위 여백을
        // 다시 열며, 아래에서 만든 원점을 컷 예산과 최종 배치가 함께 소비한다.
        let empty_square_outer_top =
            crate::renderer::float_placement::square_float_outer_margin_top_hu(table).filter(
                |_| {
                    // 글이 있는 호스트의 줄은 앞쪽에 남는다. 이어받는 조각은 새 쪽 위에서
                    // 빈 호스트와 같은 바깥 상자를 연다.
                    !crate::renderer::typeset::para_has_visible_text(para)
                        || (is_continuation
                            && !detached_child_fragment
                            && std::ptr::eq(row_geometry_table, table)
                            && st.current_height <= 0.5
                            && (st.profile.hwp5_stored_pagination_layout()
                                || st.profile.hwpx_stored_layout())
                            && !st.profile.session_edited()
                            && !para.stored_text_partition_is_dirty()
                            && !para.line_segs.is_empty()
                            && para
                                .line_segs
                                .iter()
                                .all(|line| !is_synthetic_line_seg(line)))
                },
            );
        // 글이 있는 호스트는 위에서 만든 원점이 이어받은 조각의 위 여백을 모두 가진다.
        // 아래 조각 형상 규칙이 같은 여백을 한 번 더 열지 않게 한다.
        let text_host_reopened_outer_top = empty_square_outer_top.is_some()
            && crate::renderer::typeset::para_has_visible_text(para);
        // 글 앞·글 뒤 표의 첫 조각도 바깥 상자를 문단 위끝에 맞춘다. 아래에서 만든 원점을
        // 어울림 표처럼 컷 예산과 최종 배치가 함께 소비한다.
        let overlay_first_outer_top = (!is_continuation
            && start_cut.is_empty()
            && !detached_child_fragment
            && std::ptr::eq(row_geometry_table, table))
        .then(|| crate::renderer::float_placement::overlay_first_fragment_outer_top_hu(para, table))
        .flatten();
        // 저장 HWPX의 독립 호스트 줄 아래에서 흐름을 따르는 어울림 표는
        // 첫 조각과 이어받기 모두 단의 바깥 상자를 기준으로 연다.
        let stored_square_fragment_margins =
            crate::renderer::float_placement::square_float_outer_margin_top_hu(table)
                .filter(|_| {
                    st.profile.hwpx_stored_layout()
                        && !st.profile.session_edited()
                        && !detached_child_fragment
                        && std::ptr::eq(row_geometry_table, table)
                        && prepared.host_placement.is_none()
                        && table.common.flow_with_text
                        && !table.common.allow_overlap
                        && table.common.horz_rel_to == HorzRelTo::Column
                        && table.common.horz_align == HorzAlign::Left
                        && table.caption.is_none()
                        && total_rows_h > base_available
                        && para_has_visible_text(para)
                        && !para.stored_text_partition_is_dirty()
                        && !para.cell_format_vpos_dirty
                        && matches!(para.line_segs.as_slice(), [line]
                            if !is_synthetic_line_seg(line) && line.line_height > 0
                            && signed_hwpunit(table.common.vertical_offset) >= line.line_height)
                })
                .map(|top| {
                    let left = f64::from(signed_hwpunit(table.common.horizontal_offset))
                        + f64::from(table.outer_margin_left);
                    (left * self.dpi / 7200.0, hwpunit_to_px(top, self.dpi))
                });
        // 공백 host 의 줄이 마지막 조각 뒤로 되감겨 저장됐으면 앞 간격은 그 줄의 몫이고, 첫
        // 조각은 문단 윗변 + 바깥 위 여백에서 시작한다. 그리기와 같은 원점으로 예산을 잰다
        // (03791 1쪽 pi=12: 흐름 731.05 + 7.55 + 첫 조각 상자 158.08 + 7.55 ≤ 본문 905.6).
        let host_spacing_before = if !is_continuation
            && prepared.host_placement.is_none()
            && super::emit::stored_blank_host_successor_origin(
                input.source.paragraphs_all,
                para_idx,
                table,
                (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                    && !st.profile.session_edited(),
                self.dpi,
            )
            .is_some()
        {
            host_spacing_before.min(hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi))
        } else {
            host_spacing_before
        };
        let (host_before_overhead, fragment_outer_bottom_overhead) =
            partial_rowbreak_fragment_spacing_px(
                table,
                host_spacing_before,
                is_continuation,
                strict_following_plain_text_fit || single_cell_page_fragment
                    || closes_blank_source_row
                    || repeat_fragment_outer_margin || repeated_header_outer_frame,
                prepared.computed_host_tail.is_some() || crate::renderer::float_placement::empty_host_cellbreak_fragment_repeats_outer_margin(
                    self.profile.get().hwp5_stored_pagination_layout() || self.profile.get().hwpx_stored_layout(),
                    para,
                    table,
                ),
                self.dpi,
            );
        let (host_before_overhead, fragment_outer_bottom_overhead) = if detached_child_fragment {
            (0.0, 0.0)
        } else {
            (host_before_overhead, fragment_outer_bottom_overhead)
        };
        // 물리 조각의 바깥 여백은 내용 유닛의 주소 형식으로 다시 판정하지 않는다.
        // 실제 배치와 같은 문단-following overlay 프레임 계약을 소비한다.
        let recursive_overlay_frame =
            crate::renderer::float_placement::paragraph_following_overlay_rowbreak_frame(table);
        let (host_before_overhead, fragment_outer_bottom_overhead) = if recursive_overlay_frame {
            (
                host_before_overhead + hwpunit_to_px(table.outer_margin_top as i32, self.dpi),
                fragment_outer_bottom_overhead
                    + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi),
            )
        } else {
            (host_before_overhead, fragment_outer_bottom_overhead)
        };
        let fragment_outer_bottom_overhead = closed_source_frame_placement
            .map_or(fragment_outer_bottom_overhead, |placement| {
                placement.occupied_bottom - placement.table_top - total_rows_h
            });
        let source_cut_opens_outer_top = is_continuation
            && st.current_height <= 0.5
            && std::ptr::eq(row_geometry_table, table)
            && (prepared
                .layout_engine
                .intra_paragraph_rowbreak_reopens_outer_top(
                    para,
                    table,
                    cursor_row,
                    start_cut,
                    input.source.styles,
                )
                || (cursor_row == 0
                    && !input.start.start_cut_is_block
                    && (prepared.layout_engine.declared_opening_frame_starts_at_cut(
                        table,
                        start_cut,
                        input.source.styles,
                    ) || prepared
                        .layout_engine
                        .stored_nested_wrapper_cut_reopens_outer_top(
                            table,
                            start_cut,
                            input.source.styles,
                        ))));
        let source_body_frame_opens_outer_top = st.current_height <= 0.5
            && (prepared
                .layout_engine
                .stored_hwpx_cut_owns_outer_frame(para, table)
                || crate::renderer::float_placement::stored_body_filling_rowbreak_frame(
                    para,
                    table,
                    st.layout.body_area.height,
                    self.dpi,
                    st.profile.hwpx_stored_layout(),
                    st.profile.session_edited(),
                )
                || (is_continuation
                    && prepared.layout_engine.original_body_closed_table_frame(
                        para,
                        table,
                        st.layout.body_area.height,
                    )));
        let fragment_opens_outer_top = std::ptr::eq(row_geometry_table, table)
            && (source_body_frame_opens_outer_top
                || crate::renderer::float_placement::stored_rowbreak_fragment_opens_outer_top(
                    st.profile,
                    (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
                        .then_some(para),
                    table,
                    is_continuation,
                    cursor_row,
                    &start_cut,
                    st.current_height <= 0.5,
                ));
        // 첫 조각은 이미 host_spacing.before에서 위여백을 받는다.
        // 이어받기는 paint가 여는 같은 프레임 여백을 한 번만 예약한다.
        // 빈 어울림 호스트에 이미 예약한 위 여백도 일반 행 경계에서 다시 더하지 않는다.
        // 단일 셀/후속 본문 엄격 예산은 partial_rowbreak_fragment_spacing_px에서
        // 이미 예약하며, 종료 컷과 일반 프레임 술어가 동시에 참이어도 중복하지 않는다.
        let grid_fragment_opens_outer_top =
            crate::renderer::float_placement::native_multirow_rowbreak_reopens_outer_top(
                self.profile.get().hwp5_stored_pagination_layout(),
                table,
                is_continuation,
                start_cut,
            );
        let host_before_overhead = host_before_overhead
            + stored_square_fragment_margins.map_or(0.0, |(_, top)| top)
            + overlay_first_outer_top.map_or(0.0, |margin| hwpunit_to_px(margin, self.dpi))
            + if is_continuation {
                empty_square_outer_top.map_or(0.0, |margin| hwpunit_to_px(margin, self.dpi))
            } else {
                0.0
            }
            + if is_continuation
                && (fragment_opens_outer_top
                    || grid_fragment_opens_outer_top
                    || source_cut_opens_outer_top
                    || (input.start.stored_fragment_outer_frame
                        && st.current_height <= 0.5
                        && std::ptr::eq(row_geometry_table, table))
                    // [#7685] 이어지는 RowBreak 조각은 쪽 위에서 표의 바깥 위 여백을 다시
                    // 연다 — 위 세 형상은 그 일반 규칙의 부분집합이다. 한/글 정본 조각 상자
                    // 208건 중 180건이 「본문 위 + 선언 outMargin.top」 에 정확히 놓인다
                    // (#6976 원장). 행 경계에서 시작하는 조각만 — 칸 중간에서 이어지는
                    // 조각은 칸 조각 계약(#7095 등)이 소유하고, issue1949 55쪽처럼 한/글
                    // 내용이 그 여백 없이 놓이는 사례가 있다. 앞에서 이미 연 경우
                    // (`repeats_outer_margin`)는 다시 더하지 않는다. 그리는 쪽
                    // (`table_partial`)도 같은 조각에서 연다.
                    || (!table.common.treat_as_char
                        && matches!(
                            table.layout_page_break(),
                            crate::model::table::TablePageBreak::RowBreak
                                | crate::model::table::TablePageBreak::CellBreak
                        )
                        && start_cut.iter().all(|&unit| unit == 0)
                        && host_before_overhead < 0.5))
                // 빈 끝 조각의 위 여백은 partial_rowbreak_fragment_spacing_px에서 예약했다.
                && !(closes_blank_source_row && st.profile.hwpx_stored_layout())
                && !text_host_reopened_outer_top
                // 빈 어울림 host 의 이어받기는 바로 위에서 같은 여백을 이미 열었다. 칸 중간에서
                // 이어지는 반복 제목행 표(`grid_fragment_opens_outer_top`)도 한 번만 연다.
                && empty_square_outer_top.is_none()
                && !strict_following_plain_text_fit
                && !single_cell_page_fragment
                && !recursive_overlay_frame
                && !repeat_fragment_outer_margin
                && !repeated_header_outer_frame
            {
                hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
            } else {
                0.0
            };
        // 끝 조각의 흐름 전진에는 이 형상이 새로 연 아래 여백과 100HU 를 넣지 않는다.
        // 둘 다 비끝 조각 상자의 계약이고, 끝 조각은 내용에 맞춰 끝나 렌더러도 그 뒤에
        // 여백을 두지 않는다. 넣어 두면 쓰지 않는 자리를 예산에서 먹어 다음 내용이 밀린다.
        // - rowbreak-problem-pages 14쪽: pi13 끝 조각 뒤 pi16 이 0.2px 차로 안 들어가 18→19쪽
        // - hwpctl_API_v2.4 73쪽: pi1750 끝 조각 뒤 pi1760 13행이 74쪽으로 밀려 본문 넘침
        //   (정본은 13행을 73쪽 992.7 에 두고, 조각 아래 괘선 393.11 뒤에 여백을 두지 않는다)
        let empty_opening_continuation =
            input.prepared.empty_opening_row_frame.is_some_and(|frame| {
                is_continuation
                    && cursor_row == 0
                    && start_cut.iter().copied().eq([0])
                    && input.start.start_row_height_override == Some(frame.continuation_height)
            });
        // A blank physical opening can belong to a later row too. Its deferred
        // picture band starts in a new outer frame, before the cell top padding.
        // Use the same owner cut as paint, and reserve the outer margin once.
        let parallel_picture_opening_continuation = is_continuation
            && !input.start.start_cut_is_block
            && st.current_height <= 0.5
            && input.start.start_row_height_override.is_some()
            && prepared
                .layout_engine
                .parallel_picture_row_opening_height(
                    table,
                    cursor_row,
                    &[],
                    start_cut,
                    input.source.styles,
                )
                .is_some();
        // 빈 시작 조각 뒤에서는 두 포맷 모두 같은 바깥 상자를 다시 연다.
        let host_before_overhead = host_before_overhead
            + if (empty_opening_continuation
                || (parallel_picture_opening_continuation
                    && !grid_fragment_opens_outer_top
                    && !single_cell_page_fragment
                    && !strict_following_plain_text_fit))
                && !fragment_opens_outer_top
                && !recursive_overlay_frame
                && !repeat_fragment_outer_margin
            {
                hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
            } else {
                0.0
            };
        let caption_outer_bottom = if empty_opening_continuation {
            hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi)
        } else {
            crate::renderer::float_placement::column_rowbreak_caption_outer_spacing_px(
                fragment_opens_outer_top,
                para,
                table,
                self.dpi,
            )
        };
        let mut terminal_outer_bottom_overhead = if closes_blank_source_row {
            fragment_outer_bottom_overhead
        } else if single_cell_page_fragment {
            partial_rowbreak_fragment_spacing_px(
                table,
                host_spacing_before,
                is_continuation,
                strict_following_plain_text_fit || prepared.computed_host_tail.is_some(),
                prepared.computed_host_tail.is_some() || crate::renderer::float_placement::empty_host_cellbreak_fragment_repeats_outer_margin(
                    self.profile.get().hwp5_stored_pagination_layout() || self.profile.get().hwpx_stored_layout(),
                    para,
                    table,
                ),
                self.dpi,
            )
            .1
        } else if caption_outer_bottom > 0.0 {
            // 위·아래 캡션 개체를 끝내면 캡션 방향과 무관하게
            // 다음 문단 전에 개체의 바깥 상자를 닫는다.
            caption_outer_bottom
        } else {
            fragment_outer_bottom_overhead
        };
        // A trailing flow margin advances the following owner after this
        // fragment; it does not enlarge the last row's ink/paint fit box.
        // Physical fragment margins and a certified source closure remain
        // reserved here. Emit consumes any remaining flow margin exactly once.
        let single_cell_page_fragment_inset_px = if single_cell_page_fragment {
            hwpunit_to_px(
                crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table),
                self.dpi,
            )
        } else {
            0.0
        };
        let fragment_outer_bottom_overhead =
            fragment_outer_bottom_overhead + single_cell_page_fragment_inset_px;
        // [#2063] 한/글은 이어지는 쪽의 표 조각 끝에 바깥 아래 여백과 별개로
        // 약 1pt 를 더 남긴다. 합성 표 578개(셀 간격 0~3pt, 바깥 아래 여백 0~1.41pt,
        // 행 높이 16~17.5pt, 머리행 높이 가감)를 한/글 2020 으로 인쇄해, 이 쪽에서 받은
        // 마지막 행 뒤 남는 높이를 rhwp 기하로 재면 한계가 (99, 102] HU 였다.
        // 이 몫이 없으면 남은 높이가 1pt 미만인 행을 한 줄 더 받아 쪽 경계가 한/글과 어긋난다.
        // 측정은 행 단위로 넘기는 표(CellBreak)만 했다. 셀 안 글줄로 잇는
        // 표(RowBreak)에 넣으면 교육과정 지도 표 137쪽 행 177 이 글줄에서 갈려
        // 415→416쪽이 된다(한/글 415쪽). 셀 간격이 있는 표는 합성 표에서는 같은 한계를
        // 보였지만 편람 159쪽 40×2 표(셀 간격 198 HU)는 남은 높이가 8 HU 여도 한/글이
        // 행을 받는다 — 행 높이는 한/글과 0.25% 안에서 같아 기하 차이가 아니고, 무엇이
        // 다른지 아직 가리지 못했다. 그래서 셀 간격이 있는 표에는 넣지 않는다(넣으면 383→384쪽).
        // [#10413] 첫 조각도 같다. 한/글 2020 은 첫 쪽에서 행을 받은 뒤 남는 높이가 93 HU 면
        // 그 행을 넘기고 103 HU 면 받는다(`samples/issue10413/firstfrag_reserve_boundary.hwpx`).
        let cellbreak_fragment_bottom_reserve = if table.layout_page_break()
            == crate::model::table::TablePageBreak::CellBreak
            && table.cell_spacing == 0
        {
            hwpunit_to_px(CELLBREAK_FRAGMENT_BOTTOM_RESERVE_HU, self.dpi)
        } else {
            0.0
        };
        // [#6143] 오프셋이 쪽 경계에서 이미 소진된 첫 조각은 예산에서도 빼지
        // 않는다. 앵커 문단이 이 쪽에 아무것도 내지 않았고(항목 0 · host 선방출 0)
        // 표가 쪽 최상단에서 시작하면 오프셋의 기준점(문단 자리)이 이 쪽에 없다 —
        // 앵커는 앞 쪽에 있고 오프셋은 거기서 쓰였다. 그래도 예산에서 빼면 조각이
        // 오프셋만큼 짧아져 표가 한 쪽 더 갈라진다(156555538 9쪽: page_avail
        // 990.3−1.9−554.6=433.8 → 행 1 을 20줄에서 자르고 나머지를 10쪽으로,
        // 총 18쪽. 한글은 17쪽). layout(table_partial.rs) 의 같은 게이트와
        // 대칭이어야 컷과 배치가 어긋나지 않는다(#2015 감액과 같은 이유).
        let para_offset_consumed_by_page_break = !is_continuation
            && st.current_items.is_empty()
            && st.current_height < 1.0
            && st
                .pre_emitted_host_heights
                .get(&para_idx)
                .copied()
                .unwrap_or(0.0)
                <= 0.0
            && (st.offset_spent_hosts.contains(&para_idx)
                || crate::renderer::float_placement::para_offset_consumed_by_page_break(
                    para,
                    table,
                    base_available,
                    self.dpi,
                ))
            && !crate::renderer::float_placement::para_offset_anchor_starts_beyond_page(
                para_idx
                    .checked_sub(1)
                    .and_then(|previous| input.source.paragraphs_all.get(previous)),
                para,
                table,
                base_available,
                self.dpi,
            );
        // [#5585 국소형 ②] `vert_rel_to=Para` 양수 오프셋은 **문단 앵커로부터의**
        // 거리다. 한 문단이 표 여러 개를 품고 그것들이 쪽을 하나씩 차지하면, 두 번째
        // 이후 표에게 그 오프셋은 이미 앞 형제가 소진한 값이다. 그런데 조판기는
        // 쪽마다 다시 물어 예산을 그만큼 깎는다.
        //
        // `02. 지표정의서- 주요정책부문` 실측 — 문단 `pi=72` 가 `11x21` 표 16개를 품는다.
        //
        // ```text
        //   vert_off  avail_for_rows   표 높이   결과
        //     0.0        742.7          734.8    통째 (ci=8)
        //    11.3        731.4          729.7    통째 (ci=1)
        //    11.3        731.4         ~733.7    분할! (ci=6·7·9·10·13)
        // ```
        //
        // 한/글 2024 실측(2-up 오라클을 논리 쪽으로 환산): 이 표들의 상단이 **15.60 /
        // 15.31pt** — 본문 상단 그대로다. rhwp 는 **22.64pt**(=+11.3px)에서 시작한다.
        // 한/글은 이 오프셋을 안 문다.
        //
        // 좁힘: **앞선 형제 표가 있는 경우만**. 표 하나짜리 문단(`issue_2287` 핀)은
        // 종전 계약을 그대로 둔다 — 넓히면 그 문서에 조각 공백화(sliver)가 생긴다.
        let has_earlier_sibling_table = para
            .controls
            .iter()
            .take(ctrl_idx)
            .any(|c| matches!(c, Control::Table(_)));
        let anchor_offset_already_spent = !is_continuation
            && st.current_items.is_empty()
            && st.current_height < 1.0
            && has_earlier_sibling_table
            && !crate::renderer::float_placement::stored_float_line_opens_page_after_inline_table(
                para,
            );
        let deferred_anchor_consumed = prepared.first_anchor_offset_consumed
            && !is_continuation
            && cursor_row == 0
            && start_cut.is_empty()
            && st.current_items.is_empty()
            && st.current_height < 1.0;
        // 먼저 선언된 어울림 표에 밀려 새 쪽을 여는 표는 문단 거리 대신 바깥 위 여백만 연다.
        let sibling_carried_table = anchor_offset_already_spent
            && !st.profile.session_edited()
            && crate::renderer::typeset::controls::order::square_table_follows_overlapping_sibling(
                para, ctrl_idx,
            );
        let vert_offset_overhead = if sibling_carried_table {
            hwpunit_to_px(i32::from(table.outer_margin_top).max(0), self.dpi)
        } else if is_continuation
            || para_offset_consumed_by_page_break
            || anchor_offset_already_spent
            || deferred_anchor_consumed
        {
            0.0
        } else {
            use crate::model::shape::VertRelTo as VR3;
            let is_para_relative_table =
                !table.common.treat_as_char && matches!(table.common.vert_rel_to, VR3::Para);
            // HwpUnit=u32 이므로 음수 (u32 wrap) 는 i32 로 캐스트 후 확인.
            let v_off_i32 = table.common.vertical_offset as i32;
            if is_para_relative_table && v_off_i32 > 0 {
                // [#6860] `v_off` 의 기준점은 문단 상단이 아니라 **앵커 줄**(표 제어
                // 문자가 실린 저장 줄)이다. layout 이 개체 원점을 그만큼 내리므로
                // (`stored_float_anchor_offset_px`) 예산도 같이 내려야 컷과 배치가
                // 어긋나지 않는다 — 안 빼면 3067979 87쪽 첫 조각이 본문을 10.3px 넘는다.
                // 호스트가 한 줄이거나 제어 문자가 첫 줄이면 0 이라 종전과 같다.
                // 앵커 줄이 첫 줄이 아니면 그 줄 위끝은 문단 앞 간격 아래다. 이 예산의 원점은
                // 문단 위끝이라 앞 간격을 함께 더한다(성북구 자원순환집행계획 138쪽 문단 1304:
                // 넷째 줄 앵커, 앞 간격 5.33px 를 빠뜨려 [표 6-8] 이 한/글 2020 Print 보다 5px 위).
                let anchor_line_offset = crate::renderer::layout::stored_float_anchor_offset_px(
                    para, table, ctrl_idx, self.dpi,
                );
                let anchor_line_spacing_before = if anchor_line_offset > 0.0 {
                    input
                        .source
                        .styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map_or(0.0, |style| style.spacing_before.max(0.0))
                } else {
                    0.0
                };
                let raw = hwpunit_to_px(v_off_i32, self.dpi)
                    + crate::renderer::float_placement::para_square_first_fragment_outer_top_px(
                        para, table, self.dpi,
                    )
                    + anchor_line_offset
                    + anchor_line_spacing_before;
                // [#2015] host 텍스트가 pre-emit(pre_emit_visible_rowbreak_host_text)
                // 되어 current_height 를 para_start → para_start+host_h 로 전진시킨 경우,
                // vert_off(para_start 기준 표 오프셋)를 그대로 빼면 host_h 만큼 이중계상되어
                // 앵커가 body 바닥 아래로 밀린다(91.2px 오버플로우). 표의 참 오프셋은
                // current_height 기준 (vert_off − host_h) 이므로 pre-emit host_h 만큼 감액.
                // layout(table_partial.rs) 도 동일 감액을 적용해 typeset 컷과 정합한다.
                let host_h = st
                    .pre_emitted_host_heights
                    .get(&para_idx)
                    .copied()
                    .unwrap_or(0.0);
                // 호스트의 마지막 줄간격을 제외한 내용 끝을 표 예산·배치가 함께 쓴다.
                let host_content_h = st
                    .pre_emitted_host_content_heights
                    .get(&para_idx)
                    .copied()
                    .unwrap_or(host_h)
                    .min(host_h);
                raw.max(host_content_h) - host_h
            } else {
                // [#8810] 빈 쪽을 여는 쪽 기준 표의 첫 조각은 본문 위끝 + 오프셋에서 시작한다.
                crate::renderer::float_placement::page_relative_first_fragment_offset_px(
                    table, self.dpi,
                )
                .filter(|_| {
                    start_cut.is_empty() && st.current_items.is_empty() && st.current_height < 0.5
                })
                .unwrap_or_else(|| {
                    // 쪽 중간에서 나뉘는 쪽 기준 어울림 표는 저장 오프셋 자리까지 내려간다.
                    if start_cut.is_empty() {
                        crate::renderer::float_placement::page_anchored_square_first_fragment_advance_px(
                            table, st.current_height, self.dpi,
                        )
                    } else {
                        0.0
                    }
                })
            }
        };
        // [Task #1860] 빈 host out-of-flow para float(비-TAC, TopAndBottom,
        // vert=Para, v_off>0, host 텍스트 없음)는 para_start + v_off 에 배치되는
        // 개체다(#986/#1088/#157). 같은 문단의 선행 in-flow inline(예: tac 캡션 표,
        // #1855 유사입법례 표의 "참고|유사입법례" 캡션)이 current_height 를 전진시켜도,
        // float 은 para_start 기준에 놓여 세로로 겹치므로 아래로 쓰는 실가용은
        // para_start 기준이다. page_avail 이 current_height 를 빼면 선행 inline 만큼
        // 이중차감 → 분할 예산이 짧아져 RowBreak 컷이 소스 hard_break 보다 조기 발동
        // (공공데이터법 라벨 −23pt / p45 +40.8pt). 이 클래스만 current_height 대신
        // para_start_height 기준으로 예산을 잡는다.
        let is_empty_host_column_float = !is_continuation
            && !table.common.treat_as_char
            && vert_offset_overhead > 0.0
            && !para_has_non_whitespace_text(para);
        let is_stored_coanchored_square = !is_continuation
            && crate::renderer::float_placement::stored_coanchored_square_suffix(para, table);
        let shares_para_origin_below_sibling = !is_continuation
            && crate::renderer::typeset::controls::order::square_table_shares_para_origin_below_sibling(
                para, table,
            );
        let uses_para_anchor = is_empty_host_column_float
            || is_stored_coanchored_square
            || shares_para_origin_below_sibling;
        // A preceding inline control advances flow but does not change the
        // paragraph-relative float anchor. Both capacity boundaries below must
        // consume this same origin, as partial paint's paragraph anchor does.
        let fragment_flow_origin = if uses_para_anchor {
            super::super::super::first_fragment_flow_origin(
                para,
                table,
                budget_para_start_height,
                st.current_height,
                st.current_items
                    .iter()
                    .any(|item| item.para_index() == para_idx),
            )
        } else {
            st.current_height
        };
        let page_avail_raw = if is_continuation {
            // [Task #1937] 연속 페이지는 신선 full-page 를 기준으로 한다(레퍼런스
            // Paginator engine.rs:2502-2503 과 정합). table_available 은 표 *시작*
            // 페이지에서 표 전체 각주(total_footnote)를 available 에서 차감한 값이라,
            // 각주가 많은 큰 RowBreak 표(소상공인 중간보고서 pi=306: 22개 각주 820px →
            // 시작 페이지 잔여 75.8px)가 연속 페이지마다 그 좁은 잔여를 그대로 물려받아
            // 페이지당 ~1행으로 과분할된다(122행 → 188쪽). 표 각주는 첫 fragment fit
            // 판정에서만 보수적으로 예약하고, 연속 페이지는 신선 본문 가용을 쓴다.
            // zone offset·border tolerance 는 유지.
            base_available
                - st.current_zone_y_offset
                - st.layout.pagination_tolerance_px
                - host_before_overhead
                - fragment_outer_bottom_overhead
                - cellbreak_fragment_bottom_reserve
        } else if let Some(footnote_boundary) = first_fragment_actual_footnote_boundary {
            // 일반 RowBreak 표의 safety budget은 첫 fragment에서 보수적으로
            // 40px를 남긴다. 사전에 확인한 저장 표의 전체 수용 또는 빈 첫 물리
            // 조각만 기존 각주 직전까지의 실제 경계를 사용한다. 뒤 조각의
            // 그림·캡션과 각주 유닛은 이 예산에서 미리 소비하지 않는다.
            let origin = if is_stored_coanchored_square {
                fragment_flow_origin
            } else {
                st.current_height
            };
            footnote_boundary
                - origin
                - caption_extra
                - host_before_overhead
                - vert_offset_overhead
                - fragment_outer_bottom_overhead
        } else if uses_para_anchor {
            // out-of-flow float 은 para_start + v_off 에 배치된다(#986/#1088/#157).
            // 같은 문단의 선행 in-flow inline(예: tac 캡션 표)이 current_height 를
            // para_start 위로 밀어도, float 은 para_start+v_off 부터 시작해 그 아래를
            // 전부 쓴다 → 예산 기준은 current_height 가 아니라 참 para_start 다. 선행
            // inline 이 없으면 budget_para_start==current_height 라 종전과 동일(#874 불변).
            //
            // 클램프: 지연(deferred) 배치가 페이지/컬럼 경계를 넘은 뒤 실행되면
            // 저장된 para_start(원 페이지 흐름 좌표)가 새 페이지의 current_height 보다
            // 커져 무효가 된다(pr-1674 pi=27 ci=1: 새 페이지 cur_h=0 에서 stale
            // para_start 583.8 차감 → 예산 −584px → 조기 분할 +1쪽). 참 para_start 는
            // 현재 흐름 높이를 초과할 수 없으므로 current_height 로 상한한다.
            table_available
                - fragment_flow_origin
                - caption_extra
                - host_before_overhead
                - vert_offset_overhead
                - fragment_outer_bottom_overhead
        } else {
            table_available
                - st.current_height
                - caption_extra
                - host_before_overhead
                - vert_offset_overhead
                - fragment_outer_bottom_overhead
        };
        // [#8149] 첫 행 이월 판정(prepare)과 같은 예약이다. 저장 첫 프레임이 있으면 그 높이가
        // 같은 컷을 정하므로(합성은 그 경로) 아래에서 되돌린다 — 한글문서파일형식 38쪽 표 234 는
        // 앞에 저장 줄 없는 제목이라 이 예약을 쓴다. 한/글 2024 합성(바깥 아래 여백 0·141HU ×
        // 바깥 위 여백 75HU 간격 24단계)에서 1.9px 여백도 행 안 컷의 마지막 줄을 넘긴다.
        //
        // 저장 되감김 첫 조각의 꼬리말 여유(`first_fragment_painted_row_footer_guard`)도 같은
        // 쪽 바닥 띠를 남긴다. 두 예약은 겹치므로 여유가 이미 남긴 만큼은 다시 빼지 않는다 —
        // 75544 65쪽 표 619(여유 4px · 바깥 아래 여백 1.9px)는 한/글이 본문 끝 5.9px 위에서
        // 첫 조각을 닫고 넷째 행을 싣는다.
        // 표 안 각주가 쪽 바닥을 각주 영역으로 바꾸면 바깥 아래 여백은 그 위 구분 간격에 든다 —
        // 정책연구용역 174쪽 1×1 표(각주 9개)는 한/글이 각주 영역 위까지 채운다.
        let footnote_bottom = !table_footnotes.is_empty();
        let empty_host_first_fragment_reserve =
            if !footnote_bottom && !is_continuation && cursor_row == 0 && start_cut.is_empty() {
                (crate::renderer::typeset::empty_host_float_first_fragment_reserve_px(
                    para,
                    table,
                    fragment_outer_bottom_overhead,
                    input.prepared.source_text_first_frame_height.is_some(),
                    caption_overhead,
                    caption_is_top,
                    self.dpi,
                ) - first_fragment_painted_row_footer_guard)
                    .max(0.0)
            } else {
                0.0
            };
        let page_avail_raw = page_avail_raw - empty_host_first_fragment_reserve;
        // [#8081] 첫 조각은 0 으로 자르기 전 모자란 몫을 함께 넘긴다(FragmentBudget 주석).
        let first_fragment_shortfall = if is_continuation {
            0.0
        } else {
            (-page_avail_raw).max(0.0)
        };
        let page_avail = page_avail_raw.max(0.0);
        let page_avail = if !is_continuation && start_cut.is_empty() {
            (page_avail - first_fragment_painted_row_footer_guard).max(0.0)
        } else {
            page_avail
        };
        // Original text-frame rows own blank space as well as units. Reserve
        // the same physical column bottom used by partial paint before choosing
        // their row boxes, so paint need not discard a source-owned tail later.
        let (source_frame_bottom, physical_frame_bottom) = if prepared
            .layout_engine
            .stored_table_has_physical_text_frames(table, input.source.styles)
        {
            let body_filling_source_frame =
                crate::renderer::float_placement::stored_body_filling_rowbreak_frame(
                    para,
                    table,
                    st.layout.body_area.height,
                    self.dpi,
                    st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout(),
                    st.profile.session_edited(),
                );
            // 쪽 중간 첫 조각의 전진과 HWPX에 Native 아래 inset을 추가하지 않는다.
            // 두 형식의 이어받기 상자는 모두 바깥 아래 여백을 남긴다.
            // 그 여백까지 행 높이로 수용하면 위 여백을 다시 연 배치가 본문을 넘고,
            // 다음 조각의 남은 선언 높이에서도 아직 소비하지 않은 띠를 빼게 된다.
            // A continued native source row can reserve a blank physical band.
            // Its accepted box must end at the same fragment bottom as paint,
            // including when several rows share that page. Otherwise emit
            // records a larger box and wrongly subtracts it from the terminal
            // row's independently declared remaining height.
            let native_source_frame =
                st.profile.hwp5_stored_pagination_layout() && table.row_count > 1;
            // 병합 칸이 있는 HWP5 저장 표의 내용 컷 예산은 비끝 조각 inset 없이 바깥 아래 여백
            // 선까지다. 한/글 2020·2022·2024 PDF 1342000 149쪽은 행 36·37 의 병합 칸이 걸친
            // 행 40 첫 줄(내용+패딩 19.76px)을 그 쪽에 두고 아래 괘선을 716.0px(본문 718.2 −
            // 바깥 아래 1.88)에 긋는다. inset 을 빼면 남은 방이 19.25px 라 행을 넘겨 뒤 쪽이
            // 모두 밀렸다. 재조판 일반 행 프레임(#7642 #7028 3쪽)과 통째로 받은 끝 행의 닫는 선은
            // 각자의 경로에서 inset 을 유지한다.
            let spanning_native_source_frame =
                native_source_frame && table.cells.iter().any(|cell| cell.row_span > 1);
            let source_bottom =
                if body_filling_source_frame || single_cell_page_fragment || native_source_frame {
                    crate::renderer::float_placement::rowbreak_fragment_frame_bottom(
                        table,
                        st.inline_flow_column().height,
                        self.dpi,
                        body_filling_source_frame || spanning_native_source_frame,
                    )
                } else if st.profile.hwpx_stored_layout() {
                    st.inline_flow_column().height
                        - hwpunit_to_px(i32::from(table.outer_margin_bottom), self.dpi)
                } else {
                    st.inline_flow_column().height
                };
            // 쪽 중간의 첫 조각은 기존 fit 예산을 유지한다. 반복 프레임 하단은
            // 그 첫 수용 상자의 종료 인증에도 쓰되, 내용 컷의 예산으로 바꾸지 않는다.
            let source_bottom =
                source_bottom - input.start.stored_fragment_body_bottom_inset.unwrap_or(0.0);
            let fit_bottom =
                if is_continuation || body_filling_source_frame || single_cell_page_fragment {
                    source_bottom
                } else {
                    st.inline_flow_column().height
                };
            (Some(source_bottom), Some(fit_bottom))
        } else {
            (None, None)
        };
        let captioned_current_placement = self.query_captioned_column_rowbreak_placement(
            st,
            para,
            table,
            host_before_overhead,
            0.0,
            deferred_anchor_consumed,
        );
        let captioned_object_frame = captioned_current_placement.is_some();
        let fragment_placement = closed_source_frame_placement
            .or_else(|| {
                prepared.host_placement.map(|original| {
                    if !is_continuation
                        && prepared.host_frame
                            == (
                                st.pages.len(),
                                st.current_column,
                                st.current_zone_y_offset.to_bits(),
                            )
                    {
                        original
                    } else {
                        // 배치가 확정 원점을 받으면 조각 상자 규칙을 다시 적용하지 않는다. 1×1 표의
                        // 이어받기 조각이 쪽 위에서 여는 바깥 위 여백을 예산이 세지 않는 계보도 같은
                        // 여백을 원점에 싣는다(docs#78 9·10쪽: 한/글 2020 Print 위 괘선 = 본문 위 + 141HU).
                        let outer_top = hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
                        let reopened_outer_top = if is_continuation
                            && !recursive_overlay_frame
                            && st.current_height <= 0.5
                            && host_before_overhead + 0.01 < outer_top
                            && std::ptr::eq(row_geometry_table, table)
                            && crate::renderer::float_placement::native_single_cell_rowbreak_page_fragment(
                                true, table,
                            )
                        {
                            outer_top - host_before_overhead
                        } else {
                            0.0
                        };
                        let table_top =
                            st.current_height + host_before_overhead + reopened_outer_top;
                        // 첫 조각 전체가 이월된 경우에도 이전 frame의 거리를 재가산하지 않는다.
                        let unanchored_fragment =
                            crate::renderer::float_placement::ParagraphFloatPlacement {
                                // 계산한 빈 호스트 글줄은 첫 조각이 이미 소비했다.
                                // 이어받기 끝에 그 줄 높이를 다시 적용하면 짧은
                                // 마지막 물리 띠 뒤의 본문이 불필요하게 내려간다.
                                flow: match original.flow {
                                    crate::renderer::float_placement::ParagraphFloatFlow::ComputedEmptyHost { .. }
                                        if is_continuation =>
                                    {
                                        crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost
                                    }
                                    flow => flow,
                                },
                                anchor_y: st.current_height,
                                stored_host_origin: None,
                                stored_successor_line_origin: None,
                                table_left: None,
                                table_top,
                                occupied_bottom: table_top,
                            };
                        // 내용 소비 없이 이월한 첫 유닛은 원래 문단 오프셋을 계속 소유한다.
                        // 이어받기 조각은 그 앵커를 이미 소비했다.
                        captioned_current_placement
                            .filter(|_| !is_continuation)
                            .unwrap_or(unanchored_fragment)
                    }
                })
            })
            .or_else(|| {
                // An opening deferred without consuming its first row owns the
                // caption in the new column, even if the old column had no plan.
                (!is_continuation && cursor_row == 0 && start_cut.is_empty())
                    .then_some(captioned_current_placement)
                    .flatten()
            });
        // A resolved host origin is shared with paint. Single-cell fragments
        // open their top margin here once, so the replacement budget cannot
        // silently lose the margin that table_partial would add afterwards.
        let single_cell_fragment_shape =
            crate::renderer::float_placement::native_single_cell_rowbreak_page_fragment(
                self.profile.get().hwp5_stored_pagination_layout(),
                table,
            ) && std::ptr::eq(row_geometry_table, table);
        let fragment_placement = fragment_placement.map(|mut p| {
            if single_cell_fragment_shape
                && !is_continuation
                && !crate::renderer::float_placement::reflow_empty_table_host(para, table)
                && prepared.host_frame
                    == (
                        st.pages.len(),
                        st.current_column,
                        st.current_zone_y_offset.to_bits(),
                    )
            {
                // 배치 계획이 만든 앵커에서 이미 위 여백을 열었으면 다시 더하지 않는다.
                // 준비 뒤 저장 줄 원점으로 보정된 현재 커서는 원래 계획의 소유 근거가
                // 아니다. 그 커서와 비교하면 기존 위 여백을 미소비로 오인하여 첫 조각을
                // 내리고, 들어갈 저장 글줄도 다음 쪽으로 보낸다.
                let margin = hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
                // 문단 기준 양수 오프셋도 계획이 이미 소비한 거리다. 그 거리를
                // 여백 미소비로 오인하면 위 여백만큼 첫 조각을 다시 내린다.
                // 앵커 자체가 오프셋을 소유한 기존 형태도 그대로 인정한다.
                let host_origin = p.anchor_y + host_before_overhead;
                // [#9479] host 글을 먼저 배치했으면 `vert_offset_overhead` 는 그 높이만큼
                // 줄어 있다(#2015). 계획의 앵커는 host 글 앞이므로 계획이 소비한 거리는 줄기
                // 전 오프셋이다. 줄어든 값과만 견주면 이미 연 위 여백을 한 번 더 연다 —
                // 교육부 선발 계획 발췌본 1쪽: 계획 위끝 = 앵커 + 오프셋 3115HU + 바깥 위
                // 140HU 인데 280HU 로 내려가 한/글 Print 보다 2.2px 아래였다.
                let pre_emitted_host_height = st
                    .pre_emitted_host_heights
                    .get(&para_idx)
                    .copied()
                    .unwrap_or(0.0);
                let opened_by_flow = ((p.table_top - host_origin).abs() <= 0.01
                    || (p.table_top - host_origin - vert_offset_overhead).abs() <= 0.01
                    || (pre_emitted_host_height > 0.0
                        && (p.table_top
                            - host_origin
                            - vert_offset_overhead
                            - pre_emitted_host_height)
                            .abs()
                            <= 0.01))
                    && host_before_overhead + 0.01 >= margin;
                if !opened_by_flow {
                    p.table_top += margin;
                }
            }
            p
        });
        // 온전한 행을 실제 높이로 소비하는 저장 되감김 조각은 새 물리 프레임에서
        // 바깥 상자를 다시 연다. 이 원점과 끝 여백을 예산·확정·배치가 함께 소비한다.
        // 행 내부 컷과 쪽 중간 조각은 해당 원점을 이미 소유하므로 재개하지 않는다.
        let fragment_placement = fragment_placement.or_else(|| {
            (!is_continuation && cursor_row == 0 && start_cut.is_empty())
                .then(|| {
                    self.query_pre_emitted_caption_rowbreak_placement(st, para_idx, para, table)
                })
                .flatten()
        });
        // 실제 첫 행 이월 사실을 예산과 같은 출력 원점에 반영한다.
        // 새 쪽의 표 바깥 위 여백은 한 번 열고 문단 오프셋은 다시 더하지 않는다.
        let fragment_placement = fragment_placement.or_else(|| {
            deferred_anchor_consumed.then(|| {
                // 첫 조각 overhead가 바깥 위 여백을 이미 포함한다.
                let top = st.current_height + host_before_overhead;
                crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: st.current_height,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top,
                }
            })
        });
        // 수용 검사 중 내용 소비 없이 새 쪽으로 이월한 통째 표도 같은
        // 저장 앵커 계획을 다시 조회한다. 예산 원점과 확정 출력이 갈라지지 않는다.
        let fragment_placement = fragment_placement.or_else(|| {
            (!is_continuation && cursor_row == 0 && start_cut.is_empty())
                .then(|| {
                    self.query_stored_whole_flow_anchor(
                        st,
                        para_idx,
                        input.source.control_index,
                        para,
                        table,
                        0.0,
                    )
                })
                .flatten()
        });
        // 같은 줄의 인라인 형제 뒤에서도 부동 표의 문단 앵커는 유지한다.
        // 이 원점으로 남은 예산을 다시 계산하고 emit이 paint에 그대로 전달한다.
        let fragment_placement = fragment_placement.or_else(|| {
            self.coanchored_first_fragment_origin(
                st,
                input,
                host_before_overhead,
                vert_offset_overhead,
            )
        });
        // 위쪽 어울림 표와 문단 원점을 함께 쓰는 첫 조각도 예산의 원점을 배치에 그대로 전달한다.
        let fragment_placement = fragment_placement.or_else(|| {
            ((shares_para_origin_below_sibling || sibling_carried_table)
                && cursor_row == 0
                && start_cut.is_empty())
            .then(|| {
                let top = fragment_flow_origin + host_before_overhead + vert_offset_overhead;
                crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: fragment_flow_origin,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top,
                }
            })
        });
        let fragment_placement = fragment_placement.or_else(|| {
            (!is_continuation
                && cursor_row == 0
                && start_cut.is_empty()
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && st.current_zone_y_offset.abs() < f64::EPSILON
                && table_footnotes.is_empty()
                && st.current_footnote_height <= 0.0
                && !self.render_normalization.table_text_reflowed(table)
                && table.cells.iter().all(|cell| !cell.dirty_flag))
            .then(|| {
                let previous = input.source.paragraphs_all.get(para_idx.checked_sub(1)?)?;
                let before = input.source.styles.para_styles
                    .get(para.para_shape_id as usize)?.spacing_before;
                crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_empty_overlay_host(
                    previous, para, table, st.current_height, before,
                    st.vpos_page_base.unwrap_or(0), self.dpi,
                )
            })
            .flatten()
        });
        let mut fragment_placement = fragment_placement.or_else(|| {
            let spacing_before = input
                .source
                .styles
                .para_styles
                .get(para.para_shape_id as usize)
                .map_or(0.0, |style| style.spacing_before.max(0.0));
            // An original source frame can start after the preceding visible
            // line's trailing gap, while sequential flow has already discarded
            // that gap. The original host ladder and an internal cell reset
            // prove the first physical frame; pass its origin to fit and paint.
            let source_chain_origin = (st.profile.hwp5_stored_pagination_layout()
                && !st.profile.session_edited()
                && !is_continuation
                && cursor_row == 0
                && start_cut.is_empty()
                && table_footnotes.is_empty()
                && st.current_footnote_height <= 0.0
                && !para_has_visible_text(para)
                && !para.stored_text_partition_is_dirty()
                && !para.cell_format_vpos_dirty
                && matches!(
                    para.controls.as_slice(),
                    [crate::model::control::Control::Table(_)]
                )
                && para.line_segs.len() == 1
                && !is_synthetic_line_seg(&para.line_segs[0])
                && (table.cells.iter().all(|cell| cell.row_span == 1)
                    || self.stored_cell_page_frames_require_split(table, input.source.styles))
                && table.cells.iter().all(|cell| {
                    !cell.dirty_flag
                        && cell.paragraphs.iter().all(|paragraph| {
                            !paragraph.stored_text_partition_is_dirty()
                                && !paragraph.cell_format_vpos_dirty
                        })
                })
                && table.common.height > 0
                && table.common.height <= i32::MAX as u32
                && !table.common.treat_as_char
                && crate::renderer::typeset::is_para_topbottom_float(&table.common)
                && (table.common.vertical_offset as i32) >= 0
                && table.caption.is_none()
                && !self.render_normalization.table_text_reflowed(table)
                && (prepared.stored_declares_table_split
                    || self.stored_cell_page_frames_require_split(table, input.source.styles))
                && st.current_zone_y_offset.abs() < f64::EPSILON)
                .then(|| {
                    let previous = input.source.paragraphs_all.get(para_idx.checked_sub(1)?)?;
                    let next = input.source.paragraphs_all.get(para_idx + 1)?;
                    let last = previous.line_segs.last()?;
                    let line = &para.line_segs[0];
                    // [#8480] 연속으로 자리 차지하는 표의 빈 앵커도 문단 뒤 간격까지
                    // 포함하여 다음 저장 줄을 열 수 있다. 앞 표가 끝나고 내부 칸이
                    // 다시 시작하는 첫 조각만 이 축에서 쪽 나눔과 배치를 함께 계산한다.
                    if let [crate::model::control::Control::Table(prev)] = previous.controls.as_slice() {
                        let after = input.source.styles.para_styles
                            .get(previous.para_shape_id as usize)?.spacing_after;
                        let step = i64::from(last.line_height) + i64::from(last.line_spacing)
                            + ((after + spacing_before) * 7200.0 / self.dpi).round() as i64;
                        let origin = hwpunit_to_px(
                            line.vertical_pos.saturating_sub(st.vpos_page_base.unwrap_or(0)), self.dpi,
                        ) - spacing_before;
                        return (previous.text.is_empty()
                            && previous.line_segs.len() == 1
                            && !previous.stored_text_partition_is_dirty()
                            && !previous.cell_format_vpos_dirty
                            && !is_synthetic_line_seg(last)
                            && crate::renderer::typeset::is_para_topbottom_float(&prev.common)
                            && i64::from(last.vertical_pos) + step == i64::from(line.vertical_pos)
                            && origin >= st.current_height
                            && origin + host_before_overhead + vert_offset_overhead
                                + hwpunit_to_px(table.common.height as i32, self.dpi)
                                <= st.available_height())
                        .then_some(origin);
                    }
                    if table.common.vertical_offset != 0 || !previous.controls.is_empty()
                        || !para_has_visible_text(previous)
                        || previous.stored_text_partition_is_dirty()
                        || previous.cell_format_vpos_dirty
                        || is_synthetic_line_seg(last)
                        || next.stored_text_partition_is_dirty()
                        || next.cell_format_vpos_dirty
                        || !next.line_segs.first().is_some_and(|next_line| {
                            !is_synthetic_line_seg(next_line)
                                // A single-row local reset is not enough to own
                                // two complete physical frames. Authenticate
                                // their total height with the successor too.
                                && ((table.row_count > 1
                                    && next_line.vertical_pos < line.vertical_pos)
                                    || crate::renderer::float_placement::stored_two_frame_successor_origin_hu(
                                        table, next,
                                    ).is_some())
                        })
                    {
                        return None;
                    }
                    let before_hu = (spacing_before * 7200.0 / self.dpi).round() as i64;
                    let expected = i64::from(last.vertical_pos)
                        + i64::from(last.line_height)
                        + i64::from(last.line_spacing)
                        + before_hu;
                    let origin = hwpunit_to_px(
                        line.vertical_pos
                            .saturating_sub(st.vpos_page_base.unwrap_or(0)),
                        self.dpi,
                    ) - spacing_before;
                    (expected == i64::from(line.vertical_pos)
                        && origin >= st.current_height
                        && origin
                            + host_before_overhead
                            + hwpunit_to_px(table.common.height as i32, self.dpi)
                            <= st.available_height())
                    .then_some(origin)
                })
                .flatten();
            if let Some(origin) = source_chain_origin {
                let top = origin + host_before_overhead + vert_offset_overhead;
                return Some(crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: origin,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top,
                });
            }
            (prepared.stored_rewinding_rowbreak_uses_painted_row_footprint
                && start_cut.is_empty()
                && ((!is_continuation && cursor_row == 0)
                    || (is_continuation && st.current_height <= 0.5)))
                .then(|| {
                    // 첫 조각은 이미 예약한 문단 앞 여백과 오프셋을 배치에도 전달한다.
                    // 새 쪽의 이어받기 조각은 바깥 위 여백을 다시 연다.
                    let top = st.current_height
                        + if is_continuation {
                            hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
                        } else {
                            host_before_overhead + vert_offset_overhead
                        };
                    crate::renderer::float_placement::ParagraphFloatPlacement {
                        flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                        anchor_y: st.current_height,
                        stored_host_origin: None,
                        stored_successor_line_origin: None,
                        table_left: None,
                        table_top: top,
                        occupied_bottom: top,
                    }
                })
        });
        // The saved origin has already been accepted in this physical frame.
        // Carry that result to paint rather than querying it again against a
        // potentially different column after the row cut has been reserved.
        fragment_placement = fragment_placement.or_else(|| {
            accepted_first_fragment_origin.map(|origin| {
                let top = origin + host_before_overhead + vert_offset_overhead;
                crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: origin,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top,
                }
            })
        });
        // A certified original object frame keeps its row origins when its
        // unused closing band is shortened. It can consequently use the
        // partial-table path even though no content was split. Carry the
        // accepted opening origin too: partial paint must not independently
        // drop the top margin already reserved by this budget on a new column.
        fragment_placement = fragment_placement.or_else(|| {
            (!is_continuation
                && cursor_row == 0
                && start_cut.is_empty()
                && !st.profile.session_edited()
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !self.render_normalization.table_text_reflowed(table)
                && crate::renderer::float_placement::stored_plain_object_row_frame_heights(table)
                    .is_some())
            .then(|| {
                let top = fragment_flow_origin + host_before_overhead + vert_offset_overhead;
                crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: fragment_flow_origin,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top,
                }
            })
        });
        // 빈 호스트의 문단 기준 오프셋 표(#1860)는 첫 조각 예산을 `문단 시작 + 앞 여백 +
        // 오프셋` 아래로 잡는다. paint 도 같은 원점에서 그려야 컷과 괘선이 어긋나지 않는다 —
        // 전달하지 않으면 앞 여백(바깥 위 여백)만큼 위에 그려진다(#4599, 1790387 20쪽).
        // 호스트 프레임을 떠나 이월된 조각은 문단 원점이 그 쪽에 없으므로 대상이 아니다.
        // 예산의 계산 원점은 호스트 첫 저장 줄을 이 단의 저장 원점으로 옮긴 위치와 같을 때만
        // 문단 원점으로 인증한다. 앞 내용의 누적 오차로 둘이 다르거나 저장 원점이 없으면 전달하지
        // 않는다(148751598 1쪽: 저장 원점 없음, 계산 163.5 / 저장 줄 155.5 — 전달하면 괘선이
        // 정본보다 7.5px 아래).
        let on_host_frame = prepared.host_frame
            == (
                st.pages.len(),
                st.current_column,
                st.current_zone_y_offset.to_bits(),
            );
        let flow_origin_matches_stored_line = para.line_segs.first().is_some_and(|line| {
            st.vpos_page_base
                .map(|base| (base, st.vpos_col_anchor))
                .or(st.vpos_stored_column_origin)
                .and_then(|(base, column_origin)| {
                    line.vertical_pos.checked_sub(base).map(|position| {
                        column_origin + crate::renderer::hwpunit_to_px(position, self.dpi)
                    })
                })
                .is_some_and(|origin| (origin - fragment_flow_origin).abs() <= self.dpi / 7200.0)
        });
        fragment_placement = fragment_placement.or_else(|| {
            (is_empty_host_column_float
                && on_host_frame
                && flow_origin_matches_stored_line
                && cursor_row == 0
                && start_cut.is_empty())
            .then(|| {
                let top = fragment_flow_origin + host_before_overhead + vert_offset_overhead;
                crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: fragment_flow_origin,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top,
                }
            })
        });
        // 저장 줄 없는 표 전용 호스트는 계산 흐름 원점을 소유한다.
        // 각 조각 예산이 예약한 앞 여백과 오프셋을 paint에도 같은 원점으로 전달한다.
        // 그렇지 않으면 컷은 여백을 빼고 정해지지만 괘선은 여백만큼 위에 그려진다.
        fragment_placement = fragment_placement.or_else(|| {
            (crate::renderer::para_has_no_stored_line_segs(para)
                && ((!para_has_non_whitespace_text(para) && para.controls.len() == 1)
                    // 계산한 글자·공백 host도 같은 그림 행의 원점을 소유한다.
                    // 첫 opening은 host 줄과 같은 원점을 공유한다. 이어받은 조각은
                    // 기존 조각 배치가 위 여백을 소비하므로 host의 NextLine 점유까지
                    // 다시 전달하면 종료 뒤 본문에 그 여백이 한 번 더 붙는다.
                    || (!is_continuation
                        && crate::renderer::is_unstored_whitespace_object_host(para)
                        && table.cells.iter().any(
                            crate::renderer::height_measurer::unstored_square_picture_cell_owns_padding,
                        )))
                && !table.common.treat_as_char
                && crate::renderer::typeset::is_para_topbottom_float(&table.common)
                && table.caption.is_none())
            .then(|| {
                let top = st.current_height + host_before_overhead + vert_offset_overhead;
                crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: st.current_height,
                    stored_host_origin: None,
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: top,
                    occupied_bottom: top,
                }
            })
        });
        // 이미 소비한 후속 첫 조각 뒤의 줄이 종료 표의 아래 바깥여백을 소유한다.
        // 현재 실제 행 높이로 닫히는 경우만 마지막 행 수용 예산에 포함한다.
        // 시작 행은 그 행의 물리 상자 전체를, 앞 조각이 내용을 다 소비하고 넘긴 빈 띠로
        // 시작하면 그 띠(`start_row_height_override`)만 남은 높이로 센다. 띠로 시작하는 끝
        // 조각도 같은 저장 줄로 아래 바깥여백을 닫는다(1480000-201900698 표 14: 띠 23.04 +
        // 2행 45.36 + 위·아래 여백 = 후속 vpos 5696 HU).
        let start_row_remaining = if start_cut.is_empty() {
            cut_row_h.get(cursor_row).copied()
        } else {
            input.start.start_row_height_override.filter(|_| {
                !input.start.start_cut_is_block
                    && prepared.layout_engine.row_cut_consumes_all_ordinary_units(
                        table,
                        cursor_row,
                        start_cut,
                        input.source.styles,
                    )
            })
        };
        if let Some(start_row_remaining) = start_row_remaining
            .filter(|_| is_continuation && std::ptr::eq(row_geometry_table, table))
        {
            if let Some(next) = input.source.paragraphs_all.get(para_idx + 1) {
                let remaining_height = start_row_remaining
                    + cut_row_h.iter().skip(cursor_row + 1).sum::<f64>()
                    + cs * row_count.saturating_sub(cursor_row + 1) as f64;
                let top = fragment_placement.map_or(
                    st.current_height + host_before_overhead + vert_offset_overhead,
                    |placement| placement.table_top,
                );
                let consumed_host = prepared.host_frame
                    != (
                        st.pages.len(),
                        st.current_column,
                        st.current_zone_y_offset.to_bits(),
                    );
                let stored_continuation = (st.profile.hwpx_stored_layout()
                    || st.profile.hwp5_stored_pagination_layout())
                    && !st.profile.session_edited()
                    && st.col_count == 1
                    && !self.render_normalization.table_text_reflowed(table);
                let margin = match st.prefilled_line_prefixes.get(&(para_idx + 1)) {
                    Some(&start_line) if start_line > 0 && fragment_placement.is_some() =>
                        crate::renderer::float_placement::stored_terminal_rowbreak_outer_margin_after_prefix_px(
                            para, next, table, start_line, top + remaining_height, self.dpi,
                        ),
                    _ if stored_continuation =>
                        crate::renderer::float_placement::stored_terminal_rowbreak_outer_margin_with_consumed_host_px(
                            para, next, table, top + remaining_height, consumed_host, self.dpi,
                        ),
                    _ => None,
                };
                if let Some(margin) = margin {
                    // 마지막 행을 수용하기 전에 뒤 원본 줄이 증명한 여백을 예약한다.
                    // 같은 배치 계획을 확정 단계로 넘겨 흐름 끝도 함께 닫는다.
                    terminal_outer_bottom_overhead = terminal_outer_bottom_overhead.max(margin);
                    let placement = fragment_placement.get_or_insert(
                        crate::renderer::float_placement::ParagraphFloatPlacement {
                            flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                            anchor_y: st.current_height,
                            stored_host_origin: None,
                            stored_successor_line_origin: None,
                            table_left: None,
                            table_top: top,
                            occupied_bottom: top,
                        },
                    );
                    // 뒤 줄이 종료 상자를 닫는 원본은 배제 영역 안으로 흐르지 않는다.
                    // 실제 배치에서도 예약한 끝점을 다음 줄의 흐름 원점으로 사용한다.
                    placement.flow = crate::renderer::float_placement::ParagraphFloatFlow::NextLine;
                }
            }
        }

        // 앞 형제 표에서 이미 소비한 문단 오프셋은 새 쪽의 첫 조각에 다시
        // 붙이지 않는다. 위 예산만 0으로 처리하고 원점을 전달하지 않으면
        // paint가 문단 오프셋을 다시 적용해 같은 조각이 예약 영역 밖에 놓인다.
        // 유효한 저장/캡션 원점은 그대로 우선하며, 없는 경우에만 예산이 쓰는
        // 현재 프레임의 원점을 확정 배치와 공유한다.
        if fragment_placement.is_none() && (anchor_offset_already_spent || closes_blank_source_row)
        {
            let top = st.current_height + host_before_overhead;
            fragment_placement = Some(crate::renderer::float_placement::ParagraphFloatPlacement {
                flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                anchor_y: st.current_height,
                stored_host_origin: None,
                stored_successor_line_origin: None,
                table_left: None,
                table_top: top,
                occupied_bottom: top,
            });
        }
        if let Some((left, _)) = stored_square_fragment_margins {
            let top = st.current_height + host_before_overhead + vert_offset_overhead;
            fragment_placement.get_or_insert(ParagraphFloatPlacement {
                flow: ParagraphFloatFlow::Exclusion,
                anchor_y: st.current_height,
                stored_host_origin: None,
                stored_successor_line_origin: None,
                table_left: Some(left),
                table_top: top,
                occupied_bottom: top,
            });
        }
        // 앞 표가 이 쪽으로 이월된 뒤 붙은 빈 앵커의 저장 줄은 실제
        // 앞 표 끝에 닫힌다. 본문 괘선은 그 줄의 기준선 + 세로 오프셋,
        // 위 캡션은 그 괘선 앞의 독립 블록을 소유한다. 저장 첫 조각 높이도
        // 완전한 행 끝과 일치할 때만 이 좌표를 예산과 paint에 공급한다.
        let stored_baseline_caption = if fragment_placement.is_none()
            && !is_continuation
            && cursor_row == 0
            && start_cut.is_empty()
            && caption_extra > 0.0
            && std::ptr::eq(row_geometry_table, table)
        {
            self.stored_baseline_caption_placement(st, &input, caption_extra)
        } else {
            None
        };
        fragment_placement = fragment_placement.or(stored_baseline_caption);
        let page_avail = fragment_placement.map_or(page_avail, |p| {
            let boundary = if is_continuation
                || prepared.host_frame
                    != (
                        st.pages.len(),
                        st.current_column,
                        st.current_zone_y_offset.to_bits(),
                    ) {
                st.available_height() - st.layout.pagination_tolerance_px
            } else {
                first_fragment_actual_footnote_boundary.unwrap_or(table_available)
            };
            (boundary
                - p.table_top
                - caption_extra
                - empty_host_first_fragment_reserve
                - if captioned_object_frame {
                    // 종료 캡션 여백은 마지막 유닛에만 속한다.
                    // 스캔에서 해당 유닛을 수용할 때 함께 예약한다.
                    fragment_outer_bottom_overhead
                } else {
                    fragment_outer_bottom_overhead
                }
                - if !is_continuation && start_cut.is_empty() {
                    first_fragment_painted_row_footer_guard
                } else {
                    0.0
                }
                - cellbreak_fragment_bottom_reserve)
                .max(0.0)
        });

        // 실제 배치 원점이 위의 기본 예산을 대체한 뒤에도 원본 물리 프레임의
        // 하단을 보존한다. 원점 확정 전에만 여백을 빼면 그 대체가 예약을 덮어써,
        // 행 스캐너와 셀 외곽선이 바깥 아래 여백까지 소비한다.
        let page_avail = physical_frame_bottom.map_or(page_avail, |bottom| {
            let top = fragment_placement.map_or(
                fragment_flow_origin + host_before_overhead + vert_offset_overhead,
                |placement| placement.table_top,
            );
            page_avail.min((bottom - top - caption_extra).max(0.0))
        });

        // A resolved visible-host origin replaces the default budget above;
        // retain the physical bottom inset in that replacement as well.
        // Empty-host stored cuts keep their existing advance-height budget:
        // its final line spacing is not painted content. Subtracting the box
        // inset from that mid-page advance rejects valid source units
        // (80168 157->158 pages, rowbreak-problem-pages 18->19).
        let single_cell_box_height = fragment_placement
            .filter(|_| single_cell_page_fragment)
            .map(|p| {
                let box_bottom = crate::renderer::float_placement::single_cell_page_fragment_bottom(
                    table,
                    st.available_height(),
                    self.dpi,
                );
                (box_bottom - p.table_top).max(0.0)
            });
        let page_avail = if let Some(box_height) = single_cell_box_height {
            page_avail.min((box_height - caption_extra).max(0.0))
        } else {
            page_avail
        };

        // 나뉜 표의 저장 높이는 첫 조각의 높이다. 그 높이가 1pt 여유 안에서 끝나면 한/글도 그 행까지 담은
        // 조각이므로 여유를 다시 빼지 않는다. 빼면 편집 화면과 한/글이 담은 마지막 행이 다시 열 때만 넘어간다.
        let page_avail = if !is_continuation && cursor_row == 0 && start_cut.is_empty() {
            let saved = hwpunit_to_px(table.common.height.min(i32::MAX as u32) as i32, self.dpi);
            if saved > page_avail && saved <= page_avail + cellbreak_fragment_bottom_reserve {
                saved
            } else {
                page_avail
            }
        } else {
            page_avail
        };

        // RowBreak 표의 common.height가 전체 표가 아니라 첫 physical fragment를
        // 저장할 수 있다. 저장 anchor가 현재 flow와 같고 declared bottom이 이
        // fragment bound 안에 있을 때만 source frame을 행 경계 후보로 쓴다.
        // host spacing과 paint inset은 source object 좌표가 아니므로 섞지 않는다.
        let source_first_fragment_flow_bottom = table_available;
        let scan_row_count = if !is_continuation && cursor_row == 0 && start_cut.is_empty() {
            prepared.source_cellbreak_row_end.unwrap_or(row_count)
        } else {
            row_count
        };
        let saved_first_fragment_source_frame = if !is_continuation
            && cursor_row == 0
            && start_cut.is_empty()
            && first_fragment_painted_row_footer_guard <= 0.0
            && !table.common.treat_as_char
            && crate::renderer::typeset::is_para_topbottom_float(&table.common)
            && table.common.height <= i32::MAX as u32
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && (row_count > 1
                || input
                    .source
                    .paragraphs_all
                    .get(para_idx + 1)
                    .is_some_and(|next| {
                        crate::renderer::stored_float_anchor::stored_single_row_first_frame(
                            para, next, table,
                        )
                    }))
            // 칸 안 각주는 이 저장 첫 조각 상자를 무효로 만들지 않는다. 한/글은 각주 영역을
            // 예약한 본문에서 표를 나눈 뒤 그 조각 높이를 저장하므로, 각주가 있어도 저장 상자가
            // 첫 조각의 물리 경계다(한/글 2020 Print 1312000-201400067 119쪽: 저장 13066HU 상자가
            // 7행 병합 칸의 7줄까지 담고, 각주 169번은 같은 쪽 각주 영역에 놓인다).
            && table.common.height > 0
            && table.common.height <= i32::MAX as u32
            && std::ptr::eq(row_geometry_table, table)
        {
            para.line_segs
                .iter()
                .find(|seg| !is_synthetic_line_seg(seg))
                .and_then(|seg| {
                    let base = st.vpos_page_base.unwrap_or(0);
                    let anchor_hu = seg.vertical_pos.saturating_sub(base);
                    let anchor_px = hwpunit_to_px(anchor_hu, self.dpi);
                    let flow_bottom_hu =
                        anchor_hu.saturating_add(table.common.height.min(i32::MAX as u32) as i32);
                    let flow_bottom_px = hwpunit_to_px(flow_bottom_hu, self.dpi);
                    // 저장 가시 줄의 앵커와 실제 배치가 확정한 같은 앵커를 비교한다.
                    // 제목 선방출을 뺀 문단 시작은 앞 간격을 포함하지 않을 수 있다.
                    // 배치 계획이 없는 기존 흐름 경로만 선방출 전 원점을 사용한다.
                    let flow_host_start = st.current_height
                        - st.pre_emitted_host_heights
                            .get(&para_idx)
                            .copied()
                            .unwrap_or(0.0);
                    let actual_anchor = fragment_placement
                        .and_then(|placement| placement.stored_host_origin)
                        .unwrap_or(flow_host_start);
                    let frame_height =
                        hwpunit_to_px(table.common.height.min(i32::MAX as u32) as i32, self.dpi);
                    // 호스트 내용이 원점을 전진시켰다면 저장 앵커의 끝만으로
                    // 현재 본문에서 프레임을 수용할 수 있다고 판단하지 않는다.
                    // 행 예산과 그리기가 공유하는 실제 원점에서도 경계를 확인한다.
                    let placed_frame_fits = fragment_placement.is_none_or(|placement| {
                        placement.table_top + frame_height
                            <= source_first_fragment_flow_bottom + 0.5
                    });
                    // 저장 첫 조각 상자는 표가 저장 자리(앵커 + 세로 오프셋)에 놓일 때의 분할이다.
                    // 앞 표에 밀려 오프셋을 잃고 다른 자리에서 시작한 표는 그 상자를 쓰지 않는다
                    // (07362 261쪽: 오프셋 30368HU 표가 새 쪽 맨 위에서 시작, 한/글 2020 Print 는
                    // 쪽을 채워 나눈다).
                    let vertical_offset_px = hwpunit_to_px(
                        crate::renderer::float_placement::signed_hwpunit(
                            table.common.vertical_offset,
                        )
                        .max(0),
                        self.dpi,
                    );
                    let source_offset_honored = vertical_offset_px <= 0.5
                        || fragment_placement.is_none_or(|placement| {
                            let top = if stored_baseline_caption.is_some() {
                                placement.table_top + caption_extra
                            } else {
                                placement.table_top
                            };
                            top + 0.5 >= actual_anchor + vertical_offset_px
                        });
                    if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
                        eprintln!(
                            "TABLE_STORED_FIRST_FRAME: pi={} source_anchor={:.8} flow_host={:.8} placement={:?} frame={:.8} fits={}",
                            para_idx, anchor_px, flow_host_start, fragment_placement,
                            frame_height, placed_frame_fits,
                        );
                    }
                    // [#8149] 저장 앵커는 host 의 **줄** 위치(앞 간격 뒤)다. 배치 계획이 없는
                    // 흐름 원점은 앞 간격 전의 문단 위끝이라, 그 간격을 더해 같은 줄 위치끼리
                    // 견준다(한글문서파일형식 38쪽 표 234: 저장 681.03 = 흐름 674.41 + 6.67).
                    // 이 차이로 저장 첫 조각 프레임(선언 높이 = 첫 조각, #7147)을 버려 한/글보다
                    // 한 행을 더 받았다.
                    let host_line_anchor = if fragment_placement
                        .and_then(|placement| placement.stored_host_origin)
                        .is_some()
                    {
                        actual_anchor
                    } else {
                        actual_anchor
                            + input
                                .source
                                .styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |style| style.spacing_before.max(0.0))
                    };
                    // HWPX에서 앞 간격을 복원해 처음 인정하는 앵커는 선언 높이가
                    // 실제 행 경계를 증언할 때만 사용한다. 부분 행 안에서 끝나는
                    // 선언은 흐름과 paint를 늘릴 수 있다. HWP5 저장 프레임은
                    // 제목 행만 남기는 원본 분할도 인증하므로 기존 판정을 유지한다.
                    let declared_row_boundary = cut_row_h
                        .iter()
                        .take(row_count)
                        .enumerate()
                        .scan(0.0, |height, (row, row_height)| {
                            *height += row_height + if row > 0 { cs } else { 0.0 };
                            Some(*height)
                        })
                        .any(|height| (height - frame_height).abs() <= 1.0);
                    // 저장 첫 조각의 끝이 밀리기 전 쪽의 바닥이고 지금 쪽에는 그 아래로 자리가
                    // 남으면, 이 상자는 옛 쪽 끝의 기록이라 지금 조각을 닫지 않는다(한/글 2020:
                    // 국제공동연구 가이드라인 19쪽 17×2 표 — 쪽 첫머리가 저장 좌표 7680HU 라
                    // 표가 저장 때보다 102px 위에 있고, 행 5 를 두 줄이 아니라 일곱 줄 담는다).
                    // 앞 표가 저장된 조각 경계를 지나쳐 흐름이 실제로 달라진 때만 본다. 쪽 첫머리의
                    // 저장 좌표가 0 이 아닌 것만으로는 옛 기록이라 할 수 없다(대외원조 여론조사
                    // 14쪽 — 앞 쪽에 제목 한 줄이 더 담겼을 뿐 표는 저장 상자에서 나뉜다).
                    // 이어진 문단으로 열린 쪽에는 독립된 원점이 없을 수 있다.
                    // 저장 상자가 지난 쪽의 끝인지 판정할 때만 첫 줄의 원점을 보충한다.
                    let frame_closed_unshifted_page = st.flow_shifted_from_stored_pages.get()
                        && crate::renderer::typeset::stored_table_frame::stored_end_closed_unshifted_page(
                            if base == 0 {
                                crate::renderer::pagination::continued_opening_line_origin_hu(
                                    &st.current_items,
                                    input.source.paragraphs_all,
                                )
                            } else {
                                base
                            },
                            seg.vertical_pos
                                .saturating_add(
                                    crate::renderer::float_placement::signed_hwpunit(
                                        table.common.vertical_offset,
                                    )
                                    .max(0),
                                )
                                .saturating_add(table.common.height.min(i32::MAX as u32) as i32),
                            crate::renderer::typeset::MIN_TOP_KEEP_PX,
                            st.layout.body_area.height,
                            self.dpi,
                        ) && fragment_placement.is_some_and(|placement| {
                            placement.table_top
                                + frame_height
                                + crate::renderer::typeset::MIN_TOP_KEEP_PX
                                <= source_first_fragment_flow_bottom
                        });
                    // 편집으로 내려간 표는 저장 첫 조각이 지금 놓인 자리에서 쪽 끝을 지날 수 있다. 그 상자는
                    // 옛 쪽에 남아 있던 자리일 뿐이라, 지금 쪽에 담을 행을 정하는 근거가 되지 않는다.
                    let frame_passes_shifted_page_end =
                        para.stored_flow_shifted && !placed_frame_fits;
                    prepared.layout_engine.record_superseded_opening_frame(
                        table,
                        frame_closed_unshifted_page || frame_passes_shifted_page_end,
                    );
                    (((anchor_px - actual_anchor).abs() <= 0.5
                        || ((anchor_px - host_line_anchor).abs() <= 0.5
                            && (st.profile.hwp5_stored_pagination_layout()
                                || declared_row_boundary)))
                        && flow_bottom_px <= source_first_fragment_flow_bottom + 0.5
                        && placed_frame_fits
                        && source_offset_honored
                        && !frame_closed_unshifted_page
                        // 뒤쪽 셀의 변경은 첫 상자의 빈 물리 띠를 지우지 않는다.
                        // 실제 첫 조각 소유 행의 변경만 이 생산 결과를 무효화한다.
                        && !self.render_normalization.frame_prefix_reflowed(
                            table,
                            cut_row_h,
                            cs,
                            frame_height,
                        ))
                        .then_some((frame_height, flow_bottom_px))
                })
        } else {
            None
        };
        // 저장 첫 조각이 온전한 행에서 끝난 까닭이 다음 행의 첫 줄이 쪽 끝에 들지 않아서였는데,
        // 앞 내용이 저장 때보다 짧아져 표가 위로 올라오고 이제 그 줄이 들면 저장 경계는 지금 쪽의
        // 것이 아니다. 한/글은 들어가는 행을 더 담고, 첫 줄이 드는 행까지 이 쪽에서 나눈다(문서 #849
        // 83쪽 표 17: 저장 자리에서는 12.3px, 지금은 16.3px 남고 다음 행의 첫 줄은 13.1px이다).
        // 더 담는 첫 행과 쪽 끝에서 나눌 행을 준다.
        const HANCOM_FRAME_ROUNDING_HU: i32 = 4;
        // 쪽 끝에서 나눈 행은 첫 줄 아래로 이만큼 더 남아야 그 쪽에서 열린다(아래 표 38 실측).
        const ROW_ACCEPTANCE_RESERVE_HU: i32 = 102;
        let gap = |row: usize| if row > 0 { cs } else { 0.0 };
        let first_line = |row: usize| -> Option<f64> {
            let crossed = table.cells.iter().any(|cell| {
                let first = usize::from(cell.row);
                first < row && first + usize::from(cell.row_span) > row
            });
            if crossed || !stored_row_owns_only_text_lines(table, row) {
                return None;
            }
            let height =
                crate::renderer::typeset::table::scan::block_fit::stored_row_first_line_height_hu(
                    table, row,
                )?;
            Some(hwpunit_to_px(height + ROW_ACCEPTANCE_RESERVE_HU, self.dpi) + gap(row))
        };
        let raised_rows_after = |height: f64| -> Option<(usize, usize)> {
            if is_continuation
                || cursor_row != 0
                || !start_cut.is_empty()
                || st.current_footnote_height > 0.0
                || !table_footnotes.is_empty()
            {
                return None;
            }
            let line = para
                .line_segs
                .iter()
                .find(|seg| !is_synthetic_line_seg(seg))?;
            let offset = signed_hwpunit(table.common.vertical_offset).max(0);
            // 저장 첫 줄은 문단 앞 간격 뒤에 있고 표는 그 간격 앞에서 시작한다.
            let before = input
                .source
                .styles
                .para_styles
                .get(para.para_shape_id as usize)
                .map_or(0.0, |style| style.spacing_before.max(0.0));
            let stored_top = hwpunit_to_px(line.vertical_pos.saturating_add(offset), self.dpi)
                - before
                + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi);
            let stored_room = table_available - stored_top - height;
            let available = page_avail + empty_host_first_fragment_reserve;
            // 저장 자리에 그대로 선 표에는 저장 경계가 지금 쪽의 끝이다.
            if stored_room < 0.0 || available - (table_available - stored_top) <= 0.5 {
                return None;
            }
            // 저장 상자의 끝을 품은 행과 그 행의 위·아래.
            let mut top = 0.0;
            let mut bottom = 0.0;
            let last = (0..row_count).find(|&row| {
                top = bottom + gap(row);
                bottom = top + cut_row_h[row];
                bottom >= height - 0.5
            })?;
            let (next, mut room) = if bottom - height <= 0.5 {
                if last + 1 >= row_count {
                    return None;
                }
                let required = first_line(last + 1)?;
                let room = available - height;
                if stored_room >= required || room < required {
                    return None;
                }
                (last + 1, room)
            } else {
                // 행 중간에서 끝난 상자는 한/글이 비끝 조각을 닫는 선에 닿았을 때만 옛 쪽 끝이다.
                let closing_gap = crate::renderer::px_to_hwpunit(stored_room, self.dpi)
                    - crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table);
                let room = available - top;
                if closing_gap.abs() > HANCOM_FRAME_ROUNDING_HU
                    || first_line(last).is_none()
                    || bottom > available
                {
                    return None;
                }
                (last, room)
            };
            let mut closing = next;
            while closing < row_count && cut_row_h[closing] + gap(closing) <= room {
                room -= cut_row_h[closing] + gap(closing);
                closing += 1;
            }
            let closes =
                closing < row_count && first_line(closing).is_some_and(|line| line <= room);
            Some((next, if closes { closing } else { row_count }))
        };
        // 뒤 호스트의 되감김 또는 원본 셀의 내부 쪽 경계와 선언 높이가
        // 같은 온전한 행 끝을 가리키면,
        // 첫 조각은 그 행까지만 소유한다. 일반 최근접 스냅이나 꼬리말 여유로
        // 다음 행을 앞당겨 수용하지 않는다. 실제 출력의 온전한 행 높이를 쓴다.
        let exact_source_row_end = (!is_continuation
            && cursor_row == 0
            && start_cut.is_empty()
            && (source_next_positive_rewind
                || (prepared
                    .layout_engine
                    .native_stored_table_has_fragment_frames(table)
                    && table.cells.iter().all(|cell| {
                        !cell.dirty_flag
                            && cell.paragraphs.iter().all(|p| {
                                !p.stored_text_partition_is_dirty()
                                    && !p.cell_format_vpos_dirty
                                    && !p.line_segs.is_empty()
                                    && p.line_segs.iter().all(|line| {
                                        line.line_height > 0 && !is_synthetic_line_seg(line)
                                    })
                            })
                    })
                    && rowbreak_rows_have_internal_saved_vpos_reset(table, row_count)))
            && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            && !st.profile.session_edited()
            && !para.stored_text_partition_is_dirty()
            && !para_has_visible_text(para)
            && !self.render_normalization.table_text_reflowed(table)
            && !table.common.treat_as_char
            && table_footnotes.is_empty()
            && st.current_footnote_height <= 0.0
            && std::ptr::eq(row_geometry_table, table)
            && table.cells.iter().all(|cell| cell.row_span == 1)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            ))
        .then(|| {
            let line = para
                .line_segs
                .iter()
                .find(|line| !is_synthetic_line_seg(line))?;
            let anchor =
                hwpunit_to_px(line.vertical_pos - st.vpos_page_base.unwrap_or(0), self.dpi);
            let frame = hwpunit_to_px(table.common.height as i32, self.dpi);
            // 같은 호스트의 뒤 인라인 표가 위·아래 여백까지 이 저장 줄을
            // 차지하면 그 줄의 vpos는 부동 표 첫 조각의 원점이 아니다.
            let following_inline_owns_line = st.profile.hwp5_stored_pagination_layout()
                && fragment_placement.is_some()
                && para.controls[input.source.control_index + 1..]
                    .iter()
                    .enumerate()
                    .any(|(offset, control)| {
                        matches!(control, crate::model::control::Control::Table(inline)
                            if inline.common.treat_as_char
                                && crate::renderer::composer::stored_owned_tac_line(
                                    para, input.source.control_index + 1 + offset,
                                )
                                .is_some_and(|(_, owner)| std::ptr::eq(owner, line)))
                    });
            let actual_top = if following_inline_owns_line {
                fragment_placement?.table_top
            } else {
                if (anchor - st.current_height).abs() > 0.5 {
                    return None;
                }
                anchor
            };
            if frame <= 0.0 || actual_top + frame > table_available + 0.5 {
                return None;
            }
            let mut bottom = 0.0;
            prepared
                .whole_row_fit_heights
                .iter()
                .enumerate()
                .take(row_count.saturating_sub(1))
                .find_map(|(row, height)| {
                    bottom += height + if row > 0 { cs } else { 0.0 };
                    ((bottom - frame).abs() <= 0.5).then_some(row + 1)
                })
        })
        .flatten()
        .or_else(|| {
            self.coanchored_closed_first_fragment_row_end(
                st,
                input,
                fragment_placement,
                host_before_overhead,
                vert_offset_overhead,
            )
        });
        let raised_exact_rows = exact_source_row_end
            .and_then(|_| raised_rows_after(hwpunit_to_px(table.common.height as i32, self.dpi)));
        let exact_source_row_end = exact_source_row_end.filter(|_| raised_exact_rows.is_none());
        let scan_row_count =
            exact_source_row_end.map_or(scan_row_count, |end| scan_row_count.min(end));
        // [#6123] 저장 행 높이(행 안 row_span==1 셀의 최대 저장 높이). 프레임
        // 바닥이 진짜 행 경계인지 저장 좌표계에서 검산하는 데 쓴다.
        // [#7639] 첫 조각의 저장 경계를 검산할 때만 셀을 한 번 훑는다.
        let stored_row_heights = std::cell::LazyCell::new(|| {
            let mut heights = vec![0.0f64; row_count];
            for cell in &table.cells {
                let row = cell.row as usize;
                if row < row_count && cell.row_span == 1 && cell.height < 0x8000_0000 {
                    let height = hwpunit_to_px(cell.height as i32, self.dpi);
                    heights[row] = heights[row].max(height);
                }
            }
            heights
        });
        // 직접 저장한 HWPX에서 반복 제목을 둔 문단 기준 표의 개체 높이는
        // 저장 당시 첫 조각의 흔적일 수 있다. 현재 단에 더 담을 수 있는데
        // 저장 행과 측정 행 어느 쪽의 경계도 아닌 곳에서 병합 칸을 자르면,
        // 이를 행 끝과 칸 내부 분할 양쪽의 확정 예산으로 사용하지 않는다.
        let saved_first_fragment_source_frame =
            saved_first_fragment_source_frame.filter(|&(height, bottom)| {
                if !st.profile.hwpx_stored_layout()
                    || st.profile.hwp5_origin_hwpx()
                    || st.profile.session_edited()
                    || !table.repeat_header
                    || signed_hwpunit(table.common.vertical_offset) <= 0
                    || self.render_normalization.table_text_reflowed(table)
                    || !table_footnotes.is_empty()
                    || st.current_footnote_height > 0.0
                    || bottom >= table_available
                {
                    return true;
                }
                // 행 경계와 달라도 비끝 조각의 실제 닫는 선에 닿은 저장 상자는
                // 유효하다. 단순한 문단 원점 대신 세로 오프셋과 여백을 반영한
                // 가용 높이를 쓴다. 첫 조각의 임시 빈 호스트 예약은 아래와 같이 돌려놓는다.
                let page_gap = crate::renderer::px_to_hwpunit(
                    page_avail + empty_host_first_fragment_reserve - height,
                    self.dpi,
                )
                .saturating_sub(
                    crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table),
                );
                if (0..=HANCOM_FRAME_ROUNDING_HU).contains(&page_gap) {
                    return true;
                }
                let mut measured = 0.0;
                let mut stored = 0.0;
                let mut crossed = None;
                for (r, (&row, &raw)) in cut_row_h.iter().zip(stored_row_heights.iter()).enumerate()
                {
                    let gap = if r == 0 { 0.0 } else { cs };
                    measured += gap + row;
                    stored += gap + raw;
                    if (measured - height).abs() <= 1.0 || (stored - height).abs() <= 1.0 {
                        return true;
                    }
                    if crossed.is_none() && measured > height {
                        crossed = Some(r);
                    }
                }
                !crossed.is_some_and(|row| {
                    prepared.layout_engine.spanning_cells(table).any(|cell| {
                        let begin = cell.row as usize;
                        begin <= row && row < begin + cell.row_span as usize
                    })
                })
            });
        let source_first_fragment_row_end =
            saved_first_fragment_source_frame.and_then(|(frame_height, _)| {
                nearest_saved_rowbreak_frame_row_end(
                    frame_height,
                    cut_row_h,
                    &stored_row_heights,
                    cs,
                )
            });
        // 저장 프레임을 첫 조각으로 인정하지 않은 표도 선언 높이가 온전한 행에서 끝나면 같은 증거다.
        let raised_opening_rows = raised_exact_rows.or_else(|| {
            let height = saved_first_fragment_source_frame.map_or_else(
                || hwpunit_to_px(table.common.height as i32, self.dpi),
                |(height, _)| height,
            );
            raised_rows_after(height)
        });
        // 저장 때는 통째로 들었던 표도 앞 표가 다르게 나뉘어 흐름이 내려오면 쪽 끝에 걸린다. 그때
        // 첫 줄이 드는 행까지 이 쪽에 두는 규칙은 위로 올라온 표와 같다(문서 #849 108쪽: 22px
        // 내려온 9행 표의 마지막 행은 33.3px인데 글줄 상자 21.5px이 남은 25px에 든다).
        let raised_opening_rows = raised_opening_rows.or_else(|| {
            let declared = hwpunit_to_px(signed_hwpunit(table.common.height), self.dpi);
            let total = cut_row_h[..row_count].iter().sum::<f64>()
                + cs * row_count.saturating_sub(1) as f64;
            if is_continuation
                || cursor_row != 0
                || !start_cut.is_empty()
                || !st.flow_shifted_from_stored_pages.get()
                || st.current_footnote_height > 0.0
                || !table_footnotes.is_empty()
                || (declared - total).abs() > 0.5
            {
                return None;
            }
            let mut room = page_avail;
            let closing = (0..row_count).find(|&row| {
                let height = cut_row_h[row] + gap(row);
                let fits = height <= room;
                if fits {
                    room -= height;
                }
                !fits
            })?;
            (closing > 0 && first_line(closing).is_some_and(|line| line <= room))
                .then_some((closing, closing))
        });
        let saved_first_fragment_source_frame =
            saved_first_fragment_source_frame.filter(|_| raised_opening_rows.is_none());
        // 저장 상자가 행 안에서 끝나도, 그 행의 첫 줄을 둔 뒤 본문 아래까지 남는 높이가 행 수용
        // 한계(`CELLBREAK_FRAGMENT_BOTTOM_RESERVE_HU` 실측 구간 (99, 102])에 못 미치면 한/글 2020은
        // 그 행을 통째로 다음 쪽에서 연다(HPV 코호트 보고서 102쪽 표 38 행 28: 첫 줄 상자 1082HU 뒤
        // 101HU가 남는다). 저장 상자에 들기만 하는 1~2HU 차이라 저장본과 인쇄본의 소속이 갈린다.
        // 첫 줄 뒤에 이을 글줄이 남은 행은 여기에 들지 않는다. 문서 #694 39쪽 31×4 표의 행 21은
        // 첫 줄 상자 1132HU 뒤 11HU만 남지만, 한/글 2020은 첫 문단을 그 쪽에 두고 둘째 문단을
        // 다음 쪽에 잇는다.
        let source_frame_tail_row =
            saved_first_fragment_source_frame.and_then(|(frame_height, _)| {
                if is_continuation || cursor_row != 0 || !start_cut.is_empty() || cs > 0.0 {
                    return None;
                }
                let mut top = 0.0;
                let row = (0..row_count).find(|&row| {
                    let bottom = top + cut_row_h[row];
                    let holds = top + 0.5 < frame_height && frame_height + 0.5 < bottom;
                    if !holds {
                        top = bottom;
                    }
                    holds
                })?;
                if row == 0
                    || !stored_row_owns_only_text_lines(table, row)
                    || stored_row_continues_after_first_line(table, row)
                {
                    return None;
                }
                let line =
                    crate::renderer::typeset::table::scan::block_fit::stored_row_first_line_height_hu(
                        table, row,
                    )?;
                let fits_frame =
                    crate::renderer::px_to_hwpunit(frame_height - top, self.dpi) >= line;
                // 음수 바깥 여백은 표를 위로 옮겨 그릴 뿐 쪽 끝 예산을 늘리지 않는다.
                let room_after_line = crate::renderer::px_to_hwpunit(
                    page_avail + empty_host_first_fragment_reserve - top,
                    self.dpi,
                ) + i32::from(table.outer_margin_top.min(0))
                    - line;
                (fits_frame && room_after_line < ROW_ACCEPTANCE_RESERVE_HU).then_some(row)
            });
        let saved_first_fragment_source_frame =
            saved_first_fragment_source_frame.filter(|_| source_frame_tail_row.is_none());
        if source_frame_tail_row.is_some() {
            st.set_flow_shifted_from_stored_pages(true);
        }
        let scan_row_count =
            source_frame_tail_row.map_or(scan_row_count, |row| scan_row_count.min(row));
        let source_first_fragment_row_end = source_first_fragment_row_end
            .filter(|_| raised_opening_rows.is_none() && source_frame_tail_row.is_none());
        // 기존 각주가 이미 이 page의 body tail을 예약했으면 object frame만으로
        // whole row를 수용할 수 없다. 그 마지막 행의 cell-unit partial cut은
        // footnote-aware row scanner가 소유한다.
        // [#5057] 이 허용치는 **저장된 첫 조각 source frame** 이 주는 것이고, 그
        // 기록은 컨테이너(HWP5 / 직접 HWPX)와 무관하게 파일에 그대로 있다. 종전에는
        // 네이티브 HWP5 프로파일에만 열려 있어, **같은 바이트**를 direct-HWPX 로 읽으면
        // 마지막 행을 못 받아 표가 쪼개졌다.
        //
        // 21484591 실측 — `META-INF/rhwp-hwp5-origin` 만 뺀 사본과의 A/B:
        //
        // ```text
        //   두 프로파일 모두  avail_for_rows = 523.4  (host_before·vert_off 동일)
        //   hwp5    r=7 에서 sfwr=true  → consumed 528.8 (5.4px 초과 수용) → 8행 전부
        //   direct  r=7 에서 sfwr=false → 7행에서 끊고 8행은 다음 단 → +1쪽
        //   한/글 2024 = 13쪽 = hwp5    (direct 는 14쪽)
        // ```
        // [#7288] 저장 프레임은 **이 내용에 대한 증거**일 때만 예산 초과를 허용한다.
        //
        // 이 허용치는 선언 개체 높이(`table.common.height`)가 만든 프레임에서 온다.
        // 선언이 실제 측정보다 크게 작으면 그 프레임은 이 내용의 기록이 아니다 —
        // 편집으로 낡았거나 애초에 다른 내용의 값이다. 그대로 믿으면 잔여 밴드에 안
        // 들어가는 행을 통째로 얹어 지면 밖으로 넘긴다.
        //
        // ```text
        //   선언 개체 높이   53.8px
        //   측정 첫 행      515.0px   ← 9.6배
        //   잔여 밴드       335.5px
        //   종전           행을 y=670..1185 에 통째로 — 본문(1009px) 밖 176px
        // ```
        //
        // 상한은 새로 만들지 않는다. 같은 «선언을 어디까지 믿나» 질문에 [#3236] 이
        // 쓰는 `SINGLE_ROW_DECLARED_TRUST_MAX_RATIO` 를 그대로 쓴다 — 측정이 선언의
        // 1.5배를 넘으면 글꼴 대체 팽창이 아니라 내용이 진짜로 큰 것이므로 선언 특례를
        // 적용하지 않는다. 프레임이 덮는다고 본 행들(`source_first_fragment_row_end`)의
        // 측정 합으로 견준다. [#5057] 의 21484591 은 선언과 측정이 맞아 넘지 않는다.
        let source_frame_declared_height_is_credible = source_first_fragment_row_end
            .zip(saved_first_fragment_source_frame)
            .is_some_and(|(row_end, (frame_height, _))| {
                let measured: f64 = cut_row_h.iter().take(row_end).sum::<f64>()
                    + cs * row_end.saturating_sub(1) as f64;
                measured <= frame_height * SINGLE_ROW_DECLARED_TRUST_MAX_RATIO
            });
        let mut source_first_fragment_overflow_allowance = saved_first_fragment_source_frame
            .filter(|_| {
                st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout()
            })
            .filter(|_| source_frame_declared_height_is_credible)
            .filter(|_| st.current_footnote_height <= 0.0)
            .map(|(_, flow_bottom_px)| {
                saved_rowbreak_first_fragment_flow_overflow_allowance(
                    table.common.height,
                    std::ptr::eq(row_geometry_table, table),
                    flow_bottom_px,
                    source_first_fragment_flow_bottom,
                )
            })
            .unwrap_or(0.0);

        // [Task #1022] 머리행 반복 overhead — 렌더러(layout_partial_table)는
        // start_row 이전의 반복 제목행을 다시 그리므로(다중 머리행: rs>=2 헤더 셀 등),
        // 페이지네이터도 동일 제목행 전체 높이 + 각 행 뒤 cs 를 계산한다.
        // [Task #1716] 반복 대상은 **표 상단의 연속 제목행 블록**(leading_header_rows)뿐.
        // 종전엔 cursor 아래의 모든 is_header 행을 합산해, 본문 행에도 header="1" 이
        // 흩어진 표(건설공사 품질시험기준 pi=12)에서 cursor 전진 시 overhead 가 누적되어
        // 가용 높이가 0이 되고 페이지당 1행 폭주(+100쪽)가 발생했다. 렌더러(table_partial)도
        // 동일 leading_header_rows 를 사용하므로 desync(오버플로) 없음.
        let header_overhead =
            if is_continuation && mt.repeat_header && mt.has_header_cells && row_count > 1 {
                let hr: Vec<usize> = row_geometry_table
                    .leading_header_rows()
                    .into_iter()
                    .filter(|&r| r < cursor_row)
                    .collect();
                if hr.is_empty() {
                    0.0
                } else {
                    let h: f64 = hr.iter().map(|&r| cut_row_h[r]).sum();
                    h + cs * hr.len() as f64
                }
            } else {
                0.0
            };
        // [#8149] 저장 첫 조각 프레임(선언 개체 높이 = 한/글이 정한 첫 조각, #7147)이 이 쪽
        // 원점에서 인정되면 그 프레임이 컷의 증거다. 위의 쪽 바닥 예약은 저장 근거가 없을 때의
        // 규칙이므로 되돌린다(한글문서파일형식 26쪽 표 174: 선언 240.2px = 15행).
        let page_avail =
            if saved_first_fragment_source_frame.is_some() || raised_opening_rows.is_some() {
                page_avail + empty_host_first_fragment_reserve
            } else {
                page_avail
            };
        let avail_for_rows = {
            // [Task #1831] 단 상단에서 시작하는 첫 fragment 가 표 **전체** 기준
            // 근소(≤2px) 오차로만 넘치면 전체 배치를 허용한다 — 행높이 측정
            // 드리프트로 마지막 행/블록이 다음 쪽으로 밀리는 것을 방지. 실측:
            // 2448877 표2 = 캡션 28.7 + 행합 914.2 vs 가용 941.1 (1.8px 초과)
            // 인데 한글은 한 쪽(p2)에 통째 배치. 전체가 들어갈 때만 적용하므로
            // 분할 경계 산정에는 영향 없음.
            const WHOLE_TABLE_FIT_TOLERANCE_PX: f64 = 2.0;
            let base = (page_avail
                - header_overhead
                - hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi))
            .max(0.0);
            let base = if !is_continuation && cursor_row == 0 && start_cut.is_empty() {
                prepared
                    .source_text_first_frame_height
                    .or(prepared
                        .source_row_frames
                        .as_ref()
                        .map(|frame| frame.opening_height))
                    .map_or(base, |height| {
                        base.min(
                            (height
                                - header_overhead
                                - hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi))
                            .max(0.0),
                        )
                    })
            } else {
                base
            };
            // An authenticated HWPX source row owns a minimum across fragments,
            // while the saved first object frame owns this page's physical box.
            // Reserve that same box before selecting units; spare page capacity
            // must not enlarge the first box and reduce the carried remainder.
            let base = if !is_continuation
                && cursor_row == 0
                && start_cut.is_empty()
                && row_count == 1
                && prepared
                    .layout_engine
                    .stored_full_width_row_declared_height(
                        table,
                        0,
                        input.source.styles,
                        st.layout.body_area.height,
                    )
                    .is_some()
            {
                prepared
                    .layout_engine
                    .saved_single_cell_opening_frame_cut(table, input.source.styles)
                    .map_or(base, |(_, height)| {
                        base.min(
                            (height
                                - header_overhead
                                - hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi))
                            .max(0.0),
                        )
                    })
            } else {
                base
            };
            let base = if st.profile.hwpx_stored_layout()
                && !is_continuation
                && cursor_row == 0
                && start_cut.is_empty()
            {
                saved_first_fragment_source_frame
                    .filter(|_| {
                        (0..row_count).any(|row| {
                            prepared
                                .layout_engine
                                .stored_full_width_row_declared_height(
                                    table,
                                    row,
                                    input.source.styles,
                                    st.layout.body_area.height,
                                )
                                .is_some()
                        })
                    })
                    .map_or(base, |(height, _)| {
                        base.min(
                            (height
                                - header_overhead
                                - hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi))
                            .max(0.0),
                        )
                    })
            } else {
                base
            };
            if !is_continuation
                && cursor_row == 0
                && start_cut.is_empty()
                && !strict_following_plain_text_fit
                && total_rows_h > base
                // 원본 높이도 넘으면 측정 오차가 아닌 실제 수용 불가다.
                // 저장 프레임이 들어갈 때만 작은 실측 증가를 보조 허용한다.
                && hwpunit_to_px(table.common.height.min(i32::MAX as u32) as i32, self.dpi)
                    <= base + 0.5
                && total_rows_h <= base + WHOLE_TABLE_FIT_TOLERANCE_PX
            {
                total_rows_h
            } else {
                base
            }
        };
        // A stored empty host includes its leading paragraph band, whereas
        // the object frame starts before it. Authenticate that origin against
        // the previous original line; then reserve the declared physical frame
        // before scanning, rather than scanning taller rows and trimming paint.
        let source_complete_frame_last_row = ((st.profile.hwp5_stored_pagination_layout()
            || st.profile.hwpx_stored_layout())
            && !st.profile.session_edited()
            && !is_continuation
            && cursor_row == 0
            && start_cut.is_empty()
            && table_footnotes.is_empty()
            && st.current_footnote_height <= 0.0
            && first_fragment_painted_row_footer_guard <= 0.0
            && !para_has_visible_text(para)
            && !para.stored_text_partition_is_dirty()
            && !para.cell_format_vpos_dirty
            && matches!(
                para.controls.as_slice(),
                [crate::model::control::Control::Table(_)]
            )
            && para.line_segs.len() == 1
            && !is_synthetic_line_seg(&para.line_segs[0])
            && !table.common.treat_as_char
            && table.common.vertical_offset == 0
            && table.caption.is_none()
            && !self.render_normalization.table_text_reflowed(table)
            && std::ptr::eq(table, row_geometry_table)
            && table.cells.iter().all(|cell| {
                !cell.dirty_flag
                    && cell.paragraphs.iter().all(|paragraph| {
                        !paragraph.stored_text_partition_is_dirty()
                            && !paragraph.cell_format_vpos_dirty
                    })
            }))
        .then(|| {
            let previous = input.source.paragraphs_all.get(para_idx.checked_sub(1)?)?;
            let last_line = previous.line_segs.last()?;
            let line = &para.line_segs[0];
            let before = input
                .source
                .styles
                .para_styles
                .get(para.para_shape_id as usize)?
                .spacing_before;
            if !previous.controls.is_empty()
                || !para_has_visible_text(previous)
                || previous.stored_text_partition_is_dirty()
                || previous.cell_format_vpos_dirty
                || is_synthetic_line_seg(last_line)
                || i64::from(last_line.vertical_pos)
                    + i64::from(last_line.line_height)
                    + i64::from(last_line.line_spacing)
                    + (before * 7200.0 / self.dpi).round() as i64
                    != i64::from(line.vertical_pos)
                || (hwpunit_to_px(line.vertical_pos - st.vpos_page_base.unwrap_or(0), self.dpi)
                    - before
                    - st.current_height)
                    .abs()
                    > self.dpi / 7200.0
            {
                return None;
            }
            let height = hwpunit_to_px(table.common.height as i32, self.dpi);
            if height <= 0.0 || height > avail_for_rows {
                return None;
            }
            let end =
                nearest_saved_rowbreak_frame_row_end(height, cut_row_h, &stored_row_heights, cs)?;
            if end <= 1
                || end >= row_count
                || table.cells.iter().any(|cell| {
                    usize::from(cell.row) < end
                        && usize::from(cell.row) + usize::from(cell.row_span) > end
                })
            {
                return None;
            }
            let row = end - 1;
            let remainder = height - cut_row_h[..row].iter().sum::<f64>() - cs * row as f64;
            let required = input
                .prepared
                .layout_engine
                .stored_closing_row_occupancy(
                    table,
                    row,
                    cut_row_h[row],
                    remainder,
                    input.source.styles,
                )
                .unwrap_or_else(|| {
                    input
                        .prepared
                        .layout_engine
                        .row_complete_cut_content_height(table, row, input.source.styles)
                });
            (remainder < cut_row_h[row] && remainder >= required).then_some((row, remainder))
        })
        .flatten()
        .or_else(|| {
            // A complete source frame can close a row inside the grid when
            // its last line, padding and alignment fit without the outgoing
            // line advance. A positive host rewind certifies continuation;
            // a nearest-row estimate alone cannot shrink a physical row.
            if is_continuation
                || cursor_row != 0
                || !start_cut.is_empty()
                || !table_footnotes.is_empty()
                || st.current_footnote_height > 0.0
                || !prepared.layout_engine.stored_plain_fragment_table(table)
            {
                return None;
            }
            let (height, _) = saved_first_fragment_source_frame?;
            let end = source_first_fragment_row_end?;
            if height > avail_for_rows
                || end <= 1
                || (end != row_count && !source_next_positive_rewind)
                || table.cells.iter().any(|cell| {
                    usize::from(cell.row) < end
                        && usize::from(cell.row) + usize::from(cell.row_span) > end
                })
            {
                return None;
            }
            let row = end - 1;
            let remainder = height - cut_row_h[..row].iter().sum::<f64>() - cs * row as f64;
            if end < row_count {
                let required = prepared.layout_engine.stored_closing_row_occupancy(
                    table,
                    row,
                    cut_row_h[row],
                    remainder,
                    input.source.styles,
                )?;
                return (remainder >= required && remainder < cut_row_h[row])
                    .then_some((row, remainder));
            }
            if remainder <= 0.0 || remainder >= cut_row_h[row] {
                return None;
            }
            let mut owners = 0;
            for cell in table
                .cells
                .iter()
                .filter(|cell| usize::from(cell.row) == row)
            {
                if cell.row_span != 1 {
                    return None;
                }
                let ink = crate::renderer::float_placement::stored_plain_cell_ink_height(cell)?;
                let padding = cell.effective_vertical_padding_hu(&table.padding);
                if hwpunit_to_px(ink.saturating_add(padding), self.dpi) > remainder {
                    return None;
                }
                owners += 1;
            }
            (owners > 0).then_some((row, remainder))
        });
        // 앞에 둔 앵커 줄과 같은 단에서만 마지막 줄 간격을 제외한 첫 행을
        // 쓴다. 기존 완전 행 컷으로 전달해 스캔·방출·그리기가 같은 높이를 쓴다.
        let source_complete_frame_last_row = source_complete_frame_last_row.or_else(|| {
            let height = prepared.computed_host_tail.as_ref()?.opening_row_height?;
            (!is_continuation
                && on_host_frame
                && cursor_row == 0
                && start_cut.is_empty()
                && height <= avail_for_rows)
                .then_some((0, height))
        });
        let scan_row_count = source_complete_frame_last_row
            .map_or(scan_row_count, |(row, _)| scan_row_count.min(row + 1));
        // 후속 host의 양수 vpos rewind는 표 continuation이 새 source page에서
        // 이어짐을 뜻한다. object가 전체 row geometry를 덮지 않을 때만 common
        // height를 첫 fragment frame으로 보고, 그 frame에 가장 가까운 행 끝에만
        // 측정 행높이와 source row boundary의 차이를 적용한다.
        if source_next_positive_rewind
            && st.current_footnote_height <= 0.0
            && !table_declared_object_covers_cell_row_frames(table, self.dpi)
        {
            if let Some(row_end) = source_first_fragment_row_end {
                let source_row_end_height = cut_row_h.iter().take(row_end).sum::<f64>()
                    + cs * row_end.saturating_sub(1) as f64;
                source_first_fragment_overflow_allowance = source_first_fragment_overflow_allowance
                    .max((source_row_end_height - avail_for_rows).max(0.0));
            }
        }

        // An original, complete stored grid can declare the first physical
        // fragment rather than the whole table. Its accepted source frame is
        // an actual row budget, not a nearest-row hint or an overflow waiver.
        // Blank space left in the frame is retained by the spanning-owner
        // ledger; it cannot buy the next row's content.
        // 저장 상자가 행 끝에 1px 안쪽으로만 모자라고 그 행에서 시작하는 칸이 모두 비었으면 이어 줄
        // 내용이 없으므로 상자는 그 행까지 온전히 담은 조각이다. 저장 높이를 그대로 예산으로 쓰면
        // 마지막 행이 나뉜 것으로 읽혀 다음 조각이 같은 행을 처음부터 다시 연다(한/글 2020:
        // 전직시험 자격증 표 74×5, 저장 60063HU, 행 0~11 60093HU). 글자가 든 행은 통째로 다음
        // 쪽으로 간다(창호공사 표 46×6).
        let closed_row_frame = saved_first_fragment_source_frame
            .zip(source_first_fragment_row_end)
            .filter(|&(_, row_end)| {
                table
                    .cells
                    .iter()
                    .filter(|cell| usize::from(cell.row) + 1 == row_end)
                    .flat_map(|cell| &cell.paragraphs)
                    .all(|para| para.controls.is_empty() && para.text.trim().is_empty())
            })
            .and_then(|((frame_height, _), row_end)| {
                let rows_height = cut_row_h.iter().take(row_end).sum::<f64>()
                    + cs * row_end.saturating_sub(1) as f64;
                (rows_height > frame_height
                    && rows_height - frame_height <= 1.0
                    && rows_height <= avail_for_rows)
                    .then_some(rows_height)
            });
        let accepted_source_frame_limit = saved_first_fragment_source_frame
            .filter(|_| closed_row_frame.is_none())
            .filter(|_| {
                input
                    .prepared
                    .layout_engine
                    .stored_plain_fragment_table(table)
            })
            .map(|(height, _)| height);
        // [#8149] 단순 조각 표가 아니어도 선언 개체 높이가 행 경계에 정확히(1px) 걸리면 그
        // 높이가 한/글이 정한 첫 조각이다(#7147 «행 경계 적중» 판별). 그 행 끝을 넘겨 받지 않는다
        // (한글문서파일형식 38쪽 표 234: 선언 194.7 = 7행 → 한/글 7행, 종전 8행).
        let accepted_source_frame_limit = accepted_source_frame_limit.or_else(|| {
            let (frame_height, _) = saved_first_fragment_source_frame?;
            let row_end = source_first_fragment_row_end?;
            let rows_height =
                cut_row_h.iter().take(row_end).sum::<f64>() + cs * row_end.saturating_sub(1) as f64;
            ((rows_height - frame_height).abs() <= 1.0).then_some(rows_height.max(frame_height))
        });
        // 표 앞쪽 행의 중첩 개체는 온전히 수용한 행이므로 끊기는 자리의 줄 예산과 무관하다.
        // 개체 높이가 첫 조각임은 두 저장값 중 하나로 확인한다: 저장 행 높이의 합이 그 높이를
        // 넘거나, 그 높이의 끝이 쪽을 채운 조각의 바닥(본문 아래 − 바깥 여백 − 100HU, #7095)에
        // 놓인다. 온전한 행들이 그 안에 들고 다음 행이 원본 글줄만 가지면, 다음 행의 첫 줄도
        // 이 높이를 넘어 받지 않는다. 남는 빈 띠는 마지막으로 받은 행이 소유한다.
        // HWPX 는 한/글이 열 때 표를 다시 나눠 저장 높이보다 많은 행을 담을 수 있으므로
        // (docs1269/3203501 13쪽: 선언 419px, 인쇄 476px) HWP5 저장 배치에만 적용한다.
        let accepted_source_frame_limit = accepted_source_frame_limit.or_else(|| {
            if !st.profile.hwp5_stored_pagination_layout() {
                return None;
            }
            let (frame_height, flow_bottom) = saved_first_fragment_source_frame?;
            let row_end = source_first_fragment_row_end?;
            let rows_height =
                cut_row_h.iter().take(row_end).sum::<f64>() + cs * row_end.saturating_sub(1) as f64;
            let page_gap = crate::renderer::px_to_hwpunit(table_available - flow_bottom, self.dpi)
                - i32::from(table.outer_margin_top)
                - i32::from(table.outer_margin_bottom)
                - crate::renderer::float_placement::SINGLE_CELL_PAGE_FRAGMENT_BOTTOM_INSET_HU;
            let is_first_fragment = prepared
                .layout_engine
                .indexed_stored_row_boxes_exceed_object_frame(table)
                || (0..=HANCOM_FRAME_ROUNDING_HU).contains(&page_gap);
            (is_first_fragment
                && row_end < row_count
                && rows_height <= frame_height
                && frame_height <= avail_for_rows
                && stored_row_owns_only_text_lines(table, row_end))
            .then_some(frame_height)
        });
        let avail_for_rows =
            accepted_source_frame_limit.map_or(avail_for_rows, |height| avail_for_rows.min(height));
        if accepted_source_frame_limit.is_some() {
            source_first_fragment_overflow_allowance = 0.0;
        }
        let stored_partial_frame = self
            .stored_partial_fragment_height(
                st,
                input,
                saved_first_fragment_source_frame,
                source_frame_declared_height_is_credible,
                avail_for_rows,
            )
            .filter(|_| closed_row_frame.is_none());
        let (
            avail_for_rows,
            source_first_fragment_row_end,
            source_first_fragment_overflow_allowance,
            source_complete_frame_last_row,
        ) = if let Some(frame) = &stored_partial_frame {
            // This slot is a physical source fragment. The unit walker
            // determines ownership inside it; a nearest row boundary and
            // body-tail allowance cannot authorize another source row.
            (
                (frame.height - hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi)).max(0.0),
                None,
                0.0,
                frame.complete_last_row,
            )
        } else {
            (
                avail_for_rows,
                source_first_fragment_row_end,
                source_first_fragment_overflow_allowance,
                source_complete_frame_last_row,
            )
        };

        // 원본 개체가 본문 프레임을 닫으면 내용 컷도 그 물리 상한 안에서
        // 먼저 선택한다. paint에서 줄이는 높이를 앞 조각 원장에 남기지 않는다.
        // 단독 셀의 내용 종료는 이 예산을 채울 의무가 없다.
        let body_closed_frame_bottom = (is_continuation
            && st.current_height <= 0.5
            && st.current_zone_y_offset == 0.0
            && std::ptr::eq(row_geometry_table, table))
        .then(|| {
            prepared.layout_engine.original_body_closed_table_bottom(
                para,
                table,
                st.layout.body_area.height,
            )
        })
        .flatten();
        // 첫 수용 상자가 본문을 닫은 원본은 뒤 조각도 같은 바깥 프레임 안에서
        // 컷을 선택한다. 실제 종료의 빈 띠는 스캔 뒤 원본 소유 컷에서 확인한다.
        let continued_source_frame_bottom = (is_continuation
            && input.start.stored_fragment_body_bottom_inset.is_some()
            && st.current_height <= 0.5
            && st.current_zone_y_offset == 0.0
            && std::ptr::eq(row_geometry_table, table))
        .then_some(source_frame_bottom)
        .flatten();
        // 선언으로 닫힌 본문과 앞 수용 상자로 인증한 하단은 같은 물리 경계 계약이다.
        // 두 근거가 있으면 좁은 경계를 내용 선택과 빈 띠 계산에 함께 전달한다.
        let accepted_frame_bottom = match (body_closed_frame_bottom, continued_source_frame_bottom)
        {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        // A floating RowBreak continuation leaves room for its bottom caption
        // at the page limit, including a stored blank caption line. Only the
        // terminal fragment places the caption in flow.
        let continued_caption_bottom = if is_continuation
            && !input.row_cursor_is_nested
            && std::ptr::eq(row_geometry_table, table)
            && !table.common.treat_as_char
            && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
            && mt.caption_height > 0.0
        {
            table
                .caption
                .as_ref()
                .filter(|caption| {
                    caption.direction == crate::model::shape::CaptionDirection::Bottom
                })
                .map(|caption| {
                    crate::renderer::float_placement::single_cell_page_fragment_bottom(
                        table,
                        st.available_height().min(st.inline_flow_column().height),
                        self.dpi,
                    ) - mt.caption_height
                        - hwpunit_to_px(i32::from(caption.spacing), self.dpi)
                })
        } else {
            None
        };
        let scan_bottom = match (accepted_frame_bottom, continued_caption_bottom) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let avail_for_rows = scan_bottom.map_or(avail_for_rows, |bottom| {
            let top = fragment_placement.map_or(
                st.current_height + host_before_overhead + vert_offset_overhead,
                |placement| placement.table_top,
            ) + caption_extra;
            avail_for_rows.min((bottom - top - header_overhead).max(0.0))
        });

        // 일반 재조판 행의 빈 물리 띠는 paint와 같은 하단을 소유한다.
        // 블록 ledger의 가용량을 줄이지 않고 일반 행 컷에만 이 경계를 전달한다.
        // 원점 덮어쓰기와 캡션·반복 머리 행 예약 이후의 좌표를 소비한다.
        let reflow_frame_raw = (!table.common.treat_as_char
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            ))
        .then(|| {
            let body_filling = crate::renderer::float_placement::stored_body_filling_rowbreak_frame(
                para,
                table,
                st.layout.body_area.height,
                self.dpi,
                st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout(),
                st.profile.session_edited(),
            );
            let frame_boundary = if is_continuation
                || prepared.host_frame
                    != (
                        st.pages.len(),
                        st.current_column,
                        st.current_zone_y_offset.to_bits(),
                    ) {
                st.available_height()
            } else {
                first_fragment_actual_footnote_boundary.unwrap_or(table_available)
            }
            .min(st.inline_flow_column().height);
            let bounds = crate::renderer::float_placement::rowbreak_fragment_bounds(
                table,
                frame_boundary,
                self.dpi,
                body_filling,
                prepared.layout_engine.table_uses_stored_fragment_coordinates(table),
            );
            // 내용 컷이 이미 소비한 원본 하단 inset을 빈 띠 예산에서 되돌리지 않는다.
            // 현재 각주 등으로 좁아진 본문과 인증한 이어받기 프레임의 교집합이다.
            let bottom = scan_bottom
                .map_or(bounds.content_bottom, |saved| bounds.content_bottom.min(saved));
            let blank_bottom = scan_bottom
                .map_or(bounds.blank_bottom, |saved| bounds.blank_bottom.min(saved));
            let top = fragment_placement.map_or(
                fragment_flow_origin + host_before_overhead + vert_offset_overhead,
                |placement| placement.table_top,
            );
            if std::env::var_os("RHWP_DIAG_SCAN").is_some() {
                eprintln!(
                    "DIAG_SCAN ROW_PHYSICAL_FRAME pi={para_idx} continuation={is_continuation} body={:.6} available={:.6} column={:.6} frame={frame_boundary:.6} bottom={bottom:.6} accepted={accepted_frame_bottom:?} top={top:.6} header={header_overhead:.6} caption={caption_extra:.6} spacing={}",
                    st.layout.body_area.height, st.available_height(), st.inline_flow_column().height,
                    table.outer_cell_spacing_hu(),
                );
            }
            let overhead = top + caption_extra + header_overhead
                + hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi);
            (bottom - overhead, blank_bottom - overhead)
        });
        // [#8081] 첫 조각의 행 예산과 같이, 표 각주 예약이 만든 모자란 몫을 남긴다.
        let reflow_frame_first_fragment_shortfall = if is_continuation {
            0.0
        } else {
            reflow_frame_raw.map_or(0.0, |(raw, _)| (-raw).max(0.0))
        };
        let reflow_frame_avail_for_rows = reflow_frame_raw.map(|(raw, _)| {
            // 닫힌 원본 첫 프레임은 쪽 본문보다 작은 실제 물리 상자일 수 있다.
            // 일반 내용 예산과 그리기·이어받기 띠에 같은 상한을 적용한다.
            raw.max(0.0)
                .min(accepted_source_frame_limit.unwrap_or(f64::MAX))
        });

        let reflow_blank_first_fragment_shortfall = if is_continuation {
            0.0
        } else {
            reflow_frame_raw.map_or(0.0, |(_, raw)| (-raw).max(0.0))
        };
        let reflow_blank_avail_for_rows = reflow_frame_raw.map(|(_, raw)| {
            raw.max(0.0)
                .min(accepted_source_frame_limit.unwrap_or(f64::MAX))
        });

        // 첫 조각의 저장 상자가 행 중간에서 끝나면, 앞에서 시작해 다음 행까지
        // 이어지는 병합 칸 안의 일반 글줄은 비끝 조각의 닫는 선까지 들어야 한다.
        // 저장 높이는 그대로 두고, 마지막 줄과 안여백이 선을 넘을 때만 완결 행
        // 압축을 풀어 일반 행 스캔이 같은 닫는 선으로 글줄을 고르게 한다.
        let source_complete_frame_last_row = source_complete_frame_last_row.filter(|&(row, _)| {
            let Some(closing) = reflow_blank_avail_for_rows else {
                return true;
            };
            if stored_partial_frame.is_none()
                || closing >= avail_for_rows
                || row <= cursor_row
                || row + 1 >= scan_row_count
                || !prepared.can_intra_split
                || !prepared.splittable_rows[row]
                || !matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
            {
                return true;
            }
            let engine = &prepared.layout_engine;
            let styles = input.source.styles;
            let prefix = cut_row_h[..row].iter().sum::<f64>() + cs * row as f64;
            let content = engine.row_complete_cut_content_height(row_geometry_table, row, styles);
            closing <= prefix
                || prefix + content <= closing
                || !engine.row_has_plain_line_units(row_geometry_table, row, styles)
                || !engine.spanning_cells(row_geometry_table).any(|cell| {
                    let first = usize::from(cell.row);
                    first < row && first + usize::from(cell.row_span) > row + 1
                })
        });

        // [Task #1046 Stage 2 진단] 첫/연속 fragment 의 가용공간 분해 — 렌더러
        // y_start 점프(vert_offset)·host_before 와의 정합 확인용. 동작 불변(게이트).
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            eprintln!(
                "TABLE_SPLIT_AVAIL: pi={} sec={} cursor_row={} cont={} cur_h={:.1} table_avail={:.1} caption={:.1} host_before={:.1} vert_off={:.1} outer_bottom={:.1} page_avail={:.1} header_oh={:.1} avail_for_rows={:.1} source_frame={:?} source_end={:?} allowance={:.1} start_cut={:?}",
                para_idx, st.section_index, cursor_row, is_continuation, st.current_height,
                table_available, caption_extra, host_before_overhead, vert_offset_overhead,
                fragment_outer_bottom_overhead, page_avail, header_overhead, avail_for_rows,
                saved_first_fragment_source_frame, source_first_fragment_row_end,
                source_first_fragment_overflow_allowance, start_cut,
            );
        }

        let physical_content_limit = (st.layout.body_area.height
            - fragment_flow_origin
            - caption_extra
            - host_before_overhead
            - vert_offset_overhead)
            .max(0.0);

        // 글줄보다 앞에 저장된 표는 그 줄을 이어받기 뒤에 남겨 둔다.
        // 앞 본문 바로 뒤의 첫 조각은 예산이 예약한 바깥 위 여백에서 시작한다.
        let table_leads_host_line = (st.profile.hwp5_stored_pagination_layout()
            || st.profile.hwpx_stored_layout())
            && !st.profile.session_edited()
            && table.row_count > 1
            && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
            && table.caption.is_none()
            && !table.repeat_header
            && table_footnotes.is_empty()
            && crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            && table.common.flow_with_text
            && !table.common.allow_overlap
            && table.common.vertical_offset == 0
            && matches!(para.controls.as_slice(), [Control::Table(_)])
            && para_has_visible_text(para)
            && para.control_text_positions().first() == Some(&0)
            && !st.pre_emitted_host_paras.contains(&para_idx)
            && table.outer_margin_top > 0
            && crate::renderer::px_to_hwpunit(host_before_overhead, self.dpi)
                == i32::from(table.outer_margin_top)
            && st.current_items.last().is_some_and(|item| {
                matches!(item, crate::renderer::pagination::PageItem::FullParagraph { para_index }
                    if para_index.checked_add(1) == Some(para_idx)
                        && input.source.paragraphs_all.get(*para_index)
                            .is_some_and(|previous| previous.controls.is_empty()
                                && para_has_non_whitespace_text(previous)))
            });

        FragmentBudget {
            fragment_opens_outer_top,
            physical_content_limit,
            fragment_flow_origin,
            caption_extra,
            host_before_overhead,
            terminal_outer_bottom_overhead,
            fragment_outer_bottom_overhead,
            vert_offset_overhead,
            page_avail,
            first_fragment_shortfall,
            // 내용 예산에서 실제 수용한 원본 종료선을 방출에도 전달한다.
            // 일반 행 프레임이 없는 병합 블록에서도 같은 인증을 보존한다.
            source_frame_bottom: accepted_frame_bottom.or(source_frame_bottom),
            accepted_continuation_frame: accepted_frame_bottom.is_some(),
            fragment_placement: fragment_placement
                .or_else(|| self.stored_header_fragment_placement(st, input, host_before_overhead))
                .or_else(|| {
                    (!is_continuation
                        && cursor_row == 0
                        && start_cut.is_empty()
                        && std::ptr::eq(row_geometry_table, table)
                        && (table_leads_host_line
                            || crate::renderer::float_placement::stored_rowbreak_opening_uses_host_budget(
                                st.profile, para, table,
                            )))
                    .then(|| {
                        // 예산에서 이미 예약한 원점을 paint가 같은 좌표계로 소비한다.
                        // 기존 반복 여백 분기에서 원점을 다시 추정하거나 여백을 중복하지 않는다.
                        // 이 원점은 위 캡션까지 담는 상자의 위끝이다. 캡션 높이는 paint 가 상자 안에서 한 번
                        // 더하므로 여기 넣으면 표가 캡션만큼 한 번 더 내려간다(문서 #848 51쪽).
                        let top = st.current_height + host_before_overhead + vert_offset_overhead;
                        crate::renderer::float_placement::ParagraphFloatPlacement {
                            flow: crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost,
                            anchor_y: st.current_height,
                            stored_host_origin: None,
                            stored_successor_line_origin: None,
                            table_left: None,
                            table_top: top,
                            occupied_bottom: top,
                        }
                    })
                })
                .or_else(|| {
                    grid_fragment_opens_outer_top.then(|| {
                        // 예산에서 연 같은 바깥 원점을 실제 배치에 전달한다.
                        // paint가 행 컷이나 현재 높이로 다시 추측하지 않는다.
                        let top = st.current_height + host_before_overhead + vert_offset_overhead;
                        crate::renderer::float_placement::ParagraphFloatPlacement {
                            flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                            anchor_y: st.current_height,
                            stored_host_origin: None,
                            stored_successor_line_origin: None,
                            table_left: None,
                            table_top: top,
                            occupied_bottom: top,
                        }
                    })
                })
                .or_else(|| {
                    empty_square_outer_top.or(overlay_first_outer_top).map(|_| {
                        let top = st.current_height + host_before_overhead + vert_offset_overhead;
                        crate::renderer::float_placement::ParagraphFloatPlacement {
                            flow: crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost,
                            anchor_y: st.current_height,
                            stored_host_origin: None,
                            stored_successor_line_origin: None,
                            table_left: None,
                            table_top: top,
                            occupied_bottom: top,
                        }
                    })
                }),
            scan_row_count,
            saved_first_fragment_source_frame,
            stored_partial_frame_height: stored_partial_frame.as_ref().map(|frame| frame.height),
            source_carried_band_row: stored_partial_frame
                .as_ref()
                .and_then(|frame| frame.carried_band_row),
            source_first_fragment_row_end,
            raised_opening_rows,
            source_complete_frame_last_row,
            source_first_fragment_overflow_allowance,
            header_overhead,
            avail_for_rows,
            reflow_frame_avail_for_rows,
            reflow_blank_avail_for_rows,
            reflow_blank_first_fragment_shortfall,
            reflow_frame_first_fragment_shortfall,
            single_cell_fragment_shape,
            single_cell_box_height,
        }
    }
}
