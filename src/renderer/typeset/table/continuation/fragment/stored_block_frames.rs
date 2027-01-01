//! 블록 내용 컷과 실제 수용한 원본 행 상자의 공통 전달.

use crate::renderer::typeset::{BlockTableRowScan, TypesetEngine, TypesetState};

use super::super::{StoredBlockPhysicalFrame, TableContinuationCursor};
use super::{FragmentBudget, FragmentInput};

pub(super) struct StoredBlockAcceptance {
    pub(super) frame: Option<StoredBlockPhysicalFrame>,
    pub(super) range: (usize, usize),
    pub(super) rows: Vec<f64>,
    pub(super) height_delta: f64,
}

impl TypesetEngine {
    pub(super) fn accept_stored_block_frame(
        &self,
        st: &TypesetState,
        cursor: &TableContinuationCursor,
        input: FragmentInput<'_>,
        budget: &FragmentBudget,
        scan: &BlockTableRowScan,
    ) -> Option<StoredBlockAcceptance> {
        self.accept_stored_block_opening_cell_frame(input, budget, scan)
            .or_else(|| self.accept_stored_block_row_frame(cursor, input, budget, scan))
            .or_else(|| self.accept_stored_block_page_frame(st, input, budget, scan))
    }

    fn accept_stored_block_opening_cell_frame(
        &self,
        input: FragmentInput<'_>,
        budget: &FragmentBudget,
        scan: &BlockTableRowScan,
    ) -> Option<StoredBlockAcceptance> {
        let first = scan.split_block_start?;
        let (_, end, _) = input.source.measured_table.row_block_for(first);
        let occupied = scan.split_block_physical_height?;
        if scan.end_row != end
            || scan.end_row_height_override.is_some()
            || !input.start.start_cut.is_empty()
            || input.row_cursor_is_nested
        {
            return None;
        }
        let mut source = input
            .prepared
            .layout_engine
            .stored_block_opening_cell_rows(
                input.source.row_geometry_table,
                (first, end),
                &scan.split_end_cut,
                input.source.styles,
            )?;
        let declared: f64 = source.iter().sum();
        let before = scan.consumed - occupied;
        let room = budget
            .reflow_blank_avail_for_rows
            .unwrap_or(budget.avail_for_rows)
            .min(budget.avail_for_rows)
            - before;
        // 저장 셀은 첫 조각이 소유하는 빈 띠를 선언한다. 실제 쪽 예산이
        // 그 상자보다 좁으면 마지막 행의 빈 띠만 닫고, 내용 컷과 앞선
        // 온전한 행은 그대로 둔다. 작은 초과로 전체 선언을 버리지 않는다.
        let height = declared.min(room);
        let before_last: f64 = source[..source.len() - 1].iter().sum();
        let last = height - before_last;
        let content = input
            .prepared
            .layout_engine
            .row_block_cut_row_content_height(
                input.source.row_geometry_table,
                first,
                end,
                end - 1,
                &[],
                &scan.split_end_cut,
                input.source.styles,
            );
        if std::env::var_os("RHWP_TABLE_DRIFT").is_some() {
            eprintln!("TABLE_OPENING_CELL_FRAME: pi={} rows={}..{} source={:?} declared={} accepted={} occupied={} room={}", input.source.para_index, first, end, source, declared, height, occupied, room);
        }
        if height < occupied || last < content {
            return None;
        }
        *source.last_mut()? = last;
        let mut rows = input.source.measured_table.row_heights.clone();
        rows[first..end].copy_from_slice(&source);
        Some(StoredBlockAcceptance {
            frame: None,
            range: (first, end),
            rows,
            height_delta: height - occupied,
        })
    }

    /// 전체 원본 행의 잔고와 현재 저장 쪽 프레임은 별도 근거다.
    fn accept_stored_block_page_frame(
        &self,
        st: &TypesetState,
        input: FragmentInput<'_>,
        budget: &FragmentBudget,
        scan: &BlockTableRowScan,
    ) -> Option<StoredBlockAcceptance> {
        let first = scan.split_block_start?;
        let (_, end, _) = input.source.measured_table.row_block_for(first);
        let occupied = scan.split_block_physical_height?;
        let table = input.source.row_geometry_table;
        let layout = &input.prepared.layout_engine;
        let original_source_page = layout.row_block_cut_is_original_source_page(
            table,
            (first, end),
            &input.start.start_cut,
            &scan.split_end_cut,
            input.source.styles,
        );
        if std::env::var_os("RHWP_TABLE_DRIFT").is_some() {
            eprintln!("TABLE_BLOCK_PAGE_BUDGET: pi={} rows={}..{} original={} continuation={} block={} cursor={} last={:?} blank={:?} source_bottom={:?}",
                input.source.para_index, first, end, original_source_page,
                input.start.is_continuation, input.start.start_cut_is_block,
                input.start.cursor_row, scan.end_row_height_override,
                budget.reflow_blank_avail_for_rows, budget.source_frame_bottom);
        }
        // 블록의 첫 조각은 여는 되감김 대신, 쪽 머리에서 시작해 저장 프레임을 가득 채운 칸이 인증한다.
        let opening_source_page = input.start.start_cut.is_empty()
            && budget.reflow_blank_avail_for_rows.is_some_and(|frame| {
                layout.row_block_opening_cut_fills_source_page(
                    table,
                    (first, end),
                    &scan.split_end_cut,
                    frame - (scan.consumed - occupied),
                    input.source.styles,
                )
            });
        let original_source_page = original_source_page || opening_source_page;
        if !input.start.is_continuation
            || !(input.start.start_cut_is_block || opening_source_page)
            || input.start.cursor_row != first
            || scan.end_row <= first
            || scan.end_row > end
            || scan.end_row_height_override.is_some()
            || input.row_cursor_is_nested
            || st.current_height > 0.5
            || st.current_zone_y_offset != 0.0
            || table.caption.is_some()
            || !std::ptr::eq(table, input.source.table)
            || !original_source_page
        {
            return None;
        }
        let before = scan.consumed - occupied;
        let room = budget.avail_for_rows - before;
        // 원본이 별도로 인증한 빈 띠가 있으면 그 물리 하단이 권위다.
        let has_explicit_bottom = budget.source_frame_bottom.is_some()
            || input.start.stored_fragment_body_bottom_inset.is_some();
        // 블록 끝 행에 닿지 않은 조각도 원본 쪽 프레임 한 장을 차지한다. 빈 띠는 이 조각의 끝 행이 받는다.
        let stop = scan.end_row;
        let closing_height = if has_explicit_bottom || stop != end {
            None
        } else {
            layout.stored_text_block_closing_height(
                table,
                (first, end),
                &input.start.start_cut,
                &scan.split_end_cut,
                input.source.styles,
            )
        };
        if let Some(height) = closing_height {
            if height > room {
                return None;
            }
            let mut rows = input.source.measured_table.row_heights.clone();
            rows[first..end - 1].fill(0.0);
            rows[end - 1] = height;
            return Some(StoredBlockAcceptance {
                frame: None,
                range: (first, end),
                rows,
                height_delta: height - occupied,
            });
        }
        // 같은 열·각주·프레임 원점에서 이미 계산한 빈 띠를 현재 블록이 수용한다.
        // 일반 행에만 생성되는 source_frame_bottom을 새로 추정하지 않는다.
        let height = budget.reflow_blank_avail_for_rows? - before;
        if !height.is_finite() || height < occupied || height > room {
            return None;
        }
        let mut rows = input.source.measured_table.row_heights.clone();
        for row in first..stop {
            rows[row] = layout.row_block_cut_row_content_height(
                table,
                first,
                end,
                row,
                &input.start.start_cut,
                &scan.split_end_cut,
                input.source.styles,
            );
        }
        // 걸친 칸의 조각 상자(내용을 다 쓴 칸의 안여백 띠 포함)는 배치와 같은 예약을 쓴다.
        layout.reserve_block_continuation_span_heights(
            table,
            (first, end),
            &mut rows[first..stop],
            &input.start.start_cut,
            &scan.split_end_cut,
            input.source.styles,
        );
        let used: f64 = rows[first..stop].iter().sum();
        if used > height {
            // 행별 내용 높이는 일반 칸의 선언 최소를 포함해 조각의 실제 점유(`occupied`)보다 클 수
            // 있다. 점유가 프레임에 드는 것은 위에서 확인했으므로 끝 행 상자를 프레임 끝에서 닫는다.
            let excess = used - height;
            if excess > rows[stop - 1] {
                return None;
            }
            rows[stop - 1] -= excess;
        } else {
            rows[stop - 1] += height - used;
        }
        if std::env::var_os("RHWP_TABLE_DRIFT").is_some() {
            eprintln!(
                "TABLE_ACCEPTED_BLOCK_PAGE: pi={} rows={}..{} physical={:.6} content={:.6}",
                input.source.para_index, first, end, height, occupied
            );
        }
        Some(StoredBlockAcceptance {
            frame: None,
            range: (first, end),
            rows,
            height_delta: height - occupied,
        })
    }

    fn accept_stored_block_row_frame(
        &self,
        cursor: &TableContinuationCursor,
        input: FragmentInput<'_>,
        budget: &FragmentBudget,
        scan: &BlockTableRowScan,
    ) -> Option<StoredBlockAcceptance> {
        let first = scan.split_block_start?;
        let (_, end, _) = input.source.measured_table.row_block_for(first);
        let occupied = scan.split_block_physical_height?;
        let stop = scan.end_row;
        if stop <= first || stop > end || occupied <= 0.0 || scan.end_row_height_override.is_some()
        {
            return None;
        }
        let layout = &input.prepared.layout_engine;
        let table = input.source.row_geometry_table;
        let styles = input.source.styles;
        let mut frame = if let Some(frame) = cursor
            .stored_block_frame
            .as_ref()
            .filter(|frame| frame.start == first && frame.end == end)
        {
            frame.clone()
        } else {
            let mut rows = layout
                .stored_block_source_rows(table, (first, end), &scan.split_end_cut, styles)
                .or_else(|| {
                    layout.stored_block_split_row_rows(
                        table,
                        (first, stop, end),
                        &scan.split_end_cut,
                        input.source.measured_table.row_heights.get(first..end)?,
                        styles,
                    )
                })?;
            // 앞 쪽이 이 블록의 첫 행만 받고 닫았으면 그 상자도 이미 수용한 높이다. 남은 높이가
            // 한 줄 상자도 못 담으면 그 행은 앞 쪽에서 끝났다(문서 #557 313→314쪽: 행 3 의
            // 21044HU 중 266px 만 313쪽에 있고 314쪽은 행 4 에서 시작한다).
            let opened = cursor
                .opened_block_row_box
                .filter(|&(row, _)| row == first && input.start.cursor_row == first)
                .map_or(0.0, |(_, height)| height.min(rows[0]));
            let left = rows[0] - opened;
            if opened > 0.0
                && left > 0.0
                && layout.row_block_cut_row_content_height(
                    table,
                    first,
                    end,
                    first,
                    &input.start.start_cut,
                    &[],
                    styles,
                ) <= 0.0
                && layout.stored_row_tail_is_shorter_than_line(table, first, left)
            {
                rows[0] = opened;
                layout.restore_open_span_frames(table, (first, end), &mut rows, 0);
            }
            StoredBlockPhysicalFrame {
                start: first,
                end,
                rows,
                accepted: opened,
            }
        };
        let current = layout.stored_block_remaining_rows(
            table,
            (first, end),
            &frame.rows,
            frame.accepted,
            if input.start.cursor_row == first {
                &input.start.start_cut
            } else {
                &[]
            },
            styles,
        );
        if stop < end
            && layout.row_block_cut_row_content_height(
                table,
                first,
                end,
                stop - 1,
                if input.start.cursor_row == first {
                    &input.start.start_cut
                } else {
                    &[]
                },
                &scan.split_end_cut,
                styles,
            ) <= 0.0
        {
            return None;
        }
        let before = scan.consumed - occupied;
        let room = budget
            .reflow_blank_avail_for_rows
            .unwrap_or(budget.avail_for_rows)
            .min(budget.avail_for_rows)
            - before;
        if room < occupied {
            return None;
        }
        let future_content =
            layout.row_block_cut_remaining_height(table, first, end, &scan.split_end_cut, styles);
        let remaining = frame.rows.iter().sum::<f64>() - frame.accepted;
        // 원본 선언 합이 두 조각의 내용을 모두 담으면 다음 조각의 내용을 남기고 이 조각이
        // 나머지를 받는다. 내용이 선언 합을 넘어 두 조각 합을 선언으로 지킬 수 없으면, 이
        // 조각은 남은 선언 상자를 쪽 끝 닫는 선까지 받는다. mode4 최종보고서 2024 Print
        // 404쪽 부표1 행 2–3: 선언 114.69px, 이 쪽 내용 64.56px, 다음 쪽 내용 51px.
        // 한/글은 첫 조각을 쪽 끝 72.4px 까지 긋고 405쪽 조각을 내용 51px 로 둔다.
        // 1342000 교육과정 연결 맵 2020 Print 92쪽도 첫 조각이 쪽 끝(712px)에서 닫힌다.
        let share = if remaining - future_content < occupied {
            remaining
        } else {
            remaining - future_content
        };
        let height = room.min(share.max(occupied)).max(occupied);
        let mut rows = input.source.measured_table.row_heights.clone();
        let mut rest = height;
        // 이번 컷의 가시 행에만 수용한 높이를 넣는다. 나머지 원본 행은
        // 장부에 남아 다음 컷의 잔여를 계산할 때 차감되지 않는다.
        for (row, &source) in (first..stop).zip(&current) {
            let accepted = rest.min(source).max(0.0);
            rows[row] = accepted;
            rest -= accepted;
        }
        if rest > 0.0 {
            rows[stop - 1] += rest;
        }
        let closing = stop - 1 - first;
        if stop < end {
            if rest > 0.0 {
                // 쪽 끝까지 더 받은 빈 높이는 닫는 행의 것이다. 아직 시작하지 않은 다음 행의
                // 저장 높이에서 빼지 않는다(문서 #557 314→315쪽: 행 4 의 63494HU 가 쪽 끝까지
                // 늘어나도 행 5 는 60065HU 그대로 800.9px 이다).
                // 병합 칸의 몫으로 끝 행에 얹은 높이만 이 쪽이 쓴 만큼 되돌린다(문서 #615 38쪽).
                frame.rows[closing] += rest;
                layout.release_open_span_surplus(
                    table,
                    (first, end),
                    &mut frame.rows,
                    closing,
                    rest,
                );
            } else {
                // 이 쪽에서 내용을 다 그린 행의 남은 높이가 한 줄 상자도 못 담으면 다음 쪽에
                // 그 행의 빈 띠를 남기지 않는다(문서 #557 297→298쪽 3.8px).
                let left = current[closing] - rows[stop - 1];
                if left > 0.0
                    && layout.row_block_cut_row_content_height(
                        table,
                        first,
                        end,
                        stop - 1,
                        &scan.split_end_cut,
                        &[],
                        styles,
                    ) <= 0.0
                    && layout.stored_row_tail_is_shorter_than_line(table, stop - 1, left)
                {
                    frame.rows[closing] -= left;
                    layout.restore_open_span_frames(table, (first, end), &mut frame.rows, closing);
                }
            }
        }
        frame.accepted += height;
        if std::env::var_os("RHWP_TABLE_DRIFT").is_some() {
            eprintln!("TABLE_ACCEPTED_BLOCK: pi={} rows={}..{} source={:?} physical={:.3} content={:.3} accepted={:.3} remaining={:.3}",
                input.source.para_index, first, end, frame.rows, height, occupied,
                frame.accepted, (remaining - height).max(0.0));
        }
        Some(StoredBlockAcceptance {
            frame: Some(frame),
            range: (first, end),
            rows,
            height_delta: height - occupied,
        })
    }
}
