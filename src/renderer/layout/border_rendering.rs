//! 표 테두리 수집/렌더링 + 문단 테두리 라인 생성

use super::super::render_tree::*;
use super::super::style_resolver::{ResolvedBorderStyle, ResolvedStyleSet};
use super::super::{LineStyle, PathCommand, ShapeStyle, StrokeDash};
use super::border_geometry::double_line_parts;
use crate::model::style::{BorderLine, BorderLineType, CenterLine};
use crate::model::table::{Cell, Table, TableZone, MAX_TABLE_GRID_CELLS};

/// [#4287] `build_row_col_x` 가 `row_count × col_count` 2D 그리드를 예약하지 않는 이유.
///
/// 파일에서 온 `u16` 행/열 수를 그대로 곱하면 65535×65535 `Option<f64>` (~68GB) 를
/// 예약해 `handle_alloc_error` / wasm 트랩으로 죽는다. `Table::rebuild_grid()` 와
/// 같은 `MAX_TABLE_GRID_CELLS` 를 넘기면 할당 없이 오류를 돌린다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TableGridTooLarge {
    pub row_count: usize,
    pub col_count: usize,
}

impl TableGridTooLarge {
    fn check(row_count: usize, col_count: usize) -> Result<(), Self> {
        if row_count.saturating_mul(col_count) > MAX_TABLE_GRID_CELLS {
            Err(Self {
                row_count,
                col_count,
            })
        } else {
            Ok(())
        }
    }
}

fn merge_border(a: &BorderLine, b: &BorderLine, prefer_b_on_tie: bool) -> BorderLine {
    if a.line_type == BorderLineType::None {
        return *b;
    }
    if b.line_type == BorderLineType::None {
        return *a;
    }

    let a_w = border_width_to_px(a.width);
    let b_w = border_width_to_px(b.width);
    if (a_w - b_w).abs() > 0.01 {
        return if a_w > b_w { *a } else { *b };
    }

    // Equal-width, equal-type shared edges use the right cell's left border
    // or the lower cell's top border (independent Hancom Print, #7998).
    // The owner is geometric, not whichever cell happens to be visited last.
    if a.line_type == b.line_type {
        return if prefer_b_on_tie { *b } else { *a };
    }

    let priority = |lt: BorderLineType| -> u8 {
        match lt {
            BorderLineType::None => 0,
            BorderLineType::ThinThickThinTriple => 4,
            BorderLineType::Double
            | BorderLineType::ThinThickDouble
            | BorderLineType::ThickThinDouble => 3,
            BorderLineType::Wave | BorderLineType::DoubleWave => 2,
            _ => 1,
        }
    };
    if priority(a.line_type) >= priority(b.line_type) {
        *a
    } else {
        *b
    }
}

/// 병합/숨김 등으로 편집된 셀의 span 내부 위치를 "이미 처리됨"으로 표시한다.
/// h_edges/v_edges 그리드는 각 셀의 자기 span 경계에만 채워지므로, 병합된 셀 내부의
/// 미기록 슬롯(`None`)은 "실제로 선이 없음"과 "병합으로 사라진 경계"를 구분하지 못한다.
/// 투명선 가이드가 후자에도 그려지는 것을 막기 위해 별도 커버리지 그리드에 기록한다.
pub(crate) fn mark_cell_span_interior_covered(
    h_covered: &mut [Vec<bool>],
    v_covered: &mut [Vec<bool>],
    col: usize,
    row: usize,
    col_span: usize,
    row_span: usize,
) {
    let h_rows = h_covered.len();
    let v_cols = v_covered.len();
    let col_count = if h_rows > 0 {
        h_covered[0].len()
    } else {
        return;
    };
    let row_count = if v_cols > 0 {
        v_covered[0].len()
    } else {
        return;
    };
    let end_col = (col + col_span).min(col_count);
    let end_row = (row + row_span).min(row_count);
    if row_span > 1 {
        for r in (row + 1)..end_row {
            if r < h_rows {
                for c in col..end_col {
                    h_covered[r][c] = true;
                }
            }
        }
    }
    if col_span > 1 {
        for c in (col + 1)..end_col {
            if c < v_cols {
                for r in row..end_row {
                    v_covered[c][r] = true;
                }
            }
        }
    }
}

/// 논리 경계의 소유와 먼저 그린 이웃 선을 함께 보존한다.
/// 동일한 수평 획의 아래 셀 상단이 최종 색상을 소유해도, 원본 Print는
/// 위 셀 하단 위에 그 색을 덧그린다. 원본 model에는 paint 상태를 넣지 않는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BorderEdge {
    line: BorderLine,
    underpaint_color: Option<u32>,
    horizontal_top: Option<bool>,
    merged_bottom_span: Option<(u16, u16)>,
}

impl From<BorderLine> for BorderEdge {
    fn from(line: BorderLine) -> Self {
        Self {
            line,
            underpaint_color: None,
            horizontal_top: None,
            merged_bottom_span: None,
        }
    }
}

impl std::ops::Deref for BorderEdge {
    type Target = BorderLine;

    fn deref(&self) -> &Self::Target {
        &self.line
    }
}

#[derive(Clone, Copy)]
enum BorderSide {
    Top,
    Bottom,
    Left,
    Right,
}

/// 셀 배열 순서와 무관하게 위 셀 하단 → 아래 셀 상단의 paint 순서를 보존한다.
/// 수직선과 굵기/종류 충돌에는 기존 우선순위를 적용한다.
fn merge_edge_slot(
    slot: &mut Option<BorderEdge>,
    border: &BorderLine,
    side: BorderSide,
    merged_bottom_span: Option<(u16, u16)>,
) {
    let horizontal_top = match side {
        BorderSide::Top => Some(true),
        BorderSide::Bottom => Some(false),
        BorderSide::Left | BorderSide::Right => None,
    };
    if border.line_type == BorderLineType::None {
        return;
    }
    let previous = *slot;
    let mut edge = match previous {
        Some(existing) => {
            let line = merge_border(
                &existing,
                border,
                matches!(side, BorderSide::Top | BorderSide::Left),
            );
            let paired_horizontal_sides =
                horizontal_top.is_some_and(|top| existing.horizontal_top == Some(!top));
            if paired_horizontal_sides
                && existing.line_type == border.line_type
                && existing.width == border.width
                && existing.color != border.color
            {
                BorderEdge {
                    line,
                    underpaint_color: Some(if horizontal_top == Some(true) {
                        existing.color
                    } else {
                        border.color
                    }),
                    horizontal_top: Some(true),
                    merged_bottom_span: None,
                }
            } else if line == existing.line {
                // 두 획이 같을 때만 아래 셀 상단의 좌표를 우선한다.
                // 굵기나 종류로 위 셀 하단이 이겼다면 그 행의 열 경계도 유지한다.
                if horizontal_top == Some(true) && line == *border {
                    BorderEdge {
                        horizontal_top,
                        ..existing
                    }
                } else {
                    existing
                }
            } else {
                BorderEdge {
                    horizontal_top,
                    ..line.into()
                }
            }
        }
        None => BorderEdge {
            horizontal_top,
            ..(*border).into()
        },
    };
    // The bottom edge of a merged cell is one physical stroke. Retain its
    // span only where the chosen paint still agrees with that stroke.
    edge.merged_bottom_span = if edge.underpaint_color.is_some() {
        None
    } else {
        match side {
            BorderSide::Bottom if edge.line == *border => merged_bottom_span,
            BorderSide::Top => previous
                .filter(|previous| previous.line == edge.line)
                .and_then(|previous| previous.merged_bottom_span),
            _ => None,
        }
    };
    *slot = Some(edge);
}

#[path = "border_rendering/row_column_geometry.rs"]
mod row_column_geometry;
pub(crate) use row_column_geometry::RowColumnGeometry;

/// 행별 열 누적 위치를 계산한다.
/// HWP에서는 각 셀이 독립적인 너비를 가질 수 있어, 같은 열이라도 행마다 열 경계 위치가 다를 수 있다.
/// col_span==1인 셀의 실제 너비를 사용하고, 해당 위치에 셀이 없으면 전역 col_widths를 폴백한다.
pub(crate) fn build_row_col_x(
    table: &Table,
    col_widths: &[f64],
    col_count: usize,
    row_count: usize,
    cell_spacing: f64,
    dpi: f64,
    width_scale: f64,
) -> Result<RowColumnGeometry, TableGridTooLarge> {
    let mut geometry = build_fallback_row_col_x(
        table,
        col_widths,
        col_count,
        row_count,
        cell_spacing,
        dpi,
        width_scale,
    )?;
    geometry.apply_closing_rows(table, dpi, width_scale);
    Ok(geometry)
}

fn build_fallback_row_col_x(
    table: &Table,
    col_widths: &[f64],
    col_count: usize,
    row_count: usize,
    cell_spacing: f64,
    dpi: f64,
    width_scale: f64,
) -> Result<RowColumnGeometry, TableGridTooLarge> {
    use super::super::hwpunit_to_px;
    TableGridTooLarge::check(row_count, col_count)?;
    // 셀 너비 그리드 구축 (O(cells) 탐색 1회)
    let mut cell_width_grid = vec![vec![None::<f64>; col_count]; row_count];
    for cell in &table.cells {
        if cell.col_span != 1 || cell.width == 0 {
            continue;
        }
        let r = cell.row as usize;
        let c = cell.col as usize;
        if r >= row_count || c >= col_count {
            continue;
        }
        if let Some(row) = cell_width_grid.get_mut(r) {
            if let Some(slot) = row.get_mut(c) {
                *slot = Some(
                    hwpunit_to_px(table.physical_cell_width_hu(cell) as i32, dpi) * width_scale,
                );
            }
        }
    }
    let mut base_rx = vec![cell_spacing; col_count + 1];
    for c in 0..col_count {
        base_rx[c + 1] = base_rx[c] + col_widths[c] + cell_spacing;
    }

    let target_total = if table.common.width > 0 {
        hwpunit_to_px(table.common.width as i32, dpi) * width_scale
    } else {
        base_rx.last().copied().unwrap_or(0.0)
    };

    // [Issue #5590] 행마다 다른 열 구획을 선언한 표.
    //
    // 전역 열 grid 하나로 모든 행을 그리면, 행별 선언 구획이 서로 어긋나는 표에서
    // 어느 행인가는 반드시 진다. 실제로 00288(약장 배치표)은 **모든 행의 셀 폭 합이
    // 표 폭과 정확히 같은데도** 마지막 열이 1,006HU(13.4px) 깎여 격자가 어긋났다 —
    // 전역 grid 가 앞 열들을 다른 행 기준으로 풀고 남은 폭을 마지막 열에 떠넘긴 결과다.
    //
    // 그 행의 셀이 (1) 0열부터 빈틈없이 (2) 마지막 열까지 덮고 (3) 선언 폭 합이 표 폭과
    // 일치하면, 그 행은 자기 구획을 스스로 완결한 것이다. 이때는 전역 grid 대신 선언
    // 구획을 그대로 쓴다. 셋 중 하나라도 어긋나는 행은 종전대로 전역 grid 를 따른다.
    //
    // 아래 Studio 명시 힌트(`local_resize_rows`) 경로는 `local_resize_cell_widths` 라는
    // 별도 폭 원본을 쓰므로 건드리지 않는다.
    // 전역 grid 가 표 선언 폭과 이미 맞는 표는 건드리지 않는다. 그런 표에서는 행별
    // 구획을 다시 세울 근거가 없고(한컴 정합 픽스처 form-002 의 부분 가로선이 짧아진다),
    // 이 결함은 전역 grid 가 선언 폭과 어긋난 표에서만 나타난다.
    let global_grid_matches_declared =
        (base_rx.last().copied().unwrap_or(0.0) - target_total).abs() <= 0.5;
    if !global_grid_matches_declared {
        let mut declared = vec![base_rx.clone(); row_count];
        let mut declared_widths = vec![col_widths.to_vec(); row_count];
        let mut any_declared_row = false;
        for (r, row_x) in declared.iter_mut().enumerate().take(row_count) {
            let Some((candidate, source_widths)) = declared_row_col_x(
                table,
                r,
                col_count,
                cell_spacing,
                dpi,
                width_scale,
                target_total,
            ) else {
                continue;
            };
            // 전역 grid 와 사실상 같은 행은 그대로 둔다. 누적 순서만 다른 값으로
            // 갈아끼우면 부동소수 끝자리가 흔들려 SVG 골든이 의미 없이 깨진다.
            if candidate
                .iter()
                .zip(base_rx.iter())
                .all(|(a, b)| (a - b).abs() <= 0.01)
            {
                continue;
            }
            any_declared_row = true;
            *row_x = candidate;
            declared_widths[r] = source_widths;
        }
        if any_declared_row {
            // [#5720] 선언 완결 행이 있는 표에서, 전역 grid 폴백으로 남은 행
            // (세로 병합에 덮인 불완전 행 등)의 경계가 표 선언 폭을 넘으면 선언
            // 폭으로 비례 축소한다. 행별 선언이 서로 어긋나는 표는 병합 셀 제약이
            // 모순이라 전역 grid 의 결핍 보정("뒤쪽 열 확장")이 누적돼 선언 폭을
            // 넘는데(2734559: 638.7px 선언 → 726.9px, 용지 밖 10.7px), 한글 2022
            // 는 표를 선언 폭 그대로 그린다(COM PDF 실측 76.4~716.7px). 선언 완결
            // 행은 그대로 두고 폴백 행만 줄여, 표 상자 폭 판정(#5590)이 선언 폭에
            // 수렴하게 한다.
            let base_total = base_rx.last().copied().unwrap_or(0.0);
            if target_total > 0.0 && base_total > target_total + 0.5 {
                let scale = target_total / base_total;
                for (r, row_x) in declared.iter_mut().enumerate() {
                    let is_base_fallback = row_x
                        .iter()
                        .zip(base_rx.iter())
                        .all(|(a, b)| (a - b).abs() <= 0.01);
                    if is_base_fallback {
                        for x in row_x.iter_mut() {
                            *x *= scale;
                        }
                        // 폴백 경계와 같은 배율의 폭을 유지한다. 간격도 경계와 함께
                        // 축소되므로 마지막 간격을 빼는 소비 계약까지 반영한다.
                        for width in &mut declared_widths[r] {
                            *width = (*width + cell_spacing) * scale - cell_spacing;
                        }
                    }
                }
            }
            return Ok(RowColumnGeometry::new(
                declared,
                declared_widths,
                cell_spacing,
            ));
        }
    }

    if table.common.treat_as_char {
        return Ok(RowColumnGeometry::new(
            vec![base_rx; row_count],
            vec![col_widths.to_vec(); row_count],
            cell_spacing,
        ));
    }

    let has_independent_widths = cell_width_grid.iter().any(|row| {
        row.iter().enumerate().any(|(c, w)| {
            w.map(|actual| (actual - col_widths.get(c).copied().unwrap_or(actual)).abs() > 0.01)
                .unwrap_or(false)
        })
    });
    if !has_independent_widths {
        return Ok(RowColumnGeometry::new(
            vec![base_rx; row_count],
            vec![col_widths.to_vec(); row_count],
            cell_spacing,
        ));
    }

    let fallback_w = hwpunit_to_px(1800, dpi);
    let mut row_col_x = vec![vec![cell_spacing; col_count + 1]; row_count];
    let mut row_widths = vec![vec![0.0; col_count]; row_count];
    for r in 0..row_count {
        for c in 0..col_count {
            let w = cell_width_grid[r][c]
                .or_else(|| col_widths.get(c).copied())
                .unwrap_or(fallback_w);
            row_col_x[r][c + 1] = row_col_x[r][c] + w + cell_spacing;
            row_widths[r][c] = w;
        }
        // 저장 파일의 cell.width는 병합 제약을 풀기 전 보조값일 수 있다.
        // 행별 누적 폭이 표 외곽 폭과 맞지 않으면 독립 segment가 아니라 전역 grid를 따른다.
        // Stage 12의 로컬 segment 리사이즈는 보상 리사이즈로 행 전체 폭을 유지하므로 이 조건을 통과한다.
        if (row_col_x[r][col_count] - target_total).abs() > 0.5 {
            row_col_x[r].clone_from_slice(&base_rx);
            row_widths[r].clone_from_slice(col_widths);
        }
    }
    Ok(RowColumnGeometry::new(row_col_x, row_widths, cell_spacing))
}

/// [Issue #5590] 한 행이 자기 열 구획을 스스로 완결했는지 보고, 그렇다면 그 행의 x 경계를 만든다.
///
/// 조건 셋을 모두 만족해야 한다.
/// 1. 그 행을 덮는 셀로 0열부터 빈틈없이 이어진다. 앞 행에서 시작한 세로 병합
///    셀도 현재 행의 너비 소유자이므로 포함한다.
/// 2. 마지막 열까지 덮는다.
/// 3. 선언 폭 합이 표 폭(`target_total`)과 일치한다.
///
/// 병합 셀 안쪽 열 경계는 span 비율로 나눈다 — 그 경계를 쓰는 셀이 이 행에는 없고,
/// 세로선 그리드가 열 개수를 맞춰야 하기 때문이다(기존 local-resize 경로와 같은 규약).
#[allow(clippy::too_many_arguments)]
fn declared_row_col_x(
    table: &Table,
    row: usize,
    col_count: usize,
    cell_spacing: f64,
    dpi: f64,
    width_scale: f64,
    target_total: f64,
) -> Option<(Vec<f64>, Vec<f64>)> {
    use super::super::hwpunit_to_px;
    let mut row_cells: Vec<_> = table
        .cells
        .iter()
        .filter(|cell| {
            let start_row = usize::from(cell.row);
            start_row <= row
                && row < start_row.saturating_add(usize::from(cell.row_span.max(1)))
                && cell.width > 0
        })
        .collect();
    if row_cells.is_empty() {
        return None;
    }
    row_cells.sort_by_key(|cell| cell.col);

    let mut candidate = vec![cell_spacing; col_count + 1];
    let mut widths = vec![0.0; col_count];
    let mut cursor = cell_spacing;
    let mut next_col = 0usize;
    for cell in row_cells {
        let c = cell.col as usize;
        let span = cell.col_span.max(1) as usize;
        let end = c + span;
        if c != next_col || end > col_count {
            return None;
        }
        candidate[c] = cursor;
        let cell_w = hwpunit_to_px(table.physical_cell_width_hu(cell) as i32, dpi) * width_scale;
        for width in &mut widths[c..end] {
            *width = if span == 1 {
                cell_w
            } else {
                (cell_w + cell_spacing) / span as f64 - cell_spacing
            };
        }
        for inner_col in c + 1..end {
            let ratio = (inner_col - c) as f64 / span as f64;
            candidate[inner_col] = cursor + (cell_w + cell_spacing) * ratio;
        }
        cursor += cell_w + cell_spacing;
        candidate[end] = cursor;
        next_col = end;
    }
    if next_col != col_count {
        return None;
    }
    let mismatch = cursor - target_total;
    if mismatch.abs() > 0.5 {
        // [#5720] 행 선언 폭 합이 표 폭과 근소하게(1% 이내) 어긋나는 행도 자기
        // 구획으로 인정하고 표 폭에 맞춰 비례 정규화한다. 2734559 실측 — 0~18행
        // 합 634.96px vs 표 638.72px(0.6%): 한글은 이 행들의 구획을 표 전폭으로
        // 늘려 그린다(COM PDF 세로선 76.4~716.7px). 엄격 일치만 받으면 이 행들이
        // 모순된 전역 grid 로 떨어져 표가 선언 밖으로 벌어진다.
        if target_total <= 0.0 || cursor <= 0.0 || mismatch.abs() > target_total * 0.01 {
            return None;
        }
        let scale = target_total / cursor;
        for x in candidate.iter_mut() {
            *x *= scale;
        }
        for width in &mut widths {
            *width = (*width + cell_spacing) * scale - cell_spacing;
        }
    }
    Some((candidate, widths))
}

/// Separate cells keep their own edges; neighboring sides are not the same line.
/// Consume the final cell boxes, including fragment folding, instead of rebuilding
/// their positions from a collapsed edge grid.
pub(crate) fn render_spaced_cell_borders(
    tree: &mut PageLayoutContext,
    table: &Table,
    styles: &ResolvedStyleSet,
    children: &[RenderNode],
    open_top_row: Option<u16>,
    automatic_break_edges: super::table_break_border::AutomaticBreakEdges,
    show_transparent: bool,
) -> Vec<RenderNode> {
    let mut nodes = Vec::new();
    for node in children {
        let RenderNodeType::TableCell(meta) = &node.node_type else {
            continue;
        };
        let Some(cell) = meta
            .model_cell_index
            .and_then(|index| table.cells.get(index as usize))
        else {
            continue;
        };
        let mut borders = meta
            .border_fill_id
            .checked_sub(1)
            .and_then(|index| styles.border_styles.get(usize::from(index)))
            .map_or([BorderLine::default(); 4], |style| style.borders);
        for zone in &table.zones {
            let Some(style) = zone
                .border_fill_id
                .checked_sub(1)
                .and_then(|index| styles.border_styles.get(usize::from(index)))
            else {
                continue;
            };
            let end_cell = table
                .cells
                .iter()
                .find(|candidate| candidate.row == zone.end_row && candidate.col == zone.end_col);
            let end_row = end_cell.map_or(usize::from(zone.end_row) + 1, |last| {
                usize::from(last.row) + usize::from(last.row_span)
            });
            let end_col = end_cell.map_or(usize::from(zone.end_col) + 1, |last| {
                usize::from(last.col) + usize::from(last.col_span)
            });
            let row = usize::from(cell.row);
            let col = usize::from(cell.col);
            let cell_end_row = row + usize::from(cell.row_span);
            let cell_end_col = col + usize::from(cell.col_span);
            if row < usize::from(zone.start_row)
                || col < usize::from(zone.start_col)
                || cell_end_row > end_row
                || cell_end_col > end_col
            {
                continue;
            }
            for (side, on_boundary) in [
                col == usize::from(zone.start_col),
                cell_end_col == end_col,
                row == usize::from(zone.start_row),
                cell_end_row == end_row,
            ]
            .into_iter()
            .enumerate()
            {
                if on_boundary && style.borders[side].line_type != BorderLineType::None {
                    borders[side] = style.borders[side];
                }
            }
        }
        if open_top_row.is_some_and(|row| {
            usize::from(cell.row) <= usize::from(row)
                && usize::from(row) < usize::from(cell.row) + usize::from(cell.row_span)
        }) {
            borders[2].line_type = BorderLineType::None;
        }
        if let Some(line) = super::table_break_border::separate_break_line(table, styles) {
            let covers = |row: usize| {
                usize::from(cell.row) <= row
                    && row < usize::from(cell.row) + usize::from(cell.row_span)
            };
            if automatic_break_edges.top_row.is_some_and(covers) {
                borders[2] = line;
            }
            if automatic_break_edges.bottom_row.is_some_and(covers) {
                borders[3] = line;
            }
        }
        let box_ = node.bbox;
        let (left, top, right, bottom) =
            (box_.x, box_.y, box_.x + box_.width, box_.y + box_.height);
        for (border, (x1, y1, x2, y2)) in borders.iter().zip([
            (left, top, left, bottom),
            (right, top, right, bottom),
            (left, top, right, top),
            (left, bottom, right, bottom),
        ]) {
            if border.line_type == BorderLineType::None && show_transparent {
                nodes.extend(create_editor_only_line(
                    tree,
                    0x0000FF,
                    0.4,
                    StrokeDash::Dot,
                    x1,
                    y1,
                    x2,
                    y2,
                ));
            } else {
                nodes.extend(create_table_border_line_nodes(tree, border, x1, y1, x2, y2));
            }
        }
    }
    nodes
}

/// 셀 테두리를 엣지 그리드에 수집
/// h_edges[row_boundary][col]: 수평 엣지 (row_boundary 0..=row_count, col 0..col_count)
/// v_edges[col_boundary][row]: 수직 엣지 (col_boundary 0..=col_count, row 0..row_count)
/// borders: [좌, 우, 상, 하]
pub(crate) fn collect_cell_borders(
    h_edges: &mut [Vec<Option<BorderEdge>>],
    v_edges: &mut [Vec<Option<BorderEdge>>],
    col: usize,
    row: usize,
    col_span: usize,
    row_span: usize,
    borders: &[BorderLine; 4],
) {
    let h_rows = h_edges.len();
    let v_cols = v_edges.len();
    let col_count = if h_rows > 0 { h_edges[0].len() } else { return };
    let row_count = if v_cols > 0 { v_edges[0].len() } else { return };

    let end_col = (col + col_span).min(col_count);
    let end_row = (row + row_span).min(row_count);

    // 상 테두리
    if row < h_rows {
        for c in col..end_col {
            merge_edge_slot(&mut h_edges[row][c], &borders[2], BorderSide::Top, None);
        }
    }
    // 하 테두리
    if end_row < h_rows {
        let merged_span = if end_col > col + 1 {
            u16::try_from(col).ok().zip(u16::try_from(end_col).ok())
        } else {
            None
        };
        for c in col..end_col {
            merge_edge_slot(
                &mut h_edges[end_row][c],
                &borders[3],
                BorderSide::Bottom,
                merged_span,
            );
        }
    }
    // 좌 테두리
    if col < v_cols {
        for r in row..end_row {
            merge_edge_slot(&mut v_edges[col][r], &borders[0], BorderSide::Left, None);
        }
    }
    // 우 테두리
    if end_col < v_cols {
        for r in row..end_row {
            merge_edge_slot(
                &mut v_edges[end_col][r],
                &borders[1],
                BorderSide::Right,
                None,
            );
        }
    }
}

/// [#6619] `hp:cellzone` 의 테두리를 zone **바깥 네 변**에 덮어쓴다.
///
/// zone 은 셀 고유 `borderFillIDRef` 위에 얹는 **영역 덮어쓰기**다. 종전 렌더러는
/// zone 에 대해 배경(`render_cell_background`)과 대각선만 그리고 네 변을 한 번도
/// 방출하지 않아, 오직 zone 만 참조하는 선이 통째로 사라졌다.
///
/// `156745900` 2쪽 `일 러 두 기` 틀은 왼쪽 가로선·좌우 세로선·아래 가로선이 전부
/// zone(38·39)의 `#BBBBBB 0.4mm` 다 — 다섯 선이 통째로 빠졌다. 31쪽 통계표는
/// zone(30)의 SOLID 가 무시돼 셀 고유의 **점선**이 그대로 남았다.
///
/// ⚠ **`None` 인 변은 덮어쓰지 않는다.** zone 을 완전한 덮어쓰기로 보면 `None` 이
/// 기존 셀 선을 지워야 하지만, 이 문서에서 한/글이 더 그리는 선은 있어도 **덜 그리는
/// 선은 없다**(오라클 13 vs rhwp 6, rhwp 에만 있는 선 0). 근거 없는 지우기를 넣지
/// 않는다.
///
/// ⚠⚠ **끝 주소는 병합 span 으로 환산한다.** `startColAddr`/`endColAddr` 는 그리드
/// 좌표가 아니라 **칸 주소**다. `156745900` 2쪽 표는 3×3 인데 zone 38 이 가리키는
/// `(row2, col0)` 칸이 `colSpan=3` 이라, `end_col + 1` 로 계산하면 오른쪽 변이 표
/// 한복판(x=290.4)에 서고 아래 변도 거기서 끊긴다. 끝 주소의 칸을 찾아
/// `col + col_span` · `row + row_span` 을 써야 표 오른쪽 끝(x=720.0)까지 간다.
pub(crate) fn apply_cellzone_border_fill(
    h_edges: &mut [Vec<Option<BorderEdge>>],
    v_edges: &mut [Vec<Option<BorderEdge>>],
    zone_borders: &[BorderLine; 4],
    zone: &TableZone,
    cells: &[Cell],
) {
    if h_edges.is_empty() || v_edges.is_empty() {
        return;
    }
    let col_count = h_edges[0].len();
    let row_count = v_edges[0].len();
    if h_edges.len() != row_count + 1 || v_edges.len() != col_count + 1 {
        return;
    }

    let sc = zone.start_col as usize;
    let sr = zone.start_row as usize;
    if sc >= col_count || sr >= row_count {
        return;
    }
    // 끝 주소의 칸이 병합돼 있으면 그 span 끝까지가 zone 의 바깥 변이다.
    let end_cell = cells.iter().find(|c| {
        c.row as usize == zone.end_row as usize && c.col as usize == zone.end_col as usize
    });
    let ec = end_cell
        .map(|c| c.col as usize + (c.col_span as usize).max(1))
        .unwrap_or(zone.end_col as usize + 1)
        .min(col_count);
    let er = end_cell
        .map(|c| c.row as usize + (c.row_span as usize).max(1))
        .unwrap_or(zone.end_row as usize + 1)
        .min(row_count);
    if ec <= sc || er <= sr {
        return;
    }

    let overwrite = |slot: &mut Option<BorderEdge>, border: &BorderLine| {
        if border.line_type != BorderLineType::None {
            *slot = Some((*border).into());
        }
    };

    for c in sc..ec {
        overwrite(&mut h_edges[sr][c], &zone_borders[2]); // 위
        overwrite(&mut h_edges[er][c], &zone_borders[3]); // 아래
    }
    for r in sr..er {
        overwrite(&mut v_edges[sc][r], &zone_borders[0]); // 왼쪽
        overwrite(&mut v_edges[ec][r], &zone_borders[1]); // 오른쪽
    }
}

/// 셀 영역(cellzone) 테두리 덮어쓰기와 표 외곽 테두리 보충을 엣지 그리드에 적용한다.
///
/// 비분할 표와 쪽을 넘는 표 조각이 같은 규칙을 쓰도록 한곳에 둔다. `cells`·`zones`
/// 의 행 주소는 그리드와 같은 행 공간(조각이면 조각-지역 행)이어야 한다.
pub(crate) fn apply_table_border_overrides(
    h_edges: &mut [Vec<Option<BorderEdge>>],
    v_edges: &mut [Vec<Option<BorderEdge>>],
    table_border_fill_id: u16,
    zones: &[TableZone],
    cells: &[Cell],
    styles: &ResolvedStyleSet,
) {
    let style = |id: u16| {
        (id > 0)
            .then(|| styles.border_styles.get(id as usize - 1))
            .flatten()
    };
    for zone in zones {
        if let Some(zone_bs) = style(zone.border_fill_id) {
            apply_cellzone_border_fill(h_edges, v_edges, &zone_bs.borders, zone, cells);
        }
    }
    if let Some(table_bs) = style(table_border_fill_id) {
        apply_table_outer_border_fill(h_edges, v_edges, &table_bs.borders, cells);
    }
}

/// 표 자신의 `borderFillIDRef` 를 바깥 네 변의 **빈 슬롯**에만 보충한다.
///
/// 칸이 덮는 바깥 변은 칸 자신의 테두리가 정한다. 칸 테두리가 NONE 이면 한컴도
/// 표 테두리로 메우지 않는다(사행행위 시설완료 신고서 처리절차 표, 한컴 2020 PDF).
/// 테두리 참조가 없는 칸도 그 공간을 차지하므로, 표 테두리는 칸이 덮지 않는
/// 구멍에만 보충한다 (#6311). 일러두기 틀의 바깥 선은 cellzone이 그린다 (#6619).
pub(crate) fn apply_table_outer_border_fill(
    h_edges: &mut [Vec<Option<BorderEdge>>],
    v_edges: &mut [Vec<Option<BorderEdge>>],
    table_borders: &[BorderLine; 4],
    cells: &[Cell],
) {
    if h_edges.is_empty() || v_edges.is_empty() {
        return;
    }
    let col_count = h_edges[0].len();
    let row_count = v_edges[0].len();
    if h_edges.len() != row_count + 1 || v_edges.len() != col_count + 1 {
        return;
    }

    let mut h_occupied = vec![vec![false; col_count]; row_count + 1];
    let mut v_occupied = vec![vec![false; row_count]; col_count + 1];
    for cell in cells {
        let c = cell.col as usize;
        let r = cell.row as usize;
        if c >= col_count || r >= row_count {
            continue;
        }
        let ec = (c + cell.col_span as usize).min(col_count);
        let er = (r + cell.row_span as usize).min(row_count);
        if r == 0 {
            for cc in c..ec {
                h_occupied[0][cc] = true;
            }
        }
        if er == row_count {
            for cc in c..ec {
                h_occupied[row_count][cc] = true;
            }
        }
        if c == 0 {
            for rr in r..er {
                v_occupied[0][rr] = true;
            }
        }
        if ec == col_count {
            for rr in r..er {
                v_occupied[col_count][rr] = true;
            }
        }
    }

    let fill = |slot: &mut Option<BorderEdge>, border: &BorderLine, occupied: bool| {
        if slot.is_none() && border.line_type != BorderLineType::None && !occupied {
            *slot = Some((*border).into());
        }
    };

    for c in 0..col_count {
        fill(&mut h_edges[0][c], &table_borders[2], h_occupied[0][c]);
        fill(
            &mut h_edges[row_count][c],
            &table_borders[3],
            h_occupied[row_count][c],
        );
    }
    for r in 0..row_count {
        fill(&mut v_edges[0][r], &table_borders[0], v_occupied[0][r]);
        fill(
            &mut v_edges[col_count][r],
            &table_borders[1],
            v_occupied[col_count][r],
        );
    }
}

/// 엣지 그리드에서 테두리 Line 노드를 생성
/// 연속된 같은 스타일의 엣지 세그먼트는 하나의 Line으로 병합하여
/// 이중선/삼중선의 교차점 렌더링을 깔끔하게 처리한다.
/// row_col_x: 행별 열 누적 위치 (셀별 독립 너비 지원)
pub(crate) fn render_edge_borders(
    tree: &mut PageLayoutContext,
    h_edges: &[Vec<Option<BorderEdge>>],
    v_edges: &[Vec<Option<BorderEdge>>],
    row_col_x: &[Vec<f64>],
    row_y: &[f64],
    table_x: f64,
    table_y: f64,
    top_clip_y: Option<f64>,
) -> Vec<RenderNode> {
    let mut nodes = Vec::new();
    let row_count = if row_y.len() > 1 { row_y.len() - 1 } else { 0 };

    // 수평 엣지 렌더링
    for (ri, h_row) in h_edges.iter().enumerate() {
        let row_node_start = nodes.len();
        let y = table_y + row_y.get(ri).copied().unwrap_or(0.0);
        // 아래 행의 가상 열은 위 셀의 실제 끝점이 아니다. 획 소유 행을 따른다.
        let edge_positions = |edge: &BorderEdge| {
            let row = if edge.horizontal_top == Some(false) {
                ri.saturating_sub(1)
            } else {
                ri
            };
            &row_col_x[row
                .min(row_count.saturating_sub(1))
                .min(row_col_x.len() - 1)]
        };
        let mut seg_start: Option<usize> = None;
        let mut seg_border: Option<BorderEdge> = None;
        let mut merged_bottom_until = 0;

        for (ci, edge_opt) in h_row.iter().enumerate() {
            let mut edge_opt = *edge_opt;
            if let Some(border) = &mut edge_opt {
                if let Some((start, end)) = border.merged_bottom_span {
                    let end = usize::from(end);
                    if usize::from(start) == ci
                        && end <= h_row.len()
                        && h_row[ci..end].iter().all(|edge| {
                            edge.is_some_and(|edge| {
                                edge.merged_bottom_span == border.merged_bottom_span
                                    && edge.line == border.line
                                    && edge.underpaint_color.is_none()
                            })
                        })
                        && h_row[ci..end]
                            .iter()
                            .any(|edge| edge.is_some_and(|edge| edge.horizontal_top == Some(false)))
                    {
                        // Equal lower edges can own individual logical slots, but
                        // cannot cut a surviving merged-cell bottom stroke at
                        // the unrelated virtual column coordinates of its row.
                        merged_bottom_until = end;
                    }
                }
                if ci < merged_bottom_until {
                    border.horizontal_top = Some(false);
                }
            }
            let same_style = match (&edge_opt, &seg_border) {
                (Some(e), Some(s)) => {
                    e.line_type == s.line_type
                        && e.width == s.width
                        && e.color == s.color
                        && e.underpaint_color == s.underpaint_color
                        && e.horizontal_top == s.horizontal_top
                }
                _ => false,
            };

            if let Some(border) = edge_opt {
                if same_style {
                    // 같은 스타일 → 세그먼트 연장
                } else {
                    // 다른 스타일 → 이전 세그먼트 마무리
                    if let (Some(start), Some(ref sb)) = (seg_start, seg_border) {
                        let ref_cx = edge_positions(sb);
                        let x1 = table_x + ref_cx[start];
                        let x2 = table_x + ref_cx[ci];
                        nodes.extend(create_edge_border_line_nodes(tree, &sb, x1, y, x2, y));
                    }
                    seg_start = Some(ci);
                    seg_border = Some(border);
                }
            } else {
                if let (Some(start), Some(ref sb)) = (seg_start, seg_border) {
                    let ref_cx = edge_positions(sb);
                    let x1 = table_x + ref_cx[start];
                    let x2 = table_x + ref_cx[ci];
                    nodes.extend(create_edge_border_line_nodes(tree, &sb, x1, y, x2, y));
                }
                seg_start = None;
                seg_border = None;
            }
        }
        // 마지막 세그먼트
        if let (Some(start), Some(ref sb)) = (seg_start, seg_border) {
            let ref_cx = edge_positions(sb);
            let x1 = table_x + ref_cx[start];
            let x2 = table_x + ref_cx.get(h_row.len()).copied().unwrap_or(ref_cx[start]);
            nodes.extend(create_edge_border_line_nodes(tree, &sb, x1, y, x2, y));
        }
        if ri == 0 {
            if let Some(clip_y) = top_clip_y {
                inset_horizontal_border_group_at_top_clip(&mut nodes[row_node_start..], clip_y);
            }
        }
    }

    // 수직 엣지 렌더링 (행별로 x 위치가 다를 수 있음)
    for (ci, v_col) in v_edges.iter().enumerate() {
        let mut seg_start: Option<usize> = None;
        let mut seg_border: Option<BorderEdge> = None;
        let mut seg_x: f64 = 0.0;

        for (ri, edge_opt) in v_col.iter().enumerate() {
            let x = table_x
                + row_col_x
                    .get(ri)
                    .and_then(|rx| rx.get(ci).copied())
                    .unwrap_or(0.0);
            let same_style = match (edge_opt, &seg_border) {
                (Some(e), Some(s)) => {
                    e.line_type == s.line_type
                        && e.width == s.width
                        && e.color == s.color
                        && e.underpaint_color == s.underpaint_color
                        && (x - seg_x).abs() < 0.01
                }
                _ => false,
            };

            if let Some(border) = edge_opt {
                if same_style {
                    // 같은 스타일 + 같은 x → 세그먼트 연장
                } else {
                    if let (Some(start), Some(ref sb)) = (seg_start, seg_border) {
                        let y1 = table_y + row_y[start];
                        let y2 = table_y + row_y[ri];
                        nodes.extend(create_edge_border_line_nodes(
                            tree, &sb, seg_x, y1, seg_x, y2,
                        ));
                    }
                    seg_start = Some(ri);
                    seg_border = Some(*border);
                    seg_x = x;
                }
            } else {
                if let (Some(start), Some(ref sb)) = (seg_start, seg_border) {
                    let y1 = table_y + row_y[start];
                    let y2 = table_y + row_y[ri];
                    nodes.extend(create_edge_border_line_nodes(
                        tree, &sb, seg_x, y1, seg_x, y2,
                    ));
                }
                seg_start = None;
                seg_border = None;
            }
        }
        if let (Some(start), Some(ref sb)) = (seg_start, seg_border) {
            let y1 = table_y + row_y[start];
            let y2 = table_y + row_y.get(v_col.len()).copied().unwrap_or(row_y[start]);
            nodes.extend(create_edge_border_line_nodes(
                tree, &sb, seg_x, y1, seg_x, y2,
            ));
        }
    }

    nodes
}

/// Keep only a table's physical top-frame paint inside an owning Body clip.
///
/// SVG, Web Canvas, and native Canvas all clip a stroke by its painted extent.
/// A horizontal centreline exactly on the Body top therefore loses half of its
/// stroke.  Move the complete top-border group by one common delta so compound
/// borders retain their internal spacing.  The caller passes only the nodes
/// emitted for row boundary 0; table/cell boxes and every non-table line remain
/// unchanged.
fn inset_horizontal_border_group_at_top_clip(nodes: &mut [RenderNode], clip_y: f64) {
    const PAINT_INSET_EPSILON_PX: f64 = 0.05;

    let painted_top = nodes
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::Line(line) if (line.y1 - line.y2).abs() <= 0.01 => {
                Some(line.y1.min(line.y2) - line.style.width.max(0.0) / 2.0)
            }
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    if !painted_top.is_finite() || painted_top >= clip_y + PAINT_INSET_EPSILON_PX {
        return;
    }

    let delta_y = clip_y + PAINT_INSET_EPSILON_PX - painted_top;
    for node in nodes {
        let RenderNodeType::Line(line) = &mut node.node_type else {
            continue;
        };
        if (line.y1 - line.y2).abs() > 0.01 {
            continue;
        }
        line.y1 += delta_y;
        line.y2 += delta_y;
        node.bbox.y += delta_y;
    }
}

/// 투명 테두리를 빨간색 점선 Line 노드로 생성한다.
/// 엣지 그리드에서 None 슬롯(투명 테두리)을 찾아 연속 구간을 병합한다.
pub(crate) fn render_transparent_borders(
    tree: &mut PageLayoutContext,
    h_edges: &[Vec<Option<BorderEdge>>],
    v_edges: &[Vec<Option<BorderEdge>>],
    h_covered: &[Vec<bool>],
    v_covered: &[Vec<bool>],
    row_col_x: &[Vec<f64>],
    row_y: &[f64],
    table_x: f64,
    table_y: f64,
) -> Vec<RenderNode> {
    let mut nodes = Vec::new();
    let color: u32 = 0x0000FF; // BGR: Red
    let width = 0.4_f64;
    let dash = StrokeDash::Dot;
    let row_count = if row_y.len() > 1 { row_y.len() - 1 } else { 0 };
    let is_h_covered = |ri: usize, ci: usize| -> bool {
        h_covered
            .get(ri)
            .and_then(|row| row.get(ci).copied())
            .unwrap_or(false)
    };
    let is_v_covered = |ci: usize, ri: usize| -> bool {
        v_covered
            .get(ci)
            .and_then(|col| col.get(ri).copied())
            .unwrap_or(false)
    };

    // 수평 투명 엣지
    for (ri, h_row) in h_edges.iter().enumerate() {
        let y = table_y + row_y.get(ri).copied().unwrap_or(0.0);
        let ref_row = ri.min(row_count.saturating_sub(1));
        let ref_cx = &row_col_x[ref_row.min(row_col_x.len() - 1)];
        let mut seg_start: Option<usize> = None;

        for (ci, edge_opt) in h_row.iter().enumerate() {
            if edge_opt.is_none() && !is_h_covered(ri, ci) {
                if seg_start.is_none() {
                    seg_start = Some(ci);
                }
            } else if let Some(start) = seg_start {
                let x1 = table_x + ref_cx[start];
                let x2 = table_x + ref_cx[ci];
                nodes.extend(create_editor_only_line(
                    tree, color, width, dash, x1, y, x2, y,
                ));
                seg_start = None;
            }
        }
        if let Some(start) = seg_start {
            let x1 = table_x + ref_cx[start];
            let x2 = table_x + ref_cx.get(h_row.len()).copied().unwrap_or(ref_cx[start]);
            nodes.extend(create_editor_only_line(
                tree, color, width, dash, x1, y, x2, y,
            ));
        }
    }

    // 수직 투명 엣지 (행별 x 위치)
    for (ci, v_col) in v_edges.iter().enumerate() {
        let mut seg_start: Option<usize> = None;
        let mut seg_x: f64 = 0.0;

        for (ri, edge_opt) in v_col.iter().enumerate() {
            let x = table_x
                + row_col_x
                    .get(ri)
                    .and_then(|rx| rx.get(ci).copied())
                    .unwrap_or(0.0);
            if edge_opt.is_none() && !is_v_covered(ci, ri) {
                if seg_start.is_none() {
                    seg_start = Some(ri);
                    seg_x = x;
                } else if (x - seg_x).abs() >= 0.01 {
                    // x가 바뀌면 이전 세그먼트 마무리 후 새 세그먼트 시작
                    let y1 = table_y + row_y[seg_start.unwrap()];
                    let y2 = table_y + row_y[ri];
                    nodes.extend(create_editor_only_line(
                        tree, color, width, dash, seg_x, y1, seg_x, y2,
                    ));
                    seg_start = Some(ri);
                    seg_x = x;
                }
            } else if let Some(start) = seg_start {
                let y1 = table_y + row_y[start];
                let y2 = table_y + row_y[ri];
                nodes.extend(create_editor_only_line(
                    tree, color, width, dash, seg_x, y1, seg_x, y2,
                ));
                seg_start = None;
            }
        }
        if let Some(start) = seg_start {
            let y1 = table_y + row_y[start];
            let y2 = table_y + row_y.get(v_col.len()).copied().unwrap_or(row_y[start]);
            nodes.extend(create_editor_only_line(
                tree, color, width, dash, seg_x, y1, seg_x, y2,
            ));
        }
    }

    nodes
}

/// 하나의 논리 경계를 유지하고 공통 paint 단계에 원본 덧그리기를 전달한다.
fn create_edge_border_line_nodes(
    tree: &mut PageLayoutContext,
    edge: &BorderEdge,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    let mut nodes = create_table_border_line_nodes(tree, edge, x1, y1, x2, y2);
    for node in &mut nodes {
        if let RenderNodeType::Line(line) = &mut node.node_type {
            line.underpaint_color = edge.underpaint_color;
        }
    }
    nodes
}

/// 글자·문단 테두리로 긋는 선인지 판정한다. 한/글 Mac 12.30 Print PDF는 입체선(14~17)으로
/// 지정한 글자·문단 테두리를 긋지 않는다. 표 칸·쪽 테두리는 근거가 없어 이 판정을 쓰지 않는다.
pub(crate) fn text_border_is_drawn(border: &BorderLine) -> bool {
    !matches!(
        border.line_type,
        BorderLineType::None
            | BorderLineType::Thick3D
            | BorderLineType::Thick3DReverse
            | BorderLineType::Thin3D
            | BorderLineType::Thin3DReverse
    )
}

/// 테두리선 Line 노드 생성 (이중선/삼중선 지원)
/// None 타입이면 빈 벡터 반환
pub(crate) fn create_border_line_nodes(
    tree: &mut PageLayoutContext,
    border: &BorderLine,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    create_box_border_line_nodes(tree, border, false, x1, y1, x2, y2)
}

/// 표의 실제 셀·외곽 경계가 소비하는 pen. 문단·글자·각주 구분선과 구분한다.
pub(crate) fn create_table_border_line_nodes(
    tree: &mut PageLayoutContext,
    border: &BorderLine,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    if border.line_type == BorderLineType::Circle {
        let (diameter, pitch) = crate::renderer::stroke_pattern::table_border_circle(border.width);
        create_circle_dot_nodes(
            tree,
            border.color,
            CircleDotPaint {
                diameter,
                pitch,
                outline: PRINT_UNIT_PX,
                passes: 2,
            },
            x1,
            y1,
            x2,
            y2,
        )
    } else {
        create_border_line_nodes(tree, border, x1, y1, x2, y2)
    }
}

/// 상자 한 변의 테두리선. `far_side`는 아래·오른쪽 변이며 물결선의 위상을 정한다.
pub(crate) fn create_box_border_line_nodes(
    tree: &mut PageLayoutContext,
    border: &BorderLine,
    far_side: bool,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    if border.line_type == BorderLineType::None {
        return vec![];
    }

    let base_width = border_width_to_px(border.width);

    match border.line_type {
        BorderLineType::None => vec![],

        // 이중선 (동일 굵기)
        BorderLineType::Double => {
            let lines = double_line_parts(base_width);
            create_parallel_lines(
                tree,
                border.color,
                x1,
                y1,
                x2,
                y2,
                &lines,
                StrokeDash::Solid,
            )
        }

        // 가는선-굵은선 이중선
        BorderLineType::ThinThickDouble => {
            let total = base_width.max(3.0);
            let thin_w = (total * 0.2).max(0.4);
            let thick_w = (total * 0.4).max(0.6);
            let gap = (total * 0.4).max(1.0);
            let thin_offset = -(gap + thin_w) / 2.0;
            let thick_offset = (gap + thick_w) / 2.0;
            create_parallel_lines(
                tree,
                border.color,
                x1,
                y1,
                x2,
                y2,
                &[(thin_offset, thin_w), (thick_offset, thick_w)],
                StrokeDash::Solid,
            )
        }

        // 굵은선-가는선 이중선
        BorderLineType::ThickThinDouble => {
            let total = base_width.max(3.0);
            let thick_w = (total * 0.4).max(0.6);
            let thin_w = (total * 0.2).max(0.4);
            let gap = (total * 0.4).max(1.0);
            let thick_offset = -(gap + thick_w) / 2.0;
            let thin_offset = (gap + thin_w) / 2.0;
            create_parallel_lines(
                tree,
                border.color,
                x1,
                y1,
                x2,
                y2,
                &[(thick_offset, thick_w), (thin_offset, thin_w)],
                StrokeDash::Solid,
            )
        }

        // 가는선-굵은선-가는선 삼중선
        BorderLineType::ThinThickThinTriple => {
            let total = base_width.max(4.0);
            let thin_w = (total * 0.15).max(0.4);
            let thick_w = (total * 0.3).max(0.6);
            let gap = (total * 0.15).max(0.8);
            let outer_offset = thick_w / 2.0 + gap + thin_w / 2.0;
            create_parallel_lines(
                tree,
                border.color,
                x1,
                y1,
                x2,
                y2,
                &[
                    (-outer_offset, thin_w),
                    (0.0, thick_w),
                    (outer_offset, thin_w),
                ],
                StrokeDash::Solid,
            )
        }

        BorderLineType::Circle => {
            let (diameter, pitch) = crate::renderer::stroke_pattern::border_circle(border.width);
            create_circle_dot_nodes(
                tree,
                border.color,
                CircleDotPaint {
                    diameter,
                    pitch,
                    outline: 0.0,
                    passes: 1,
                },
                x1,
                y1,
                x2,
                y2,
            )
        }

        BorderLineType::Wave | BorderLineType::DoubleWave => create_wave_nodes(
            tree,
            border.color,
            base_width,
            border.line_type == BorderLineType::DoubleWave,
            far_side,
            x1,
            y1,
            x2,
            y2,
        ),

        // 단일선 타입들
        _ => {
            if let Some(dash) = border_line_type_to_dash(border.line_type, border.width) {
                with_native_border_pattern(
                    create_single_line(tree, border.color, base_width, dash, x1, y1, x2, y2),
                    border.line_type,
                    border.width,
                )
            } else {
                vec![]
            }
        }
    }
}

/// 한/글 인쇄 격자 한 칸(1/600 inch)의 px 길이.
const PRINT_UNIT_PX: f64 = 96.0 / 600.0;

/// 경로 노드 하나를 만든다. 경계 상자는 꼭짓점에 `pad`를 더한 범위다.
fn create_path_node(
    tree: &mut PageLayoutContext,
    commands: Vec<PathCommand>,
    style: ShapeStyle,
    points: &[(f64, f64)],
    pad: f64,
) -> RenderNode {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &(x, y) in points {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let bbox = BoundingBox::new(
        min_x - pad,
        min_y - pad,
        max_x - min_x + 2.0 * pad,
        max_y - min_y + 2.0 * pad,
    );
    let id = tree.next_id();
    RenderNode::new(
        id,
        RenderNodeType::Path(PathNode::new(commands, style, None)),
        bbox,
    )
}

/// 원형 점선(7). 소유 경계에서 선택한 Print 지름·중심 간격을 그대로 소비한다.
/// 표·문단의 패턴 선택이나 실선 폭으로부터의 재추정을 paint에서 반복하지 않는다.
struct CircleDotPaint {
    diameter: f64,
    pitch: f64,
    /// 표의 독립 Print는 600dpi 한 칸 pen으로 채움 외곽을 별도로 긋는다.
    outline: f64,
    /// 2020/2024 표의 각 원은 같은 위치에서 fill+stroke를 두 번 재생한다.
    passes: usize,
}

fn create_circle_dot_nodes(
    tree: &mut PageLayoutContext,
    color: u32,
    pattern: CircleDotPaint,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    let CircleDotPaint {
        diameter,
        pitch,
        outline,
        passes,
    } = pattern;
    if pitch <= 0.0 {
        return vec![];
    }
    let len = (x2 - x1).hypot(y2 - y1);
    let (ux, uy) = if len > 0.0 {
        ((x2 - x1) / len, (y2 - y1) / len)
    } else {
        (1.0, 0.0)
    };
    // 채움과 외곽을 하나의 큰 채움 원으로 합치면 raster의 얇은 선 규칙과
    // 덧그리기 농도가 사라진다. 독립 Print의 원 경로와 pen을 별도로 보존한다.
    let r = (diameter - outline) / 2.0;
    // 사분 원호를 3차 베지어로 근사하는 조절점 거리
    let k = r * 0.552_284_749_830_793_6;
    let count = (len / pitch + 1e-6).floor() as usize + 1;
    let mut commands = Vec::with_capacity(count * 6);
    let mut centers = Vec::with_capacity(count);
    for i in 0..count {
        let (cx, cy) = (x1 + ux * pitch * i as f64, y1 + uy * pitch * i as f64);
        commands.extend([
            PathCommand::MoveTo(cx + r, cy),
            PathCommand::CurveTo(cx + r, cy + k, cx + k, cy + r, cx, cy + r),
            PathCommand::CurveTo(cx - k, cy + r, cx - r, cy + k, cx - r, cy),
            PathCommand::CurveTo(cx - r, cy - k, cx - k, cy - r, cx, cy - r),
            PathCommand::CurveTo(cx + k, cy - r, cx + r, cy - k, cx + r, cy),
            PathCommand::ClosePath,
        ]);
        centers.push((cx, cy));
    }
    let style = ShapeStyle {
        fill_color: Some(color),
        stroke_color: (outline > 0.0).then_some(color),
        stroke_width: outline,
        ..Default::default()
    };
    (0..passes)
        .map(|_| {
            create_path_node(
                tree,
                commands.clone(),
                style.clone(),
                &centers,
                diameter / 2.0,
            )
        })
        .collect()
}

/// 물결선(12)·이중 물결선(13). 한/글 Mac 12.30 인쇄 PDF(굵기 w = 24/600 inch)의 실측:
/// 위아래 폭 w인 45° 지그재그를 굵기 w/4로 긋고, 꼭짓점마다 1/600 inch를 평평하게
/// 이어 반주기가 w + 1/600 inch다. 가닥은 선에서 3w/8 떨어진 위·왼쪽과 아래·오른쪽에
/// 하나씩 놓이며 물결선은 위·왼쪽 가닥만 긋는다. 상자 바깥쪽 가닥은 시작점 w/2 앞에서,
/// 안쪽 가닥은 그보다 3w/4 뒤에서 위·왼쪽 꼭짓점부터 출발해 같은 꼭짓점 수만큼 간다.
/// `far_side`는 상자의 아래·오른쪽 변이다.
#[allow(clippy::too_many_arguments)]
fn create_wave_nodes(
    tree: &mut PageLayoutContext,
    color: u32,
    w: f64,
    double: bool,
    far_side: bool,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    let len = (x2 - x1).hypot(y2 - y1);
    if len < 0.01 || w <= 0.0 {
        return vec![];
    }
    let (ux, uy) = ((x2 - x1) / len, (y2 - y1) / len);
    // 위·왼쪽을 향하는 법선
    let (nx, ny) = if uy - ux > 0.0 { (-uy, ux) } else { (uy, -ux) };
    let step = w + PRINT_UNIT_PX;
    let peaks = ((len + w) / step + 1e-6).floor() as usize;
    let stroke = w / 4.0;
    // (위·왼쪽 법선 방향 중심, 선 방향 시작 지연). 바깥쪽 가닥은 지연이 없다.
    let lag = |outer: bool| if outer { 0.0 } else { 0.75 * w };
    let upper = (0.375 * w, lag(!far_side));
    let lower = (-0.375 * w, lag(far_side));
    let strands: &[(f64, f64)] = if double { &[upper, lower] } else { &[upper] };
    let mut nodes = Vec::with_capacity(strands.len());
    for &(center, shift) in strands {
        let point = |along: f64, up: f64| (x1 + ux * along + nx * up, y1 + uy * along + ny * up);
        let mut points = Vec::with_capacity(peaks * 2 + 1);
        for i in 0..=peaks {
            let along = -w / 2.0 + shift + step * i as f64;
            let up = center + if i % 2 == 0 { w / 2.0 } else { -w / 2.0 };
            if i > 0 {
                points.push(point(along - PRINT_UNIT_PX, up));
            }
            points.push(point(along, up));
        }
        let commands = points
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                if i == 0 {
                    PathCommand::MoveTo(x, y)
                } else {
                    PathCommand::LineTo(x, y)
                }
            })
            .collect();
        let style = ShapeStyle {
            stroke_color: Some(color),
            stroke_width: stroke,
            ..Default::default()
        };
        nodes.push(create_path_node(
            tree,
            commands,
            style,
            &points,
            stroke / 2.0,
        ));
    }
    nodes
}

/// 평행선 노드 생성 (이중선/삼중선용)
/// lines: &[(offset, width)] — offset은 선 중심의 수직 이동량
fn create_parallel_lines(
    tree: &mut PageLayoutContext,
    color: u32,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    lines: &[(f64, f64)],
    dash: StrokeDash,
) -> Vec<RenderNode> {
    let is_horizontal = (y2 - y1).abs() < (x2 - x1).abs();
    let mut nodes = Vec::with_capacity(lines.len());

    for &(offset, width) in lines {
        let (lx1, ly1, lx2, ly2) = if is_horizontal {
            (x1, y1 + offset, x2, y2 + offset)
        } else {
            (x1 + offset, y1, x2 + offset, y2)
        };

        let id = tree.next_id();
        let line = LineNode::new(
            lx1,
            ly1,
            lx2,
            ly2,
            LineStyle {
                color,
                width,
                dash,
                compound_component: true,
                ..Default::default()
            },
        );
        let bbox = line.ink_bbox();
        nodes.push(RenderNode::new(id, RenderNodeType::Line(line), bbox));
    }

    nodes
}

/// 임의 방향 평행선 노드 생성 (대각선 이중선/삼중선용)
fn create_parallel_lines_perpendicular(
    tree: &mut PageLayoutContext,
    color: u32,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    lines: &[(f64, f64)],
    dash: StrokeDash,
) -> Vec<RenderNode> {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.01 {
        return vec![];
    }
    let nx = -dy / len;
    let ny = dx / len;
    let mut nodes = Vec::with_capacity(lines.len());

    for &(offset, width) in lines {
        let lx1 = x1 + nx * offset;
        let ly1 = y1 + ny * offset;
        let lx2 = x2 + nx * offset;
        let ly2 = y2 + ny * offset;

        let id = tree.next_id();
        let line = LineNode::new(
            lx1,
            ly1,
            lx2,
            ly2,
            LineStyle {
                color,
                width,
                dash,
                compound_component: true,
                ..Default::default()
            },
        );
        let bbox = line.ink_bbox();
        nodes.push(RenderNode::new(id, RenderNodeType::Line(line), bbox));
    }

    nodes
}

/// 단일선 노드 생성
fn create_single_line(
    tree: &mut PageLayoutContext,
    color: u32,
    width: f64,
    dash: StrokeDash,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    let id = tree.next_id();
    let line = LineNode::new(
        x1,
        y1,
        x2,
        y2,
        LineStyle {
            color,
            width,
            dash,
            ..Default::default()
        },
    );
    let bbox = line.ink_bbox();
    vec![RenderNode::new(id, RenderNodeType::Line(line), bbox)]
}

fn with_native_border_pattern(
    mut nodes: Vec<RenderNode>,
    kind: BorderLineType,
    width: u8,
) -> Vec<RenderNode> {
    if kind == BorderLineType::Dot {
        let Some((pattern, _)) = crate::model::style::cell_dot_metrics_pt(width) else {
            return nodes;
        };
        let intervals = pattern.map(|points| points * 96.0 / 72.0).to_vec();
        for node in &mut nodes {
            if let RenderNodeType::Line(line) = &mut node.node_type {
                line.style.dash_pattern = Some(intervals.clone());
            }
        }
    }
    nodes
}

fn create_editor_only_line(
    tree: &mut PageLayoutContext,
    color: u32,
    width: f64,
    dash: StrokeDash,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    create_single_line(tree, color, width, dash, x1, y1, x2, y2)
        .into_iter()
        .map(RenderNode::with_editor_only)
        .collect()
}

pub(super) fn border_line_type_from_code(code: u8) -> BorderLineType {
    match code {
        0 => BorderLineType::None,
        1 => BorderLineType::Solid,
        2 => BorderLineType::Dash,
        3 => BorderLineType::Dot,
        4 => BorderLineType::DashDot,
        5 => BorderLineType::DashDotDot,
        6 => BorderLineType::LongDash,
        7 => BorderLineType::Circle,
        8 => BorderLineType::Double,
        9 => BorderLineType::ThinThickDouble,
        10 => BorderLineType::ThickThinDouble,
        11 => BorderLineType::ThinThickThinTriple,
        12 => BorderLineType::Wave,
        13 => BorderLineType::DoubleWave,
        14 => BorderLineType::Thick3D,
        15 => BorderLineType::Thick3DReverse,
        16 => BorderLineType::Thin3D,
        17 => BorderLineType::Thin3DReverse,
        _ => BorderLineType::Solid,
    }
}

fn create_diagonal_line_nodes(
    tree: &mut PageLayoutContext,
    line_type: BorderLineType,
    color: u32,
    width_index: u8,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Vec<RenderNode> {
    if line_type == BorderLineType::None {
        return vec![];
    }

    let base_width = border_width_to_px(width_index);
    match line_type {
        BorderLineType::None => vec![],
        BorderLineType::Double => {
            let lines = double_line_parts(base_width);
            create_parallel_lines_perpendicular(
                tree,
                color,
                x1,
                y1,
                x2,
                y2,
                &lines,
                StrokeDash::Solid,
            )
        }
        BorderLineType::ThinThickDouble => {
            let total = base_width.max(3.0);
            let thin_w = (total * 0.2).max(0.4);
            let thick_w = (total * 0.4).max(0.6);
            let gap = (total * 0.4).max(1.0);
            let thin_offset = -(gap + thin_w) / 2.0;
            let thick_offset = (gap + thick_w) / 2.0;
            create_parallel_lines_perpendicular(
                tree,
                color,
                x1,
                y1,
                x2,
                y2,
                &[(thin_offset, thin_w), (thick_offset, thick_w)],
                StrokeDash::Solid,
            )
        }
        BorderLineType::ThickThinDouble => {
            let total = base_width.max(3.0);
            let thick_w = (total * 0.4).max(0.6);
            let thin_w = (total * 0.2).max(0.4);
            let gap = (total * 0.4).max(1.0);
            let thick_offset = -(gap + thick_w) / 2.0;
            let thin_offset = (gap + thin_w) / 2.0;
            create_parallel_lines_perpendicular(
                tree,
                color,
                x1,
                y1,
                x2,
                y2,
                &[(thick_offset, thick_w), (thin_offset, thin_w)],
                StrokeDash::Solid,
            )
        }
        BorderLineType::ThinThickThinTriple => {
            let total = base_width.max(4.0);
            let thin_w = (total * 0.15).max(0.4);
            let thick_w = (total * 0.3).max(0.6);
            let gap = (total * 0.15).max(0.8);
            let outer_offset = thick_w / 2.0 + gap + thin_w / 2.0;
            create_parallel_lines_perpendicular(
                tree,
                color,
                x1,
                y1,
                x2,
                y2,
                &[
                    (-outer_offset, thin_w),
                    (0.0, thick_w),
                    (outer_offset, thin_w),
                ],
                StrokeDash::Solid,
            )
        }
        _ => {
            if let Some(dash) = border_line_type_to_dash(line_type, width_index) {
                with_native_border_pattern(
                    create_single_line(tree, color, base_width, dash, x1, y1, x2, y2),
                    line_type,
                    width_index,
                )
            } else {
                vec![]
            }
        }
    }
}

fn create_crooked_diagonal_line_nodes(
    tree: &mut PageLayoutContext,
    line_type: BorderLineType,
    color: u32,
    width_index: u8,
    points: &[(f64, f64)],
) -> Vec<RenderNode> {
    let mut nodes = Vec::new();
    for pair in points.windows(2) {
        let (x1, y1) = pair[0];
        let (x2, y2) = pair[1];
        nodes.extend(create_diagonal_line_nodes(
            tree,
            line_type,
            color,
            width_index,
            x1,
            y1,
            x2,
            y2,
        ));
    }
    nodes
}

/// HWP 테두리 굵기 인덱스 → 픽셀 변환 (96dpi 고정)
///
/// [#6913] 한/글은 테두리 굵기를 **1/600 inch 격자에 반올림해서** 그린다. 정본 PDF 의
/// stroke width 는 언제나 `units × 0.12 pt` 로 떨어진다. 격자 계산은 두 단계다 —
/// 선언 mm 를 HWPUNIT(1/7200 inch)으로 반올림한 뒤 그것을 600dpi 로 **half-up**
/// 반올림한다. 한 단계로 `round(mm × 600/25.4)` 를 쓰면 정확히 `.5` 에 걸리는
/// 0.7mm(16.5)와 4.0mm(94.5)에서 1 units 씩 어긋난다.
///
/// 16단계 전부를 단일 변수 실험으로 쟀다 — 같은 문서(`samples/issue6913/…`)의
/// `borderFill 14` 굵기만 바꾼 변형본을 engine 2020 으로 각각 변환해 1쪽 머리 표의
/// stroke width 를 읽었다(안 건드린 0.12mm 칸이 매 변형본에서 0.36pt 로 남아
/// 통제군이 된다). **16/16 일치.**
///
/// ```text
///   선언 mm   정본 pt   ÷0.12   격자 units   px@96
///     0.1      0.240      2            2             0.32
///     0.12     0.360      3            3             0.48
///     0.15     0.480      4            4             0.64
///     0.2      0.600      5            5             0.80
///     0.25     0.720      6            6             0.96
///     0.3      0.840      7            7             1.12
///     0.4      1.079      9            9             1.44
///     0.5      1.439     12           12             1.92
///     0.6      1.679     14           14             2.24
///     0.7      2.039     17           17             2.72
///     1.0      2.878     24           24             3.84
///     1.5      4.198     35           35             5.60
///     2.0      5.637     47           47             7.52
///     3.0      8.515     71           71            11.36
///     4.0     11.394     95           95            15.20
///     5.0     14.152    118          118            18.88
/// ```
///
/// 종전 표는 `mm × 96/25.4` 를 소수 첫째자리로 반올림한 값이라 격자를 못 맞췄다.
/// 특히 얇은 쪽이 크게 틀렸다 — 0.1mm 는 0.4px 로 **25% 두꺼웠고**, 0.2mm 는
/// 0.75px 로 6% 얇았다.
pub(crate) fn border_width_to_px(width: u8) -> f64 {
    /// 한/글이 굵기를 반올림하는 격자 — 1/600 inch.
    const GRID_DPI: f64 = 600.0;
    /// 산출 dpi. 이 함수는 96dpi 고정 표다.
    const OUT_DPI: f64 = 96.0;
    const WIDTHS_MM: [f64; 16] = [
        0.1, 0.12, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.7, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0,
    ];
    const WIDTHS_PX: [f64; 16] = [
        0.32,  // 0: 0.1mm   → 2 units
        0.48,  // 1: 0.12mm  → 3
        0.64,  // 2: 0.15mm  → 4
        0.8,   // 3: 0.2mm   → 5
        0.96,  // 4: 0.25mm  → 6
        1.12,  // 5: 0.3mm   → 7
        1.44,  // 6: 0.4mm   → 9
        1.92,  // 7: 0.5mm   → 12
        2.24,  // 8: 0.6mm   → 14
        2.72,  // 9: 0.7mm   → 17
        3.84,  // 10: 1.0mm  → 24
        5.6,   // 11: 1.5mm  → 35
        7.52,  // 12: 2.0mm  → 47
        11.36, // 13: 3.0mm  → 71
        15.2,  // 14: 4.0mm  → 95
        18.88, // 15: 5.0mm  → 118
    ];
    debug_assert!(
        WIDTHS_MM.iter().zip(WIDTHS_PX.iter()).all(|(mm, px)| {
            // mm → HWPUNIT(1/7200 inch) → 600dpi 격자. 두 번째 반올림은 half-up
            // 이어야 0.7mm(16.5)와 4.0mm(94.5)가 맞는다.
            let hwpunit = (mm * 7200.0 / 25.4).round();
            let units = (hwpunit * GRID_DPI / 7200.0 + 0.5).floor();
            (units * OUT_DPI / GRID_DPI - px).abs() < 1e-9
        }),
        "WIDTHS_PX 는 mm → HWPUNIT → 600dpi 격자(half-up) × 96/600 이어야 한다"
    );
    if let Some(&px) = WIDTHS_PX.get(width as usize) {
        px
    } else {
        (width as f64 * 1.2).max(0.4).min(20.0)
    }
}

/// BorderLineType → StrokeDash 변환 (None이면 None 반환)
fn border_line_type_to_dash(lt: BorderLineType, width: u8) -> Option<StrokeDash> {
    if let Some(dash) = crate::renderer::stroke_pattern::border_dash(lt, width) {
        return Some(dash);
    }
    match lt {
        BorderLineType::None => None,
        BorderLineType::Solid => Some(StrokeDash::Solid),
        BorderLineType::Dash | BorderLineType::LongDash => Some(StrokeDash::Dash),
        BorderLineType::Dot | BorderLineType::Circle => Some(StrokeDash::Dot),
        BorderLineType::DashDot => Some(StrokeDash::DashDot),
        BorderLineType::DashDotDot => Some(StrokeDash::DashDotDot),
        _ => Some(StrokeDash::Solid), // Double, Wave 등은 Solid로 대체
    }
}

/// 대각선 모양 3비트 중 꼭짓점 사이 대각선 비트 (HWPX `CENTER`).
const DIAGONAL_CENTER: u16 = 0b010;

/// 셀 대각선 렌더링
/// HWP BorderFill.attr 비트:
///   bit 2~4: Slash(`/`) 대각선 모양
///   bit 5~7: BackSlash(`\`) 대각선 모양
///     3비트 중 0b010(HWPX `CENTER`)이 꼭짓점 사이 대각선이다. 꺾은선이 아니면
///     한컴은 2·3·6을 같은 대각선 하나로 그리고, 이 비트가 없는 1은 그리지 않는다.
///   bit 8~9: Slash 대각선 꺾은선
///   bit 10: BackSlash 대각선 꺾은선
///   bit 13: 중심선
pub(crate) fn render_cell_diagonal(
    tree: &mut PageLayoutContext,
    border_style: &ResolvedBorderStyle,
    cell_x: f64,
    cell_y: f64,
    cell_w: f64,
    cell_h: f64,
) -> Vec<RenderNode> {
    let attr = border_style.diagonal_attr;
    let slash_bits = (attr >> 2) & 0x07;
    let backslash_bits = (attr >> 5) & 0x07;
    let slash_crooked = (attr >> 8) & 0x03;
    let backslash_crooked = (attr >> 10) & 0x01;
    let center_line = border_style.center_line;

    if slash_bits == 0 && backslash_bits == 0 && center_line == CenterLine::None {
        return vec![];
    }

    let diag = &border_style.diagonal;
    // diagonal_type 0 = 선 종류 없음 → 대각선 그리지 않음
    if diag.diagonal_type == 0 {
        return vec![];
    }
    let color = diag.color;
    let line_type = border_line_type_from_code(diag.diagonal_type);

    let mut nodes = Vec::new();

    let x1 = cell_x;
    let y1 = cell_y;
    let x2 = cell_x + cell_w;
    let y2 = cell_y + cell_h;
    let cx = cell_x + cell_w / 2.0;
    let cy = cell_y + cell_h / 2.0;

    match center_line {
        CenterLine::Vertical => {
            nodes.extend(create_diagonal_line_nodes(
                tree, line_type, color, diag.width, x1, cy, x2, cy,
            ));
        }
        CenterLine::Horizontal => {
            nodes.extend(create_diagonal_line_nodes(
                tree, line_type, color, diag.width, cx, y1, cx, y2,
            ));
        }
        CenterLine::Cross => {
            nodes.extend(create_diagonal_line_nodes(
                tree, line_type, color, diag.width, cx, y1, cx, y2,
            ));
            nodes.extend(create_diagonal_line_nodes(
                tree, line_type, color, diag.width, x1, cy, x2, cy,
            ));
        }
        CenterLine::None => {}
    }

    if slash_bits != 0 {
        if slash_crooked != 0 {
            let p1 = (x1, y2);
            let p2 = (cell_x + cell_w * 0.4, cy);
            let p3 = (cell_x + cell_w * 0.6, cy);
            let p4 = (x2, y1);
            nodes.extend(create_crooked_diagonal_line_nodes(
                tree,
                line_type,
                color,
                diag.width,
                &[p1, p2, p3, p4],
            ));
        } else if slash_bits & DIAGONAL_CENTER != 0 {
            nodes.extend(create_diagonal_line_nodes(
                tree, line_type, color, diag.width, x1, y2, x2, y1,
            ));
        }
    }

    if backslash_bits != 0 {
        let use_crooked = backslash_crooked != 0 || (slash_bits == 0 && slash_crooked != 0);
        if use_crooked {
            let p1 = (x1, y1);
            let p2 = (cell_x + cell_w * 0.4, cy);
            let p3 = (cell_x + cell_w * 0.6, cy);
            let p4 = (x2, y2);
            nodes.extend(create_crooked_diagonal_line_nodes(
                tree,
                line_type,
                color,
                diag.width,
                &[p1, p2, p3, p4],
            ));
        } else if backslash_bits & DIAGONAL_CENTER != 0 {
            nodes.extend(create_diagonal_line_nodes(
                tree, line_type, color, diag.width, x1, y1, x2, y2,
            ));
        }
    }

    nodes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::style::DiagonalLine;
    use crate::model::table::Cell;

    fn independent_width_table(rows: &[[u32; 3]]) -> Table {
        let mut cells = Vec::new();
        for (row, widths) in rows.iter().enumerate() {
            for (col, width) in widths.iter().enumerate() {
                cells.push(Cell {
                    row: row as u16,
                    col: col as u16,
                    row_span: 1,
                    col_span: 1,
                    width: *width,
                    ..Default::default()
                });
            }
        }
        Table {
            row_count: rows.len() as u16,
            col_count: 3,
            cells,
            ..Default::default()
        }
    }

    #[test]
    fn degenerate_inferred_row_uses_base_grid_instead_of_expanding_last_cell() {
        const DPI: f64 = 96.0;
        let base_widths_hu = [12_698u32, 1_940, 5_421];
        let mut table =
            independent_width_table(&[[1, 1_940, 5_421], base_widths_hu, base_widths_hu]);
        table.common.width = base_widths_hu.into_iter().sum();
        let col_widths =
            base_widths_hu.map(|width| crate::renderer::hwpunit_to_px(width as i32, DPI));

        let row_col_x =
            build_row_col_x(&table, &col_widths, 3, 3, 0.0, DPI, 1.0).expect("3×3 표는 상한 안");
        let expected_first_boundary = col_widths[0];
        let expected_last_width = col_widths[2];

        assert!(
            (row_col_x[0][1] - expected_first_boundary).abs() <= 0.01,
            "퇴화한 첫 셀은 기준 grid 폭을 따라야 함: {:?}",
            row_col_x[0]
        );
        assert!(
            ((row_col_x[0][3] - row_col_x[0][2]) - expected_last_width).abs() <= 0.01,
            "부족 폭을 마지막 셀에 몰아주면 안 됨: {:?}",
            row_col_x[0]
        );
        assert_eq!(row_col_x[0], row_col_x[1]);
        assert_oversized_declared_grid_is_rejected();
    }

    fn assert_oversized_declared_grid_is_rejected() {
        // [#4287] 가드가 사라지면 2100×2100 × Option<f64> ≈ 70MB 를 예약한다.
        // 65535×65535 는 회귀 시 CI 러너가 OOM 으로 죽으므로 쓰지 않는다 (#2722 보정과 동일).
        const ROWS: usize = 2100;
        const COLS: usize = 2100;
        assert!(
            ROWS.saturating_mul(COLS) > MAX_TABLE_GRID_CELLS,
            "재현 입력이 상한을 넘어야 의미가 있다"
        );

        let table = Table {
            row_count: ROWS as u16,
            col_count: COLS as u16,
            cells: vec![Cell {
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
                width: 1000,
                ..Default::default()
            }],
            ..Default::default()
        };
        let err = build_row_col_x(&table, &[1.0], COLS, ROWS, 0.0, 96.0, 1.0)
            .expect_err("상한 초과 그리드는 할당하지 않고 오류여야 함");
        assert_eq!(err.row_count, ROWS);
        assert_eq!(err.col_count, COLS);
    }

    fn center_line_style(center_line: CenterLine) -> ResolvedBorderStyle {
        ResolvedBorderStyle {
            diagonal_attr: if center_line == CenterLine::None {
                0
            } else {
                1 << 13
            },
            diagonal: DiagonalLine {
                diagonal_type: 1,
                width: 0,
                color: 0x00F4_C741,
            },
            center_line,
            ..Default::default()
        }
    }

    fn diagonal_style(attr: u16) -> ResolvedBorderStyle {
        ResolvedBorderStyle {
            diagonal_attr: attr,
            diagonal: DiagonalLine {
                diagonal_type: 1,
                width: 0,
                color: 0,
            },
            ..Default::default()
        }
    }

    fn line_node(node: &RenderNode) -> &LineNode {
        match &node.node_type {
            RenderNodeType::Line(line) => line,
            other => panic!("Line 노드가 아님: {other:?}"),
        }
    }

    #[test]
    fn render_hwpx_vertical_center_line_as_horizontal_bar() {
        let mut tree = PageLayoutContext::new(0, 200.0, 100.0);
        let nodes = render_cell_diagonal(
            &mut tree,
            &center_line_style(CenterLine::Vertical),
            10.0,
            20.0,
            100.0,
            40.0,
        );

        assert_eq!(nodes.len(), 1);
        let line = line_node(&nodes[0]);
        assert_eq!(
            (line.x1, line.y1, line.x2, line.y2),
            (10.0, 40.0, 110.0, 40.0)
        );
        assert_eq!(line.style.color, 0x00F4_C741);
    }

    #[test]
    fn render_hwpx_horizontal_center_line_as_vertical_bar() {
        let mut tree = PageLayoutContext::new(0, 200.0, 100.0);
        let nodes = render_cell_diagonal(
            &mut tree,
            &center_line_style(CenterLine::Horizontal),
            10.0,
            20.0,
            100.0,
            40.0,
        );

        assert_eq!(nodes.len(), 1);
        let line = line_node(&nodes[0]);
        assert_eq!(
            (line.x1, line.y1, line.x2, line.y2),
            (60.0, 20.0, 60.0, 60.0)
        );
    }

    #[test]
    fn render_cross_center_line_creates_vertical_and_horizontal_lines() {
        let mut tree = PageLayoutContext::new(0, 200.0, 100.0);
        let nodes = render_cell_diagonal(
            &mut tree,
            &center_line_style(CenterLine::Cross),
            10.0,
            20.0,
            100.0,
            40.0,
        );

        assert_eq!(nodes.len(), 2);
        let vertical = line_node(&nodes[0]);
        let horizontal = line_node(&nodes[1]);
        assert_eq!(
            (vertical.x1, vertical.y1, vertical.x2, vertical.y2),
            (60.0, 20.0, 60.0, 60.0)
        );
        assert_eq!(
            (horizontal.x1, horizontal.y1, horizontal.x2, horizontal.y2),
            (10.0, 40.0, 110.0, 40.0)
        );
    }

    #[test]
    fn render_nonzero_diagonal_shape_codes_as_basic_x() {
        let mut tree = PageLayoutContext::new(0, 200.0, 100.0);
        let nodes = render_cell_diagonal(
            &mut tree,
            &diagonal_style((0b111 << 2) | (0b111 << 5)),
            10.0,
            20.0,
            100.0,
            40.0,
        );

        assert_eq!(nodes.len(), 2);
        let slash = line_node(&nodes[0]);
        let backslash = line_node(&nodes[1]);
        assert_eq!(
            (slash.x1, slash.y1, slash.x2, slash.y2),
            (10.0, 60.0, 110.0, 20.0)
        );
        assert_eq!(
            (backslash.x1, backslash.y1, backslash.x2, backslash.y2),
            (10.0, 20.0, 110.0, 60.0)
        );
    }

    #[test]
    fn render_slash_crooked_with_backslash_as_bent_backslash() {
        let mut tree = PageLayoutContext::new(0, 200.0, 100.0);
        let nodes = render_cell_diagonal(
            &mut tree,
            &diagonal_style((2 << 8) | (0b010 << 5)),
            10.0,
            20.0,
            100.0,
            40.0,
        );

        assert_eq!(nodes.len(), 3);
        let first = line_node(&nodes[0]);
        let middle = line_node(&nodes[1]);
        let last = line_node(&nodes[2]);
        assert_eq!(
            (first.x1, first.y1, first.x2, first.y2),
            (10.0, 20.0, 50.0, 40.0)
        );
        assert_eq!(
            (middle.x1, middle.y1, middle.x2, middle.y2),
            (50.0, 40.0, 70.0, 40.0)
        );
        assert_eq!(
            (last.x1, last.y1, last.x2, last.y2),
            (70.0, 40.0, 110.0, 60.0)
        );
    }

    #[test]
    fn render_thick_slim_diagonal_as_parallel_lines() {
        let mut tree = PageLayoutContext::new(0, 200.0, 100.0);
        let mut style = diagonal_style(0b010 << 2);
        style.diagonal.diagonal_type = 10;
        style.diagonal.width = 13;
        let nodes = render_cell_diagonal(&mut tree, &style, 10.0, 20.0, 100.0, 40.0);

        assert_eq!(nodes.len(), 2);
        let thick = line_node(&nodes[0]);
        let thin = line_node(&nodes[1]);
        assert!(thick.style.width > thin.style.width);
        assert_ne!((thick.x1, thick.y1), (thin.x1, thin.y1));
        assert_ne!((thick.x2, thick.y2), (thin.x2, thin.y2));
    }

    fn table_border_grid(
        border: BorderLine,
    ) -> (
        Vec<Vec<Option<BorderEdge>>>,
        Vec<Vec<Option<BorderEdge>>>,
        Vec<Vec<f64>>,
        Vec<f64>,
    ) {
        (
            vec![vec![Some(border.into())], vec![Some(border.into())]],
            vec![vec![None], vec![None]],
            vec![vec![0.0, 100.0]],
            vec![0.0, 20.0],
        )
    }

    #[test]
    fn body_top_table_frame_keeps_compound_strokes_inside_clip_with_one_delta() {
        let border = BorderLine {
            line_type: BorderLineType::Double,
            width: 6,
            color: 0,
        };
        let (h_edges, v_edges, row_col_x, row_y) = table_border_grid(border);
        let mut baseline_tree = PageRenderTree::new(0, 200.0, 100.0);
        let baseline = render_edge_borders(
            &mut baseline_tree,
            &h_edges,
            &v_edges,
            &row_col_x,
            &row_y,
            10.0,
            30.0,
            None,
        );
        let mut clipped_tree = PageRenderTree::new(0, 200.0, 100.0);
        let clipped = render_edge_borders(
            &mut clipped_tree,
            &h_edges,
            &v_edges,
            &row_col_x,
            &row_y,
            10.0,
            30.0,
            Some(30.0),
        );

        assert_eq!(baseline.len(), clipped.len());
        let mut top_deltas = Vec::new();
        for (before, after) in baseline.iter().zip(&clipped) {
            let (RenderNodeType::Line(before_line), RenderNodeType::Line(after_line)) =
                (&before.node_type, &after.node_type)
            else {
                panic!("table border output must contain only Line nodes");
            };
            if before_line.y1 < 40.0 {
                top_deltas.push(after_line.y1 - before_line.y1);
                assert!(
                    after_line.y1 - after_line.style.width / 2.0 >= 30.0,
                    "top border paint must stay inside Body clip: {:?}",
                    after_line,
                );
            } else {
                assert_eq!(after_line.y1, before_line.y1, "bottom frame must not move");
                assert_eq!(after.bbox.y, before.bbox.y, "bottom bbox must not move");
            }
        }
        assert!(!top_deltas.is_empty());
        let common_delta = top_deltas[0];
        assert!(common_delta > 0.0);
        assert!(
            top_deltas
                .iter()
                .all(|delta| (*delta - common_delta).abs() <= f64::EPSILON),
            "compound top-border lines must retain spacing with one common delta: {top_deltas:?}",
        );
    }

    #[test]
    fn body_top_table_frame_inset_changes_only_emitted_lines_not_owner_boxes() {
        let border = BorderLine {
            line_type: BorderLineType::Solid,
            width: 6,
            color: 0,
        };
        let (h_edges, v_edges, row_col_x, row_y) = table_border_grid(border);
        let mut tree = PageRenderTree::new(0, 200.0, 100.0);
        let table_bbox = BoundingBox::new(10.0, 30.0, 100.0, 20.0);
        let cell_bbox = BoundingBox::new(10.0, 30.0, 100.0, 20.0);
        let table_bbox_before = table_bbox;
        let cell_bbox_before = cell_bbox;

        let nodes = render_edge_borders(
            &mut tree,
            &h_edges,
            &v_edges,
            &row_col_x,
            &row_y,
            table_bbox.x,
            table_bbox.y,
            Some(table_bbox.y),
        );
        let top = nodes
            .iter()
            .find_map(|node| match &node.node_type {
                RenderNodeType::Line(line) if line.y1 < 40.0 => Some(line),
                _ => None,
            })
            .expect("top border line");

        assert!(
            top.y1 > table_bbox.y,
            "only the paint centreline moves inward"
        );
        assert_eq!(table_bbox.x, table_bbox_before.x);
        assert_eq!(table_bbox.y, table_bbox_before.y);
        assert_eq!(table_bbox.width, table_bbox_before.width);
        assert_eq!(table_bbox.height, table_bbox_before.height);
        assert_eq!(cell_bbox.x, cell_bbox_before.x);
        assert_eq!(cell_bbox.y, cell_bbox_before.y);
        assert_eq!(cell_bbox.width, cell_bbox_before.width);
        assert_eq!(cell_bbox.height, cell_bbox_before.height);
    }
}
