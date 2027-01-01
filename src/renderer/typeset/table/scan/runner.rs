//! 표 도메인 조정. 기존 평가·상태 쓰기 순서를 보존한다.

use crate::renderer::typeset::{
    table, BlockRowScanVars, BlockTableRowScan, MeasuredTable, ResolvedStyleSet, TypesetEngine,
    TypesetState, MIN_TOP_KEEP_PX,
};

#[derive(Clone, Copy)]
struct ScanInput<'a> {
    st: &'a TypesetState,
    layout_engine: &'a crate::renderer::layout::LayoutEngine,
    mt: &'a MeasuredTable,
    table: &'a crate::model::table::Table,
    styles: &'a ResolvedStyleSet,
    cut_row_h: &'a [f64],
    whole_row_fit_h: &'a [f64],
    opening_source_frames: &'a [f64],
    rowspan_touched: &'a [bool],
    splittable_rows: &'a [bool],
    start_cut: &'a [usize],
    straddle_page_bands: &'a [crate::renderer::pagination::StraddleCellCarry],
    v: BlockRowScanVars,
    table_storage_declares_splits: bool,
}

struct ScanProgress {
    r: usize,
    scan: BlockTableRowScan,
    bleed_absorbed_row_height: Option<f64>,
}

struct ScanStep {
    progress: ScanProgress,
    keep_scanning: bool,
}

mod block_step;
mod row_step;

impl TypesetEngine {
    /// [Task #2085] 표 분할점 행-스캔: cursor_row 부터 이번 조각(가용 높이
    /// avail_for_rows)에 들어가는 행/블록/셀-컷을 결정한다. 원본 무변경 통이동 —
    /// landscape/rowbreak 허용치의 소스분기(is_hwpx_source)는 caller 에 잔류.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn scan_block_table_split_rows(
        &self,
        st: &TypesetState,
        layout_engine: &crate::renderer::layout::LayoutEngine,
        mt: &MeasuredTable,
        table: &crate::model::table::Table,
        styles: &ResolvedStyleSet,
        cut_row_h: &[f64],
        whole_row_fit_h: &[f64],
        source_row_heights: &[f64],
        rowspan_touched: &[bool],
        splittable_rows: &[bool],
        table_storage_declares_splits: bool,
        start_cut: &[usize],
        straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
        v: BlockRowScanVars,
        scan: BlockTableRowScan,
    ) -> BlockTableRowScan {
        // Scan-local facts: compute each unchanged source frame once, rather
        // than recertifying every cell for each ordinary row.
        let mut opening_source_frames = vec![0.0_f64; v.row_count];
        for cell in layout_engine.spanning_cells(table) {
            if let (Some(slot), Some(height)) = (
                opening_source_frames.get_mut(usize::from(cell.row)),
                layout_engine.stored_initial_plain_text_frame_height(cell, table, styles),
            ) {
                *slot = slot.max(height);
            }
        }
        let input = ScanInput {
            st,
            layout_engine,
            mt,
            table,
            styles,
            cut_row_h,
            whole_row_fit_h,
            opening_source_frames: &opening_source_frames,
            rowspan_touched,
            splittable_rows,
            start_cut,
            straddle_page_bands,
            v,
            table_storage_declares_splits,
        };
        let mut progress = ScanProgress {
            r: v.cursor_row,
            scan,
            bleed_absorbed_row_height: None,
        };
        let source_span_reservation = start_cut.is_empty() && v.start_row_height_override.is_none();
        let fresh_row_budget = if st.current_items.is_empty() && st.current_height == 0.0 {
            // A fresh column already includes its note and zone constraints.
            v.avail_for_rows
        } else {
            (st.base_available_height() - v.header_overhead).max(0.0)
        };
        let stored_opening_row_end = (v.cursor_row == 0
            && start_cut.is_empty()
            && v.start_row_height_override.is_none()
            && st.profile.hwp5_stored_pagination_layout()
            && !st.profile.session_edited()
            && !st.current_endnote_flow)
            .then(|| stored_opening_fragment_row_end(table))
            .flatten()
            // 개체 높이는 한/글이 저장할 때의 첫 조각 상자다. 표가 그 자리를 떠나 다른 쪽에서
            // 시작하면(07362 261쪽: 표 3-Ⅱ-4 는 저장 때 앞 표 뒤 쪽 아래에서 시작, 인쇄는 새 쪽
            // 맨 위) 그 상자는 이 쪽의 분할 근거가 아니다. 지금 예산이 그 경계 바로 다음 행까지만
            // 담을 때(저장 분할과 같은 자리)에만 경계를 쓴다.
            // 기준 줄을 앞 쪽에 두고 새 쪽으로 넘어온 표도 저장된 자리를 떠났다(문서 #592 26쪽).
            .filter(|&end| {
                if v.carried_from_previous_page {
                    return false;
                }
                let prefix: f64 = source_row_heights.iter().take(end).sum();
                source_row_heights
                    .get(end)
                    .is_some_and(|&next| v.avail_for_rows < prefix + 2.0 * next)
            });
        if v.carried_from_previous_page {
            // 저장 때와 다른 쪽에서 시작한 표다. 뒤 문단의 저장 쪽 끝도 옛 배치의 것이므로 실제 남은
            // 높이로 줄을 가른다(문서 #592 27쪽: 표 뒤 셋째 줄까지 이 쪽에 남는다).
            st.set_flow_shifted_from_stored_pages(true);
        }
        while progress.r < v.row_count {
            let r = progress.r;
            // 한/글이 저장한 개체 높이가 앞 행들의 합과 정확히 같으면 그 행 경계가 첫 조각의
            // 끝이다. 쪽 여유가 더 있어도 다음 행은 이어진 조각에서 시작한다. 미주 흐름은
            // 미주 설정에 따라 다시 쌓이므로 저장 당시 조각 높이를 쓰지 않는다(미주 사이
            // 간격만 바꾼 표본 13쪽: 개체 높이 = 0행이지만 한/글 Print 첫 단은 0~1행).
            if stored_opening_row_end.is_some_and(|end| r >= end) {
                break;
            }
            // 용량으로 저장 프레임 중간을 자른 이어받기는 원본 마지막 조각의
            // 원점이 아니다. 원본 suffix 경계를 다시 강제하면 짧은 중간 쪽을
            // 만들고 뒤의 표·본문을 한 쪽씩 민다. 인증된 원점에서만 적용한다.
            if !v.source_frame_origin_unverified
                && v.source_terminal_suffix_start
                    .is_some_and(|start| v.cursor_row < start && r >= start)
            {
                break;
            }
            let cs_before = if r > v.cursor_row { v.cs } else { 0.0 };
            if source_span_reservation {
                if let Some(minimum) = layout_engine.stored_span_fragment_minimum(
                    table,
                    v.cursor_row,
                    r + 1,
                    source_row_heights,
                    fresh_row_budget,
                    None,
                    MIN_TOP_KEEP_PX,
                ) {
                    if minimum > v.avail_for_rows {
                        if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                            eprintln!(
                                "DIAG_SCAN SOURCE_SPAN_DEFER r={r} minimum={minimum:.3} avail={:.3}",
                                v.avail_for_rows
                            );
                        }
                        break;
                    }
                }
            }
            // 앞 쪽에서 상자를 닫은 병합 행 묶음은 되감긴 빈 줄 상자만 남긴다. 묶음 컷을 행 컷으로
            // 읽으면 이미 차지한 행 높이를 다시 세어 뒤 행을 다음 쪽으로 민다(문서 이슈 #347 17쪽).
            if r == v.cursor_row && v.start_cut_is_block {
                let (b_start, b_end, _) = mt.row_block_for(r);
                if let Some(height) = (b_start == r && b_end - b_start > 1)
                    .then(|| {
                        layout_engine.carried_block_closing_reset_height(
                            table,
                            (b_start, b_end),
                            start_cut,
                            styles,
                        )
                    })
                    .flatten()
                    .filter(|height| progress.scan.consumed + height <= v.avail_for_rows)
                {
                    progress.scan.consumed += height;
                    progress.r = b_end;
                    progress.scan.end_row = b_end;
                    continue;
                }
            }
            // 넘겨받은 물리 잔여도 현재 예산에 들어갈 때만 통째로 수용한다.
            // 더 큰 잔여는 일반 컷 스캔에서 내용과 함께 여러 조각으로 나눈다.
            if r == v.cursor_row {
                if let Some(height) = v.start_row_height_override.filter(|height| {
                    !layout_engine.row_uses_reflow_physical_frame(table, r)
                        && layout_engine.row_cut_units_exhausted(table, r, start_cut, styles)
                        && progress.scan.consumed + height <= v.avail_for_rows
                }) {
                    progress.scan.consumed += height;
                    progress.scan.accepted_end_row_box = Some((r, height));
                    progress.scan.accepted_start_row_box = Some((r, height));
                    progress.r += 1;
                    progress.scan.end_row = progress.r;
                    continue;
                }
            }
            let block_query = table::scan::RowBlockQuery {
                layout_engine,
                mt,
                table,
                styles,
                cut_row_h,
                rowspan_touched,
                cs: v.cs,
                carried_row_box: v
                    .start_cut_is_block
                    .then_some(v.start_row_height_override)
                    .flatten()
                    .map(|height| (v.cursor_row, height)),
                straddle_page_bands,
            };
            let block = block_query.candidate(r);
            // 이월 게이트(`prepare`)가 확정한 첫 조각의 0행 컷을 그대로 소비한다.
            // 표 중간의 묶음과 잔여에 통째로 드는 묶음은 기존 보호를 그대로 둔다.
            let protected_block_cuts_after_first_row = v.opening_block_cuts_after_first_row
                && r == 0
                && block.b_start == r
                && block.protected
                && !block.rowbreak_rowspan_block;
            let step = if (block.protected || block.rowbreak_rowspan_block)
                && block.b_start == r
                && !protected_block_cuts_after_first_row
            {
                self.scan_rowspan_block_step(input, progress, block, cs_before)
            } else {
                self.scan_ordinary_row_step(input, progress, cs_before)
            };
            progress = step.progress;
            if !step.keep_scanning {
                break;
            }
        }
        // Choose the physical fragment once, after its row/unit ownership is
        // known. Extra occupancy belongs to its last row, not every candidate.
        if source_span_reservation
            && progress.scan.end_row > v.cursor_row
            && progress.scan.split_end_cut.is_empty()
            && progress.scan.split_end_limit <= 0.0
            && progress.scan.split_block_start.is_none()
        {
            if let Some(minimum) = layout_engine.stored_span_fragment_minimum(
                table,
                v.cursor_row,
                progress.scan.end_row,
                source_row_heights,
                fresh_row_budget,
                Some(v.avail_for_rows),
                MIN_TOP_KEEP_PX,
            ) {
                let last = progress.scan.end_row - 1;
                let height = progress
                    .scan
                    .end_row_height_override
                    .unwrap_or(source_row_heights[last]);
                let physical = source_row_heights[v.cursor_row..progress.scan.end_row]
                    .iter()
                    .sum::<f64>()
                    + v.cs * (progress.scan.end_row - v.cursor_row).saturating_sub(1) as f64
                    + height
                    - source_row_heights[last];
                // An override also changes saved-frame selection. Its presence
                // must not be created by floating-point summation noise alone.
                let roundoff = f64::EPSILON
                    * (minimum.abs() + physical.abs()).max(1.0)
                    * (progress.scan.end_row - v.cursor_row + 2) as f64;
                // 상자는 예약이 실제로 늘어난 만큼만 키운다. 저장 행 높이 합(`physical`)이 스캔이
                // 수용한 행 상자 합보다 작으면, 그 차이로 끝 행을 키우는 순간 그린 조각이 예약보다
                // 커져 쪽 아래를 넘는다(1342000 구역 28 표 42..62행: 4.64px).
                let grow = minimum - progress.scan.consumed;
                if minimum - physical > roundoff && grow > roundoff && minimum <= v.avail_for_rows {
                    progress.scan.end_row_height_override = Some(height + grow);
                    progress.scan.consumed = minimum;
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN SOURCE_SPAN_FRAME rows={}..{} physical={physical:.3} minimum={minimum:.3} last={:.3}",
                            v.cursor_row,
                            progress.scan.end_row,
                            progress.scan.end_row_height_override.unwrap_or(height)
                        );
                    }
                }
            }
        }
        progress.scan
    }
}

/// 나뉜 RowBreak 표의 첫 조각이 끝나는 행(배타). 한/글은 나뉜 표의 개체 높이(`sz.height`)에
/// 첫 조각 상자만 기록한다(07362 140쪽 표 Ⅲ-12: 머리행 3796 + 5행 × 1232 = 개체 높이
/// 9956HU, 한/글 2020 Print 첫 쪽 5행). 앞 행들의 저장 높이 합이 개체 높이와 정확히
/// 같고 그 경계가 마지막 행 앞일 때만 그 경계를 돌려준다. 행 높이는 병합하지 않은 칸의
/// 저장 높이로 정한다. 병합 칸·칸 간격·편집한 칸이 있으면 이 증거를 쓰지 않는다.
fn stored_opening_fragment_row_end(table: &crate::model::table::Table) -> Option<usize> {
    if table.common.treat_as_char
        || table.cell_spacing != 0
        || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        || table
            .cells
            .iter()
            .any(|cell| cell.dirty_flag || cell.row_span != 1)
    {
        return None;
    }
    let rows = usize::from(table.row_count);
    if rows < 2 {
        return None;
    }
    let object = i64::from(table.common.height);
    let mut heights = vec![0_i64; rows];
    for cell in &table.cells {
        let slot = heights.get_mut(usize::from(cell.row))?;
        *slot = (*slot).max(i64::from(cell.height));
    }
    if heights.iter().any(|&height| height <= 0) || heights.iter().sum::<i64>() <= object + 2 {
        return None;
    }
    let mut sum = 0_i64;
    for (row, height) in heights.iter().enumerate().take(rows - 1) {
        sum += height;
        if (sum - object).abs() <= 2 {
            return Some(row + 1);
        }
        if sum > object {
            return None;
        }
    }
    None
}
