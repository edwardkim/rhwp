//! 일반 행을 스캔한다. 조회는 쪽 상태를 보존하고 이 단계에서 스캔 결과를 갱신한다.

use crate::renderer::typeset::{
    controls, is_reparsed_single_column_cell_split_row, paragraph,
    row_has_stored_cross_paragraph_zero_reset, row_has_stored_same_vpos_split_signal,
    row_split_meets_min_top_keep, rowbreak_row_has_internal_saved_vpos_reset,
    rowbreak_table_has_internal_saved_vpos_reset, table, BlockRowScanVars, BlockTableRowScan,
    Control, TypesetEngine, MIN_TOP_KEEP_PX, TERMINAL_ROW_BOTTOM_SQUEEZE_MAX_REST_PX,
    TERMINAL_ROW_BOTTOM_SQUEEZE_MIN_HEADROOM_PX, TERMINAL_ROW_BOTTOM_SQUEEZE_TOLERANCE_PX,
};

use super::{ScanInput, ScanProgress, ScanStep};

impl TypesetEngine {
    pub(super) fn scan_ordinary_row_step(
        &self,
        input: ScanInput<'_>,
        progress: ScanProgress,
        cs_before: f64,
    ) -> ScanStep {
        let ScanInput {
            st,
            layout_engine,
            mt,
            table,
            styles,
            cut_row_h,
            whole_row_fit_h,
            opening_source_frames,
            rowspan_touched,
            splittable_rows,
            start_cut,
            straddle_page_bands,
            v,
            table_storage_declares_splits,
        } = input;
        let BlockRowScanVars {
            cursor_row,
            row_count,
            cs,
            can_intra_split,
            is_continuation,
            header_overhead,
            landscape_rowbreak_bleed,
            landscape_whole_row_tolerance,
            landscape_short_row_tolerance,
            landscape_short_row_max_height,
            strict_painted_bottom_fit,
            source_first_fragment_overflow_allowance,
            source_first_fragment_row_end,
            start_cut_is_block,
            start_row_height_override,
            ..
        } = v;
        let ScanProgress {
            mut r,
            scan,
            mut bleed_absorbed_row_height,
        } = progress;
        let BlockTableRowScan {
            source_frame_band,
            mut plain_cut_owns_blank_band,
            mut consumed,
            mut accepted_end_row_box,
            mut accepted_start_row_box,
            mut accepted_partial_row_box,
            mut end_row,
            mut split_block_start,
            mut split_end_cut,
            mut split_end_limit,
            mut split_end_reserved,
            split_block_physical_height,
            mut end_row_height_override,
        } = scan;
        let block_query = table::scan::RowBlockQuery {
            layout_engine,
            mt,
            table,
            styles,
            cut_row_h,
            rowspan_touched,
            cs,
            straddle_page_bands,
            carried_row_box: start_cut_is_block
                .then_some(start_row_height_override)
                .flatten()
                .map(|height| (cursor_row, height)),
        };
        let scan_start_row = r;
        let consumed_before_row = consumed;
        let reflow_minimum =
            layout_engine.reflow_row_physical_minimum(table, r, mt.row_heights[r], None, styles);
        let continuing_reflow_minimum =
            layout_engine.row_has_continuing_reflow_minimum(table, r, &mt.row_heights, 0.0, styles);
        let row_start = if r == cursor_row { start_cut } else { &[] };
        // 미래 문단의 자식 표가 현재 글줄 컷의 물리 최소 소유를 지우지 않는다.
        // 같은 물리 예산으로 실제 선택한 유닛만 분류하며 개체 viewport는 제외한다.
        let plain_reflow_line_units = layout_engine
            .row_has_plain_reflow_line_units(table, r, styles)
            || ((reflow_minimum.is_some() || continuing_reflow_minimum)
                && layout_engine.row_cut_has_plain_reflow_units(
                    table,
                    r,
                    row_start,
                    (v.blank_row_available_height() - consumed - cs_before).max(0.0),
                    styles,
                ));
        let physical_minimum_splittable =
            mt.allows_row_break_split() && reflow_minimum.is_some() && plain_reflow_line_units;
        let measured_splittable = splittable_rows[r];
        let row_units_splittable = measured_splittable || physical_minimum_splittable;
        let ordinary_row_can_split = !rowspan_touched[r]
            || (mt.allows_row_break_split() && can_intra_split && row_units_splittable);
        // 개체가 남은 행에서도 이번 물리 조각이 일반 글줄만 이어받으면
        // 개체 viewport를 열지 않는다. 해당 컷의 종료선을 글줄 선택 전에 정한다.
        let continued_text_band = is_continuation
            && row_start.iter().any(|&cut| cut > 0)
            && !layout_engine.row_has_plain_line_units(table, r, styles)
            && layout_engine.row_cut_has_plain_reflow_units(
                table,
                r,
                row_start,
                (v.blank_row_available_height() - consumed - cs_before).max(0.0),
                styles,
            );
        let owns_plain_row_frame = ordinary_row_can_split
            && (reflow_minimum.is_some() || continuing_reflow_minimum)
            && plain_reflow_line_units;
        // 현재 컷이 소유한 일반 글줄에 같은 물리 하단을 적용한다.
        // 개체 viewport의 독립 예약과 먼 다음 조각의 개체를 혼동하지 않는다.
        let plain_body_band = matches!(
            table.common.text_wrap,
            crate::model::shape::TextWrap::TopAndBottom
        ) && (layout_engine.row_has_plain_line_units(table, r, styles)
            || crate::renderer::typeset::is_reparsed_single_column_cell_split_row(table, r)
            // 글줄 뒤 간격은 쪽 경계 밖으로 흐를 수 있지만 중첩 표 상자에는 그런 몫이 없다.
            // 표 상자로 끝나는 첫 조각은 이 표의 물리 하단 안에서 닫힌다(07148 5쪽: 남은
            // 131.5px 에 132.6px 조각이 들지 않아 표 첫 행이 6쪽으로 간다).
            || (r == cursor_row
                && start_cut.is_empty()
                && !start_cut_is_block
                && crate::renderer::float_placement::native_single_cell_rowbreak_page_fragment(
                    self.profile.get().hwp5_stored_pagination_layout(),
                    table,
                )
                && layout_engine.first_fragment_ends_with_nested_table_box(
                    table,
                    (v.avail_for_rows - consumed - cs_before).max(0.0),
                    styles,
                )));
        // 재조판한 단일 칸에서 자식 행을 나누면 외부 표가 여는
        // 비끝 조각의 하단 안에서 자식의 마지막 글줄까지 수용해야 한다.
        let nested_frame = crate::renderer::float_placement::native_single_cell_rowbreak_page_fragment(
                self.profile.get().hwp5_stored_pagination_layout(), table)
            && layout_engine.row_uses_reflow_physical_frame(table, r)
            && table.cells.iter().any(|cell| cell.paragraphs.iter().any(|p|
                p.controls.iter().any(|c| matches!(c, Control::Table(child) if !child.common.treat_as_char && child.row_count > 1 && child.layout_page_break() == crate::model::table::TablePageBreak::RowBreak))));
        let avail_for_rows = v.plain_row_available_height(
            owns_plain_row_frame
                || (ordinary_row_can_split
                    && (continued_text_band
                        || nested_frame
                        || layout_engine.continues_nested_row_frame(table, r, row_start, styles))),
            plain_body_band,
        );
        if avail_for_rows < v.avail_for_rows && std::env::var("RHWP_DIAG_SCAN").is_ok() {
            eprintln!(
                "DIAG_SCAN PLAIN_BODY_BUDGET r={} splittable={} legacy={:.6} physical={:.6}",
                r, ordinary_row_can_split, v.avail_for_rows, avail_for_rows
            );
        }
        let keep_scanning = (|| {
            // rowspan 셀이 걸친 행 — 기본은 MeasuredTable 높이로 통째 배치한다.
            //
            // 다만 RowBreak 표의 큰 rowspan 블록 안에 있는 일반 내용 행은 한컴처럼
            // 해당 행의 row_span==1 셀을 기준으로 내부 분할을 허용한다. 작은 보호
            // 블록은 위의 block path 에서 이미 처리되며, 여기서는 block path 대상이
            // 아닌 큰 블록의 과도한 이월만 줄인다.
            let row_query = table::scan::row::RowScanQuery {
                rows: &block_query,
                measured_splittable,
                r,
                cursor_row,
                start_cut,
                start_cut_is_block,
                start_row_height_override,
            };
            let opening_available = (avail_for_rows - consumed - cs_before).max(0.0);
            let opening_frame = opening_source_frames.get(r).copied().unwrap_or(0.0);
            if r > cursor_row
                && opening_frame > opening_available
                && opening_frame <= st.base_available_height() - header_overhead
            {
                // The ordinary row box cannot substitute for the opening
                // stored paragraph frame of another cell. Later paragraphs
                // and natural source-frame rewinds remain splittable.
                end_row = r;
                return false;
            }
            let rowbreak_rowspan_row_splittable =
                mt.allows_row_break_split() && can_intra_split && row_units_splittable;
            if rowspan_touched[r] && !rowbreak_rowspan_row_splittable {
                // 실제로 수용한 앞 행들의 높이(consumed)를 사용한다. 이전 행의
                // 증분까지 포함하며, 늘린 높이가 안 맞으면 원래 높이로 되돌리지 않는다.
                // 이어받는 시작 행은 앞 조각이 이미 그린 몫을 뺀 높이다 — 시작 컷 뒤 남은
                // 내용과 앞 조각이 넘긴 물리 꼬리 중 큰 쪽(`whole_row_height`). 행 전체
                // 높이로 세면 앞 쪽에서 그린 rowspan 띠가 이 쪽에서 한 번 더 들어간다
                // (1342000 30쪽: 11행 꼬리 8.5px 대신 60.4px, 정본보다 세 줄 일찍 끊김).
                let base = if r == cursor_row {
                    // 일반 컷 슬롯이 없는 병합 행도 전달된 물리 잔여를 소비한다.
                    // 컷과 override가 없으면 종전 atomic 행 높이를 그대로 쓴다.
                    row_query.whole_row_height(start_cut, cut_row_h)
                } else {
                    cut_row_h[r]
                };
                let h = row_query.required_height(base, consumed, cs_before);
                let required = consumed + cs_before + h;
                // 블록 스캔과 같은 물리 상자를 행별로 더해도 합산 순서의 끝자리 오차가
                // 생긴다. HU/px 여유를 더하지 않고 누적 연산 규모의 f64 오차만 구분한다.
                let roundoff = f64::EPSILON
                    * (required.abs() + avail_for_rows.abs()).max(1.0)
                    * (r - cursor_row + 3) as f64;
                let fits = required <= avail_for_rows
                    || (required.is_finite()
                        && avail_for_rows.is_finite()
                        && required - avail_for_rows <= roundoff);
                // 이월 게이트가 첫 rowspan 묶음을 0행 뒤에서 자르기로 정했고 0행 칸들의
                // 내용과 안 여백이 남은 공간에 들면, 0행은 선언이 넘쳐도 쪽 바닥에서 닫힌다
                // (#8105 행 수용 규칙과 같은 계약). 걸친 병합 칸의 남은 선언은 다음 조각이
                // 잇는다(한/글 2020: HPV 코호트 보고서 18쪽 9×9 표 0행 2500HU 가 2229HU 로
                // 닫히고, 19쪽 첫 행은 병합 칸 5000HU 의 나머지 2771HU 다).
                let opening_rest = (avail_for_rows - consumed - cs_before).max(0.0);
                if !fits
                    && r == 0
                    && r == cursor_row
                    && v.opening_block_cuts_after_first_row
                    && mt.row_cells_content_fit(r, opening_rest)
                {
                    consumed += cs_before + opening_rest;
                    r += 1;
                    end_row = r;
                    end_row_height_override = Some(opening_rest);
                    return true;
                }
                // 같은 행의 일반 칸을 다 썼더라도 병합 칸에는 여러 쪽의 글줄이 남을 수 있다.
                // 한 줄 이상 전진하는 경우에만 일반 칸의 완료 컷을 유지한 채 다시 나눈다.
                if !fits
                    && r == cursor_row
                    && is_continuation
                    && mt.allows_row_break_split()
                    && can_intra_split
                    && !start_cut_is_block
                    && !start_cut.is_empty()
                {
                    if let Some(band) = layout_engine.carried_span_line_band(
                        table,
                        r,
                        start_cut,
                        start_row_height_override,
                        &mt.row_heights,
                        straddle_page_bands,
                        opening_rest,
                        styles,
                    ) {
                        consumed += cs_before + band;
                        end_row = r + 1;
                        end_row_height_override = Some(band);
                        split_end_cut = start_cut.to_vec();
                        split_end_limit = band;
                        return false;
                    }
                }
                if r == cursor_row || fits {
                    consumed += cs_before + h;
                    r += 1;
                    end_row = r;
                    return true;
                }
                // [#3820 Stage 76] 이전 행에서 시작한 rowspan이 닿는 짧은
                // RowBreak 행은 실제 텍스트 한 줄이 현재 쪽의 잔여에 이미 모두
                // 들어가도, 선언 높이만 커서 통째로 다음 쪽으로 밀릴 수 있다.
                // 이 경우 한컴은 마지막 행 밴드를 남은 물리 높이로 끝내고 다음
                // 행부터 재개한다(76076 p35→p36 `주요내용`). 일반 rowspan 행을
                // 전역으로 분할하지 않고, prior-span + 비중첩 + 내용 완전 소비
                // 조건에서만 렌더 높이 상한을 carry 한다.
                let table::scan::row::RowBandShape {
                    has_prior_rowspan_cover,
                    row_has_nested,
                } = row_query.band_shape();
                let rest = (avail_for_rows - consumed - cs_before).max(0.0);
                let row_start_cut: &[usize] = if r == cursor_row { start_cut } else { &[] };
                if start_cut.is_empty() && start_row_height_override.is_none() {
                    if let Some(height) = layout_engine.stored_complete_terminal_row_frame(
                        table,
                        r,
                        cursor_row,
                        whole_row_fit_h,
                        rest,
                        styles,
                    ) {
                        consumed += cs_before + height;
                        r += 1;
                        end_row = r;
                        end_row_height_override = Some(height);
                        return true;
                    }
                }
                if mt.allows_row_break_split()
                    && can_intra_split
                    && r > cursor_row
                    && has_prior_rowspan_cover
                    && !row_has_nested
                    && rest > 0.0
                {
                    let table::scan::row::RowBandProbe {
                        probe,
                        visible_height,
                    } = row_query.probe_band(row_start_cut, rest);
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                        "DIAG_SCAN RSPAN_BAND? r={} h={:.1} rest={:.1} visible={:.1} fully={} nested={}",
                        r, h, rest, visible_height, probe.fully_consumed, row_has_nested
                    );
                    }
                    if let Some(opening) = layout_engine
                        .parallel_picture_row_opening_height(
                            table,
                            r,
                            row_start_cut,
                            &probe.end_cut,
                            styles,
                        )
                        .filter(|height| *height <= rest)
                    {
                        consumed += cs_before + opening;
                        r += 1;
                        end_row = r;
                        end_row_height_override = Some(opening);
                        split_end_cut = probe.end_cut;
                        split_end_limit = opening;
                        return false;
                    }
                    // 내용이 모두 들어온 뒤의 빈 띠는 내용 수용 경계까지 늘리지 않는다.
                    // 조기 종료도 emit·원장과 같은 빈 띠 경계를 예약한다.
                    let source_blank_rest = v.reflow_blank_avail_for_rows.map_or(rest, |height| {
                        rest.min((height - consumed - cs_before).max(0.0))
                    });
                    // 바로 앞에서 새로 시작한 병합 칸들이 남은 띠에 안 여백조차 둘 수 없으면
                    // 그 칸들이 시작한 행부터 통째로 다음 쪽에서 연다.
                    if let Some(first) = layout_engine.unopened_spanning_rows_start(
                        table,
                        (cursor_row, r),
                        cut_row_h,
                        source_blank_rest,
                        styles,
                    ) {
                        for row in first..r {
                            consumed -= cut_row_h[row] + if row > cursor_row { cs } else { 0.0 };
                        }
                        end_row = first;
                        return false;
                    }
                    if probe.fully_consumed
                        && visible_height <= source_blank_rest + 0.5
                        && layout_engine
                            .stored_complete_row_cut_band(
                                table,
                                r,
                                &probe.end_cut,
                                source_blank_rest,
                                styles,
                            )
                            .is_some()
                        && row_query.complete_source_band_can_close(
                            whole_row_fit_h,
                            h,
                            source_blank_rest,
                        )
                    {
                        consumed += cs_before + source_blank_rest;
                        end_row = r + 1;
                        end_row_height_override = Some(source_blank_rest);
                        // 이 행에서 끝나는 병합 칸의 되감긴 빈 줄은 묶음 상자를 닫은 뒤에도 다음
                        // 조각이 잇는다. 행 컷은 병합 칸의 남은 줄을 담지 못하므로 묶음 컷으로 넘긴다.
                        let (b_start, b_end, _) = mt.row_block_for(r);
                        if b_end == end_row && b_start < r && b_start > cursor_row {
                            if let Some(cut) = layout_engine.stored_block_closing_reset_cut(
                                table,
                                (b_start, b_end),
                                0.0,
                                styles,
                            ) {
                                split_block_start = Some(b_start);
                                split_end_cut = cut;
                                split_end_limit =
                                    (b_start..r).map(|row| cut_row_h[row] + cs).sum::<f64>()
                                        + source_blank_rest;
                                split_end_reserved = 0.0;
                            }
                        }
                        if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                            eprintln!(
                                "DIAG_SCAN SOURCE_BAND_CLOSE r={} physical={:.6} visible={:.6}",
                                r, source_blank_rest, visible_height
                            );
                        }
                        return false;
                    }
                    // Stage 76의 긴 declared-row tail은 내용 뒤에 충분한 물리 blank
                    // band가 남을 때만 현재 fragment에 보존한다. content가 남은
                    // 공간을 거의 전부 쓰는 경우까지 이 경로를 열면 76076 p18의
                    // `해당 없음`처럼 한 행의 텍스트만 먼저 잘려 p19의 source owner가
                    // 앞당겨진다. 한컴은 그 근소한 pseudo-tail은 보존하지 않고 행 전체를
                    // 다음 쪽으로 넘긴다.
                    // 저장 근거가 이 행의 컷을 증언하면 추정 문턱(`MIN_TOP_KEEP_PX`) 대신 그 컷을
                    // 따른다: 내용은 다 들고, 남은 빈 띠는 다음 조각이 잇는다.
                    // [#10528] 이 행에서 **끝나는** 걸침 칸의 저장 글줄이 칸 안에서 쪽 프레임을
                    // 다시 시작했다면(vpos 되감김) 저장본은 그 칸의 꼬리를 다음 쪽으로 넘겼다.
                    // 이 행을 여기서 닫으면 꼬리를 이을 조각이 없어 표 밖으로 넘쳐 그려진다.
                    // 행의 일반 칸 내용은 이 쪽에 다 들고, 남은 띠는 다음 조각이 같은 행에서
                    // 잇는다(한/글 2020: 자영업 생태계 보고서 부록 1 표 행 84~85 걸침 칸 4줄 중
                    // 3줄은 113쪽, `ls[3]` 되감김 뒤 「명시」는 114쪽 행 85 이어진 조각).
                    let span_tail_records_page_reset = layout_engine
                        .spanning_cells(table)
                        .filter(|cell| {
                            cell.row_span > 1
                                && (cell.row as usize) < r
                                && cell.row as usize + cell.row_span as usize - 1 == r
                        })
                        .any(|cell| {
                            layout_engine.cell_records_internal_page_reset(cell, table, styles)
                        });
                    // 나뉜 표의 저장 높이는 첫 조각 상자다. 남은 공간까지 채운 높이가 그 상자와
                    // 같으면 한/글이 이 행 안에서 첫 조각을 닫은 것이다(문서 이슈 #331 2쪽:
                    // 70,065HU 상자가 행 9 의 31.8px 에서 닫히고 18.3px 이 3쪽에 남는다). 글이 넘쳐 커진
                    // 행은 선언 합으로 드러나지 않으므로 칸 선언의 합은 묻지 않는다.
                    let first_frame_closes_here = !is_continuation
                        && cursor_row == 0
                        && header_overhead == 0.0
                        && (st.profile.hwp5_stored_pagination_layout()
                            || st.profile.hwpx_stored_layout())
                        && !st.profile.session_edited()
                        && !self.render_normalization.table_text_reflowed(table)
                        && i32::try_from(table.common.height).is_ok_and(|height| {
                            (crate::renderer::hwpunit_to_px(height, self.dpi)
                                - (consumed + cs_before + rest))
                                .abs()
                                <= 0.5
                        });
                    let source_certified_band = (v.source_carried_band_row == Some(r)
                        || span_tail_records_page_reset
                        || first_frame_closes_here)
                        && probe.fully_consumed
                        && visible_height <= rest + 0.5;
                    // 걸침 칸 안의 행은 선언 높이가 넘쳐도 내용이 비끝 조각 상자 아래(본문 아래 −
                    // 바깥 아래 여백 − `SINGLE_CELL_PAGE_FRAGMENT_BOTTOM_INSET_HU`) 안에 다 들면 이 쪽의
                    // 끝 행이 된다. 상자는 그 선에서 닫고 다음 조각은 다음 행부터 잇는다(한/글 2020:
                    // 1613000 195쪽 행 43 선언 20.87 → 19.04px, 200쪽 행 42 선언 25.08 → 20.0px).
                    // 내용이 그 선을 넘으면 통째로 넘긴다(76076 행 14: 내용 20.7 > 21.8 − 1.33,
                    // 80168 행 23: 내용 20.67 > 22.76 − 바깥 아래 1.88 − 1.33). 근거가 이어지는 조각뿐이라
                    // 첫 조각의 0행 걸침 묶음 컷(`rowbreak_rowspan_opening_row_cut`)은 건드리지 않는다.
                    let fragment_bottom_inset = crate::renderer::hwpunit_to_px(
                        crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table),
                        self.dpi,
                    );
                    let closing_box = rest - v.unreserved_outer_bottom - fragment_bottom_inset;
                    // 닫는 선 규칙은 저장 형식이 아니라 한/글 조판 규칙이다 — 저장 조판을 쓰는
                    // HWPX 도 HWP5 와 같이 적용한다(#10623, 한/글 2020: 조달청 기술자문위원회
                    // 규정 HWPX 58쪽 117×3 표 행 59 — 병합 부족분 1132HU 를 받은 선언 45.9px 가
                    // 남은 30.2px 를 넘지만 내용 18.4px 가 닫는 선 안에 들어 58쪽에서 닫힌다).
                    // 예전에는 HWPX 중 자리차지 어울림 표(#7808)만 열려 있었다.
                    let stored_closing_frame = st.profile.hwp5_stored_pagination_layout()
                        || st.profile.hwpx_stored_layout();
                    // 직접 저장한 HWPX의 첫 조각에서도 머리행과 별개로 시작한
                    // 걸침 칸들이 모두 여기서 닫히면 실제 닫는 선을 적용한다.
                    // 병합 부족분을 마지막 행에 몰아준 선언 높이가 넘더라도,
                    // 각 단일 칸의 원래 상자와 모든 병합 칸의 실제 내용은 들어야 한다.
                    let complete_opening_span = !v.is_continuation
                        && cursor_row == 0
                        && start_cut.is_empty()
                        && st.profile.hwpx_stored_layout()
                        && !st.profile.hwp5_origin_hwpx()
                        && !st.profile.session_edited()
                        && table.repeat_header
                        && !table.common.treat_as_char
                        && crate::renderer::float_placement::signed_hwpunit(
                            table.common.vertical_offset,
                        ) > 0
                        && v.source_first_fragment_row_end.is_none()
                        && closing_box > 0.0
                        && layout_engine.cells_starting_on_row(table, r).all(|cell| {
                            cell.row_span == 1
                                && cell.height > 0
                                && i32::try_from(cell.height).is_ok_and(|height| {
                                    crate::renderer::hwpunit_to_px(height, self.dpi) <= closing_box
                                })
                        })
                        && layout_engine.spanning_cells(table).all(|cell| {
                            let first = cell.row as usize;
                            let end = first + cell.row_span as usize;
                            first > r || end <= r || (first > 0 && end == r + 1)
                        })
                        && layout_engine.stored_closing_span_content_fits(
                            table,
                            r,
                            cursor_row,
                            whole_row_fit_h,
                            closing_box,
                            styles,
                        );
                    if (v.is_continuation || complete_opening_span)
                        && !source_certified_band
                        && !table::scan::row::retains_blank_tail(&probe, visible_height, rest)
                        && probe.fully_consumed
                        && row_start_cut.is_empty()
                        // 이 행에서 닫히는 칸의 내용이 있어야 한다. 새 걸침 칸만 시작하는 행은
                        // 끝 행 내용으로 잴 것이 없다(1342000 구역 1 표 행 30).
                        && layout_engine
                            .cells_starting_on_row(table, r)
                            .any(|cell| cell.row_span <= 1)
                        && visible_height <= closing_box
                        && stored_closing_frame
                        && !st.profile.session_edited()
                    {
                        consumed += cs_before + closing_box;
                        r += 1;
                        end_row = r;
                        end_row_height_override = Some(closing_box);
                        if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                            eprintln!(
                                "DIAG_SCAN RSPAN_CLOSE r={} box={:.2} visible={:.2} declared={:.1}",
                                r - 1,
                                closing_box,
                                visible_height,
                                h
                            );
                        }
                        return false;
                    }
                    if source_certified_band
                        || table::scan::row::retains_blank_tail(&probe, visible_height, rest)
                    {
                        // 일반 칸은 한 줄이어도 이 행에서 끝나는 병합 칸은 글줄 경계에서
                        // 끊긴다. 저장된 쪽 재시작이 있으면 원본 프레임의 수용량을 유지한다.
                        let band = (!source_certified_band)
                            .then(|| {
                                layout_engine.stored_ending_span_line_band(
                                    table,
                                    r,
                                    cursor_row,
                                    start_cut,
                                    start_row_height_override,
                                    &mt.row_heights,
                                    rest,
                                    styles,
                                )
                            })
                            .flatten()
                            .filter(|height| *height >= visible_height && *height <= rest)
                            .unwrap_or(rest);
                        consumed += cs_before + band;
                        r += 1;
                        end_row = r;
                        end_row_height_override = Some(band);
                        // 일반 칸은 완료 컷으로, 걸친 칸은 자기 유닛 경계로 이어받는다.
                        split_end_cut = probe.end_cut;
                        split_end_limit = band;
                        if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                            eprintln!(
                            "DIAG_SCAN RSPAN_BAND r={} limit={:.1} visible={:.1} declared={:.1}",
                            r - 1, band, visible_height, h
                        );
                        }
                        return false;
                    }
                }
                // [#8891] 표 중간에서 병합 칸이 **시작하는** 행. 그 칸의 저장 글줄이 칸 안에서 쪽
                // 프레임을 다시 시작했다면(vpos 되감김) 저장본은 그 칸을 이 쪽 경계에서 나눴다.
                // 이 행에서 닫히는 일반 칸 내용이 남은 공간에 들면 행을 쪽 바닥에서 닫고, 병합
                // 칸의 나머지는 걸침 셀 원장이 다음 조각에 잇는다(한/글 2020: HPV 코호트 보고서
                // 77쪽 구역 2 표 20행 선언 1650HU → 1560HU, 병합 칸 첫 줄만 77쪽). 병합 칸에
                // 내용이 남으면 저장 재시작 근거 없이 분할하지 않는다.
                if mt.allows_row_break_split()
                    && can_intra_split
                    && r > cursor_row
                    && !has_prior_rowspan_cover
                    && !row_has_nested
                    && rest > 0.0
                    && row_start_cut.is_empty()
                    && layout_engine
                        .cells_starting_on_row(table, r)
                        .any(|cell| cell.row_span > 1)
                {
                    let table::scan::row::RowBandProbe {
                        probe,
                        visible_height,
                    } = row_query.probe_band(row_start_cut, rest);
                    let ordinary_fit = layout_engine
                        .cells_starting_on_row(table, r)
                        .filter(|cell| cell.row_span <= 1)
                        .all(|cell| {
                            mt.cells
                                .iter()
                                .find(|m| m.row == cell.row as usize && m.col == cell.col as usize)
                                .is_some_and(|m| {
                                    m.total_content_height + m.padding_top + m.padding_bottom < rest
                                })
                        });
                    let span_records_page_reset = layout_engine
                        .cells_starting_on_row(table, r)
                        .filter(|cell| cell.row_span > 1)
                        .any(|cell| {
                            layout_engine.cell_records_internal_page_reset(cell, table, styles)
                        });
                    // 나뉜 표의 저장 높이는 첫 조각 상자다. 그 상자가 비끝 조각의 닫는 선
                    // (본문 아래 − 바깥 아래 여백 − 100HU)에서 정확히 끝나고, 여기서 시작한 병합
                    // 칸의 저장 글줄이 그 안에서 되감기면 한/글은 이 행 안에서 첫 조각을 닫았다
                    // (한/글 2020: 수원시 지방공무원 인사 규칙 별표 7의4 59×5 표 63263HU = 행 0~12
                    // 57422HU + 행 13 앞부분 5841HU, 병합 칸은 다섯 줄 뒤 vpos 0 으로 되감긴다).
                    let stored_first_frame_band = (!is_continuation
                        && cursor_row == 0
                        && st.profile.hwp5_stored_pagination_layout()
                        && !st.profile.session_edited()
                        && !self.render_normalization.table_text_reflowed(table))
                    .then(|| {
                        rest - v.unreserved_outer_bottom
                            - crate::renderer::hwpunit_to_px(
                                crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(
                                    table,
                                ),
                                self.dpi,
                            )
                    })
                    .filter(|band| {
                        i32::try_from(table.common.height).is_ok_and(|height| {
                            (crate::renderer::hwpunit_to_px(height, self.dpi)
                                - (consumed + cs_before + band))
                                .abs()
                                <= crate::renderer::hwpunit_to_px(2, self.dpi)
                        })
                    })
                    .filter(|band| {
                        layout_engine.opening_spans_reset_within_band(table, r, *band, styles)
                    });
                    if let Some(band) = stored_first_frame_band.filter(|band| {
                        ordinary_fit && probe.fully_consumed && visible_height <= *band
                    }) {
                        consumed += cs_before + band;
                        r += 1;
                        end_row = r;
                        end_row_height_override = Some(band);
                        return false;
                    }
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN SPAN_OPEN_BAND r={r} h={h:.1} rest={rest:.1} visible={visible_height:.1} fully={} ordinary_fit={ordinary_fit} reset={span_records_page_reset}",
                            probe.fully_consumed
                        );
                    }
                    // 병합 칸까지 모두 들어가면 다음 행에는 병합 영역만 이어진다.
                    // 이때는 다음 쪽에 재시작할 글줄 자체가 없다.
                    // 첫 조각은 호스트의 저장 프레임과 후속 문단이 행 경계를
                    // 결정하므로 본문 잔여만으로 그 경계를 바꾸지 않는다. 나뉜 표의 저장
                    // 높이는 첫 조각 상자이므로, 남은 공간까지 채운 높이가 그 상자와 같으면
                    // 한/글이 이 행 안에서 첫 조각을 닫은 것이다(한/글 2020: 해양영재 보고서
                    // 146쪽 23×3 표 25187HU = 행 0~8 272.6px + 행 9 앞부분 63.3px).
                    let closes_stored_first_frame = !is_continuation
                        && cursor_row == 0
                        && (st.profile.hwp5_stored_pagination_layout()
                            || st.profile.hwpx_stored_layout())
                        && !st.profile.session_edited()
                        && !self.render_normalization.table_text_reflowed(table)
                        && i32::try_from(table.common.height).is_ok_and(|height| {
                            (crate::renderer::hwpunit_to_px(height, self.dpi)
                                - (consumed + cs_before + rest))
                                .abs()
                                <= crate::renderer::hwpunit_to_px(2, self.dpi)
                        });
                    let complete_source_row = (is_continuation || closes_stored_first_frame)
                        && !span_records_page_reset
                        && ordinary_fit
                        && probe.fully_consumed
                        && layout_engine.stored_complete_source_row_content_fits(
                            table, r, cursor_row, cut_row_h, rest, styles,
                        );
                    if (span_records_page_reset || complete_source_row)
                        && ordinary_fit
                        && probe.fully_consumed
                        && visible_height <= rest + 0.5
                    {
                        consumed += cs_before + rest;
                        r += 1;
                        end_row = r;
                        end_row_height_override = Some(rest);
                        return false;
                    }
                }
                // [#2236 진단] rowspan 행 경계 정지 — 동작 불변.
                if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                    eprintln!(
                        "DIAG_SCAN RSPAN_STOP r={} consumed={:.1} h={:.1} avail={:.1} rest={:.1}",
                        r,
                        consumed,
                        h,
                        avail_for_rows,
                        avail_for_rows - consumed
                    );
                }
                end_row = r;
                return false;
            }

            // [Task #1022] 일반 행 r — 부분 행은 row_cut_content_height
            // (`cut_row_h`)로 자르되, #3820의 native HWP5 rewind 형상에서 온전한
            // 행을 남길지 판단할 때는 renderer가 paint할 footprint를 사용한다.
            let row_start_cut: &[usize] = if r == cursor_row { &start_cut } else { &[] };
            let row_total = v
                .deferred_opening_row_height
                .filter(|_| r == cursor_row)
                .unwrap_or_else(|| row_query.whole_row_height(row_start_cut, whole_row_fit_h));
            // 온전한 행 후보에는 rowspan 잔여 내용도 예약한다. 아래에서 실제
            // end_cut을 선택하면 row_cut_content_height로 분할 높이를 다시 측정하고,
            // 렌더러도 같은 end_cut을 받아 잔여 전체 높이 보정을 생략한다.
            let row_total = row_query.required_height(row_total, consumed, cs_before);
            // 앞 쪽에서 이미 나뉘어 이어받은 행(시작 컷이 있는 행)의 남은 내용을 이 쪽에서
            // 마저 받을지는 비끝 조각 닫는 선으로 정한다. 남은 상자가 남은 띠에도 안 들면
            // 어차피 행 안을 가르는 일반 경로가 맡으므로 이 규칙은 띠에는 들지만 닫는 선을
            // 넘는 경우에만 쓴다. 한/글은 비끝 조각 상자를 본문 아래
            // − 바깥 아래 여백 − 100HU(`noAdjust` 표는 0)에서 닫는다(1×1 표 조각·걸침 칸 끝
            // 행의 닫는 선과 같은 규칙). 남은 상자가 그 선을 넘으면 통째로 받지 않고 그 선을
            // 예산으로 행 안을 다시 가른다. 나뉘지 않은 온전한 행은 이 규칙의 대상이 아니다
            // (온전한 행에 적용하면 편람 등에서 쪽 끝 행이 다음 쪽으로 밀려 쪽수가 는다)(한/글 2020: 광주광역시 정비 조례 별지 3×1 표
            // 15쪽 — 행 1 의 남은 상자 944.19px 가 남은 948.69px 에는 들지만 닫는 선 943.59px
            // 를 넘어, 저장본도 마지막 빈 문단을 16쪽 첫머리(vpos 0)로 넘겼다).
            let fragment_closing_avail = avail_for_rows
                - v.unreserved_outer_bottom
                - crate::renderer::hwpunit_to_px(
                    crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table),
                    self.dpi,
                );
            // 일반 글줄 예산은 100HU 를 이미 뺀 값일 수 있다. 온전한 행의 내용을 견주는 닫는 선은
            // 빼기 전 예산에서 한 번만 잰다.
            let content_closing_avail =
                avail_for_rows.min(v.avail_for_rows - v.closing_line_reserve);
            // 글자도 개체도 없는 빈 간격 행은 행 안을 가를 자리가 없어 온전한 행이어도 닫는 선으로
            // 수용을 정한다(한/글 2020: 새터민 보고서 116쪽 270×6 표 — 빈 행 382HU 가 본문
            // 아래에는 2HU 를 남기고 들지만 117쪽 첫머리로 간다. 앞 행을 96HU 줄여도 넘어가고
            // 106HU 줄이면 116쪽에 남는다. 같은 표에 `noAdjust` 만 켜면 줄이지 않아도 남는다).
            // 근거가 이어받은 조각이라 첫 조각은 종전 판정을 따른다. 첫 조각의 예산은 앵커 줄 높이를 따로
            // 덜어 닫는 선을 여기서 셈할 수 없다(한/글 2020: public-rowbreak 60×2 표의 첫 조각은
            // 50행을 모두 받는다).
            let blank_spacer_row = is_continuation
                && r > cursor_row
                && !rowspan_touched[r]
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && Self::row_has_no_text_or_controls(table, r);
            // 온전한 행이 닫는 선에 닿거나 넘고, 표 뒤 문단의 저장 원점도 이 행부터 끝까지가
            // 다음 조각이라고 증언하면 이 조각을 앞 행에서 닫는다. 두 근거가 함께 있을 때만
            // 적용하므로 저장 원점이 다른 온전한 행은 종전대로 받는다(한/글 2020: 문서 #759
            // 65쪽 102×6 표 — 행 56 은 본문 아래에 든 채 정확히 닫는 선에서 끝나지만 66쪽
            // 첫머리로 가고, 뒤 문단 원점 59254HU = 46행 × 1282HU + 바깥 여백 282HU 다).
            if v.source_last_fragment_row == Some(r)
                && r > cursor_row
                && row_start_cut.is_empty()
                && !rowspan_touched[r]
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
                && consumed + cs_before + row_total + 0.05 >= fragment_closing_avail
            {
                end_row = r;
                return false;
            }
            // 첫 조각에서 글줄이 여럿인 온전한 행도 닫는 선을 넘으면 행 안을 가른다. 이 조각 예산이
            // 표의 바깥 아래 여백을 이미 예약했고 저장된 조각 상자가 아닐 때만이다 — 저장 상자는
            // 한/글이 이미 닫은 선이라 다시 덜지 않는다. 한 줄 행은 가를 자리가 없어 종전 판정을
            // 따른다(한/글 2020: 국제공동연구 가이드라인 14쪽 24×2 표의 여섯 줄 행 4 — 남은 높이가
            // 85HU 면 끝 줄을 15쪽으로 넘긴다. 표의 세로 오프셋만 줄여 95HU 로 만들어도 넘기고,
            // 105HU·125HU 면 행을 온전히 둔다). 한/글이 닫는 선을 넘는 행을 그대로 두는 예가 있는
            // 이어받은 조각(물류정책기본법 개정안 13쪽 표)과 셀 간격이 있는 표(편람 159쪽 40×2
            // 표)는 제외한다.
            let opening_text_row = !is_continuation
                && r > cursor_row
                && !v.budget_is_stored_frame
                && v.unreserved_outer_bottom <= 0.0
                && table.cell_spacing == 0
                && !rowspan_touched[r]
                && layout_engine.row_has_multiple_cut_units(table, r, styles);
            // 내용이 있는 온전한 행도 내용(글줄 + 칸 안 여백)이 닫는 선을 넘으면 넘어간다. 선언만
            // 닫는 선을 넘고 내용은 드는 행은 #8105 행 수용 규칙대로 이 쪽에 남는다(한/글 2020:
            // 문서 #510 49쪽 162×2 표의 행 101 — 줄 1150 + 안 여백 282HU 가 본문 아래에는 24HU 를
            // 남기고 들지만 닫는 선을 넘어 50쪽 첫머리로 간다).
            let content_crosses_closing_line = is_continuation
                && r > cursor_row
                && !rowspan_touched[r]
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && consumed + cs_before + row_total <= avail_for_rows
                && consumed + cs_before + row_total > content_closing_avail
                && !layout_engine.row_content_fits_page_rest(
                    layout_engine.page_rest_row_content_height(table, r, &[], styles),
                    content_closing_avail - consumed - cs_before,
                );
            // 이어받은 표 조각에서 새로 가르기 시작하는 행의 앞부분도 같은 닫는 선 안에
            // 들어야 한다(한/글 2020: 수원시 지방공무원 인사 규칙 별표 42쪽 59×5 어울림 표 — 행 44 의
            // 첫 줄 상자 1424HU 가 남은 1454HU 에는 들지만 닫는 선 1354HU 를 넘어 43쪽에서 연다.
            // 문서 #606 22쪽 13×7 자리차지 표 — 행 7 의 첫 줄 1100HU 가 남은 1101HU 에는 들지만
            // 닫는 선 1001HU 를 넘어 23쪽에서 연다).
            let opens_split_past_closing_line = is_continuation
                && r > cursor_row
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::Square
                        | crate::model::shape::TextWrap::TopAndBottom
                )
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !self.render_normalization.table_text_reflowed(table)
                && consumed + cs_before + row_total > avail_for_rows;
            let avail_for_rows = if opens_split_past_closing_line {
                content_closing_avail.max(consumed + cs_before)
            } else if r + 1 < row_count
                && (!row_start_cut.is_empty()
                    || blank_spacer_row
                    || opening_text_row
                    || content_crosses_closing_line)
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
                && consumed + cs_before + row_total <= avail_for_rows
                && consumed + cs_before + row_total > fragment_closing_avail
            {
                let closing = fragment_closing_avail.max(consumed + cs_before);
                if content_crosses_closing_line {
                    content_closing_avail.max(consumed + cs_before)
                } else if opening_text_row {
                    // 컷은 1px 이내의 초과를 반올림으로 받아들인다. 닫는 선을 그보다 적게 넘은
                    // 행도 끝 줄을 넘기도록 예산을 행 상자보다 1px 작게 둔다.
                    closing.min(consumed + cs_before + row_total - 1.0)
                } else {
                    closing
                }
            } else {
                avail_for_rows
            };
            let table::scan::source_frame::SourceFrameSelection {
                terminal_response_before_empty_spacer,
                two_line_terminal_response_source_frame,
                stored_source_frame,
                terminal_source_frame,
                continued_source_frame,
                opening_source_frame,
                mid_source_frame,
                whole_row_fits,
                passes_stored_page_end,
            } = table::scan::source_frame::SourceFrameQuery {
                row: &row_query,
                row_start_cut,
                row_count,
                is_continuation,
                source_frame_origin_unverified: v.source_frame_origin_unverified,
                profile: &st.profile,
            }
            .resolve(
                table::scan::source_frame::WholeRowBudget {
                    consumed,
                    cs_before,
                    row_total,
                    avail_for_rows,
                    strict_painted_bottom_fit,
                    source_first_fragment_overflow_allowance,
                    source_first_fragment_row_end,
                    ordinary_declared_band_can_split: mt.allows_row_break_split()
                        && r > cursor_row
                        && (!rowspan_touched[r] || physical_minimum_splittable)
                        && row_start_cut.is_empty()
                        && table::scan::row::ordinary_band_row_shape(table, r, row_total, self.dpi)
                        // 닫힌 저장 프레임의 가운데·아래 정렬은 상자 높이를
                        // 바꾸면 내용 원점도 움직인다. 위 정렬의 빈 밴드만
                        // 전체 행 허용량보다 먼저 분할한다.
                        && layout_engine.cells_starting_on_row(table, r).all(
                            |cell| cell.vertical_align == crate::model::table::VerticalAlign::Top,
                        )
                        && {
                            // 초과 밴드를 자를 때에도 정렬된 전체 내용은 남은
                            // 예산 안에 있어야 한다. 가운데 정렬의 닫힌 저장
                            // 프레임은 형상만 보고 일반 빈 밴드로 바꾸지 않는다.
                            let need = layout_engine
                                .row_complete_cut_content_height(table, r, styles);
                            let padding = table::scan::row_entry::RowEntryQuery {
                                row: &row_query,
                                row_start_cut,
                            }
                            .padding();
                            (need - padding >= MIN_TOP_KEEP_PX || owns_plain_row_frame)
                                && layout_engine.row_aligned_content_bottom(
                                    table, r, need, row_total, styles,
                                ) <= avail_for_rows - consumed - cs_before + 0.5
                        },
                },
                || self.render_normalization.table_text_reflowed(table),
                |row| Self::row_has_no_text_or_controls(table, row),
            );
            // 행 전체가 들어가도 이 행이 쪽의 마지막 행이 되고(뒤에 최소 상단 높이도 안
            // 남음), 셀 저장 줄이 한 셀의 뒷줄을 새 원점(vpos 0)에서 다시 시작하면, 그것은
            // 한컴이 기록한 이 행의 쪽 컷이다. 기록된 줄에서 자르고 나머지를 다음 쪽에서
            // 잇는다(1480000 30·38·43·57쪽: 2줄 행의 둘째 줄 vpos=0, 한/글 2020 PDF 는
            // 둘째 줄을 다음 쪽 첫머리에 둔다. 기록이 없는 표 15·18 은 쪽 끝 행을 가르지
            // 않는다). 행이 쪽 중간에 오면 기록을 따르지 않는다.
            // 이어받은 조각에서는 행 상자가 비끝 조각 닫는 선을 넘을 때만 기록을 따른다. 앞
            // 쪽에서 조각이 달라졌으면 뒤 조각의 기록은 옛 쪽 배치의 것이라, 행이 닫는 선
            // 안에 들면 한/글은 행을 가르지 않는다(한/글 2020: 국제공동연구 가이드라인 10쪽
            // 30×2 표 행 22 — 상자 아래로 13px 가 남고 저장 줄은 둘째 줄에서 되감긴다).
            // 첫 조각의 기록은 표 개체의 저장 높이와 같은 배치라 종전 판정을 따른다.
            let rest_after_whole_row = avail_for_rows - consumed - cs_before - row_total;
            // 온전한 행 상자 판정이 반올림 차로 떨어져도, 행의 모든 셀 내용(안 여백 포함)이
            // 남은 밴드에 들면 아래 행내 분할은 모든 줄을 이 쪽에 둔다 — 행 전체를 둔다는
            // 같은 결정이다. 그 결정에도 같은 저장 재시작 컷을 적용한다.
            let whole_row_content_fits = whole_row_fits
                || layout_engine.row_complete_cut_content_height(table, r, styles)
                    <= avail_for_rows - consumed - cs_before + 0.5;
            let stored_restart_page_cut = (whole_row_content_fits
                && r > cursor_row
                && row_start_cut.is_empty()
                && r + 1 < row_count
                && rest_after_whole_row < MIN_TOP_KEEP_PX
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && !rowspan_touched[r]
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table))
            .then(|| layout_engine.row_plain_restart_capacity_cut(table, r, styles))
            .flatten()
            .filter(|cut| {
                layout_engine.row_cut_content_height(table, r, &[], cut, styles)
                    <= avail_for_rows - consumed - cs_before + 0.5
            })
            .filter(|_| {
                // 예산 계산이 이미 폐기한 첫 조각의 저장 경계를 여기서 되살리지 않는다.
                let follows_record = (!is_continuation
                    && !layout_engine.opening_frame_is_superseded(table))
                    || consumed + cs_before + row_total > fragment_closing_avail;
                if !follows_record {
                    // 기록된 쪽 끝을 지나 행을 온전히 두므로 뒤 흐름이 저장 쪽 배치에서 밀린다.
                    st.set_flow_shifted_from_stored_pages(true);
                }
                follows_record
            });
            if let Some(cut) = stored_restart_page_cut {
                // 잘린 끝 행 상자는 남은 쪽 공간이 아니라 공통 상자(max(선언, 컷 내용))다.
                let content = layout_engine.row_cut_content_height(table, r, &[], &cut, styles);
                let physical = layout_engine
                    .stored_restart_end_row_box(table, r, &cut, styles)
                    .min((avail_for_rows - consumed - cs_before).max(0.0));
                if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                    eprintln!(
                        "DIAG_SCAN STORED_RESTART_PAGE_CUT r={} cut={:?} rest_after={:.1}",
                        r, cut, rest_after_whole_row
                    );
                }
                end_row = r + 1;
                split_end_limit = content;
                split_end_cut = cut;
                end_row_height_override = Some(physical);
                consumed += cs_before + physical;
                return false;
            }
            if whole_row_fits {
                // 행 전체가 예산 안에 들어감.
                if passes_stored_page_end {
                    st.set_flow_shifted_from_stored_pages(true);
                }
                bleed_absorbed_row_height = None;
                consumed += cs_before + row_total;
                r += 1;
                end_row = r;
                return true;
            }
            if r > cursor_row
                && terminal_response_before_empty_spacer
                // 선언 행 높이는 최소 높이다. 저장 줄이 그보다 길면 행의 저장 프레임이
                // 그 줄 끝까지이므로, 글꼴 메트릭 차이만 허용하는 이 예외도 같은 프레임으로
                // 판정한다(issue-docs #350 14쪽: 선언 2416HU 행의 저장 줄이 10080HU 를 넘음).
                && mt.row_heights.get(r).is_some_and(|stored_height| {
                    table::scan::source_frame::row_stored_frame_height(
                        table,
                        r,
                        *stored_height,
                        self.dpi,
                    )
                    .is_some_and(|frame| consumed + cs_before + frame <= avail_for_rows + 0.5)
                })
            {
                consumed += cs_before + row_total;
                r += 1;
                end_row = r;
                return true;
            }
            // Landscape RowBreak continuations use the stored physical row frame.
            // Keep the baseline whole-row allowance separate from the larger
            // short-row allowance, and never apply the latter to rowspan or a
            // row containing an internal saved page boundary.
            // 흡수 형상(연속 조각 경계)이되 행내 분할 가능해 흡수 대신 분할로
            // 돌린 행 — 아래 고아 가드가 이 행의 정상 컷(첫 줄 유지)을 content
            // 높이 미달로 기각해 행 통째 이월로 되돌리지 않도록 표시한다.
            let mut landscape_boundary_splittable = false;
            let landscape_query = table::scan::landscape::LandscapeRowQuery {
                row: &row_query,
                row_start_cut,
                profile: &st.profile,
                landscape_rowbreak_bleed,
                is_continuation,
                header_overhead,
                bleed_absorbed_row_height,
                can_intra_split,
                table_storage_declares_splits,
                budget: table::scan::landscape::LandscapeRowBudget {
                    consumed,
                    cs_before,
                    row_total,
                    avail_for_rows,
                },
            };
            let landscape_whole_row_shape =
                landscape_query.whole_row_shape(landscape_whole_row_tolerance);
            if landscape_whole_row_shape
            // [#6307] 행내 분할 가능한 다줄 행은 얹지 않는다 — 한컴 2022 는 이런 행을
            // 본문 하한에서 가른다 (hwpctl_ParameterSetID p11 실측: 2줄 행
            // 통짜 흡수 시 +25.7px 로 바탕쪽 로고 밴드까지 침범). 흡수는
            // 가를 수 없는 행(단일 줄·이미지 셀)의 경계 구제만 맡고,
            // 가를 수 있는 행은 아래 인트라-분할이 한컴처럼 첫 줄(들)만
            // 남긴다 (landscape_boundary_band_keep).
            && !landscape_query.boundary_splittable()
            {
                bleed_absorbed_row_height = Some(row_total);
                consumed += cs_before + row_total;
                r += 1;
                end_row = r;
                return true;
            }
            if landscape_query.short_row_shape(
                landscape_short_row_max_height,
                landscape_short_row_tolerance,
                || rowbreak_row_has_internal_saved_vpos_reset(table, r),
            ) {
                // [#6307] 행내 분할 가능한 다줄 행은 whole-row 분기와 같은 이유로 얹지
                // 않는다 — 한컴은 본문 하한에서 가른다 (hwpctl_ParameterSetID p11).
                if !landscape_query.boundary_splittable() {
                    bleed_absorbed_row_height = Some(row_total);
                    consumed += cs_before + row_total;
                    r += 1;
                    end_row = r;
                    return true;
                }
                landscape_boundary_splittable = true;
            }
            if landscape_whole_row_shape && landscape_query.boundary_splittable() {
                landscape_boundary_splittable = true;
            }
            if landscape_boundary_splittable && std::env::var("RHWP_DIAG_6307").is_ok() {
                eprintln!(
                "DIAG6307 r={} row_total={:.1} band={:.1} avail={:.1} hdr={:.1} reset={} tbl_reset={} rows={}",
                r,
                row_total,
                avail_for_rows - consumed - cs_before,
                avail_for_rows,
                header_overhead,
                rowbreak_row_has_internal_saved_vpos_reset(table, r),
                rowbreak_table_has_internal_saved_vpos_reset(table),
                row_count,
            );
            }
            // 행 r 이 예산 초과 — 인트라-분할 시도.
            // [Task #77] 분할 불가 행(이미지 셀 등)은 통째 배치 / 다음 페이지.
            // `MeasuredTable`은 2행 이상 중첩 표만 `nested_split_row_count`로
            // 기록한다. 그러나 native HWP5 short parent의 마지막 1×1 child는
            // `cell_units`가 fragment를 만들더라도 그 값이 1이라 atomic으로 남는다.
            // 동일 storage/physical-height gate와 실제 multi-unit 확인을 통해서만
            // 해당 행을 `advance_row_cut`에 전달한다 (76076 p81→82).
            let row_entry = table::scan::row_entry::RowEntryQuery {
                row: &row_query,
                row_start_cut,
            };
            let terminal_single_source_note_row =
                row_entry.terminal_note_shape(strict_painted_bottom_fit, row_count);
            if terminal_single_source_note_row {
                let table::scan::row_entry::TerminalNoteProbe {
                    remaining_band,
                    source_cut,
                    visible_height,
                } = row_entry.terminal_note_probe(avail_for_rows, consumed, cs_before);
                if remaining_band > 0.0
                    && source_cut.fully_consumed
                    && source_cut.consumed_height > 0.0
                    // 첫 유닛 강제 전진은 완전 소비여도 예산 수용의 증거가 아니다.
                    // 최종 배치가 쓰는 패딩 포함 표시 높이가 같은 밴드에 들어가야 한다.
                    && visible_height <= remaining_band + 0.5
                {
                    // 마지막 주석의 실제 저장 line이 남은 band 안에 모두 있으므로,
                    // 선언 row 높이의 빈 아래 영역은 별도 physical page를 소유하지 않는다.
                    consumed += cs_before + remaining_band;
                    r += 1;
                    end_row = r;
                    end_row_height_override = Some(remaining_band);
                    return true;
                }
            }
            let storage_records_page_cuts = table_storage_declares_splits
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table);
            let table::scan::row_entry::RowSplitGate {
                native_short_parent_child_splittable,
                splittable,
            } = row_entry.split_gate(
                can_intra_split,
                {
                    // [#7288] «쪽 경계에서» 가 행 내부 컷을 허용하는지 묻는다. 값 2 «나눔» 만
                    // 무조건 자르고, 값 0 «나누지 않음»·값 1 «셀 단위로 나눔» 은 이 조각의
                    // **온전한 밴드**에도 행이 안 들어갈 때 — 곧 어느 쪽에도 못 넣을 때 —
                    // 만 불가피하게 자른다. 그 밖에는 `splittable=false` 로 떨어져 행 경계에서
                    // 조각을 끝내고(`end_row = r`) 다음 쪽에서 행을 통째로 재개한다. 한/글
                    // 정본: 편람 PDF 158→159쪽이 큰 행을 통째로 넘기며 앞쪽 바닥을 비운다.
                    let atomic_band_h = layout_engine
                        .reflow_cellbreak_row_host_band_height(table, r, styles)
                        .unwrap_or_else(|| cut_row_h.get(r).copied().unwrap_or(0.0));
                    let row_needs_whole_band = r == cursor_row && atomic_band_h > avail_for_rows;
                    !(crate::renderer::typeset::none_table_is_atomic_here(table)
                        || crate::renderer::typeset::cell_unit_row_is_atomic_here(table))
                        || table_storage_declares_splits
                        || row_needs_whole_band
                },
                physical_minimum_splittable,
            );
            if !splittable {
                if r == cursor_row {
                    // 페이지 시작 행 — 강제 통째 배치(오버플로 감수).
                    consumed += cs_before + row_total;
                    end_row = r + 1;
                } else {
                    end_row = r;
                }
                return false;
            }
            let padding = row_entry.padding();
            // 여러 쪽에 걸치는 1×1 셀은 작은 초기 셀 높이만 저장하고
            // 바깥 표가 물리 상자를 소유할 수 있다. 전체 수직 안 여백을 복원하면
            // HU에서 픽셀로 변환할 때의 반올림으로 마지막 저장 글줄이
            // 수치 예산을 한 픽셀 미만 초과할 수 있다.
            // 그 줄은 원본 프레임에 유지한다(#7406, 39→40쪽).
            // 일반 행과 이어받기 조각은 정확한 예산을 유지한다.
            let source_cell_rounding_slack = if st.profile.hwpx_stored_layout()
                && r == cursor_row
                && row_start_cut.is_empty()
                && table.row_count == 1
                && table.col_count == 1
                && table.cells.len() == 1
                && table.cells[0].height < table.common.height
                && table.cells[0].paragraphs.windows(2).any(|pair| {
                    pair[0]
                        .line_segs
                        .last()
                        .is_some_and(|line| line.vertical_pos > 0)
                        && pair[1]
                            .line_segs
                            .first()
                            .is_some_and(|line| line.vertical_pos == 0)
                }) {
                1.0
            } else {
                0.0
            };
            let content_budget = (avail_for_rows - consumed - cs_before - padding
                + source_cell_rounding_slack)
                .max(0.0);
            let native_hwp5_internal_reset_row_tail = row_entry.native_reset_tail(&st.profile);
            // A visible terminal response followed by a no-text/no-control row is
            // a two-part physical row: the spacer owns no ink, while the
            // response carries the stored page frame. A direct HWPX opening
            // frame with one visible source owner has the same exact boundary.
            // This is structural source evidence and deliberately does not
            // depend on a document shape, stored table size, or line count.
            // Stored vpos-frame resets are source-owned physical fragment boundaries.
            // First take the ordinary budget cut, then extend only to the end of
            // the recorded source frame when that exact CellUnit boundary is known.
            let stored_nested_page_band = (!start_cut_is_block)
                .then_some(v.reflow_blank_avail_for_rows)
                .flatten()
                .and_then(|limit| {
                    layout_engine.advance_stored_nested_page_band(
                        table,
                        r,
                        row_start_cut,
                        (limit.min(avail_for_rows) - consumed - cs_before).max(0.0),
                        v.remaining_child_row,
                        styles,
                    )
                });
            let (mut res, mut budget) = stored_nested_page_band.unwrap_or_else(|| {
                layout_engine.advance_row_cut_for_physical_band(
                    table,
                    r,
                    row_start_cut,
                    (avail_for_rows - consumed - cs_before + source_cell_rounding_slack).max(0.0),
                    styles,
                )
            });
            // 앞에서 시작한 병합 칸이 다음 쪽까지 이어지면 내용이 끝난 저장
            // 행도 비끝 조각의 닫는 선까지 채운다. 행의 선언 높이가 넘칠 때
            // 마지막 줄과 안여백이 그 선을 침범하면 같은 물리 상자에서 다시
            // 자른다. 온전한 행이나 이미 나뉜 글줄의 예산은 바꾸지 않는다.
            let rest = avail_for_rows - consumed - cs_before;
            let closing = v.blank_row_available_height().min(avail_for_rows) - consumed - cs_before;
            if res.fully_consumed
                && row_total > rest
                && closing > 0.0
                && closing < rest
                && r > cursor_row
                && r + 1 < row_count
                && rowspan_touched[r]
                && plain_body_band
                && layout_engine.spanning_cells(table).any(|cell| {
                    let first = usize::from(cell.row);
                    first < r && first + usize::from(cell.row_span) > r + 1
                })
                && layout_engine
                    .stored_complete_row_cut_band(table, r, &res.end_cut, rest, styles)
                    .is_some()
                && layout_engine.row_cut_content_height(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ) > closing
            {
                (res, budget) = layout_engine.advance_row_cut_for_physical_band(
                    table,
                    r,
                    row_start_cut,
                    closing,
                    styles,
                );
            }
            if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                eprintln!(
                    "DIAG_SCAN CUT_BASE r={} cursor={} avail={:.3} prior={:.3} cs={:.3} padding={:.3} content_budget={:.3} cut_budget={:.3} height={:.3} fully={} end_cut={:?}",
                    r, cursor_row, avail_for_rows, consumed, cs_before, padding,
                    content_budget, budget, res.consumed_height, res.fully_consumed, res.end_cut
                );
            }
            // 이어받은 조각의 끝에서 온전한 행을 새로 가를 때 앞 조각의 상자는 본문 아래에서
            // 바깥 아래 여백과 비끝 조각 inset 을 뺀 닫는 선까지다. 고른 첫 컷의 상자가 그 선을
            // 넘으면 행을 통째로 다음 쪽에서 시작한다(한/글 2020: 직업능력개발훈련 제안서 9쪽
            // 32×6 표 행 24 — 남은 18.21px 에는 한 줄 상자 1276HU=17.01px 가 들지만 닫는 선까지는
            // 16.88px 라 10쪽 첫머리로 간다. 인쇄본의 9쪽 아래 괘선이 그 닫는 선이다). 첫 조각은
            // 예산에서 앵커 줄 높이를 따로 덜어 닫는 선을 여기서 셈할 수 없어 제외한다.
            // 더 뒤에서 자른 컷은 줄을 덜어 닫는 선 안에 들 수 있으므로 행을 옮길 근거가 아니다
            // (`samples/issue10191/nested-merged-clean.hwpx` 117쪽: 한/글 2020도 행 130을
            // 앞 쪽에서 가르고 전체 142쪽이다).
            let fresh_cut_closing_rest = v.avail_for_rows
                - v.unreserved_outer_bottom
                - crate::renderer::hwpunit_to_px(
                    crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table),
                    self.dpi,
                )
                - consumed
                - cs_before;
            // 이 조각을 연 컷이 저장된 쪽 되감김을 이미 지나쳤으면 표는 저장할 때와 다른 자리에서
            // 나뉘었다. 그 뒤 행의 되감김도 같은 옛 쪽의 기록이므로, 행의 내용이 모두 들어가면 되감김에서
            // 끊지 않는다(한/글 2020: 문서 #592 28쪽은 행 2를 저장 4줄이 아니라 6줄에서 나누고,
            // 29쪽은 첫 줄 뒤 되감긴 행 10의 세 줄을 모두 담아 30쪽을 행 11부터 시작한다).
            // 저장된 쪽 배치에서 밀려 새 쪽 첫머리에서 시작한 표도 같다. 쪽 위에서 통째로 들어가는 표의
            // 되감김은 쪽 아래에서 시작하던 때의 기록이다(같은 출력: 문서 #652 32쪽).
            let opens_shifted_page = !is_continuation
                && st.current_items.is_empty()
                && st.current_height < 1.0
                && st.flow_shifted_from_stored_pages.get();
            if (opens_shifted_page || (is_continuation && r > cursor_row))
                && row_start_cut.is_empty()
                && !start_cut_is_block
                && !res.fully_consumed
                && res.hit_hard_break
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
            {
                let rest = avail_for_rows - consumed - cs_before;
                let whole_row = if opens_shifted_page {
                    layout_engine.row_cut_ignoring_page_frames(table, r, rest, styles)
                } else {
                    layout_engine.row_cut_past_abandoned_page_frames(
                        table,
                        (cursor_row, start_cut),
                        r,
                        rest,
                        styles,
                    )
                };
                if let Some((cut, height)) = whole_row {
                    // 뒤 문단의 저장 쪽 끝도 옛 배치의 것이다(문서 #592 30쪽 끝 문단의 셋째 줄).
                    st.set_flow_shifted_from_stored_pages(true);
                    res.end_cut = cut;
                    res.consumed_height = (height - padding).max(0.0);
                    res.hit_hard_break = false;
                    res.fully_consumed = true;
                }
            }
            // 나란한 칸 하나가 저장된 쪽 되감김에서 멈추면 그 되감김이 이 조각의 쪽 경계다. 다른 칸이
            // 남은 높이로 제 되감김을 넘겼으면 그 칸도 되감김에서 끝낸다(한/글 2020: 문서 #348 46·47쪽 —
            // 빈 줄 하나를 더 받으면 다음 쪽의 칸 안 글이 한 줄씩 위로 올라간다).
            if is_continuation
                && (r > cursor_row) == row_start_cut.is_empty()
                && !start_cut_is_block
                && !res.fully_consumed
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
            {
                if let Some(cut) = layout_engine.row_cut_at_shared_stored_page_frame(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ) {
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN SHARED_PAGE_FRAME r={r} {:?} -> {cut:?}",
                            res.end_cut
                        );
                    }
                    let height =
                        layout_engine.row_cut_content_height(table, r, row_start_cut, &cut, styles);
                    res.end_cut = cut;
                    res.consumed_height = (height - padding).max(0.0);
                    res.hit_hard_break = true;
                }
            }
            // 이어받은 행이 중첩 표를 품으면 위 예산은 본문 아래까지다(중첩 상자가 제 몫을 예약한다).
            // 그래도 비끝 조각은 닫는 선에서 닫으므로, 고른 컷을 그린 상자가 그 선을 넘으면 그 선을
            // 예산으로 다시 가른다. 앞당긴 칸이 모두 저장된 쪽 되감김에서 끝날 때만 새 컷을 쓴다
            // (한/글 2020: 문서 #348 38쪽 — 한 줄 더 받은 컷을 되감김으로 되돌리면 인쇄본과 같다.
            // 46쪽은 고른 컷이 이미 되감김에 있어 그대로 둔다).
            if is_continuation
                && r == cursor_row
                && !row_start_cut.is_empty()
                && !start_cut_is_block
                && !res.fully_consumed
                && fresh_cut_closing_rest > 0.0
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
                && layout_engine.row_cut_content_height(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ) > fresh_cut_closing_rest + 0.05
            {
                let (closing, closing_budget) = layout_engine.advance_row_cut_for_physical_band(
                    table,
                    r,
                    row_start_cut,
                    fresh_cut_closing_rest,
                    styles,
                );
                if closing
                    .end_cut
                    .iter()
                    .zip(row_start_cut)
                    .any(|(end, start)| end > start)
                    && layout_engine.row_cut_retreats_to_stored_page_frames(
                        table,
                        r,
                        &res.end_cut,
                        &closing.end_cut,
                        styles,
                    )
                {
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN CLOSING_LINE_REFIT r={r} rest={fresh_cut_closing_rest:.3} {:?} -> {:?}",
                            res.end_cut, closing.end_cut
                        );
                    }
                    res = closing;
                    budget = closing_budget;
                }
            }
            if is_continuation
                && r > cursor_row
                && row_start_cut.is_empty()
                && !res.fully_consumed
                && !res.hit_hard_break
                && res.end_cut.iter().all(|&cut| cut <= 1)
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                )
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
                && layout_engine.row_cut_content_height(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ) > fresh_cut_closing_rest + source_cell_rounding_slack
            {
                if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                    eprintln!(
                        "DIAG_SCAN DEFER_PAST_CLOSING_LINE r={r} rest={fresh_cut_closing_rest:.3} end_cut={:?}",
                        res.end_cut
                    );
                }
                end_row = r;
                return false;
            }
            let source_tail_query = table::scan::source_tail::SourceTailQuery {
                row: &row_query,
                row_start_cut,
                profile: &st.profile,
                terminal_response_before_empty_spacer,
                terminal_source_frame,
                continued_source_frame,
                opening_source_frame,
                mid_source_frame,
            };
            let table::scan::source_tail::SourceTailGate {
                enabled: source_tail_enabled,
                mid_frame_only,
            } = source_tail_query.gate(&res);
            let source_frame_owned =
                layout_engine.row_start_owns_stored_frame(table, r, row_start_cut, styles);
            let stored_opening_cut = (!is_continuation
                && r > cursor_row
                && row_start_cut.is_empty()
                && !rowspan_touched[r]
                && !v.source_frame_origin_unverified
                && !self.render_normalization.table_text_reflowed(table))
            .then(|| {
                layout_engine.stored_plain_opening_row_cut(
                    table,
                    r,
                    &res,
                    avail_for_rows - consumed - cs_before,
                    styles,
                )
            })
            .flatten();
            let mut uses_source_frame_tail = stored_opening_cut.is_some();
            if let Some(cut) = stored_opening_cut {
                budget = cut.consumed_height;
                res = cut;
            } else if source_tail_enabled {
                // Capacity can pass an authenticated source frame even when
                // its measured height is smaller. Such a boundary limits unit
                // ownership; it is not only a positive height extension.
                let source_frame_contracts_capacity =
                    stored_source_frame.as_ref().is_some_and(|frame| {
                        frame.hit_hard_break
                            && frame.end_cut.len() == res.end_cut.len()
                            && frame.end_cut != res.end_cut
                            && frame
                                .end_cut
                                .iter()
                                .zip(&res.end_cut)
                                .all(|(source, capacity)| source <= capacity)
                    });
                let source_tail_cut = if !is_continuation
                    && row_start_cut.is_empty()
                    && layout_engine.row_cut_passes_widened_opening_frame(
                        table,
                        r,
                        &res,
                        avail_for_rows - consumed - cs_before,
                    ) {
                    // 넓어진 첫 조각이 받은 줄을 저장 프레임의 옛 끝이 다시 내보내지 않는다.
                    None
                } else if source_frame_contracts_capacity {
                    stored_source_frame
                } else {
                    source_tail_query.candidate(&res, stored_source_frame)
                };
                if let Some(mut source_tail_cut) = source_tail_cut {
                    if let Some(correction) =
                        source_tail_query.mirrored_correction(&res, &source_tail_cut, padding)
                    {
                        source_tail_cut.end_cut = correction.end_cut;
                        source_tail_cut.consumed_height = correction.consumed_height;
                        source_tail_cut.fully_consumed = false;
                    }
                    let table::scan::source_tail::extension::SourceTailFit {
                        extension,
                        mid_extension_ok,
                        source_tail_owns_this_page,
                    } = source_tail_query.extension_fit(
                        &res,
                        &source_tail_cut,
                        mid_frame_only,
                        content_budget,
                    );
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN CUT_TAIL r={} enabled={} mid={} extension={:.3} fit={} owns={} candidate_height={:.3} candidate_fully={} candidate_cut={:?}",
                            r, source_tail_enabled, mid_frame_only, extension,
                            mid_extension_ok, source_tail_owns_this_page,
                            source_tail_cut.consumed_height, source_tail_cut.fully_consumed,
                            source_tail_cut.end_cut
                        );
                    }
                    if (source_frame_contracts_capacity || (extension > 0.5 && mid_extension_ok))
                        && source_tail_owns_this_page
                    {
                        // Downstream fit/retry decisions must reason in the
                        // same frame-sized budget as the cut.  The precise
                        // physical overfill is measured from the painted
                        // candidate below.
                        budget = source_tail_cut.consumed_height;
                        res = source_tail_cut;
                        uses_source_frame_tail = true;
                    }
                }
            }
            // 이어받은 행이 저장 줄의 다음 새 원점 재시작까지 이 쪽에 들어가면, 그것은 한/글이
            // 기록한 이 행의 다음 쪽 경계다. 남은 공간을 더 채우지 않고 그 컷에서 닫는다
            // (1613000 123·124쪽 표 2행: 용량 컷 [41,37]·[51,72], 저장 재시작 [40,37]·[51,70]).
            // 재시작이 용량 컷보다 뒤면 예산을 넘으므로 종전 용량 컷을 쓴다.
            let mut stored_restart_continuation_cut = false;
            if !row_start_cut.is_empty()
                && source_frame_owned
                && !uses_source_frame_tail
                && !res.fully_consumed
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && !rowspan_touched[r]
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
            {
                if let Some(cut) = layout_engine
                    .row_stored_restart_cut_after(table, r, row_start_cut, styles)
                    .filter(|cut| {
                        cut.len() == res.end_cut.len()
                            && cut
                                .iter()
                                .zip(&res.end_cut)
                                .all(|(stored, capacity)| stored <= capacity)
                    })
                {
                    let height =
                        layout_engine.row_cut_content_height(table, r, row_start_cut, &cut, styles);
                    budget = height;
                    res = crate::renderer::layout::table_layout::RowCutResult {
                        end_cut: cut,
                        hit_hard_break: true,
                        fully_consumed: false,
                        consumed_height: height,
                        physical_height: None,
                    };
                    stored_restart_continuation_cut = true;
                }
            }
            // [#2236 진단] 인트라 컷 시도 결과 — 동작 불변.
            if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                eprintln!(
                "DIAG_SCAN CUT_TRY r={} budget={:.1} padding={:.1} consumed_h={:.1} fully={} end_cut={:?}",
                r, budget, padding, res.consumed_height, res.fully_consumed, res.end_cut
            );
            }
            // 한 쪽의 기존 각주 위에서 가른 첫 조각은 표의 종료 바깥 여백을
            // 아직 소비하지 않는다. 칸 모두의 저장 되감김이 선언 상자를 닫고
            // 그 상자가 각주 영역 전에 들어갈 때에만 원본 컷과 물리 높이를 받는다.
            let existing_note_opening_band = (!is_continuation
                && cursor_row == 0
                && r > cursor_row
                && row_start_cut.is_empty()
                && st.profile.hwp5_stored_pagination_layout()
                && !st.profile.session_edited()
                && !v.source_frame_origin_unverified
                && v.existing_note_opening_rows.is_some()
                && v.unreserved_outer_bottom > 0.0
                && res.consumed_height > 0.0
                && !res.fully_consumed)
                .then(|| {
                    layout_engine.stored_joint_row_opening_height(
                        table,
                        r,
                        whole_row_fit_h,
                        row_start_cut,
                        &res.end_cut,
                        styles,
                    )
                })
                .flatten()
                .filter(|height| {
                    let frame_end = consumed + cs_before + height;
                    frame_end > avail_for_rows
                        && frame_end <= avail_for_rows + v.unreserved_outer_bottom
                        && frame_end <= v.avail_for_rows
                        && v.existing_note_opening_rows
                            .is_some_and(|rows| frame_end <= rows)
                });
            if let Some(height) = existing_note_opening_band {
                consumed += cs_before + height;
                end_row = r + 1;
                split_end_limit = res.consumed_height;
                split_end_cut = res.end_cut;
                end_row_height_override = Some(height);
                return false;
            }
            // Native HWP5의 empty-host → 1×1 child → 내부 표 형상은 child 본문의
            // 앞 몇 줄만 쪽 끝에 두면 실제 ink가 다음 internal table보다 한 쪽 먼저
            // 누출한다. 선행 묶음 전체가 새 본문에는 들어가는 경우에만, 현재 row를
            // 소비하지 않고 새 page에서 다시 시작한다 (86712 r27).
            if r > cursor_row
                && layout_engine.should_defer_fresh_rowbreak_wrapper_prefix(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    st.layout.body_area.height,
                    styles,
                )
            {
                if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                    eprintln!(
                        "DIAG_SCAN DEFER_WRAPPER_PREFIX r={} end_cut={:?}",
                        r, res.end_cut
                    );
                }
                end_row = r;
                return false;
            }
            if r == cursor_row && row_start_cut.is_empty() {
                if let Some(safe_end_cut) = layout_engine
                    .fresh_rowbreak_wrapper_safe_prefix_end_cut(
                        table,
                        r,
                        row_start_cut,
                        &res.end_cut,
                        styles,
                    )
                {
                    let safe_total = layout_engine.row_cut_content_height(
                        table,
                        r,
                        row_start_cut,
                        &safe_end_cut,
                        styles,
                    );
                    res.end_cut = safe_end_cut;
                    res.consumed_height = (safe_total - padding).max(0.0);
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN SAFE_WRAPPER_PREFIX r={} consumed_h={:.1} end_cut={:?}",
                            r, res.consumed_height, res.end_cut
                        );
                    }
                }
            }
            // 직접 저장한 HWPX 1×1 표는 첫 조각의 물리 높이를 마지막 글줄과
            // 다음 프레임의 vpos=0 문단과 함께 저장할 수 있다.
            // 일반 용량 계산이 그 경계 한 줄 앞에서 멈추면
            // 선언 프레임 상자가 현재 쪽에 들어갈 때에만 사용한다.
            // 종료 안 여백은 그 물리 조각에 남겨 중복 예약하지 않는다
            // (#7406, 34→35쪽).
            let mut saved_opening_frame_height = None;
            if r == cursor_row && !is_continuation && consumed == 0.0 {
                saved_opening_frame_height = layout_engine
                    .saved_single_cell_opening_frame_height(
                        table,
                        r,
                        row_start_cut,
                        &res.end_cut,
                        styles,
                    )
                    .filter(|height| *height <= avail_for_rows - cs_before + 0.5);
                if saved_opening_frame_height.is_none() {
                    if let Some((source_cut, frame_height)) = layout_engine
                        .saved_single_cell_opening_frame_tail(
                            table,
                            r,
                            row_start_cut,
                            &res.end_cut,
                            styles,
                        )
                    {
                        if frame_height <= avail_for_rows - cs_before + 0.5 {
                            budget = source_cut.consumed_height;
                            res = source_cut;
                            saved_opening_frame_height = Some(frame_height);
                        }
                    }
                }
            }
            if res.fully_consumed {
                // 온전한 끝 행이 저장 쪽의 하단을 넘으면 같은 컷이 수용한
                // 내용으로 물리 상자를 닫는다. 선언의 빈 잔여는 다음 쪽으로 넘기지 않는다.
                let closing_band = (v.blank_row_available_height() - consumed - cs_before).max(0.0);
                if v.owns_continued_source_bottom
                    && is_continuation
                    && r == cursor_row
                    && r + 1 == row_count
                    && !start_cut_is_block
                    && !row_start_cut.is_empty()
                    && !rowspan_touched[r]
                    && row_total > closing_band
                    && res.consumed_height > 0.0
                    && layout_engine.row_aligned_content_bottom(
                        table,
                        r,
                        res.consumed_height + padding,
                        closing_band,
                        styles,
                    ) <= closing_band
                {
                    if std::env::var_os("RHWP_DIAG_SCAN").is_some() {
                        eprintln!(
                            "DIAG_SCAN CLOSING_SOURCE_BAND r={r} physical={closing_band:.6} content={:.6}",
                            res.consumed_height + padding
                        );
                    }
                    plain_cut_owns_blank_band = true;
                    consumed += cs_before + closing_band;
                    end_row = r + 1;
                    end_row_height_override = Some(closing_band);
                    return false;
                }
                // 선언 첫 조각과 실제 본문 잔여가 같은 끝을 증언하면,
                // 완결한 행 내용은 그 상자 안에서 닫는다. 후속 쪽에서
                // 이 행의 빈 선언 꼬리를 다시 소비하지 않는다.
                let opening_frame = (!is_continuation
                    && cursor_row == 0
                    && r > cursor_row
                    && row_start_cut.is_empty()
                    && !rowspan_touched[r])
                    .then(|| {
                        layout_engine.completed_row_closes_opening_source_frame(
                            table,
                            r,
                            &res.end_cut,
                            row_total,
                            (avail_for_rows - consumed - cs_before).max(0.0),
                            styles,
                        )
                    })
                    .flatten();
                if let Some(height) = opening_frame {
                    consumed += cs_before + height;
                    end_row = r + 1;
                    end_row_height_override = Some(height);
                    split_end_cut.clear();
                    split_end_limit = 0.0;
                    return false;
                }
                // 빈 줄도 점유 상자를 보존한다. 앞 내용 뒤의 완전한 원본 빈 행은
                // 가시 글자의 고아 기준 대신 그 원본 상자와 실제 띠로 완결한다.
                let rest = (avail_for_rows - consumed - cs_before).max(0.0);
                if mt.allows_row_break_split()
                    && r > cursor_row
                    && !rowspan_touched[r]
                    && row_start_cut.is_empty()
                    && table::scan::row::ordinary_band_row_shape(table, r, row_total, self.dpi)
                    && layout_engine
                        .stored_empty_row_frame_height(table, r, styles)
                        .is_some_and(|height| height <= rest)
                    && res.consumed_height + padding <= rest
                {
                    consumed += cs_before + rest;
                    end_row = r + 1;
                    end_row_height_override = Some(rest);
                    split_end_cut.clear();
                    split_end_limit = 0.0;
                    return false;
                }
                // A reflowed row can exhaust its content before its declared physical
                // minimum fits. Cut the blank tail at the accepted page budget and
                // carry it with the exhausted content cursor; never force the full
                // carried height past the page or replay the already consumed units.
                let rest = (avail_for_rows - consumed - cs_before).max(0.0);
                if layout_engine.row_uses_reflow_physical_frame(table, r)
                    && (r == cursor_row && start_row_height_override.is_some()
                        || layout_engine
                            .reflow_row_physical_minimum(
                                table,
                                r,
                                mt.row_heights[r],
                                Some(&res.end_cut),
                                styles,
                            )
                            .is_some())
                    && mt.allows_row_break_split()
                    && row_total > rest + 0.5
                    && res.consumed_height + padding <= rest + 0.5
                    && rest > 0.5
                    && (r == cursor_row || rest >= MIN_TOP_KEEP_PX)
                {
                    consumed += cs_before + rest;
                    end_row = r + 1;
                    split_end_cut = res.end_cut;
                    split_end_limit = rest;
                    end_row_height_override = Some(rest);
                    return false;
                }
                // [#2097→#5714] 표를 **완결하는 마지막 행**이 콘텐츠는 잔여에 다
                // 들어가는데 선언 높이만 소폭 넘을 때, 한글은 행 밴드를 잔여로
                // 압축해 쪽을 완결한다(1741000 r14: 선언 80.3 → 밴드 69.7, 한글
                // 2024 PDF 실측 — p2 상단 새 행은 전체 높이, 말미 행만 압축).
                // f8c784235 가 삭제한 BOTTOM_SQUEEZE 계약의 말미-행 한정 복원:
                // 종전에는 앞 조각의 유령 tail 밴드가 다음 조각 첫 행을 눌러 이
                // 핀을 우연히 대신했는데, 그 밴드 이월을 #5714 가 막으면서 실제
                // 계약이 필요해졌다. 허용치·잔여 상한·콘텐츠 여유 하한은 삭제 전
                // 상수 그대로(1741000 실측 기반), 중간 블록의 압축/이월 판별
                // 불가(kps-ai 반증)는 말미-행 한정으로 배제한다.
                let squeeze_rest = (avail_for_rows - consumed - cs_before).max(0.0);
                // 실제 저장 쪽 경계의 물리 잔여 뒤에서는 종료 행의 모든 내용이
                // 현재 쪽 밴드에 들어가면 선언 빈 공간만 다음 쪽을 만들지 않는다.
                // 일반 종료 행의 수치 허용치를 넓히지 않고 같은 컷·안 여백을 소비한다.
                let stored_terminal_band_fits = is_continuation
                    && start_row_height_override.is_some()
                    && layout_engine.row_cut_starts_intra_paragraph_stored_frame(
                        table, cursor_row, start_cut, styles,
                    )
                    && squeeze_rest > 0.0
                    && res.consumed_height + padding <= squeeze_rest
                    && layout_engine.cells_starting_on_row(table, r).all(|cell| {
                        cell.paragraphs.iter().all(|para| {
                            para.controls.is_empty()
                                && !para.stored_text_partition_is_dirty()
                                && !para.line_segs.is_empty()
                                && para.line_segs.iter().all(|line| {
                                    line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                })
                        })
                    });
                let terminal_row_bottom_squeeze = r + 1 == row_count
                    && r > cursor_row
                    && mt.allows_row_break_split()
                    && !rowspan_touched[r]
                    && row_start_cut.is_empty()
                    && row_total > squeeze_rest + 0.5
                    && (stored_terminal_band_fits
                        || (row_total <= squeeze_rest + TERMINAL_ROW_BOTTOM_SQUEEZE_TOLERANCE_PX
                            && squeeze_rest <= TERMINAL_ROW_BOTTOM_SQUEEZE_MAX_REST_PX
                            && squeeze_rest - (res.consumed_height + padding)
                                >= TERMINAL_ROW_BOTTOM_SQUEEZE_MIN_HEADROOM_PX))
                    && !layout_engine.cells_starting_on_row(table, r).any(|cell| {
                        cell.paragraphs.iter().any(|paragraph| {
                            paragraph
                                .controls
                                .iter()
                                .any(|control| matches!(control, Control::Table(_)))
                        })
                    });
                if terminal_row_bottom_squeeze {
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                        "DIAG_SCAN TERMINAL_SQUEEZE r={} rest={:.1} row_total={:.1} content={:.1}",
                        r, squeeze_rest, row_total, res.consumed_height
                    );
                    }
                    consumed += cs_before + squeeze_rest;
                    r += 1;
                    end_row = r;
                    end_row_height_override = Some(squeeze_rest);
                    return true;
                }
                // [#8105] 병합 칸이 닿지 않는 일반 행은 내용이 쪽 끝 공간에 다 들면 선언 높이가 넘쳐도
                // 이 쪽에 둔다 — 한/글은 행 수용을 선언이 아니라 내용으로 정하고 그 상자를 닫는 선까지
                // 그린다(한/글 2020: 1613000 188쪽 행 26 «6. 모니터링» 선언 2614HU 34.9px, 남은 29.9px —
                // 아래 괘선 1040.6 = 닫는 선, 189쪽은 행 27 부터). 남는 선언 몫은 다음 조각이 행 자신의
                // 칸 선언으로 다시 재고, 1280HU 이하이면 쪽 경계에서 버린다.
                // [#8464] 수용 판정의 «내용»은 글줄 상자와 칸 안 여백 전체다 — 보이는 글자가 없는
                // 빈 줄도 줄 상자와 여백을 차지한다(한/글 2020: 새터민 보고서 111쪽 빈 간격 행
                // 줄 100 + 여백 282HU 가 남은 3.9px 에 안 들어 112쪽 첫머리로 간다). 남은 공간에
                // 25px 같은 하한은 없다(합성 `samples/issue8464`, 남은 17~20px 에서도 수용).
                // 이 근거는 자리차지 표의 것이다. 어울림 표는 같은 형상에서 한/글이 행을 넘긴
                // 사례가 있어(수산업법 시행령 별표 6, 남은 25.2px · 내용 19.8px) 종전 하한을 둔다.
                let declared_overflow_rest = (avail_for_rows - consumed - cs_before).max(0.0);
                // 행 선언의 합이 개체 높이를 넘는 저장 표에서 개체 높이는 첫 조각의 상자다.
                // 첫 조각이 이 행에서 닫히고 내용이 다 들면 남은 띠도 그 상자의 바닥까지 간다.
                // 다음 조각은 선언에서 이 띠를 뺀 나머지로 시작하므로, 바닥을 덜 내려 그리면
                // 다음 쪽의 뒤 내용이 그만큼 밀린다(docs 826 13·14쪽: 상자 15741HU).
                let stored_first_frame_box = (!is_continuation
                    && cursor_row == 0
                    && header_overhead == 0.0
                    && !table.common.treat_as_char
                    && mt.allows_row_break_split()
                    && (st.profile.hwp5_stored_pagination_layout()
                        || st.profile.hwpx_stored_layout())
                    && !st.profile.session_edited()
                    && !self.render_normalization.table_text_reflowed(table)
                    && layout_engine.stored_row_boxes_exceed_first_frame(table))
                .then(|| {
                    crate::renderer::hwpunit_to_px(table.common.height as i32, self.dpi)
                        - consumed
                        - cs_before
                });
                let stored_first_frame_rest = stored_first_frame_box.filter(|&rest| {
                    rest > declared_overflow_rest
                        && rest < row_total
                        && st.current_height + consumed + cs_before + rest
                            <= st.base_available_height()
                                - st.current_footnote_height
                                - st.current_zone_y_offset
                                - st.current_bottom_fixed_exclusion
                });
                // 선언이 넘치는 행의 내용도 비끝 조각의 닫는 선(본문 아래 − 바깥 아래 여백 −
                // 100HU, `noAdjust` 표는 0) 안에 들어야 이 쪽에 남는다. 합성 표를 한/글 2020 으로
                // 인쇄하면 남은 자리가 내용(줄 1150 + 안 여백 282HU)보다 98HU 클 때 행을 넘기고
                // 102HU 클 때 받는다. 바깥 여백(0·141·283HU)과 반복 머리행 유무는 이 경계를
                // 옮기지 않는다. 저장된 첫 조각 상자는 그 자체가 닫는 선이다.
                let content_closing_rest = match stored_first_frame_rest {
                    Some(rest) => rest,
                    None if st.profile.hwp5_stored_pagination_layout()
                        || st.profile.hwpx_stored_layout() =>
                    {
                        content_closing_avail - consumed - cs_before
                    }
                    None => declared_overflow_rest,
                };
                let declared_overflow_rest =
                    stored_first_frame_rest.unwrap_or(declared_overflow_rest);
                let page_rest_admits_content_row = matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::TopAndBottom
                ) || declared_overflow_rest >= MIN_TOP_KEEP_PX;
                // 행이 하나뿐인 표의 저장 개체 높이가 남은 자리에 들면 표는 나뉘지 않고 그 높이에서
                // 닫힌다(문서 이슈 #788 2쪽: 칸 선언 45824HU, 개체 45541HU, 남은 자리 45542HU).
                let whole_object_closes_here = row_count == 1
                    && !is_continuation
                    && !st.profile.session_edited()
                    && (st.profile.hwp5_stored_pagination_layout()
                        || st.profile.hwpx_stored_layout())
                    && !self.render_normalization.table_text_reflowed(table)
                    && res.fully_consumed
                    && table.common.height > 0
                    && crate::renderer::hwpunit_to_px(table.common.height as i32, self.dpi)
                        <= avail_for_rows - consumed - cs_before;
                if mt.allows_row_break_split()
                    && page_rest_admits_content_row
                    && !whole_object_closes_here
                    // 표가 시작하는 쪽의 첫 행도 같다. 행이 하나뿐인 표는 이 행이 마지막 행이다.
                    && (r > cursor_row || !is_continuation)
                    && !rowspan_touched[r]
                    && row_start_cut.is_empty()
                    && !res.end_cut.is_empty()
                    && row_total > declared_overflow_rest
                    // 내용은 칸마다 자기 안 여백과 함께 잰다. 행의 최대 안 여백을 다른 칸의
                    // 내용에 더하면 실제로 어느 칸도 차지하지 않는 높이가 된다(#10235
                    // LIPS 공고 19쪽: 내용 칸 여백 141+141HU · 제목 칸 283+283HU).
                    && layout_engine.row_content_fits_page_rest(
                        layout_engine.page_rest_row_content_height(
                            table,
                            r,
                            &res.end_cut,
                            styles,
                        ),
                        content_closing_rest,
                    )
                {
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN DECLARED_OVERFLOW_ROW r={} rest={:.1} row_total={:.1} content={:.1}",
                            r, declared_overflow_rest, row_total, res.consumed_height
                        );
                    }
                    consumed += cs_before + declared_overflow_rest;
                    end_row = r + 1;
                    // 내용이 다 들었고 선언이 저장·측정 경계의 차이(0.5px)만 넘으면 온전한 행이다.
                    // 다음 쪽으로 이을 꼬리가 없으므로 컷을 남기지 않고 닫는 선에서 닫는다.
                    if res.fully_consumed && row_total <= declared_overflow_rest + 0.5 {
                        end_row_height_override = Some(declared_overflow_rest);
                        return false;
                    }
                    split_end_cut = res.end_cut;
                    split_end_limit = declared_overflow_rest;
                    end_row_height_override = Some(declared_overflow_rest);
                    return false;
                }
                // [#2236] rowspan 블록 중간 행 밴드 컷: 행 자체 콘텐츠는 예산 안에
                // 전부 들어가지만(fully_consumed) 행 높이가 rowspan 이웃/선언으로
                // 늘어나 행 전체는 예산 초과인 경우, 한글은 쪽 경계에서 행 밴드를
                // 컷해 페이지를 본문 높이 끝까지 채운다 (21761835 p1/p3/p5 경계
                // 낭비 157/37/39px, 한글 PDF는 매 경계 만충). 콘텐츠-소진 컷을
                // 밴드 컷으로 수용 — RowBreak + rowspan 걸침 행 한정.
                let complete_cut_band = row_query
                    .complete_cut_band_height(&res.end_cut, avail_for_rows - consumed - cs_before);
                // 저장된 첫 조각 상자가 이 행의 내용 뒤, 선언 끝 앞에서 닫히면 행이 나뉜 자리를
                // 원본이 증명한다. 그때는 한 줄뿐인 내용에도 최소 높이를 요구하지 않는다
                // (문서 이슈 #331 2쪽: 상자 70,065HU 가 행 9 의 32px 에서 닫히고 18px 이 3쪽에 남는다).
                let first_frame_cuts_row = stored_first_frame_box.is_some_and(|rest| {
                    res.fully_consumed
                        && res.consumed_height + padding <= rest
                        && rest + 0.5 < row_total
                });
                let band_cut_ok = rowspan_touched[r]
                    && mt.allows_row_break_split()
                    && r > cursor_row
                    && !res.end_cut.is_empty()
                    && (res.consumed_height >= MIN_TOP_KEEP_PX || first_frame_cuts_row)
                    && budget >= MIN_TOP_KEEP_PX
                    && row_total > budget + 0.5
                    && complete_cut_band.is_some();
                if band_cut_ok {
                    end_row = r + 1;
                    // 이 행에서 닫히는 저장 글줄 병합 칸의 줄이 쪽 끝에 다 들지 않으면
                    // 상자는 들어간 마지막 줄에서 닫히고 남은 줄이 다음 조각으로 간다.
                    let ordinary_content = res.consumed_height + padding;
                    if let Some(band) = row_start_cut
                        .is_empty()
                        .then(|| {
                            layout_engine.stored_ending_span_line_band(
                                table,
                                r,
                                cursor_row,
                                start_cut,
                                start_row_height_override,
                                &mt.row_heights,
                                avail_for_rows - consumed - cs_before,
                                styles,
                            )
                        })
                        .flatten()
                        .filter(|band| *band + 0.1 >= ordinary_content)
                    {
                        split_end_cut = res.end_cut.clone();
                        split_end_limit = band;
                        end_row_height_override = Some(band);
                        consumed += cs_before + band;
                        if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                            eprintln!(
                                "DIAG_SCAN SPAN_LINE_CUT r={} band={:.1} content={:.1} row_total={:.1}",
                                r, band, res.consumed_height, row_total
                            );
                        }
                        return false;
                    }
                    let physical_band = row_start_cut
                        .is_empty()
                        .then(|| {
                            layout_engine.stored_complete_row_cut_band(
                                table,
                                r,
                                &res.end_cut,
                                avail_for_rows - consumed - cs_before,
                                styles,
                            )
                        })
                        .flatten();
                    // 저장 셀 내용이 모두 남은 물리 띠에 들어가고, 선언 높이가 그 띠를 말미 행
                    // 압축 허용치 이내로만 넘고, 이 행을 지나 이어지는 걸침 칸이 없으면 한컴은
                    // 행 밴드를 띠로 압축해 이 쪽 끝에서 닫는다. 남은 빈 띠는 다음 쪽으로 넘기지
                    // 않는다. 한/글 2020 PDF 실측(선언 − 띠): 21761835 56행 4.8px·1342000
                    // 115행 1.1px·56행 9.9px 는 닫히고 다음 쪽이 다음 행으로 시작하며,
                    // 1342000 43행 15.5px 는 다음 쪽 첫머리에 빈 띠가 남는다.
                    // 이 행에서 닫히는 원본 병합 칸의 내용도 같은 실제 상자에 들어가면
                    // 그 칸을 완결한다. 다른 칸의 남은 높이는 수용한 행 원장으로 뒤 행이
                    // 다시 계산하며, 이미 끝난 이 행의 빈 꼬리로 예약하지 않는다.
                    if let Some(band) = physical_band.filter(|band| {
                        row_query.complete_source_band_can_close(whole_row_fit_h, row_total, *band)
                    }) {
                        end_row_height_override = Some(band);
                        consumed += cs_before + band;
                        if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                            eprintln!(
                                "DIAG_SCAN BAND_CLOSE r={} band={:.1} content={:.1} row_total={:.1}",
                                r, band, res.consumed_height, row_total
                            );
                        }
                        return false;
                    }
                    split_end_cut = res.end_cut.clone();
                    split_end_limit = budget.max(res.consumed_height);
                    // 종료 프레임의 prefix도 같은 물리 상자를 뺀다. 내용 전진만
                    // 예약하면 뒤 단계에서 안 여백을 앞 행의 몫으로 잘못 옮긴다.
                    let physical = physical_band.unwrap_or_else(|| {
                        complete_cut_band.expect("실제 컷이 들어가는 밴드만 수용한다")
                    });
                    end_row_height_override = Some(physical);
                    consumed += cs_before + physical;
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN BAND_CUT r={} limit={:.1} content={:.1} row_total={:.1}",
                            r, split_end_limit, res.consumed_height, row_total
                        );
                    }
                    return false;
                }
                // 병합 칸이 닿는 이어진 조각의 끝 행은 내용이 조각을 닫는 선 안에 다 들면
                // 그 선에서 닫고, 다음 조각은 다음 행부터 잇는다. 나눌 수 없는 행에 적용하던
                // 규칙(RSPAN_CLOSE)과 같다. 칸 문단이 둘이라 행을 나눌 수 있다는 사실은 이 행을
                // 통째로 넘길 근거가 아니다(제2기 지역사회복지계획 357쪽 행 118: 선언 35.32,
                // 남은 32.97, 내용 31.55, 닫는 선 31.64px — 한/글 2020 은 357쪽에서 닫는다).
                // 이 행에서 끝나는 병합 칸은 같은 상자에서 내용을 완결해야 한다.
                let span_shape = row_query.band_shape();
                let closing_box = (avail_for_rows - consumed - cs_before)
                    - v.unreserved_outer_bottom
                    - crate::renderer::hwpunit_to_px(
                        crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table),
                        self.dpi,
                    );
                let spanned_row_closes = rowspan_touched[r]
                    && v.is_continuation
                    && r > cursor_row
                    && row_start_cut.is_empty()
                    && mt.allows_row_break_split()
                    && !res.end_cut.is_empty()
                    && row_total > closing_box
                    && span_shape.has_prior_rowspan_cover
                    && !span_shape.row_has_nested
                    && (st.profile.hwp5_stored_pagination_layout()
                        || st.profile.hwpx_stored_layout())
                    && !st.profile.session_edited()
                    && layout_engine
                        .stored_complete_row_cut_band(table, r, &res.end_cut, closing_box, styles)
                        .is_some()
                    && row_query.complete_source_band_can_close(
                        whole_row_fit_h,
                        row_total,
                        closing_box,
                    );
                if spanned_row_closes {
                    consumed += cs_before + closing_box;
                    end_row = r + 1;
                    end_row_height_override = Some(closing_box);
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN SPANNED_ROW_CLOSE r={} box={:.2} content={:.2} row_total={:.2}",
                            r,
                            closing_box,
                            res.consumed_height + padding,
                            row_total
                        );
                    }
                    return false;
                }
                // 위 밴드 컷이 받지 않은 행 중, 앞 행의 병합 칸 안쪽에만 있는 행은 글줄과
                // 안 여백이 남은 높이에 다 들어가면 이 쪽에서 남은 높이로 끝난다. 다음
                // 쪽은 다음 행이 선언 높이로 시작하고, 남는 빈 띠의 크기는 조건이 아니다
                // (한/글 2020 합성 `samples/rowspan-band-fit`: 줄간격·안 여백·글자 크기를 바꾼
                // 네 계열에서 문턱은 늘 «내용 + 안 여백 ≤ 남은 높이»). 병합 칸이 이 행에서
                // 시작하거나 끝나면 그 칸의 남은 내용을 같은 행의 컷으로 이어야 하므로 제외한다.
                let band_rest = (avail_for_rows - consumed - cs_before).max(0.0);
                let covered_row_closes = rowspan_touched[r]
                    && !table::scan::row::row_bounds_a_rowspan(table, r)
                    && mt.allows_row_break_split()
                    && r > cursor_row
                    && res.fully_consumed
                    && !res.end_cut.is_empty()
                    && row_total > band_rest + 0.5
                    && table::scan::row::row_box_fits(res.consumed_height + padding, band_rest);
                if covered_row_closes {
                    consumed += cs_before + band_rest;
                    r += 1;
                    end_row = r;
                    end_row_height_override = Some(band_rest);
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN COVERED_ROW_CLOSE r={} rest={:.1} content={:.1} row_total={:.1}",
                            r - 1,
                            band_rest,
                            res.consumed_height,
                            row_total
                        );
                    }
                    return false;
                }
                // A terminal response immediately followed by a no-text/no-control row can
                // exceed the composed row metric only by the measured-versus-stored
                // row drift.  Use that exact drift rather than a template allowance.
                let stored_terminal_response_tail_fits = r > cursor_row
                    && terminal_response_before_empty_spacer
                    && (uses_source_frame_tail
                        || mt.row_heights.get(r).is_some_and(|stored_height| {
                            row_total <= budget + (row_total - *stored_height).max(0.0) + 0.5
                        }));
                let two_line_terminal_response_source_frame_fits =
                    two_line_terminal_response_source_frame.is_some_and(|source_frame_height| {
                        row_total <= budget + source_frame_height + 0.5
                    });
                // 전체 내용이 들어간 행을 저장·측정 경계의 반올림 차이만으로 다음 쪽에
                // 다시 시작하지 않는다. 기존 0.5px 경계 안에서도 내용과 안 여백은
                // 실제 예산에 들어가야 하며, 선언 높이는 줄이지 않고 그대로 예약한다.
                let whole_row_rounding_fits = row_start_cut.is_empty()
                    && consumed + cs_before + row_total <= avail_for_rows + 0.5
                    && res.consumed_height + padding <= avail_for_rows - consumed - cs_before;
                // This stored row has no continuing source frame: the existing
                // band path discards its blank tail and paints the accepted box.
                // Test alignment inside that same box, not the larger declaration.
                // Source-owned cuts and ordinary carried bands keep their original
                // alignment frame and continuation-space contract.
                let discards_stored_blank_band = storage_records_page_cuts
                    && !rowbreak_row_has_internal_saved_vpos_reset(table, r)
                    && !layout_engine.native_stored_row_has_text_frame_boundary(table, r, styles);
                // 내용이 끝난 저장 행의 빈 띠는 실제 물리 하단에서 닫는다.
                // 내용 수용에만 허용한 줄 끝 여유를 상자 높이에 더하지 않는다.
                let stored_band_available = if discards_stored_blank_band {
                    v.blank_row_available_height().min(avail_for_rows)
                } else {
                    avail_for_rows
                };
                let accepted_band_height = if discards_stored_blank_band {
                    row_total.min((stored_band_available - consumed - cs_before).max(0.0))
                } else {
                    row_total
                };
                let physical_band = (avail_for_rows - consumed - cs_before).max(0.0);
                let fresh_reflow_minimum_band = r == cursor_row
                    && owns_plain_row_frame
                    && reflow_minimum.is_some()
                    && row_total > physical_band
                    && physical_band > 0.0
                    && ordinary_band_content_fits(
                        &res.end_cut,
                        res.consumed_height,
                        true,
                        layout_engine.row_aligned_content_bottom(
                            table,
                            r,
                            res.consumed_height + padding,
                            physical_band,
                            styles,
                        ),
                        physical_band,
                        self.dpi,
                    );
                if fresh_reflow_minimum_band {
                    // 내용 완료와 물리 최소 완료는 다르다. 빈 꼬리도 같은 행의
                    // 실제 수용 상자로 나누고 다음 조각에서 정확한 잔여를 소비한다.
                    end_row = r + 1;
                    split_end_cut = res.end_cut.clone();
                    split_end_limit = physical_band;
                    end_row_height_override = Some(physical_band);
                    consumed += cs_before + physical_band;
                // 단일 유닛 행 — 분할 불가, 페이지 시작이면 강제, 아니면 다음으로.
                } else if r == cursor_row {
                    consumed += cs_before + row_total;
                    end_row = r + 1;
                } else if table_storage_declares_splits
                    && layout_engine.stored_single_line_row_is_fragmentable(table, r, styles)
                    && !rowspan_touched[r]
                    && layout_engine
                        .stored_ordinary_row_cut_height(
                            table,
                            r,
                            row_start_cut,
                            &res.end_cut,
                            styles,
                        )
                        .is_some_and(|height| {
                            // 선언 높이 초과 경로와 같은 HWPUNIT 경계로 판정한다.
                            layout_engine.row_content_fits_page_rest(
                                height,
                                avail_for_rows - consumed - cs_before,
                            )
                        })
                {
                    // 한 줄은 온전히 소유하고, 선언 높이의 빈 꼬리만 다음 쪽으로 넘긴다.
                    // 내용 컷과 실제 물리 상자는 refit 뒤 공통 쪽 경계에서 확정한다.
                    // 빈 꼬리를 따로 이월하는 근거는 표의 저장 셀 되감김(한컴이 기록한 쪽
                    // 컷)이다. 그런 기록이 없는 표에서 한컴은 선언 높이가 안 들어가는 한 줄
                    // 행을 통째로 다음 쪽에 넘긴다(1480000 표 18 76행: 52쪽 띠 17.5px <
                    // 선언 18.9px, 한컴 정본 53쪽이 76행으로 시작).
                    let physical = avail_for_rows - consumed - cs_before;
                    end_row = r + 1;
                    split_end_cut = res.end_cut.clone();
                    split_end_limit = res.consumed_height;
                    end_row_height_override = Some(physical);
                    consumed += cs_before + physical;
                } else if whole_row_rounding_fits {
                    consumed += cs_before + row_total;
                    r += 1;
                    end_row = r;
                    return true;
                } else if stored_terminal_response_tail_fits
                    || two_line_terminal_response_source_frame_fits
                {
                    consumed += cs_before + row_total;
                    end_row = row_count;
                } else if mt.allows_row_break_split()
                    && r > cursor_row
                    && (!rowspan_touched[r] || physical_minimum_splittable)
                    && table::scan::row::ordinary_band_row_shape(table, r, row_total, self.dpi)
                    && ordinary_band_content_fits(
                        &res.end_cut,
                        res.consumed_height,
                        owns_plain_row_frame,
                        layout_engine.row_aligned_content_bottom(
                            table,
                            r,
                            res.consumed_height + padding,
                            accepted_band_height,
                            styles,
                        ),
                        stored_band_available - consumed - cs_before,
                        self.dpi,
                    )
                {
                    // [#5585] 일반 행의 밴드 컷: «쪽 경계에서 나눔»(값 2) 표에서 행 **내용과
                    // 안 여백**은 남은 쪽에 다 들어가는데 선언 행 높이만 넘칠 때, 한글은 행을
                    // 통째로 넘기지 않고 내용을 이 쪽에 둔 채 쪽 경계에서 행을 자른다.
                    // 선언 높이의 남은 빈 밴드는 다음 쪽 첫머리로 이어진다(148776468 14→15쪽:
                    // 한글 2020 PDF 는 행 3 의 내용을 14쪽에 두고 15쪽 행 4 를 빈 밴드만큼
                    // 내려 시작한다 — 통째 이월하던 rhwp 는 14쪽에 186px 를 비워 18쪽).
                    // 내용 컷의 budget과 실제 수용한 물리 밴드는 구분한다. 내용과 안 여백이
                    // 들어가는 것을 위에서 확인했으므로, 이어질 행은 남은 물리 공간 전체를
                    // 예약·배치하고 선언 높이의 나머지를 다음 조각으로 넘긴다.
                    // (한글 14쪽 행 밴드 178px · 15쪽 빈 밴드
                    // 17px, 선언 196.3px). 표를 끝내는 마지막 행이면 이어질 물리 행이 없으므로
                    // 빈 밴드는 쪽 경계에서 끝난다(#5714 와 같은 계약).
                    end_row = r + 1;
                    // 원본 저장 표의 셀 사다리가 한/글의 쪽 컷을 적어 두었는데 이 행에는 되감김이
                    // 없으면, 한/글은 이 행을 가르지 않았다 — 내용은 이 쪽에서 끝나고 선언 높이의
                    // 남은 빈 밴드는 쪽 경계에서 사라진다. 다음 쪽 첫머리로 밴드를 넘기면 그만큼
                    // 다음 행이 내려가 쪽마다 어긋남이 쌓인다(2025 행정업무운영 편람 부록 103×2
                    // 행 30: 내용 334.5 · 선언 379.8, 한/글 정본 333쪽은 행 31 이 표 머리 바로
                    // 아래(괘선 154.9)에서 시작한다).
                    if discards_stored_blank_band {
                        let rest = stored_band_available - consumed - cs_before;
                        consumed += cs_before + rest;
                        end_row_height_override = Some(rest);
                        return false;
                    }
                    split_end_cut = res.end_cut.clone();
                    split_end_limit = budget.max(res.consumed_height);
                    if r + 1 < row_count {
                        let physical_band = avail_for_rows - consumed - cs_before;
                        end_row_height_override = Some(physical_band);
                        consumed += cs_before + physical_band;
                    } else {
                        consumed += cs_before + split_end_limit;
                    }
                    if std::env::var("RHWP_DIAG_SCAN").is_ok() {
                        eprintln!(
                            "DIAG_SCAN ORDINARY_BAND_CUT r={} content={:.1} padding={:.1} row_total={:.1}",
                            r, res.consumed_height, padding, row_total
                        );
                    }
                } else {
                    end_row = r;
                }
                return false;
            }
            // 분할 행의 표시 높이(per-cell content+visible pad). advance_row_cut 의
            // consumed_height 는 패딩을 제외하므로, 좁은 #2439 strict 경로의 orphan
            // 판정은 렌더러가 실제로 그리는 이 높이를 사용한다(content 24px + pad 3.8px).
            if !res.fully_consumed && !res.hit_hard_break && !rowspan_touched[r] {
                let available = (v.blank_row_available_height() - consumed - cs_before).max(0.0);
                if let Some(band) = layout_engine
                    .reflow_nested_opening_minimum_band(
                        table,
                        r,
                        row_start_cut,
                        &res.end_cut,
                        available,
                        styles,
                    )
                    .or_else(|| {
                        layout_engine.reflow_text_host_opening_band(
                            table,
                            r,
                            row_start_cut,
                            &res.end_cut,
                            available,
                            true,
                            styles,
                        )
                    })
                {
                    res.physical_height = Some(band.parent_height);
                }
            }
            let split_total = saved_opening_frame_height.unwrap_or_else(|| {
                res.physical_height.unwrap_or_else(|| {
                    layout_engine.row_cut_content_height(
                        table,
                        r,
                        row_start_cut,
                        &res.end_cut,
                        styles,
                    )
                })
            });
            let source_blank_band = layout_engine
                .stored_nested_plain_cut_frame_extra(table, r, row_start_cut, &res.end_cut, styles)
                .map(|extra| {
                    (split_total + extra).min(
                        (v.blank_row_available_height().min(avail_for_rows) - consumed - cs_before)
                            .max(0.0),
                    )
                })
                .filter(|height| *height > split_total);
            // 중첩 표를 가른 조각은 행의 선언 높이가 닿는 한 남은 쪽 공간의 끝에서 닫힌다.
            // 칸 정렬이 있는 한 칸 표의 중간 조각은 앞 상자들을 뺀 나머지로 닫으므로 여기서
            // 높이를 고정하지 않는다(문서 이슈 #866 108쪽).
            let single_cell_box_ledger_owns_band = is_continuation
                && table.cells.first().is_some_and(|cell| {
                    layout_engine.aligned_single_cell_cut_splits_nested_tables(
                        cell,
                        table,
                        styles,
                        row_start_cut,
                        &res.end_cut,
                    )
                });
            let source_blank_band = source_blank_band.or_else(|| {
                let rest =
                    (v.blank_row_available_height().min(avail_for_rows) - consumed - cs_before)
                        .max(0.0);
                (mt.allows_row_break_split()
                    && !table.common.treat_as_char
                    && !rowspan_touched[r]
                    && !single_cell_box_ledger_owns_band
                    && !st.profile.session_edited()
                    && !self.render_normalization.table_text_reflowed(table)
                    && rest > split_total
                    // 1열 표의 가운데 정렬 끝 행은 배치가 남은 쪽 상자와 내용 정렬을 함께
                    // 정한다(pinned_end_row, 9038 44쪽). 높이를 앞서 고정하면 정렬을 잃는다.
                    && !(table.col_count == 1
                        && table.row_count > 1
                        && table.cells.iter().any(|cell| {
                            usize::from(cell.row) == r
                                && cell.vertical_align
                                    == crate::model::table::VerticalAlign::Center
                        }))
                    && layout_engine.row_cut_splits_nested_table_rows(
                        table,
                        r,
                        &res.end_cut,
                        styles,
                    ))
                .then(|| {
                    // 앞 쪽들이 이미 쓴 몫을 뺀 선언 높이까지만 빈 띠를 그린다.
                    let declared = table
                        .cells
                        .iter()
                        .filter(|cell| usize::from(cell.row) == r && cell.row_span == 1)
                        .map(|cell| crate::renderer::hwpunit_to_px(cell.height as i32, self.dpi))
                        .fold(0.0, f64::max);
                    let used = if row_start_cut.iter().any(|&unit| unit > 0) {
                        layout_engine.row_cut_content_height(table, r, &[], row_start_cut, styles)
                    } else {
                        0.0
                    };
                    rest.min(declared - used)
                })
                .filter(|height| *height > split_total)
            });
            let split_total = source_blank_band.unwrap_or(split_total);
            // [#3738 Stage 15] native HWP5의 RowBreak 표에 저장된 셀 내부 reset은
            // 같은 row의 앞부분을 현재 쪽 끝에 두고 tail을 다음 쪽에서 재개하라는
            // 물리 경계다. 이때 content-only 첫 cut은 25px orphan 경계에 몇 px
            // 못 미칠 수 있지만, 실제로 보이는 셀 조각은 top/bottom padding까지
            // 포함해 경계를 충족한다. content-only guard로 통째 이월하면 표 24의
            // row 4가 p77에서 재배치되어 그림 51까지 다음 쪽으로 밀린다. native
            // HWP5·비-TAC·RowBreak·같은 row의 stored reset·앞선 행이 이미 있는
            // 경우, 그리고 HWPX Q5의 saved-frame response tail에 한정해 #2439와
            // 같은 painted-height 판정을 사용한다.
            let row_split_min_keep_uses_painted_height = strict_painted_bottom_fit
            || native_hwp5_internal_reset_row_tail
            || uses_source_frame_tail
            || native_short_parent_child_splittable
            // [#6860] 문단 경계의 저장 reset도 한컴이 첫 줄을 남긴 증거다.
            // 24px 내용 + 3.8px 패딩은 25px 최소 표시 높이를 만족한다.
            // 일반 고아 줄 기준이나 아래의 실제 페이지 예산 검사는 완화하지 않는다.
            || (st.profile.hwpx_stored_layout()
                && mt.allows_row_break_split()
                && res.consumed_height > 0.5
                && row_has_stored_cross_paragraph_zero_reset(table, r));
            // [#6035] HWPX 저장 사다리가 이 행을 **쪽 경계에서 줄 단위로 나눈
            // 흔적**(셀 문단의 비전진 동일-vpos 연속 seg 쌍, 좌우분할 아님)을
            // 담고 있으면, 완결 유닛 ≥1 컷에 25px 고아 가드를 적용하지 않는다 —
            // 한글은 그 자리에서 한 줄만 남기는 분할을 실제로 수행했다(2804253
            // 5쪽: 잔여 41.3px 에 '다. 원자재…' 첫 줄 20.8px 유지 — 저장 ladder
            // 0/1560/1560, rhwp 는 행 통째 이월로 5쪽 하단 31pt 공백 + 총 12쪽
            // vs 한글 11쪽). 큰 글줄(10pt+)에서는 한 줄이 25px 미만이라 정상
            // 줄-단위 분할이 상시 기각되는 구조였다. 저장 흔적 없는 행과 예산
            // 초과 컷(아래 재시도/이월 판정)은 종전 그대로다.
            let cellbreak_complete_unit_keep = st.profile.hwpx_stored_layout()
                && mt.allows_row_break_split()
                && res.consumed_height > 0.5
                && res.end_cut.iter().any(|units| *units > 0)
                && row_has_stored_same_vpos_split_signal(table, r);
            // Paragraph-local zero positions alone do not prove a page reset.
            // Require independently stored row boxes to exceed the original
            // object frame as well: that frame then describes a fragment, not
            // the entire table. Keep the complete unit at its saved boundary
            // without weakening the actual fragment-height budget below.
            let stored_row_boxes_exceed_object_frame =
                layout_engine.stored_row_boxes_exceed_first_frame(table);
            let stored_plain_reset_boundary_keep = (st.profile.hwp5_stored_pagination_layout()
                || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && !self.render_normalization.table_text_reflowed(table)
                && stored_row_boxes_exceed_object_frame
                && mt.allows_row_break_split()
                && res.consumed_height > 0.5
                && (layout_engine.row_cut_ends_at_plain_text_saved_reset(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ) || layout_engine.row_cut_ends_at_saved_zero_origin_frame(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ) || layout_engine
                    .row_cut_first_source_frame_height(
                        table,
                        r,
                        row_start_cut,
                        &res.end_cut,
                        styles,
                    )
                    .is_some());
            // [Task #713] sliver(orphan) 회피 — 일반 표는 기존 content-only 기준을
            // 유지한다. 패딩 포함 painted 기준은 좁은 #2439 strict 표, saved internal
            // reset, 그리고 선언 높이보다 큰 1×1 child가 실제 multi-unit으로 검증된
            // native short parent에만 적용한다. 마지막 경우는 PDF가 border·label과
            // 함께 보이는 첫 child line을 현재 쪽 owner로 고정하지만 content-only
            // 높이가 25px에 근소하게 못 미치는 76076 p81→82 구조다.
            // [#6307 landscape 경계 분할] 흡수 형상에서 분할로 돌린 행의 컷은 한컴처럼
            // 본문 하한 밴드로 남는다 — 남는 밴드(avail-consumed ≥ 고아 기준)가
            // 실제 painted 높이이므로 content-only 기각을 적용하지 않는다.
            let landscape_boundary_band_keep = landscape_boundary_splittable
                && res.consumed_height > 0.5
                && res.end_cut.iter().any(|units| *units > 0)
                && (avail_for_rows - consumed - cs_before) >= MIN_TOP_KEEP_PX;
            // 두 칸 이상이 같은 자리에서 처음 되감기고 그 다음 줄이 전진한 저장 쪽 경계다.
            let joint_first_restart_cut = !st.profile.session_edited()
                && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && row_start_cut.is_empty()
                && res.consumed_height > 0.5
                && !self.render_normalization.table_text_reflowed(table)
                && layout_engine.row_cut_ends_at_joint_first_restart(
                    table,
                    r,
                    &res.end_cut,
                    styles,
                );
            // [#6761] 저장 사다리가 이 행을 **첫 줄 뒤에서** 나눈 자리(셀 첫 줄 `vpos=0` 다음
            // 줄도 0)와 이번 컷이 보이는 모든 셀에서 같은 unit 이면, 한컴이 그 자리에 한 줄만
            // 남긴 분할이다 — 25px 고아 기준은 그 한 줄(10pt 17.6px)을 늘 기각한다.
            // `1480000-201900042 <표 2-5>` r=3: 컷 [1,1] = 저장 되감김 [1,1], 기각하면 행 전체가
            // 다음 쪽으로 가 그 쪽 마지막 줄이 본문 바닥을 13px 넘는다.
            // 저장값이 모두 0 인 입력과 가르도록 한 셀 이상에서 되감긴 줄 다음 seg 의 전진을
            // 요구하고, 컷이 저장 경계와 하나라도 다르면 종전 기준을 그대로 쓴다.
            let stored_zero_origin_rewind_keep = (st.profile.hwp5_stored_pagination_layout()
                || st.profile.hwpx_stored_layout())
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && row_start_cut.is_empty()
                && res.consumed_height > 0.5
                && {
                    let rewinds =
                        layout_engine.row_stored_zero_origin_rewind_unit_indices(table, r, styles);
                    let visible = layout_engine.row_visible_source_cell_flags(table, r, styles);
                    let visible_indices: Vec<usize> = visible
                        .iter()
                        .enumerate()
                        .filter(|(_, shown)| **shown)
                        .map(|(idx, _)| idx)
                        .collect();
                    (!visible_indices.is_empty()
                        && visible_indices.iter().all(|idx| {
                            let cut = res.end_cut.get(*idx).copied().unwrap_or(0);
                            cut > 0
                                && rewinds
                                    .get(*idx)
                                    .is_some_and(|(units, _)| units.first() == Some(&cut))
                        })
                        && visible_indices.iter().any(|idx| {
                            let cut = res.end_cut.get(*idx).copied().unwrap_or(0);
                            rewinds
                                .get(*idx)
                                .is_some_and(|(_, confirmed)| confirmed.contains(&cut))
                        }))
                        || layout_engine.row_cut_ends_at_shared_zero_origin_frame(
                            table,
                            r,
                            &res.end_cut,
                            styles,
                        )
                        || joint_first_restart_cut
                };
            // A capacity-selected cut separates complete original line units
            // at a local restart. Do not reject that fitting line merely for
            // being shorter than the heuristic minimum fragment height.
            // This does not force a source page boundary: the scan selects
            // the cut, and the physical-height budget below still applies.
            let stored_restart_capacity_keep = stored_restart_continuation_cut
                || ((st.profile.hwp5_stored_pagination_layout()
                    || st.profile.hwpx_stored_layout())
                    && mt.allows_row_break_split()
                    && !table.common.treat_as_char
                    && row_start_cut.is_empty()
                    && !self.render_normalization.table_text_reflowed(table)
                    && layout_engine
                        .row_plain_restart_capacity_cut(table, r, styles)
                        .is_some_and(|cut| cut == res.end_cut));
            // 컷 유닛의 소유와 이웃 셀의 문단 유지 지시로 HWPX 단일 유닛 이월을 판정한다.
            // 걸침 칸 안의 컷과 완결 문단 컷은 이 계약을 사용할 수 있다. 다만 문단 분할이
            // 허용된다는 사실은 현재 쪽의 최소 점유 높이를 증명하지 않으므로, 아래 최소
            // 높이 검사는 저장 경계·실제 물리 밴드의 별도 근거로 판정한다.
            // 재조판 계약은 저장 사다리 인증과 구분한다.
            let plain_paragraph_keep_contract =
                (layout_engine.row_cut_respects_plain_paragraph_keeps(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ) && (table.cells.iter().any(|cell| {
                    let start = cell.row as usize;
                    start < r && start + cell.row_span as usize > r
                }) || layout_engine.row_cut_keeps_close_a_plain_paragraph(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                ))) || layout_engine.reflow_row_cut_respects_plain_paragraph_keeps(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                );
            // 문단 내부 컷과 완결 문단 사이의 컷 모두 실제 문단 유지 지시를 따른다.
            // 완결 문단 컷에도 수용·배치가 공유하는 물리 상자를 예약하되,
            // 그 예산에 맞는 온전한 문단을 고정 px 고아 줄 문턱으로 다시 이월하지 않는다.
            let plain_cut_completes_paragraphs = plain_paragraph_keep_contract
                && layout_engine.row_cut_completes_unlinked_plain_paragraphs(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                );
            let complete_list_item_keep = plain_cut_completes_paragraphs
                && layout_engine.row_cut_closes_independent_list_items(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                );
            // 병합 칸이 다음 쪽으로 이어져도 행 자신이 빈 띠를 소유할 때만 쪽 끝까지 늘린다.
            // 이 컷의 글줄이 행의 선언 높이를 넘겼으면 한/글은 글줄 끝에서 닫는다
            // (고용센터 보고서 100쪽: 선언 5240HU 인 행의 여덟 줄 10382HU 뒤 7px 은 본문 여백).
            let declares_remaining_band = table
                .cells
                .iter()
                .filter(|cell| usize::from(cell.row) == r && cell.row_span == 1)
                .any(|cell| {
                    i32::try_from(cell.height).is_ok_and(|height| {
                        crate::renderer::hwpunit_to_px(height, self.dpi)
                            + f64::EPSILON * split_total
                            >= split_total
                    })
                });
            let plain_cut_frame = plain_cut_completes_paragraphs
                .then(|| {
                    row_query.plain_cut_physical_height(
                        &res.end_cut,
                        split_total,
                        (avail_for_rows - consumed - cs_before).max(0.0),
                        owns_plain_row_frame,
                        declares_remaining_band
                            && !v.has_table_footnotes
                            && (!st.profile.session_edited() || table.cells_keep_file_lines())
                            && !self.render_normalization.table_text_reflowed(table),
                        self.dpi,
                    )
                })
                .flatten();
            // A complete text cell may start the row in the remaining body
            // band while the independent picture moves with its empty anchor.
            let remaining_band = (avail_for_rows - consumed - cs_before).max(0.0);
            let picture_opening_box = (r > cursor_row
                && row_start_cut.is_empty()
                && !rowspan_touched[r]
                && !table.common.treat_as_char
                && mt.allows_row_break_split()
                && !res.hit_hard_break
                && res.end_cut.contains(&0)
                && split_total <= remaining_band
                && layout_engine.row_cut_separates_text_from_unstored_picture(
                    table,
                    r,
                    &res.end_cut,
                    styles,
                ))
            .then_some(remaining_band);
            let split_total = plain_cut_frame
                .or(picture_opening_box)
                .unwrap_or(split_total);
            let row_split_min_keep_uses_painted_height =
                row_split_min_keep_uses_painted_height || plain_cut_frame.is_some();
            // [#8688] 남은 공간에 들지 않는 자리차지 그림 앞에서 멈춘 컷은 고아 줄 문턱과
            // 무관하게 글줄을 현재 조각에 남긴다(한/글 Print: 18.4px 띠 + 다음 쪽 그림 조각).
            let deferred_picture_band_keep = mt.allows_row_break_split()
                && !table.common.treat_as_char
                && res.consumed_height > 0.5
                && layout_engine.row_cut_ends_before_deferred_picture(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                );
            // 한/글은 그 쪽 끝 조각을 내용과 칸 선언 중 큰 높이로 닫되 쪽 바닥을 넘기지 않는다
            // (#8472 선언 2648HU → 198.6px, 합성 선언 5000HU → 66.7px; 선언이 작으면 내용 18.4px).
            // 이어받기 조각의 쪽 끝 띠는 emit이 표가 닫히는 선까지 정한다. 여기서 쪽 바닥까지
            // 먼저 늘리면 다음 쪽의 나머지가 줄어 행이 하나 더 들어간다(issue6854 별표 3·4쪽).
            let joint_restart_band = joint_first_restart_cut && !is_continuation;
            // 앞 쪽 글줄로 닫는 선이 정해진 첫 조각은 줄마다 들어가는 만큼 받고 그 선에서 닫는다
            // (문서 #592 26쪽, 한/글 2020 Print: 선언 5897HU 행의 첫 줄만 1622HU 띠에 남는다).
            let carried_opening_band = (v.carried_from_previous_page
                && mt.allows_row_break_split()
                && r > cursor_row
                && !rowspan_touched[r]
                && row_start_cut.is_empty()
                && !res.fully_consumed
                && !res.end_cut.is_empty()
                && res.end_cut.iter().all(|units| *units > 0))
            .then(|| {
                avail_for_rows
                    - consumed
                    - cs_before
                    - crate::renderer::hwpunit_to_px(
                        crate::renderer::float_placement::rowbreak_fragment_bottom_inset_hu(table),
                        self.dpi,
                    )
            })
            .filter(|band| split_total <= *band);
            let (split_total, source_blank_band) = if let Some(band) = carried_opening_band {
                (band, Some(band))
            } else if (deferred_picture_band_keep || joint_restart_band) && row_start_cut.is_empty()
            {
                let declared = layout_engine
                    .cells_starting_on_row(table, r)
                    .filter(|cell| cell.row_span == 1)
                    .map(|cell| crate::renderer::hwpunit_to_px(cell.height as i32, self.dpi))
                    .fold(0.0f64, f64::max);
                let band_rest = (avail_for_rows - consumed - cs_before).max(0.0);
                let band = split_total.max(declared.min(band_rest));
                (band, Some(band).filter(|band| *band > split_total))
            } else {
                (split_total, source_blank_band)
            };
            let stored_page_reset_keep = mt.allows_row_break_split()
                && !table.common.treat_as_char
                && res.consumed_height > 0.5
                && layout_engine.row_cut_ends_at_stored_page_reset(
                    table,
                    r,
                    row_start_cut,
                    &res.end_cut,
                    styles,
                );
            // 저장된 물리 컷 근거가 없는 다줄 행에서 현재 쪽에 첫 유닛 하나만
            // 남고 행 전체가 새 쪽에 들어가면 행 경계에서 이월한다. 내용 높이가
            // 25px을 조금 넘는다는 이유만으로 첫 줄을 떼면 한컴의 행 시작과
            // 다음 쪽의 짧은 셀 소유가 모두 달라진다. 저장 reset이나 명시적인
            // 첫 줄 컷은 아래 기존 경로가 그대로 보존한다.
            // 저장 조각 중간에서 시작한 HWPX 이어받기에서는 마지막 행의 새 컷이
            // 짧은 칸 하나와 이웃 칸의 첫 줄을 함께 담을 수 있다. 앞 조각의
            // 페이지 경계를 재사용할 수 없고 완전한 한 줄과 안 여백이 남은 띠에
            // 들어갈 때만 내용 높이 대신 실제로 그릴 상자로 최소 높이를 판정한다.
            let repaginated_terminal_line = st.profile.hwpx_stored_layout()
                && !st.profile.hwp5_origin_hwpx()
                && !st.profile.session_edited()
                && is_continuation
                && v.source_frame_origin_unverified
                && !start_cut.is_empty()
                && r > cursor_row
                && r + 1 == row_count
                && !rowspan_touched[r]
                && mt.allows_row_break_split()
                && !table.common.treat_as_char
                && table.repeat_header
                && !self.render_normalization.table_text_reflowed(table)
                && !res.fully_consumed
                && !res.end_cut.is_empty()
                && res.end_cut.iter().all(|units| *units == 1)
                && split_total <= remaining_band
                && row_split_meets_min_top_keep(res.consumed_height, split_total, true)
                && {
                    let mut complete = false;
                    let mut continuing = false;
                    let plain = layout_engine.cells_starting_on_row(table, r).all(|cell| {
                        let Some(first) = cell.paragraphs.first() else {
                            return false;
                        };
                        if cell.dirty_flag
                            || cell.row_span != 1
                            || cell.text_direction != 0
                            || !first.controls.is_empty()
                            || first.text.trim().is_empty()
                            || first.line_segs.is_empty()
                            || first.stored_text_partition_is_dirty()
                            || first.cell_format_vpos_dirty
                        {
                            return false;
                        }
                        complete |= cell.paragraphs.len() == 1 && first.line_segs.len() == 1;
                        continuing |= first.line_segs.len() > 1
                            && styles
                                .para_styles
                                .get(first.para_shape_id as usize)
                                .is_some_and(|style| !style.keep_lines);
                        true
                    });
                    plain && complete && continuing
                };
            let defer_single_unit_row_start = st.profile.hwpx_stored_layout()
                && mt.allows_row_break_split()
                && r > cursor_row
                && row_start_cut.is_empty()
                && !self.render_normalization.table_text_reflowed(table)
                && !res.fully_consumed
                && res.end_cut.contains(&1)
                && res.end_cut.iter().all(|units| *units <= 1)
                && {
                    // 짧은 셀의 저장 글줄은 완결되지만 이웃한 다줄 셀은 아직
                    // 진행 중인 비대칭 행이다. 단일 거대 셀이나 양쪽이 계속되는
                    // 행에는 이월 규칙을 적용하지 않는다.
                    let mut single_line_cell = false;
                    let mut multi_line_cell = false;
                    for cell in layout_engine
                        .cells_starting_on_row(table, r)
                        .filter(|cell| cell.row_span == 1)
                    {
                        let saved_lines: usize = cell
                            .paragraphs
                            .iter()
                            .map(|para| para.line_segs.len())
                            .sum();
                        single_line_cell |= saved_lines == 1;
                        multi_line_cell |= saved_lines > 1;
                    }
                    single_line_cell && multi_line_cell
                }
                && row_total <= (st.layout.body_area.height - header_overhead).max(0.0)
                && !plain_paragraph_keep_contract
                && !cellbreak_complete_unit_keep
                && !stored_plain_reset_boundary_keep
                && !landscape_boundary_band_keep
                && !stored_zero_origin_rewind_keep
                && !stored_restart_capacity_keep
                // 인증된 자식 물리 프레임도 이 컷의 저장 쪽 경계다. 일반
                // 단일 유닛 휴리스틱이 그 소유를 다시 통째로 이월하지 않는다.
                && !stored_page_reset_keep
                && !uses_source_frame_tail
                && !rowbreak_row_has_internal_saved_vpos_reset(table, r)
                && !row_has_stored_cross_paragraph_zero_reset(table, r);
            // 글자처럼 취급한 그림 칸이 통째로 밀리면 저장 줄에 되감김이 없는 행은 나누지 않는다.
            let defer_stranded_inline_picture_row = (st.profile.hwp5_stored_pagination_layout()
                || st.profile.hwpx_stored_layout())
                && !st.profile.session_edited()
                && mt.allows_row_break_split()
                && r > cursor_row
                && row_start_cut.is_empty()
                // 위 행에서 내려와 이 행을 지나기만 하는 병합 칸은 행 경계에서 나뉘므로 이 판정과
                // 무관하다(문서 이슈 #28 2쪽: 왼쪽 두 열이 병합된 70행 표, 행 23 을 통째로 넘긴다).
                && (!rowspan_touched[r]
                    || table.cells.iter().all(|cell| {
                        let start = usize::from(cell.row);
                        cell.row_span <= 1
                            || start + usize::from(cell.row_span) <= r
                            || start > r
                            || (start < r && start + usize::from(cell.row_span) > r + 1)
                    }))
                && !self.render_normalization.table_text_reflowed(table)
                && !res.fully_consumed
                && !res.hit_hard_break
                && row_total <= (st.layout.body_area.height - header_overhead).max(0.0)
                && !rowbreak_row_has_internal_saved_vpos_reset(table, r)
                && !row_has_stored_cross_paragraph_zero_reset(table, r)
                && layout_engine.row_cut_strands_inline_picture(table, r, &res.end_cut, styles);
            let closed_paragraph_restart_keep = row_start_cut.is_empty()
                && layout_engine.row_cut_ends_at_closed_paragraph_restart(
                    table,
                    r,
                    &res.end_cut,
                    styles,
                );
            if r > cursor_row
                && !repaginated_terminal_line
                && (defer_single_unit_row_start
                    || defer_stranded_inline_picture_row
                    || (!cellbreak_complete_unit_keep
                        && !plain_paragraph_keep_contract
                        && picture_opening_box.is_none()
                        && !complete_list_item_keep
                        && !stored_page_reset_keep
                        && !deferred_picture_band_keep
                        && carried_opening_band.is_none()
                        && !stored_plain_reset_boundary_keep
                        && !landscape_boundary_band_keep
                        && !stored_zero_origin_rewind_keep
                        && !stored_restart_capacity_keep
                        && !closed_paragraph_restart_keep
                        && !row_split_meets_min_top_keep(
                            res.consumed_height,
                            split_total,
                            row_split_min_keep_uses_painted_height,
                        )))
            {
                end_row = r;
            } else {
                let split_candidate_rows_height = consumed + cs_before + split_total;
                // HWPX RowBreak 조각은 작은 측정 drift에는 종전 여유를 유지한다.
                // 다만 1×1 nested child가 든 행은 inner viewport의 물리 tail이
                // `advance_row_cut` 논리 높이보다 크게 그려질 수 있다. 이 tail을
                // 64px HWPX 일반 여유로 수용하면 다음 source unit이 현재 page clip
                // 뒤에 숨고 마지막 page가 사라진다 (#3637 HWP 2020 p26 → p27,
                // #2097 75544 p65 → p66). 새 continuation 시작 또는 새 표 안의
                // 후행 nested row라는 두 물리 경계에만 정확한 재-cut을 적용한다.
                const MIXED_NESTED_OWNER_DRIFT_MIN_PX: f64 = 16.0;
                // source owner가 drift하는 것은 현재 분할 row에 1×1 nested child가
                // 직접 있는 경우로 확인됐다. 1×1 child가 없는 giant cell(#1949)은
                // 같은 측정 차이를 보여도 이 보정 대상이 아니다.
                let row_has_single_cell_nested =
                    layout_engine.cells_starting_on_row(table, r).any(|cell| {
                        cell.paragraphs.iter().any(|paragraph| {
                            paragraph.controls.iter().any(|control| {
                                matches!(control, Control::Table(nested)
                                    if nested.row_count == 1 && nested.col_count == 1)
                            })
                        })
                    });
                let continuation_nested_owner_boundary =
                    r == cursor_row && is_continuation && !row_start_cut.is_empty();
                // 일반 native continuation에 strict cut을 넓히면 원본 giant-cell이
                // 한컴 115쪽보다 1쪽 더 생긴다. 저장 뒤에도 남는 1열→2열 split
                // topology에만 실제 paint tail 재-cut을 허용한다 (#4138).
                let native_split_continuation_row_tail = st.profile.hwp5_stored_pagination_layout()
                    && mt.allows_row_break_split()
                    && r == cursor_row
                    && is_continuation
                    && !row_start_cut.is_empty()
                    && is_reparsed_single_column_cell_split_row(table, r);
                // 새 표의 앞선 행들이 현재 쪽에 먼저 놓인 뒤 마지막 1×1 child 행이
                // 시작될 때는 logical cut tail이 0px로 보고될 수 있다. 그러나 실제
                // child viewport·frame은 다음 쪽 source unit을 가리므로, 이 역시
                // 한 fragment owner로 취급해야 한다 (#2097 75544 p65 → p66).
                let fresh_late_nested_row =
                    r > cursor_row && !is_continuation && row_start_cut.is_empty();
                let nested_physical_tail = split_total > res.consumed_height + padding + 0.5;
                let mixed_nested_owner_guard = st.profile.hwpx_stored_layout()
                    && row_has_single_cell_nested
                    && (continuation_nested_owner_boundary
                        || (fresh_late_nested_row && !nested_physical_tail))
                    && split_candidate_rows_height - avail_for_rows
                        > MIXED_NESTED_OWNER_DRIFT_MIN_PX;
                // An ordinary stored HWPX RowBreak cut can differ from its
                // painted footprint only by the cell padding that the logical
                // CellUnit cut omits.  Preserve that measured difference; a
                // document-independent pixel tolerance would otherwise let
                // unrelated rows consume a physical page tail.
                // The cut was chosen by `advance_row_cut_for_physical_band`,
                // which treats HU→px rounding noise up to
                // `ROW_CUT_CAPACITY_FP_EPSILON_PX` as an exact fit. The same
                // comparison rule applies here; otherwise a cut that fills the
                // band exactly is rejected for float noise and loses a line
                // (#8529).
                let hwpx_stored_rowbreak_cut = st.profile.hwpx_stored_layout()
                    && !table.common.treat_as_char
                    && mt.allows_row_break_split()
                    && !mixed_nested_owner_guard;
                let measured_rowbreak_paint_tail = (split_total - res.consumed_height - padding)
                    .max(0.0)
                    + crate::renderer::layout::table_layout::ROW_CUT_CAPACITY_FP_EPSILON_PX;
                let stored_frame_tail_overflow = if uses_source_frame_tail {
                    // `split_total` is the painted row footprint, whereas
                    // the source frame is selected in CellUnit content
                    // space. Admit exactly that selected frame's paint
                    // overfill, never an unrelated fixed allowance.
                    (split_candidate_rows_height - avail_for_rows).max(0.0)
                } else {
                    0.0
                };
                // Native HWP5 can record `common.height` through the leading
                // header row while the first physical fragment continues into
                // the next body row.  The stored frame's unused physical space
                // authorizes that next row only; admit the exact CellUnit
                // capacity overfill selected there, rather than turning the
                // entire frame slack into a general tolerance.
                let saved_first_fragment_next_row_cut = !is_continuation
                    && cursor_row == 0
                    && r > cursor_row
                    && row_start_cut.is_empty()
                    && source_first_fragment_overflow_allowance > 0.0
                    && source_first_fragment_row_end == Some(r)
                    && !stored_page_boundary_opens_row(table, r);
                let saved_first_fragment_next_row_cut_overflow =
                    if saved_first_fragment_next_row_cut {
                        (res.consumed_height - budget).max(0.0)
                    } else {
                        0.0
                    };
                // 새 일반 글줄 행의 상자·안 여백은 HWPUNIT 축이다. 고정 px 허용으로
                // 수 HU 모자란 띠에 첫 줄을 받지 않으며 재시도도 같은 반올림을 쓴다.
                let ordinary_new_row_rounding = if r > cursor_row
                    && row_start_cut.is_empty()
                    && layout_engine.row_has_plain_line_units(table, r, styles)
                {
                    crate::renderer::hwpunit_to_px(1, self.dpi)
                } else {
                    0.1
                };
                let split_row_overflow_tolerance = if uses_source_frame_tail {
                    stored_frame_tail_overflow
                } else if saved_first_fragment_next_row_cut {
                    saved_first_fragment_next_row_cut_overflow
                } else if source_first_fragment_overflow_allowance > 0.0
                    && source_first_fragment_row_end == Some(r + 1)
                {
                    source_first_fragment_overflow_allowance
                } else if hwpx_stored_rowbreak_cut {
                    measured_rowbreak_paint_tail
                } else if native_split_continuation_row_tail || mixed_nested_owner_guard {
                    0.1
                } else {
                    ordinary_new_row_rounding
                };
                // [#7206] 이어받은 조각이 **커서 행 안에서** 시작해 같은 행에서 끝나면 위
                // 세 조건이 모두 서지 않아 쪽 면적 초과 가드에 **진입조차 하지 못했다.**
                // 그 사이 `consumed` 는 칠할 높이(`split_total`)를 대조 없이 받아, 조각
                // 상자가 본문보다 커진다 — `press_release_split_cell_nested_table` 물리
                // 4쪽에서 `cand 1008.6 > avail 1001.6`(7.0px)이고 렌더 트리도 본문
                // 45.3~1046.9 안에 표 45.3~1053.9 를 담았다. 같은 문서에서 0.1·1.4·4.6·7.0
                // 네 건이 같은 이유로 통과했다.
                //
                // 진입만 넓히고 판정은 기존 경로에 맡긴다 — 예산을 초과분만큼 줄여 한 번
                // 재시도하고, 그래도 안 되면 아래 `continuation_row_must_advance` 가 종전과
                // **같은 컷**을 수용한다. 그 갈래는 `r == cursor_row && is_continuation &&
                // !row_start_cut.is_empty()` 이라 여기서 새로 여는 경우를 정확히 덮는다.
                // 따라서 재시도가 실패해도 종전 동작이고, 0-전진으로 떨어지지 않는다.
                let continuation_cut_row =
                    r == cursor_row && is_continuation && !row_start_cut.is_empty();
                if (r > cursor_row
                    || mixed_nested_owner_guard
                    || native_split_continuation_row_tail
                    || continuation_cut_row)
                    && split_candidate_rows_height > avail_for_rows + split_row_overflow_tolerance
                {
                    // 보이는 조각은 orphan 기준을 통과해도 row-area 예산은 넘을 수 있다.
                    // [#2070] 종전에는 즉시 통이월했으나, advance_row_cut 이 예산을
                    // 수 px 초과하는 컷을 고른 경우(80168 pi=936: budget 903.1 에
                    // consumed 921.7, cand 957.9 > avail 941.3 → 행 통짜 이월로 3쪽)
                    // 한글은 같은 자리에서 조각 분할을 시작한다(PDF p108). 초과분만큼
                    // 예산을 줄여 한 번 재시도하고, 그래도 초과면 종전대로 이월한다.
                    let over = split_candidate_rows_height - avail_for_rows;
                    // Ordinary overfill requires only the measured excess.
                    // The guarded mixed-nested form has an additional physical
                    // tail that is absent from `advance_row_cut`'s logical
                    // height; reserve it too, so the next page begins at the
                    // first omitted source unit rather than one line late.
                    let painted_tail = (split_total - res.consumed_height - padding).max(0.0);
                    let retry_uses_painted_tail =
                        mixed_nested_owner_guard || native_split_continuation_row_tail;
                    // Keep the actual row band. Adding padding back to a
                    // clamped content budget can invent space when the band
                    // is smaller than a cell's padding.
                    let physical_band =
                        avail_for_rows - consumed - cs_before + source_cell_rounding_slack;
                    let retry_physical_budget = if retry_uses_painted_tail {
                        (physical_band - over - painted_tail - 0.5).max(0.0)
                    } else {
                        (physical_band - over - 0.5).max(0.0)
                    };
                    let (res2, retry_budget) = layout_engine.advance_row_cut_for_physical_band(
                        table,
                        r,
                        row_start_cut,
                        retry_physical_budget,
                        styles,
                    );
                    let mut retried = false;
                    if !res2.fully_consumed {
                        let split_total2 = layout_engine.row_cut_content_height(
                            table,
                            r,
                            row_start_cut,
                            &res2.end_cut,
                            styles,
                        );
                        let cand2 = consumed + cs_before + split_total2;
                        let retry_split_row_overflow_tolerance = if uses_source_frame_tail {
                            stored_frame_tail_overflow
                        } else if saved_first_fragment_next_row_cut {
                            (res2.consumed_height - retry_budget).max(0.0)
                        } else if source_first_fragment_overflow_allowance > 0.0
                            && source_first_fragment_row_end == Some(r + 1)
                        {
                            source_first_fragment_overflow_allowance
                        } else if hwpx_stored_rowbreak_cut {
                            (split_total2 - res2.consumed_height - padding).max(0.0)
                                + crate::renderer::layout::table_layout::ROW_CUT_CAPACITY_FP_EPSILON_PX
                        } else if native_split_continuation_row_tail || mixed_nested_owner_guard {
                            0.1
                        } else {
                            ordinary_new_row_rounding
                        };
                        if row_split_meets_min_top_keep(
                            res2.consumed_height,
                            split_total2,
                            row_split_min_keep_uses_painted_height,
                        ) && cand2 <= avail_for_rows + retry_split_row_overflow_tolerance
                        {
                            end_row = r + 1;
                            split_end_cut = res2.end_cut.clone();
                            split_end_limit = res2.consumed_height;
                            consumed += cs_before + split_total2;
                            retried = true;
                        }
                    }
                    // `end_row = r` 는 "이 행을 통째로 다음 쪽으로 이월" 이라는 뜻
                    // 이므로, 행 앞에 이미 배치된 행이 있을 때만 성립한다. 그러나
                    // `r == cursor_row` 인 continuation 조각은 이미 이 행 중간
                    // (`row_start_cut`)에서 시작하므로 이월할 앞부분이 없다. 이때
                    // 재시도 실패로 `end_row = r` 로 되돌리면 호출부가
                    // `end_row >= row_count && split_end_limit == 0` 을 "나머지가 이
                    // 쪽에 다 들어감" 으로 읽어 남은 유닛 전부를 클립 없이 한 쪽에
                    // 쏟는다. mixed-nested 재시도 예산은 실측 초과분(`over`)에서
                    // painted tail 을 한 번 더 빼므로 이 tail 이 큰 거대 셀에서는
                    // 예산이 0 에 수렴해 이 0-전진 경로로 떨어진다
                    // (table_giant_cell_overfill: budget 1005.4 → retry 12.4,
                    // 남은 4,577px 이 39쪽 한 장에 겹쳐 렌더). 예산 컷 `res` 자체는
                    // orphan 기준을 통과한 유효한 전진이므로, 0-전진 대신 그 컷을
                    // 쓴다.
                    let continuation_row_must_advance = r == cursor_row
                        && is_continuation
                        && !row_start_cut.is_empty()
                        && !res.end_cut.is_empty()
                        && res.consumed_height > 0.0
                        && row_split_meets_min_top_keep(
                            res.consumed_height,
                            split_total,
                            row_split_min_keep_uses_painted_height,
                        );
                    if !retried && continuation_row_must_advance {
                        end_row = r + 1;
                        split_end_cut = res.end_cut.clone();
                        split_end_limit = res.consumed_height;
                        consumed += cs_before + split_total;
                        retried = true;
                    }
                    if !retried {
                        end_row = r;
                    }
                } else {
                    end_row = r + 1;
                    split_end_cut = res.end_cut.clone();
                    split_end_limit = res.consumed_height;
                    consumed += cs_before + split_total;
                }
            }
            // 같은 원본 컷에서 수용한 물리 상자를 continuation ledger에
            // 넘긴다. 내용 높이를 이미 수용한 빈 공간의 대용으로 쓰지 않는다.
            if end_row == r + 1 && split_end_limit > 0.0 && split_block_start.is_none() {
                // 실제 상자는 아래 accepted_partial_row_box로 전달한다. 내용 대비
                // 빈 공간을 원래 측정 행의 추가 띠로 기록하면, 실제 앞 상자를
                // 모르는 걸침 칸의 추정 높이에서 같은 공간을 다시 덜게 된다.
                if plain_cut_frame.is_some() {
                    let physical = consumed - consumed_before_row - cs_before;
                    let content = layout_engine.row_cut_content_height(
                        table,
                        r,
                        row_start_cut,
                        &split_end_cut,
                        styles,
                    );
                    let roundoff = f64::EPSILON
                        * (physical.abs() + content.abs()).max(1.0)
                        * (end_row - cursor_row + 2) as f64;
                    plain_cut_owns_blank_band |= physical - content > roundoff;
                }
                if let Some(height) = plain_cut_frame
                    .or(picture_opening_box)
                    .or(source_blank_band)
                    .or(res.physical_height)
                {
                    end_row_height_override = Some(height);
                }
                if let Some(height) = layout_engine.saved_single_cell_opening_frame_height(
                    table,
                    r,
                    row_start_cut,
                    &split_end_cut,
                    styles,
                ) {
                    end_row_height_override = Some(height);
                }
            }
            false
        })();
        if !keep_scanning
            && split_end_limit > 0.0
            && end_row == scan_start_row + 1
            && split_block_start.is_none()
            && end_row_height_override.is_none()
        {
            let available = v.blank_row_available_height() - consumed_before_row - cs_before;
            if let Some(height) = layout_engine.continued_float_row_height(
                table,
                scan_start_row,
                row_start,
                &split_end_cut,
                available,
                styles,
            ) {
                if height >= consumed - consumed_before_row - cs_before {
                    end_row_height_override = Some(height);
                    consumed = consumed_before_row + cs_before + height;
                }
            }
        } else if let Some(accepted) = end_row_height_override.filter(|_| {
            !keep_scanning
                && split_end_limit > 0.0
                && end_row == scan_start_row + 1
                && split_block_start.is_none()
        }) {
            let available = v.blank_row_available_height() - consumed_before_row - cs_before;
            if let Some(height) = layout_engine
                .stored_nested_closing_row_height(
                    table,
                    scan_start_row,
                    row_start,
                    &split_end_cut,
                    available,
                    styles,
                )
                .filter(|height| *height < accepted)
            {
                end_row_height_override = Some(height);
                consumed = consumed_before_row + cs_before + height;
            }
        }
        if start_row_height_override.is_some()
            && split_end_limit > 0.0
            && end_row == cursor_row + 1
            && (layout_engine.row_uses_reflow_physical_frame(table, cursor_row)
                || layout_engine
                    .native_stored_row_has_text_frame_boundary(table, cursor_row, styles)
                || (!start_cut_is_block
                    && layout_engine.row_has_original_plain_text_owners(
                        table,
                        cursor_row,
                        &split_end_cut,
                    )))
        {
            // 넘겨받은 최소 높이는 남은 행 전체의 공간이다. 다시 나눈 내용 컷은
            // 실제 수용한 높이만 소유하며 예약과 paint가 이 같은 상자를 쓴다.
            end_row_height_override = Some(consumed);
        }
        // 재조판 행의 앞 상자는 내용 컷과 별개인 쪽 끝의 빈 띠도 함께 소유한다.
        // 같은 값을 예약 결과와 PageItem에 실어 paint가 더 작은 상자로
        // 다시 계산한 뒤 잔여에서 더 큰 높이를 빼는 일을 막는다.
        if !keep_scanning
            && owns_plain_row_frame
            && end_row_height_override.is_none()
            && split_end_limit > 0.0
            && split_block_start.is_none()
            && end_row == scan_start_row + 1
        {
            let accepted_height = consumed - consumed_before_row - cs_before;
            if accepted_height > 0.0 {
                let available = (avail_for_rows - consumed_before_row - cs_before).max(0.0);
                // 일반 칸의 독립 최소 또는 계속되는 병합 칸의 최소가 빈 띠를
                // 소유한다. 내용이 큰 것만으로 쪽 하단까지 늘리지 않는다. 이 조각의
                // 내용이 병합 칸의 선언을 넘으면 그 칸도 빈 띠를 소유하지 않는다
                // (한/글 2020: 화장품법 규제영향분석서 17쪽 — 4행 병합 칸 25455HU,
                // 첫 행 내용 56111HU, 조각은 마지막 글줄과 안 여백에서 닫힌다).
                let continuing_reflow_minimum = continuing_reflow_minimum
                    && layout_engine.row_has_continuing_reflow_minimum(
                        table,
                        scan_start_row,
                        &mt.row_heights,
                        accepted_height,
                        styles,
                    );
                let minimum = if continuing_reflow_minimum {
                    available.max(reflow_minimum.unwrap_or(0.0))
                } else {
                    reflow_minimum.unwrap_or(accepted_height)
                };
                let remaining = if scan_start_row == cursor_row {
                    start_row_height_override.unwrap_or(minimum)
                } else {
                    minimum
                };
                // 빈 물리 띠도 이 행이 소유한다. 내용 컷 뒤의 여백을
                // 공통 하단까지 예약하고 같은 앞 상자에서 잔여를 뺀다.
                let frame_height = if accepted_height <= available {
                    remaining.min(available).max(accepted_height)
                } else {
                    accepted_height
                };
                if frame_height > accepted_height
                    || continuing_reflow_minimum
                    || reflow_minimum.is_some_and(|minimum| minimum >= accepted_height)
                {
                    consumed += frame_height - accepted_height;
                    end_row_height_override = Some(frame_height);
                }
            }
        }
        // [#7870] 내용이 선언보다 커서 독립 최소가 없는 재조판 행도, 쪽 경계에서 처음
        // 나뉘는 첫 조각은 선언 행 높이(남은 쪽 한도)를 차지한다. 이어받는 조각은 남은
        // 내용만 소유하므로 잔여 띠는 넘기지 않는다(emit 의 재조판 잔여 갈래는 최소가
        // 없으면 넘기지 않는다).
        if !keep_scanning
            && !owns_plain_row_frame
            && end_row_height_override.is_none()
            && split_end_limit > 0.0
            && split_block_start.is_none()
            && end_row == scan_start_row + 1
            && (scan_start_row != cursor_row || start_cut.is_empty())
        {
            let accepted_height = consumed - consumed_before_row - cs_before;
            let available = (avail_for_rows - consumed_before_row - cs_before).max(0.0);
            if let Some(declared) = layout_engine.row_declared_first_frame(
                table,
                scan_start_row,
                mt.row_heights[scan_start_row],
                &split_end_cut,
                styles,
            ) {
                let frame_height = declared.height.min(available);
                if accepted_height > 0.0 && frame_height > accepted_height + 0.5 {
                    consumed += frame_height - accepted_height;
                    end_row_height_override = Some(frame_height);
                }
            }
        }
        // 높이를 다시 추정하지 않고 이번 일반 행이 실제 수용한 증분을 보존한다.
        // 다음 행을 이월한 경우에는 앞서 수용한 행의 결과를 그대로 유지한다.
        if end_row > scan_start_row {
            let physical = (consumed - consumed_before_row - cs_before).max(0.0);
            if scan_start_row == cursor_row && split_block_start.is_none() {
                accepted_start_row_box = Some((scan_start_row, physical));
            }
            accepted_partial_row_box =
                (split_end_limit > 0.0 && !split_end_cut.is_empty() && split_block_start.is_none())
                    .then_some((end_row - 1, physical));
            accepted_end_row_box = (split_end_cut.is_empty() && split_block_start.is_none())
                .then_some((end_row - 1, physical));
            // 내용 컷 행도 같은 증분을 남긴다. 컷 경로마다 예약 값(내용 전진량·패딩 포함 상자·
            // 물리 띠)이 달라 `split_end_limit`만으로는 쪽 끝까지의 남은 방을 잴 수 없다.
            split_end_reserved = if !split_end_cut.is_empty() && split_block_start.is_none() {
                physical
            } else {
                0.0
            };
        }
        let scan = BlockTableRowScan {
            source_frame_band,
            plain_cut_owns_blank_band,
            consumed,
            accepted_end_row_box,
            accepted_start_row_box,
            accepted_partial_row_box,
            end_row,
            split_block_start,
            split_end_cut,
            split_end_limit,
            split_end_reserved,
            split_block_physical_height,
            end_row_height_override,
        };
        ScanStep {
            progress: ScanProgress {
                r,
                scan,
                bleed_absorbed_row_height,
            },
            keep_scanning,
        }
    }
}

/// [#5585] 일반 행 밴드 컷의 내용이 남은 쪽(`rest`)에 들어가는가. 25px 고아 기준은 다른
/// 행내 분할과 같다. 실제 재조판 일반 글줄의 완전 소비는 작은 한 줄도 허용한다.
///
/// 들어가는지는 그려지는 내용의 끝(`aligned_content_bottom`)으로 판정한다. 가운데·아래 정렬
/// 칸은 내용의 자리가 쪽 경계 너머의 선언 높이로 정해지므로, 내용 높이가 남은 쪽에
/// 들어가도 그린 내용은 경계를 넘을 수 있다 — 한글도 그런 행은 통째로 넘긴다
/// (1480000-201900042 표시기준 54→55쪽 `유럽` 행: 가운데 정렬, 내용+여백 56.7px,
/// 선언 69.2px → 내용 끝 62.95px > 남은 쪽 59.0px).
fn ordinary_band_content_fits(
    end_cut: &[usize],
    content_height: f64,
    complete_plain_reflow: bool,
    aligned_content_bottom: f64,
    rest: f64,
    dpi: f64,
) -> bool {
    !end_cut.is_empty()
        && (content_height >= MIN_TOP_KEEP_PX
            // 한컴은 짧은 한 줄이 물리 경계와 정확히 닿으면 이월한다.
            // +1HU의 여유는 수용하므로 원본 단위로 엄격히 비교한다.
            || (complete_plain_reflow
                && crate::renderer::px_to_hwpunit(content_height, dpi)
                    < crate::renderer::px_to_hwpunit(rest, dpi)))
        && aligned_content_bottom <= rest + 0.5
}

/// 저장된 쪽 경계가 행 `row` 의 시작에 있는가. 앞 행에서 시작해 이 행까지 걸친 병합 칸에는 문단이
/// 되감긴 기록이 있는데, 이 행에서 시작한 칸은 둘째 줄까지 이어진 저장 위치를 가지면 이 행은 나뉘지
/// 않고 통째로 다음 쪽에 있었다(문서 #684 218쪽: 병합 칸 셋째 문단만 0 으로 되감기고 행 8 의 두 줄은
/// 0·1600HU 로 이어진다).
fn stored_page_boundary_opens_row(table: &crate::model::table::Table, row: usize) -> bool {
    use crate::model::paragraph::LineSeg;
    let tops = |cell: &crate::model::table::Cell| {
        cell.paragraphs
            .iter()
            .flat_map(|para| &para.line_segs)
            .map(|line| {
                (line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0).then_some(line.vertical_pos)
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default()
    };
    let mut joined = false;
    for cell in table
        .cells
        .iter()
        .filter(|cell| usize::from(cell.row) == row)
    {
        let tops = tops(cell);
        if tops.windows(2).any(|pair| pair[1] <= pair[0]) {
            return false;
        }
        joined |= tops.len() > 1;
    }
    joined
        && table.cells.iter().any(|cell| {
            let start = usize::from(cell.row);
            start < row
                && start + usize::from(cell.row_span) > row
                && tops(cell)
                    .windows(2)
                    .any(|pair| pair[0] > 0 && pair[1] == 0)
        })
}
