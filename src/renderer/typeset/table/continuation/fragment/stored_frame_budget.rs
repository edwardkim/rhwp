//! A genuine first fragment owns its declared physical space, not the next row.

use crate::renderer::typeset::{
    hwpunit_to_px, is_synthetic_line_seg, BlockTableRowScan, TypesetEngine, TypesetState,
};

use super::{FragmentBudget, FragmentInput};

pub(super) struct StoredPartialFragment {
    pub(super) height: f64,
    pub(super) complete_last_row: Option<(usize, f64)>,
    /// 저장 근거(첫 조각 프레임 + 후속 문단 원점)가 «내용은 이 조각, 남은 빈 띠는 다음
    /// 조각»으로 증언한 행. 행 스캔은 이 행에서 추정 문턱 대신 저장 컷을 따른다.
    pub(super) carried_band_row: Option<usize>,
}

impl TypesetEngine {
    pub(super) fn stored_body_closing_fragment_extent(
        &self,
        st: &TypesetState,
        input: FragmentInput<'_>,
        budget: &FragmentBudget,
        scan: &BlockTableRowScan,
    ) -> Option<(f64, f64)> {
        // 일반 행은 앞 조각이 전달한 하단 여백을 따른다. 병합 블록도 예산이
        // 원본 호스트·선언 상자에서 인증한 같은 종료선을 그대로 소비한다.
        let has_source_bottom = input.start.stored_fragment_body_bottom_inset.is_some()
            || (scan.split_block_start.is_some() && budget.source_frame_bottom.is_some());
        if std::env::var_os("RHWP_DIAG_SCAN").is_some() && scan.split_block_start.is_some() {
            eprintln!(
                "DIAG_SCAN BLOCK_CLOSING_SOURCE rows={}..{} inset={:?} source={} start_block={} bottom={:?}",
                input.start.cursor_row, scan.end_row,
                input.start.stored_fragment_body_bottom_inset, has_source_bottom,
                input.start.start_cut_is_block, budget.source_frame_bottom,
            );
        }
        // 앞 조각에서 잘려 넘어온 블록으로 시작한 조각도 다른 블록의 컷으로 끝나면 같은
        // 종료선에서 닫힌다. 시작 블록의 남은 행은 스캔이 수용한 상자를 그대로 쓴다
        // (민원처리기준표 2020 Print 19·20쪽 23×5 표: 행 7–8 → 11–12, 11–12 → 16–18).
        let block_start_prefix = if input.start.start_cut_is_block {
            let prefix = scan
                .split_block_start
                .filter(|&block_start| block_start > input.start.cursor_row)
                .and_then(|block_start| {
                    let (start, _, _) = input.source.measured_table.row_block_for(block_start);
                    let (_, start_block_end, _) = input
                        .source
                        .measured_table
                        .row_block_for(input.start.cursor_row);
                    let occupied = scan.split_block_physical_height?;
                    (start == block_start && start_block_end <= block_start)
                        .then_some((block_start, scan.consumed - occupied))
                })?;
            Some(prefix)
        } else {
            None
        };
        if !input.start.is_continuation
            || !has_source_bottom
            || input.row_cursor_is_nested
            || st.current_height > 0.5
            || st.current_zone_y_offset != 0.0
            || scan.end_row <= input.start.cursor_row
            || scan.split_end_limit <= 0.0
            || scan.split_end_cut.is_empty()
            || input.source.table.caption.is_some()
        {
            return None;
        }
        let row = scan.end_row - 1;
        let first = input.start.cursor_row;
        let engine = &input.prepared.layout_engine;
        let table = input.source.row_geometry_table;
        let styles = input.source.styles;
        let start = if row == first {
            input.start.start_cut.as_slice()
        } else {
            &[]
        };
        let mut ends_at_plain_text_reset = false;
        let closes_source_frame = if let Some(block_start) = scan.split_block_start {
            let (_, block_end, _) = input.source.measured_table.row_block_for(block_start);
            let start = if block_start == first {
                input.start.start_cut.as_slice()
            } else {
                &[]
            };
            engine.row_block_cut_closes_original_text_frame(
                table,
                (block_start, block_end),
                scan.end_row,
                start,
                &scan.split_end_cut,
                styles,
            )
        } else {
            ends_at_plain_text_reset =
                engine.row_has_original_plain_text_owners(table, row, &scan.split_end_cut)
                    && engine.row_cut_ends_at_original_plain_text_reset(
                        table,
                        row,
                        start,
                        &scan.split_end_cut,
                        styles,
                    );
            ends_at_plain_text_reset
                || (engine.row_has_original_plain_text_owners(table, row, &scan.split_end_cut)
                    && engine.row_cut_ends_at_saved_zero_origin_frame(
                        table,
                        row,
                        start,
                        &scan.split_end_cut,
                        styles,
                    ))
        };
        if !closes_source_frame {
            return None;
        }
        let top = budget.fragment_placement.map_or(
            st.current_height + budget.host_before_overhead + budget.vert_offset_overhead,
            |placement| placement.table_top,
        );
        let bottom = budget.source_frame_bottom?;
        let height = bottom - top;
        let roundoff = f64::EPSILON * (height.abs() + budget.avail_for_rows.abs()).max(1.0) * 4.0;
        if height <= 0.0 || height > budget.avail_for_rows + budget.header_overhead + roundoff {
            return None;
        }
        let measured = input.source.measured_table;
        let before = if let Some((block_start, prefix)) = block_start_prefix {
            if !(block_start..row)
                .all(|owner| engine.whole_fragment_row_uses_measured_height(table, owner))
            {
                return None;
            }
            prefix
                + measured
                    .row_heights
                    .get(block_start..row)?
                    .iter()
                    .sum::<f64>()
                + measured.cell_spacing * (row - block_start) as f64
        } else if row == first {
            0.0
        } else {
            if !(first + 1..row)
                .all(|owner| engine.whole_fragment_row_uses_measured_height(table, owner))
            {
                return None;
            }
            // 시작 행의 내용 꼬리와 이번 조각이 실제 수용한 물리 상자는 다르다.
            // scanner가 예약한 앞 상자를 다시 내용 높이로 바꾸면 빠진 빈 띠가
            // 끝 행에 중복 가산되어 paint가 본문 바닥을 넘는다.
            let opening = if let Some((_, height)) = scan
                .accepted_start_row_box
                .filter(|(owner, _)| *owner == first)
            {
                height
            } else if let Some(height) = input.start.start_row_height_override {
                height
            } else if input.start.start_cut.is_empty() {
                *measured.row_heights.get(first)?
            } else {
                if !engine.row_has_original_plain_text_owners(table, first, &input.start.start_cut)
                {
                    return None;
                }
                engine.row_cut_content_height(table, first, &input.start.start_cut, &[], styles)
            };
            opening
                + measured
                    .row_heights
                    .get(first + 1..row)?
                    .iter()
                    .sum::<f64>()
                + measured.cell_spacing * (row - first) as f64
        } + budget.header_overhead;
        let last = height - before;
        let selected = scan.end_row_height_override.unwrap_or(scan.split_end_limit);
        // 저장 되감김 앞 내용이 조각 상자를 닫는다. 그 내용(안 여백 포함)이 앞 조각의 바닥
        // 여백보다 위에서 끝나면 한/글은 내용 끝에서 조각을 닫는다(07362 477쪽: 되감김 앞 내용
        // 43256 + 안 여백 282 = 580.5px, 쪽 바닥까지 늘리면 596.7px 로 가운데 정렬이 8px 내려간다).
        let content_last =
            engine.row_cut_content_height(table, row, start, &scan.split_end_cut, styles);
        let last =
            if ends_at_plain_text_reset && content_last >= selected && content_last + 0.5 < last {
                content_last
            } else {
                last
            };
        let height = before + last;
        if std::env::var("RHWP_DIAG_SCAN").is_ok() {
            eprintln!(
                "DIAG_SCAN BODY_CLOSING_FRAME rows={}..{} accepted_start={:?} frame={height:.6} prefix={before:.6} last={last:.6} selected={selected:.6}",
                first, scan.end_row, scan.accepted_start_row_box,
            );
        }
        (last >= selected).then_some((height, last))
    }

    pub(super) fn stored_partial_fragment_complete_extent(
        &self,
        input: FragmentInput<'_>,
        budget: &FragmentBudget,
        scan: &BlockTableRowScan,
    ) -> Option<(f64, f64)> {
        let height = budget.stored_partial_frame_height.or_else(|| {
            // 원본 셀 높이 0은 행의 하한을 증명하지 못한다. 그러나 실제 저장
            // 쪽 재시작 컷과 호스트 앵커가 같은 첫 상자를 인증하면 그 상자는
            // 이미 스캔이 예약한 프레임이다. 완결 행의 추정으로 대체하지 않는다.
            scan.split_block_start?;
            let (height, _) = budget.saved_first_fragment_source_frame?;
            let source = input
                .prepared
                .layout_engine
                .stored_block_opening_frame_height(
                    input.source.row_geometry_table,
                    input.source.paragraph,
                    scan.end_row,
                    &scan.split_end_cut,
                    input.source.styles,
                )?;
            (height == source).then_some(height)
        })?;
        let roundoff = f64::EPSILON
            * (height.abs() + scan.consumed.abs()).max(1.0)
            * (input.prepared.row_count + 4) as f64;
        if input.start.is_continuation
            || input.start.cursor_row != 0
            || !input.start.start_cut.is_empty()
            || scan.end_row == 0
            || scan.end_row >= input.prepared.row_count
            || height + roundoff < scan.consumed + budget.header_overhead
            // 블록은 스캔에서 원본 첫 상자를 이미 예약했어도 마지막 행의
            // 배분을 paint에 넘겨야 한다. 일반 행의 기존 확장 조건은 유지한다.
            || (scan.split_block_start.is_none()
                && height <= scan.consumed + budget.header_overhead + 0.5)
        {
            return None;
        }
        // Content ownership is already final. The authenticated object box
        // also owns its unused band; preserve the selected row minimum rather
        // than inferring another row or shortening an accepted line advance.
        let mut blank_band_limit = None;
        let (before_last, selected_last) = if let Some(block_start) = scan.split_block_start {
            self.stored_complete_block_prefix(input, scan, block_start, height)?
        } else {
            let row = scan.end_row - 1;
            let selected_last = if scan.split_end_cut.is_empty() && scan.split_end_limit <= 0.0 {
                scan.end_row_height_override
                    .unwrap_or(*input.prepared.whole_row_fit_heights.get(row)?)
            } else {
                // 미완료 내용 컷도 독립적으로 인증한 첫 물리 상자의 빈 띠를 소유한다.
                // 실제 일반 행 소유자와 저장 경계를 확인하고, 스캔이 선택한
                // 유닛을 늘리지 않은 채 같은 행 상자의 물리 점유만 확장한다.
                let table = input.source.row_geometry_table;
                let engine = &input.prepared.layout_engine;
                let styles = input.source.styles;
                let nested_frame = engine
                    .stored_nested_parent_opening_frame(
                        table,
                        row,
                        &scan.split_end_cut,
                        &input.source.measured_table.row_heights,
                        styles,
                    )
                    .is_some_and(|frame| {
                        (frame.height - height).abs() <= hwpunit_to_px(2, self.dpi)
                    });
                // 되감김이 없는 개체 칸은 남은 띠가 다음 글줄보다 얇을 때만 같은 상자를 쓴다
                // (문서 이슈 #837 58쪽: 띠 19.1px < 다음 줄 26.1px).
                if !nested_frame {
                    blank_band_limit = engine.row_cut_next_line_height_without_reset(
                        table,
                        row,
                        &scan.split_end_cut,
                        styles,
                    );
                }
                let closes_before_next_line = blank_band_limit.is_some();
                if scan.split_end_limit <= 0.0
                    || scan.split_end_cut.is_empty()
                    || !(nested_frame
                        || closes_before_next_line
                        || engine.row_has_original_plain_text_owners(
                            table,
                            row,
                            &scan.split_end_cut,
                        )
                        || engine.row_cut_has_original_plain_text_owners(
                            table,
                            row,
                            &scan.split_end_cut,
                            styles,
                        ))
                    || !(nested_frame
                        || closes_before_next_line
                        || engine.row_cut_ends_at_original_plain_text_reset(
                            table,
                            row,
                            &[],
                            &scan.split_end_cut,
                            styles,
                        )
                        || engine.row_cut_ends_at_saved_zero_origin_frame(
                            table,
                            row,
                            &[],
                            &scan.split_end_cut,
                            styles,
                        )
                        || engine.row_cut_ends_at_native_saved_page_frame(
                            table,
                            row,
                            &[],
                            &scan.split_end_cut,
                            styles,
                        ))
                {
                    return None;
                }
                scan.end_row_height_override.unwrap_or(scan.split_end_limit)
            };
            let before_last = if !scan.split_end_cut.is_empty() {
                let engine = &input.prepared.layout_engine;
                let table = input.source.row_geometry_table;
                if !(0..row)
                    .all(|owner| engine.whole_fragment_row_uses_measured_height(table, owner))
                {
                    return None;
                }
                // 앞의 완전 행은 측정과 paint가 함께 쓰는 실제 물리 상자다.
                // 내용 스캔에 들어간 줄 전진/패딩을 이 상자에 다시 합산하지 않는다.
                let measured = input.source.measured_table;
                measured.row_heights.get(..row)?.iter().sum::<f64>()
                    + measured.cell_spacing * row as f64
            } else {
                scan.consumed - selected_last
            };
            (before_last, selected_last)
        };
        // 첫 조각의 개체 상자에는 표 바깥 셀 간격도 포함된다.
        // 마지막 행 상자에는 행 사이 간격만 이미 반영한 앞 행을 빼고,
        // 바깥 간격을 다시 배정하지 않는다.
        let outer = hwpunit_to_px(input.source.table.outer_cell_spacing_hu(), self.dpi);
        let last_height = height - budget.header_overhead - before_last - outer;
        let band_is_closed = blank_band_limit
            .is_none_or(|next_line| height - budget.header_overhead - scan.consumed < next_line);
        (before_last >= 0.0 && last_height >= selected_last && band_is_closed)
            .then_some((height, last_height))
    }

    fn stored_complete_block_prefix(
        &self,
        input: FragmentInput<'_>,
        scan: &BlockTableRowScan,
        block_start: usize,
        height: f64,
    ) -> Option<(f64, f64)> {
        let table = input.source.row_geometry_table;
        let styles = input.source.styles;
        let engine = &input.prepared.layout_engine;
        let measured = input.source.measured_table;
        let (first, end, _) = measured.row_block_for(block_start);
        if first != block_start || scan.end_row <= first || scan.end_row > end {
            return None;
        }
        let source_height = engine.stored_block_opening_frame_height(
            table,
            input.source.paragraph,
            scan.end_row,
            &scan.split_end_cut,
            styles,
        )?;
        if height != source_height {
            return None;
        }
        // A block cut can encode a complete physical row without an empty
        // vector. Verify the exact measured-row owner used by paint; the unit
        // walk's consumed height alone does not include this row's blank band.
        let last = scan.end_row - 1;
        if !(0..last).all(|row| {
            if row < first {
                engine.whole_fragment_row_uses_measured_height(table, row)
            } else {
                engine.row_block_cut_uses_measured_height(
                    table,
                    (first, end),
                    row,
                    &[],
                    &scan.split_end_cut,
                    styles,
                )
            }
        }) {
            return None;
        }
        let before = measured.row_heights.get(..last)?.iter().sum::<f64>()
            + measured.cell_spacing * last as f64;
        let selected = if engine.row_block_cut_uses_measured_height(
            table,
            (first, end),
            last,
            &[],
            &scan.split_end_cut,
            styles,
        ) {
            scan.end_row_height_override
                .unwrap_or(*measured.row_heights.get(last)?)
        } else {
            // 끝 행이 부분 내용이면 실제 저장 재시작 컷만 그 첫 상자를 소유한다.
            // 뒤쪽 내용을 다시 예약하지 않고 같은 선택 유닛의 요구 높이를 하한으로 쓴다.
            if !engine.row_block_cut_closes_original_text_frame(
                table,
                (first, end),
                scan.end_row,
                &[],
                &scan.split_end_cut,
                styles,
            ) {
                return None;
            }
            let content = engine.row_block_cut_row_content_height(
                table,
                first,
                end,
                last,
                &[],
                &scan.split_end_cut,
                styles,
            );
            scan.end_row_height_override.unwrap_or(content).max(content)
        };
        Some((before, selected))
    }

    pub(super) fn stored_partial_fragment_height(
        &self,
        st: &TypesetState,
        input: FragmentInput<'_>,
        saved_frame: Option<(f64, f64)>,
        declared_height_is_credible: bool,
        available: f64,
    ) -> Option<StoredPartialFragment> {
        let source = input.source;
        if !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            || source.paragraph.stored_text_partition_is_dirty()
            || source.paragraph.cell_format_vpos_dirty
            || !input
                .prepared
                .layout_engine
                .stored_row_boxes_exceed_first_frame(source.row_geometry_table)
        {
            return None;
        }
        // The existing saved-frame producer authenticates the host origin and
        // available body space. The raw row lower bound independently proves
        // this object box is only a fragment. Its units still need a real cut.
        let outer = hwpunit_to_px(source.table.outer_cell_spacing_hu(), self.dpi);
        // 저장 상자는 바깥 간격을 포함하고 `available`은 이미 그 간격을 뺀
        // 행 예산이다. 같은 단위로 제한한 뒤 전체 조각 상자를 복원한다.
        let row_capacity = (saved_frame?.0 - outer).max(0.0).min(available);
        if st.profile.session_edited()
            && self.render_normalization.frame_prefix_reflowed(
                source.row_geometry_table,
                &input.prepared.cut_row_heights,
                input.prepared.cell_spacing,
                row_capacity,
            )
        {
            return None;
        }
        let height = row_capacity + outer;
        let mut before = 0.0;
        let mut complete_last_row = None;
        let mut carried_band_row = None;
        for (row, row_height) in input.prepared.cut_row_heights.iter().enumerate() {
            if row > 0 {
                before += input.prepared.cell_spacing;
            }
            if before + row_height > row_capacity {
                let remaining = row_capacity - before;
                // A declared row can include unused space. All of its units
                // may fit in the source remainder even when that box does not.
                // The complete-row minimum covers owners starting in this row.
                // A spanning owner can still owe units when its span ends here;
                // absence of a span after the cut does not prove completion.
                let active: Vec<_> = source
                    .row_geometry_table
                    .cells
                    .iter()
                    .filter(|cell| {
                        usize::from(cell.row) <= row
                            && row < usize::from(cell.row) + usize::from(cell.row_span)
                    })
                    .collect();
                let ordinary_owners = !active.is_empty()
                    && active
                        .iter()
                        .all(|cell| usize::from(cell.row) == row && cell.row_span == 1);
                // A Top-aligned plain row still owns its declared blank tail.
                // Keep its original box so the normal RowCut can carry that
                // space after all content is consumed. Pictures and aligned
                // source boxes retain their complete measured-frame contract.
                let ordinary_blank_tail = ordinary_owners
                    && crate::renderer::typeset::table::scan::row::ordinary_band_row_shape(
                        source.row_geometry_table,
                        row,
                        *row_height,
                        self.dpi,
                    )
                    && active
                        .iter()
                        .all(|cell| cell.vertical_align == crate::model::table::VerticalAlign::Top);
                let complete_owners = if ordinary_owners {
                    !ordinary_blank_tail
                } else {
                    !active.is_empty()
                        && input
                            .prepared
                            .layout_engine
                            .stored_complete_source_row_content_fits(
                                source.row_geometry_table,
                                row,
                                input.start.cursor_row,
                                &input.prepared.cut_row_heights,
                                remaining,
                                source.styles,
                            )
                };
                let content = input
                    .prepared
                    .layout_engine
                    .row_complete_cut_content_height(source.row_geometry_table, row, source.styles);
                // 저장 HU에서 정확히 닫히는 상자도 내용+안여백과 앞 행 차감의
                // f64 합산 순서가 다르면 끝자리만 초과할 수 있다. 실제 공간
                // 초과를 수용하지 않고, 같은 프레임 산술의 roundoff만 구분한다.
                let roundoff = f64::EPSILON
                    * (content.abs() + height.abs() + before.abs()).max(1.0)
                    * (row + active.len() + 3) as f64;
                let fits = content <= remaining
                    || (content.is_finite()
                        && remaining.is_finite()
                        && content - remaining <= roundoff);
                // 완전 행의 압축에는 기존 행 경계의 신뢰 근거를 유지한다.
                // 행 내부 조각의 엄격한 상한은 저장 앵커/본문 예산에서 인증하고,
                // 빈 띠의 소유는 스캔 뒤 실제 원본 부분 컷에서 따로 확인한다.
                // 내용이 들어도 한/글이 이 행의 남은 빈 띠를 다음 쪽 첫머리로 넘겼다는 저장
                // 근거가 있으면 행을 프레임 안에서 완료하지 않는다 — 되감긴 후속 문단의
                // 원점이 «남은 띠 + 뒤 행들 + 표 바깥 여백»과 같다(1480000-201900698 표 14
                // pi=275: 23.04 + 45.36 + 7.55 = 75.95px = 후속 vpos 5696 HU).
                let carried_band_recorded = stored_successor_records_carried_row_band(
                    source.paragraphs_all,
                    source.para_index,
                    source.row_geometry_table,
                    &input.prepared.cut_row_heights,
                    input.prepared.cell_spacing,
                    row,
                    *row_height - remaining,
                    self.dpi,
                );
                if declared_height_is_credible && complete_owners && fits {
                    if carried_band_recorded {
                        carried_band_row = Some(row);
                    } else {
                        complete_last_row = Some((row, remaining));
                    }
                }
                break;
            }
            before += row_height;
        }
        Some(StoredPartialFragment {
            height,
            complete_last_row,
            carried_band_row,
        })
    }
}

/// 표 문단 뒤 문단의 첫 저장 줄이 «`row` 의 남은 물리 띠(`band`)를 다음 쪽 첫머리로 넘긴
/// 배치»의 끝 원점과 같은가. 그 원점 = 띠 + `row` 뒤 행들 + 행 간격 + 표 바깥 위·아래 여백.
/// 남은 행이 다음 쪽 안에서 끝나는 표에서만 원점이 그 배치를 직접 증언한다.
#[allow(clippy::too_many_arguments)]
fn stored_successor_records_carried_row_band(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_idx: usize,
    table: &crate::model::table::Table,
    row_heights: &[f64],
    cell_spacing: f64,
    row: usize,
    band: f64,
    dpi: f64,
) -> bool {
    if band <= 0.5 || row + 1 > row_heights.len() {
        return false;
    }
    let Some(origin) = stored_successor_origin(paragraphs, para_idx, dpi) else {
        return false;
    };
    let tail_rows = row_heights.len() - (row + 1);
    let tail = row_heights[row + 1..].iter().sum::<f64>() + cell_spacing * tail_rows as f64;
    let margins = hwpunit_to_px(
        i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
        dpi,
    );
    (origin - (band + tail + margins)).abs() <= 0.5
}

/// 표 문단 뒤 문단의 첫 저장 줄 원점(px). 편집되었거나 합성된 줄은 근거가 아니다.
fn stored_successor_origin(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_idx: usize,
    dpi: f64,
) -> Option<f64> {
    let next = paragraphs.get(para_idx + 1)?;
    if next.stored_text_partition_is_dirty() || next.cell_format_vpos_dirty {
        return None;
    }
    next.line_segs
        .first()
        .filter(|line| !is_synthetic_line_seg(line))
        .map(|line| hwpunit_to_px(line.vertical_pos, dpi))
}

/// 표 뒤 문단의 저장 원점이 «되풀이한 머리행 + `row` 부터 끝까지의 온전한 행 + 바깥 위·아래
/// 여백»과 같으면 한/글은 마지막 조각을 `row` 에서 시작했다. 첫 행이면 표가 한 쪽에 든
/// 배치라 제외한다.
fn stored_successor_last_fragment_row(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_idx: usize,
    table: &crate::model::table::Table,
    row_heights: &[f64],
    header_overhead: f64,
    cell_spacing: f64,
    dpi: f64,
) -> Option<usize> {
    let origin = stored_successor_origin(paragraphs, para_idx, dpi)?;
    let around = header_overhead
        + hwpunit_to_px(
            i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
            dpi,
        );
    let mut tail = 0.0;
    for row in (1..row_heights.len()).rev() {
        tail += row_heights[row];
        if (origin - (tail + around)).abs() <= 0.5 {
            return Some(row);
        }
        if tail + around > origin {
            return None;
        }
        tail += cell_spacing;
    }
    None
}

/// 이어받은 조각이 행을 담는 자리. 닫는 선까지와 본문 아래까지를 따로 잰다.
pub(super) struct FragmentRooms {
    /// 이 조각의 닫는 선까지.
    pub(super) closing: f64,
    /// 뒤 쪽을 통째로 쓰는 조각의 닫는 선까지.
    pub(super) page_closing: f64,
    /// 닫는 선에서 본문 아래(바깥 아래 여백 위)까지.
    pub(super) inset: f64,
}

/// 저장 원점이 증언하는 마지막 조각에서 거슬러, 이 조각을 닫아야 하는 행.
///
/// 닫는 선에 닿는 행을 다음 쪽으로 넘기며 온전한 행을 채워 가면 마지막 조각이 저장본과 같은
/// 행에서 시작하고, 그 행들을 본문 아래까지 받아서는 그렇지 않을 때만 답한다. 두 셈이 같은
/// 행에 이르면 저장 원점은 이 조각의 끝을 가리지 못한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn stored_successor_fragment_closing_row(
    paragraphs: &[crate::model::paragraph::Paragraph],
    para_idx: usize,
    table: &crate::model::table::Table,
    row_heights: &[f64],
    cursor_row: usize,
    rooms: FragmentRooms,
    header_overhead: f64,
    cell_spacing: f64,
    dpi: f64,
) -> Option<usize> {
    let last = stored_successor_last_fragment_row(
        paragraphs,
        para_idx,
        table,
        row_heights,
        header_overhead,
        cell_spacing,
        dpi,
    )?;
    // 조각을 차례로 채워 `last` 이상에서 시작하는 첫 조각까지 간다. (이 조각의 끝, 그 시작 행)
    let fill = |limit: &dyn Fn(f64) -> f64| -> Option<(usize, usize)> {
        let (mut start, mut first_end) = (cursor_row, None);
        while start < last {
            let room = limit(if first_end.is_none() {
                rooms.closing
            } else {
                rooms.page_closing
            });
            let (mut end, mut used) = (start, 0.0);
            while let Some(height) = row_heights.get(end) {
                let gap = if end > start { cell_spacing } else { 0.0 };
                if used + gap + height >= room {
                    break;
                }
                used += gap + height;
                end += 1;
            }
            if end == start {
                return None;
            }
            first_end.get_or_insert(end);
            start = end;
        }
        first_end.map(|end| (end, start))
    };
    let (closed, reached) = fill(&|room| room - 0.05)?;
    let (_, overfilled) = fill(&|room| room + rooms.inset + 0.05)?;
    (reached == last && overfilled != last).then_some(closed)
}
