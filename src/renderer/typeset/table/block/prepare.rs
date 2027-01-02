//! 통째 배치가 실패한 뒤 표 분할 기하와 예약을 준비한다.

use crate::renderer::typeset::{
    cell_unit_row_is_atomic_here, controls, hwpunit_to_px,
    hwpx_stored_tac_table_starts_at_page_top, is_para_topbottom_float, is_synthetic_line_seg,
    is_two_row_picture_caption_rowbreak_table, line_seg_visible_bounds_px,
    native_hwp5_rowbreak_host_precedes_first_fragment, native_terminal_child_host_line_spacing,
    none_table_is_atomic_here, notes, para_has_non_whitespace_text, para_has_visible_text,
    paragraph, partial_rowbreak_fragment_spacing_px, rowbreak_table_has_internal_saved_vpos_reset,
    stored_square_picture_has_adjacent_text, table, BlockTableContinuationContext,
    BlockTableContinuationPreparedState, BlockTableContinuationSource, CaptionDirection, Control,
    PageItem, TypesetEngine, TypesetState, MIN_TOP_KEEP_PX, SINGLE_ROW_DECLARED_TRUST_MAX_RATIO,
};

use super::{BlockTableInput, SplitTableEntry};

/// 앞 쪽의 빈 줄 뒤에 새 쪽으로 이월한 표의 저장 끝이 이어지는지 확인한다.
fn deferred_table_previous_page_blanks(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_idx: usize,
    table: &crate::model::table::Table,
) -> Option<std::ops::Range<usize>> {
    use crate::model::paragraph::ColumnBreakType;

    let host = paragraphs.get(para_idx)?;
    let [anchor] = host.line_segs.as_slice() else {
        return None;
    };
    if !matches!(host.controls.as_slice(), [Control::Table(_)])
        || para_has_non_whitespace_text(host)
        || host.stored_text_partition_is_dirty()
        || is_synthetic_line_seg(anchor)
        || anchor.vertical_pos <= 0
    {
        return None;
    }

    let first = para_idx + 1;
    let table_end = i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    for (index, next) in paragraphs.iter().enumerate().skip(first) {
        let [line] = next.line_segs.as_slice() else {
            break;
        };
        if !next.controls.is_empty()
            || next.column_type != ColumnBreakType::None
            || para_has_non_whitespace_text(next)
            || next.stored_text_partition_is_dirty()
            || is_synthetic_line_seg(line)
        {
            break;
        }
        if line.vertical_pos <= anchor.vertical_pos {
            return (index > first
                && line.vertical_pos < anchor.vertical_pos
                && i64::from(line.vertical_pos) == table_end)
                .then_some(first..index);
        }
    }
    None
}

impl TypesetEngine {
    pub(super) fn prepare_block_table_continuation<'a>(
        &self,
        st: &mut TypesetState,
        input: BlockTableInput<'a>,
        entry: SplitTableEntry<'a>,
    ) -> (
        BlockTableContinuationContext,
        BlockTableContinuationSource<'a>,
    ) {
        let mut first_anchor_offset_consumed = false;
        let BlockTableInput {
            para_idx,
            ctrl_idx,
            para,
            table,
            ft,
            fmt,
            styles,
            budget_para_start_height,
            paragraphs_all,
            composed_all,
            ..
        } = input;
        let SplitTableEntry {
            mut computed_host_tail,
            mut total_footnote,
            next_starts_new_page,
            next_rewinds_after_table,
            host_spacing_total,
            mut table_total,
            stored_ordinary_rowbreak_rewind_uses_actual_footnote_boundary,
            mut available,
            declared_object_total,
            native_hwp5_internal_reset_rewind_needs_anchor_resync,
            placement_para_start_height,
            source_anchor_splits_here,
            stored_rewinding_rowbreak_uses_painted_row_footprint,
            closed_source_frame_placement,
            closed_source_frame_key,
            unconstrained_host_placement,
            constrain_host_placement,
            mt,
            row_geometry_table,
            declared_table_height,
            stored_completed_row_frames,
            ..
        } = entry;
        let row_count = mt.row_heights.len();
        let cs = mt.cell_spacing;
        let can_intra_split = !mt.cells.is_empty()
            || super::unrestricted_float::independent_child_can_split(
                input,
                st.base_available_height(),
            );
        let base_available = st.base_available_height();
        // 표 조각의 괘선은 실제 본문 영역에 그린다. 쪽 하단 허용치는 글줄 수용에
        // 사용하지만, 행 컷이 이 공간까지 쓰면 표 조각이 꼬리말이나 본문 경계에
        // 걸려 잘릴 수 있다.
        let mut table_available = (available - st.layout.pagination_tolerance_px).max(0.0);

        // Cut projection also depends on the document's full body height.
        // Prime it before filling CellUnit caches, as actual paint does, so a
        // small page cannot cache the 900px fallback's different child ledger.
        let layout_engine = crate::renderer::layout::LayoutEngine::new(self.dpi);
        self.prime_section_cell_context(&layout_engine);
        layout_engine.set_layout_profile(st.profile);
        layout_engine.prime_column_layout_env(&st.layout);
        // 행 컷 측정도 같은 렌더링의 일부이므로 조판기와 동일한 표 출처를 사용한다.
        layout_engine
            .set_render_normalization_overlay(std::sync::Arc::clone(&self.render_normalization));
        let _geometry_rows = layout_engine.table_rows_scope(row_geometry_table);
        let _host_rows = layout_engine.table_rows_scope(table);
        let _row_heights = layout_engine.table_row_heights_scope(table, styles);
        layout_engine.remember_stored_frame_rows(row_geometry_table, &mt.row_heights);
        // [Task #993] rowspan(row_span>1) 셀이 걸친 행 — 컷 모델(advance_row_cut)은
        // row_span==1 셀만 다루므로 rowspan 셀 높이를 측정하지 못한다. 구현계획서
        // §4대로 rowspan 행은 MeasuredTable 행 높이를 권위로 쓴다(렌더러도 동일).
        let rowspan_touched = row_geometry_table.rows_touched_by_rowspans(row_count);
        // [Task #993/#1022] 행별 전체 높이(fresh, 빈 컷). HeightMeasurer 와 정합된
        // row_cut_content_height(셀별 max(cell.height, content+pad_cell) 의 행 max)
        // 로 측정해 렌더러와 단일 측정 공간을 공유한다.
        //
        // rowspan 행은 기본적으로 저장 행 높이(MeasuredTable)를 기준으로 삼는다. 다만
        // 같은 행의 row_span==1 셀 내용이 저장 행 높이를 초과하면, 저장 높이가 실제
        // 셀 내용보다 작게 기록된 경우이므로 컷 높이를 쓴다.
        // 이 판정은 파일명/페이지가 아니라 표 셀 내용 높이와 저장 행 높이의 차이에 근거한다.
        let row_has_stored_square_picture_flow = |row: usize| {
            if !st.profile.hwp5_stored_pagination_layout()
                || !matches!(
                    row_geometry_table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
            {
                return false;
            }
            layout_engine
                .cells_starting_on_row(row_geometry_table, row)
                .any(|cell| {
                    cell.row as usize == row
                        && cell.row_span == 1
                        && cell.paragraphs.iter().enumerate().any(|(para_idx, para)| {
                            para.controls.iter().enumerate().any(|(control_idx, _)| {
                                stored_square_picture_has_adjacent_text(cell, para_idx, control_idx)
                            })
                        })
                })
        };
        // 저장 줄 없는 빈 문단이 비-TAC 어울림 그림·도형만 앵커한 칸은 cell_units 가
        // 400HU 자리 줄·개체 높이(오프셋 제외)·뒤 줄을 세로로 쌓는다. 측정과 그리기는
        // 같은 칸을 `max(글줄, 개체 바닥)` 으로 잰다(height_measurer 의 wrap_bottom).
        // 온전한 행 높이를 쌓기 값으로 예약하면 표 뒤 흐름이 그 차이만큼 내려가고, 쪽을
        // 넘는 표는 그린 행보다 큰 예약 때문에 들어갈 행을 다음 쪽으로 넘긴다.
        // 측정 높이를 쓰는 행은 두 가지다.
        //  1. 앵커 문단 뒤에 다른 문단이 이어지는 칸: 그 뒤 줄이 개체 옆에 놓여 쌓기가
        //     과대해진다(표를 둔 문단도 저장 줄 없는 빈 문단일 때).
        //  2. 칸의 선언 높이가 앵커한 개체의 바닥과 안 여백을 이미 담는 칸(사진 칸): 파일이
        //     적은 칸 높이가 `개체 바닥 + 안 여백` 이상이므로 자리 줄을 개체 위에 쌓은 높이는
        //     그 칸의 높이가 아니다. 웹한글기안기는 그 행을 선언 높이로 그리고 그 높이로 쪽
        //     끝까지 행을 담는다. 표를 둔 문단의 글자 유무는 칸 높이와 무관하다.
        // 선언 높이가 개체를 담지 못하는 칸(개체가 행을 키우는 도장 칸, 한 줄에 그림 여러
        // 장을 둔 칸)은 종전 쌓기 예약을 유지한다 — 그 행만 측정 높이로 바꾸면 행을 가르는
        // 장부(cell_units)와 높이가 어긋나 그림이 두 쪽에 나뉘어 그려지거나 빠지고, 작은
        // 표의 머리 행이 쪽 끝에 홀로 남는다.
        let is_unstored_square_object_anchor = |cell_para: &crate::model::paragraph::Paragraph| {
            crate::renderer::para_has_no_stored_line_segs(cell_para)
                && cell_para.text.trim().is_empty()
                && cell_para.controls.iter().any(|control| {
                    let common = match control {
                        Control::Picture(pic) => &pic.common,
                        Control::Shape(shape) => shape.common(),
                        _ => return false,
                    };
                    !common.treat_as_char
                        && matches!(common.text_wrap, crate::model::shape::TextWrap::Square)
                })
        };
        // 칸의 선언 높이가 문단에 매인 모든 개체의 바닥(문단 기준 세로 오프셋 + 높이)과
        // 위아래 안 여백을 담는가.
        let declared_height_holds_objects =
            |cell: &crate::model::table::Cell, cell_para: &crate::model::paragraph::Paragraph| {
                let padding =
                    i64::from(cell.effective_vertical_padding_hu(&row_geometry_table.padding));
                cell_para.controls.iter().all(|control| {
                    let common = match control {
                        Control::Picture(pic) => &pic.common,
                        Control::Shape(shape) => shape.common(),
                        _ => return true,
                    };
                    let top = if matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                    {
                        i64::from(
                            crate::renderer::float_placement::cell_wrap_vertical_offset_hu(common),
                        )
                    } else {
                        0
                    };
                    top + i64::from(common.height) + padding <= i64::from(cell.height)
                })
            };
        let unstored_stamp_table = !row_geometry_table.common.treat_as_char
            && crate::renderer::para_has_no_stored_line_segs(para)
            && para.text.trim().is_empty();
        let not_inline_table = !row_geometry_table.common.treat_as_char;
        let row_has_unstored_square_object_anchor = |row: usize| {
            layout_engine
                .cells_starting_on_row(row_geometry_table, row)
                .any(|cell| {
                    cell.row as usize == row
                        && cell.row_span == 1
                        && ((unstored_stamp_table
                            && cell.paragraphs.split_last().is_some_and(|(_, anchors)| {
                                anchors
                                    .iter()
                                    .any(|cell_para| is_unstored_square_object_anchor(cell_para))
                            }))
                            || (not_inline_table
                                && cell.paragraphs.iter().any(|cell_para| {
                                    is_unstored_square_object_anchor(cell_para)
                                        && declared_height_holds_objects(cell, cell_para)
                                })))
                })
        };
        // 저장 줄 없는 칸의 어울림 그림 바닥 규칙이 글줄을 그림 아래로 실제로 내린 칸이 든
        // 행(사진 아래 이름표)도 측정 높이를 쓴다. 배치와 높이 측정은 같은 바닥 규칙
        // (`CellSquareStackTextFloor`)으로 글줄을 그림 아래에 두므로 측정 높이가 곧 그린
        // 높이다. 칸 유닛은 줄 단위로 더해 그 이동을 모르므로 쓰지 않는다. 바닥 규칙의
        // 호스트(저장 줄 없는 빈 문단의 비-TAC 어울림 그림)는 위 빈 앵커 문단 조건의 칸에
        // 들므로, 겹치는 행은 두 조건 모두 같은 측정 높이를 쓴다. 이 조건이 더 덮는 것은
        // 글자처럼 취급한 표의 행뿐이다. 바닥 규칙이 아무것도 옮기지 않는 그런 행은 종전
        // 유닛 높이를 그대로 쓴다.
        let row_has_square_floor_moved_text = |row: usize| {
            layout_engine
                .cells_starting_on_row(row_geometry_table, row)
                .any(|cell| {
                    cell.row as usize == row
                        && cell.row_span == 1
                        && layout_engine.cell_square_floor_moves_text(
                            cell,
                            row_geometry_table,
                            styles,
                        )
                })
        };
        // 사진 행의 온전한 상자는 같은 그림 바닥과 칸 안 여백을 쓴다.
        let row_has_unstored_topbottom_picture_cell = |row: usize| {
            not_inline_table
                && layout_engine
                    .cells_starting_on_row(row_geometry_table, row)
                    .any(|cell| {
                        cell.row as usize == row
                            && cell.row_span == 1
                            && crate::renderer::float_placement::unstored_standalone_topbottom_picture(cell)
                                .is_some()
                    })
        };
        let cut_row_h: Vec<f64> = (0..row_count)
            .map(|r| {
                let has_single_row_cells = layout_engine
                    .cells_starting_on_row(row_geometry_table, r)
                    .any(|c| c.row_span == 1);
                let row_cut_h = if row_has_stored_square_picture_flow(r)
                    || row_has_unstored_square_object_anchor(r)
                    || row_has_square_floor_moved_text(r)
                    || row_has_unstored_topbottom_picture_cell(r)
                {
                    // native HWP5 RowBreak stores the adjacent text LINE_SEG ladder as
                    // the authoritative row height. Recomputing this whole row from
                    // cell_units would add the same Square flow band again.
                    mt.row_heights[r]
                } else if has_single_row_cells {
                    layout_engine.row_cut_content_height(row_geometry_table, r, &[], &[], styles)
                } else {
                    0.0
                };
                let row_content_exceeds_stored =
                    has_single_row_cells && row_cut_h > mt.row_heights[r];
                let allow_rowspan_content_height = row_content_exceeds_stored;
                if rowspan_touched[r] && (!has_single_row_cells || !allow_rowspan_content_height) {
                    mt.row_heights[r]
                } else if has_single_row_cells {
                    row_cut_h
                } else {
                    mt.row_heights[r]
                }
            })
            .collect();
        // 온전한 행을 받는 경로는 실제 paint footprint를 예약한다. 셀 선언
        // 높이에 비해 패딩이 과대하면 내용 컷은 축소된 패딩을 쓰지만, 전체 행은
        // MeasuredTable의 콘텐츠+패딩 높이를 그린다(#7234). 부분 컷 좌표는 유지한다.
        // 중첩 표 등 컷 높이를 실제 배치에도 쓰는 행은 같은 owner 판정으로 제외한다.
        let painted_row_heights = layout_engine.resolve_row_heights_trusting_declared(
            row_geometry_table,
            row_geometry_table.col_count as usize,
            row_count,
            Some(mt),
            styles,
            row_geometry_table.common.treat_as_char,
            false,
        );
        // CellBreak의 선언 상자가 온전한 앞 행들의 실제 paint 높이 합과 닫히면
        // 그 상자는 전체 표가 아닌 첫 저장 조각의 소유를 기록한다. 원점은 현재
        // 배치가 정하며, 이 결과는 같은 행 스캔의 종료 경계에만 전달한다.
        let declared_cellbreak_prefix_end = (st.profile.hwp5_stored_pagination_layout()
            && !st.profile.session_edited()
            && !para.stored_text_partition_is_dirty()
            && !para_has_visible_text(para)
            && !self
                .render_normalization
                .table_text_reflowed(row_geometry_table)
            && std::ptr::eq(row_geometry_table, table)
            && table.layout_page_break() == crate::model::table::TablePageBreak::CellBreak
            && !table.common.treat_as_char
            && is_para_topbottom_float(&table.common)
            && table.common.height > 0
            && table.common.height <= i32::MAX as u32
            && table.cells.iter().all(|cell| cell.row_span == 1)
            && para.line_segs.len() == 1
            && para
                .line_segs
                .iter()
                .all(|line| !is_synthetic_line_seg(line)))
        .then(|| {
            let frame = hwpunit_to_px(table.common.height as i32, self.dpi);
            let mut bottom = 0.0;
            for (row, height) in painted_row_heights
                .iter()
                .enumerate()
                .take(row_count.saturating_sub(1))
            {
                if !layout_engine.whole_fragment_row_uses_measured_height(row_geometry_table, row)
                    || table
                        .cells
                        .iter()
                        .filter(|cell| usize::from(cell.row) == row)
                        .any(|cell| {
                            cell.dirty_flag
                                || cell.paragraphs.iter().any(|paragraph| {
                                    paragraph.stored_text_partition_is_dirty()
                                        || paragraph.cell_format_vpos_dirty
                                        || paragraph.line_segs.is_empty()
                                        || paragraph.line_segs.iter().any(|line| {
                                            line.line_height <= 0 || is_synthetic_line_seg(line)
                                        })
                                })
                        })
                {
                    return None;
                }
                bottom += height + if row > 0 { cs } else { 0.0 };
                let roundoff =
                    f64::EPSILON * (bottom.abs() + frame.abs()).max(1.0) * (row + 2) as f64;
                if (bottom - frame).abs() <= roundoff {
                    return Some(row + 1);
                }
                if bottom > frame {
                    return None;
                }
            }
            None
        })
        .flatten();
        // 선언 높이가 첫 저장 조각만 나타내는 표는 전체 MeasuredTable 높이를
        // 행별 예약으로 되돌려 넣을 수 없다. 전체 행의 paint 합과 선언 object
        // 상자가 일치할 때만 같은 온전한 표의 패딩 차이라고 입증된다.
        let declared_whole_table_matches_paint = row_geometry_table.common.height > 0
            && (painted_row_heights
                .iter()
                .zip(&cut_row_h)
                .enumerate()
                .map(|(row, (painted, cut))| {
                    // 중첩 행은 아래 paint에서도 내용 컷 높이를 소비한다. 서로 다른
                    // 소유자의 높이를 모두 MeasuredTable로 합치면 짧은 중첩 꼬리가
                    // 있는 표의 앞 행까지 과예약한다(76076 p81).
                    if layout_engine
                        .whole_fragment_row_uses_measured_height(row_geometry_table, row)
                    {
                        *painted
                    } else {
                        *cut
                    }
                })
                .sum::<f64>()
                + cs * row_count.saturating_sub(1) as f64
                - hwpunit_to_px(row_geometry_table.common.height as i32, self.dpi))
            .abs()
                <= 0.1;
        let whole_row_fit_h: Vec<f64> = cut_row_h
            .iter()
            .zip(&painted_row_heights)
            .enumerate()
            .map(|(row, (cut, painted))| {
                let padding_explains_drift = layout_engine
                    .whole_row_height_diff_is_padding_reduction(
                        row_geometry_table,
                        row,
                        *cut,
                        *painted,
                    );
                if stored_rewinding_rowbreak_uses_painted_row_footprint
                    || layout_engine
                        .reflowed_fragment_row_uses_measured_height(row_geometry_table, row)
                {
                    // 온전한 행은 실제 배치가 소유한 측정 높이를 함께 예약한다.
                    // 재조판에서는 원본 저장 프레임이나 저장 안전 여유를 재사용하지 않는다.
                    cut.max(mt.row_heights[row])
                } else if (declared_whole_table_matches_paint && padding_explains_drift
                    || layout_engine.stored_whole_row_padding_frame(
                        row_geometry_table,
                        row,
                        *cut,
                        *painted,
                    ))
                    && layout_engine
                        .whole_fragment_row_uses_measured_height(row_geometry_table, row)
                {
                    cut.max(*painted)
                } else {
                    *cut
                }
            })
            .collect();
        // 첫 저장 프레임의 잔여도 스캔이 수용하는 앞 행의 물리 원점으로 계산한다.
        // 중간 paint 높이 해소가 캐시에 남으면 같은 컷을 받은 뒤 끝 행을 다시 늘린다.
        layout_engine.remember_stored_frame_rows(row_geometry_table, &whole_row_fit_h);
        // p106은 paint footprint 기준 row 0–3이 body bottom보다 3.9px 앞에서
        // 끝나지만, 한컴은 다음 행을 이어받기 조각으로 소유한다. 이 4px은 저장
        // 되감김 첫 조각의 꼬리말 경계에 있는 기존 여유이며 전역 안전
        // margin이 아니다. partial row와 continuation에는 적용하지 않는다.
        const STORED_REWIND_FIRST_FRAGMENT_PAINT_FOOTER_GUARD_PX: f64 = 4.0;
        let first_fragment_painted_row_footer_guard =
            if stored_rewinding_rowbreak_uses_painted_row_footprint
                // 가시 호스트가 표의 양수 오프셋 구간을 점유하면 남은 오프셋만
                // 조각을 내린다. 이 경로는 정확한 기존 각주 경계를 이미 쓰므로
                // 빈 호스트 안전값까지 다시 빼면 캡션을 복원한 표27의 들어가는
                // 마지막 행이 약1px 차이로 불필요하게 이월된다.
                && !native_hwp5_rowbreak_host_precedes_first_fragment(para, table)
                && whole_row_fit_h
                    .iter()
                    .zip(&cut_row_h)
                    .any(|(painted, cut)| painted > &(cut + 0.5))
            {
                STORED_REWIND_FIRST_FRAGMENT_PAINT_FOOTER_GUARD_PX
            } else {
                0.0
            };

        // [Task #1046 Stage 1] 분할 표 cut 행높이 vs 렌더러 MeasuredTable 행높이 비교.
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            let cut_sum: f64 = cut_row_h.iter().sum();
            let mt_sum: f64 = mt.row_heights.iter().sum();
            eprintln!(
                "TABLE_CUT_DRIFT: pi={} sec={} cut_sum={:.1} mt_sum={:.1} diff={:+.1} cut_rows={:?} mt_rows={:?}",
                para_idx, st.section_index, cut_sum, mt_sum, mt_sum - cut_sum,
                cut_row_h.iter().map(|h| (h * 10.0).round() / 10.0).collect::<Vec<_>>(),
                mt.row_heights.iter().map(|h| (h * 10.0).round() / 10.0).collect::<Vec<_>>(),
            );
        }

        let actual_first_boundary = st.base_available_height()
            - st.current_footnote_height
            - st.current_zone_y_offset
            - st.current_bottom_fixed_exclusion;
        let source_row_frames = stored_completed_row_frames.or_else(|| {
            layout_engine.native_single_cell_source_row_frames(
                para,
                paragraphs_all.get(para_idx + 1)?,
                table,
                styles,
            )
        });
        let source_row_first_frame_fits = st.col_count == 1
            && std::ptr::eq(table, row_geometry_table)
            && ft.table_footnotes.is_empty()
            && source_row_frames.as_ref().is_some_and(|frame| {
                let base = st.vpos_page_base.unwrap_or(0);
                frame.opening_anchor_hu >= base
                    && frame.opening_table_top_hu >= frame.opening_anchor_hu
                    && frame
                        .opening_table_top_hu
                        .checked_sub(base)
                        .is_some_and(|top| {
                            hwpunit_to_px(top, self.dpi) + frame.opening_height
                                <= actual_first_boundary
                        })
            });
        let empty_opening_row_frame = (st.col_count == 1
            && std::ptr::eq(table, row_geometry_table))
        .then(|| paragraphs_all.get(para_idx + 1))
        .flatten()
        .and_then(|next| {
            layout_engine.saved_picture_row_empty_opening_frame(para, next, table, styles)
        })
        .filter(|frame| {
            let positive_offset =
                hwpunit_to_px((table.common.vertical_offset as i32).max(0), self.dpi);
            let available = actual_first_boundary
                - st.current_height
                - ft.host_spacing.before
                - positive_offset;
            st.current_height > 0.0
                && frame.opening_height <= available + 0.5
                && (frame.deferred_picture_band_height.is_none()
                    || frame.continuation_height > available)
                && frame.continuation_height <= base_available
        });

        // [#3738 Stage 9/17] RowBreak 표의 셀 각주를 첫 행 전부터 전부 예약하면,
        // 표가 여러 physical page로 나뉘는 경우에도 첫 fragment가 통째로 밀린다.
        // 실제로 표 25(pi=885)는 18개 URL 각주 667px을 먼저 빼서 p78의 표 시작을
        // 막고, 마지막 fragment에 전부 등록해 p80 표 위로 겹쳤다. native HWP5의
        // rowspan 없는 RowBreak 표는 fragment를 먼저 확정한 뒤 그 page에 들어가는
        // 각주만 순서대로 queue한다. HWPX와 rowspan/intra-row ownership은 기존 경로를
        // 유지한다.
        let no_table_note_available = {
            let projected = st.projected_footnote_height(0.0, 0);
            (st.base_available_height()
                - projected
                - st.current_zone_y_offset
                - st.layout.pagination_tolerance_px)
                .max(0.0)
        };
        // [#3820 Stage 11] p174의 표 46처럼 1×1 빈-host RowBreak 표도 실제 셀은
        // 여러 physical fragment로 나뉠 수 있다. 이 형상에 표 전체 각주를 먼저
        // 예약하면, 첫 marker(223)가 현쪽에 있더라도 그림과 뒤 문단을 위한 본문
        // 공간까지 빼앗아 p174→p176으로 한 쪽씩 늦어진다. 한글은 첫 fragment에는
        // marker만 두고, 다음 fragment의 footer lane에 223–231을 둔다.
        //
        // 일반 단일 행 표까지 queue로 넓히면 작은 고정-height 표의 각주 ownership이
        // 바뀐다. native HWP5·비-TAC·TopAndBottom·빈 host·RowBreak·1×1,
        // 8개 이상 각주, 그리고 measured 높이가 declared 높이의 1.5배를 넘는
        // 실제 대형 cell이라는 저장/측정 계약을 모두 요구한다. 최소 한 줄만
        // 시작할 수 있는 본문 여백도 확인해, 빈 조각을 만드는 경우는 제외한다.
        let native_hwp5_oversized_single_row_fragment_queues_footnotes =
            !table.common.treat_as_char
                && st.profile.hwp5_stored_pagination_layout()
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && !para_has_visible_text(para)
                && row_count == 1
                && table.cells.len() == 1
                && ft.table_footnote_count >= 8
                && table_total > declared_object_total * SINGLE_ROW_DECLARED_TRUST_MAX_RATIO
                && st.current_height > 0.5
                && no_table_note_available >= st.current_height + MIN_TOP_KEEP_PX + 0.5;
        // 한컴이 cell-footnote의 첫 두 stored line을 모두 `vpos=0`으로 저장한
        // 경우에는 표가 작고 terminal이어도 각주 자체가 physical page 둘을
        // 소유한다(p176 note 234). 전체 각주를 먼저 예약하는 일반 경로에서는
        // 이 명시적 경계를 보존할 수 없으므로 fragment queue가 맡는다.
        let native_hwp5_stored_page_footnote_split = ft.table_footnotes.iter().any(|note| {
            note.fragment_split
                .is_some_and(|split| split.force_next_page)
        });
        // 각 각주가 통째 단위여도 수용한 RowBreak 본문 조각이 각주 큐를 소유한다.
        // 각주 내부 재시작은 그 각주의 앞·뒤 조각을 선택하며,
        // 다른 조각의 각주를 이월하기 위한 필수 조건이 아니다.
        // 진입점의 통째 표 예약과 편집·재조판 경로에는 적용하지 않는다.
        let hwpx_saved_single_cell_frame = (!ft.table_footnotes.is_empty())
            .then(|| layout_engine.saved_single_cell_opening_frame_cut(table, styles))
            .flatten()
            .filter(|(_, height)| no_table_note_available >= st.current_height + height);
        let hwpx_stored_table_footnote_queue = st.profile.hwpx_stored_layout()
            && !st.profile.session_edited()
            && !self.render_normalization.table_text_reflowed(table)
            && is_para_topbottom_float(&table.common)
            && st.col_count == 1
            && (table.row_count > 1 || hwpx_saved_single_cell_frame.is_some());
        let queue_table_footnotes = !table.common.treat_as_char
            && (st.profile.hwp5_stored_pagination_layout() || hwpx_stored_table_footnote_queue)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && !ft.table_footnotes.is_empty()
            // 병합 셀 각주의 마지막 조각 소유는 emit의 같은 큐가 판정한다.
            // 여기서 병합 셀을 제외하면 그 경로에 도달하지 못하고 표 전체
            // 각주를 첫 조각 예산에서 미리 예약하게 된다.
            && table.cells.iter().all(|cell| cell.row_span >= 1)
            && ((row_count > 1
                // 기존 page의 일반 각주는 유지한 채, 표 첫 행만은 실제로 시작할 수 있어야 한다.
                && no_table_note_available >= st.current_height + cut_row_h[0] + 0.5)
                || empty_opening_row_frame.is_some()
                || hwpx_saved_single_cell_frame.is_some()
                || native_hwp5_oversized_single_row_fragment_queues_footnotes
                || native_hwp5_stored_page_footnote_split);
        if queue_table_footnotes {
            if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
                eprintln!(
                    "TABLE_FOOTNOTE_QUEUE pi={} rows={} notes={} no_table_available={:.1} cur_h={:.1}",
                    para_idx,
                    row_count,
                    ft.table_footnote_count,
                    no_table_note_available,
                    st.current_height,
                );
            }
            // 이미 이 쪽에 속한 저장 각주는 paint와 같은 선택 줄 상자로 예약한다.
            // 뒤 표 각주의 큐를 여는 것과 현재 각주 영역의 높이는 별개 소유다.
            let current_painted_note_height = (st.col_count == 1)
                .then(|| {
                    crate::renderer::typeset::notes::footnotes::measure::BodyFootnoteMeasure {
                        engine: self,
                        styles,
                    }
                    .stored_current_area_height(st, paragraphs_all)
                })
                .flatten();
            if let Some(height) = current_painted_note_height {
                st.reserve_painted_footnote_area(height);
            }
            total_footnote = st.projected_footnote_height(0.0, 0);
            available =
                (st.base_available_height() - total_footnote - st.current_zone_y_offset).max(0.0);
            // row cut과 문서 저장 높이의 sub-pixel 변환 차이로, 기준 PDF에서
            // 정확히 바닥에 닿는 마지막 행을 불필요하게 다음 fragment로 보내지
            // 않도록 이 작은 queue 경로에만 round-off 여유를 준다. 위의 대형
            // 단일-cell 계약은 그림 66 뒤 마지막 1줄을 2.4px 차이로 p175에
            // 남기는 실제 HWP5 저장 반올림도 함께 보정한다. 이 값은 해당
            // footnote-queue 형상에만 적용되며 일반 표의 body 경계를 넓히지 않는다.
            let queue_footer_roundoff_slack =
                if native_hwp5_oversized_single_row_fragment_queues_footnotes {
                    4.0
                } else {
                    1.0
                };
            table_available = (available - st.layout.pagination_tolerance_px
                + queue_footer_roundoff_slack)
                .min(st.base_available_height() + queue_footer_roundoff_slack)
                .max(0.0);
            st.mark_fragment_footnotes_queued((para_idx, ctrl_idx));
        }

        // 첫 행이 남은 공간보다 크면 다음 페이지로 (인트라-로우 분할 가능성 확인).
        let host_frame = (
            st.pages.len(),
            st.current_column,
            st.current_zone_y_offset.to_bits(),
        );
        // 첫 조각의 괘선은 문단 기준이며 통째 개체는 바깥 여백 상자를 포함한다.
        // 원본 프레임은 소유 단이 같을 때만 재사용한다. 일반 문단 프레임은
        // 배제 영역을 만들기 전에 변환해 행 예산과 실제 배치에서 함께 소비한다.
        let source_control_frame =
            closed_source_frame_placement.filter(|_| closed_source_frame_key == host_frame);
        // 계산된 호스트 배치는 이미 현재 글줄의 점유 끝으로 인증됐다.
        // 저장 줄 전용 질의로 다시 거부하면 편집 후 호스트가 표 뒤에 중복 방출된다.
        // 빈 개체 앵커는 계산 줄이 있어도 별도 텍스트 공간을 소유하지 않는다.
        let stored_empty_lead = st.profile.hwpx_stored_layout()
            && !st.profile.session_edited()
            && unconstrained_host_placement.is_some_and(|placement| {
                placement.stored_host_origin.is_some()
                    && placement.flow == crate::renderer::float_placement::ParagraphFloatFlow::Exclusion
            })
            && paragraphs_all.get(para_idx + 1).is_some_and(|next| {
                crate::renderer::float_placement::ParagraphFloatPlacement::stored_empty_offset_host_owns_line(
                    para, table, ctrl_idx, next,
                )
            });
        let host_owns_opening_line = (fmt.computed_host_lines.is_some()
            && para_has_non_whitespace_text(para))
            || stored_empty_lead
            || crate::renderer::float_placement::partial_table_opening_host_owns_lead(
                para, table, ctrl_idx, false,
            );
        let fragment_host_placement = if computed_host_tail.is_some() {
            // prefix·표 위 여백은 entry의 같은 계획이 이미 소비했다.
            // 마지막 호스트 줄의 높이나 양수 offset을 다시 가산하지 않는다.
            unconstrained_host_placement
        } else {
            source_control_frame.or_else(|| {
            unconstrained_host_placement
                .filter(|_| placement_para_start_height + fmt.height_for_fit <= available)
                .map(|placement| {
                    // 저장 글줄과 공유한 원점이 있는 글 앞 앵커는 entry에서
                    // 이미 앞 간격 이전 문단 원점으로 만들었다. 같은 간격을
                    // 다시 빼지 않는다. 원점 인증이 없는 기존 흐름 앵커와
                    // 계산 줄·글 끝 앵커는 기존 첫 조각 변환을 유지한다.
                    let anchor_includes_before = fmt.computed_host_lines.is_some()
                        || placement.stored_host_origin.is_none()
                        || !crate::renderer::float_placement::ParagraphFloatPlacement::stored_head_host_lines_are_valid(
                            para, table, ctrl_idx,
                        );
                    let applied_before = if anchor_includes_before
                        && placement_para_start_height > 0.0
                    {
                        fmt.spacing_before
                    } else {
                        0.0
                    };
                    // 빈 개체 앵커에는 표 앞에서 소비할 독립 글줄이 없다.
                    // 실제 paint와 같은 호스트 소유 질의로 첫 조각의 하한을 정한다.
                    let host_line_height = if host_owns_opening_line { fmt.computed_host_lines.as_ref().map_or_else(
                        || {
                            para.line_segs
                                .last()
                                .map_or(0.0, |line| hwpunit_to_px(line.line_height, self.dpi))
                        },
                        |lines| lines.last().map_or(0.0, |line| line.height),
                    ) } else { 0.0 };
                    let reflow_empty_host =
                        crate::renderer::float_placement::empty_table_host_uses_shared_formatted_box(
                            para, table, Some(&placement),
                        );
                    let keeps_empty_outer_box = reflow_empty_host
                        || (!host_owns_opening_line && !para_has_non_whitespace_text(para));
                    let mut fragment = if keeps_empty_outer_box {
                        // 빈 앵커의 앞 간격·바깥 위 여백은 이미 개체 상자에 있다.
                        // 글줄 하한으로 재변환하면 그 원점을 버리므로 상자를 보존한다.
                        let mut fragment = placement;
                        fragment.stored_successor_line_origin = None;
                        fragment
                    } else {
                        placement.for_first_fragment(
                            table,
                            placement_para_start_height,
                            applied_before,
                            host_line_height,
                            self.dpi,
                        )
                    };
                    // 전체 개체 상자를 첫 조각으로 바꾸면서 빠진 바깥 위 여백도
                    // 예약·배치가 소비할 같은 원점에 한 번만 포함한다.
                    // 저장 줄 없이 계산한 host 글줄은 `from_computed_*host` 가 모든 글줄이 문단
                    // 기준 오프셋 위끝 전에 끝날 때만 이 배치를 만든다 — 저장 글줄이 표 앞에서
                    // 끝나는 #7531 형상과 같은 독립 밴드라 글줄이 표 위 여백을 소유하지 않는다.
                    // 첫 조각 예산(`host_before_overhead`)은 이미 그 여백을 예약하므로 원점도
                    // 같이 연다(70833 12쪽 `pi=83`: 한/글 2020 괘선 275.06px = 제목 줄 상단
                    // 235.6 + 오프셋 23.79 + 바깥 위 1.88 + 캡션 2.67 + 캡션 간격 11.33).
                    // 칸 단위로 나뉘어도 저장 글줄이 표 위의 독립된 띠를 소유하면
                    // 첫 조각의 바깥 여백은 표 몫이다. for_first_fragment가 제거한
                    // 여백을 공통 원점에 복원해 행 예산과 배치가 한 번씩만 쓰게 한다.
                    let independent_cellbreak_host = table.layout_page_break()
                        == crate::model::table::TablePageBreak::CellBreak
                        && host_owns_opening_line
                        && table.common.flow_with_text
                        && !table.common.allow_overlap
                        && crate::renderer::float_placement::stored_independent_table_frame_host(
                            para, table,
                        );
                    if !keeps_empty_outer_box
                        && (crate::renderer::float_placement::stored_hwpx_cut_owns_outer_frame(
                            st.profile.hwpx_stored_layout() && !st.profile.hwp5_origin_hwpx() && !st.profile.session_edited(),
                            para, table,
                        ) || crate::renderer::float_placement::stored_body_filling_rowbreak_frame(
                        para,
                        table,
                        st.layout.body_area.height,
                        self.dpi,
                        st.profile.hwpx_stored_layout(),
                        st.profile.session_edited(),
                    ) || crate::renderer::float_placement::column_rowbreak_fragment_opens_outer_top(
                        false,
                        (st.profile.hwpx_stored_layout()
                            || self.profile.get().hwp5_stored_pagination_layout()).then_some(para),
                        table,
                        false,
                        0,
                        &[],
                        false,
                    ) || crate::renderer::float_placement::empty_host_cellbreak_fragment_repeats_outer_margin(
                        st.profile.hwpx_stored_layout() || self.profile.get().hwp5_stored_pagination_layout(),
                        para, table,
                    ) || ((st.profile.hwp5_stored_pagination_layout()
                        || st.profile.hwpx_stored_layout())
                        && !st.profile.session_edited()
                        && (independent_cellbreak_host
                            || matches!(table.layout_page_break(), crate::model::table::TablePageBreak::RowBreak))
                        && crate::renderer::float_placement::ParagraphFloatPlacement::stored_host_lines_are_valid(
                            para, table, ctrl_idx,
                        )) || (para_has_non_whitespace_text(para)
                        && fmt.computed_host_lines.is_some())) {
                        let top_margin = hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
                        fragment.table_top += top_margin;
                        fragment.occupied_bottom += top_margin;
                    }
                    constrain_host_placement.constrain(fragment, st)
                })
        })
        };
        // 닫힌 폭0 개체 앵커는 표 공간을 소유하며 별도 빈 글줄을 전진시키지 않는다.
        // 실제 호스트 텍스트가 있는 내부 개체는 그 글줄의 기존 소유를 유지한다.
        // 계산한 앞·뒤 줄 계획은 entry와 continuation이 각 범위를 방출한다.
        // 같은 호스트 전체를 여기서 다시 pre-emit하면 첫 조각과 끝 조각에 중복된다.
        let host_owns_text_lines = computed_host_tail.is_none()
            && host_owns_opening_line
            && !crate::renderer::float_placement::empty_table_host_uses_shared_formatted_box(
                para,
                table,
                fragment_host_placement.as_ref(),
            )
            && (source_control_frame.is_none() || para_has_non_whitespace_text(para));
        // 글 없는 호스트의 계산 줄도 표 위 틈에 다음 글 문단이 들어가면 그 문단 앞에서
        // 자기 자리를 쓴다. 표 조각을 먼저 내면 그 문단이 마지막 조각 뒤로 밀린다.
        let host_owns_text_lines = host_owns_text_lines
            || (computed_host_tail.is_none()
                && fragment_host_placement.as_ref().is_some_and(|placement| {
                    self.computed_empty_host_gap_takes_successor(
                        st,
                        para_idx,
                        placement,
                        paragraphs_all,
                        composed_all,
                        styles,
                    )
                }));
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            eprintln!(
                "TABLE_FRAGMENT_HOST pi={para_idx} ci={ctrl_idx} source={source_control_frame:?} placement={fragment_host_placement:?} owns_lines={host_owns_text_lines} line_count={} computed_lines={} flow={:.6} origin={placement_para_start_height:.6}",
                fmt.line_heights.len(),
                fmt.computed_host_lines.as_ref().map_or(0, Vec::len),
                st.current_height,
            );
        }
        // [#8652] 이 호출이 호스트 글줄을 이 쪽에 먼저 낸 경우의 복원점.
        let mut host_pre_emit_restore: Option<f64> = None;
        if host_owns_text_lines
            && fragment_host_placement.is_some()
            && !st.pre_emitted_host_paras.contains(&para_idx)
        {
            // 첫 조각과 이월 모두 같은 계산 줄을 소비한다. 저장 줄로 재측정하지 않는다.
            let already_emitted = st.current_items.iter().any(|item| {
                matches!(item,
                PageItem::FullParagraph { para_index }
                | PageItem::PartialParagraph { para_index, start_line: 0, .. }
                if *para_index == para_idx)
            });
            if !already_emitted {
                host_pre_emit_restore = Some(st.current_height);
                st.append_item(PageItem::PartialParagraph {
                    para_index: para_idx,
                    start_line: 0,
                    end_line: fmt.line_heights.len(),
                });
                let host_h = fmt.line_advances_sum(0..fmt.line_heights.len());
                st.align_flow_to(st.current_height.max(placement_para_start_height + host_h));
                let host_trailing_spacing =
                    fmt.line_spacings.last().copied().unwrap_or(0.0).max(0.0);
                st.record_pre_emitted_host_height(para_idx, host_h, host_h - host_trailing_spacing);
            }
            // host 줄을 같은 문단의 앞 형제(글자처럼 취급 표 등)가 이미 냈어도 표 위 틈은 같다.
            if let Some(table_top) = fragment_host_placement.as_ref().map(|p| p.table_top) {
                self.fill_float_band_gap_successors(
                    st,
                    para_idx,
                    para,
                    table,
                    table_top,
                    paragraphs_all,
                    composed_all,
                    styles,
                );
            }
            st.mark_pre_emitted_host(para_idx);
        }
        // Task #398: rowspan>1 셀이 행 0의 시작점이면 블록 전체 높이로 판정.
        // [Task #1046 Stage 2] 첫(비연속) fragment 의 렌더러 y_start 점프 — host_spacing.before
        // 와 문단 기준 양수 vertical_offset — 를 잔여공간에서 차감한다.
        // 종전엔 미차감해 잔여를 과대평가 → 첫 행이 실제 안 들어가는데도 가드를 통과시켜
        // 일반 행 강제 배치 경로가 통째로 밀어넣어 본문 초과(예: pi=242 vert_off 38px,
        // 잔여 65.4px 로 보였으나 실가용 23.4px < 행0 34.9px). 루프 내 page_avail
        // (host_before_overhead/vert_offset_overhead) 와 동일 overhead 를 가드에도 적용.
        // 캡션 처리
        let caption_is_top = para
            .controls
            .get(ctrl_idx)
            .and_then(|c| {
                if let Control::Table(t) = c {
                    t.caption
                        .as_ref()
                        .map(|cap| matches!(cap.direction, CaptionDirection::Top))
                } else {
                    None
                }
            })
            .unwrap_or(false);

        let host_line_spacing_for_caption =
            crate::renderer::float_placement::block_table_caption_host_spacing_px(
                para, table, self.dpi,
            );
        let caption_base_overhead = {
            let ch = ft.caption_height;
            if ch > 0.0 {
                let cs_val = para
                    .controls
                    .get(ctrl_idx)
                    .and_then(|c| {
                        if let Control::Table(t) = c {
                            t.caption
                                .as_ref()
                                .map(|cap| hwpunit_to_px(cap.spacing as i32, self.dpi))
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0.0);
                ch + cs_val
            } else {
                0.0
            }
        };
        let caption_overhead = if caption_base_overhead > 0.0 && !caption_is_top {
            caption_base_overhead + host_line_spacing_for_caption
        } else {
            caption_base_overhead
        };

        let (
            first_frag_overhead,
            first_fragment_bottom_reserve,
            pushed_stack_frag_overhead,
            declared_covers_rows,
        ) = {
            let (host_before, fragment_outer_bottom) = partial_rowbreak_fragment_spacing_px(
                table,
                ft.host_spacing.before,
                false,
                ft.strict_following_plain_text_fit || computed_host_tail.is_some(),
                computed_host_tail.is_some() || crate::renderer::float_placement::empty_host_cellbreak_fragment_repeats_outer_margin(
                    self.profile.get().hwp5_stored_pagination_layout() || self.profile.get().hwpx_stored_layout(),
                    para,
                    table,
                ),
                self.dpi,
            );
            let vert_off = {
                use crate::model::shape::VertRelTo as VR;
                let is_para_relative_table =
                    !table.common.treat_as_char && matches!(table.common.vert_rel_to, VR::Para);
                let v = table.common.vertical_offset as i32;
                if is_para_relative_table && v > 0 {
                    hwpunit_to_px(v, self.dpi)
                        + crate::renderer::float_placement::para_square_first_fragment_outer_top_px(
                            para, table, self.dpi,
                        )
                } else {
                    // [#8810] 분할 예산(`budget.rs`)과 같은 쪽 기준 첫 조각 원점.
                    crate::renderer::float_placement::page_relative_first_fragment_offset_px(
                        table, self.dpi,
                    )
                    .filter(|_| st.current_items.is_empty() && st.current_height < 0.5)
                    .unwrap_or_else(|| {
                        crate::renderer::float_placement::page_anchored_square_first_fragment_advance_px(
                            table, st.current_height, self.dpi,
                        )
                    })
                }
            };
            // [#8149] 첫 조각 행 예산과 같은 빈 host 바닥 예약으로 첫 행 수용을 판정한다.
            // 선언 개체 높이가 첫 조각만 덮으면(#7147) 한/글이 이 표를 거기서 나눴다는 저장
            // 증거이므로 이월 판정에는 쓰지 않는다 — 한글문서파일형식 51쪽 표 334 는 선언
            // 19.5px = 제목 행이고 한/글도 제목 행만 51쪽에 둔다. 선언이 모든 행을 덮는
            // 표 199(선언 117.9px = 7행)는 한/글이 통째로 33쪽에 둔다.
            let declared_covers_rows = mt.row_heights.iter().sum::<f64>()
                + cs * row_count.saturating_sub(1) as f64
                <= hwpunit_to_px(table.common.height.min(i32::MAX as u32) as i32, self.dpi) + 1.0;
            let has_source_text_first_frame = st.profile.hwp5_stored_pagination_layout()
                && layout_engine
                    .native_text_frame_first_fragment_saved_top(
                        para,
                        para_idx.checked_sub(1).and_then(|i| paragraphs_all.get(i)),
                        table,
                        &st.inline_flow_column(),
                        styles,
                    )
                    .is_some();
            let empty_host_reserve = if !declared_covers_rows {
                0.0
            } else {
                crate::renderer::typeset::empty_host_float_first_fragment_reserve_px(
                    para,
                    table,
                    fragment_outer_bottom,
                    has_source_text_first_frame,
                    caption_overhead,
                    caption_is_top,
                    self.dpi,
                )
            };
            (
                host_before + vert_off + fragment_outer_bottom + empty_host_reserve,
                fragment_outer_bottom + empty_host_reserve,
                host_before + fragment_outer_bottom,
                declared_covers_rows,
            )
        };
        let first_frag_origin = super::super::first_fragment_flow_origin(
            para,
            table,
            budget_para_start_height,
            st.current_height,
            st.current_items
                .iter()
                .any(|item| item.para_index() == para_idx),
        );
        // [#9060] 위 캡션은 표 첫 조각과 같은 상자로 그 위에 놓인다. 저장 원점 상자(`p`)
        // 경로처럼 원점 없는 첫 조각 수용 판정도 그 캡션 블록을 뺀 공간에서 첫 유닛을 잰다.
        // 빼지 않으면 캡션까지 들어가지 않는 쪽 바닥에 첫 행을 둔다고 판정해, 실제 분할
        // 예산(캡션 포함)으로는 담을 수 없는 조각을 그 쪽에 낸다(ODA 보고서 150쪽 문단 80:
        // 남은 23.0px 에 캡션 24.7px 가 들어가지 않아 한/글은 표를 151쪽에서 연다).
        let first_fragment_top_caption = table
            .caption
            .as_ref()
            .filter(|cap| matches!(cap.direction, CaptionDirection::Top) && ft.caption_height > 0.0)
            .map_or(0.0, |cap| {
                ft.caption_height + hwpunit_to_px(cap.spacing as i32, self.dpi)
            });
        let remaining_with = |released: f64| {
            fragment_host_placement.map_or_else(
                || {
                    (table_available + released
                        - first_frag_origin
                        - first_frag_overhead
                        - first_fragment_top_caption)
                        .max(0.0)
                },
                |p| {
                    (table_available + released
                        - p.table_top
                        // 첫 조각은 실제 분할 예산이 소유하는 아래 여백만 예약한다.
                        // 통째 표의 종료 여백을 별도로 빼면 수용 가능한 첫 줄도 이월한다.
                        // [#7620] 저장 원점에서 세운 상자(`p`)로 판정해도 행 스캐너의 첫 조각
                        // 예산과 같은 빈 host 바닥 예약(#8149)을 뺀다. 빼지 않으면 이 판정은 첫
                        // 행이 들어간다고 보고, 스캐너는 바깥 아래 여백을 뺀 0행 예산에서 첫 행을
                        // 억지로 실어 표를 나눈다. 한/글은 아래 여백까지 들어가는 행이 없으면
                        // 표를 나누지 않고 다음 쪽에서 통째로 시작한다(한컴독스 Print
                        // `pdf/issue7620/b-rowbreak-bottom-margin-overflow-hancomdocs.pdf`).
                        - first_fragment_bottom_reserve
                        - table
                            .caption
                            .as_ref()
                            .filter(|cap| {
                                matches!(cap.direction, CaptionDirection::Top)
                                    && ft.caption_height > 0.0
                            })
                            .map_or(0.0, |cap| {
                                ft.caption_height + hwpunit_to_px(cap.spacing as i32, self.dpi)
                            }))
                    .max(0.0)
                },
            )
        };
        let remaining_on_page = remaining_with(0.0);
        let (first_block_start, first_block_end, first_block_h) = if row_count > 0 {
            mt.row_block_for(0)
        } else {
            (0, 0, 0.0)
        };
        let first_block_size = first_block_end.saturating_sub(first_block_start);
        let first_block_is_single_row = first_block_size == 1;
        let first_block_has_protectable_rowspan = mt
            .rowspan_block_uses_whole_unit(first_block_start, first_block_end)
            && (first_block_start..first_block_end)
                .any(|r| rowspan_touched.get(r).copied().unwrap_or(false));
        let first_rowbreak_block_has_hard_break =
            if mt.allows_row_break_split() && first_block_has_protectable_rowspan {
                layout_engine.row_block_has_internal_hard_break(
                    table,
                    first_block_start,
                    first_block_end,
                    styles,
                )
            } else {
                false
            };
        // [Task #1145] RowBreak 표도 작은 rowspan 제목/라벨 블록은 내부 hard-break가
        // 없으면 중간 행에서 자르지 않는다. 일반 RowBreak 행 경계 분할은 유지한다.
        // RowBreak(«나눔») 표는 쪽 끝에서 rowspan 칸도 자른다 — 0행이 잔여에 들고 0행에서
        // 시작하는 rowspan 칸의 내용이 0행 안에 다 들 때. 1480000-201900698 표 9·17 은
        // 잔여 56.6px 에 0행 47.0px 가 들어 0행 뒤에서 자른다(표의 저장 높이 3526 HU 도
        // 0행과 같다). #1145 표본처럼 그 조건이 안 서면 기존대로 묶음을 통째로 넘긴다.
        // 0행이 제목 행이면 그 조각에는 본문이 없다 — 한/글은 제목 행만 쪽 끝에 두지 않고
        // 표를 넘긴다(1613000-202200037 pi=1143 `용어(A→Z)`, task1753 pi=51).
        let first_row_is_header = !table.leading_header_rows().is_empty();
        let first_row_holds_rowspan_opening = first_block_has_protectable_rowspan
            && !first_row_is_header
            && mt.rowbreak_block_first_row_holds_opening(
                0,
                mt.row_heights
                    .first()
                    .copied()
                    .unwrap_or(0.0)
                    .max(cut_row_h.first().copied().unwrap_or(0.0)),
                remaining_on_page,
            );
        // 묶음 전체가 남은 공간에 들면 #1145 대로 통째로 둔다 — 자르는 것은 묶음이 넘칠 때뿐이다.
        let opening_rowspan_block_cuts_after_first_row =
            first_row_holds_rowspan_opening && remaining_on_page < first_block_h;
        let first_block_protected = first_block_has_protectable_rowspan
            && (!mt.allows_row_break_split()
                || (!first_rowbreak_block_has_hard_break
                    && !opening_rowspan_block_cuts_after_first_row));
        // CellBreak는 병합 셀 그룹 전체를 단위로 판정한다. 실제 page-larger는
        // 아래 fresh-page fit과 scan의 블록 컷으로 구분한다.
        // [#2097] 이월 게이트는 스캔과 같은 측정 공간을 본다: 스캔은 cut_row_h
        // (콘텐츠)로 배치를 판정하는데 게이트가 선언(mt.row_heights)만 보면,
        // 내용이 선언을 크게 웃도는 첫 행(82802 pi67: 선언 40.3px vs 컷
        // 465.3px, 셀 내 중첩 확장)에서 게이트가 침묵해 unsplittable 행이
        // 잔여 84.9px 에 강제 통째 배치 — 쪽 밖 428px 오버플로. max() 로
        // 콘텐츠 초과분을 게이트에 반영한다 (#874 선언>내용 형상은 불변).
        // [#7288] «쪽 경계에서» 가 원자 단위를 정한다. 값 0 «나누지 않음» 은 표
        // **전체**가 단위이므로, 첫 행만 보고 남은 공간에 붙잡으면 안 된다. 행 높이와
        // 같은 측정 공간(선언과 컷의 max)을 써서 이월 게이트가 스캔과 어긋나지 않게 한다.
        let all_rows_h = {
            let mut sum = 0.0;
            for r in 0..row_count {
                if r > 0 {
                    sum += cs;
                }
                sum += mt
                    .row_heights
                    .get(r)
                    .copied()
                    .unwrap_or(0.0)
                    .max(cut_row_h.get(r).copied().unwrap_or(0.0));
            }
            sum
        };
        // 저장본이 이 표 **안**에 쪽 프레임 리셋을 기록했다면, 그 문서는 실제로 이
        // 표를 나눠 저장한 것이다. 기록된 분할은 «쪽 경계에서» 의 재조판 규칙보다
        // 구체적인 증거이므로 원자 단위 규칙을 적용하지 않는다 (#6132 저장 vpos 계약).
        let stored_declares_table_split = rowbreak_table_has_internal_saved_vpos_reset(table);
        // [#7288] «나누지 않음» 의 원자 규칙은 **흐름이 표 밴드를 소비하는 배치**에만 건다.
        // 양수 세로 오프셋의 가시-host 자리차지 float 은 흐름을 전진시키지 않고 배제 영역에
        // 맡기는 별도 갈래이고(signed_vertical_offset > 0), 뒤 본문의 y 는 저장 사다리에서
        // 온다. 두 좌표계가 화해되지 않은 상태(#7198 축)에서 표만 옮기면 글 위에 표가
        // 그려진다(1490000 149쪽 실측: 겹침 134→156). 그 축을 먼저 풀기 전까지 미적용으로
        // 둔다 — 오프셋 0 float 과 treat_as_char 표는 흐름이 밴드를 소비하므로 해당 없다.
        // 값 1 «셀 단위로 나눔» 은 행 경계에서만 끊으므로 같은 이월 게이트를 받는다.
        // 다만 아래 «표 통째» 분할 단위는 값 0 에만 해당한다 — 값 1 은 행 단위다.
        let atomic_rule_applies = (none_table_is_atomic_here(table)
            || cell_unit_row_is_atomic_here(table))
            && !stored_declares_table_split
            && !super::unrestricted_float::independent_child_can_split(
                input,
                st.base_available_height(),
            );
        let split_unit_h = if atomic_rule_applies && none_table_is_atomic_here(table) {
            all_rows_h
        } else if first_block_protected {
            first_block_h
        } else {
            let first_row = mt
                .row_heights
                .first()
                .copied()
                .unwrap_or(0.0)
                .max(cut_row_h.first().copied().unwrap_or(0.0));
            self.stored_truncated_head_row_px(st, table)
                .unwrap_or(first_row)
        };
        // #10179: a repeated multi-row heading is an indivisible opening
        // band when it fits a fresh column. A partial heading on the preceding
        // page would be painted again by the continuation without any body row.
        let split_unit_h = if st.profile.hwp5_stored_pagination_layout()
            && !st.profile.session_edited()
            && table.repeat_header
            && !stored_declares_table_split
            && !table.common.treat_as_char
            && !para_has_visible_text(para)
            && is_para_topbottom_float(&table.common)
        {
            let header = row_geometry_table.leading_header_rows();
            if header.len() > 1 && header.len() < row_count {
                let heading_height = header
                    .iter()
                    .map(|&r| mt.row_heights[r].max(cut_row_h[r]))
                    .sum::<f64>()
                    + cs * (header.len() - 1) as f64;
                if heading_height <= (base_available - first_frag_overhead).max(0.0) {
                    split_unit_h.max(heading_height)
                } else {
                    split_unit_h
                }
            } else {
                split_unit_h
            }
        } else {
            split_unit_h
        };
        // CellBreak keeps the opening single-cell row together even when it
        // exceeds a fresh page. Subsequent ordinary rows may be carried at row
        // boundaries if they fit a fresh page. A recorded internal split still
        // owns its source cuts, and paint owns clipping at the paper boundary.
        let fresh_row_budget = (base_available - first_frag_overhead).max(0.0);
        let keep_oversized_cell = atomic_rule_applies
            && cell_unit_row_is_atomic_here(table)
            && table.col_count == 1
            && table.cells.len() == row_count
            && table
                .cells
                .iter()
                .all(|cell| cell.row_span == 1 && cell.col_span == 1)
            && cut_row_h
                .first()
                .is_some_and(|&height| height > fresh_row_budget)
            && cut_row_h
                .iter()
                .skip(1)
                .all(|&height| height <= fresh_row_budget);
        let can_intra_split = can_intra_split && !keep_oversized_cell;
        // [#8081] 이월 판정에서 표 자신의 각주 예약을 되돌릴지. 한/글은 각주를 앵커 줄과
        // 함께 옮긴다 — 첫 단위(위 `split_unit_h`) 안에 각주 앵커가 하나도 없으면 그 각주는
        // 이 쪽에 오지 않으므로, 표 전체 각주를 미리 뺀 잔여로 첫 단위를 이월하지 않는다.
        // 조각 스캔의 첫 조각 재맞춤(#2097 `FN_REFIT`)과 같은 앵커 위치·같은 예약 몫을
        // 쓴다. 1382000 96쪽: 49×2 표의 각주 3)~5) 앵커는 98쪽 행에 있는데 280px 예약이
        // 잔여를 0 으로 만들어 표 전체가 97쪽으로 갔다(한/글은 96쪽 바닥에 캡션·머리 행·4행).
        // [#7732] 표 각주를 이 쪽에서 빼면 남는 각주는 이미 정해진 쪽 각주뿐이라 경계가 확정이다.
        // 그 경계를 지키는 40px 여유도 함께 되돌린다(한/글은 각주 구분선 바로 위까지 행을 놓는다).
        // [#7732] 이 쪽에 표가 다 들어가지 않으면 표 각주는 첫 조각 쪽에 오지 않는다 — 한/글은
        // 행을 칸 각주 때문에 줄이지 않고, 칸 각주는 조각 뒤 남는 공간이나 표가 끝나는 쪽에
        // 놓는다(합성 `samples/issue1937/gen_cell_notes_multipage.py`, 한/글 2020·2024).
        let table_fn_reserved = (total_footnote - st.current_footnote_height).max(0.0);
        let table_continues_past_page = all_rows_h > remaining_with(table_fn_reserved) + 0.5;
        let first_unit_note_release = if table_fn_reserved > 0.5
            && !ft.table_footnotes.is_empty()
            && (table_continues_past_page
                || table::footnotes::first_table_footnote_anchor_offset(
                    &layout_engine,
                    row_geometry_table,
                    styles,
                    &cut_row_h,
                    cs,
                )
                .is_some_and(|anchor| anchor >= split_unit_h))
        {
            table_fn_reserved
        } else {
            0.0
        };
        let remaining_on_page_for_first_unit = remaining_with(first_unit_note_release);
        // 행 스캐너와 같은 물리 하단에서 위·아래 셀 간격을 먼저 예약한다.
        // 표 바깥 여백은 content_bottom에 이미 반영돼 있다.
        let split_host_opening = computed_host_tail.as_ref().is_some_and(|tail| {
            tail.shares_anchor_column(fragment_host_placement)
                && first_block_is_single_row
                && !first_row_is_header
                && row_count > 1
                && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
                && table.common.flow_with_text
                && table.caption.is_none()
                && ft.table_footnotes.is_empty()
                && std::ptr::eq(table, row_geometry_table)
                && !self.render_normalization.table_text_reflowed(table)
        });
        let remaining_on_page_for_first_unit = if let Some(placement) =
            fragment_host_placement.filter(|_| split_host_opening)
        {
            let body_filling = crate::renderer::float_placement::stored_body_filling_rowbreak_frame(
                para,
                table,
                st.layout.body_area.height,
                self.dpi,
                st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout(),
                st.profile.session_edited(),
            );
            let bounds = crate::renderer::float_placement::rowbreak_fragment_bounds(
                table,
                table_available.min(st.inline_flow_column().height),
                self.dpi,
                body_filling,
                layout_engine.table_uses_stored_fragment_coordinates(table),
            );
            let overhead =
                placement.table_top + hwpunit_to_px(table.outer_cell_spacing_hu(), self.dpi);
            remaining_on_page_for_first_unit.min((bounds.content_bottom - overhead).max(0.0))
        } else {
            remaining_on_page_for_first_unit
        };
        // 첫 행만 이 단에서 닫을 때는 다음 줄로의 전진을 소비하지 않는다.
        let split_unit_h = if let Some(tail) = computed_host_tail
            .as_mut()
            .filter(|_| split_host_opening && remaining_on_page_for_first_unit < split_unit_h)
        {
            tail.opening_row_height = layout_engine
                .stored_plain_row_closing_height(table, 0, styles)
                .filter(|&height| height > 0.0 && height <= remaining_on_page_for_first_unit);
            tail.opening_row_height.unwrap_or(split_unit_h)
        } else {
            split_unit_h
        };
        // native HWP5의 이 좁은 그림+caption 형상은 일반 RowBreak table의
        // conservative clean-defer budget보다, 실제 기존 FootnoteArea 경계가
        // 우선한다. `table_total`은 첫 fragment의 host/row/caption fit overhead를
        // 이미 포함하므로, 이 경계 안에 들어오는지 한 번 계산해 뒤의 두 defer
        // gate에서 같은 계약으로 사용한다.
        // [#3674 진단] 분할 경로 도달 브래킷 — 동작 불변.
        if std::env::var("RHWP_DIAG_SPLITSCAN").is_ok() {
            eprintln!(
                "DIAG_PRESPLIT pi={} sec={} remaining={:.1} unit_h={:.1} blk=({},{},{:.1}) items={}",
                para_idx, st.section_index,
                remaining_on_page_for_first_unit,
                split_unit_h,
                first_block_start,
                first_block_end,
                first_block_h,
                st.current_items.len(),
            );
        }
        let native_picture_caption_fits_actual_footnote_boundary =
            st.profile.hwp5_stored_pagination_layout()
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && ft.table_footnotes.is_empty()
                && st.current_footnote_height > 0.0
                && is_two_row_picture_caption_rowbreak_table(table)
                && st.current_height + table_total
                    <= st.base_available_height()
                        - st.current_footnote_height
                        - st.current_zone_y_offset
                        - st.current_bottom_fixed_exclusion
                        + 0.5;
        let stored_page_top_tac_table = st.profile.hwpx_stored_layout()
            && hwpx_stored_tac_table_starts_at_page_top(
                para,
                table,
                st.current_items.is_empty(),
                st.current_height,
                st.base_available_height(),
                self.dpi,
            );
        // 같은 빈 문단의 앞 자리차지 표 뒤에 남은 공간이 글줄 한 줄(줄 높이, 줄간격 제외)보다
        // 작으면 한/글은 그 글줄을 다음 쪽으로 넘기고, 거기서 이 표 아래로 다시 민다.
        // 웹한글기안기 합성 스윕(표 문단이 구역 첫 문단일 때 앞 표 뒤 잔여 2.1·8.7px → 표 끝 뒤
        // 빈 쪽, 14.5·17.8px → 없음, 줄 높이 13.3px)과 같은 형상. 이월 여부는 아래 두 이월 경로가 정하므로 여기서는
        // 이월 직전 잔여만 잰다.
        let flow_position_before_defer = (st.pages.len(), st.current_column);
        let host_line_lacks_room_after_same_para_float = !para_has_visible_text(para)
            && is_para_topbottom_float(&table.common)
            && fmt
                .line_heights
                .first()
                .is_some_and(|&line_h| (table_available - st.current_height) + 0.5 < line_h)
            && st.current_items.iter().any(|it| match it {
                PageItem::Table {
                    para_index,
                    control_index,
                }
                | PageItem::PartialTable {
                    para_index,
                    control_index,
                    ..
                } if *para_index == para_idx && *control_index < ctrl_idx => matches!(
                    para.controls.get(*control_index),
                    Some(Control::Table(t)) if is_para_topbottom_float(&t.common)
                ),
                _ => false,
            });
        // 쪽 끝에서 줄여 닫는 행은 바깥 아래 여백과 닫는 선의 안쪽 몫까지 비운다. 행 스캐너가 둘째 행부터
        // 쓰는 그 하단으로 첫 행도 판정한다. 앞 값은 높이를 줄이지 않고 닫는 행의 하단, 뒤 값은 줄여 닫는
        // 행의 하단까지 남은 높이다.
        let (opening_frame_rest, opening_row_rest) = if mt.allows_row_break_split()
            && is_para_topbottom_float(&table.common)
        {
            let body_bottom = table_available.min(st.inline_flow_column().height);
            let body_filling = crate::renderer::float_placement::stored_body_filling_rowbreak_frame(
                para,
                table,
                st.layout.body_area.height,
                self.dpi,
                st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout(),
                st.profile.session_edited(),
            );
            let closing_bottom = crate::renderer::float_placement::rowbreak_fragment_bounds(
                table,
                body_bottom,
                self.dpi,
                body_filling,
                layout_engine.table_uses_stored_fragment_coordinates(table),
            )
            .blank_bottom;
            let outer_bottom =
                body_bottom - hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi);
            // 표가 저장한 자리에 그대로 놓이고 선언 높이가 첫 조각만 덮으면, 그 높이가 쪽 끝을 이미 정한 값이다.
            let stored_first_piece_here = !declared_covers_rows
                && para
                    .line_segs
                    .iter()
                    .find(|line| !is_synthetic_line_seg(line))
                    .is_some_and(|line| {
                        let stored = hwpunit_to_px(
                            line.vertical_pos
                                .saturating_sub(st.vpos_page_base.unwrap_or(0)),
                            self.dpi,
                        );
                        // 흐름은 문단 위 간격을 이미 내려놓았을 수도, 아직일 수도 있다.
                        let flow = fragment_host_placement
                            .and_then(|placement| placement.stored_host_origin)
                            .unwrap_or(st.current_height);
                        [flow, flow + fmt.spacing_before]
                            .iter()
                            .any(|host_line| (stored - host_line).abs() <= 1.0)
                    });
            // 아래 캡션은 표가 끝나는 쪽에 놓이지만, 한/글은 앞 조각의 쪽 끝에서도 그 자리를 비운다.
            let bottom_caption = table
                .caption
                .as_ref()
                .filter(|cap| {
                    matches!(cap.direction, CaptionDirection::Bottom)
                        && ft.caption_height > 0.0
                        && !stored_first_piece_here
                })
                .map_or(0.0, |cap| {
                    ft.caption_height + hwpunit_to_px(i32::from(cap.spacing), self.dpi)
                });
            let rest_to = |bottom: f64| {
                let bottom = bottom - bottom_caption;
                // 남은 높이에서 이미 뺀 아래 여백은 닫는 선에도 들어 있으므로 되돌려 놓고 견준다.
                let rest = remaining_on_page_for_first_unit + first_fragment_bottom_reserve
                    - (body_bottom - bottom).max(0.0);
                fragment_host_placement
                    .map_or(rest, |placement| rest.min(bottom - placement.table_top))
                    .max(0.0)
            };
            (rest_to(outer_bottom), rest_to(closing_bottom))
        } else {
            (
                remaining_on_page_for_first_unit,
                remaining_on_page_for_first_unit,
            )
        };
        if empty_opening_row_frame.is_none()
            // The same authenticated opening box that scan/paint consume fits
            // the real note boundary. An earlier safety-band probe must not
            // discard its page owner before that shared plan is consulted.
            && !source_row_first_frame_fits
            && (keep_oversized_cell
                || stored_page_top_tac_table
                || (remaining_on_page_for_first_unit.min(opening_frame_rest) < split_unit_h
                    && !st.current_items.is_empty()))
        {
            // [#7288] 원자 단위가 새 쪽에 통째로 들어가면 여기서 자르지 않고 이월한다.
            // 값 2 «나눔» 만 그 자리에서 행 내부를 자르고, 값 0 «나누지 않음»·값 1
            // «셀 단위로 나눔» 은 단위가 한 쪽에도 안 들어갈 때만 불가피하게 자른다.
            // 한/글 정본: 편람 PDF 158→159쪽은 큰 행을 통째로 넘기며 앞쪽 바닥에 빈
            // 공간을 남긴다(값 1), 315→316쪽은 문장 한가운데를 자른다(값 2).
            let atomic_host_band_h =
                layout_engine.reflow_cellbreak_row_host_band_height(row_geometry_table, 0, styles);
            let atomic_band_h = atomic_host_band_h.unwrap_or(split_unit_h);
            let unit_fits_fresh_page = atomic_band_h <= fresh_row_budget;
            let first_row_is_repeated_header = row_geometry_table.repeat_header
                && row_geometry_table
                    .cells
                    .iter()
                    .any(|cell| cell.row == 0 && cell.is_header);
            // 반복할 첫 제목 행을 쪼개면 다음 쪽의 시작 행도 0이 되어 제목 전체를
            // 반복할 수 없다. 새 단에 들어가는 행은 통째로 넘긴다. 저장된 내부 분할과
            // 새 단보다 높은 행은 기존 컷을 사용한다.
            let keep_opening_header =
                first_row_is_repeated_header && row_count > 1 && !stored_declares_table_split;
            let intra_row_cut_here =
                !(atomic_rule_applies || keep_opening_header) || !unit_fits_fresh_page;
            let first_row_splittable = (first_block_is_single_row || !first_block_protected)
                && can_intra_split
                && intra_row_cut_here
                && mt.is_row_splittable(0);
            // [Task #874 #6] 한컴 PDF (aift.hwp p19~20 표 pi=236 "기능 간 이벤트 연계
            // 구성도 이미지") 정합: 1×1 표 의 셀이 content 보다 훨씬 큰 cell.height
            // 를 가질 때 (line_count == 1 → is_row_splittable=false 라 의도 분할 불가)
            // 한컴은 page 경계에서 셀 빈 영역을 자르고 다음 페이지로 연속 렌더한다.
            // can_intra_split 이고 첫 행이 가용 공간보다 큰 force-split 케이스로 분기.
            // 빈 호스트 그림 표는 다음 문단의 저장 vpos가 되감기고 첫 그림도
            // 현재 쪽에 들어가지 않으면 새 물리 쪽에서 시작한다. 그림과 캡션을
            // 별도 행에 저장해도 캡션만 뒤 쪽에 넘길 근거가 되지 않는다.
            // 실제로 한 쪽보다 큰 그림과 나눌 수 있는 본문 행은 컷을 유지한다.
            let rewound_empty_figure_float_should_defer =
                (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                    && !table.common.treat_as_char
                    && is_para_topbottom_float(&table.common)
                    && matches!(
                        table.layout_page_break(),
                        crate::model::table::TablePageBreak::RowBreak
                    )
                    && !para_has_visible_text(para)
                    && ((table.row_count == 1
                        && table.col_count == 1
                        && table.cells.len() == 1
                        && table.cells.iter().any(|cell| {
                            cell.paragraphs.iter().any(|cell_para| {
                                cell_para
                                    .controls
                                    .iter()
                                    .any(|control| matches!(control, Control::Picture(_)))
                            })
                        }))
                        || (!first_row_splittable
                            && !native_picture_caption_fits_actual_footnote_boundary
                            && is_two_row_picture_caption_rowbreak_table(table)))
                    && para
                        .line_segs
                        .iter()
                        .find(|seg| !is_synthetic_line_seg(seg))
                        .zip(paragraphs_all.get(para_idx + 1).and_then(|next| {
                            next.line_segs
                                .iter()
                                .find(|seg| !is_synthetic_line_seg(seg))
                        }))
                        .is_some_and(|(current, next)| next.vertical_pos < current.vertical_pos)
                    && table_total <= (base_available - first_frag_overhead).max(0.0);
            let first_row_force_splittable = !first_block_protected
                && can_intra_split
                // [#7288] force-split 은 «나눔» 의 갈래다. 값 0·1 표를 한 줄 + padding
                // 예산으로 현재 쪽에 붙잡으면 정책이 정한 원자 단위가 깨진다.
                && intra_row_cut_here
                && remaining_on_page_for_first_unit > 0.0
                && !rewound_empty_figure_float_should_defer;
            let min_content = if first_row_splittable {
                mt.min_first_line_height_for_row(0, 0.0) + mt.max_padding_for_row(0)
            } else if first_row_force_splittable {
                // force-split 케이스: 콘텐츠 한 줄 + padding 정도면 분할 가능
                let pad = mt.max_padding_for_row(0);
                let line_h = mt.row_heights.first().copied().unwrap_or(0.0).min(20.0);
                pad + line_h
            } else {
                f64::MAX
            };
            // NO_LS 블록 호스트의 작은 글자 상자는 자식 첫 유닛의 수용 근거가
            // 아니다. 실제 컷이 요구하는 높이까지 들어가야 현재 쪽을 유지한다.
            let opening_cut_height = layout_engine
                .reflow_row_opening_cut_height(row_geometry_table, 0, styles)
                .unwrap_or(0.0);
            // 측정한 첫 줄 높이는 줄간격을 포함한다. 칸의 저장 줄이 첫 유닛 뒤에서 쪽을 다시
            // 시작하면(행 스캐너가 그 저장 재시작에서 멈춘다) 한/글이 그 유닛을 앞 쪽 끝에 뒀다는
            // 기록이다. 쪽 끝에 남는 줄은 줄간격을 요구하지 않으므로(#8464 쪽 끝 행 수용 규칙),
            // 이때는 스캐너가 같은 남은 공간에서 고른 첫 유닛의 내용 높이와 칸 안 여백으로 수용을
            // 판정한다. 저장 재시작이 없는 표는 기존 판정 그대로다(통째로 다음 쪽에서 시작).
            let opening_unit_fits_here =
                first_row_splittable && remaining_on_page_for_first_unit >= opening_cut_height && {
                    let (res, _) = layout_engine.advance_row_cut_for_physical_band(
                        row_geometry_table,
                        0,
                        &[],
                        remaining_on_page_for_first_unit,
                        styles,
                    );
                    res.hit_hard_break
                        && !res.fully_consumed
                        && res.consumed_height > 0.0
                        && res.end_cut.iter().any(|&units| units > 0)
                        && layout_engine.row_content_fits_page_rest(
                            res.consumed_height + mt.max_padding_for_row(0),
                            remaining_on_page_for_first_unit,
                        )
                };
            let min_content = min_content.max(opening_cut_height);
            // [Task #1046 Stage 3] 다행(多行) 표의 비분할 첫 행/블록이 잔여공간엔 안
            // 들어가지만 fresh 페이지엔 통째 들어가면 다음 페이지로 이월한다. 첫 행은
            // 행 내부 분할이 안 되고(=is_row_splittable=false) 표에 후속 행 경계가 있어
            // 깨끗한 이월이 가능하므로(요구사항 표 계열, 한컴 PDF상 통째 배치) force-split
            // 추정으로 현재 페이지에 붙잡지 않는다(pi=290 8.7px). genuine page-larger 와
            // 1×1 단일 셀(row_count==1, 행 경계 없어 셀 내부 컷 필요, #874)은 제외 —
            // fits_fresh_page/row_count 조건으로 기존 force-split(렌더러 경계 컷) 유지.
            let fits_fresh_page = unit_fits_fresh_page;
            // 셀 단위로 나누는 표의 첫 행은 선언 높이가 아니라 내용으로 수용한다. 내용과 안
            // 여백이 남은 공간에 들면 한/글은 행을 이 쪽에 두고 쪽 바닥에서 닫는다(행 스캐너의
            // 같은 규칙과 한 계약). 넘치는 선언 몫은 다음 조각이 행 자신의 칸 선언으로 다시
            // 재며 1282HU 이하이면 쪽 경계에서 버린다.
            // 머리 행은 본문 행 없이 쪽 끝에 홀로 남지 않는다 — 다음 조각이 같은 머리 행을 다시
            // 그리므로 그 조각은 머리만 두 번 나오는 빈 조각이다(한/글 2020: 1740000 중간보고서
            // 59쪽 31×6 표, 첫 행 머리 행이 남은 30.9px 에 내용이 들어도 표 전체가 60쪽에서 시작).
            // 저장 줄이 앞 문단보다 위로 되감기면 한/글은 이 호스트를 다음 쪽에서 시작했다 — 그
            // 기록이 쪽 경계다(경찰대학 발전방안 57→58쪽 <표 19> 4×3 표: 호스트 vpos 6198 <
            // 앞 문단 49523, 남은 25.3px 에 첫 행 내용이 들어도 표는 58쪽에서 시작).
            let host_starts_new_stored_page = (st.profile.hwp5_stored_pagination_layout()
                || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && para
                    .line_segs
                    .iter()
                    .find(|seg| !is_synthetic_line_seg(seg))
                    .zip(
                        para_idx
                            .checked_sub(1)
                            .and_then(|previous| paragraphs_all.get(previous))
                            .and_then(|previous| {
                                previous
                                    .line_segs
                                    .iter()
                                    .rev()
                                    .find(|seg| !is_synthetic_line_seg(seg))
                            }),
                    )
                    .is_some_and(|(current, previous)| {
                        current.vertical_pos < previous.vertical_pos
                    });
            // 줄 단위로 나눌 수 없는 첫 행은 이 쪽에 통째로 남거나 통째로 넘어간다. 다음 문단의
            // 저장 줄이 쪽을 다시 시작하면서 정확히 이 표의 점유 높이(바깥 위·아래 여백 + 선언
            // 높이)에서 시작하면, 한/글은 표 전체를 그 문단 위 — 다음 쪽 맨 위 — 에 뒀다
            // (30023 11→12쪽 1×2 제목 표: 호스트 vpos 61294, 다음 문단 vpos 4146 =
            // 283 + 3580 + 283). 칸 안에서 나뉘는 행은 대상이 아니다 — 선언 높이가 조각 높이와
            // 우연히 같을 수 있고, 그 행은 저장 재시작을 행 스캐너가 따로 읽는다.
            let successor_restarts_below_whole_table = !first_row_splittable
                && row_count == 1
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && std::ptr::eq(row_geometry_table, table)
                && !para.stored_text_partition_is_dirty()
                && para
                    .line_segs
                    .iter()
                    .rev()
                    .find(|seg| !is_synthetic_line_seg(seg))
                    .zip(
                        paragraphs_all
                            .get(para_idx + 1)
                            .filter(|next| !next.stored_text_partition_is_dirty())
                            .and_then(|next| {
                                next.line_segs
                                    .iter()
                                    .find(|seg| !is_synthetic_line_seg(seg))
                            }),
                    )
                    .is_some_and(|(host, next)| {
                        let occupied = i64::from(table.outer_margin_top)
                            + i64::from(table.common.height)
                            + i64::from(table.outer_margin_bottom);
                        next.vertical_pos < host.vertical_pos
                            && i64::from(next.vertical_pos) == occupied
                    });
            let first_row_has_visible_content = layout_engine.row_cut_range_has_visible_content(
                row_geometry_table,
                0,
                &[],
                &[],
                styles,
            );
            // 행 스캐너가 이 쪽 남은 공간에서 첫 행에 만드는 실제 컷이 공간 안에 드는가.
            // 첫 유닛 강제 전진은 컷을 만들어도 공간 수용의 증거가 아니므로 높이로 다시 잰다.
            let first_row_cut_fits_here = {
                let (res, _) = layout_engine.advance_row_cut_for_physical_band(
                    row_geometry_table,
                    0,
                    &[],
                    opening_row_rest,
                    styles,
                );
                !res.end_cut.is_empty()
                    && layout_engine.row_content_fits_page_rest(
                        res.consumed_height + mt.max_padding_for_row(0),
                        opening_row_rest,
                    )
            };
            // 칸 안에서 나뉘는 한 행 표도 실제 첫 컷이 이 쪽에 들지 않고, 다음 문단의 저장 줄이
            // 새 쪽에서 이 표의 전체 행 높이와 바깥 여백 바로 아래에서 시작하면 표 전체가 다음
            // 쪽 맨 위에 있다(문서 이슈 #355 5→6쪽: 저장 11203HU = 141×2 + 중첩 표 행 10921).
            let split_row_restarts_whole_on_next_page = first_row_splittable
                && row_count == 1
                && fits_fresh_page
                && !first_row_cut_fits_here
                && !st.current_items.is_empty()
                && st.profile.hwp5_stored_pagination_layout()
                && !st.profile.session_edited()
                && is_para_topbottom_float(&table.common)
                && std::ptr::eq(row_geometry_table, table)
                && !para.stored_text_partition_is_dirty()
                && para
                    .line_segs
                    .first()
                    .zip(
                        paragraphs_all
                            .get(para_idx + 1)
                            .filter(|next| !next.stored_text_partition_is_dirty())
                            .and_then(|next| next.line_segs.first()),
                    )
                    .is_some_and(|(host, next)| {
                        let margins = i32::from(table.outer_margin_top)
                            + i32::from(table.outer_margin_bottom);
                        let row = crate::renderer::px_to_hwpunit(
                            mt.row_heights.first().copied().unwrap_or(0.0),
                            self.dpi,
                        );
                        !is_synthetic_line_seg(host)
                            && !is_synthetic_line_seg(next)
                            && next.vertical_pos < host.vertical_pos
                            && (next.vertical_pos - margins - row).abs() <= 2
                    });
            let first_row_content_fits_here = mt.allows_row_break_split()
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && (first_block_is_single_row || opening_rowspan_block_cuts_after_first_row)
                && !first_row_is_repeated_header
                && !host_starts_new_stored_page
                && !st.current_items.is_empty()
                // 보이는 내용이 없는 행(빈 셀 + 배경 채우기)은 선언 상자 자체가 점유다.
                // 내용 한 줄이 들어간다는 이유로 이 쪽에 남기지 않는다(issue-docs #1109 8쪽).
                && first_row_has_visible_content
                && {
                    let (res, _) = layout_engine.advance_row_cut_for_physical_band(
                        row_geometry_table,
                        0,
                        &[],
                        opening_row_rest,
                        styles,
                    );
                    res.fully_consumed
                        && !res.end_cut.is_empty()
                        && layout_engine.row_content_fits_page_rest(
                            res.consumed_height + mt.max_padding_for_row(0),
                            opening_row_rest,
                        )
                };
            // 1행 표는 행 경계가 없어 기본은 셀 안 컷으로 이 쪽을 채운다(#874). 그러나 행 스캐너의
            // 실제 컷도 남은 공간에 들지 않고(그림 셀 등) 새 쪽에는 행 전체가 들어가면, 이 쪽에
            // 남길 내용이 없다. 한/글은 표를 다음 쪽으로 넘긴다(issue-docs #681 15쪽: 잔여 75.6px,
            // 실제 컷 203.3px, 행 207.0px).
            let single_row_cut_cannot_start_here = !first_row_splittable
                && row_count == 1
                && fits_fresh_page
                && !st.current_items.is_empty()
                && !host_starts_new_stored_page
                && !first_row_cut_fits_here;
            let multirow_clean_defer = !first_row_splittable
                && row_count > 1
                && first_block_end < row_count
                && fits_fresh_page
                && !first_row_content_fits_here;
            // A native HWP5 host whose stored anchor overlaps the current flow,
            // whose declared bottom crosses this body frame, and whose following
            // paragraph rewinds owns a physical first fragment here.  The generic
            // clean-defer rule must not move that source-owned prefix wholesale to
            // the next page merely because its first row is atomic.  The force-split
            // floor above proves that at least the visible first-row content fits;
            // the row scanner then admits only that first row and resumes at the
            // recorded next-page frame.
            // force-split 바닥값(`min_content`)은 한 줄 + 안 여백의 추정이라 첫 행의 실제
            // 내용이 남은 공간에 든다는 증거가 아니다. 보이는 내용이 있는 실제 컷이 그 공간에
            // 들 때만 소유한다. 빈 셀 + 배경 그림 행(issue-docs #1109 8쪽: 잔여 63.7px 에
            // 선언 488.8px 행)은 행 스캐너가 나누지 못하고 통째로 넘쳐 놓는다.
            let source_owned_atomic_first_fragment = source_anchor_splits_here
                && next_rewinds_after_table
                && first_row_force_splittable
                && remaining_on_page_for_first_unit >= min_content
                && first_row_has_visible_content
                && first_row_cut_fits_here;
            // native HWP5 2행 그림+caption 표는 첫 그림 행만으로 계산한 일반
            // clean-defer budget이 기존 각주의 40px safety buffer 때문에 소폭 부족해도,
            // 표 전체가 실제 FootnoteArea 앞에 끝날 수 있다. 이 경우까지 다음 page로
            // 미루면 그림 49처럼 빈 page와 이후 page drift가 생긴다. 표 안 각주·span·
            // 일반 다행 표에는 적용하지 않고, safety buffer를 빼기 전 physical boundary를
            // 실제 table total로 다시 확인한다.
            let native_picture_caption_fits_actual_footnote =
                multirow_clean_defer && native_picture_caption_fits_actual_footnote_boundary;
            let multirow_clean_defer = multirow_clean_defer
                && !native_picture_caption_fits_actual_footnote
                && !source_owned_atomic_first_fragment;
            // [#2097 진단] 첫 행 이월 결정 입력 — 동작 불변.
            if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                eprintln!(
                    "DIAG_SCAN FIRSTROW_DEFER? pi={} remaining={:.1} unit_h={:.1} min_content={:.1} splittable={} force={} clean_defer={}",
                    para_idx,
                    remaining_on_page_for_first_unit,
                    split_unit_h,
                    min_content,
                    first_row_splittable,
                    first_row_force_splittable,
                    multirow_clean_defer
                );
            }
            if keep_oversized_cell
                || stored_page_top_tac_table
                || (!first_row_splittable && !first_row_force_splittable)
                || (opening_row_rest < min_content
                    && !opening_unit_fits_here
                    && !first_row_content_fits_here)
                || multirow_clean_defer
                || single_row_cut_cannot_start_here
                || split_row_restarts_whole_on_next_page
                || (successor_restarts_below_whole_table && !st.current_items.is_empty())
            {
                // [#8652] 저장 vpos 가 되감긴 호스트(`host_starts_new_stored_page`)는 한/글이
                // 다음 쪽에서 시작했다. 표 첫 조각을 이 쪽에 두지 못해 이월하는데 이 호출이
                // 방금 낸 호스트 글줄만 이 쪽 바닥에 남기면 표 제목 줄이 표와 갈라진다
                // (docs#889 「<단계별 소요기간>」: 앞 문단 vpos 44259 → 300). 그 글줄이
                // 쪽의 마지막 항목일 때만 거두고, 다음 쪽에서 이 표를 처음부터 다시 준비한다.
                let carry_host_to_next_page = host_starts_new_stored_page
                    && host_pre_emit_restore.is_some()
                    && matches!(
                        st.current_items.last(),
                        Some(PageItem::PartialParagraph { para_index, start_line: 0, .. })
                            if *para_index == para_idx
                    );
                // 글 있는 호스트의 글줄을 아직 어디에도 내지 못한 채 표만 넘기면 그 글줄이
                // 사라진다. 저장 사다리가 호스트를 새 쪽에서 시작했으면 호스트와 표를 새 쪽에서
                // 처음부터 다시 준비한다(성북구 자원순환집행계획 141·148쪽 「□ …」 제목: 앞 쪽
                // 바닥에서 표가 이월되며 글줄이 빠졌다, 한/글 2020 Print 는 새 쪽 첫 줄).
                // 저장 첫 줄이 새 쪽 맨 위(문단 앞 간격 안)에 있을 때만이다. 새 쪽 중간에
                // 저장된 호스트는 다른 조판의 사다리라 표를 처음부터 다시 놓을 근거가 아니다
                // (issue9698 page_opening_host_below_table 3쪽 문단 11: vpos 17771HU, 한/글
                // 2020 Print 는 표가 쪽 위끝에서 시작하고 앵커 거리를 다시 쓰지 않는다).
                let host_stored_at_page_top = para.line_segs.first().is_some_and(|line| {
                    line.vertical_pos >= 0
                        && hwpunit_to_px(line.vertical_pos, self.dpi)
                            <= styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |style| style.spacing_before.max(0.0))
                                + 0.5
                });
                // 편집으로 밀린 호스트의 첫 줄이 이 쪽에 들어가지 않으면 저장 위치와 상관없이 글과 표가
                // 함께 새 쪽에서 시작한다.
                let moved_host_leaves_page = para.stored_flow_shifted
                    && para.line_segs.first().is_some_and(|line| {
                        st.current_height + hwpunit_to_px(line.line_height, self.dpi)
                            > st.available_height()
                    });
                let restart_unemitted_host = ((host_starts_new_stored_page
                    && host_stored_at_page_top)
                    || moved_host_leaves_page)
                    && host_pre_emit_restore.is_none()
                    && para_has_visible_text(para)
                    && !st.current_items.is_empty()
                    && !st.current_items.iter().any(|item| match item {
                        PageItem::FullParagraph { para_index }
                        | PageItem::PartialParagraph { para_index, .. }
                        | PageItem::Table { para_index, .. }
                        | PageItem::PartialTable { para_index, .. } => *para_index == para_idx,
                        _ => false,
                    });
                if carry_host_to_next_page {
                    st.remove_last_item();
                    if let Some(restore) = host_pre_emit_restore {
                        st.align_flow_to(restore);
                    }
                    st.retract_pre_emitted_host(para_idx);
                    st.advance_column_or_new_page();
                    st.request_block_table_restart(para_idx);
                } else if restart_unemitted_host {
                    st.advance_column_or_new_page();
                    st.request_block_table_restart(para_idx);
                } else {
                    // 첫 내용이 실제로 이월되는 계산된 빈 호스트는 원자 셀 밴드와
                    // 마찬가지로 자기 글줄과 들어가는 후속 본문을 원래 쪽에 남긴다.
                    // 표와 함께 본문 cursor까지 넘기면 앞 쪽에 들어간 빈 줄을 뒤 쪽에
                    // 다시 예약한다. 저장 원점·음수 offset·어울림 개체는 기존 계약을 유지한다.
                    let computed_empty_float = is_para_topbottom_float(&table.common)
                        && table.common.flow_with_text
                        && crate::renderer::float_placement::signed_hwpunit(
                            table.common.vertical_offset,
                        ) >= 0
                        && unconstrained_host_placement.is_some_and(|placement| {
                            matches!(
                                placement.flow,
                                crate::renderer::float_placement::ParagraphFloatFlow::ComputedEmptyHost {
                                    ..
                                }
                            )
                        });
                    // 아래에서 뒤 문단을 먼저 채우면 흐름이 내려간다. 표가 이 쪽에서 시작할 수 있었는지는
                    // 호스트의 흐름 위끝으로 본다.
                    let host_flow_top = st.current_height;
                    let defer_only_cell =
                        keep_oversized_cell && is_para_topbottom_float(&table.common);
                    if defer_only_cell || atomic_host_band_h.is_some() || computed_empty_float {
                        self.prefill_computed_deferred_float(
                            st,
                            para_idx,
                            para,
                            paragraphs_all,
                            composed_all,
                            styles,
                            defer_only_cell,
                        );
                    }
                    // 앞 단에 앵커를 남기고 표를 이월하면 같은 문단의 뒷줄도
                    // 그 단의 남은 자리를 쓸 수 있다. 뒤 문단보다 먼저 소비한다.
                    if let Some(tail) = computed_host_tail.as_mut().filter(|_| {
                        split_host_opening
                            && !styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .is_some_and(|style| style.keep_lines || style.widow_orphan)
                    }) {
                        tail.emit_fitting_lines(st, para_idx, para, self.dpi, true);
                    }
                    // [Task #1753] visible-host 자리차지 RowBreak 표가 다음 쪽으로 이월되기
                    // 직전, 후속 문단을 현재 쪽 잔여 공간에 선행 채움(한글 fill-before-
                    // deferred-float 정합 — 2814765 pi52/53 은 9쪽 하단, 표는 10쪽부터).
                    self.prefill_before_deferred_table(
                        st,
                        para_idx,
                        para,
                        table,
                        paragraphs_all,
                        composed_all,
                        styles,
                        defer_only_cell,
                    );
                    // #8997 한컴 Print 90쪽. 실제 이월 지점에서 앞 쪽의 빈 줄과
                    // 새 쪽의 표 끝을 구분한다. 저장 후속 vpos가 선언 높이와
                    // 바깥 여백의 합이면 새 쪽에서는 옛 문단 오프셋을 반복하지 않는다.
                    let previous_page_blanks = (st.col_count == 1
                        && st.profile.hwp5_stored_pagination_layout()
                        && !st.profile.session_edited()
                        && is_para_topbottom_float(&table.common)
                        && table.layout_page_break()
                            == crate::model::table::TablePageBreak::RowBreak
                        && table.common.flow_with_text
                        && !table.common.allow_overlap
                        && (table.common.vertical_offset as i32) > 0)
                        .then(|| {
                            deferred_table_previous_page_blanks(paragraphs_all, para_idx, table)
                        })
                        .flatten();
                    let stored_blanks_relocated = previous_page_blanks.is_some();
                    if let Some(blanks) = previous_page_blanks {
                        for index in blanks {
                            if !st.prefilled_paras.contains(&index) {
                                st.place_unadvanced_empty_paragraph(index);
                                st.mark_prefilled_paragraph(index);
                            }
                        }
                    }
                    // 내용 유닛을 수용하지 못한 저장 흐름 표는 호스트 쪽을 떠났다.
                    // 거리 소진은 추정 임계값이 아니라 이 실제 전이에서 확정한다.
                    // 저장 줄이 새 쪽 맨 위에서 다시 시작한 호스트는 문단째 넘어간 것이라 그 쪽에서
                    // 거리를 잰다. 거리·위 캡션·선언 상자(나뉜 표는 첫 조각 높이)·바깥 여백이 본문에
                    // 함께 들어가는 표만 그렇다(문서 #885 문단 145: 741.8 <= 755.9). 들어가지 않으면
                    // 한/글은 표를 본문 안으로 올려 거리를 쓰지 않는다(ODA 2구역 문단 76: 912.4 > 876.9).
                    let host_opens_stored_page = host_starts_new_stored_page
                        && host_stored_at_page_top
                        && hwpunit_to_px(
                            (table.common.vertical_offset as i32)
                                .saturating_add(table.common.height as i32)
                                .saturating_add(i32::from(table.common.margin.top))
                                .saturating_add(i32::from(table.common.margin.bottom)),
                            self.dpi,
                        ) + first_fragment_top_caption
                            <= st.base_available_height();
                    first_anchor_offset_consumed = stored_blanks_relocated
                        || (!host_opens_stored_page
                    && st.col_count == 1
                    && (st.profile.hwpx_stored_layout()
                        || st.profile.hwp5_stored_pagination_layout())
                    && !st.profile.session_edited()
                    && !para.stored_text_partition_is_dirty()
                    && !para.line_segs.is_empty()
                    && para
                        .line_segs
                        .iter()
                        .all(|line| !is_synthetic_line_seg(line))
                    && !para_has_visible_text(para)
                    && is_para_topbottom_float(&table.common)
                    && table.common.flow_with_text
                    // 이월 사실만으로 셀의 전체 측정 상자가 흐름을 소비한다고 가정하지 않는다.
                    // 선언 프레임이 실제 행 점유를 덮는 경우에만 공통 새 쪽 원점을 연다.
                    // 선언 높이가 첫 물리 조각만 나타내는 표는 기존 저장 프레임 경로를 따른다.
                    // [#9060] 다만 위 캡션을 가진 표가 새 쪽 본문에도 다 들어가지 않으면 거기서
                    // 다시 나뉘므로 흐름 점유는 선언 상자가 아니라 행 컷이 정한다. 이때 선언
                    // 상자와 측정 상자의 차이는 점유에 남지 않으므로 같은 새 쪽 원점(문단 거리
                    // 소진)을 캡션 프레임(`query_captioned_rowbreak_frame`)과 함께 쓴다.
                    // 한/글 2020·2022 Print: ODA 보고서(2구역 문단 76) 148쪽 표 위 괘선이 본문
                    // 위끝 + 바깥 위 여백 + 위 캡션(164px)이다. 캡션 없는 같은 형상은 한/글
                    // 2020 Print 가 오프셋을 그대로 쓰므로(156555538 13쪽 문단 18, 오프셋 156HU)
                    // 이 완화에 넣지 않는다.
                    && ((mt.row_heights.iter().sum::<f64>()
                        + cs * row_count.saturating_sub(1) as f64
                        <= (declared_object_total - host_spacing_total).max(0.0) + 0.5
                        // [#8481] 표 시작점(호스트 흐름 위끝 + 문단 거리)이 이미 본문 아래끝
                        // 밖이면 표는 이 쪽에서 시작조차 하지 못했다. 거리는 쓰이지 않았고,
                        // 문단째 넘어간 새 쪽에서 그대로 쓴다(1051000-201000050 165쪽 문단
                        // 1350: 흐름 859.3 + 35.5 > 본문 876.9, 한/글 2024 표 위 괘선 = 본문
                        // 위 + 35.5 + 바깥 위 3.8). 위 캡션 분기는 대상이 아니다: ODA 2구역
                        // 문단 76 은 시작점이 본문 밖(147쪽 흐름 902.7)이어도 한/글 2020·2022
                        // Print 가 148쪽에서 거리를 쓰지 않는다.
                        && host_flow_top
                            + hwpunit_to_px(table.common.vertical_offset as i32, self.dpi)
                            < st.base_available_height())
                        || (caption_is_top
                            && ft.caption_height > 0.0
                            && all_rows_h + first_frag_overhead > base_available))
                    && !table.common.allow_overlap
                    && (table.common.vertical_offset as i32) > 0);
                    st.advance_column_or_new_page();
                }
            }
        }

        // [Task #1831] 한글 float 정합 — **같은 문단에 앵커된 선행 float(표)
        // 아래로 밀려 내려온** 다행(多行) 자리차지 표가 현재 단 잔여 공간에
        // 통째로 들어가지 않으면 첫 조각을 단 중간에 만들지 않고 표 전체를
        // 다음 단/페이지 상단으로 민다. 실측(2448877 별표4 + 변형 스윕,
        // output/poc/task1831/):
        // - 표1(같은 문단) 뒤 잔여 197px: 한글은 표2 전체를 다음 쪽으로
        //   (repeat_header·제목셀 유무 무관, 표가 새 페이지보다 커도 동일).
        // - 표1을 지우고 텍스트 필러로 잔여 133~880px 스윕: 전 구간 분할 —
        //   텍스트만 선행하면 잔여와 무관하게 기존대로 분할한다.
        // - 다른 문단의 선행 float 는 밀기를 유발하지 않는다: 36387040 결재문서
        //   pi=46(8×3)은 위에 pi=41/43/44 표가 있어도 한글이 p4/p5 로 분할.
        // 즉 같은 앵커 문단의 float 스택 멤버만 통째-이월 그룹으로 다뤄진다.
        // 단 상단 시작 표(18151945 별표7)와 텍스트 선행 표는 기존 분할 유지.
        let total_rows_h: f64 =
            whole_row_fit_h.iter().sum::<f64>() + cs * row_count.saturating_sub(1) as f64;
        // [Task #1853] 이월 그룹은 같은 문단의 **진짜 flow 스택 float**(자리차지·문단
        // 앵커·글자처럼 아님)로 한정한다. 선행 항목의 소스 컨트롤을 조회해
        // is_para_topbottom(!tac && TopAndBottom && vert=Para) 인 표만 선행 float 로
        // 센다. `para_index` 만 비교하면 (a) 표 자신의 tac=true 캡션 상자(156767631
        // 캡션 ci=1, 78842 캡션 ci=0)나 (b) vert=용지 페이지-절대 앵커 상자(3143097
        // pi2 의 상자 22개)까지 "선행 형제 float" 로 오분류해, 분할 가능한 본체 표를
        // 통째로 다음 쪽으로 밀어 +1쪽 회귀가 났다(#1844 서베이). 별표4(2448877)의
        // 표1 은 tac=false·TopAndBottom·vert=Para 라 그대로 인정되어 정합을 유지한다.
        let preceded_by_same_para_float = st.current_items.iter().any(|it| {
            let ci = match it {
                PageItem::Table {
                    para_index,
                    control_index,
                }
                | PageItem::PartialTable {
                    para_index,
                    control_index,
                    ..
                } if *para_index == para_idx => *control_index,
                _ => return false,
            };
            matches!(
                para.controls.get(ci),
                Some(Control::Table(t)) if is_para_topbottom_float(&t.common)
            ) && st
                .paragraph_float_placements
                .get(&(para_idx, ci))
                // 자기 세로 오프셋이 앞 형제의 점유 끝 아래이면 이 표는 밀려 내려온 것이
                // 아니라 자기 자리에 놓인다. 한/글은 그 자리에서 첫 조각을 시작한다
                // (대전광역시 사무위임 조례 [별표 1]: 머리 표 바닥 4604HU, 본표 오프셋 6646HU).
                .is_none_or(|previous| {
                    previous.occupied_bottom
                        > previous.anchor_y
                            + hwpunit_to_px(
                                crate::renderer::float_placement::signed_hwpunit(
                                    table.common.vertical_offset,
                                ),
                                self.dpi,
                            )
                            + 0.5
                })
        });
        if row_count > 1 && is_para_topbottom_float(&table.common) && preceded_by_same_para_float {
            // 선언 상자가 앞 형제와 겹쳐 그 아래로 밀린 표는 세로 오프셋을 밀림에 이미 썼고,
            // 빈 host 줄은 스택 전체 뒤에 온다 — 이 표만의 바닥 예약을 따로 두지 않는다
            // (성북구 자원순환집행계획 pi261: 1×1 표 아래 5×2 표, 한/글 2020 Print 22쪽에
            // 함께 놓이고 host 줄은 23쪽 첫머리).
            // 밀린 표의 윗변은 흐름 커서가 아니라 이 쪽에 놓인 앞 형제의 점유 끝이다 — 앞
            // 형제가 흐름을 전진시키지 않는 배제 띠여도 같다(issue2439 page_local_float_exclusion:
            // 2×2 표 아래 21행 표는 한/글 2020 Print 2쪽으로 통째 이월).
            let (overhead, stack_top) =
                if crate::renderer::typeset::controls::order::declared_float_band_overlaps_preceding(
                    para, ctrl_idx,
                ) {
                    let sibling_bottom = st.pushed_stack_top(para_idx, ctrl_idx);
                    (pushed_stack_frag_overhead, sibling_bottom)
                } else {
                    (first_frag_overhead, st.current_height)
                };
            let remaining_now = (table_available - stack_top - overhead).max(0.0);
            if total_rows_h + caption_base_overhead > remaining_now
                && !native_picture_caption_fits_actual_footnote_boundary
            {
                self.prefill_before_deferred_table(
                    st,
                    para_idx,
                    para,
                    table,
                    paragraphs_all,
                    composed_all,
                    styles,
                    false,
                );
                st.advance_column_or_new_page();
            }
        }
        let host_line_trails_table = host_line_lacks_room_after_same_para_float
            && (st.pages.len(), st.current_column) != flow_position_before_defer;
        // 위 이월로 표가 새 쪽·단에서 열리면 진입 때 잡은 가용 높이의 각주 예약은 앞 쪽
        // 것이다. 새 틀의 각주·영역으로 다시 잡는다(성북구 자원순환집행계획 pi1428: 151쪽
        // 각주 31.4px 를 152쪽 사진 표 첫 조각에서 빼 그림 2장이 3쪽으로 퍼졌다 — 한/글
        // 2020 Print 는 152쪽에 그림 1·2, 153쪽에 그림 3).
        if !queue_table_footnotes
            && computed_host_tail.is_none()
            && (
                st.pages.len(),
                st.current_column,
                st.current_zone_y_offset.to_bits(),
            ) != host_frame
        {
            // 조각 스캔은 이 값에서 현재 쪽 각주를 뺀 차이를 표 각주 예약으로 되돌린다. 앞 쪽
            // 값을 남기면 앞 쪽 각주만큼 예산이 늘어 행이 본문 아래로 넘친다(문서 #885 88쪽).
            total_footnote =
                st.projected_footnote_height(ft.table_footnote_height, ft.table_footnote_count);
            table_available = (st.base_available_height()
                - total_footnote
                - st.current_zone_y_offset
                - st.layout.pagination_tolerance_px)
                .max(0.0);
        }

        // [Task #1811] visible-host RowBreak 자리차지 표가 현재 쪽에서 곧바로 부분
        // 분할되면, layout 단계의 fragment host 후처리보다 먼저 문서 흐름의 host 텍스트
        // 줄을 소비한다. 기준은 샘플명이 아니라 같은 문단의 visible text 와 RowBreak
        // 자리차지 표 속성이다.
        // 편집으로 옮긴 문단의 저장 위치는 앞 쪽에 이어 적은 값이라 문서의 누적 좌표가 아니다.
        let host_vpos_is_cumulative = para
            .line_segs
            .iter()
            .find(|ls| !para.stored_flow_shifted && !is_synthetic_line_seg(ls))
            .is_some_and(|seg| {
                seg.vertical_pos
                    > crate::renderer::px_to_hwpunit(st.layout.body_area.height, self.dpi)
            });
        let stored_same_host_suffix = (st.profile.hwp5_stored_pagination_layout()
            && !st.profile.session_edited()
            && st.col_count == 1
            && std::ptr::eq(table, row_geometry_table)
            && !self.render_normalization.table_text_reflowed(table))
        .then(|| {
            crate::renderer::float_placement::same_host_rowbreak_suffix_start(
                para,
                paragraphs_all.get(para_idx + 1)?,
                table,
            )
        })
        .flatten();
        if stored_same_host_suffix.is_some() {
            // 첫 줄은 원래 쪽의 표 위에 놓인다. 표 오프셋이 첫 줄의 점유와
            // 겹치는 줄간격을 이미 포함하므로 흐름 높이를 따로 더하지 않는다.
            st.record_host_text_fragment(para_idx, 0..1, para, fmt, self.dpi);
            st.append_item(PageItem::PartialParagraph {
                para_index: para_idx,
                start_line: 0,
                end_line: 1,
            });
            st.mark_pre_emitted_host(para_idx);
            st.record_pre_emitted_host_tail(para_idx, (1, 2));
        }
        let native_hwp5_host_precedes_first_fragment = st.profile.hwp5_stored_pagination_layout()
            && native_hwp5_rowbreak_host_precedes_first_fragment(para, table);
        if computed_host_tail.is_none()
            && ((st.profile.hwpx_stored_layout()
                && host_vpos_is_cumulative
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                ))
                || native_hwp5_host_precedes_first_fragment)
        {
            self.pre_emit_visible_rowbreak_host_text(
                st,
                para_idx,
                para,
                composed_all,
                styles,
                None,
            );
        }

        #[cfg(not(target_arch = "wasm32"))]
        let continuation_fragment_budget = std::env::var("RHWP_2424_FRAGMENT_BUDGET")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|budget| *budget > 0)
            .unwrap_or(usize::MAX);
        #[cfg(target_arch = "wasm32")]
        let continuation_fragment_budget = usize::MAX;
        let terminal_host_spacing = native_terminal_child_host_line_spacing(
            self.profile.get().hwp5_stored_pagination_layout(),
            self.render_normalization.table_text_reflowed(table),
            table,
            self.dpi,
        ) + layout_engine
            .saved_single_cell_terminal_host_spacing_px(table, para, styles);
        // 호스트 배치를 처음 조회한 뒤 내용 소비 없는 이월로 조각이 바뀔 수 있다.
        // 실제 새 프레임에서 닫힌 원본 상자를 다시 결정하고,
        // 스캐너 예산과 확정 단계가 그 원점·흐름 끝을 함께 사용하게 한다.
        let closed_source_frame_placement = self.query_closed_source_frame_placement(
            st,
            paragraphs_all,
            para_idx,
            table,
            ft.effective_height,
            table_available,
        );
        let captioned_column_placement = self.query_captioned_column_rowbreak_placement(
            st,
            para,
            table,
            ft.host_spacing.before,
            ft.effective_height,
            first_anchor_offset_consumed,
        );
        let stored_whole_flow_anchor = self.query_stored_whole_flow_anchor(
            st,
            para_idx,
            ctrl_idx,
            para,
            table,
            ft.effective_height,
        );
        let (fragment_host_placement, host_frame) = if let Some(placement) =
            closed_source_frame_placement
                .or(captioned_column_placement)
                .or(stored_whole_flow_anchor)
                .or_else(|| {
                    super::host_placement::table_anchored_beside_square_tail(
                        st,
                        paragraphs_all,
                        para,
                        table,
                        self.dpi,
                    )
                }) {
            (
                Some(placement),
                (
                    st.pages.len(),
                    st.current_column,
                    st.current_zone_y_offset.to_bits(),
                ),
            )
        } else {
            (fragment_host_placement, host_frame)
        };
        // 유효 저장 글 앞 앵커의 빈 띠에 실제로 들어가는 후속 첫 조각을 확정한다.
        // 표 조각의 원점/예산은 이미 같은 배치 계획으로 결정돼 있으므로 다시 이동시키지 않는다.
        if st.col_count == 1
            && st.profile.hwp5_stored_pagination_layout()
            && !st.profile.session_edited()
            && crate::renderer::float_placement::ParagraphFloatPlacement::stored_head_host_lines_are_valid(
                para, table, ctrl_idx,
            )
        {
            if let Some(placement) = fragment_host_placement {
                self.prefill_stored_float_text_prefix(
                    st, para_idx, paragraphs_all, composed_all, styles, placement,
                );
            }
        }
        let legacy_source_frame =
            crate::renderer::layout::native_hwp5_internal_reset_rowbreak_opening_frame(
                self.profile.get().hwp5_stored_pagination_layout(),
                para,
                para_idx.checked_sub(1).and_then(|i| paragraphs_all.get(i)),
                paragraphs_all.get(para_idx + 1),
                table,
                &st.inline_flow_column(),
                styles,
                self.dpi,
            );
        // 원본 text-frame 계약은 원점뿐 아니라 선언 상한과 기존 각주의 물리
        // 경계도 소유한다. legacy 원점이 있다고 이 조회를 생략하면 후속 컷은
        // safety band에서 먼저 잘려 원본 frame 중간에 여분 쪽을 만든다.
        // 인증한 text frame을 우선하고 같은 원점을 fit과 paint에 전달한다.
        let source_text_frame_top = layout_engine.native_text_frame_first_fragment_saved_top(
            para,
            para_idx.checked_sub(1).and_then(|i| paragraphs_all.get(i)),
            table,
            &st.inline_flow_column(),
            styles,
        );
        // The authenticated cut and both boxes also own their original first
        // anchor. Reusing only the cut while keeping a drifted sequential
        // cursor places a correct fragment in the wrong part of the page.
        let source_row_first_placement = source_row_frames.as_ref().and_then(|frame| {
            if st.col_count != 1
                || !std::ptr::eq(table, row_geometry_table)
                || host_frame
                    != (
                        st.pages.len(),
                        st.current_column,
                        st.current_zone_y_offset.to_bits(),
                    )
            {
                return None;
            }
            let base = st.vpos_page_base.unwrap_or(0);
            let anchor = hwpunit_to_px(frame.opening_anchor_hu.checked_sub(base)?, self.dpi);
            let top = hwpunit_to_px(frame.opening_table_top_hu.checked_sub(base)?, self.dpi);
            if anchor < 0.0 || top < anchor || top + frame.opening_height > actual_first_boundary {
                return None;
            }
            // HWP5는 첫 조각을 배치할 때 바깥 위 여백을 연다. HWPX의 저장된
            // 빈 끝 조각은 그 변환을 거치지 않으므로 첫 칸의 원점을 그대로 쓴다.
            let first_table_top = if frame.closing_is_blank && st.profile.hwpx_stored_layout() {
                top
            } else {
                top - hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
            };
            Some(crate::renderer::float_placement::ParagraphFloatPlacement {
                flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                anchor_y: anchor,
                stored_host_origin: Some(anchor),
                stored_successor_line_origin: None,
                table_left: None,
                table_top: first_table_top,
                occupied_bottom: top + frame.opening_height,
            })
        });
        // [#8149] 앞 쪽에서 포맷한 표를 이월해 새 단 첫머리에서 열면 host 문단 앞 간격은
        // 쓰지 않는다(배치도 같은 자리에 그린다). 한글문서파일형식 42쪽 표 270 은 41쪽에서
        // 포맷돼 앞 간격 6.7px 를 흐름에 더해 뒤 표 271 이 그만큼 내려갔다.
        let deferred_column_top_released_before = if st.flow_table_column_top() {
            (ft.host_spacing.before - ft.host_spacing.column_top_before).max(0.0)
        } else {
            0.0
        };
        let relocated_picture_frame = (st.pages.len(), st.current_column)
            != flow_position_before_defer
            && st.current_items.is_empty()
            && st.col_count == 1
            && !st.profile.session_edited()
            && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            && std::ptr::eq(table, row_geometry_table)
            && !self.render_normalization.table_text_reflowed(table);
        let relocated_picture_caption_rows = relocated_picture_frame
            .then(|| {
                crate::renderer::float_placement::stored_relocated_picture_caption_rows(
                    para,
                    table,
                    paragraphs_all.get(para_idx + 1)?,
                    self.dpi,
                )
            })
            .flatten()
            .filter(|rows| {
                rows.iter().sum::<f64>()
                    + hwpunit_to_px(
                        i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
                        self.dpi,
                    )
                    <= st.available_height()
            });
        let relocated_picture_successor = relocated_picture_frame
            .then(|| {
                let (_, next) = st.table_flow_successor(para_idx, paragraphs_all)?;
                let top = if let Some(rows) = relocated_picture_caption_rows {
                    rows.iter().sum::<f64>()
                        + hwpunit_to_px(
                            i32::from(table.outer_margin_top)
                                + i32::from(table.outer_margin_bottom),
                            self.dpi,
                        )
                } else if let Some(origin) = first_anchor_offset_consumed
                    .then(|| {
                        crate::renderer::float_placement::stored_relocated_measured_table_successor_origin(
                            true,
                            para,
                            table,
                            Some(next),
                            ft.effective_height,
                            self.dpi,
                        )
                    })
                    .flatten()
                {
                    // 이미 앞 쪽에 둔 빈 줄을 건너뛴 첫 저장 줄이 온전한 표의
                    // 실제 높이를 닫는다. 부분 컷의 논리 전진 높이를 더하지 않는다.
                    origin
                } else {
                    crate::renderer::float_placement::stored_relocated_picture_successor_origin(
                        true,
                        para,
                        table,
                        Some(next),
                        self.dpi,
                    )?
                };
                let before = styles
                    .para_styles
                    .get(next.para_shape_id as usize)?
                    .spacing_before;
                (top >= before && top <= st.available_height()).then_some((top, top - before))
            })
            .flatten();
        // 호스트의 뒤 줄을 이어 쓰는 경우 문단 뒤 간격은 step에서 마지막
        // 글줄을 소비한 뒤 한 번만 부과한다. 표 자체의 바깥 여백은 보존한다.
        let host_spacing_after_only = if computed_host_tail.is_some() {
            0.0
        } else {
            ft.host_spacing.spacing_after_only
        };
        let source_closed_predecessor_opening_height =
            legacy_source_frame.and_then(|frame| frame.declared_height);
        let source_text_first_frame_height = source_text_frame_top
            .filter(|_| st.profile.hwp5_stored_pagination_layout())
            .map(|_| hwpunit_to_px(table.common.height as i32, self.dpi))
            .or(source_closed_predecessor_opening_height);
        let prepared = BlockTableContinuationPreparedState {
            relocated_picture_caption_rows,
            relocated_picture_successor,
            computed_host_tail,
            first_anchor_offset_consumed,
            opening_rowspan_block_cuts_after_first_row,
            host_placement: source_row_first_placement.or(fragment_host_placement),
            host_frame,
            empty_opening_row_frame,
            row_count,
            cell_spacing: cs,
            can_intra_split,
            base_available,
            table_available,
            layout_engine,
            // Native 개체의 선언 높이를 첫 텍스트 프레임 예산으로 쓰는 계약이다.
            // HWPX에서는 저장 원점이 유효해도 inline 개체 줄의 마지막 간격이
            // cut 전진 높이에 포함되므로 같은 선언 높이가 cut의 상한은 아니다.
            // 그 포맷의 첫 물리 상자는 saved_single_cell_opening_frame_cut이
            // 종료 줄·패딩과 선언 상자를 독립적으로 인증한 경로에서 예약한다.
            source_text_first_frame_height,
            source_closed_predecessor_opening_height,
            source_row_frames,
            stored_declares_table_split,
            rowspan_touched,
            splittable_rows: mt.splittable_rows(),
            cut_row_heights: cut_row_h,
            whole_row_fit_heights: whole_row_fit_h,
            stored_rewinding_rowbreak_uses_painted_row_footprint,
            first_fragment_painted_row_footer_guard,
            caption_is_top,
            caption_overhead,
            total_rows_height: total_rows_h,
            total_footnote_height: total_footnote,
            queue_table_footnotes,
            table_footnotes: ft.table_footnotes.clone(),
            host_spacing_total: host_spacing_total - deferred_column_top_released_before,
            host_spacing_before: ft.host_spacing.before - deferred_column_top_released_before,
            host_spacing_after_only,
            terminal_outer_bottom_flow: ft.host_spacing.terminal_outer_bottom_flow,
            terminal_host_spacing,
            strict_following_plain_text_fit: ft.strict_following_plain_text_fit,
            budget_para_start_height,
            first_fragment_actual_footnote_boundary:
                (native_picture_caption_fits_actual_footnote_boundary
                    || stored_ordinary_rowbreak_rewind_uses_actual_footnote_boundary
                    || native_hwp5_internal_reset_rewind_needs_anchor_resync
                    // An authenticated first text frame is capped by its source
                    // object box. Reserve actual existing notes, rather than
                    // shortening that box again by a heuristic safety band.
                    // The cut and paint consume the same saved origin and cap;
                    // queued new notes still require their own physical fit.
                    || source_text_first_frame_height.is_some()
                    || empty_opening_row_frame.is_some()
                    || source_row_first_placement.is_some()
                    // [#8105] 한/글 실측(사다리 D): 쪽 끝 경계는 이미 놓인 각주 영역의 위(구분선 위
                    // 여백 포함)다 — 보수 안전띠는 없다(1130000 50쪽 표 pi=532 행 0 이 각주 위까지
                    // 통째로 든다). 각주가 없는 쪽은 띠도 없어 그대로 두고, 표 자신의 각주는 따로
                    // 수용을 판정하므로 제외한다.
                    || (st.current_footnote_height > 0.0 && ft.table_footnotes.is_empty()))
                .then(|| {
                    st.base_available_height()
                        - st.current_footnote_height
                        - st.current_zone_y_offset
                        - st.current_bottom_fixed_exclusion
                }),
            source_next_positive_rewind: next_rewinds_after_table && !next_starts_new_page,
            source_terminal_suffix_start: stored_same_host_suffix.or_else(|| {
                (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                    .then(|| {
                        if st.profile.session_edited()
                            || !std::ptr::eq(table, row_geometry_table)
                            || self.render_normalization.table_text_reflowed(table)
                        {
                            return None;
                        }
                        crate::renderer::float_placement::stored_table_terminal_suffix_start(
                            para,
                            paragraphs_all.get(para_idx + 1)?,
                            table,
                        )
                    })
                    .flatten()
            }),
            first_fragment_saved_offset: {
                let column = st.inline_flow_column();
                source_row_first_placement
                    .map(|placement| placement.anchor_y)
                    .or_else(|| {
                        source_text_frame_top
                            .or(legacy_source_frame.map(|frame| frame.top))
                            .map(|top| {
                                top - column.y
                                    - hwpunit_to_px(
                                        crate::renderer::pagination::continued_opening_line_origin_hu(
                                            &st.current_items,
                                            paragraphs_all,
                                        ),
                                        self.dpi,
                                    )
                            })
                    })
                    .or_else(|| {
                        // HWPX의 한 줄 캡션 다음에 오는 빈 호스트의 Square RowBreak 표는
                        // 저장 LineSeg 사다리에서 표의 첫 원점이 확정된다. 앞 문단을
                        // 재측정한 흐름이 한 줄 이상 길어져도 분할 스캐너는 paint와
                        // 같은 저장 원점에서 남은 쪽 높이를 계산해야 한다.
                        let prev = para_idx
                            .checked_sub(1)
                            .and_then(|i| paragraphs_all.get(i))?;
                        if !st.profile.hwpx_stored_layout()
                            || st.profile.session_edited()
                            || !prev.controls.is_empty()
                            || !para_has_visible_text(prev)
                            || para_has_visible_text(para)
                            || para.controls.len() != 1
                            || table.common.treat_as_char
                            || !matches!(
                                table.common.text_wrap,
                                crate::model::shape::TextWrap::Square
                            )
                            || !matches!(
                                table.common.vert_rel_to,
                                crate::model::shape::VertRelTo::Para
                            )
                            || table.common.vertical_offset != 0
                            || !matches!(
                                table.layout_page_break(),
                                crate::model::table::TablePageBreak::RowBreak
                            )
                            || table.row_count <= 1
                        {
                            return None;
                        }
                        let mut previous_lines = prev
                            .line_segs
                            .iter()
                            .filter(|seg| !is_synthetic_line_seg(seg));
                        let previous = previous_lines.next()?;
                        if previous_lines.next().is_some() {
                            return None;
                        }
                        let mut host_lines = para
                            .line_segs
                            .iter()
                            .filter(|seg| !is_synthetic_line_seg(seg));
                        let host = host_lines.next()?;
                        if host_lines.next().is_some()
                            || previous
                                .vertical_pos
                                .saturating_add(previous.line_height)
                                .saturating_add(previous.line_spacing)
                                != host.vertical_pos
                        {
                            return None;
                        }
                        let (saved_top, _) = line_seg_visible_bounds_px(
                            host,
                            st.vpos_page_base.unwrap_or(0),
                            self.dpi,
                        )?;
                        (saved_top <= st.current_height && saved_top < table_available)
                            .then_some(saved_top)
                    })
            },
            // 편집으로 옮긴 문단의 줄 위치는 한/글이 끝 조각 뒤에 놓은 자리가 아니다.
            next_para_stored_top: paragraphs_all.get(para_idx + 1).and_then(|next| {
                if next.stored_flow_shifted {
                    return None;
                }
                let seg = next
                    .line_segs
                    .first()
                    .filter(|seg| !is_synthetic_line_seg(seg))?;
                let spacing_before = styles
                    .para_styles
                    .get(next.para_shape_id as usize)
                    .map_or(0.0, |style| style.spacing_before);
                Some((seg.vertical_pos, spacing_before))
            }),
            source_cellbreak_row_end: (self.profile.get().hwp5_stored_pagination_layout()
                && !self.profile.get().session_edited())
            .then(|| paragraphs_all.get(para_idx + 1))
            .flatten()
            .and_then(|next| {
                crate::renderer::float_placement::stored_cellbreak_fragment_row_end(
                    table, para, next,
                )
            })
            .or_else(|| {
                let end = declared_cellbreak_prefix_end?;
                let frame = hwpunit_to_px(table.common.height as i32, self.dpi);
                let top = fragment_host_placement.map_or(
                    st.current_height
                        + ft.host_spacing.before
                        + hwpunit_to_px(table.common.vertical_offset as i32, self.dpi),
                    |placement| placement.table_top,
                );
                // 같은 선언이어도 현재 호스트·캡션·바깥 여백이 본문 안에 들어야 한다.
                (top >= st.current_height
                    && top
                        + caption_overhead
                        + frame
                        + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi)
                        <= table_available + 0.5)
                    .then_some(end)
            }),
            // 표 25처럼 저장 table 높이 안에는 들어가지만 셀 원문은 그보다 훨씬 긴
            // HWP5 RowBreak 표는 PDF가 마지막 continuation 표와 URL 각주 사이에
            // 일반 40px safety margin을 두지 않는다. 이 예외는 셀 각주가 많은
            // 고정-height 표로 한정한다. 실제 FootnoteArea 높이는 queue의 composed
            // line 측정으로 계속 예약하므로 본문/각주 충돌을 허용하지 않는다.
            relax_terminal_table_footnote_fit: st.profile.hwp5_stored_pagination_layout()
                && queue_table_footnotes
                && ft.table_footnotes.len() >= 8
                && declared_table_height > 0.0
                && total_rows_h > declared_table_height * 2.0,
            host_line_trails_table,
        };
        let source = BlockTableContinuationSource {
            para_index: para_idx,
            control_index: ctrl_idx,
            paragraph: para,
            paragraphs_all,
            composed_all,
            table,
            row_geometry_table,
            measured_table: mt,
            styles,
        };
        let placeholder = st.transfer_placeholder();
        let flow_state = std::mem::replace(st, placeholder);
        (
            BlockTableContinuationContext::new(continuation_fragment_budget, prepared, flow_state),
            source,
        )
    }
}
