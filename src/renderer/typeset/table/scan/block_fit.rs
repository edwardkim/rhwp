//! 블록 컷 결과의 수용 가능성 Query. 컷 실행·진단·누적 예약·커서 변경은 소유하지 않는다.
//! 기존 분기/허용치의 타당성을 새로 승인하지 않고 조회 경계만 분리한다.

use super::{RowBlockCandidate, RowBlockQuery};
use crate::renderer::layout::table_layout::RowCutResult;
use crate::renderer::typeset::{is_synthetic_line_seg, para_has_visible_text, MIN_TOP_KEEP_PX};

/// 글줄만 가진 행이 쪽 끝에서 첫 줄을 남기는 데 필요한 높이(HWPUNIT).
pub(in crate::renderer::typeset) fn stored_row_first_line_height_hu(
    table: &crate::model::table::Table,
    row: usize,
) -> Option<i32> {
    table
        .cells
        .iter()
        .filter(|cell| usize::from(cell.row) == row)
        .filter_map(|cell| {
            let line = cell.paragraphs.first()?.line_segs.first()?;
            Some(
                line.line_height
                    .saturating_add(cell.effective_vertical_padding_hu(&table.padding)),
            )
        })
        .max()
}

/// 같은 컷 후보의 불변 관측값. 전체 페이지 상태 대신 행 위치와 시작 컷만 받는다.
pub(in crate::renderer::typeset) struct BlockCutQuery<'a> {
    pub(in crate::renderer::typeset) rows: &'a RowBlockQuery<'a>,
    pub(in crate::renderer::typeset) block: &'a RowBlockCandidate,
    pub(in crate::renderer::typeset) r: usize,
    pub(in crate::renderer::typeset) cursor_row: usize,
    pub(in crate::renderer::typeset) blk_start_cut: &'a [usize],
    pub(in crate::renderer::typeset) res: &'a RowCutResult,
}

impl BlockCutQuery<'_> {
    /// 기존 저장 줄 완결 분기의 마지막 행 높이. guard 통과 때만 내용 높이를 측정한다.
    pub(in crate::renderer::typeset) fn source_complete_last_row_band(
        &self,
        budget: f64,
    ) -> Option<f64> {
        let Self {
            rows,
            block,
            r,
            cursor_row,
            blk_start_cut,
            res,
        } = *self;
        let RowBlockQuery {
            layout_engine,
            mt,
            table,
            styles,
            cut_row_h,
            cs,
            ..
        } = *rows;
        let RowBlockCandidate {
            b_start,
            b_end,
            block_size,
            rowbreak_use_row_offsets,
            ..
        } = *block;
        // RowBreak rowspan block의 선언 높이가 현재 body band를 넘더라도,
        // 실제 저장 line으로 만든 block content가 그 band 안에서 완결될 수
        // 있다. 이때 넘치는 부분은 cell의 의도된 내용이 아니라 선언된
        // 아래 blank 영역이다. 그 blank가 별도 physical page를 소유하면
        // 1741000처럼 짧은 tail page가 생긴다.
        //
        // source line이 없는 fresh reflow, nested/control block, cell 내부
        // hard break는 이 계약에 포함하지 않는다. 그런 형상은 선언 높이가
        // 실제 content frame을 대표하지 않을 수 있으므로 기존 split/이월
        // 경로가 계속 소유한다.
        // [#7418] 종전에는 label 칸 하나 + 오른쪽 응답 칸 하나인 서식으로만 좁혔다("일반 격자는
        // 선언 blank 도 각 열의 frame 일부"라는 추론). 한/글 2020 정본은 그 서식만 압축하는 게
        // 아니다 — `22037757` 1쪽의 59×5 표 rowspan 묶음(행 11~12, 칸 선언 170.3px)은 선언으로
        // 본문을 5.8px 넘지만 내용이 들어가, 한/글이 1쪽에 싣고 행 12 를 본문 바닥(1010.8px)에서
        // 자른다(선언 94.6 → 88.4px). 다음 쪽에 이어지는 조각은 없다.
        //
        // 다만 **묶음 안에서 행으로 나뉘는 열이 하나일 때**로 좁힌다. 그 형상에서만 잘리는 것이
        // 한 열의 선언 빈 꼬리이고, 옛 label-응답 서식은 그 2열 특수형이다. 22037757 은 다섯 열
        // 중 넷이 묶음 전체를 span 하고 col 1 만 행으로 나뉜다(자르는 양 94.6 → 93.6 = 1.0px).
        //
        // ⚠ 열 여럿이 독립이면 선언 blank 는 각 열 frame 의 일부라 잘라선 안 된다. 실측:
        // `task2097/3248363_upmu_bunjang.hwpx` 는 네 열 중 셋이 행마다 독립인데(묶음 행 6~7)
        // 이 경로가 행 7 을 270.2 → **149.1px** 로 121px 잘라, 칸 글자가 용지 바닥 1122.5 아래
        // 1124.4·1147.1·1169.8px 에 그려졌다(off-canvas 1 · overflow_cell 3줄 신규).
        let block_subdivided_column_count = {
            let mut cols: Vec<u16> = table
                .cells
                .iter()
                .filter(|cell| {
                    let cell_start = cell.row as usize;
                    let cell_end = cell_start + cell.row_span as usize;
                    cell_start < b_end
                        && cell_end > b_start
                        && (cell.row_span as usize) < block_size
                })
                .map(|cell| cell.col)
                .collect();
            cols.sort_unstable();
            cols.dedup();
            cols.len()
        };
        let source_complete_rowspan_block = block_subdivided_column_count <= 1
            && mt.allows_row_break_split()
            && r > cursor_row
            && blk_start_cut.is_empty()
            && !rowbreak_use_row_offsets
            && res.fully_consumed
            && !res.hit_hard_break
            && table
                .cells
                .iter()
                .filter(|cell| {
                    let cell_start = cell.row as usize;
                    let cell_end = cell_start + cell.row_span as usize;
                    cell_start < b_end && cell_end > b_start
                })
                .all(|cell| {
                    cell.paragraphs.iter().all(|paragraph| {
                        paragraph.controls.is_empty()
                            && (!para_has_visible_text(paragraph)
                                || paragraph
                                    .line_segs
                                    .iter()
                                    .any(|seg| !is_synthetic_line_seg(seg)))
                    })
                });

        if source_complete_rowspan_block {
            let remaining_band = budget;
            // 아래 행 칸은 그 행 위치부터 쌓이므로 묶음 안 위치를 더한 바닥으로 잰다.
            // 칸별 내용 최댓값만 보면 잘릴 마지막 행의 줄까지 "띠 안에서 완결"로
            // 오판해 그 줄을 줄인 띠 밖 본문 아래에 그린다(1191000 122쪽, #10349).
            let source_content_height = layout_engine
                .row_block_offset_content_bottom(table, b_start, b_end, cut_row_h, cs, styles);
            let before_last_row = (b_start..b_end.saturating_sub(1))
                .map(|row| cut_row_h[row])
                .sum::<f64>()
                + cs * b_end.saturating_sub(b_start + 1) as f64;
            let last_row_band = remaining_band - before_last_row;
            if source_content_height > 0.0
                && source_content_height <= remaining_band
                && last_row_band > 0.0
                && last_row_band <= cut_row_h[b_end - 1]
            {
                return Some(last_row_band);
            }
        }
        None
    }

    /// 앞 쪽에서 이어진 블록이 이 쪽에서 끝날 때 본문 바닥에서 닫히는 마지막 행 높이.
    ///
    /// 남은 내용이 모두 들어가는데 행 상자의 합만 본문을 넘으면 넘친 몫은 마지막 행의 빈 띠다.
    /// 문서 #668 251쪽 표는 남은 행 상자의 합이 557.2px, 본문이 543.0px이고, 한/글 2020은 마지막
    /// 행을 233.8px가 아니라 본문 바닥에서 닫는다. 마지막 행에서 시작한 칸과 그 행에서 끝나는
    /// 병합 칸의 내용이 모두 줄인 상자 안에 있을 때만 쓴다.
    ///
    /// 표가 이 블록에서 끝날 때만 해당한다. 뒤에 행이 더 있으면 넘친 몫이 앞쪽에서 이미 끝난 행의
    /// 상자일 수 있어 마지막 행의 빈 띠라고 볼 수 없다.
    pub(in crate::renderer::typeset) fn continued_block_last_row_band(
        &self,
        block_height: f64,
        budget: f64,
    ) -> Option<f64> {
        let Self {
            rows,
            block,
            r,
            cursor_row,
            blk_start_cut,
            res,
        } = *self;
        let last = block.b_end.checked_sub(1)?;
        if r != cursor_row
            || blk_start_cut.is_empty()
            || block.b_end != usize::from(rows.table.row_count)
            || last <= block.b_start
            || !rows.mt.allows_row_break_split()
            || !res.fully_consumed
            || res.hit_hard_break
        {
            return None;
        }
        let excess = block_height - budget;
        let band = rows.cut_row_h.get(last)? - excess;
        if !(excess > 0.0 && band > 0.0) {
            return None;
        }
        let mut cells: Vec<_> = rows
            .table
            .cells
            .iter()
            .filter(|cell| {
                let first = usize::from(cell.row);
                first < block.b_end && first + usize::from(cell.row_span) > block.b_start
            })
            .collect();
        cells.sort_by_key(|cell| (cell.row, cell.col));
        if cells.len() != blk_start_cut.len() {
            return None;
        }
        cells
            .iter()
            .zip(blk_start_cut)
            .filter(|(cell, _)| usize::from(cell.row) + usize::from(cell.row_span) == block.b_end)
            .all(|(cell, &start)| {
                let before: f64 = (usize::from(cell.row).max(block.b_start)..last)
                    .map(|row| rows.cut_row_h[row] + rows.cs)
                    .sum();
                rows.layout_engine.cell_cut_visible_height(
                    cell,
                    rows.table,
                    rows.styles,
                    start,
                    usize::MAX,
                ) <= before + band
            })
            .then_some(band)
    }

    pub(in crate::renderer::typeset) fn allows_split(
        &self,
        genuinely_page_larger: bool,
        budget: f64,
        dpi: f64,
    ) -> bool {
        let Self {
            block,
            r,
            cursor_row,
            res,
            ..
        } = *self;
        let rowbreak_rowspan_block = block.rowbreak_rowspan_block;
        if rowbreak_rowspan_block {
            // 컷이 셀 저장 사다리의 쪽 되감김(hard break)에서 끝나면 한/글이 기록한
            // 쪽 경계다. 그 조각이 한 줄 높이여도 물리 경계이므로, 재조판 컷용 고아
            // 방지 최소 높이로 유효한 저장 컷을 다음 쪽으로 보내지 않는다(#8532).
            // 모든 줄이 0인 겹친 사다리는 되감김으로 판정되지 않으므로 여기 오지 않는다.
            // 다만 흐름이 저장 때보다 내려와 블록 첫 행의 첫 줄조차 남은 띠에 들지 않으면 그 쪽
            // 경계는 지금 쪽의 것이 아니다(한/글 2020: HPV 코호트 보고서 107쪽 표 42 행 20 —
            // 남은 10.7px, 첫 줄 상자 14.4px. 두 줄 사이가 되감겼지만 행 20부터 108쪽에 둔다).
            r == cursor_row
                || (res.hit_hard_break
                    && res.consumed_height > 0.0
                    && !self.opening_line_exceeds(budget, dpi))
        } else {
            r == cursor_row || (genuinely_page_larger && res.consumed_height >= MIN_TOP_KEEP_PX)
        }
    }

    /// 컷이 블록 첫 행에서 끝났는데 그 행의 저장 첫 줄 상자가 남은 띠보다 큰가.
    pub(in crate::renderer::typeset) fn opening_line_exceeds(&self, budget: f64, dpi: f64) -> bool {
        self.res.consumed_height > budget
            && stored_row_first_line_height_hu(self.rows.table, self.block.b_start)
                .is_some_and(|height| crate::renderer::hwpunit_to_px(height, dpi) > budget + 0.5)
    }

    pub(in crate::renderer::typeset) fn retries_band(
        &self,
        allow_block_split: bool,
        can_intra_split: bool,
        block_h: f64,
        budget: f64,
    ) -> bool {
        let Self {
            rows,
            block,
            r,
            cursor_row,
            blk_start_cut,
            res,
        } = *self;
        let mt = rows.mt;
        let rowbreak_use_row_offsets = block.rowbreak_use_row_offsets;
        // 저장 되감김(hard break)에서 끝난 컷도 그린 조각이 예산을 넘으면 행 오프셋 컷을 다시
        // 시도한다. 일반 컷 워크는 칸마다 블록 위에서부터 예산을 세므로, 되감김이 한 칸에만 있으면
        // 같은 행의 다른 칸은 행 시작 y 만큼 더 실린다(민원처리기준표 2020 Print 8쪽 행 14–16:
        // 예산 520.4px, 행 16 시작 247.3px — 되감김 없는 「변경」 칸이 20줄을 받아 199.6px 넘침).
        let painted_cut_exceeds_budget =
            rows.fragment_height(block, block.b_end, blk_start_cut, &res.end_cut) > budget + 0.5;
        (res.fully_consumed || !allow_block_split || painted_cut_exceeds_budget)
            && mt.allows_row_break_split()
            && can_intra_split
            && !rowbreak_use_row_offsets
            && r > cursor_row
            && blk_start_cut.is_empty()
            && block_h > budget + 0.5
            && budget >= MIN_TOP_KEEP_PX
    }
}
