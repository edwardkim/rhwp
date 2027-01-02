//! 행 스캔의 rowspan 블록 분류·높이 Query.
//! 컷 후보를 소비하거나 페이지 예산/커서를 바꾸지 않으며 기존 계산 순서를 보존한다.

use crate::model::table::Table;
use crate::renderer::height_measurer::MeasuredTable;
use crate::renderer::layout::LayoutEngine;
use crate::renderer::style_resolver::ResolvedStyleSet;

pub(in crate::renderer::typeset) mod block_fit;
pub(in crate::renderer::typeset) mod block_fragment;
pub(in crate::renderer::typeset) mod landscape;
pub(in crate::renderer::typeset) mod row;
pub(in crate::renderer::typeset) mod row_entry;
mod runner;
mod types;
pub(in crate::renderer::typeset) use types::{BlockRowScanVars, BlockTableRowScan};
pub(in crate::renderer::typeset) mod source_frame;
pub(in crate::renderer::typeset) mod source_tail;

/// 원본 측정 행과 컷용 행 높이의 구분을 유지한 읽기 전용 스캔 입력.
pub(in crate::renderer::typeset) struct RowBlockQuery<'a> {
    pub(in crate::renderer::typeset) layout_engine: &'a LayoutEngine,
    pub(in crate::renderer::typeset) mt: &'a MeasuredTable,
    pub(in crate::renderer::typeset) table: &'a Table,
    pub(in crate::renderer::typeset) styles: &'a ResolvedStyleSet,
    pub(in crate::renderer::typeset) cut_row_h: &'a [f64],
    pub(in crate::renderer::typeset) rowspan_touched: &'a [bool],
    pub(in crate::renderer::typeset) cs: f64,
    pub(in crate::renderer::typeset) carried_row_box: Option<(usize, f64)>,
    pub(in crate::renderer::typeset) straddle_page_bands:
        &'a [crate::renderer::pagination::StraddleCellCarry],
}

pub(in crate::renderer::typeset) struct RowBlockCandidate {
    pub(in crate::renderer::typeset) b_start: usize,
    pub(in crate::renderer::typeset) b_end: usize,
    pub(in crate::renderer::typeset) block_size: usize,
    pub(in crate::renderer::typeset) protected: bool,
    pub(in crate::renderer::typeset) rowbreak_rowspan_block: bool,
    pub(in crate::renderer::typeset) rowbreak_use_row_offsets: bool,
    rowbreak_block_content_exceeds_row_sum: bool,
}

impl RowBlockQuery<'_> {
    /// 분류는 매 행 원래 시점에 수행한다. 높이 계산은 블록 진입 뒤 별도로 질의한다.
    pub(in crate::renderer::typeset) fn candidate(&self, r: usize) -> RowBlockCandidate {
        let Self {
            layout_engine,
            mt,
            table,
            styles,
            cut_row_h,
            rowspan_touched,
            cs,
            ..
        } = *self;
        // rowspan 보호 블록 — 블록 전체를 분할 없이 한 단위로.
        let (b_start, b_end, _) = mt.row_block_for(r);
        let block_size = b_end.saturating_sub(b_start);
        let block_has_any_rowspan = block_size >= 2
            && (b_start..b_end).any(|x| rowspan_touched.get(x).copied().unwrap_or(false));
        // 저장 제목/라벨의 작은 그룹 보호는 실제 저장 줄의 계약이다.
        // 모든 칸이 재조판 줄을 쓰는 RowBreak 그룹은 같은 행·유닛·최소
        // 원장으로 나눈다. 행 수만으로 빈 최소까지 통째로 이월하지 않는다.
        let plain_reflow_block = mt.allows_row_break_split()
            && block_has_any_rowspan
            && table
                .cells
                .iter()
                .filter(|cell| {
                    usize::from(cell.row) < b_end
                        && usize::from(cell.row) + usize::from(cell.row_span) > b_start
                })
                .all(|cell| layout_engine.cell_uses_plain_reflow_units(cell, table));
        let block_has_protectable_rowspan = block_has_any_rowspan
            && !plain_reflow_block
            && mt.rowspan_block_uses_whole_unit(b_start, b_end);
        let rowbreak_hard_break_row =
            if mt.allows_row_break_split() && b_start == r && block_has_protectable_rowspan {
                layout_engine.row_block_first_internal_hard_break_row(table, b_start, b_end, styles)
            } else {
                None
            };
        let rowbreak_has_internal_hard_break = rowbreak_hard_break_row.is_some();
        // RowBreak의 텍스트 병합 칸은 일반 행의 내용 컷과 물리 잔여를
        // 함께 소비한다. 그림·중첩 표 유닛만 일반 행 컷으로 표현되지 않아
        // 블록 셀 순서의 컷을 유지한다. 저장 재시작은 아래 블록 경로 소유다.
        let protected = block_has_protectable_rowspan
            && (!mt.allows_row_break_split()
                || (!rowbreak_has_internal_hard_break
                    && layout_engine
                        .row_block_has_spanning_object_units(table, b_start, b_end, styles)));
        // [Task #1086] RowBreak 표는 행 경계 분할 정책이라 보호 블록
        // snap 은 피하지만, rowspan label 이 걸친 블록 안의 큰 row_span==1
        // 셀은 셀 내부 hard-break(vpos reset) 기준으로 쪼갤 수 있어야 한다.
        // 이때는 기존 블록 컷 경로를 재사용해 rowspan 셀과 일반 셀의 cut
        // 인덱스를 같은 정의로 렌더러까지 전달한다.
        let rowbreak_block_content_exceeds_row_sum =
            if mt.allows_row_break_split() && b_start == r && block_has_any_rowspan {
                let row_sum = (b_start..b_end).map(|x| cut_row_h[x]).sum::<f64>()
                    + cs * block_size.saturating_sub(1) as f64;
                let block_content =
                    layout_engine.row_block_content_height(table, b_start, b_end, &[], &[], styles)
                        + cs * block_size.saturating_sub(1) as f64;
                block_content > row_sum + 0.5
            } else {
                false
            };
        let rowbreak_rowspan_block = mt.allows_row_break_split()
            && b_start == r
            && block_has_any_rowspan
            && !plain_reflow_block
            && (rowbreak_has_internal_hard_break || rowbreak_block_content_exceeds_row_sum);
        // #1486: hard-break가 rowspan 블록 첫 행의 큰 셀 안에 있을 때만
        // 행 시작 y offset을 빼서 아래 행 셀을 다음 조각에 남긴다.
        // #1105처럼 hard-break가 뒤 행 셀 안에 있는 블록은 기존 블록 컷을
        // 유지해야 첫 조각의 `end_cut`이 한컴 기준과 맞는다.
        let rowbreak_use_row_offsets =
            rowbreak_rowspan_block && rowbreak_hard_break_row == Some(b_start);
        RowBlockCandidate {
            b_start,
            b_end,
            block_size,
            protected,
            rowbreak_rowspan_block,
            rowbreak_use_row_offsets,
            rowbreak_block_content_exceeds_row_sum,
        }
    }

    pub(in crate::renderer::typeset) fn row_offsets(
        &self,
        block: &RowBlockCandidate,
        start_cut: &[usize],
    ) -> Vec<f64> {
        if block.rowbreak_use_row_offsets {
            self.row_offsets_for_cut(block, start_cut)
        } else {
            Vec::new()
        }
    }

    /// 시작 컷이 소비한 행은 다음 조각의 원점을 다시 밀지 않는다.
    /// 배치와 같은 물리/내용 컷 높이로 남은 행과 행 사이 간격을 구성한다.
    pub(in crate::renderer::typeset) fn row_offsets_for_cut(
        &self,
        block: &RowBlockCandidate,
        start_cut: &[usize],
    ) -> Vec<f64> {
        let Self { cut_row_h, cs, .. } = *self;
        let RowBlockCandidate {
            b_start,
            b_end,
            block_size,
            ..
        } = *block;
        let heights =
            (!start_cut.is_empty()).then(|| self.row_heights_for_cut(block, b_end, start_cut, &[]));
        let mut offsets = Vec::with_capacity(block_size);
        let mut top = 0.0;
        let mut has_row = false;
        for br in b_start..b_end {
            if start_cut.is_empty() {
                offsets.push(top);
                top += cut_row_h[br] + if br + 1 < b_end { cs } else { 0.0 };
            } else {
                let height = heights.as_ref().unwrap()[br - b_start];
                let gap = if has_row && height > 0.0 { cs } else { 0.0 };
                offsets.push(top + gap);
                if height > 0.0 {
                    top += gap + height;
                    has_row = true;
                }
            }
        }
        offsets
    }

    fn row_cut_base_height(
        &self,
        block: &RowBlockCandidate,
        row: usize,
        start: &[usize],
        end: &[usize],
    ) -> f64 {
        if !start.is_empty()
            && end.is_empty()
            && self
                .mt
                .fragment_block_frames
                .contains(&(block.b_start, block.b_end))
        {
            self.mt.row_heights[row]
        } else {
            self.layout_engine
                .row_block_cut_physical_height(
                    self.table,
                    (block.b_start, block.b_end),
                    (row, self.mt.row_heights[row]),
                    start,
                    end,
                    self.styles,
                )
                .unwrap_or_else(|| {
                    self.layout_engine
                        .row_block_cut_row_content_height(
                            self.table,
                            block.b_start,
                            block.b_end,
                            row,
                            start,
                            end,
                            self.styles,
                        )
                        .max(self.unopened_row_box(block, row, start, end))
                })
        }
    }

    /// 앞 조각이 아직 열지 않은 행은 이 조각에서 측정한 행 상자를 온전히 갖는다. 걸침 칸이
    /// 넘긴 몫은 종료 행의 측정 높이에만 들어 있어 칸 내용으로 다시 재면 사라진다.
    fn unopened_row_box(
        &self,
        block: &RowBlockCandidate,
        row: usize,
        start: &[usize],
        end: &[usize],
    ) -> f64 {
        if start.is_empty() || !end.is_empty() || row == block.b_start {
            return 0.0;
        }
        let mut cells = crate::renderer::layout::LayoutEngine::row_block_cells(
            self.table,
            block.b_start,
            block.b_end,
        );
        cells.sort_by_key(|cell| (cell.row, cell.col));
        let mut opening = cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| usize::from(cell.row) == row && cell.row_span == 1)
            .peekable();
        let unopened = opening.peek().is_some()
            && opening.all(|(index, _)| start.get(index).copied().unwrap_or(0) == 0);
        if unopened {
            self.mt.row_heights[row]
        } else {
            0.0
        }
    }

    fn row_cut_height(
        &self,
        block: &RowBlockCandidate,
        row: usize,
        start: &[usize],
        end: &[usize],
    ) -> f64 {
        let height = self.row_cut_base_height(block, row, start, end);
        // 내용 컷은 앞 조각에서 소비한 유닛만 나타낸다. 그 조각이 넘긴
        // 물리 잔여 상자는 현재 첫 행이 완결될 때도 소유하므로, 행 원점·
        // 블록 요구 높이·흐름 예약이 그리기와 같은 높이를 사용한다.
        // 다시 잘리는 행은 끝 컷이 수용한 상자만 사용한다.
        if !start.is_empty() && end.is_empty() {
            // [#8715] 앞 조각이 다 소비한 블록 첫 행은 이어받을 상자가 없다 — 잔여는 아직 내용이
            // 남은 첫 행이 이어받는다(paint 의 시작 행 잔여와 같은 행).
            let carried_owner = self.carried_row_box.map(|(owner, physical)| {
                let owner = (owner..block.b_end)
                    .find(|candidate| self.row_cut_base_height(block, *candidate, start, end) > 0.5)
                    .unwrap_or(owner);
                (owner, physical)
            });
            carried_owner
                .filter(|(owner, _)| *owner == row)
                .map_or(height, |(_, physical)| height.max(physical))
        } else {
            height
        }
    }

    fn row_heights_for_cut(
        &self,
        block: &RowBlockCandidate,
        row_end: usize,
        start_cut: &[usize],
        end_cut: &[usize],
    ) -> Vec<f64> {
        let mut rows: Vec<_> = (block.b_start..row_end)
            .map(|row| self.row_cut_height(block, row, start_cut, end_cut))
            .collect();
        let range = (block.b_start, block.b_end);
        if !start_cut.is_empty() && !self.mt.fragment_block_frames.contains(&range) {
            self.layout_engine.reserve_block_continuation_span_heights(
                self.table,
                range,
                &mut rows,
                start_cut,
                end_cut,
                self.styles,
            );
        }
        rows
    }

    pub(in crate::renderer::typeset) fn fragment_height(
        &self,
        block: &RowBlockCandidate,
        row_end: usize,
        block_start_cut: &[usize],
        block_end_cut: &[usize],
    ) -> f64 {
        self.fragment_extent(block, row_end, block_start_cut, block_end_cut)
            .0
    }

    /// 실제로 남아 있는 행의 높이와 그 행 사이 간격을 함께 구한다.
    /// 앞 조각에서 전부 소비한 행은 배치 상자도, 별도 행 간격도 소유하지 않는다.
    fn fragment_extent(
        &self,
        block: &RowBlockCandidate,
        row_end: usize,
        block_start_cut: &[usize],
        block_end_cut: &[usize],
    ) -> (f64, f64) {
        let Self { cut_row_h, cs, .. } = *self;
        let RowBlockCandidate { b_start, .. } = *block;
        if block_start_cut.is_empty() && block_end_cut.is_empty() {
            let gaps = cs * row_end.saturating_sub(b_start + 1) as f64;
            return (
                (b_start..row_end).map(|x| cut_row_h[x]).sum::<f64>() + gaps,
                gaps,
            );
        }

        let mut total = 0.0;
        let mut gaps = 0.0;
        let mut has_row = false;
        for row_h in self.row_heights_for_cut(block, row_end, block_start_cut, block_end_cut) {
            if row_h > 0.0 {
                if has_row {
                    total += cs;
                    gaps += cs;
                }
                total += row_h;
                has_row = true;
            }
        }
        (total, gaps)
    }

    pub(in crate::renderer::typeset) fn required_height(
        &self,
        block: &RowBlockCandidate,
        blk_start_cut: &[usize],
    ) -> f64 {
        let Self {
            layout_engine,
            table,
            styles,
            cut_row_h,
            cs,
            ..
        } = *self;
        let RowBlockCandidate {
            b_start,
            b_end,
            block_size,
            rowbreak_use_row_offsets,
            rowbreak_block_content_exceeds_row_sum,
            ..
        } = *block;
        if blk_start_cut.is_empty() && !rowbreak_block_content_exceeds_row_sum {
            (b_start..b_end).map(|x| cut_row_h[x]).sum::<f64>()
                + cs * block_size.saturating_sub(1) as f64
        } else if rowbreak_use_row_offsets {
            // [#2287] 연속분(start_cut)의 per-row 합산은 row_span==1
            // 셀만 집계해, 걸친 rowspan 셀의 잔여 유닛이 0 으로
            // 평가된다 — 블록이 즉시 "fits" 로 종료되어 선언 잔여가
            // 통째로 증발(교육부 연결맵 47×9: 잔여 1904px → 표마다
            // 누적, 표 밀집 문서 -40~-64쪽 + 렌더 y=3026 오버플로).
            // spacer-트림 잔여(rowspan 셀 포함, 컷 워크 의미론 미러)로
            // 하한을 잡는다. per-row 합산이 유의한 높이를 주는 부분
            // 계상 사례(59043 병리 표: 음수 패딩 + 측정/렌더 발산,
            // #2237 계열)는 기존 동작 보존 — **완전 증발(=0)** 만 보정.
            // start_cut 없는 첫 조각(#1486)은 불변.
            let frag_h = self.fragment_height(block, b_end, blk_start_cut, &[]);
            if blk_start_cut.is_empty() || frag_h > 0.5 {
                frag_h
            } else {
                frag_h.max(layout_engine.row_block_cut_remaining_height(
                    table,
                    b_start,
                    b_end,
                    blk_start_cut,
                    styles,
                ))
            }
        } else {
            let (physical_height, gaps) = self.fragment_extent(block, b_end, blk_start_cut, &[]);
            let content_height = layout_engine.row_block_content_height(
                table,
                b_start,
                b_end,
                blk_start_cut,
                &[],
                styles,
            ) + gaps;
            // 셀 로컬 최대 높이는 행 사이의 물리 빈 공간을 포함하지 않는다.
            // 같은 컷의 행 합을 하한으로 사용해 실제 배치와 예약을 일치시킨다.
            content_height.max(physical_height)
        }
    }
}
