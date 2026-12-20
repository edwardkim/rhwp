//! 행 경계에서 쪽을 넘는 중첩 표 조각의 쪽 프레임과 병합 칸 이어받기.

use super::{LayoutEngine, ResolvedStyleSet};
use crate::model::table::Table;
use crate::renderer::{
    float_placement::single_cell_page_fragment_bottom, hwpunit_to_px, pagination::NestedRowTrim,
};

/// 한 조각이 그리는 중첩 표 행 창.
pub(crate) struct NestedRowPageBand {
    /// 병합 칸이 이어받은 몫을 더한 행 높이 `(행, 더한 높이)`.
    pub(crate) row_growth: Vec<(usize, f64)>,
    /// 조각이 차지하는 높이. 쪽 프레임이 닫으면 그 프레임 높이다.
    pub(crate) visible_height: f64,
    /// 쪽 프레임이 끝 행에서 줄인 몫.
    pub(crate) trim: f64,
}

impl LayoutEngine {
    /// 앞 조각이 줄인 끝 행에서 시작한 병합 칸이 이번 조각에서 다시 갖는 높이.
    ///
    /// 병합 칸은 선언 높이를 지킨다. 앞 조각이 그 칸의 행을 `trim` 만큼 줄였으면 칸의
    /// 마지막 행이 `선언 높이 − (행 합 − trim)` 을 더 갖는다. 행 합이 이미 선언 높이를
    /// 넘으면 더할 몫이 없다(pps_design_eval_guideline_comparison 35쪽: 행 5–6 칸은
    /// +283HU, 행 7–8 칸은 행 합이 선언보다 283HU 커서 0).
    fn nested_span_growth_after_trim(
        &self,
        child: &Table,
        row_heights: &[f64],
        start_row: usize,
        end_row: usize,
        trim: f64,
    ) -> Vec<(usize, f64)> {
        let spacing = hwpunit_to_px(i32::from(child.cell_spacing), self.dpi);
        let mut growth: Vec<(usize, f64)> = Vec::new();
        for cell in &child.cells {
            let first = usize::from(cell.row);
            let last = first + usize::from(cell.row_span.max(1)) - 1;
            if first >= start_row || last < start_row || last >= end_row {
                continue;
            }
            let Some(rows) = row_heights.get(first..=last) else {
                continue;
            };
            let sum = rows.iter().sum::<f64>() + spacing * (last - first) as f64;
            let declared = hwpunit_to_px(cell.height as i32, self.dpi);
            let owed = (declared - (sum - trim)).min(trim);
            if owed <= hwpunit_to_px(1, self.dpi) {
                continue;
            }
            match growth.iter_mut().find(|(row, _)| *row == last) {
                Some((_, height)) => *height = height.max(owed),
                None => growth.push((last, owed)),
            }
        }
        growth
    }

    /// 행 창 `[start_row, end_row)` 의 조각 상자.
    ///
    /// `frame_bottom` 은 중첩 표 위끝에서 부모 칸 안쪽 아래까지의 거리다. 비끝 조각은
    /// 그 선에서 표 아래 바깥여백과 조각 inset 을 뺀 자리에서 닫히고, 그 선을 넘는
    /// 끝 행의 빈 띠는 버린다. 끝 행의 내용이 그 선을 넘으면 프레임으로 줄이지 않는다.
    /// 행 0 에서 시작하는 첫 조각은 저장 개체 프레임이 닫으므로 여기서 줄이지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn nested_row_page_band(
        &self,
        child: &Table,
        row_heights: &[f64],
        start_row: usize,
        end_row: usize,
        header_height: f64,
        frame_bottom: Option<f64>,
        incoming_trim: Option<f64>,
        styles: &ResolvedStyleSet,
    ) -> NestedRowPageBand {
        let spacing = hwpunit_to_px(i32::from(child.cell_spacing), self.dpi);
        let row_growth = incoming_trim
            .filter(|trim| *trim > 0.0 && start_row > 0)
            .map(|trim| {
                self.nested_span_growth_after_trim(child, row_heights, start_row, end_row, trim)
            })
            .unwrap_or_default();
        let row_height = |row: usize| {
            row_heights.get(row).copied().unwrap_or(0.0)
                + row_growth
                    .iter()
                    .find(|(grown, _)| *grown == row)
                    .map_or(0.0, |(_, height)| *height)
        };
        let mut total = 0.0;
        for row in start_row..end_row {
            total += row_height(row);
            if row + 1 < end_row {
                total += spacing;
            }
        }
        // 첫 조각은 저장 개체 높이가 소유한다(kps-ai 65쪽: 첫 물리 조각 = 저장 첫 프레임 높이).
        // 쪽 프레임은 그 뒤에 이어받은 비끝 조각만 닫는다.
        let closes_page =
            start_row > 0 && end_row > start_row && end_row < usize::from(child.row_count);
        let frame = frame_bottom
            .filter(|_| closes_page)
            .map(|bottom| single_cell_page_fragment_bottom(child, bottom, self.dpi) - header_height)
            .filter(|frame| *frame + 0.01 < total);
        let Some(frame) = frame else {
            return NestedRowPageBand {
                row_growth,
                visible_height: total,
                trim: 0.0,
            };
        };
        let last = end_row - 1;
        // 끝 행에서 닫히는 칸의 내용은 줄인 상자 안에 남아야 한다.
        let last_content = child
            .cells
            .iter()
            .filter(|cell| usize::from(cell.row) == last && cell.row_span <= 1)
            .map(|cell| {
                let (_, _, pad_top, pad_bottom) = self.resolve_cell_padding(cell, child);
                self.cell_units_content_height(cell, child, styles) + pad_top + pad_bottom
            })
            .fold(0.0f64, f64::max);
        let minimum = total - row_height(last) + last_content;
        if frame + 0.01 < minimum {
            return NestedRowPageBand {
                row_growth,
                visible_height: total,
                trim: 0.0,
            };
        }
        NestedRowPageBand {
            row_growth,
            visible_height: frame,
            trim: total - frame,
        }
    }

    /// 이번 조각의 중첩 표가 이어받는 앞 조각의 줄인 몫.
    pub(crate) fn incoming_nested_row_trim(
        trims: &[NestedRowTrim],
        cell_index: usize,
        para_index: usize,
        start_row: usize,
    ) -> Option<f64> {
        trims
            .iter()
            .find(|trim| {
                trim.cell_index == cell_index
                    && trim.para_index == para_index
                    && trim.child_row + 1 == start_row
            })
            .map(|trim| trim.trim)
    }
}
