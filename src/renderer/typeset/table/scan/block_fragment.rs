//! 채택한 블록 컷의 행 범위·점유 높이 Query. 끝 컷 복사와 누적 예약은 부모 스캔 소유다.

use super::{RowBlockCandidate, RowBlockQuery};
use crate::renderer::layout::table_layout::RowCutResult;

/// 기존 컷 또는 밴드 재시도 컷을 빌린 선택 결과. 컷 유닛을 복사하거나 상태를 바꾸지 않는다.
pub(in crate::renderer::typeset) struct SelectedBlockCut<'a> {
    pub(in crate::renderer::typeset) cut_res: &'a RowCutResult,
    cut_offsets: &'a [f64],
    use_offsets: bool,
}

impl<'a> SelectedBlockCut<'a> {
    pub(in crate::renderer::typeset) fn select(
        rowbreak_use_row_offsets: bool,
        res: &'a RowCutResult,
        block_row_offsets: &'a [f64],
        band_fill: &'a Option<(RowCutResult, Vec<f64>)>,
    ) -> Self {
        let (cut_res, cut_offsets) = if let Some((res2, offsets)) = band_fill {
            (res2, offsets.as_slice())
        } else {
            (res, block_row_offsets)
        };
        let use_offsets = rowbreak_use_row_offsets || band_fill.is_some();

        Self {
            cut_res,
            cut_offsets,
            use_offsets,
        }
    }

    pub(in crate::renderer::typeset) fn end_row(
        &self,
        rows: &RowBlockQuery<'_>,
        block: &RowBlockCandidate,
        start: &[usize],
    ) -> usize {
        let Self {
            cut_res,
            cut_offsets,
            use_offsets,
        } = *self;
        let RowBlockCandidate { b_start, b_end, .. } = *block;
        if use_offsets && start.is_empty() {
            if let Some(end) = rows.layout_engine.row_block_cut_complete_prefix_end(
                rows.table,
                (b_start, b_end),
                &cut_res.end_cut,
                rows.styles,
            ) {
                return end;
            }
        }
        if use_offsets {
            let mut render_end = b_start + 1;
            for (idx, row_top) in cut_offsets.iter().enumerate() {
                if *row_top < cut_res.occupied_height() - 0.1 {
                    render_end = b_start + idx + 1;
                }
            }
            render_end.min(b_end).max(b_start + 1)
        } else {
            b_end
        }
    }

    /// A complete stored row boundary owns its natural physical box even when
    /// the ink-only cut is below the partial-text orphan minimum. Produce the
    /// occupied prefix and last row together for reservation and paint.
    pub(in crate::renderer::typeset) fn complete_row_boundary_frame(
        &self,
        rows: &RowBlockQuery<'_>,
        block: &RowBlockCandidate,
        start: &[usize],
        budget: f64,
    ) -> Option<(f64, f64)> {
        let end_row = self.end_row(rows, block, start);
        if !self.use_offsets
            || !start.is_empty()
            || self.cut_res.hit_hard_break
            || !rows.layout_engine.row_block_cut_is_complete_row_boundary(
                rows.table,
                (block.b_start, block.b_end),
                end_row,
                &self.cut_res.end_cut,
                rows.styles,
            )
        {
            return None;
        }
        // 완전 행도 같은 컷의 병합 소유자가 요구한 물리 높이를 보존한다.
        // 원본 행 prefix의 끝과 예약 높이를 함께 전달해 paint가 뒤의
        // 미소비 행에 빈 띠를 배분하지 않게 한다.
        let height = rows
            .fragment_height(block, end_row, start, &self.cut_res.end_cut)
            .max(self.cut_res.occupied_height());
        let before_last = rows.fragment_height(block, end_row - 1, start, &self.cut_res.end_cut)
            + if end_row > block.b_start + 1 {
                rows.cs
            } else {
                0.0
            };
        let last = height - before_last;
        (height.is_finite() && height > 0.0 && height <= budget && last > 0.0)
            .then_some((height, last))
    }

    /// 내용이 완전 행에서 닫힐 때만 남은 쪽 밴드를 마지막 행의 물리 높이로 쓴다.
    /// 실제 내용은 밴드 안에 들어가야 하며 남는 빈 공간은 다음 행으로 이어진다.
    pub(in crate::renderer::typeset) fn complete_row_boundary_band(
        &self,
        rows: &RowBlockQuery<'_>,
        block: &RowBlockCandidate,
        start: &[usize],
        end_row: usize,
        frame: (f64, f64, bool, f64),
    ) -> Option<f64> {
        let (budget, fresh_budget, first_fragment, dpi) = frame;
        if !self.use_offsets
            || !start.is_empty()
            || self.cut_res.hit_hard_break
            || !rows.layout_engine.row_block_cut_is_complete_row_boundary(
                rows.table,
                (block.b_start, block.b_end),
                end_row,
                &self.cut_res.end_cut,
                rows.styles,
            )
        {
            return None;
        }
        // 완전 블록을 덮는 병합 셀의 저장 높이가 물리 프레임을 소유한다.
        // 끝의 한 행만 남았을 때 내용과 빈 공간을 각각 보존할 수 있다.
        if end_row + 1 != block.b_end {
            return None;
        }
        let source_frame = rows.table.cells.iter().find(|cell| {
            cell.row as usize == block.b_start
                && cell.row_span as usize == block.block_size
                && cell.height > 0
                && cell.height <= i32::MAX as u32
        })?;
        let source_height = crate::renderer::hwpunit_to_px(source_frame.height as i32, dpi);
        let mut boundary_budget = budget;
        if first_fragment {
            let declared_row = |row: usize| {
                rows.table
                    .cells
                    .iter()
                    .filter(|cell| cell.row as usize == row && cell.row_span == 1)
                    .map(|cell| cell.height)
                    .max()
            };
            let prefix_hu = (0..block.b_start)
                .try_fold(0_u64, |sum, row| Some(sum + u64::from(declared_row(row)?)))?;
            let next_hu = u64::from(declared_row(end_row)?);
            let opening_hu = (prefix_hu + u64::from(source_frame.height)).checked_sub(next_hu)?;
            // 선언 첫 상자와 병합 셀의 잔여 행이 HU 단위로 닫힐 때만
            // 첫 쪽 프레임을 사용한다. 화면 점수나 문서 이름은 조건이 아니다.
            if opening_hu.abs_diff(u64::from(rows.table.common.height)) <= 2 {
                let prefix_px = rows.mt.row_heights[..block.b_start].iter().sum::<f64>()
                    + rows.cs * block.b_start as f64;
                boundary_budget =
                    (crate::renderer::hwpunit_to_px(rows.table.common.height as i32, dpi)
                        - prefix_px)
                        .min(budget);
            }
        }
        let physical = rows.fragment_height(block, end_row, start, &self.cut_res.end_cut);
        let next_visible =
            rows.layout_engine
                .row_complete_cut_content_height(rows.table, end_row, rows.styles);
        let next_declared = rows
            .table
            .cells
            .iter()
            .filter(|cell| {
                cell.row as usize == end_row && cell.row_span == 1 && cell.height <= i32::MAX as u32
            })
            .map(|cell| crate::renderer::hwpunit_to_px(cell.height as i32, dpi))
            .fold(0.0, f64::max);
        // 남은 한 행의 내용과 원본 최소 상자를 먼저 보존한다. 쪽에 남은 방을
        // 전부 요구하면, 앞 조각에 실제로 배정할 수 있는 빈 띠까지 기각하게 된다.
        // 이미 수용한 완전 행의 물리 높이를 줄이는 용도로는 이 잔고를 쓰지 않는다.
        let source_prefix = source_height - next_declared.max(next_visible);
        if source_prefix >= physical {
            boundary_budget = boundary_budget.min(source_prefix);
        }
        let before_last = rows.fragment_height(block, end_row - 1, start, &self.cut_res.end_cut)
            + if end_row > block.b_start + 1 {
                rows.cs
            } else {
                0.0
            };
        let band = boundary_budget - before_last;
        let visible = rows.layout_engine.row_complete_cut_content_height(
            rows.table,
            end_row - 1,
            rows.styles,
        );
        let next_height = source_height - boundary_budget;
        ((physical - boundary_budget).abs() > 0.5
            && visible <= band
            && band > 0.0
            && next_height >= next_visible
            && next_height <= fresh_budget)
            .then_some(band)
    }

    /// 이어받은 한 행이 닫히고 병합 칸만 다음 쪽으로 넘어갈 때 (조각 높이, 마지막 행 높이).
    /// 병합 칸이 다음 행까지 걸쳐 있어야 하며, 위 행을 함께 담은 조각은 다루지 않는다.
    pub(in crate::renderer::typeset) fn continued_row_boundary_band(
        &self,
        rows: &RowBlockQuery<'_>,
        block: &RowBlockCandidate,
        start: &[usize],
        end_row: usize,
        frame: (usize, f64, f64),
    ) -> Option<(f64, f64)> {
        let (cursor_row, budget, dpi) = frame;
        if !self.use_offsets
            || start.is_empty()
            || end_row != cursor_row + 1
            || self.cut_res.hit_hard_break
            || !rows.table.cells.iter().any(|cell| {
                usize::from(cell.row) < end_row
                    && usize::from(cell.row) + usize::from(cell.row_span) > end_row
            })
            || !rows.layout_engine.row_block_cut_is_complete_row_boundary(
                rows.table,
                (block.b_start, block.b_end),
                end_row,
                &self.cut_res.end_cut,
                rows.styles,
            )
        {
            return None;
        }
        // 조각의 아래 바깥여백은 띠가 아니라 본문이 소유한다.
        let band = budget
            - crate::renderer::hwpunit_to_px(
                i32::from(rows.table.common.margin.bottom.max(0)),
                dpi,
            );
        (band > self.cut_res.occupied_height()).then_some((band, band))
    }

    /// 저장 그림 칸이 이어지며 형제 행의 물리 공간을 보존하는 컷의 예약 높이.
    pub(in crate::renderer::typeset) fn stored_picture_frame_height(
        &self,
        rows: &RowBlockQuery<'_>,
        block: &RowBlockCandidate,
        start: &[usize],
        end_row: usize,
    ) -> Option<f64> {
        if !self.use_offsets {
            return None;
        }
        let partial_picture = rows
            .layout_engine
            .row_block_cut_has_partial_stored_pictures(
                rows.table,
                (block.b_start, block.b_end),
                start,
                &self.cut_res.end_cut,
                rows.styles,
            );
        let owns_physical_row = (block.b_start..end_row).any(|row| {
            rows.layout_engine.row_block_cut_uses_measured_height(
                rows.table,
                (block.b_start, block.b_end),
                row,
                start,
                &self.cut_res.end_cut,
                rows.styles,
            )
        });
        (partial_picture && owns_physical_row).then(|| {
            rows.fragment_height(block, end_row, start, &self.cut_res.end_cut)
                .max(self.cut_res.consumed_height)
        })
    }

    /// 부모가 끝 컷을 기록한 뒤 원래 시점에 호출한다. 측정을 select 시점으로 앞당기지 않는다.
    pub(in crate::renderer::typeset) fn occupied_height(
        &self,
        rows: &RowBlockQuery<'_>,
        block: &RowBlockCandidate,
        blk_start_cut: &[usize],
        end_row: usize,
    ) -> f64 {
        // 수용한 같은 컷의 그림 내용과 완전 형제 행의 물리 공간을 함께 예약한다.
        if let Some(height) = self.stored_picture_frame_height(rows, block, blk_start_cut, end_row)
        {
            return height;
        }
        let Self {
            cut_res,
            use_offsets,
            ..
        } = *self;
        let RowBlockQuery {
            layout_engine,
            table,
            styles,
            ..
        } = *rows;
        let RowBlockCandidate { b_start, b_end, .. } = *block;
        if use_offsets {
            // [#2287] 오프셋(밴드) 컷의 페이지 소비 권위는 컷 워크의
            // physical_height다. 부분 컷 최소 높이는 consumed_height로
            // 별도 판정하며, per-row 합산은 여기서 대체하지 않는다.
            // per-row 합산
            // (block_fragment_height)은 rowspan 걸침 셀의 유닛을 행
            // 단위로 배분하지 못해 양방향으로 발산한다:
            // - 연속분(start_cut)에서 row_span==1 필터로 **0 평가**
            //   (완전 증발 — 표 밀집 -40~-64쪽의 결함 1), 또는
            // - 첫 조각에서 걸침 셀 유닛 전량이 계상되어 **블록 전체로
            //   과대** (교육부 47×9 r2..4: frag 2354.6 vs 컷 450.7 —
            //   p25 가 2396px 로 만재되어 p26 sliver + p30 tail
            //   overflow, PR #2290 P1 리뷰).
            // 같은 컷의 유닛별 물리 상자를 그대로 예약한다.
            cut_res.occupied_height()
        } else {
            let content_height = layout_engine.row_block_content_height(
                table,
                b_start,
                b_end,
                blk_start_cut,
                &cut_res.end_cut,
                styles,
            );
            content_height.max(rows.fragment_height(
                block,
                end_row,
                blk_start_cut,
                &cut_res.end_cut,
            ))
        }
    }
}
