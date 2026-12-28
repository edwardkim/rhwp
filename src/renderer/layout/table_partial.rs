//! 페이지 분할 표 레이아웃 (layout_partial_table)

mod nested_row_trims;
mod row_band;
mod tail_alignment;

use super::super::composer::{compose_paragraph, ComposedParagraph};
use super::super::float_placement::{
    is_para_topbottom_float, native_hwp5_stored_reset_fragment_paint_geometry,
    topbottom_flow_vertical_offset_hu,
};
use super::super::height_measurer::{
    stored_nested_table_empty_wrap_spacer, stored_nested_table_wrap_successor,
    stored_square_picture_empty_anchor_advance, stored_square_picture_has_adjacent_text,
    stored_square_picture_wrap_anchor_for_para, MeasuredTable,
};
use super::super::page_layout::LayoutRect;
use super::super::render_tree::*;
use super::super::style_resolver::ResolvedStyleSet;
use super::super::{hwpunit_to_px, px_to_hwpunit};
use super::border_rendering::{
    apply_table_border_overrides, build_row_col_x, collect_cell_borders,
    mark_cell_span_interior_covered, render_cell_diagonal, render_edge_borders,
    render_spaced_cell_borders, render_transparent_borders,
};
use super::nested_table_origin::NestedTableOrigin;
use super::table_layout::{
    border_style_has_diagonal, calc_nested_split_rows, effective_margin_left_line,
    expand_page_fragment_clip_to_own_text_lines, extend_completed_nested_table_border_clips,
    native_terminal_child_host_line_spacing, translate_render_subtree_y, unwrapped_table_cell_ctx,
    NestedTableSplit, StoredNestedHostFlow, INLINE_WRAP_WIDTH_EPSILON_PX,
};
use super::text_measurement::{estimate_text_width, resolved_to_text_style};
use super::{
    repeats_native_empty_host_rowbreak_fragment_margin, CellContext, CellPathEntry, LayoutEngine,
};
use crate::model::bin_data::BinDataContent;
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{CaptionDirection, CommonObjAttr, HorzRelTo};
use crate::model::style::{Alignment, BorderLine, BorderLineType};
use crate::model::table::{Cell, Table};
use crate::renderer::float_placement::native_multirow_internal_reset_rowbreak_anchor_advance_hu;

/// 반복 머리행은 잘린 이어받기 조각이 아니라 온전한 셀 인스턴스다.
/// 표의 이어받기 플래그나 내용 클립 대신 원본 행을 얼마나 포함하는지 확인한다.
fn partial_cell_has_complete_rows(cell: &Cell, render_rows: &[usize]) -> bool {
    let row = cell.row as usize;
    let span = cell.row_span as usize;
    span > 0
        && render_rows
            .iter()
            .position(|&r| r == row)
            .is_some_and(|start| {
                render_rows.get(start..start + span).is_some_and(|rows| {
                    rows.iter()
                        .enumerate()
                        .all(|(offset, &r)| r == row + offset)
                })
            })
}

/// #7028에서는 조각 단위의 셀 구역 지오메트리를 추가하지 않는다.
/// 활성 셀 구역이 걸친 셀만 기존 출력을 유지하고, 관련 없는 셀은 계속 처리 대상으로 둔다.
fn partial_cell_intersects_diagonal_zone(
    cell: &Cell,
    table: &Table,
    styles: &ResolvedStyleSet,
) -> bool {
    table.zones.iter().any(|zone| {
        let sr = zone.start_row as usize;
        let er = (zone.end_row as usize + 1).min(table.row_count as usize);
        let sc = zone.start_col as usize;
        let ec = (zone.end_col as usize + 1).min(table.col_count as usize);
        sr < er
            && sc < ec
            && (cell.row as usize) < er
            && sr < cell.row as usize + cell.row_span as usize
            && (cell.col as usize) < ec
            && sc < cell.col as usize + cell.col_span as usize
            && zone.border_fill_id.checked_sub(1).is_some_and(|idx| {
                styles
                    .border_styles
                    .get(idx as usize)
                    .is_some_and(border_style_has_diagonal)
            })
    })
}

/// 인라인으로 재분류된 부동 그림이 유지해야 할 문단 기준 가로 오프셋(px).
///
/// `[#2004]` 정규화(`reclassify_cell_floating_stacks`)는 같은 자리에 겹친 전면급
/// 부동 그림 더미를 **그림 1장짜리 인라인 문단 N개**로 쪼갠다. 한글이 이런 더미를
/// 쪽당 1장씩 놓는 것을 재현하려면 필요한 변환이다(끄면 그림이 아예 안 그려진다).
/// 다만 그 변환은 `treat_as_char` 만 바꾸고 개체의 `horzOffset` 은 그대로 두는데,
/// 인라인 배치는 그 값을 보지 않아 쪼갠 그림이 전부 셀 왼끝에 겹친다
/// (issue2004 5~8쪽: 한글 대비 −19~−28px).
///
/// 원래 글자처럼 취급한 그림의 `horzOffset` 은 한/글이 쓰지 않는다. 문단 기준 offset 은
/// 그 정규화가 쪼개 만든 문단(`Paragraph::layout_object_projection`)에서만 복원한다.
/// 합성 줄 표지(`TAG_IMPLEMENTATION_PROPERTY`)는 저장 줄 없는 문단을 다시 조판한 줄에도
/// 붙고, 어울림 속성은 원래 글자처럼 취급한 그림에도 남으므로 쪼갠 더미의 근거가 아니다.
pub(super) fn inline_para_horizontal_offset_px(
    common: &CommonObjAttr,
    para: &Paragraph,
    dpi: f64,
) -> f64 {
    if !para.layout_object_projection || !matches!(common.horz_rel_to, HorzRelTo::Para) {
        return 0.0;
    }
    hwpunit_to_px(common.horizontal_offset as i32, dpi)
}

/// `layout_partial_table_resolved`가 표 자체와 분리해 사용하는 host 문맥.
///
/// 일반 페이지 item은 원본 문단/control에서 이 값을 만들고, 재귀 child cursor는
/// 임시 `Table::clone()` 없이 원본 중첩 표와 synthetic-equivalent 기본값을 넘긴다.
#[derive(Clone, Copy)]
struct PartialTableHostContext<'a> {
    paragraphs: &'a [Paragraph],
    para_index: usize,
    control_index: usize,
    repeat_fragment_outer_margin: bool,
    pre_emitted_host_height: f64,
    /// [#7418] 같은 host 글의 내용 높이(마지막 줄간격 제외). 없으면 `pre_emitted_host_height`.
    pre_emitted_host_content_height: f64,
    host_line_spacing: f64,
    resolved_table_top: Option<f64>,
    resolved_table_left: Option<f64>,
    predecessor_flow_bottom: Option<f64>,
    end_row_owns_stored_frame: bool,
    /// 현재 호스트의 확정된 줄·표 계획에서 온 물리 조각 상자다.
    computed_fragment_frame: bool,
    remaining_child_row: Option<(usize, f64)>,
}

/// 투명하고 비어 있는 1×1 감싸기 표 안의 내용 표를 반환한다.
///
/// HWPX는 중첩 표를 담기 위한 바깥 표만 남길 수 있다. 이 표의 빈 문단 하나에는
/// 독립적으로 보이는 내용이 없으므로 행 지오메트리는 중첩 표의 지오메트리와 같다.
/// 이 해제 조건은 좁게 유지한다. 텍스트, 추가 문단 또는 1×1이 아닌 격자가 있으면
/// 바깥 표 자체의 의미가 있으므로 감싸기 해제를 중단한다.
fn transparent_nested_table<'a>(
    table: &'a crate::model::table::Table,
    styles: &ResolvedStyleSet,
) -> &'a crate::model::table::Table {
    crate::renderer::height_measurer::transparent_table_wrapper_child(table, styles)
        .map(|child| transparent_nested_table(child, styles))
        .unwrap_or(table)
}

/// 분할 셀 조각에서 실제로 보이는 첫 줄의 저장 vpos를 찾는다.
///
/// `cell_line_ranges_from_cut`은 문단 중간 줄에서 시작할 수 있다. 문단 첫 줄을
/// 쓰면 이미 앞 조각에서 소비한 줄 높이를 다시 더해 다음 문단 스냅이 밀린다.
fn fragment_vpos_origin(
    cell: &crate::model::table::Cell,
    line_ranges: Option<&[(usize, usize)]>,
) -> i32 {
    line_ranges
        .and_then(|ranges| {
            ranges
                .iter()
                .position(|&(start, end)| start < end)
                .and_then(|para_idx| {
                    let (start_line, _) = ranges[para_idx];
                    cell.paragraphs.get(para_idx).and_then(|para| {
                        para.line_segs
                            .get(start_line)
                            // recompose된 문단처럼 저장 LINE_SEG가 줄 수보다 적으면
                            // 기존의 보수적 첫 세그먼트 폴백을 유지한다.
                            .or_else(|| para.line_segs.first())
                            .map(|seg| seg.vertical_pos)
                    })
                })
        })
        .unwrap_or(0)
        .max(0)
}

/// 셀의 실제 텍스트 하단 경계.
///
/// `text_y_start`에는 세로 정렬 offset이 포함되므로 여기에 전체 `cell_h`를 더하면
/// Center/Bottom 셀에서 물리 셀 하단을 넘는다.
fn cell_content_bottom(cell_y: f64, cell_h: f64, pad_bottom: f64) -> f64 {
    cell_y + cell_h - pad_bottom
}

/// [#4159] 종료 분할 셀의 clip이 재귀 중첩 표 전체 stroke를 포섭하도록 확장한다.
///
/// 재귀 표는 셀의 `inner_y`(top padding 뒤)에서 시작하지만 바깥 셀과 같은 fragment
/// 높이를 사용할 수 있다. 이때 중첩 표의 마지막 border만 padding만큼 셀 bbox 밖으로
/// 내려간다. 이어질 유닛이 없는 terminal 조각에서는 그 stroke도 현재 쪽 소속이므로
/// clip에 포함한다. 비종료 조각은 다음 쪽 콘텐츠 노출을 막기 위해 절대 확장하지 않는다.
fn expand_terminal_cell_clip_to_nested_table_descendants(
    cell_node: &mut RenderNode,
    terminal: bool,
) {
    if !terminal || !matches!(&cell_node.node_type, RenderNodeType::TableCell(cell) if cell.clip) {
        return;
    }

    fn subtree_bottom(node: &RenderNode) -> f64 {
        node.children
            .iter()
            .fold(node.bbox.y + node.bbox.height, |bottom, child| {
                bottom.max(subtree_bottom(child))
            })
    }

    fn nested_table_bottom(node: &RenderNode) -> Option<f64> {
        node.children.iter().fold(None, |bottom, child| {
            let candidate = if matches!(child.node_type, RenderNodeType::Table(_)) {
                Some(subtree_bottom(child))
            } else {
                nested_table_bottom(child)
            };
            match (bottom, candidate) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            }
        })
    }

    let Some(content_bottom) = nested_table_bottom(cell_node) else {
        return;
    };
    let grown_height = content_bottom - cell_node.bbox.y;
    if grown_height > cell_node.bbox.height {
        cell_node.bbox.height = grown_height;
    }
}

/// 명시적 recursive RowCut으로 source-bounded 렌더를 끝낸 직계 child만 현재
/// clipped cell viewport에 포섭한다.
///
/// 일반 nonterminal cell을 확장하면 다음 쪽 scalar tail이 노출된다. 반면
/// `recursive_cut` 경로는 현재 쪽의 source start/end를 이미 제한하므로, 해당 호출이
/// 새로 추가한 table root bbox는 안전하게 현재 조각 소유로 볼 수 있다. child 내부를
/// 다시 순회하지 않는 이유는 그 안의 별도 clipped scalar tail을 섞지 않기 위해서다.
fn expand_cell_clip_to_new_source_bounded_children(
    cell_node: &mut RenderNode,
    first_new_child: usize,
) {
    if !matches!(&cell_node.node_type, RenderNodeType::TableCell(cell) if cell.clip) {
        return;
    }

    let current_bottom = cell_node.bbox.y + cell_node.bbox.height;
    let content_bottom = cell_node.children[first_new_child.min(cell_node.children.len())..]
        .iter()
        .filter(|child| child.visible)
        .map(|child| child.bbox.y + child.bbox.height)
        .fold(current_bottom, f64::max);
    let grown_height = content_bottom - cell_node.bbox.y;
    if grown_height > cell_node.bbox.height {
        cell_node.bbox.height = grown_height;
    }
}

// 표 수평 정렬 보조 타입은 table_layout.rs에 통합됨

/// [#4149] 셀 커서 fast path 프로브 — 부분 표 조각 레이아웃을 대상 셀 하나로 제한한다.
///
/// 계약: 방출되는 노드의 좌표는 전량 레이아웃과 완전 동일해야 한다 — 프로브는
/// "생략"만 하고 "변형"은 하지 않는다 (셀 방출 루프는 셀-간 캐리가 없음이 근거).
pub(crate) struct PartialTableCellProbe {
    /// 대상 셀 인덱스 — 이 셀만 방출한다.
    pub(crate) cell_idx: usize,
    /// 이 문단까지 방출 후 중단한다 (캐럿 문단 — 이후 문단은 캐럿 탐색에 불필요하고
    /// 앞 문단의 y 에도 영향이 없다).
    pub(crate) stop_after_para: usize,
    /// true 면 컷 창 문단(`window_paras`)만 순회·compose 한다. 사전 게이트가
    /// (a) 컷 존재, (b) shrink 조기탈출(다중줄 문단 존재), (c) effective Top 정렬을
    /// 증명한 경우에만 true 가 된다.
    pub(crate) windowed: bool,
    /// `windowed` 일 때 컷 창에 유닛이 있는 문단 범위 [lo, hi] (inclusive).
    /// 범위 밖 문단은 컷 창에 유닛이 없어 전량 레이아웃에서도 skip 됨이 증명된다.
    pub(crate) window_paras: (usize, usize),
}

/// 셀 문단 compose 저장소 — 실제로 잘리는 가로쓰기 셀은 가시 창만 lazy 구성한다.
///
/// Lazy 슬롯의 compose 결과는 Eager 경로와 동일한 변환 순서
/// (compose → recompose_cell_lines_in_frame → recompose_stored_single_line_if_overflowing)를
/// 문단 단위로 적용한다. windowed 프로브 게이트가 shrink 를 조기탈출로 증명하므로
/// Lazy 에서 inner_width 는 Eager 와 동일하다.
enum CellComposedStore {
    Eager(Vec<ComposedParagraph>),
    Lazy(Vec<Option<ComposedParagraph>>),
}

/// [#6923] 저장 줄이 여러 개인 문단의 TAC 중첩 표가 **자기 줄**에 앉도록 하는 세로 델타.
///
/// 한/글이 저장한 사다리는 표를 소유한 줄을 따로 적는다(`148738070` p69:
/// ls[0] 49113HU 글줄 · ls[1] 51229HU 표 밴드). 종전 렌더는 문단 첫 줄 좌표에 표를 앉혀
/// 앞 글줄 위로 28.2px 올라왔다 — 정본은 그 둘을 34.8px 띄운다.
///
/// 조각/프레임 원점을 모르는 자리이므로 **이 조각의 첫 렌더 줄 기준 델타**만 돌려준다.
/// 합성 lineseg(재조판 산출)나 단일 줄 문단, 소유 줄이 기준 줄보다 앞서는 경우는 `None`.
fn stored_nested_table_line_offset_px(
    para: &crate::model::paragraph::Paragraph,
    control_index: usize,
    start_line: usize,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::LineSeg;
    if para.line_segs.len() < 2 {
        return None;
    }
    if para
        .line_segs
        .iter()
        .any(|seg| seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let owner = crate::renderer::layout::control_line_seg_index(para, control_index)?;
    let base = start_line.min(para.line_segs.len() - 1);
    if owner <= base {
        return None;
    }
    let delta = i64::from(para.line_segs.get(owner)?.vertical_pos)
        - i64::from(para.line_segs.get(base)?.vertical_pos);
    (delta > 0).then(|| crate::renderer::hwpunit_to_px(delta as i32, dpi))
}

/// 변경되지 않은 원본 줄에서 컨트롤을 현재 글줄 창이 소유하는지 판정한다.
/// 배치와 정렬 경계가 같은 원본 소유 관계를 사용한다.
pub(super) fn stored_control_owned_by_line_window(
    para: &crate::model::paragraph::Paragraph,
    control_index: usize,
    start_line: usize,
    end_line: usize,
) -> Option<bool> {
    if para.line_segs.len() < 2
        || para.stored_text_partition_is_dirty()
        || para.line_segs.iter().any(|line| {
            line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        })
    {
        return None;
    }
    crate::renderer::layout::control_line_seg_index(para, control_index)
        .map(|owner| start_line <= owner && owner < end_line)
}

pub(super) fn inline_picture_owned_by_line_window(
    para: &crate::model::paragraph::Paragraph,
    control_index: usize,
    lines: std::ops::Range<usize>,
    cut_composed: Option<&ComposedParagraph>,
) -> Option<bool> {
    if let Some(composed) = cut_composed
        .filter(|composed| !composed.lines.is_empty() && composed.uses_reflowed_control_lines(para))
    {
        return composed
            .reflowed_inline_control_line(para, control_index)
            .map(|owner| lines.contains(&owner));
    }
    stored_control_owned_by_line_window(para, control_index, lines.start, lines.end)
}

impl CellComposedStore {
    fn get(
        &mut self,
        cpi: usize,
        cell: &Cell,
        inner_width: f64,
        styles: &ResolvedStyleSet,
        engine: &LayoutEngine,
    ) -> &ComposedParagraph {
        match self {
            CellComposedStore::Eager(v) => &v[cpi],
            CellComposedStore::Lazy(slots) => slots[cpi].get_or_insert_with(|| {
                engine.compose_cell_unit_paragraph(
                    &cell.paragraphs[cpi],
                    cell.text_direction,
                    cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                    inner_width,
                    styles,
                )
            }),
        }
    }

    /// 전량 슬라이스가 필요한 경로도 셀 컷·지연 배치와 같은 조판기를 사용한다.
    fn materialize(
        &mut self,
        cell: &Cell,
        inner_width: f64,
        styles: &ResolvedStyleSet,
        engine: &LayoutEngine,
    ) {
        if matches!(self, CellComposedStore::Lazy(_)) {
            let v = (0..cell.paragraphs.len())
                .map(|cpi| self.get(cpi, cell, inner_width, styles, engine).clone())
                .collect();
            *self = CellComposedStore::Eager(v);
        }
    }

    /// Eager 전제 슬라이스 접근 — windowed 프로브 게이트 밖에서만 호출된다.
    fn eager_slice(&self) -> &[ComposedParagraph] {
        match self {
            CellComposedStore::Eager(v) => v,
            CellComposedStore::Lazy(_) => {
                unreachable!("windowed 프로브에서 전량 compose 접근 금지")
            }
        }
    }
}

/// [#4149] 프로브 사전 계획 결과.
pub(crate) enum ProbeCutPlan {
    /// 프로브로 다룰 수 없는 조합 (rowspan 셀, 빈 창 등) — legacy 폴백.
    Unsupported,
    /// 이 조각에서 셀이 컷되지 않음 (전체 가시). 소형 셀 한정 전량 프로브 가능.
    Uncut,
    /// 컷 존재. `window_paras` = 창에 유닛이 있는 문단 범위 [lo, hi] (inclusive).
    Cut {
        window_paras: (usize, usize),
        /// 전량 레이아웃의 `cell_was_split` 이 true 임이 증명됨 (s>0 문단 존재
        /// 또는 창 밖 미가시 문단의 compose 줄 수 ≥ 1).
        split_proven: bool,
        /// 대상 문단이 창 안에 있는가 — 밖이면 이 페이지에 대상 문단 run 이 없다.
        target_in_window: bool,
    },
}

/// [Task #1025] `row` 를 포함하는 rowspan 블록 범위 `[b_start, b_end)`.
/// rs>1 셀이 겹치는 행을 전이적으로 확장한다(겹침 없으면 `[row, row+1)`).
/// 페이지네이터 `mt.row_block_for` / `advance_row_block_cut` 와 동일한 블록 정의.
pub(super) fn rowspan_block_range(
    table: &crate::model::table::Table,
    row: usize,
) -> (usize, usize) {
    let mut b_start = row;
    let mut b_end = row + 1;
    loop {
        let mut changed = false;
        for c in &table.cells {
            if c.row_span <= 1 {
                continue;
            }
            let cs = c.row as usize;
            let ce = cs + c.row_span as usize;
            if cs < b_end && ce > b_start {
                if cs < b_start {
                    b_start = cs;
                    changed = true;
                }
                if ce > b_end {
                    b_end = ce;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    (b_start, b_end)
}

/// [Task #1025] 블록 `[b_start, b_end)` 컷 벡터에서 `cell` 의 인덱스.
/// `advance_row_block_cut` 과 동일한 `(row, col)` 안정 순서. 없으면 None.
fn block_cut_index(
    table: &crate::model::table::Table,
    b_start: usize,
    b_end: usize,
    cell: &crate::model::table::Cell,
) -> Option<usize> {
    let mut cells: Vec<&crate::model::table::Cell> = table
        .cells
        .iter()
        .filter(|c| {
            let cr = c.row as usize;
            let ce = cr + (c.row_span as usize).max(1);
            cr < b_end && ce > b_start
        })
        .collect();
    cells.sort_by_key(|c| (c.row, c.col));
    cells
        .iter()
        .position(|c| c.row == cell.row && c.col == cell.col)
}

/// [#7226] 이어받는 조각이 **같은 행 안에서** 재개하는 걸침 칸인가.
///
/// `RowCut`(= `start_cut`/`end_cut`)은 그 행의 `row_span == 1` 칸을 col 순서로만
/// 색인한다(`single_row_cut_index`). 그래서 칸이 전부 걸침 칸인 행은 앞 조각이
/// 그 행의 물리 밴드를 얼마나 소비했든 컷에 적을 자리가 없어 `start_cut` 이 빈
/// 채로 다음 조각에 온다. 그 조각은 같은 칸을 **첫 유닛부터 다시 칠해** 두 조각이
/// 같은 행을 소유하고 글자가 포개진다(1342000 edu 33쪽, `#6981` 잔여 축).
///
/// 앞 조각이 남긴 정확한 잔여 밴드(`start_row_height_override`)는 그 행에서
/// 시작하는 걸침 칸에도 같은 뜻이다 — 소비 높이 = 선언 행 높이 − 잔여 밴드.
/// 일반 행 컷의 슬롯은 단일행 칸만 소유한다. 같은 시작행의 병합 칸도 잔여
/// 물리 밴드와 실제 소비된 행 컷의 점유를 공통 높이 계산으로 이어받는다.
/// 블록 컷은 병합 칸의 명시적인 슬롯을 계속 소유한다.
pub(crate) fn resumes_inside_own_start_row(
    table: &crate::model::table::Table,
    cell: &crate::model::table::Cell,
    start_row: usize,
    start_cut: &[usize],
    start_cut_is_block: bool,
    start_row_height_override: Option<f64>,
    straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
) -> bool {
    let accepted_source_start = table
        .cells
        .iter()
        .position(|owner| std::ptr::eq(owner, cell))
        .and_then(|index| {
            straddle_page_bands
                .iter()
                .find(|carry| carry.cell_index == index)
        })
        .and_then(|carry| carry.next_unit)
        .is_some_and(|unit| unit > 0);
    cell.row_span > 1
        && cell.row as usize == start_row
        && (accepted_source_start
            || (!start_cut_is_block && !start_cut.is_empty())
            || (start_row_height_override.is_some()
                && start_cut.is_empty()
                && !table
                    .cells
                    .iter()
                    .any(|c| c.row as usize == start_row && c.row_span == 1)))
}

/// [#6935] 이 조각의 **시작 컷**이 `cell` 을 실제로 가리키는가.
///
/// 시작 컷의 인덱스 공간에 따라 판정이 다르다.
///
/// - 블록 공간(`start_cut_is_block`): 컷이 블록-셀 `(row,col)` 서수라 블록에 걸친 칸도
///   자기 자리를 갖는다 — 블록 범위와 겹치면 컷이 소관한다.
/// - 행 공간: 컷이 시작 행의 `row_span == 1` 칸만 담는다. 그 행에서 시작하지 않는 걸친
///   칸이나 같은 행에서 시작한 병합 칸은 **적을 자리가 없으므로** 컷이 소관하지 않는다. 그런 칸은 `#1748` 의 높이 기반
///   구제(`rowbreak_straddle_cut_units`)가 앞 조각 소비분을 이어 준다.
///
/// 종전에는 `is_block_split` 하나가 시작·끝 두 공간을 OR 로 합쳐, 시작이 행 공간인데 끝이
/// 블록 공간인 조각에서 이 판정이 **참**이 됐다. 그러면 걸친 칸이 컷 소관으로 잡혀 높이
/// 기반 구제가 막히고, 정작 컷에는 자리가 없어 `su = 0` 으로 떨어져 앞 조각이 그린 내용을
/// 처음부터 다시 그렸다 (18179365 2쪽: 글자 +434, 글자 겹침 47건).
fn start_cut_covers_cell(
    cell_row: usize,
    cell_end_row: usize,
    start_row: usize,
    start_cut: &[usize],
    start_cut_is_block: bool,
    split_start_block: Option<(usize, usize)>,
) -> bool {
    if start_cut_is_block {
        split_start_block.is_some_and(|(s, e)| cell_row < e && cell_end_row > s)
    } else {
        !start_cut.is_empty() && cell_row == start_row && cell_end_row == cell_row + 1
    }
}

/// 끝 행을 내용 컷으로 나누면 그 행에서 끝나는 셀도 조각 경계를 지난다.
/// 내용 선택과 실제 행 상자 수용이 동일한 끝 경계를 사용한다.
pub(crate) fn cell_crosses_fragment_end(cell: &Cell, end_row: usize, end_cut: &[usize]) -> bool {
    let first = usize::from(cell.row);
    let end = first + usize::from(cell.row_span);
    first < end_row && (end > end_row || (end == end_row && !end_cut.is_empty()))
}

/// [#4128 추출] 행내 `row_span==1` 셀의 col 오름차순 컷 벡터 서수.
/// `advance_row_cut` 부기와 동일한 순서 (기존 인라인 식의 명명).
fn single_row_cut_index(
    table: &crate::model::table::Table,
    cell: &crate::model::table::Cell,
) -> usize {
    table
        .cells
        .iter()
        .filter(|c| c.row_span == 1 && c.row == cell.row && c.col < cell.col)
        .count()
}

/// [#4128 추출] 이 페이지 조각에서 `cell` 의 가시 유닛 창 `[su, eu)`.
/// `apply_start`/`apply_end` 는 셀이 분할 시작/끝 행(블록)에 걸렸는지 여부
/// (`is_split_start_row`/`is_split_end_row` 판정 결과). `units_len` 이 있으면
/// 그 범위로 클램프하고, 없으면 `usize::MAX` 센티널을 유지한다.
#[allow(clippy::too_many_arguments)]
fn cell_cut_window(
    table: &crate::model::table::Table,
    cell: &crate::model::table::Cell,
    // [#6935] 시작 컷과 끝 컷은 서로 다른 인덱스 공간에서 올 수 있다.
    start_cut_is_block: bool,
    end_cut_is_block: bool,
    apply_start: bool,
    start_block: Option<(usize, usize)>,
    apply_end: bool,
    end_block: Option<(usize, usize)>,
    start_cut: &[usize],
    end_cut: &[usize],
    units_len: Option<usize>,
    // [#6756] 컷 부기가 담긴 행(시작/끝) — 행-지역 서수 판정용.
    start_row_for_cut: usize,
    end_row_for_cut: usize,
) -> (usize, usize) {
    // [#6756] 블록 서수가 **컷 벡터 범위를 벗어나면** 행-지역 서수로 되찾는다. `start_cut`/`end_cut` 부기는 `advance_row_cut` 이 **컷 행의 `row_span==1`
    // 셀만** 담기 때문이다(`single_row_cut_index` 와 같은 순서). 그런데 종전에는
    // 블록 분할이면 무조건 `block_cut_index` 로 찾아, 컷 행이 **큰 rowspan 블록 안에**
    // 있으면 두 서수 공간이 어긋난다.
    //
    // 17253153: 셀 (11,0) 이 `row_span=17` 이라 블록이 `(11, 28)` 로 잡히고, 컷 행 14
    // 의 셀 (14,1) 은 블록 서수 **7** 이 된다. `end_cut` 은 항목이 **2개**뿐이라
    // `get(7) == None` → `eu = usize::MAX` → **컷이 사라져 그 행 전체가 그려진다.**
    // 그 행은 다음 조각이 `start_cut` 대로 다시 그려 **중복**이 된다(2쪽 끝 두 줄이
    // 3쪽 머리에 다시 나오고, 본문 하한을 48.2px·용지를 10.6px 넘는다).
    //
    // `#1748` 이 남긴 "컷 부기는 컷 행의 row_span==1 셀만 담는다"는 관찰 그대로다 —
    // 거기서는 **걸친 rowspan 셀**만 높이 기반 경로로 구제했고, 블록 안의 보통 셀은
    // 그대로 남아 있었다.
    let row_local_cut_index = |cut_row: usize| -> Option<usize> {
        (cell.row_span == 1 && cell.row as usize == cut_row)
            .then(|| single_row_cut_index(table, cell))
    };
    let su = if start_cut_is_block {
        match (apply_start, start_block) {
            (true, Some((bs, be))) => block_cut_index(table, bs, be, cell)
                .filter(|i| *i < start_cut.len())
                .or_else(|| row_local_cut_index(start_row_for_cut))
                .and_then(|i| start_cut.get(i).copied())
                .unwrap_or(0),
            _ => 0,
        }
    } else if apply_start && cell.row_span == 1 {
        start_cut
            .get(single_row_cut_index(table, cell))
            .copied()
            .unwrap_or(0)
    } else {
        0
    };
    let eu = if end_cut_is_block {
        match (apply_end, end_block) {
            (true, Some((bs, be))) => block_cut_index(table, bs, be, cell)
                .filter(|i| *i < end_cut.len())
                .or_else(|| row_local_cut_index(end_row_for_cut))
                .and_then(|i| end_cut.get(i).copied())
                .unwrap_or(usize::MAX),
            _ => usize::MAX,
        }
    } else if apply_end && cell.row_span == 1 {
        end_cut
            .get(single_row_cut_index(table, cell))
            .copied()
            .unwrap_or(usize::MAX)
    } else {
        usize::MAX
    };
    match units_len {
        Some(len) => {
            let su = su.min(len);
            (su, eu.clamp(su, len))
        }
        None => (su, eu),
    }
}

/// [#6924] 쪽 조각이 **소유한** clip 하단 글줄을 담도록 그 셀 clip 을 미리 넓힌다.
///
/// `suppress_bottom_clipped_text_residue`(#2007)는 clip 바닥에 6px 미만으로 걸친 글줄을
/// "다음 조각이 온전히 그릴 것" 이라 보고 지운다. 그 전제는 확인되지 않은 채였고, 소유자가
/// 없는 줄까지 지워 **문서에서 통째로 사라졌다** — 렌더 트리에는 정상 좌표로 남는데 SVG 에
/// 한 자도 나가지 않는다(148751598 1쪽 31자 · 148738070 1쪽 38자 · 156060125 6쪽 ·
/// 1490000 vietnam 114쪽 · 1342000 edu 377쪽. 한컴 2024 정답지가 다섯 곳 모두 그 줄을 그린다).
///
/// 소속은 컷 부기가 이미 안다(`partial_table_page_contains_cell_position`). 소유한 줄이면
/// 여기서 clip 을 그 줄 아랫변까지 넓혀 둔다 — 그러면 줄이 더는 바닥에 "걸치지" 않아
/// 억제 조건 자체가 성립하지 않는다. 억제 로직은 건드리지 않는다.
///
/// **형제 셀과 부딪치면 넓히지 않는다.** 소유한 줄이라도 이웃 셀 내용 위로 나가면 두 글자
/// 모두 못 읽는다(edu 82쪽 Cell3↔Cell10 · 152쪽 Cell13↔Cell24 실측: 겹침 94→97). 그런 줄은
/// 종전대로 억제에 맡긴다 — 행 높이 축의 별개 결함이라 여기서 풀 문제가 아니다.
type FragmentCellFlowBottoms = std::collections::HashMap<crate::renderer::render_tree::NodeId, f64>;

fn expand_fragment_cell_clip_for_owned_bottom_lines(
    table_node: &mut RenderNode,
    owns_line: &dyn Fn(
        &crate::renderer::render_tree::TableCellNode,
        &crate::renderer::render_tree::TextLineNode,
    ) -> bool,
) -> FragmentCellFlowBottoms {
    use crate::renderer::render_tree::RenderNodeType;
    let mut flow_bottoms = FragmentCellFlowBottoms::new();
    let cell_boxes: Vec<(usize, crate::renderer::render_tree::BoundingBox)> = table_node
        .children
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c.node_type, RenderNodeType::TableCell(_)))
        .map(|(i, c)| (i, c.bbox))
        .collect();
    for (idx, cell) in table_node.children.iter_mut().enumerate() {
        let RenderNodeType::TableCell(meta) = &cell.node_type else {
            continue;
        };
        if !meta.clip || !meta.page_fragment {
            continue;
        }
        let meta = meta.clone();
        let clip_bottom = cell.bbox.y + cell.bbox.height;
        let mut wanted_bottom = clip_bottom;
        for line in &cell.children {
            if !line.visible {
                continue;
            }
            let RenderNodeType::TextLine(tl) = &line.node_type else {
                continue;
            };
            let line_bottom = line.bbox.y + line.bbox.height;
            // clip 바닥을 걸치는 줄만 대상 — 완전히 안이거나 완전히 밖인 줄은 다른 축이다.
            if line.bbox.y >= clip_bottom || line_bottom <= clip_bottom {
                continue;
            }
            if !owns_line(&meta, tl) {
                continue;
            }
            wanted_bottom = wanted_bottom.max(line_bottom);
        }
        if wanted_bottom <= clip_bottom {
            continue;
        }
        // 형제 셀 충돌 검사 — 넓힌 상자가 다른 셀과 겹치면 포기한다.
        let grown = crate::renderer::render_tree::BoundingBox::new(
            cell.bbox.x,
            cell.bbox.y,
            cell.bbox.width,
            wanted_bottom - cell.bbox.y,
        );
        let collides = cell_boxes.iter().any(|(other_idx, other)| {
            *other_idx != idx
                && grown.x < other.x + other.width
                && other.x < grown.x + grown.width
                && grown.y < other.y + other.height
                && other.y < grown.y + grown.height
        });
        if collides {
            continue;
        }
        // 이 증가는 글줄의 표시용 클립이다. 부모 표의 흐름 높이는 기존 하단을 쓴다.
        flow_bottoms.insert(cell.id, clip_bottom);
        cell.bbox.height = wanted_bottom - cell.bbox.y;
    }
    flow_bottoms
}

impl LayoutEngine {
    /// 부모 내용 컷이 새 자식 행의 물리 경계를 가리키는 열을 반환한다.
    fn nested_row_cut_frame_columns(
        &self,
        table: &crate::model::table::Table,
        row: usize,
        cut: &[usize],
        block_cut: bool,
        styles: &ResolvedStyleSet,
    ) -> Vec<bool> {
        let columns = usize::from(table.col_count);
        let mut result = vec![false; columns];
        if block_cut {
            return result;
        }
        for (slot, index) in self
            .indexed_row_cut_cell_order(table, row)
            .into_iter()
            .enumerate()
        {
            let cell = &table.cells[index];
            let units = self.cell_units(cell, table, styles);
            if units
                .get(cut.get(slot).copied().unwrap_or(0))
                .is_some_and(|unit| unit.starts_nested_row())
            {
                let start = usize::from(cell.col).min(columns);
                let end = (start + usize::from(cell.col_span)).min(columns);
                result[start..end].fill(true);
            }
        }
        result
    }

    /// [#4128] 이 PartialTable 페이지 조각에 `cell` 의 대상 위치가 실제로 렌더되는가.
    /// pagination 메타데이터(행 범위 + 유닛 컷)와 memoize 된 `cell_units` 만 사용하며
    /// render tree 를 짓지 않는다. 분할 게이트 판정은 `layout_partial_table_cells`
    /// 의 셀 방출 판정과 동일 산식 — 드리프트 금지.
    ///
    /// `target`: `(cell_para_idx, target_line, at_line_start)`. `None` 은 셀 전체 질의
    /// (행/블록 겹침만 판정). 컷 경계(`ord == eu`)는 대상 offset 이 정확히 줄 시작일
    /// 때만 포함한다 — legacy 오름차순 스캔의 inclusive run 매치
    /// (`offset <= char_start + count`)가 이전 조각을 먼저 돌려주는 동작과 결과
    /// 페이지가 일치해야 하기 때문.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn partial_table_page_contains_cell_position(
        &self,
        table: &crate::model::table::Table,
        cell: &crate::model::table::Cell,
        start_row: usize,
        end_row: usize,
        start_cut: &[usize],
        end_cut: &[usize],
        is_block_split: bool,
        // [#6935] 시작 컷의 인덱스 공간 — 끝 컷과 다를 수 있다.
        start_cut_is_block: bool,
        target: Option<(usize, usize, bool)>,
        styles: &ResolvedStyleSet,
    ) -> bool {
        let cell_row = cell.row as usize;
        let cell_end_row = cell_row + (cell.row_span as usize).max(1);
        // 행/블록 겹침 없음 → 이 조각에 셀 없음. 반복 헤더 사본은 원본 행 페이지가
        // legacy 첫-히트와 같으므로 후보에 넣지 않는다.
        if cell_row >= end_row || cell_end_row <= start_row {
            return false;
        }
        let Some((cell_para_idx, target_line, at_line_start)) = target else {
            return true;
        };
        // 분할 게이트 — layout_partial_table_cells 와 동일 판정
        let split_start_block = if start_cut_is_block && !start_cut.is_empty() {
            Some(rowspan_block_range(table, start_row))
        } else {
            None
        };
        let split_end_block = if is_block_split && !end_cut.is_empty() {
            Some(rowspan_block_range(table, end_row.saturating_sub(1)))
        } else {
            None
        };
        let is_split_start_row = start_cut_covers_cell(
            cell_row,
            cell_end_row,
            start_row,
            start_cut,
            start_cut_is_block,
            split_start_block,
        );
        let is_split_end_row = if is_block_split {
            split_end_block.is_some_and(|(s, e)| cell_row < e && cell_end_row > s)
        } else {
            !end_cut.is_empty() && cell.row_span == 1 && cell_row == end_row.saturating_sub(1)
        };
        if !(is_split_start_row || is_split_end_row) {
            return true; // 이 조각에서 셀이 컷되지 않음 → 전체 가시
        }
        // 비블록 컷 모델은 row_span==1 셀만 부기 — rowspan 걸침 셀은 보수적 포함
        // (straddle 높이 컷 경로는 페이지 후보를 좁힐 권위가 아니다).
        if !start_cut_is_block && !is_block_split && cell.row_span > 1 {
            return true;
        }
        let Some(ord) = self.cell_unit_ordinal_for(cell, table, styles, cell_para_idx, target_line)
        else {
            return true; // 유닛 매핑 실패(빈 셀 등) → 보수적 포함
        };
        let units_len = self.cell_units(cell, table, styles).len();
        let (su, eu) = cell_cut_window(
            table,
            cell,
            start_cut_is_block,
            is_block_split,
            is_split_start_row,
            split_start_block,
            is_split_end_row,
            split_end_block,
            start_cut,
            end_cut,
            Some(units_len),
            start_row,
            end_row.saturating_sub(1),
        );
        ord >= su && (ord < eu || (ord == eu && at_line_start))
    }

    /// [#4149] 커서 fast path 의 프로브 사전 계획 — 이 PartialTable 조각에서 `cell` 의
    /// 컷 창과 창 문단 범위를 계산한다. 분할 게이트 판정은
    /// `layout_partial_table_cells` 의 셀 방출 판정과 동일 산식 — 드리프트 금지.
    /// memoize 된 `cell_units` 만 사용하며 render tree 를 짓지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn partial_table_cell_probe_plan(
        &self,
        table: &crate::model::table::Table,
        cell: &crate::model::table::Cell,
        start_row: usize,
        end_row: usize,
        start_cut: &[usize],
        end_cut: &[usize],
        is_block_split: bool,
        // [#6935] 시작 컷의 인덱스 공간 — 끝 컷과 다를 수 있다.
        start_cut_is_block: bool,
        styles: &ResolvedStyleSet,
        target_para: usize,
    ) -> ProbeCutPlan {
        // rowspan 셀은 straddle 높이-컷 경로(is_rowbreak_straddle)가 얽혀 보수적 폴백.
        if cell.row_span > 1 {
            return ProbeCutPlan::Unsupported;
        }
        // 프로브도 배치용 원점을 재추측하지 않고 renderer의 물리 시작 컷을 쓴다.
        let physical_start_cut = if start_cut_is_block {
            start_cut.to_vec()
        } else {
            self.skip_leading_free_spacers_in_row_cut(table, start_row, start_cut, styles)
        };
        let start_cut = physical_start_cut.as_slice();
        let cell_row = cell.row as usize;
        let cell_end_row = cell_row + (cell.row_span as usize).max(1);
        // 분할 게이트 — layout_partial_table_cells 와 동일 판정
        let split_start_block = if start_cut_is_block && !start_cut.is_empty() {
            Some(rowspan_block_range(table, start_row))
        } else {
            None
        };
        let split_end_block = if is_block_split && !end_cut.is_empty() {
            Some(rowspan_block_range(table, end_row.saturating_sub(1)))
        } else {
            None
        };
        let is_split_start_row = start_cut_covers_cell(
            cell_row,
            cell_end_row,
            start_row,
            start_cut,
            start_cut_is_block,
            split_start_block,
        );
        let is_split_end_row = if is_block_split {
            split_end_block.is_some_and(|(s, e)| cell_row < e && cell_end_row > s)
        } else {
            !end_cut.is_empty() && cell.row_span == 1 && cell_row == end_row.saturating_sub(1)
        };
        if !(is_split_start_row || is_split_end_row) {
            // row_span==1 이므로 is_rowbreak_straddle(rowspan>1 전제) 도달 불가 — 전체 가시.
            return ProbeCutPlan::Uncut;
        }
        let (su, eu) = cell_cut_window(
            table,
            cell,
            start_cut_is_block,
            is_block_split,
            is_split_start_row,
            split_start_block,
            is_split_end_row,
            split_end_block,
            start_cut,
            end_cut,
            None,
            start_row,
            end_row.saturating_sub(1),
        );
        let units = self.cell_units(cell, table, styles);
        let lo = su.min(units.len());
        let hi = eu.min(units.len()).max(lo);
        if lo >= hi {
            return ProbeCutPlan::Unsupported;
        }
        let mut pmin = usize::MAX;
        let mut pmax = 0usize;
        for u in &units[lo..hi] {
            pmin = pmin.min(u.para_idx);
            pmax = pmax.max(u.para_idx);
        }
        if pmin == usize::MAX || pmax >= cell.paragraphs.len() {
            return ProbeCutPlan::Unsupported;
        }
        // cell_was_split 증명 — 전량 레이아웃의 `s != 0 || e != total` 판정과 동치인
        // 충분조건만 취한다:
        //   (a) 어떤 문단의 가시 시작줄 s > 0, 또는
        //   (b) 창 밖 미가시 문단((0,0))의 compose 줄 수 ≥ 1 (recompose 는 줄을
        //       늘리기만 하므로 pre-recompose ≥ 1 ⇒ post ≥ 1 > 0 = e).
        let ranges = self.cell_line_ranges_from_cut(cell, table, styles, su, eu);
        let mut split_proven = ranges.iter().any(|&(s, _)| s > 0);
        if !split_proven {
            for (i, &(s, e)) in ranges.iter().enumerate() {
                if s == 0 && e == 0 && (i < pmin || i > pmax) {
                    if crate::renderer::composer::compose_paragraph_in_context(
                        &cell.paragraphs[i],
                        styles,
                    )
                    .lines
                    .is_empty()
                    {
                        continue;
                    }
                    split_proven = true;
                    break;
                }
            }
        }
        ProbeCutPlan::Cut {
            window_paras: (pmin, pmax),
            split_proven,
            target_in_window: (pmin..=pmax).contains(&target_para),
        }
    }

    /// [#4149] 표 서브트리(호스트 표 + 중첩 표/글상자/캡션)가 프로브를 차단하는
    /// 상태 의존 요소를 갖는지 — 표 포인터 키 메모.
    ///
    /// 차단 근거: (a) 개요/번호 문단은 auto counter 를 소비하는데 프로브는 이전
    /// 페이지 replay 없이 셀 하나만 레이아웃하므로 번호가 어긋난다.
    /// (b) AutoNumber/NewNumber 컨트롤·캡션 자동번호도 동일. (c) 묶음 개체는 내부
    /// 글상자 유무를 싸게 판정할 수 없어 보수적으로 차단.
    pub(crate) fn table_subtree_blocks_cursor_probe(
        &self,
        table: &crate::model::table::Table,
        styles: &ResolvedStyleSet,
    ) -> bool {
        fn paras_block(paras: &[Paragraph], styles: &ResolvedStyleSet) -> bool {
            use crate::model::style::HeadType;
            for p in paras {
                let head = styles
                    .para_styles
                    .get(p.para_shape_id as usize)
                    .map(|s| s.head_type)
                    .unwrap_or(HeadType::None);
                if matches!(head, HeadType::Outline | HeadType::Number) {
                    return true;
                }
                for c in &p.controls {
                    match c {
                        Control::AutoNumber(_) | Control::NewNumber(_) => return true,
                        Control::Table(t) => {
                            // 캡션은 존재 자체가 아니라 auto counter 소비 요소
                            // (개요/번호 헤드·AutoNumber)를 가질 때만 차단한다 —
                            // layout_caption 은 자동 번호 투영으로만
                            // counter 를 만진다.
                            if let Some(cap) = t.caption.as_ref() {
                                if paras_block(&cap.paragraphs, styles) {
                                    return true;
                                }
                            }
                            for cell in &t.cells {
                                if paras_block(&cell.paragraphs, styles) {
                                    return true;
                                }
                            }
                        }
                        Control::Shape(s) => {
                            use crate::model::shape::ShapeObject;
                            let drawing = match &**s {
                                ShapeObject::Rectangle(sh) => Some(&sh.drawing),
                                ShapeObject::Ellipse(sh) => Some(&sh.drawing),
                                ShapeObject::Polygon(sh) => Some(&sh.drawing),
                                ShapeObject::Curve(sh) => Some(&sh.drawing),
                                ShapeObject::Line(_) | ShapeObject::Arc(_) => None,
                                // Group/Chart/Ole 등은 내부 글상자·캡션을 싸게 확인할 수
                                // 없어 보수적으로 차단한다.
                                _ => return true,
                            };
                            if let Some(d) = drawing {
                                if let Some(cap) = d.caption.as_ref() {
                                    if paras_block(&cap.paragraphs, styles) {
                                        return true;
                                    }
                                }
                                if let Some(tb) = d.text_box.as_ref() {
                                    if paras_block(&tb.paragraphs, styles) {
                                        return true;
                                    }
                                }
                            }
                        }
                        Control::Picture(pic) => {
                            if let Some(cap) = pic.caption.as_ref() {
                                if paras_block(&cap.paragraphs, styles) {
                                    return true;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            false
        }
        let key = table as *const crate::model::table::Table as usize;
        if let Some(&cached) = self.cursor_probe_block_cache.borrow().get(&key) {
            return cached;
        }
        let blocked = table
            .cells
            .iter()
            .any(|c| paras_block(&c.paragraphs, styles));
        if self.render_normalization.borrow().owns_source(table) {
            self.cursor_probe_block_cache
                .borrow_mut()
                .insert(key, blocked);
        }
        blocked
    }

    /// [#2029 추출] 부분 표의 셀 방출 루프 — 셀 geometry/배경/반복 헤더와 셀
    /// 문단 배치를 `table_node.children` 에 방출한다. 셀-간 캐리 없음(실측 muts 0,
    /// 외부 sink = table_node 단일) — 원본 무변경 이동.
    #[allow(clippy::too_many_arguments)]
    fn layout_partial_table_cells(
        &self,
        tree: &mut PageLayoutContext,
        table_node: &mut RenderNode,
        table: &crate::model::table::Table,
        para_index: usize,
        control_index: usize,
        section_index: usize,
        styles: &ResolvedStyleSet,
        outline_numbering_id: u16,
        bin_data_content: &[BinDataContent],
        start_row: usize,
        end_row: usize,
        end_row_height_override: Option<f64>,
        start_row_height_override: Option<f64>,
        is_continuation: bool,
        start_cut: &[usize],
        end_cut: &[usize],
        is_block_split: bool,
        // [#6935] 시작 컷의 인덱스 공간 — 끝 컷과 다를 수 있다.
        start_cut_is_block: bool,
        cell_spacing: f64,
        col_count: usize,
        row_count: usize,
        table_x: f64,
        table_y: f64,
        row_heights: &[f64],
        resolved_row_heights: &[f64],
        straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
        // [#7063 레인②] 첫 행을 쪽 상자로 고정한 조각에서 **내용이 쓸 높이**(예산이 자른 값).
        // 테두리 상자는 `row_heights` 를 쓰고, 내용은 이 값을 쓴다.
        budget_row_height_0: Option<f64>,
        // 쪽이 상자를 정한 1열 표의 나뉜 끝 행 — (행, 예산이 자른 내용 높이).
        pinned_end_row: Option<(usize, f64)>,
        row_col_x: &super::border_rendering::RowColumnGeometry,
        header_rows: &[usize],
        render_rows: &[usize],
        render_row_y: &[f64],
        h_edges: &mut Vec<Vec<Option<super::border_rendering::BorderEdge>>>,
        v_edges: &mut Vec<Vec<Option<super::border_rendering::BorderEdge>>>,
        h_span_covered: &mut [Vec<bool>],
        v_span_covered: &mut [Vec<bool>],
        measured_table: Option<&MeasuredTable>,
        enclosing_cell_ctx: Option<&CellContext>,
        clamp_header_negative_para_offset: bool,
        probe: Option<&PartialTableCellProbe>,
        // [#7095] 쪽이 상자를 정한 비끝 1×1 조각 — 칸 `valign` 을 조각 내용으로 적용한다.
        center_pinned_single_cell: bool,
        center_saved_spanning_cell: Option<usize>,
        align_saved_opening_frame: bool,
        end_row_owns_stored_frame: bool,
        computed_fragment_frame: bool,
        remaining_child_row: Option<(usize, f64)>,
        external_frame: Option<super::table_layout::ReflowExternalCutFrame>,
        // 원본 쪽 재시작과 전달된 물리 높이를 함께 확인한 시작/끝 행.
        original_restart_alignment_rows: [Option<usize>; 2],
        deferred_opening_picture_height: Option<f64>,
        // [#6976] 접기 대상 행(모델 행 인덱스)과 그 행이 남긴 여분의 최솟값 수집기.
        fold_last_row: Option<usize>,
        fold_slack: &mut f64,
    ) {
        let parent_owned = external_frame.is_none_or(|frame| frame.parent_owned);
        let stored_wrapper_closing_height =
            (is_continuation && !is_block_split && !start_cut_is_block && end_cut.is_empty())
                .then(|| self.stored_wrapper_closing_height(table, start_cut, styles))
                .flatten();
        for (cell_idx, cell) in table.cells.iter().enumerate() {
            // [#4149] 프로브: 대상 셀만 방출. 셀 방출 루프는 셀-간 캐리가 없어
            // (실측 muts 0, 외부 sink = table_node 단일) 생략이 대상 셀 좌표를 바꾸지 않는다.
            if probe.is_some_and(|p| p.cell_idx != cell_idx) {
                continue;
            }
            let cell_row = cell.row as usize;
            let cell_col = cell.col as usize;
            let deferred_opening_picture_height =
                deferred_opening_picture_height.filter(|_| cell_row == start_row);
            if cell_col >= col_count || cell_row >= row_count {
                continue;
            }

            // 이 셀이 렌더링 범위에 포함되는지 확인
            let cell_end_row = cell_row + cell.row_span as usize;
            let render_range_start = if !header_rows.is_empty() {
                *header_rows.first().unwrap()
            } else {
                start_row
            };
            let render_range_end = end_row.min(row_count);

            // 제목행 반복으로 렌더링되는 셀인지 판별
            let is_repeated_header_cell = !header_rows.is_empty()
                && header_rows.contains(&cell_row)
                && cell_end_row <= start_row;

            // 셀이 렌더링 범위와 겹치는지 확인
            if cell_row >= render_range_end || cell_end_row <= render_range_start {
                if !is_repeated_header_cell {
                    continue;
                }
            }

            // render_rows에서 이 셀의 시작 행 위치 찾기
            // row_span이 페이지 경계를 넘는 셀: cell_row가 render_rows에 없을 수 있음
            // 이 경우 셀 span 범위 내에서 render_rows에 포함된 첫 번째 행을 찾음
            let render_idx = render_rows.iter().position(|&r| r == cell_row).or_else(|| {
                render_rows
                    .iter()
                    .position(|&r| r > cell_row && r < cell_end_row)
            });
            let render_y_offset = match render_idx {
                Some(idx) => render_row_y[idx],
                None => continue, // 렌더링 범위에 없음
            };

            let rcx = &row_col_x[cell_row.min(row_count - 1)];
            let cell_x = table_x + rcx[cell_col];
            let cell_y = table_y + render_y_offset;

            // 병합 셀 크기
            let end_col = (cell_col + cell.col_span as usize).min(col_count);
            let cell_w =
                row_col_x.cell_width(cell_row.min(row_count - 1), cell_col, end_col, cell_spacing);
            let frame_cell_w = self
                .paragraph_frame_width_override(cell, table)
                .unwrap_or(cell_w);

            // 행 높이: 병합 셀의 경우 렌더링 범위 내의 행만 합산
            let mut cell_h = 0.0;
            let mut span_count = 0;
            for rs in 0..cell.row_span as usize {
                let target_r = cell_row + rs;
                if let Some(ri) = render_rows.iter().position(|&r| r == target_r) {
                    cell_h += row_heights[target_r];
                    if span_count > 0 {
                        cell_h += cell_spacing;
                    }
                    span_count += 1;
                    let _ = ri;
                }
            }
            if cell_h <= 0.0 {
                continue;
            }

            // 이 셀이 분할 행에 속하는지 판별 (clip 플래그에 사용)
            // [Task #1025] page-larger 블록 분할이면 컷이 블록-셀 인덱스 → 블록 범위
            // (rowspan-확장)와 셀 교차로 판정. 그 외는 기존 per-row 판정.
            let split_start_block = if start_cut_is_block && !start_cut.is_empty() {
                Some(rowspan_block_range(table, start_row))
            } else {
                None
            };
            let split_end_block = if is_block_split && !end_cut.is_empty() {
                Some(rowspan_block_range(table, end_row.saturating_sub(1)))
            } else {
                None
            };
            let is_split_start_row = start_cut_covers_cell(
                cell_row,
                cell_end_row,
                start_row,
                start_cut,
                start_cut_is_block,
                split_start_block,
            );
            let is_split_end_row = if is_block_split {
                split_end_block.is_some_and(|(s, e)| cell_row < e && cell_end_row > s)
            } else {
                !end_cut.is_empty() && cell.row_span == 1 && cell_row == end_row.saturating_sub(1)
            };
            let is_in_split_row = is_split_start_row || is_split_end_row;
            // [#5946] 쪽 분할이 행 높이 override 로만 이어질 때(컷 부기 없음)
            // 중첩 표·긴 셀 내용이 조각 높이를 무시하고 다음 행 위로 포개진다.
            // 행정업무운영편람 141쪽: '3. 쪽' 예시 서식이 '4. 항목란' 과 겹침.
            let height_override_clip = (start_row_height_override.is_some()
                && cell_row == start_row)
                || (end_row_height_override.is_some()
                    && end_row
                        .checked_sub(1)
                        .is_some_and(|last| cell_row <= last && cell_end_row > last));

            // [Task #1748] RowBreak 표에서 페이지 경계가 rowspan 블록 내부를 per-row
            // 분할할 때(#1022 경로), 컷 부기(start_cut/end_cut)는 컷 행의 row_span==1
            // 셀만 담아 경계에 걸친 rowspan 셀은 컷 없이 전체 렌더된다 — 컷 페이지에선
            // 셀 박스 아래로 흘러넘치고(+13px 잉크), 연속 페이지에선 처음부터
            // 재렌더(중복)된다. 높이 기반 유닛 컷으로 가시 줄 범위를 제한한다.
            let straddles_fragment_start = cell_row < start_row && cell_end_row > start_row;
            let straddles_fragment_end = cell_crosses_fragment_end(cell, render_range_end, end_cut)
                || (cell_row < render_range_end
                    && cell_row + usize::from(cell.row_span) == render_range_end
                    && end_row_height_override.is_some()
                    && self.cell_uses_plain_reflow_units(cell, table))
                || self
                    .stored_ending_span_closes_at_line(
                        table,
                        cell,
                        start_row,
                        start_cut,
                        start_row_height_override,
                        render_range_end,
                        end_row_height_override,
                        cell_h,
                        styles,
                    )
                    .is_some();
            // [#6024] block-split 조각이라도 **컷이 비어 있는 쪽 경계**(행 경계
            // 컷)의 straddle rowspan 셀은 split-block 범위(is_in_split_row)에
            // 잡히지 않는다 — 그대로 두면 연속 조각이 병합 셀 내용을 처음부터
            // 재렌더한다(10857 p9: 밴드 라벨 '10·사무분장 조정' 중복, 한글은 빈
            // 칸). 컷이 있는 쪽 경계는 종전대로 cell_cut_window 가 소관한다.
            let straddle_start_uncovered = (straddles_fragment_start
                && (!start_cut_is_block || start_cut.is_empty()))
                // [#7226] 컷에 적을 자리가 없어 빈 `start_cut` 으로 재개한 걸침 전용
                // 행 — 앞 조각이 소비한 밴드만큼 유닛 컷을 이어 중복 렌더를 막는다.
                || resumes_inside_own_start_row(
                    table,
                    cell,
                    start_row,
                    start_cut,
                    start_cut_is_block,
                    start_row_height_override,
                    straddle_page_bands,
                );
            let straddle_end_uncovered =
                straddles_fragment_end && (!is_block_split || end_cut.is_empty());
            // CellBreak 표의 경계 straddle rowspan 셀도 같은 기전으로 중복된다
            // (10857 p67 '조사관 교육훈련', pb=CellBreak 실측) — 높이-유닛 컷은
            // 분할 모드와 무관한 산술이라 함께 적용한다.
            let is_rowbreak_straddle = (!is_in_split_row
                || (straddle_start_uncovered && !start_cut_is_block))
                && cell.row_span > 1
                && !is_repeated_header_cell
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                        | crate::model::table::TablePageBreak::CellBreak
                )
                && (straddle_start_uncovered || straddle_end_uncovered);
            let cell_id = tree.next_id();
            let mut cell_node = RenderNode::new(
                cell_id,
                if parent_owned {
                    RenderNodeType::TableCell(TableCellNode {
                        col: cell.col,
                        row: cell.row,
                        col_span: cell.col_span,
                        row_span: cell.row_span,
                        border_fill_id: cell.border_fill_id,
                        text_direction: cell.text_direction,
                        // 온전한 행도 일반 표와 같은 셀 소유 경계로 그린다.
                        // 쪽 조각 여부는 아래 별도 필드가 소유한다. 저장 줄이
                        // 인증한 중첩 표 노출은 공통 clip 확장 경로가 처리한다.
                        clip: true,
                        closed_reflow_frame: false,
                        page_fragment: is_in_split_row
                            || is_rowbreak_straddle
                            || height_override_clip,
                        model_cell_index: Some(cell_idx as u32),
                        model_para_range: None,
                    })
                } else {
                    RenderNodeType::Group(GroupNode {
                        paint_transform: None,
                        section_index: None,
                        para_index: None,
                        control_index: None,
                        cell_context: None,
                    })
                },
                BoundingBox::new(cell_x, cell_y, cell_w, cell_h),
            );

            // 셀 BorderFill 조회
            let border_style = if parent_owned && cell.border_fill_id > 0 {
                let idx = (cell.border_fill_id as usize).saturating_sub(1);
                styles.border_styles.get(idx)
            } else {
                None
            };

            // #7028: 가로쓰기와 세로쓰기 경로가 갈라지기 전에 한 번 판정한다.
            // 나중에 확장될 수 있는 내용 클립 대신 격자 상자를 사용한다.
            // 실제 컷이나 높이 덮어쓰기가 적용된 셀은 기존 대각선 처리를 유지한다.
            let cell_diagonals = border_style
                .filter(|bs| border_style_has_diagonal(bs))
                .filter(|_| {
                    !is_in_split_row
                        && !height_override_clip
                        && partial_cell_has_complete_rows(cell, render_rows)
                        && !partial_cell_intersects_diagonal_zone(cell, table, styles)
                })
                .map(|bs| render_cell_diagonal(tree, bs, cell_x, cell_y, cell_w, cell_h))
                .unwrap_or_default();

            // 셀 배경
            self.render_cell_background(
                tree,
                &mut cell_node,
                border_style,
                cell_x,
                cell_y,
                cell_w,
                cell_h,
                bin_data_content,
            );

            let (mut pad_left, mut pad_right, pad_top, pad_bottom) =
                self.resolve_stored_nested_cell_padding(cell, table, styles);

            // 실제 cut이 있는 셀은 cursor probe와 전체 렌더링이 같은 문단 창을
            // 소비한다. 다중줄은 padding shrink의 조기 반환, split_proven은 Top
            // 정렬을 보장하므로 창 밖의 compose/높이 합산은 결과에 쓰이지 않는다.
            // rowspan·세로쓰기·실제로 잘리지 않는 셀은 기존 전량 경로를 유지한다.
            // 유한한 저장 프레임은 가운데·아래 정렬도 보존할 수 있다.
            // 위 정렬 전용 탐색 최적화로 선택한 앞 조각의 높이를 생략하지 않는다.
            let straddle_cut_units = is_rowbreak_straddle.then(|| {
                self.rowbreak_straddle_cut_units(
                    table,
                    cell,
                    start_row,
                    render_range_end,
                    start_cut,
                    start_cut_is_block,
                    start_row_height_override,
                    end_cut,
                    is_block_split,
                    end_row_height_override,
                    cell_h,
                    resolved_row_heights,
                    straddle_page_bands,
                    styles,
                )
            });
            let opening_cell_cut = (!is_continuation
                && is_split_end_row
                && !is_block_split
                && !start_cut_is_block
                && cell.row_span == 1)
                .then(|| {
                    cell_cut_window(
                        table,
                        cell,
                        start_cut_is_block,
                        is_block_split,
                        is_split_start_row,
                        split_start_block,
                        is_split_end_row,
                        split_end_block,
                        start_cut,
                        end_cut,
                        None,
                        start_row,
                        end_row.saturating_sub(1),
                    )
                });
            let stored_mixed_opening_frame = opening_cell_cut.and_then(|(start, end)| {
                self.stored_mixed_opening_cell_frame(
                    cell,
                    table,
                    styles,
                    start,
                    end,
                    resolved_row_heights,
                )
            });
            // 분할 행: [Task #993/#1025] start_cut/end_cut(유닛 컷)으로 표시할 줄 범위 계산.
            // 블록 분할이면 블록-셀 (row,col) 인덱스, 그 외는 행내 row_span==1 col 인덱스.
            let cut_units: Option<(usize, usize)> = if let Some(cut) = straddle_page_bands
                .iter()
                .find(|carry| carry.cell_index == cell_idx)
                .and_then(|carry| carry.fragment_cut)
            {
                Some(cut)
            } else if is_in_split_row {
                let (mut su, mut eu) = cell_cut_window(
                    table,
                    cell,
                    start_cut_is_block,
                    is_block_split,
                    is_split_start_row,
                    split_start_block,
                    is_split_end_row,
                    split_end_block,
                    start_cut,
                    end_cut,
                    None,
                    start_row,
                    end_row.saturating_sub(1),
                );
                // 조각의 종료 BlockCut이 이 병합 셀을 소유하더라도 시작 RowCut은 소유하지 않는다.
                // 종료 슬롯을 보존하고, 예약과 동일한 물리 시작 앞부분을 소비한다.
                if straddle_start_uncovered && !start_cut_is_block {
                    if let Some((physical_start, _)) = straddle_cut_units {
                        su = su.max(physical_start);
                    }
                }
                // 시작 행의 걸침 셀도 수용 단계와 같은 상자·원본 유닛 컷을 쓴다.
                // 옆 셀의 RowCut 높이로 끝을 다시 추정하면 병합 내용이 누락·반복된다.
                if eu == usize::MAX && cell.row_span > 1 && cell_end_row > render_range_end {
                    let (_, accepted_end) = self.rowbreak_straddle_cut_units(
                        table,
                        cell,
                        start_row,
                        render_range_end,
                        start_cut,
                        start_cut_is_block,
                        start_row_height_override,
                        end_cut,
                        is_block_split,
                        end_row_height_override,
                        cell_h,
                        resolved_row_heights,
                        straddle_page_bands,
                        styles,
                    );
                    eu = accepted_end.max(su);
                }
                Some((su, eu))
            } else if is_rowbreak_straddle {
                straddle_cut_units
            } else {
                None
            };

            // 저장 텍스트 병합 셀의 마지막 조각은 남은 소유 유닛을 최종 물리 셀 상자 안에서 정렬한다.
            // 연속된 원본 줄 위치도 포함하며, 선택한 컷을 아래 줄 구성과 실제 그리기에 재사용한다.
            let stored_restart_span_frame_owns_alignment = !is_in_split_row
                && cell_end_row <= render_range_end
                && straddle_cut_units.is_some_and(|(start, end)| {
                    let units = self.cell_units(cell, table, styles);
                    start > 0
                        && end >= units.len()
                        && self.stored_plain_text_span_frame(table, cell)
                });
            let original_restart_span_owns_alignment = original_restart_alignment_rows[1]
                .is_some_and(|row| cell_row <= row && row < cell_end_row)
                && straddle_cut_units.is_some_and(|(_, end)| {
                    self.original_restart_span_cut_owns_alignment(table, cell, end, styles)
                });
            let end_row_source_frame_candidate = end_row_height_override.is_some()
                && cell_row + 1 == end_row
                && !end_cut.is_empty()
                && !is_block_split;
            // 원본 전체 행과 중첩 단일 셀은 물리 프레임을 인증하는 출처가 다르다.
            // 정렬 소유는 둘 다 보존하되, 선택 줄 높이의 소비 근거를 합치지 않는다.
            let full_width_row_frame_owns_alignment = end_row_source_frame_candidate
                && self
                    .stored_full_width_row_declared_height(
                        table,
                        cell_row,
                        styles,
                        self.current_body_area.get().3,
                    )
                    .is_some();
            let nested_single_cell_frame_owns_alignment = end_row_source_frame_candidate
                && self
                    .saved_nested_single_cell_frame_height(table, start_cut, end_cut, styles)
                    .is_some();
            // 재귀 자식의 셀 상자는 명시적 override가 없어도 선택 컷 높이를 쓴다.
            // 원본 재시작에서 끝난 조각은 그 실제 상자 안에 선택 줄만 정렬한다.
            let plain_cut_frame_owns_alignment = is_split_end_row
                && !is_block_split
                && !start_cut_is_block
                && (cell_row != start_row || start_cut.iter().all(|cut| *cut == 0))
                && (self
                    .row_plain_restart_capacity_cut(table, cell_row, styles)
                    .is_some_and(|cut| cut == end_cut)
                    // 문단 경계의 저장 쪽 재시작(다음 문단 첫 줄 vpos 0)도 같은 원본 조각이다.
                    // 1342000 31쪽 행 24 경남 칸(valign Center): 한/글 2020 PDF 는 이 조각 안
                    // 6줄을 가운데 정렬해 첫 줄을 조각 위 9.8px 에 둔다(위 정렬이면 3.8px).
                    // 칸 하나뿐인 표는 칸이 곧 표 조각이라 한/글이 위에서부터 흘린다
                    // (rowbreak-problem-pages 13쪽·1382000 20쪽 1×1 Center 칸: 첫 줄이 위 정렬 자리).
                    || table.cells.len() > 1
                        && self.row_cut_ends_at_stored_page_reset(
                        table,
                        cell_row,
                        &[],
                        end_cut,
                        styles,
                    ));
            let cut_frame_owns_alignment = is_continuation
                && start_row_height_override.is_some()
                && cell_row == start_row
                && cell.row_span == 1
                && ((start_cut_is_block
                    && end_cut.is_empty()
                    && self
                        .saved_block_reset_opening_frame_height(table, start_row, start_cut, styles)
                        .is_some())
                    || (!start_cut_is_block
                        && start_cut
                            .get(single_row_cut_index(table, cell))
                            .is_some_and(|&start| {
                                let units = self.cell_units(cell, table, styles);
                                let (_, end) = cell_cut_window(
                                    table,
                                    cell,
                                    start_cut_is_block,
                                    is_block_split,
                                    is_split_start_row,
                                    split_start_block,
                                    is_split_end_row,
                                    split_end_block,
                                    start_cut,
                                    end_cut,
                                    None,
                                    start_row,
                                    end_row.saturating_sub(1),
                                );
                                // 종료 컷 목록이 비어 있지 않아도 모든 내용 유닛을 이미 소유하고 선언된 물리 행만 이어질 수 있다.
                                // 이 프레임에서는 남은 내용 전체를 정렬한다. 실제 내용 컷이 있으면 위쪽 원점을 유지해야 한다.
                                // 저장 행 잔여 프레임도 완전한 남은 내용의 정렬 공간을 소유한다.
                                end >= units.len()
                                    && (self.stored_row_frame_owns_complete_tail(table, cell)
                                        || self.row_uses_reflow_physical_frame(table, cell_row)
                                        || (self.profile.get().hwp5_stored_pagination_layout()
                                            && (!self.profile.get().session_edited()
                                                || self
                                                    .stored_full_width_row_declared_height(
                                                        table,
                                                        cell_row,
                                                        styles,
                                                        self.current_body_area.get().3,
                                                    )
                                                    .is_some())
                                            && self.cell_unit_opens_stored_page_frame(
                                                cell, table, styles, start,
                                            ))
                                        || (self.profile.get().hwpx_stored_layout()
                                            && self
                                                .stored_full_width_row_declared_height(
                                                    table,
                                                    cell_row,
                                                    styles,
                                                    self.current_body_area.get().3,
                                                )
                                                .is_some()
                                            && self.cell_unit_opens_stored_page_frame(
                                                cell, table, styles, start,
                                            ))
                                        || self
                                            .stored_first_frame_row_remainder(
                                                table,
                                                start_row,
                                                start_cut,
                                                resolved_row_heights,
                                                styles,
                                            )
                                            .is_some_and(|height| {
                                                start_row_height_override == Some(height)
                                            })
                                        || self.stored_paragraph_allows_orphan_split(
                                            table, cell, &units, start, styles,
                                        ))
                            })));
            // 유효한 저장 앞 프레임과 이어받기 프레임은 원본 정렬을 소유한다.
            // 줄 구성 창과 최종 배치 원점에서 같은 소유 결과를 사용한다.
            // 이어받은 병합 행 블록의 아래 일반 칸도 원본 쪽 재시작에서
            // 남은 줄을 모두 소비하면 현재 물리 상자의 원본 정렬을 보존한다.
            let block_suffix_content_height = (is_continuation
                && start_cut_is_block
                && cell_row > start_row
                && cell.row_span == 1
                && cell_end_row <= render_range_end
                && cell.text_direction == 0)
                .then(|| {
                    let (start, end) = cut_units?;
                    let units = self.cell_units(cell, table, styles);
                    if start == 0
                        || start >= units.len()
                        || end < units.len()
                        || !self.cell_unit_opens_stored_page_frame(cell, table, styles, start)
                    {
                        return None;
                    }
                    self.stored_ordinary_cell_cut_content_height(
                        table,
                        cell,
                        start,
                        units.len(),
                        styles,
                    )
                    .filter(|height| *height + pad_top + pad_bottom <= cell_h)
                })
                .flatten();
            let ordinary_source_frame_owns_alignment = block_suffix_content_height.is_some()
                || cell.row_span == 1
                    && !is_block_split
                    && !start_cut_is_block
                    && (original_restart_alignment_rows.contains(&Some(cell_row))
                        || (end_row_height_override.is_some()
                            && cell_row + 1 == end_row
                            && self.stored_ordinary_row_frame_owns_alignment(
                                table, cell_row, end_cut, styles,
                            ))
                        || (is_continuation
                            && start_row_height_override.is_some()
                            && cell_row == start_row
                            && self.stored_ordinary_row_frame_owns_alignment(
                                table, cell_row, start_cut, styles,
                            )));
            let heading_frame_owns_alignment = end_row_height_override.is_some()
                && cell_row + 1 == end_row
                && self.stored_heading_before_inline_frame_cut(
                    table,
                    cell_row,
                    if cell_row == start_row {
                        start_cut
                    } else {
                        &[]
                    },
                    end_cut,
                    styles,
                );
            // 저장 재시작 컷의 내용 밖 빈 띠도 수용한 마지막 행 상자에 속한다.
            // 그 물리 상자를 읽을 때에는 같은 선택 줄을 원본 정렬로 배치한다.
            // 임의 예산 컷·병합/개체 셀에는 이 소유를 추정하지 않는다.
            let closing_source_frame_owns_alignment = end_row_owns_stored_frame
                && cell.row_span == 1
                && cell_row + 1 == end_row
                && end_row_height_override.is_some();
            let accepted_block_frame_owns_alignment = measured_table.is_some_and(|measured| {
                measured.fragment_block_frames.iter().any(|&(first, end)| {
                    first <= cell_row && cell_row + usize::from(cell.row_span) <= end
                })
            });
            // 스캔과 행 배치가 인증한 일반 행의 독립 최소를 그대로 소비한다.
            // 앞 조각에서 소비한 0 높이 행은 새 정렬 공간이 아니며, 실제 내용 컷이
            // 끝나지 않았거나 뒤의 선 접기가 상자를 바꾸는 경우에는 인증하지 않는다.
            let completed_block_frame_owns_alignment = split_start_block.is_some_and(|block| {
                if !self.stored_plain_text_span_frame(table, cell)
                    || fold_last_row.is_some_and(|row| cell_row <= row && row < cell_end_row)
                {
                    return false;
                }
                let units = self.cell_units(cell, table, styles);
                let (start, end) = cell_cut_window(
                    table,
                    cell,
                    start_cut_is_block,
                    is_block_split,
                    is_split_start_row,
                    split_start_block,
                    is_split_end_row,
                    split_end_block,
                    start_cut,
                    end_cut,
                    Some(units.len()),
                    start_row,
                    end_row.saturating_sub(1),
                );
                let end_units = if split_end_block == Some(block) {
                    end_cut
                } else {
                    &[]
                };
                let mut rows = (cell_row.max(start_row)..cell_end_row.min(end_row))
                    .filter(|&row| row_heights[row] > 0.0)
                    .peekable();
                start > 0
                    && end >= units.len()
                    && rows.peek().is_some()
                    && rows.all(|row| {
                        self.stored_complete_block_row_minimum(
                            table, block, row, start_cut, end_units, styles,
                        )
                        .is_some_and(|minimum| row_heights[row] >= minimum)
                    })
            });
            let computed_frame_owns_alignment = computed_fragment_frame
                && cell.row_span == 1
                && cell_row + 1 == end_row
                && !is_block_split
                && !start_cut_is_block
                && end_row_height_override.is_some();
            let stored_span_frame_owns_alignment = accepted_block_frame_owns_alignment
                || completed_block_frame_owns_alignment
                || stored_restart_span_frame_owns_alignment
                // 실제 선택한 유닛 범위의 정렬 소유는 RowCut/BlockCut 표현과 무관하다.
                // 같은 원본 프레임을 읽는 블록 컷도 줄 선택과 최종 원점에서 이 범위를 공유한다.
                || (is_in_split_row || is_rowbreak_straddle)
                    && cell.row_span > 1
                    && cell.vertical_align != crate::model::table::VerticalAlign::Top
                    && cut_units.is_some_and(|(start, end)| {
                        self.stored_span_cut_owns_alignment(cell, table, styles, start, end)
                            || (start < end
                                && self.current_program_span_owns_alignment(table, cell))
                            || self.stored_plain_spanning_frame_owns_alignment(
                                cell, table, start, end, end_row, styles,
                            )
                            || (start > 0
                                && end >= self.cell_units(cell, table, styles).len()
                                && straddle_page_bands.iter().any(|carry| {
                                    carry.cell_index == cell_idx
                                        && (carry.owns_blank_band || carry.physical_height > 0.0)
                                }))
                    });
            // 하위 원본 행은 끝부분의 빈 띠를 소유한다. 상위 커서는
            // 전체 하위 표를 상위 표의 세로 정렬 띠로 옮기지 않고
            // 그 물리 공간을 전달한다.
            let descendant_owns_closing_band = cell.row_span == 1
                && cell_row + 1 == end_row
                && self
                    .stored_nested_plain_cut_frame_extra(
                        table,
                        cell_row,
                        if cell_row == start_row {
                            start_cut
                        } else {
                            &[]
                        },
                        end_cut,
                        styles,
                    )
                    .is_some();
            let complete_suffix_cut = is_continuation
                && is_split_start_row
                && cell.row_span == 1
                && cell.text_direction == 0
                && {
                    // 남은 내용 전체의 정렬 소유는 컷의 표현 형식과 무관하다.
                    // 실제 줄 선택과 같은 Query로 행/블록 서수를 함께 해석한다.
                    // 이미 소비한 개체나 완결된 현재 개체가 있다는 이유로
                    // 현재 꼬리까지 Top으로 바꾸지 않는다. 부분 유닛 컷과
                    // 하위 행의 닫는 띠 소유는 각각의 기존 계약이 처리한다.
                    let units = self.cell_units(cell, table, styles);
                    let (start, end) = cell_cut_window(
                        table,
                        cell,
                        start_cut_is_block,
                        is_block_split,
                        is_split_start_row,
                        split_start_block,
                        is_split_end_row,
                        split_end_block,
                        start_cut,
                        end_cut,
                        Some(units.len()),
                        start_row,
                        end_row.saturating_sub(1),
                    );
                    start > 0 && end >= units.len()
                };
            let complete_suffix_frame = complete_suffix_cut && start_row_height_override.is_none();
            let stored_before_nested_block_height =
                (is_continuation && !is_block_split && !start_cut_is_block)
                    .then(|| {
                        let (start, end) = cut_units?;
                        self.stored_frame_before_nested_block_content_height(
                            cell, table, styles, start, end,
                        )
                        .filter(|&height| height + pad_top + pad_bottom <= cell_h)
                    })
                    .flatten();
            let stored_nested_block_frame = cut_units.and_then(|(start, end)| {
                let units = self.cell_units(cell, table, styles);
                self.stored_nested_block_cut_frame(cell, table, styles, &units, start, end)
                    .filter(|&(_, height)| height + pad_top + pad_bottom <= cell_h)
            });
            // 저장 원점이 바뀐 연속 조각도 수용한 물리 상자 안에서 정렬한다.
            // 남은 셀의 전체 높이나 이미 지난 저장 원점을 기준으로 삼지 않는다.
            let displaced_cut_content = cut_units
                .filter(|_| {
                    cell.row_span == 1
                        && !is_block_split
                        && !start_cut_is_block
                        && !descendant_owns_closing_band
                })
                .and_then(|(start, end)| {
                    self.displaced_cell_cut_content_height(cell, table, styles, start, end)
                        .or_else(|| {
                            self.opening_height_before_deferred_band(
                                cell,
                                table,
                                styles,
                                (start, end),
                            )
                        })
                });
            let frame_owns_alignment = stored_nested_block_frame.is_some()
                || displaced_cut_content.is_some()
                || !descendant_owns_closing_band
                    && (ordinary_source_frame_owns_alignment
                        || stored_before_nested_block_height.is_some()
                        || stored_mixed_opening_frame.is_some()
                        || closing_source_frame_owns_alignment
                        || computed_frame_owns_alignment
                        || complete_suffix_frame
                        || heading_frame_owns_alignment
                        || self
                            .stored_nested_text_frame_for_cut(
                                table,
                                start_cut,
                                end_cut,
                                start_cut_is_block,
                                is_block_split,
                            )
                            .is_some()
                        || full_width_row_frame_owns_alignment
                        || plain_cut_frame_owns_alignment
                        || nested_single_cell_frame_owns_alignment
                        || cut_frame_owns_alignment
                        || stored_span_frame_owns_alignment
                        || original_restart_span_owns_alignment);
            let saved_frame_needs_alignment =
                (align_saved_opening_frame && cell_row + 1 == end_row || frame_owns_alignment)
                    && cell.vertical_align != crate::model::table::VerticalAlign::Top;
            let mixed_opening_frame = cut_units
                .and_then(|(start, end)| {
                    self.stored_mixed_opening_frame(table, cell, styles, start, end)
                })
                .filter(|frame| frame.physical_height == cell_h);
            let declared_opening_content_height = (!is_continuation)
                .then(|| self.declared_nested_opening_cut_height(table, start_cut, end_cut, styles))
                .flatten()
                .map(|frame| frame - pad_top - pad_bottom);
            // 선언된 첫 쪽과 현재 수용 상자가 같은 프레임이면 내용 높이와
            // 원본 정렬도 그 결과가 소유한다. Top 전용 창으로 다시 판정하지 않는다.
            let declared_opening_frame_owns_alignment = declared_opening_content_height
                .is_some_and(|height| {
                    (height + pad_top + pad_bottom - cell_h).abs() <= hwpunit_to_px(2, self.dpi)
                });
            // 실제 그림 앵커 컷을 예약한 첫 행 상자만 선택한 앞 내용의 정렬을 소유한다.
            // 뒤 그림까지 포함한 전체 셀 높이 또는 Top 강제로 다시 해석하지 않는다.
            let atomic_opening_alignment_height = (!is_block_split
                && !start_cut_is_block
                && !(is_continuation && cell_row == start_row)
                && cell_row + 1 == end_row
                && cut_units.is_some_and(|(start, end)| start == 0 && end > 0)
                && end_row_height_override.is_some())
            .then(|| {
                self.row_declared_first_frame(
                    table,
                    cell_row,
                    resolved_row_heights[cell_row],
                    end_cut,
                    styles,
                )
                .filter(|frame| cell_h <= frame.height + 0.5)
                .and_then(|frame| frame.cell_alignment_height(cell_idx))
            })
            .flatten();
            let atomic_opening_frame_owns_alignment = atomic_opening_alignment_height.is_some();
            let composition_window = if saved_frame_needs_alignment
                || mixed_opening_frame.is_some()
                || declared_opening_frame_owns_alignment
                || atomic_opening_frame_owns_alignment
            {
                None
            } else if let Some(p) = probe.filter(|p| p.windowed) {
                Some(p.window_paras)
            } else if probe.is_none()
                && cell.text_direction == 0
                && cell.paragraphs.iter().any(|p| p.line_segs.len() >= 2)
            {
                match self.partial_table_cell_probe_plan(
                    table,
                    cell,
                    start_row,
                    end_row,
                    start_cut,
                    end_cut,
                    is_block_split,
                    start_cut_is_block,
                    styles,
                    0,
                ) {
                    ProbeCutPlan::Cut {
                        window_paras,
                        split_proven: true,
                        ..
                    } => Some(window_paras),
                    _ => None,
                }
            } else {
                None
            };
            let windowed_composition = composition_window.is_some();
            let mut composed_store: CellComposedStore;
            if windowed_composition {
                // shrink 생략 근거: 프로브 사전 게이트가 line_segs>=2 문단 존재를
                // 증명했고, shrunk_cell_horizontal_padding 은 그 경우 composed 를
                // 읽지 않고 패딩을 그대로 반환한다 (조기 탈출과 동일 결과).
                composed_store = CellComposedStore::Lazy(vec![None; cell.paragraphs.len()]);
            } else {
                // 셀 내 문단 구성
                let mut composed_paras: Vec<_> = cell
                    .paragraphs
                    .iter()
                    .map(|p| crate::renderer::composer::compose_paragraph_in_context(p, styles))
                    .collect();

                // [#7080] **쪽 경계에 걸친 칸은 여백을 보존한다.**
                //
                // 이 경로의 `cell_h` 는 칸 전체 높이가 아니라 **이 조각의 높이**다. 그래서
                // #7413 의 높이 판정("줄바꿈한 결과가 칸 높이를 넘는가")에 조각 높이가
                // 들어가면, 쪽을 넘는 긴 칸은 어느 조각에서도 줄바꿈 결과가 그 조각 높이를
                // 넘으므로 **늘 "넘친다"** 로 판정돼 여백이 1px 까지 깎인다(80168 75쪽:
                // 23734 → 23866). 반면 컷을 정하는 측정(`cell_units_uncached`)은 원 패딩으로
                // 재므로 측정과 배치가 서로 다른 폭을 쓴다(AGENTS.md "측정과 배치의 공통 결과").
                //
                // 조각 높이로는 이 판정을 할 수 없으니 여기서는 깎지 않는다. 칸 전체 높이를
                // 아는 경로(`table_layout.rs`·`table_cell_content.rs`)의 판정은 그대로다.
                let fragment_cell =
                    is_in_split_row || straddles_fragment_start || straddles_fragment_end;

                // 텍스트 오버플로우 시 좌우 패딩 축소
                let (new_pl, new_pr) = self.shrink_cell_padding_for_overflow(
                    pad_left,
                    pad_right,
                    cell_w,
                    (cell_h - pad_top - pad_bottom).max(0.0),
                    &composed_paras,
                    &cell.paragraphs,
                    styles,
                    cell.apply_inner_margin || fragment_cell,
                    cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                );
                pad_left = new_pl;
                pad_right = new_pr;

                let inner_width_for_recompose = crate::renderer::composer::cell_inner_text_width(
                    frame_cell_w,
                    pad_left,
                    pad_right,
                    self.dpi,
                );
                // [Task #671] line_segs 비어 있는 셀 paragraph 의 단일 ComposedLine 압축
                // 결과를 셀 가용 너비 (inner_width) 에 맞춰 다중 ComposedLine 으로 재분할.
                for (cpi, para) in cell.paragraphs.iter().enumerate() {
                    if let Some(comp) = composed_paras.get_mut(cpi) {
                        *comp = self.compose_cell_unit_paragraph(
                            para,
                            cell.text_direction,
                            cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                            inner_width_for_recompose,
                            styles,
                        );
                    }
                }
                composed_store = CellComposedStore::Eager(composed_paras);
            }

            let inner_x = cell_x + pad_left;
            let inner_width = crate::renderer::composer::cell_inner_text_width(
                frame_cell_w,
                pad_left,
                pad_right,
                self.dpi,
            );
            // [#7063 레인②] 테두리 상자는 `cell_h`(쪽이 정한 높이)를 쓰지만, 내용이 쓸 높이는
            // 예산이 자른 값이다. 첫 행을 쪽 상자로 고정한 조각에서만 둘이 갈린다.
            let content_cell_h = match budget_row_height_0 {
                Some(budget) if cell_row == 0 && cell.row_span == 1 => budget,
                _ => match pinned_end_row {
                    Some((row, budget)) if cell_row == row && cell.row_span == 1 => budget,
                    _ => cell_h,
                },
            };
            let inner_height = (content_cell_h - pad_top - pad_bottom).max(0.0);

            let continued_square_picture = cut_units.and_then(|(start, end)| {
                self.stored_continued_square_picture_cut(cell, table, styles, start, end)
            });
            let reflow_content_height = cut_units.and_then(|(start, end)| {
                self.reflow_partial_cell_content_height(cell, table, start, end, styles)
            });
            let atomic_suffix_content_height = complete_suffix_frame
                .then(|| {
                    cut_units.and_then(|(start, end)| {
                        self.stored_atomic_picture_suffix_content_height(
                            cell, table, styles, start, end,
                        )
                    })
                })
                .flatten();
            if reflow_content_height.is_some() {
                if let RenderNodeType::TableCell(meta) = &mut cell_node.node_type {
                    // 자식의 가시 폭은 부모의 물리 괘선 폭을 늘리지 않는다.
                    // 자식 선언 폭은 유지하되 부모가 소유한 셀 경계에서 표시를 제한한다.
                    meta.closed_reflow_frame = true;
                    meta.clip = true;
                }
            }
            let line_ranges: Option<Vec<(usize, usize)>> = cut_units
                .map(|(su, eu)| self.cell_line_ranges_from_cut(cell, table, styles, su, eu));
            let authenticated_hwpx_frame =
                self.direct_hwpx_cell_preserves_stored_frame(cell, table);
            // 빈 저장 줄의 높이를 배치에서 재추측하지 않는다. 현재 컷이 소유한
            // 같은 CellUnit의 물리 전진량을 소비하며, 다른 조각의 빈 줄은 제외한다.
            let stored_empty_line_advances = if authenticated_hwpx_frame {
                self.stored_empty_line_advances_for_cut(cell, table, styles, cut_units)
            } else {
                vec![None; cell.paragraphs.len()]
            };
            // #7032: 빈 문자열의 줄 구성은 의도적으로 줄을 생성하지 않는다.
            // 기존 빈 문단 적용 조건과 유닛 원장을 유지하며, 이 경로에서
            // 컷 정책이나 공통 줄 구성기를 변경하지 않는다.
            let empty_paragraphs: Vec<bool> = cell
                .paragraphs
                .iter()
                .enumerate()
                .map(|(index, para)| {
                    cell.text_direction == 0
                        && !self.profile.get().hwp3_layout()
                        && para.text.is_empty()
                        && (stored_empty_line_advances[index].is_some()
                            || super::paragraph_layout::empty_no_lineseg_paragraph_metrics(
                                para,
                                styles,
                                styles.para_styles.get(para.para_shape_id as usize),
                                false,
                                self.dpi,
                            )
                            .is_some())
                })
                .collect();
            let empty_owners = cut_units
                .filter(|_| empty_paragraphs.iter().any(|&empty| empty))
                .map(|(su, eu)| self.cell_cut_empty_paragraph_owners(cell, table, styles, su, eu));
            // 글자 없이 비글자처럼 취급 개체만 든 빈 문단은 빈 줄을 소유하지 않아도 이
            // 조각에 그 개체 유닛이 있으면 이 조각이 문단을 소유한다. 빈 줄 소유만 보면
            // 개체가 어느 조각에서도 그려지지 않고(행이 쪽을 넘어 나뉘거나 여러 행을
            // 차지하는 칸), 소유하지 않은 채 그리면 칸 내용 높이·정렬에서 빠진다.
            let control_owned_empty_paragraph = |pi: usize| {
                empty_paragraphs[pi]
                    && !empty_owners.as_ref().is_none_or(|owners| owners[pi])
                    && cut_units.is_some_and(|(su, eu)| {
                        self.cell_cut_contains_non_inline_control_units(
                            cell, table, styles, su, eu, pi,
                        )
                    })
            };
            // 병합 칸은 쪽 경계에 걸리지 않아도 칸 전체를 덮는 컷을 받는다. 그 컷은 칸을
            // 나누지 않으므로, 저장 줄 없이 도형만 든 문단도 이 조각이 소유한다. 글앞/글뒤
            // 도형만 든 문단은 빈 줄로 분류되는데 컷의 빈 줄 소유는 개체 문단을 세지 않아,
            // 그 문단이 건너뛰어져 도형이 어느 조각에도 나오지 않고 가운데 정렬 내용 높이에서도
            // 빠졌다.
            let unstored_shape_paragraph = |para: &crate::model::paragraph::Paragraph| {
                para.line_segs.is_empty()
                    && para.controls.iter().any(|c| matches!(c, Control::Shape(_)))
            };
            let whole_cell_cut = cut_units.is_some_and(|(su, eu)| {
                su == 0 && eu >= self.cell_units(cell, table, styles).len()
            });
            let whole_cell_shape_paragraph = |pi: usize| {
                empty_paragraphs[pi]
                    && whole_cell_cut
                    && unstored_shape_paragraph(&cell.paragraphs[pi])
            };
            // 칸보다 긴 글 앞/뒤 중첩 표의 이어지는 행 유닛을 가진 조각은 빈 호스트 줄이
            // 없어도 그 문단을 소유해, 중첩 표를 그 행부터 이어 그린다.
            let overlay_rows_continue = |pi: usize| {
                let para = &cell.paragraphs[pi];
                !para.controls.is_empty()
                    && para.controls.iter().all(|control| {
                        matches!(control, Control::Table(child)
                            if self.nested_table_takes_no_flow(cell, pi, child))
                    })
                    && cut_units.is_some_and(|(su, eu)| {
                        self.nested_row_range_from_cut_units(cell, table, styles, su, eu, pi)
                            .is_some()
                    })
            };
            let owns_empty_paragraph = |pi: usize| {
                empty_paragraphs[pi]
                    && (empty_owners.as_ref().is_none_or(|owners| owners[pi])
                        || control_owned_empty_paragraph(pi)
                        || whole_cell_shape_paragraph(pi)
                        || overlay_rows_continue(pi))
            };
            // 개체로 소유한 빈 문단의 정렬 높이는 빈 줄과 개체 띠 중 큰 쪽이다.
            // 개체는 문단 원점에 오프셋으로 놓이고 빈 줄과 같은 띠를 차지한다.
            // 칸 전체 컷이 소유한 도형 문단도 같다 — 빈 줄만 세면 가운데 정렬 칸에서
            // 도형이 칸 높이의 절반쯤 아래로 밀린다.
            let control_owned_empty_paragraph_height = |pi: usize, lines_h: f64| {
                if control_owned_empty_paragraph(pi) || whole_cell_shape_paragraph(pi) {
                    lines_h.max(self.calc_cell_wrap_objects_bottom_height(
                        std::slice::from_ref(&cell.paragraphs[pi]),
                        styles,
                    ))
                } else {
                    lines_h
                }
            };
            // 셀 내 텍스트 높이 (분할 행이면 줄 범위 내만 계산)
            // spacing_before: 셀 첫 문단 제외, spacing_after: 셀 마지막 문단 제외
            let split_para_count = cell.paragraphs.len();
            // 정렬할 내용의 끝은 원본 셀의 끝이 아니라 현재 조각의 마지막 가시 줄이다.
            // 뒤 조각으로 넘어가는 줄간격은 물리 높이에는 남아도 가시 내용 높이가 아니다.
            let last_visible_line = line_ranges.as_ref().and_then(|ranges| {
                ranges
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(pi, &(start, end))| {
                        (start < end).then_some((pi, end.saturating_sub(1)))
                    })
            });
            let stored_picture_cut_frame = self
                .stored_picture_cut_frame(cell, table, styles, cut_units)
                .filter(|frame| {
                    let partial = cut_units.is_some_and(|(start, end)| {
                        start > 0 || end < self.cell_units(cell, table, styles).len()
                    });
                    let block = split_end_block.or(split_start_block);
                    let owns_physical_rows = measured_table.is_some()
                        && block.is_some_and(|block| {
                            let start = if split_start_block == Some(block) {
                                start_cut
                            } else {
                                &[]
                            };
                            let end = if split_end_block == Some(block) {
                                end_cut
                            } else {
                                &[]
                            };
                            let first_row = cell_row.max(start_row);
                            let last_row = (cell_row + usize::from(cell.row_span)).min(end_row);
                            // 이어받은 블록은 이미 소비한 앞 행을 0 높이로 남긴다.
                            // 그 행에는 이번 조각의 공간 소유를 다시 요구하지 않는다.
                            let mut physical_rows = (first_row..last_row)
                                .filter(|&row| row_heights[row] > 0.0)
                                .peekable();
                            physical_rows.peek().is_some()
                                && physical_rows.all(|row| {
                                    self.row_block_cut_uses_measured_height(
                                        table, block, row, start, end, styles,
                                    )
                                })
                        });
                    // 새 수용 장부의 완전 블록 표시와 구분한다. 부분 그림 컷은
                    // 예약·행 배치에 쓴 같은 물리 행 질의가 증명하는 띠만 소유한다.
                    !partial
                        || (frame.content_height <= inner_height + self.dpi / 7200.0
                            && owns_physical_rows)
                });
            // [#4149] windowed 프로브: 아래에서 effective_align 이 Top 으로 확정되므로
            // (cell_was_split=true 사전 증명) total_content_height 는 미사용 — 0 고정.
            let total_content_height = if windowed_composition {
                0.0
            } else if let Some(frame) = &stored_picture_cut_frame {
                frame.content_height
            } else if let Some(height) = atomic_suffix_content_height {
                height
            } else if let Some(ref ranges) = line_ranges {
                let mut total = 0.0;
                for (pi, ((comp, para), &(start, end))) in composed_store
                    .eager_slice()
                    .iter()
                    .zip(cell.paragraphs.iter())
                    .zip(ranges.iter())
                    .enumerate()
                {
                    let para_style = styles.para_styles.get(para.para_shape_id as usize);
                    let is_last_para = last_visible_line.is_some_and(|(last_pi, _)| pi == last_pi);
                    if empty_paragraphs[pi] {
                        if owns_empty_paragraph(pi) {
                            total += control_owned_empty_paragraph_height(
                                pi,
                                self.calc_para_lines_height(
                                    &comp.lines,
                                    para,
                                    false,
                                    false,
                                    pi,
                                    split_para_count,
                                    para_style,
                                    styles,
                                    Some(inner_width),
                                ),
                            );
                        }
                        continue;
                    }
                    // 첫 저장 문단의 물리 앞 띠도 같은 선택 줄의 점유에 포함한다.
                    if start == 0 && end > 0 {
                        let spacing_before = para_style.map(|s| s.spacing_before).unwrap_or(0.0);
                        total += crate::renderer::cell_paragraph_spacing::paragraph_before(
                            para,
                            pi,
                            spacing_before,
                            self.dpi,
                        )
                        .occupied_before();
                    }
                    let line_count = comp.lines.len();
                    for li in start..end {
                        // CellUnit은 좌우 조각의 마지막 seg에서만 한 물리 줄을
                        // 전진한다. 정렬 높이도 같은 저장 줄 소속을 소비한다.
                        if line_count == para.line_segs.len()
                            && li + 1 < end
                            && crate::renderer::height_measurer::stored_seg_is_row_fragment(
                                para,
                                li + 1,
                            )
                        {
                            continue;
                        }
                        if li < line_count {
                            let line = &comp.lines[li];
                            let h = hwpunit_to_px(line.line_height, self.dpi);
                            let is_cell_last_line = last_visible_line == Some((pi, li));
                            if !is_cell_last_line {
                                total += h + hwpunit_to_px(line.line_spacing, self.dpi);
                            } else {
                                total += h;
                            }
                        }
                    }
                    // spacing_after: 셀 마지막 문단 제외
                    if end == comp.lines.len() && end > start && !is_last_para {
                        let spacing_after = para_style.map(|s| s.spacing_after).unwrap_or(0.0);
                        total += spacing_after;
                    }
                    if start < end {
                        total +=
                            self.paragraph_cell_non_inline_controls_flow_height(&para.controls);
                    }
                }
                // 문단 줄 범위는 mixed 자식 표의 유닛을 표현하지 않는다.
                // 예약한 같은 컷의 내용 높이를 세로 정렬에서도 소비해야 온전한
                // 중첩 셀이 텍스트 줄 높이만으로 가운데/아래로 밀리지 않는다.
                let nested_cut_height = cut_units
                    .map(|(start, end)| {
                        self.nested_cell_cut_content_height(cell, table, styles, start, end)
                    })
                    .unwrap_or(0.0);
                total.max(nested_cut_height)
            } else {
                // 글자처럼 취급 개체 중 가장 큰 것. 글자 없는 문단은 담을 줄이 없어 composed
                // 높이가 placeholder 뿐이라 이 값이 그 문단의 실제 줄 높이다 — 빼면
                // `valign=Center` 가 개체 **상단**을 칸 중앙에 놓아 아래 칸을 침범한다(#7182).
                // 글자가 있는 문단은 줄 높이가 개체를 이미 담으므로 max 로 얹어도 변하지
                // 않는다. 일반 표 경로(`table_layout`)의 `max_inline_height` 와 같은 계약.
                let max_inline_h = cell
                    .paragraphs
                    .iter()
                    .flat_map(|p| p.controls.iter())
                    .filter_map(|c| match c {
                        Control::Picture(p) if p.common.treat_as_char => {
                            Some(p.common.height as i32)
                        }
                        Control::Shape(s) if s.common().treat_as_char => {
                            Some(crate::renderer::composer::inline_shape_occupied_size_hu(s).1)
                        }
                        _ => None,
                    })
                    .map(|h| hwpunit_to_px(h, self.dpi))
                    .fold(0.0f64, f64::max);
                // 중첩 표가 있는 셀: LINE_SEG.line_height에 중첩 표 높이가 미포함되므로
                // vpos 기반으로 전체 콘텐츠 높이를 계산
                let has_nested = cell
                    .paragraphs
                    .iter()
                    .any(|p| p.controls.iter().any(|c| matches!(c, Control::Table(_))));
                if has_nested {
                    let unit_content_h = self
                        .cell_units_content_height(cell, table, styles)
                        .max(self.cell_overlay_table_reach(cell, table, styles));
                    let last_seg_end: i32 = cell
                        .paragraphs
                        .iter()
                        .flat_map(|p| p.line_segs.last())
                        .map(|s| s.vertical_pos + s.line_height)
                        .max()
                        .unwrap_or(0);
                    let vpos_h = hwpunit_to_px(last_seg_end, self.dpi);
                    let line_h = self.calc_composed_paras_content_height(
                        composed_store.eager_slice(),
                        &cell.paragraphs,
                        styles,
                        Some(inner_width),
                    );
                    let nested_bottom = self.calc_nested_controls_bottom_height(
                        table,
                        composed_store.eager_slice(),
                        &cell.paragraphs,
                        styles,
                        Some(inner_width),
                    );
                    vpos_h
                        .max(line_h)
                        .max(nested_bottom)
                        .max(unit_content_h)
                        .max(max_inline_h)
                        .max(self.calc_non_inline_controls_flow_height(&cell.paragraphs))
                        .max(self.calc_cell_wrap_objects_bottom_height(&cell.paragraphs, styles))
                } else {
                    self.calc_composed_paras_content_height(
                        composed_store.eager_slice(),
                        &cell.paragraphs,
                        styles,
                        Some(inner_width),
                    )
                    .max(max_inline_h)
                    .max(self.calc_non_inline_controls_flow_height(&cell.paragraphs))
                    .max(self.calc_cell_wrap_objects_bottom_height(&cell.paragraphs, styles))
                }
            };

            // 수직 정렬
            use crate::model::table::VerticalAlign;
            // [Task #697 후속] 분할 행이라도 이 셀의 line_ranges 가 셀의 모든 paragraph line 을
            // 그대로 visible 처리한다면 (= 실제 split 적용 안 받은 cell, 예: inner-table-01.hwp
            // cell[10] '사업개요' 라벨) 원본 cell.vertical_align 을 사용한다. split 적용으로
            // line 일부가 잘린 cell 만 Top 강제.
            let cell_was_split = if windowed_composition {
                // [#4149] windowed 프로브 사전 게이트가 증명한 값 (s>0 문단 존재 또는
                // 창 밖 미가시 문단의 compose 줄 수 ≥ 1) — 전량 판정과 동치.
                true
            } else {
                cut_units.is_some_and(|(start_unit, end_unit)| {
                    let unit_len = self.cell_units(cell, table, styles).len();
                    start_unit > 0 || end_unit < unit_len
                }) || line_ranges.as_ref().is_some_and(|ranges| {
                    ranges.iter().enumerate().any(|(i, &(s, e))| {
                        if empty_paragraphs[i] {
                            return !owns_empty_paragraph(i);
                        }
                        let total = composed_store
                            .eager_slice()
                            .get(i)
                            .map(|c| c.lines.len())
                            .unwrap_or(0);
                        s != 0 || e != total
                    })
                })
            };
            // [#4042] 쪽 경계로 실제 잘리는 셀은 세로 가운데/아래 정렬이 성립하지 않는다.
            // 한컴 조판 규칙: 용지 시작 y 에서 아래로 흐르며 쪽 경계에 닿으면 자른다 —
            // 가시 슬라이스(inner_height)보다 콘텐츠가 큰 셀은 위에서부터 흘러야 하며,
            // 가운데 정렬은 다음 쪽으로 넘어갈 콘텐츠까지 세어 가시 조각을 셀 중앙으로
            // 밀어버린다. `cell_was_split`(문단 줄 컷)은 문단 줄은 온전하되 중첩 표 유닛이
            // 슬라이스를 넘어 잘리는 셀(42065 Row2: 셀 안 두 표가 쪽을 넘김)을 놓친다.
            // 그래서 전체 콘텐츠 높이(중첩 표 포함, cell_units 캐시 재사용 → O(1))가
            // 가시 슬라이스를 넘는지 직접 본다. 넘으면 이 조각은 컷 대상이므로 Top 앵커.
            // 넘지 않는 셀(예: #697 세로 병합 라벨)은 종전대로 valign 을 존중한다.
            // 다중열(col_count>1) 중첩 표를 담은 셀만 대상. 단일 1×1 중첩 표는 그
            // fragment 를 셀 중앙에 두는 것이 한컴 정답(#2195/#4058 76076, issue_2308 핀)
            // 이고, cell_units_content_height 는 1×1 표의 full 높이를 세어 슬라이스를
            // 넘는 것처럼 오판(false positive)하므로 제외한다. 42065 Row2 처럼 여러
            // 다중열 표가 쪽을 넘겨 흐르는 셀만 Top 앵커가 필요하다.
            let has_multicol_nested = cell.paragraphs.iter().any(|p| {
                p.controls
                    .iter()
                    .any(|c| matches!(c, Control::Table(t) if t.col_count > 1))
            });
            let cell_content_cut_by_slice = has_multicol_nested
                && self.cell_units_content_height(cell, table, styles) > inner_height + 0.5;
            // 첫 조각 상자(개체 높이)가 저장 되감김 앞 내용보다 크면 한/글은 칸 정렬을 그 상자
            // 안에서 적용한다(07362 174쪽: 개체 12204HU, 되감김 앞 내용 10310HU, valign=Center
            // → 내용이 상자 위에서 여분의 절반 12.6px 아래). 내용이 상자를 꽉 채우면 Top 과 같다.
            let slack_opening_content = (!is_continuation
                && cell_row == 0
                && cut_units.is_some_and(|(start, _)| start == 0))
            .then(|| {
                let (_, end) = cut_units?;
                let (reset, content_hu) = self.stored_slack_opening_frame(table)?;
                let units = self.cell_units(cell, table, styles);
                (units.get(end).is_some_and(|unit| unit.para_idx == reset)
                    && end
                        .checked_sub(1)
                        .and_then(|i| units.get(i))
                        .is_some_and(|unit| unit.para_idx < reset)
                    && (hwpunit_to_px(table.common.height as i32, self.dpi) - cell_h).abs()
                        <= hwpunit_to_px(2, self.dpi))
                .then(|| hwpunit_to_px(content_hu, self.dpi))
            })
            .flatten();
            // 같은 규칙은 여러 칸 표의 칸에도 적용된다. 칸의 컷이 첫 유닛에서 시작해 저장
            // 되감김 바로 앞에서 끝나면 이 조각은 한/글이 그 칸의 첫 쪽에 배치한 내용이고,
            // 칸 정렬은 이 조각의 띠 안에서 그 내용으로 적용된다(#10235 24쪽: 행 2~3 병합
            // 칸, 되감김 앞 내용 13564HU, 띠 206.2px, valign=Center → 내용이 띠 위에서
            // 여분의 절반 아래). 띠보다 큰 내용은 가운데 정렬 여분이 0 이라 위 정렬과 같다.
            let slack_opening_content = slack_opening_content.or_else(|| {
                let (start, end) = cut_units?;
                if start != 0 || end == 0 {
                    return None;
                }
                let (reset, content_hu) = self.stored_cell_rewind_opening_content(table, cell)?;
                let units = self.cell_units(cell, table, styles);
                (units.get(end).is_some_and(|unit| unit.para_idx == reset)
                    && units.get(end - 1).is_some_and(|unit| unit.para_idx < reset))
                .then(|| hwpunit_to_px(content_hu, self.dpi))
            });
            // 부모가 비끝 자식 행에 수용한 물리 띠에서 실제 선택한 글줄만
            // 세로 정렬한다. 이어받은 첫 행은 별도의 시작 컷을 유지한다.
            let slack_opening_content = slack_opening_content.or_else(|| {
                let (start, end) = cut_units?;
                if enclosing_cell_ctx.is_none()
                    || end_row_height_override.is_none()
                    || start != 0
                    || end == 0
                    || cell.row_span != 1
                    || cell_row + 1 != end_row
                    || is_block_split
                    || table.common.treat_as_char
                    || !matches!(
                        table.common.text_wrap,
                        crate::model::shape::TextWrap::TopAndBottom
                            | crate::model::shape::TextWrap::Square
                    )
                    || !self.row_uses_reflow_physical_frame(table, cell_row)
                    || !self.cell_has_plain_line_units(cell, table, styles)
                {
                    return None;
                }
                Some(
                    self.cell_cut_visible_height(cell, table, styles, start, end)
                        - pad_top
                        - pad_bottom,
                )
            });
            let effective_align = if slack_opening_content.is_some() {
                cell.vertical_align
            } else if descendant_owns_closing_band && stored_nested_block_frame.is_none() {
                VerticalAlign::Top
            } else if stored_picture_cut_frame.is_some() {
                // 수용한 물리 띠 안에서 이번 컷의 그림과 소유 줄만 정렬한다.
                cell.vertical_align
            } else if frame_owns_alignment
                || mixed_opening_frame.is_some()
                || declared_opening_frame_owns_alignment
                || atomic_opening_frame_owns_alignment
            {
                // 앞 조각의 빈 공간을 보존한 물리 상자는 이 조각 내용으로 정렬한다.
                cell.vertical_align
            } else if center_saved_spanning_cell == Some(cell_idx) {
                VerticalAlign::Center
            } else if align_saved_opening_frame
                && cell_row + 1 == end_row
                && !cell_content_cut_by_slice
            {
                // 이 유한한 저장 프레임은 선택한 앞 조각만 소유한다.
                // 원래 정렬은 남은 꼬리가 아니라 line_ranges를 사용한다.
                cell.vertical_align
            } else if (is_in_split_row || is_rowbreak_straddle)
                && (cell_was_split || cell_content_cut_by_slice)
            {
                VerticalAlign::Top
            } else {
                cell.vertical_align
            };
            // 온전한 셀은 그림 띠와 빈 마지막 줄의 닫힌 원본 프레임을 함께 소비한다.
            // 실제 내용 컷은 그 조각의 기존 유닛 소유를 유지한다.
            let stored_empty_picture_frame = (!cell_was_split
                && !is_rowbreak_straddle
                && stored_picture_cut_frame.is_none())
            .then(|| self.stored_empty_picture_cell_frame(cell, table, styles))
            .flatten()
            .filter(|frame| hwpunit_to_px(frame.content_height_hu, self.dpi) <= inner_height + 0.5);
            // 온전한 무저장줄 인라인 그림 셀의 정렬에는 그림 사이 줄 전진도
            // 포함한다. 실제 컷을 소비하는 칸은 기존 조각의 소유 높이를 유지한다.
            let reflow_picture_content_height = (!cell_was_split
                && !is_rowbreak_straddle
                && !cell_content_cut_by_slice
                && cut_units.is_none()
                && cell.paragraphs.iter().all(|para| {
                    para.text.is_empty()
                        && crate::renderer::para_has_no_stored_line_segs(para)
                        && !para.controls.is_empty()
                        && para.controls.iter().all(|control| {
                            matches!(control, Control::Picture(pic) if pic.common.treat_as_char)
                        })
                }))
            .then(|| {
                crate::renderer::float_placement::reflow_picture_cell_frame(
                    cell,
                    inner_width,
                    styles,
                    self.dpi,
                )
            })
            .flatten()
            .map(|frame| frame.content_height);
            // 닫는 저장 빈 줄과 자식은 수용한 조각의 같은 세로 상자에 속한다.
            // 정렬에서 빈 줄을 빼면 가운데/아래 정렬이 먼저 그린 자식까지 민다.
            let stored_closing_content_height = stored_wrapper_closing_height
                .map(|height| (height - pad_top - pad_bottom).max(0.0));
            let total_content_height = stored_closing_content_height
                .or(displaced_cut_content)
                .or(declared_opening_content_height
                    .filter(|_| declared_opening_frame_owns_alignment))
                .or_else(|| {
                    stored_empty_picture_frame
                        .map(|frame| hwpunit_to_px(frame.content_height_hu, self.dpi))
                })
                .or(reflow_picture_content_height)
                .or(reflow_content_height)
                .unwrap_or(total_content_height);
            // [#3820 Stage 78] RowBreak 마지막 physical tail은 paginator가 정한
            // 정확한 높이(override)를 사용한다. 저장 LINE_SEG가 glyph em보다 작은
            // 경우, 그 raw 줄높이만으로 Center를 계산하면 한 줄짜리 텍스트가 tail의
            // 지나치게 아래로 내려간다. 실제 paint glyph가 차지하는 em은 Center
            // 정렬의 최소 콘텐츠 높이여야 한다. 이 보정은 end-tail을 실제로 소유한
            // 셀에만 적용해 일반 저장 줄높이/행 높이 해석에는 영향을 주지 않는다.
            // 첫 저장 띠의 소유를 예약에 사용한 문단 메트릭에서 그대로 읽는다.
            let first_source_lead = cell.paragraphs.first().map_or(0.0, |para| {
                let owns_first_line = line_ranges.as_ref().is_none_or(|ranges| {
                    ranges
                        .first()
                        .is_some_and(|&(start, end)| start == 0 && end > 0)
                });
                if !owns_first_line
                    || !cut_units.is_none_or(|(start, _)| start == 0)
                    || !crate::renderer::cell_paragraph_has_only_text_metadata(para)
                    || para.stored_text_partition_is_dirty()
                    || self
                        .render_normalization
                        .borrow()
                        .cell_frame_reflowed(table, cell)
                    || !para.line_segs.first().is_some_and(|line| {
                        line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                            == 0
                    })
                {
                    return 0.0;
                }
                crate::renderer::cell_paragraph_spacing::paragraph_before(
                    para,
                    0,
                    styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map_or(0.0, |style| style.spacing_before),
                    self.dpi,
                )
                .stored_lead
            });
            let owns_end_tail = end_row_height_override.is_some()
                && end_row.checked_sub(1).is_some_and(|last_row| {
                    cell_row <= last_row && last_row < cell_row + cell.row_span as usize
                });
            let selected_frame_owns_alignment = closing_source_frame_owns_alignment
                || computed_frame_owns_alignment
                || full_width_row_frame_owns_alignment;
            let declared_opening_content_height = (!is_continuation)
                .then(|| self.declared_nested_opening_cut_height(table, start_cut, end_cut, styles))
                .flatten()
                .map(|frame| frame - pad_top - pad_bottom);
            let stored_page_content_height = cut_units.and_then(|(start, end)| {
                self.stored_cell_cut_alignment_height(cell, table, styles, start, end)
            });
            let terminal_blank_content_height = closing_source_frame_owns_alignment
                .then(|| {
                    let (start, end) = cut_units?;
                    if end < self.cell_units(cell, table, styles).len() {
                        return None;
                    }
                    let content = hwpunit_to_px(
                        self.stored_terminal_blank_cell_content_hu(table, start, styles)?,
                        self.dpi,
                    );
                    let physical = end_row_height_override?;
                    ((content + pad_top + pad_bottom - physical).abs()
                        <= hwpunit_to_px(1, self.dpi))
                    .then_some(content)
                })
                .flatten();
            let captioned_opening_content = (!is_continuation && !is_block_split)
                .then(|| {
                    self.saved_captioned_opening_alignment_height(
                        table, cell_row, start_cut, end_cut, styles,
                    )
                })
                .flatten();
            let centered_content_height = if let Some(height) = captioned_opening_content
                .or(block_suffix_content_height)
                .or(slack_opening_content)
                .or(displaced_cut_content)
            {
                height
            } else if let Some(height) =
                terminal_blank_content_height.or(stored_closing_content_height)
            {
                height
            } else if let Some(height) =
                atomic_opening_alignment_height.or(stored_before_nested_block_height)
            {
                height
            } else if let Some(frame) = &stored_picture_cut_frame {
                frame.content_height
            } else if let Some(height) = atomic_suffix_content_height {
                height
            } else if let Some(frame) = mixed_opening_frame {
                // 예약한 상자와 같은 source host/child의 닫힌 점유 끝을 정렬한다.
                frame.content_height
            } else if let Some(height) = reflow_content_height {
                height
            } else if let Some(frame) = &stored_mixed_opening_frame {
                frame.content_height
            } else if let Some(height) = declared_opening_content_height {
                // 인증한 프레임은 원본 잉크 경계에서 끝난다. 첫 빈 띠와 문단 사이 빈 띠도
                // 내용에 속하며, 보이는 줄 전진량만 합산할 때 빠져도 소유를 보존한다.
                // 첫 조각이 저장 글줄 하나만 품고 다음 문단이 0에서 재시작하면
                // 그 줄 뒤의 남는 띠는 가운데 정렬에 배분한다. 심결제도 108쪽:
                // (1948 - 위아래 패딩 282 - 줄 높이 1000) / 2 = 333HU.
                if declared_opening_frame_owns_alignment
                    && effective_align == VerticalAlign::Center
                    && cut_units == Some((0, 1))
                {
                    cell.paragraphs
                        .first()
                        .filter(|para| {
                            para.controls.is_empty() && super::para_has_visible_text(para)
                        })
                        .and_then(|para| match para.line_segs.as_slice() {
                            [line] if line.vertical_pos == 0 => Some(line.line_height),
                            _ => None,
                        })
                        .map_or(height, |line_height| hwpunit_to_px(line_height, self.dpi))
                } else {
                    height
                }
            } else if let Some(height) = stored_page_content_height {
                // 같은 컷의 예약이 보존한 원본 쪽 프레임을 정렬에도 사용한다.
                height
            } else if selected_frame_owns_alignment {
                // 수용한 종료 프레임은 선택한 가시 줄을 정렬한다. 다음 쪽으로
                // 전진하는 마지막 줄간격·문단 뒤 간격을 정렬 높이로 다시 얹지 않는다.
                total_content_height
            } else if ordinary_source_frame_owns_alignment {
                cut_units
                    .and_then(|(start, end)| {
                        self.stored_ordinary_cell_cut_content_height(
                            table, cell, start, end, styles,
                        )
                    })
                    .unwrap_or(total_content_height)
            } else if heading_frame_owns_alignment {
                // 앞 제목의 줄 구성은 다음 개체를 포함하지 않는다. 셀 컷의
                // 패딩·다음 줄 전진까지 잉크 높이로 다시 가운데 정렬하지 않는다.
                total_content_height
            } else if original_restart_span_owns_alignment {
                cut_units
                    .map(|(start, end)| {
                        self.cell_cut_visible_height(cell, table, styles, start, end)
                    })
                    .unwrap_or(total_content_height)
            } else if center_saved_spanning_cell == Some(cell_idx) || cut_frame_owns_alignment {
                // 그림 띠를 포함한 컷 유닛 높이를 예약과 정렬에서 함께 소비한다.
                let units = self.cell_units(cell, table, styles);
                cut_units
                    .map(|(start, end)| {
                        let (start, end) = (start.min(units.len()), end.min(units.len()));
                        units[start..end]
                            .iter()
                            .map(|unit| unit.height)
                            .sum::<f64>()
                            // 예약과 자식 배치가 여는 이어받기 위 띠도 정렬 내용이다.
                            // 빠뜨리면 같은 물리 여백의 절반만큼 내용이 아래로 밀린다.
                            + self.nested_continuation_header_height(cell, &units, start, styles)
                            - self.continued_cut_nested_atom_tail(cell, &units, start, end, styles)
                    })
                    .unwrap_or(total_content_height)
            } else if effective_align == VerticalAlign::Center && owns_end_tail {
                let visual_height = line_ranges.as_ref().map(|ranges| {
                    let mut total = 0.0;
                    let para_count = cell.paragraphs.len();
                    for (pi, ((comp, para), &(start, end))) in composed_store
                        .eager_slice()
                        .iter()
                        .zip(cell.paragraphs.iter())
                        .zip(ranges.iter())
                        .enumerate()
                    {
                        let para_style = styles.para_styles.get(para.para_shape_id as usize);
                        let is_last_para =
                            last_visible_line.is_some_and(|(last_pi, _)| pi == last_pi);
                        if empty_paragraphs[pi] {
                            if owns_empty_paragraph(pi) {
                                total += control_owned_empty_paragraph_height(
                                    pi,
                                    self.calc_para_lines_height(
                                        &comp.lines,
                                        para,
                                        false,
                                        false,
                                        pi,
                                        para_count,
                                        para_style,
                                        styles,
                                        Some(inner_width),
                                    ),
                                );
                            }
                            continue;
                        }
                        if start == 0 && end > 0 {
                            total += crate::renderer::cell_paragraph_spacing_before(
                                para,
                                pi,
                                para_style.map_or(0.0, |style| style.spacing_before),
                            );
                        }
                        for li in start..end.min(comp.lines.len()) {
                            if comp.lines.len() == para.line_segs.len()
                                && li + 1 < end
                                && crate::renderer::height_measurer::stored_seg_is_row_fragment(
                                    para,
                                    li + 1,
                                )
                            {
                                continue;
                            }
                            let line = &comp.lines[li];
                            let raw_height = hwpunit_to_px(line.line_height, self.dpi);
                            let glyph_em = line
                                .runs
                                .iter()
                                .filter_map(|run| {
                                    styles
                                        .char_styles
                                        .get(run.char_style_id as usize)
                                        .map(|style| style.font_size)
                                })
                                .fold(0.0f64, f64::max);
                            let line_height = raw_height.max(glyph_em);
                            let is_cell_last_line = last_visible_line == Some((pi, li));
                            total += line_height;
                            if !is_cell_last_line {
                                total += hwpunit_to_px(line.line_spacing, self.dpi);
                            }
                        }
                        if end == comp.lines.len() && end > start && !is_last_para {
                            total += para_style.map(|s| s.spacing_after).unwrap_or(0.0);
                        }
                    }
                    total
                });
                visual_height
                    .map(|height| total_content_height.max(height))
                    .unwrap_or(total_content_height)
            } else {
                total_content_height
            };
            // [#7063 레인②] 세로 정렬의 기준은 **테두리 상자**의 안높이다. 내용 높이
            // (`inner_height`)는 예산이 자른 값이라, 쪽 상자로 고정한 조각에서 둘이 갈린다.
            // 정본은 늘어난 상자 안에서 그 조각을 정렬한다(hwpx_sample2 19쪽: 상자
            // 89.91..1081.39 안에서 칸 내용이 95.06 — 상자 위에서 5.15px).
            let align_inner_height = (cell_h - pad_top - pad_bottom).max(0.0);
            // 남은 내용 전체를 담은 꼬리 조각의 상자가 그 유닛 점유만으로 닫혔다면
            // 상자에는 나눌 여분이 없다. 유닛 원장이 마지막 줄 뒤 간격까지 상자에
            // 넣었으므로 정렬 내용도 같은 점유를 쓴다. 줄간격만큼 짧은 가시 높이로
            // 다시 가운데 정렬하면 그 절반만큼 내용이 저장 줄 위치보다 내려간다.
            // 앞 조각이 넘긴 시작 상자도 유닛 점유와 같으면 여분이 없는 같은 상태다.
            let centered_content_height = if complete_suffix_cut
                && atomic_suffix_content_height.is_none()
                && stored_picture_cut_frame.is_none()
            {
                let units = self.cell_units(cell, table, styles);
                cut_units
                    .map(|(start, end)| {
                        let (start, end) = (start.min(units.len()), end.min(units.len()));
                        let occupied = units[start..end]
                            .iter()
                            .map(|unit| unit.height)
                            .sum::<f64>()
                            + self.nested_continuation_header_height(cell, &units, start, styles);
                        if start_row_height_override.is_some() {
                            occupied.max(total_content_height)
                        } else {
                            occupied
                        }
                    })
                    .filter(|&occupied| occupied + 0.5 >= align_inner_height)
                    .map_or(centered_content_height, |occupied| {
                        centered_content_height.max(occupied.min(align_inner_height))
                    })
            } else {
                centered_content_height
            };
            let first_source_band_owns_position = first_source_lead > 0.0
                && matches!(effective_align, VerticalAlign::Top)
                && !matches!(cell.vertical_align, VerticalAlign::Top);
            // 온전한 칸의 흐름 자리 개체(도장 등)는 정렬로 내려가도 칸 아래를 넘지 않는다
            // (일반 표 경로와 같은 계약). 잘린 조각은 문단 원점이 이 조각에 없으므로 제외한다.
            // 글자 없는 문단의 글자처럼 취급한 그림은 줄로 그려지는 흐름 내용이라 정렬 높이에 든다.
            let (flow_offset_limit, inline_flow_bottom) = if cell_was_split || is_rowbreak_straddle
            {
                (f64::INFINITY, 0.0)
            } else {
                let flow_heights = self.no_ls_cell_paragraph_flow_heights(
                    composed_store.eager_slice(),
                    &cell.paragraphs,
                    styles,
                    Some(inner_width),
                );
                let bottom = self.calc_cell_flow_objects_bottom_height(
                    &cell.paragraphs,
                    styles,
                    flow_heights.as_deref(),
                    super::table_layout::FlowObjectScope::PaintedWithText,
                );
                let inline_bottom = self.calc_cell_flow_objects_bottom_height(
                    &cell.paragraphs,
                    styles,
                    flow_heights.as_deref(),
                    super::table_layout::FlowObjectScope::InlineOnly,
                );
                let limit = if bottom > 0.0 {
                    (align_inner_height - bottom).max(0.0)
                } else {
                    f64::INFINITY
                };
                (limit, inline_bottom)
            };
            let text_y_start = match effective_align {
                VerticalAlign::Top => cell_y + pad_top,
                VerticalAlign::Center => {
                    cell_y
                        + pad_top
                        + ((align_inner_height - centered_content_height.max(inline_flow_bottom))
                            .max(0.0)
                            / 2.0)
                            .min(flow_offset_limit)
                }
                VerticalAlign::Bottom => {
                    cell_y
                        + pad_top
                        + (align_inner_height - total_content_height.max(inline_flow_bottom))
                            .max(0.0)
                            .min(flow_offset_limit)
                }
            };
            let text_y_start = stored_empty_picture_frame
                .map(|frame| {
                    cell_y
                        + pad_top
                        + frame.paragraph_origin_offset_px(inner_height, effective_align, self.dpi)
                })
                .unwrap_or(text_y_start);

            super::table_layout::unit_diagnostics::trace_alignment(
                cell,
                (cell_y, text_y_start),
                (
                    cell_h,
                    pad_top + pad_bottom,
                    total_content_height,
                    centered_content_height,
                ),
                effective_align,
                &[
                    ("mixed_declared", mixed_opening_frame.is_some()),
                    ("declared_opening", declared_opening_frame_owns_alignment),
                    ("atomic_opening", atomic_opening_frame_owns_alignment),
                    ("atomic_suffix", atomic_suffix_content_height.is_some()),
                    ("frame", frame_owns_alignment),
                    ("ordinary", ordinary_source_frame_owns_alignment),
                    ("opening", align_saved_opening_frame),
                    ("closing", closing_source_frame_owns_alignment),
                    ("full_width", full_width_row_frame_owns_alignment),
                    ("restart_span", original_restart_span_owns_alignment),
                    ("complete_suffix", complete_suffix_frame),
                    ("reflow_content", reflow_content_height.is_some()),
                    ("stored_page_content", stored_page_content_height.is_some()),
                    ("stored_mixed", stored_mixed_opening_frame.is_some()),
                    ("cut_frame", cut_frame_owns_alignment),
                ],
                cut_units,
            );

            // 세로쓰기 셀: 별도 레이아웃 경로 (가로 레이아웃 루프 대신)
            if cell.text_direction != 0 {
                // [#4149] 프로브가 세로쓰기 셀을 대상으로 삼는 일은 게이트로 막지만,
                // 방어적으로 전량 구성 후 동일 경로를 태운다 (좌표 동일).
                composed_store.materialize(cell, inner_width, styles, self);
                let vert_inner_area = LayoutRect {
                    x: inner_x,
                    y: cell_y + pad_top,
                    width: inner_width,
                    height: inner_height,
                };
                self.layout_vertical_cell_text(
                    tree,
                    &mut cell_node,
                    composed_store.eager_slice(),
                    &cell.paragraphs,
                    styles,
                    &vert_inner_area,
                    cell.vertical_align,
                    cell.text_direction,
                    section_index,
                    Some((para_index, control_index)),
                    cell_idx,
                    table.cells.len(),
                    enclosing_cell_ctx.cloned(),
                );
                // 세로쓰기 셀도 테두리를 엣지 그리드에 수집
                {
                    let cell_end_row_idx = cell_row + cell.row_span as usize;
                    let first_ri = render_rows.iter().position(|&r| r == cell_row).or_else(|| {
                        render_rows
                            .iter()
                            .position(|&r| r > cell_row && r < cell_end_row_idx)
                    });
                    let last_ri = render_rows
                        .iter()
                        .rposition(|&r| r >= cell_row && r < cell_end_row_idx);
                    if let (Some(fri), Some(lri)) = (first_ri, last_ri) {
                        if let Some(bs) = border_style {
                            collect_cell_borders(
                                &mut *h_edges,
                                &mut *v_edges,
                                cell_col,
                                fri,
                                cell.col_span as usize,
                                lri + 1 - fri,
                                &bs.borders,
                            );
                        }
                        mark_cell_span_interior_covered(
                            &mut *h_span_covered,
                            &mut *v_span_covered,
                            cell_col,
                            fri,
                            cell.col_span as usize,
                            lri + 1 - fri,
                        );
                    }
                }
                table_node.children.push(cell_node);
                table_node.children.extend(cell_diagonals);
                continue;
            }

            let inner_area = LayoutRect {
                x: inner_x,
                y: text_y_start,
                width: inner_width,
                height: inner_height,
            };
            // [#10460] 이 칸 안 개체의 상대 크기는 칸을 종이로, 칸 안쪽을 쪽으로 잰다.
            let _cell_object_size_frame = self.enter_cell_object_size_frame(cell, table);

            // 셀 내 문단 + 컨트롤 통합 레이아웃
            // 분할 셀에서 실제 렌더링되는 마지막 문단 인덱스 계산
            // (뒤쪽 문단이 line_ranges=(0,0)으로 스킵되면 composed_paras.len()-1이 아님)
            let last_rendered_para_idx = if let Some(ref ranges) = line_ranges {
                let mut last_idx = 0usize;
                for (i, &(s, e)) in ranges.iter().enumerate() {
                    // block table 문단은 cut에 선택돼도 visible text line이 없으면
                    // `(n,n)`으로 남는다. `(0,0)`은 미선택 문단과 구분할 수 없지만
                    // `n>0`은 cell unit 원장이 이 control 문단을 현재 조각에 넣었다는
                    // 증거다. 이를 무시하면 바로 앞 텍스트 문단을 셀의 마지막 문단으로
                    // 오판해 trailing line_spacing을 버린다(issue2007 p14: 780HU).
                    let selected_zero_width_table_fragment = s == e
                        && s > 0
                        && cell.paragraphs.get(i).is_some_and(|para| {
                            // treat-as-char 표도 빈 host paragraph에서는 CellUnit의
                            // mixed nested fragment로 페이지를 나눠 실제 block처럼
                            // 배치된다(issue2007 p12/p15). source cut이 선택한 `(n,n)`
                            // table owner라는 계약이 중요하며 TAC 속성은 제외 근거가 아니다.
                            para.controls
                                .iter()
                                .any(|control| matches!(control, Control::Table(_)))
                        });
                    if owns_empty_paragraph(i)
                        || (!empty_paragraphs[i] && (s < e || selected_zero_width_table_fragment))
                    {
                        last_idx = i;
                    }
                }
                last_idx
            } else {
                cell.paragraphs.len().saturating_sub(1)
            };

            let collapse_stored_wrap_spacers = self.profile.get().hwp5_stored_pagination_layout()
                && !table.common.treat_as_char
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && cell.paragraphs.iter().enumerate().any(|(pi, p)| {
                    p.controls
                        .iter()
                        .enumerate()
                        .any(|(ci, _)| stored_square_picture_has_adjacent_text(cell, pi, ci))
                });
            let single_column_flow = self.stored_single_column_cell_flow(&cell.paragraphs);
            // 같은 저장 밴드 원점을 전체 셀과 현재 컷이 소유한 줄에 사용한다.
            // 첫 조각은 원래 leading band를 보존하고, 이어받기는 첫 소유 줄을
            // 현재 정렬 상자의 원점으로 삼는다. 이전 조각의 밴드를 재소비하지 않는다.
            let single_column_frame_origin_hu = single_column_flow.as_ref().map_or(0, |flow| {
                if !cut_units.is_some_and(|(start, _)| start > 0) {
                    return 0;
                }
                line_ranges
                    .as_deref()
                    .and_then(|ranges| {
                        ranges.iter().enumerate().find_map(|(pi, &(start, end))| {
                            (start < end)
                                .then(|| flow.line_origins_hu.get(pi)?.get(start).copied())
                                .flatten()
                        })
                    })
                    .unwrap_or(0)
            });
            let mut para_y = text_y_start;
            // [#8576 후속] 쌓인 그림 아래로 같은 칸 뒤 글줄을 내린다(높이 측정과 같은 규칙).
            let mut square_stack_floor = super::table_layout::CellSquareStackTextFloor::default();
            let mut has_preceding_text = false;
            // [#8686] 흐름을 전진시키지 않은 칸 안 자리차지 표의 바깥 상자 띠.
            let mut cell_float_bands: Vec<std::ops::Range<f64>> = Vec::new();
            // [#3637] 이 조각에서 **실제로 그려지는 첫 문단**의 vpos. 아래 중첩 표
            // 문단 스냅이 쓰는 조각 원점이다. `line_segs.first()` 를 그대로 쓰면 셀
            // 전체 좌표라 연속 조각에서 원점만큼 통째로 밀린다.
            let mut frag_vpos_origin = fragment_vpos_origin(cell, line_ranges.as_deref());
            // [#5880] 조각이 **중첩 표 호스트 문단의 중간 유닛**에서 시작하면(앞 쪽이
            // 표의 앞 행들을 이미 그렸으면) 그 문단의 소비된 유닛 높이만큼 원점을
            // 내린다. 호스트 문단은 표 전체가 저장 lineseg 한 줄이라 line_ranges 가
            // 소비분을 표현하지 못하고, 원점이 문단 머리(vpos)에 남아 후속 문단
            // 스냅이 소비분(2737927 p5: 행0·1 = 81px)만큼 아래로 밀렸다 — 밀린
            // 조각 끝의 표·각주가 조각 상자를 넘어 clip 소실(-187자, 12줄).
            // 텍스트 문단의 연속 조각은 line_ranges 의 start_line seg 가 이미 조각
            // 상대 원점이므로(기존 #3637 계약) start_line==0 인 경우만 보정한다.
            if let Some((su, _)) = cut_units {
                if su > 0 {
                    let units = self.cell_units(cell, table, styles);
                    if let Some(first_unit) = units.get(su) {
                        let first_para = first_unit.para_idx;
                        let starts_at_line0 = line_ranges
                            .as_deref()
                            .and_then(|ranges| ranges.get(first_para))
                            .is_none_or(|&(start, _)| start == 0);
                        if starts_at_line0 {
                            let consumed_px: f64 = units[..su]
                                .iter()
                                .filter(|unit| unit.para_idx == first_para)
                                .map(|unit| unit.height)
                                .sum();
                            if consumed_px > 0.5 {
                                frag_vpos_origin = frag_vpos_origin
                                    .saturating_add(px_to_hwpunit(consumed_px, self.dpi));
                            }
                        }
                    }
                }
            }
            let linear_single_cell = matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            ) && !table.common.treat_as_char
                && table.row_count == 1
                && table.col_count == 1;
            let certified_before_origin_resumption = cut_units.is_some_and(|(su, _)| {
                su > 0
                    && !table.common.treat_as_char
                    && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
                    && self.stored_cut_has_zero_before_origin(cell, table, styles, su)
            });
            let certified_body_frame_resumption = cut_units
                .is_some_and(|(su, _)| self.stored_cut_closes_body(cell, table, styles, su));
            // 수용한 저장 프레임의 재시작 경계에서 시작하는 이어받기는 그 프레임의 첫 빈 문단도 소유한다.
            // 보이는 줄 범위가 나중에 시작할 수 있으므로 원본 유닛 자체에서 원점을 구한다.
            let resumed_stored_frame_origin = cut_units.and_then(|(su, _)| {
                if certified_before_origin_resumption || certified_body_frame_resumption {
                    return self.stored_frame_origin_for_cut(cell, table, styles, su);
                }
                if su == 0
                    || !linear_single_cell
                    || !(self.profile.get().hwp5_stored_pagination_layout()
                        || authenticated_hwpx_frame)
                    || cell
                        .paragraphs
                        .iter()
                        .any(|para| para.stored_text_partition_is_dirty())
                {
                    return None;
                }
                self.stored_frame_origin_for_cut(cell, table, styles, su)
            });
            // 저장 첫 빈 줄과 다음 줄이 연결된 원본 HWPX는 셀 내부 원점을
            // 보존한다. 표 바깥의 문단 상대 앵커 오프셋은 셀 내부 줄 좌표를
            // 바꾸지 않는다. 명시적 원점이 없는 다른 첫 조각은 종전 범위를 쓴다.
            let preserve_linear_single_cell_vpos = certified_before_origin_resumption
                || certified_body_frame_resumption
                || declared_opening_content_height.is_some()
                || linear_single_cell
                    && ((cut_units.is_some_and(|(su, _)| su == 0)
                        && ((table.common.vertical_offset as i32).unsigned_abs() <= 141
                            || (self.profile.get().hwpx_stored_layout()
                                && !self.profile.get().session_edited()
                                && cell.paragraphs.first().is_some_and(|first| {
                                    first.text.is_empty()
                                        && first.controls.is_empty()
                                        && !first.stored_text_partition_is_dirty()
                                        && first.line_segs.len() == 1
                                        && first.line_segs[0].vertical_pos == 0
                                        && cell.paragraphs.get(1).is_some_and(|next| {
                                            !next.stored_text_partition_is_dirty()
                                                && next.line_segs.first().is_some_and(|line| {
                                                    line.vertical_pos
                                                        == first.line_segs[0].line_height
                                                            + first.line_segs[0].line_spacing
                                                })
                                        })
                                }))))
                        || resumed_stored_frame_origin.is_some());
            let vpos_origin = if preserve_linear_single_cell_vpos {
                resumed_stored_frame_origin
                    .unwrap_or_else(|| self.stored_cell_initial_frame_origin_hu(cell, styles))
            } else {
                0
            };
            if preserve_linear_single_cell_vpos && resumed_stored_frame_origin.is_some() {
                frag_vpos_origin = vpos_origin;
            }
            // 선형 저장 좌표 스냅은 앞 간격도 이미 배치한다. 그 경로를 타지 않는
            // 조각의 첫 원본 TAC 호스트만, 수용 유닛에 예약된 앞 간격을 따로 소비한다.
            let first_stored_inline_owner_lead = if preserve_linear_single_cell_vpos {
                None
            } else {
                cut_units
                    .map(|(start, _)| start)
                    .or_else(|| {
                        // 부분 표 안에서도 온전한 셀은 첫 저장 유닛부터 그린다.
                        // 높이에 포함한 원본 TAC 앞 간격을 배치에서도 소비한다.
                        let [host] = cell.paragraphs.as_slice() else {
                            return None;
                        };
                        (!cell_was_split
                            && !height_override_clip
                            && !is_rowbreak_straddle
                            && !is_repeated_header_cell
                            && matches!(host.controls.as_slice(), [Control::Table(child)] if child.common.treat_as_char))
                        .then_some(0)
                    })
                    .and_then(|start| self.stored_inline_owner_lead_for_cut(table, cell, styles, start))
            };
            // [#4149] windowed 프로브: 컷 창에 유닛이 없는 문단은 아래 skip 판정의
            // 네 조건(line_ranges·mixed·nested·non-inline)이 모두 창 유닛에서만
            // 유도되므로 전량 레이아웃에서도 반드시 skip 된다 — 순회 자체를 생략한다.
            // stop_after_para 이후 문단은 캐럿 문단의 좌표에 영향이 없어 중단한다.
            // [#7095] 단, 아래에서 조각 내용 높이로 가운데 정렬하는 칸은 뒤 문단이 앞
            // 문단의 y 를 정하므로 끝까지 순회해야 캐럿이 그려진 줄과 같은 자리에 선다.
            //
            // 근거는 조각 경계가 칸 자신의 문단 사이(또는 글줄 사이)에 놓이는 형상뿐이다. 경계가
            // **중첩 표를 가로지르는** 조각(42065: 바깥 1×1 칸의 유일한 문단이 본문 전체를 담은
            // 중첩 표)은 한/글이 가운데로 옮기지 않는다 — 열면 5~7·11·16쪽이 12~36px 올라간다.
            let pinned_end_cell =
                pinned_end_row.is_some_and(|(row, _)| cell_row == row && cell.row_span == 1);
            let centers_pinned_fragment = (center_pinned_single_cell || pinned_end_cell)
                && matches!(cell.vertical_align, VerticalAlign::Center)
                && cut_units.is_some_and(|(start_unit, end_unit)| {
                    let units = self.cell_units(cell, table, styles);
                    let hosts_table = |unit: &super::table_layout::CellUnit| {
                        cell.paragraphs
                            .get(unit.para_idx)
                            .is_some_and(|para| unit.owns_table_in_paragraph(para))
                    };
                    let cuts_through_table =
                        |before: usize, after: usize| match (units.get(before), units.get(after)) {
                            (Some(a), Some(b)) => {
                                a.para_idx == b.para_idx && hosts_table(a) && hosts_table(b)
                            }
                            _ => false,
                        };
                    // 가운데 정렬의 기준인 조각 내용은 한/글 자신의 쪽 프레임이어야 한다 — 컷이
                    // 저장 프레임 되감김에서 끝나지 않으면 rhwp 조각이 한/글 쪽과 다른 내용을
                    // 담아(1382000 22쪽) 여유를 잘못 잰다.
                    // 끝 조각은 칸 끝에서 끝나므로 그 자체가 한/글의 마지막 프레임이다.
                    // 1열 표의 나뉜 끝 행은 중첩 표의 온전한 행 경계에서 닫힌 조각만 받는다.
                    let closes_on_nested_row = pinned_end_cell
                        && start_unit == 0
                        && end_unit > 0
                        && units
                            .get(end_unit - 1)
                            .zip(units.get(end_unit))
                            .is_some_and(|(a, b)| a.closes_whole_nested_row_before(b));
                    closes_on_nested_row
                        || ((end_unit >= units.len()
                            || self
                                .cell_unit_opens_stored_page_frame(cell, table, styles, end_unit))
                            && (start_unit == 0 || !cuts_through_table(start_unit - 1, start_unit))
                            && !cuts_through_table(end_unit - 1, end_unit))
                });
            let probe_stop = probe.filter(|_| !centers_pinned_fragment);
            let (loop_start, loop_end_excl) = match (composition_window, probe_stop) {
                (Some((lo, hi)), p) => {
                    let end = hi.saturating_add(1).min(cell.paragraphs.len()).min(
                        p.map_or(cell.paragraphs.len(), |p| {
                            p.stop_after_para.saturating_add(1)
                        }),
                    );
                    (lo.min(end), end)
                }
                (None, Some(p)) => (
                    0,
                    cell.paragraphs
                        .len()
                        .min(p.stop_after_para.saturating_add(1)),
                ),
                (None, None) => (0, cell.paragraphs.len()),
            };
            // 종이 기준 개체는 뒤 문단이 다음 쪽으로 넘어가도 칸의 첫 조각 쪽에 속한다.
            // 한컴 Print의 paper_square_split은 60번째 문단의 개체를 1쪽에 인쇄한다.
            // 문단 컷을 순회하기 전에 배치해 첫 조각의 비가시 문단도 앵커를 보존한다.
            let paper_owned_by_first_fragment = |common: &crate::model::shape::CommonObjAttr| {
                cut_units.is_some()
                    && crate::renderer::float_placement::cell_object_detached_from_cell_flow(common)
                    && matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Paper)
            };
            if cut_units.is_some_and(|(start, _)| start == 0) {
                for (cp_idx, para) in cell.paragraphs.iter().enumerate() {
                    for (ctrl_idx, control) in para.controls.iter().enumerate() {
                        if let Control::Shape(shape) = control {
                            if paper_owned_by_first_fragment(shape.common()) {
                                let first_new_child = table_node.children.len();
                                let edit_context = enclosing_cell_ctx.cloned().map(|mut ctx| {
                                    if let Some(last) = ctx.path.last_mut() {
                                        last.cell_index = cell_idx;
                                        last.cell_para_index = cp_idx;
                                        last.text_direction = cell.text_direction;
                                    }
                                    ctx
                                });
                                self.layout_cell_shape(
                                    tree,
                                    table_node,
                                    shape,
                                    &inner_area,
                                    text_y_start,
                                    Alignment::Left,
                                    para.para_shape_id,
                                    styles,
                                    bin_data_content,
                                    clamp_header_negative_para_offset,
                                    Some((
                                        section_index,
                                        para_index,
                                        control_index,
                                        cell_idx,
                                        cp_idx,
                                        ctrl_idx,
                                    )),
                                    edit_context
                                        .as_ref()
                                        .map(|ctx| (section_index, ctrl_idx, ctx)),
                                );
                                for child in &table_node.children[first_new_child..] {
                                    tree.mark_cell_overlay_node(child.id, shape.common().text_wrap);
                                }
                            }
                        }
                    }
                }
            }
            let reflow_block_flow = self.reflow_block_cell_flow_in_cell(cell, table, styles);
            let carried_child_host = cut_units.and_then(|(start, end)| {
                self.stored_carried_child_host(table, cell, start, end, styles)
            });
            for cp_idx in loop_start..loop_end_excl {
                let para = &cell.paragraphs[cp_idx];
                // 여러 단으로 나눈 띠의 문단은 자기 단 상자 안에 놓는다(온전한 칸과 같은 규칙).
                let inner_area = single_column_flow.as_ref().map_or(inner_area, |flow| {
                    flow.column_area(cp_idx, &inner_area, self.dpi)
                });
                let no_overlap_square_stack = if deferred_opening_picture_height.is_some() {
                    crate::renderer::float_placement::cell_no_overlap_square_stack(
                        &para.controls,
                        self.dpi,
                        true,
                    )
                } else {
                    crate::renderer::float_placement::cell_paragraph_no_overlap_square_stack(
                        &cell.paragraphs,
                        cp_idx,
                        self.dpi,
                    )
                };
                let mut no_overlap_placer =
                    crate::renderer::float_placement::NoOverlapSquarePlacer::default();
                let mut no_overlap_topbottom_placer =
                    crate::renderer::float_placement::NoOverlapSquarePlacer::default();
                if empty_paragraphs[cp_idx] && !owns_empty_paragraph(cp_idx) {
                    continue;
                }
                // 개체로 소유한 빈 문단의 그림은 조각 흐름 커서 대신 문단 원점과 제
                // 오프셋에 놓는다 — 흐름 커서는 가로 자리가 다른 그림도 차례로 아래에 쌓는다.
                let control_owned_empty = control_owned_empty_paragraph(cp_idx);
                // 저장 줄 없이 도형만 든 문단(직선 화살표 등). 줄 수가 0 이라 아래 판정들이
                // "이 쪽 소속 아님"으로 읽는다.
                let has_unstored_shape_ctrl = unstored_shape_paragraph(para);
                if collapse_stored_wrap_spacers
                    && stored_nested_table_empty_wrap_spacer(cell, cp_idx)
                {
                    continue;
                }
                // 분할 행이면 해당 문단의 줄 범위 적용
                let (start_line, end_line) = if let Some(ref ranges) = line_ranges {
                    if cp_idx < ranges.len() {
                        ranges[cp_idx]
                    } else {
                        (0, 0) // 범위 밖 문단은 렌더링하지 않음
                    }
                } else {
                    (
                        0,
                        composed_store
                            .get(cp_idx, cell, inner_width, styles, self)
                            .lines
                            .len(),
                    )
                };
                let mixed_nested_split = cut_units.and_then(|(su, eu)| {
                    self.mixed_nested_split_from_cut(cell, table, styles, su, eu, cp_idx)
                });
                let nested_cursor_split = cut_units.and_then(|(su, eu)| {
                    self.nested_table_split_from_cut_units(cell, table, styles, su, eu, cp_idx)
                });
                // [Task #1073] 이 문단이 per-중첩행 유닛으로 분해됐으면(가시 텍스트 없음 +
                // 단일 중첩 표 2행+) 컷에 들어온 유닛의 `nested_row` 에서 중첩 행 범위를
                // 얻어 NestedTableSplit 으로 넘긴다.
                //
                // 종전에는 "컷 유닛 인덱스 == 중첩행 번호" 라고 가정해 **셀**이 문단 1개일
                // 때만 이 경로를 썼다. 분해 조건은 문단 단위(cell_units)인데 게이트는 셀
                // 단위여서, 문단이 여럿인 셀은 아래 `available_h` 휴리스틱으로 폴백했고 그
                // 분기는 오프셋을 0.0 으로 고정하므로 연속 페이지가 행 0 부터 다시 그리고
                // 뒤 행이 어느 페이지에도 나오지 않았다.
                let nested_cut_rows: Option<(usize, usize)> = if nested_cursor_split.is_some() {
                    None
                } else {
                    cut_units.and_then(|(su, eu)| {
                        self.nested_row_range_from_cut_units(cell, table, styles, su, eu, cp_idx)
                    })
                };
                let visible_non_inline_controls = cut_units.is_some_and(|(su, eu)| {
                    self.cell_cut_contains_non_inline_control_units(
                        cell, table, styles, su, eu, cp_idx,
                    )
                });
                let has_table_ctrl = para.controls.iter().any(|c| matches!(c, Control::Table(_)));
                // 같은 형상이 **그림**으로도 온다. 셀 문단이 글자 없이 그림만 들고
                // 저장 `LINE_SEG` 가 없으면 합성 줄 수가 0 이라 아래 컷 판정이
                // "이 쪽 소속 아님"으로 읽는다 — 표 컨트롤만 구제하면 그림은 **어느
                // 조각에서도** 배치되지 않아 문서에서 통째로 사라진다(실문서: 14행
                // 표 안 그림 11장 전부 미노출). 글자처럼 취급 그림도 같다 — 빈 문단
                // 이라 실릴 글줄이 없을 뿐 한/글은 제 줄에 그린다. 셀의 행 범위
                // 판정(위 `render_range` 가드)이 이미 소속 조각을 가렸으므로, 여기
                // 서는 컨트롤을 소유한 문단을 흘리지 않으면 된다. 중복 방출은 아래
                // 컨트롤 루프의 `will_render_inline` 가드가 막는다.
                let has_picture_ctrl = para
                    .controls
                    .iter()
                    .any(|c| matches!(c, Control::Picture(_)));
                // [#3820 Stage 77] HWP5에는 내부 표 control만 있고 LINE_SEG가 전혀
                // 없는 셀 문단이 있다(76076 p35 row 6). 이 표가 들어 있는 outer
                // fragment가 아직 source cut을 쓰지 않는다면, `(0, 0)`은 비가시
                // 판정이 아니라 control-only 문단의 합성 결과다. normal-table path와
                // 같이 control을 배치해야 한다. cut fragment에서는 단위 소유권을
                // 유지해 다음 쪽 표를 앞쪽에 중복 방출하지 않는다.
                // 도형(직선 화살표 등)만 든 문단도 같다. 저장 줄이 없으면 줄 수 0 으로
                // 건너뛰어 도형 노드가 아예 생기지 않았다 — 일반 표 경로는 같은 문단을
                // 제 줄에 그린다. 글자처럼 취급이 아닌 도형(문단 기준 자리차지 화살표)도
                // 이 문단이 앵커라 같은 구제가 필요하다. 컷 조각의 행은 위
                // `visible_non_inline_controls` 가 이미 구제한다.
                let uncut_control_only_nested_table = (cut_units.is_none()
                    && (has_table_ctrl || has_picture_ctrl || has_unstored_shape_ctrl)
                    || whole_cell_cut && has_unstored_shape_ctrl)
                    && para
                        .text
                        .chars()
                        .all(|ch| ch.is_whitespace() || ch == '\r' || ch == '\n');

                // [Task #993] 컷 범위 밖 문단은 이전/다음 페이지 소속 — 이 페이지에서
                // 스킵한다. cut이 없는 빈 문단은 합성 줄 수로 비가시를 판정하지 않는다.
                // content_y_accum 은 가시 콘텐츠만 추적하므로 스킵 시 전진하지 않는다.
                if start_line >= end_line
                    && mixed_nested_split.is_none()
                    && nested_cursor_split.is_none()
                    && !visible_non_inline_controls
                    && !uncut_control_only_nested_table
                    && !owns_empty_paragraph(cp_idx)
                    && !overlay_rows_continue(cp_idx)
                {
                    continue;
                }

                // [#4149] 가시 문단만 여기 도달 — lazy 슬롯은 이 시점에 compose 된다.
                let composed = composed_store.get(cp_idx, cell, inner_width, styles, self);

                // 재조판 좌표 뷰의 임시 복사본을 원본 주소 기반 캐시에 넘기지 않는다.
                let source_controls = &para.controls;
                let reflow_lead = self.reflow_picture_lead(cell, table, styles, cp_idx, cut_units);
                let frame_paragraph = composed.paragraph_with_frame_geometry(para);
                let para = frame_paragraph.as_ref();
                // 칸 맨 앞부터 그리는 조각만 칸 원점이 이어지는 흐름과 같다.
                let square_stack_text_top =
                    cut_units.is_none_or(|(start, _)| start == 0).then(|| {
                        let sequential_y = para_y;
                        let top = square_stack_floor.paragraph_top(
                            self.dpi,
                            &cell.paragraphs,
                            styles,
                            cp_idx,
                            composed,
                            para,
                            para_y,
                        );
                        (sequential_y, top)
                    });

                let stored_host_flow =
                    self.stored_nested_host_physical_flow(cell, table, styles, cp_idx, cut_units);
                // 여러 줄 host 도 표 상자는 첫 줄 앞만 닫고, 뒤 줄은 저장 줄간격으로 이어진다.
                let stored_before_visible_host = (start_line == 0
                    && end_line >= 1
                    && composed.lines.len() == para.line_segs.len())
                .then(|| self.stored_nested_before_visible_host(table, cell, cp_idx, styles))
                .flatten();
                let mut table_host_has_stored_origin = false;
                let mut single_column_snap_spacing_before = false;
                let mut stored_linear_spacing_before = None;
                if let Some(frame) = stored_before_visible_host {
                    para_y -= frame.anchor_y;
                    table_host_has_stored_origin = true;
                } else if stored_host_flow.is_some() {
                    // 종료 줄의 저장 원점은 표의 시작점이 아니다. 앞 유닛에서
                    // 이어지는 현재 흐름 원점을 보존하고 같은 소유 구간을 소비한다.
                } else if let Some(origin) = single_column_flow
                    .as_ref()
                    .and_then(|flow| flow.line_origins_hu.get(cp_idx))
                    .and_then(|lines| lines.get(start_line))
                {
                    let spacing_before = if start_line == 0 {
                        styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before)
                    } else {
                        0.0
                    };
                    para_y = text_y_start
                        + hwpunit_to_px(*origin - single_column_frame_origin_hu, self.dpi)
                        - spacing_before;
                    // 공통 저장 프레임의 줄 원점을 실제로 소비했다. 앞 간격이 0이어도
                    // 표 호스트 원점의 소유는 같으며, 단순 누적 흐름 커서와 구분한다.
                    table_host_has_stored_origin = has_table_ctrl;
                    single_column_snap_spacing_before = spacing_before > 0.0;
                } else if preserve_linear_single_cell_vpos {
                    let target_seg = para
                        .line_segs
                        .get(start_line)
                        .or_else(|| para.line_segs.first());
                    if let Some(seg) = target_seg {
                        // [#5995] 저장 vpos 는 spacing_before 를 이미 포함한 줄
                        // 상단이다. 이후 layout_composed_paragraph 가 spacing_before
                        // 를 다시 더하므로, 여기서 빼고 스냅해야 이중 가산이 없다
                        // (table_layout.rs 의 `anchored_y - spacing_before` 와 같은
                        // 규약. 30269: 미보정 시 +1.8mm 씩 두 번 밀려 조각 마지막
                        // 줄이 다음 쪽으로 넘어간다).
                        // 표 호스트 문단은 layout_composed_paragraph 의 spacing_before
                        // 재가산 경로를 타지 않으므로 빼면 표가 그만큼 떠오른다 —
                        // 텍스트 문단에만 적용한다.
                        let snap_spacing_before = if start_line == 0 && !has_table_ctrl {
                            let spacing = styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map(|s| s.spacing_before)
                                .unwrap_or(0.0);
                            // 원본 Center/Bottom이 컷 때문에 Top이 된 첫 조각도 같다. 첫 저장
                            // 줄 vpos 는 앞 간격을 이미 품으므로, 간격을 빼고 스냅한 뒤
                            // compose 가 한 번만 되돌린다(#9709: 1×1 RowBreak 가운데 정렬
                            // 칸의 첫 줄이 앞 간격만큼 두 번 내려가 쪽 끝 줄이 상자를 넘었다).
                            if cp_idx > 0
                                || (spacing > 0.0
                                    && hwpunit_to_px(seg.vertical_pos - vpos_origin, self.dpi)
                                        >= spacing)
                            {
                                spacing
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        };
                        let target_top =
                            hwpunit_to_px((seg.vertical_pos - vpos_origin).max(0), self.dpi)
                                - snap_spacing_before;
                        let current_top = (para_y - text_y_start).max(0.0);
                        // [#6095] 중첩 표 호스트 문단의 저장 vpos 는 표 **아래**의
                        // host 줄 좌표일 수 있다(3090867 앵커 vpos=33720 = 직전 흐름
                        // + 중첩 표 높이). 그 좌표로 전방 스냅하면 표 페인트까지
                        // 함께 내려가 표 위에 표 높이만큼 빈공간이 생긴다(+303px,
                        // 본문이 2쪽으로 밀림). 점프가 중첩 표 선언 높이 규모면
                        // post-table host 줄로 보고 스냅을 건너뛴다 — 표는 자연
                        // 흐름에 그려지고, 후속 문단은 자기 저장 vpos 로 정렬된다.
                        let nested_tables_px: f64 = source_controls
                            .iter()
                            .filter_map(|control| match control {
                                Control::Table(nested) => Some(hwpunit_to_px(
                                    nested.common.height.min(i32::MAX as u32) as i32,
                                    self.dpi,
                                )),
                                _ => None,
                            })
                            .sum();
                        let post_table_host_line = has_table_ctrl
                            && nested_tables_px > 0.0
                            && target_top - current_top >= nested_tables_px - 24.0;
                        table_host_has_stored_origin = has_table_ctrl && !post_table_host_line;
                        // 인증된 이어받기 프레임의 첫 원본 문단도 선차감한 앞 간격을
                        // 소유한다. 셀 전체의 문단 0과 현재 프레임의 첫 문단을 혼동하면
                        // 저장 스냅이 뺀 간격을 column-top trim에서 다시 잃는다.
                        let owns_resumed_stored_entry =
                            resumed_stored_frame_origin.is_some() && !has_preceding_text;
                        if (cp_idx == 0 || owns_resumed_stored_entry)
                            && start_line == 0
                            && !has_table_ctrl
                            && target_top >= current_top
                        {
                            // 저장 원점이 이미 앞 띠를 품는다. compose는 이 위치가
                            // column-top인지 다시 추측하지 않고 선차감한 몫만 돌려놓는다.
                            // 첫 저장 띠(`cell_first_para_stored_lead`)는 문단 앞 간격을
                            // 이미 품는다. 원본 Center/Bottom이 컷 때문에 Top이 되어 스냅이
                            // 간격을 빼지 않았으면 compose도 다시 더하지 않는다(0254 12쪽:
                            // 첫 줄 vpos 500HU = 앞 간격, 한/글 2020 Print 글줄 위끝 = 칸
                            // 안 위 + 6.7px, 다시 더하면 13.3px).
                            stored_linear_spacing_before = Some(snap_spacing_before);
                        }
                        if target_top > current_top && !post_table_host_line {
                            para_y += target_top - current_top;
                        }
                    }
                }

                let stored_host_flow_entry = para_y;
                // [#3637 진단] 조각 셀에서 실제로 배치되는 문단과 그 y. 컷 범위 밖
                // 문단이 예외 경로(중첩 표 보유 등)로 새는지 직접 본다. 동작 불변.
                if std::env::var("RHWP_DIAG_CELLPARA").is_ok() {
                    eprintln!(
                        "DIAG_CELLPARA pi={} cell=({},{}) cp={} lines={}..{} cut={:?} nested={:?} mixed={} nonline={} para_y={:.1} cell_bot={:.1} owned_before={:?}",
                        para_index,
                        cell.row,
                        cell.col,
                        cp_idx,
                        start_line,
                        end_line,
                        cut_units,
                        nested_cut_rows,
                        mixed_nested_split.is_some(),
                        visible_non_inline_controls,
                        para_y,
                        cell_content_bottom(cell_y, cell_h, pad_bottom),
                        stored_linear_spacing_before,
                    );
                }
                let cell_context = if let Some(context) = enclosing_cell_ctx {
                    let mut context = context.clone();
                    if let Some(last) = context.path.last_mut() {
                        last.cell_index = cell_idx;
                        last.cell_para_index = cp_idx;
                        last.text_direction = cell.text_direction;
                    }
                    context
                } else {
                    CellContext {
                        in_textbox: false,
                        parent_para_index: para_index,
                        path: vec![CellPathEntry {
                            control_index,
                            cell_index: cell_idx,
                            cell_para_index: cp_idx,
                            text_direction: cell.text_direction,
                        }],
                    }
                };
                let cell_context_opt = Some(cell_context.clone());

                // 인라인 이미지가 있는 문단: compose 전 위치를 저장
                let paragraph_has_preceding_content = has_preceding_text;
                if start_line < end_line {
                    if let Some(frame) = &stored_picture_cut_frame {
                        if let Some(line) = para.line_segs.get(start_line) {
                            para_y =
                                text_y_start + frame.line_y(cp_idx, line.vertical_pos, self.dpi);
                        }
                    }
                }
                // [#8686] 앞 문단의 자리차지 표 띠는 흐름을 전진시키지 않는다. 이 조각에서
                // 시작하는 문단의 첫 줄이 띠와 겹칠 때만 띠 끝으로 넘어간다.
                if start_line == 0 && start_line < end_line {
                    if let Some(line) = para.line_segs.first() {
                        para_y = crate::renderer::float_placement::clear_topbottom_bands(
                            &cell_float_bands,
                            para_y,
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |style| style.spacing_before),
                            hwpunit_to_px(line.line_height, self.dpi),
                        );
                    }
                }
                // [#9000] 쪽을 넘어 닫힌 빈 블록 표 host 뒤 문단은 이 조각이 연 저장 프레임의
                // vpos 에 놓인다(조각 내용 위 = 프레임 원점). 행 컷 높이(`row_cut_height`)도
                // 같은 당김을 뺀다.
                if cp_idx > 0
                    && start_line == 0
                    && start_line < end_line
                    && cut_units.is_some_and(|cut| {
                        self.fragment_opens_split_block_host_frame(
                            cell,
                            table,
                            styles,
                            cut,
                            cp_idx - 1,
                        )
                    })
                {
                    if let Some(line) = para.line_segs.first() {
                        let spacing_before = styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before.max(0.0));
                        para_y -= self.split_block_host_successor_pull(
                            &cell.paragraphs[cp_idx - 1],
                            para,
                            styles,
                            para_y + spacing_before,
                            text_y_start + hwpunit_to_px(line.vertical_pos, self.dpi),
                        );
                    }
                }
                let para_y_before_compose = para_y;
                let paragraph_picture_band =
                    crate::renderer::float_placement::paragraph_picture_band(para, self.dpi)
                        .filter(|_| stored_empty_picture_frame.is_none());
                // 이 조각에서 문단이 시작하면 그 첫 줄 상단이 문단 기준 개체의 원점이다.
                // 저장 줄 사다리·문단 앞 간격으로 생긴 틈은 compose 안에서 더해지므로
                // compose 전 커서(`para_y_before_compose`)와 다를 수 있다.
                let mut para_first_line_top: Option<f64> = None;

                // 인라인(treat_as_char) 컨트롤의 총 폭을 미리 계산
                let total_inline_width: f64 = source_controls
                    .iter()
                    .map(|ctrl| match ctrl {
                        Control::Picture(pic) if pic.common.treat_as_char => {
                            hwpunit_to_px(pic.common.width as i32, self.dpi)
                        }
                        Control::Shape(shape) if shape.common().treat_as_char => hwpunit_to_px(
                            crate::renderer::composer::inline_shape_occupied_size_hu(shape).0,
                            self.dpi,
                        ),
                        Control::Equation(eq) => hwpunit_to_px(
                            crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                .occupied_width_hwp(),
                            self.dpi,
                        ),
                        _ => 0.0,
                    })
                    .sum();
                // `layout_table`의 empty-TAC 경로와 같은 줄별 폭 계약을 partial
                // RowBreak fragment에도 쓴다. 빈 paragraph의 image controls는 source
                // char position이 같아도 HWP LINE_SEG가 각각의 flow slot을 보존한다.
                let control_lines = composed.control_line_indices(para);
                let unstored_tac_rows: Vec<crate::renderer::TacObjectStackSlot> =
                    if crate::renderer::para_has_no_stored_line_segs(para)
                        && composed.lines.iter().all(|line| line.runs.is_empty())
                        && crate::renderer::para_allows_unstored_tac_object_stack(para)
                    {
                        let style = styles.para_styles.get(para.para_shape_id as usize);
                        let avail = (inner_width
                            - style.map_or(0.0, |s| s.margin_left)
                            - style.map_or(0.0, |s| s.margin_right))
                        .max(0.0);
                        let mut slots = Vec::new();
                        crate::renderer::for_each_tac_object_stack_slot(
                            para,
                            self.dpi,
                            Some(avail),
                            |slot| slots.push(slot),
                        );
                        slots
                    } else {
                        Vec::new()
                    };
                let unstored_tac_row_tops: Vec<f64> = if unstored_tac_rows.is_empty() {
                    Vec::new()
                } else {
                    let style = styles.para_styles.get(para.para_shape_id as usize);
                    let avail = (inner_width
                        - style.map_or(0.0, |s| s.margin_left)
                        - style.map_or(0.0, |s| s.margin_right))
                    .max(0.0);
                    crate::renderer::tac_object_stack_row_tops(
                        para,
                        self.dpi,
                        Some(avail),
                        styles,
                        style,
                    )
                };
                let tac_line_widths: Vec<f64> = if let Some(last) = unstored_tac_rows.last() {
                    let mut line_widths = vec![0.0f64; last.row + 1];
                    for slot in &unstored_tac_rows {
                        line_widths[slot.row] += slot.width;
                    }
                    line_widths
                } else {
                    let mut line_widths = vec![0.0f64; composed.lines.len().max(1)];
                    for (index, ctrl) in source_controls.iter().enumerate() {
                        let (is_tac, width) = match ctrl {
                            Control::Picture(pic) if pic.common.treat_as_char => {
                                (true, hwpunit_to_px(pic.common.width as i32, self.dpi))
                            }
                            Control::Shape(shape) if shape.common().treat_as_char => (
                                true,
                                hwpunit_to_px(
                                    crate::renderer::composer::inline_shape_occupied_size_hu(shape)
                                        .0,
                                    self.dpi,
                                ),
                            ),
                            Control::Equation(eq) => (
                                true,
                                hwpunit_to_px(
                                    crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                        .occupied_width_hwp(),
                                    self.dpi,
                                ),
                            ),
                            Control::Table(table) if table.common.treat_as_char => (
                                true,
                                hwpunit_to_px(
                                    table.common.width as i32
                                        + table.outer_margin_left as i32
                                        + table.outer_margin_right as i32,
                                    self.dpi,
                                ),
                            ),
                            _ => (false, 0.0),
                        };
                        if !is_tac {
                            continue;
                        }
                        if let Some(owner) =
                            control_lines.as_ref().and_then(|lines| lines.get(index))
                        {
                            if let Some(line_width) = line_widths.get_mut(*owner) {
                                *line_width += width;
                            }
                            continue;
                        }
                        if composed.lines.len() <= 1 {
                            line_widths[0] += width;
                            continue;
                        }
                        if let Some(line_width) = line_widths.iter_mut().find(|line_width| {
                            **line_width == 0.0 || **line_width + width <= inner_width + 0.5
                        }) {
                            *line_width += width;
                        } else if let Some(last) = line_widths.last_mut() {
                            *last += width;
                        }
                    }
                    line_widths
                };

                // [#6653] 중첩 표를 품은 줄은 저장 사다리에 그 표 높이로 적혀 있다
                // (hwpx_sample2 p[21] `ls[1] vpos=0 lh=12080` = 161.07px, 표 157.3px).
                // 글자와 표를 함께 가진 문단은 아래 텍스트 갈래를 타는데, 그 갈래가 표
                // 전용 줄까지 지나 `para_y` 를 밀고 나서 표를 그린다 — 같은 높이를 두 번
                // 쓴다. 8쪽에는 글자 줄이 있어 드러나지 않지만, 표 줄만 넘어온 9쪽 조각은
                // 표가 161px 아래로 내려가 위에 빈 띠가 남는다(한/글 52.1 vs rhwp 210.6).
                // 이 조각이 그리는 줄에 보이는 글자가 없으면 표 전용 줄이므로, 표는 그
                // 줄이 시작한 자리에 놓는다.
                let table_host_line_only_fragment = has_table_ctrl
                    && composed
                        .lines
                        .iter()
                        .skip(start_line)
                        .take(end_line.saturating_sub(start_line))
                        .all(|line| line.runs.iter().all(|run| run.text.trim().is_empty()));
                let owns_paragraph_entry = cut_units.is_none_or(|(start, end)| {
                    let units = self.cell_units(cell, table, styles);
                    Self::reflow_host_cut_ownership(&units, cp_idx, start, end)
                        .is_some_and(|ownership| ownership.owns_start)
                });
                if table_host_line_only_fragment
                    && start_line == 0
                    && !table_host_has_stored_origin
                    && owns_paragraph_entry
                    && !matches!(
                        stored_host_flow,
                        Some(StoredNestedHostFlow::BeforeLine { .. })
                    )
                {
                    // 이 경로는 layout_composed_paragraph를 거치지 않는다.
                    // 셀 측정과 같은 문단 앞 간격을 첫 개체 줄 앞에서 한 번
                    // 소비한다. 저장 줄 원점에는 이 간격이 이미 포함돼 있다.
                    para_y += crate::renderer::cell_paragraph_spacing_before(
                        para,
                        cp_idx,
                        styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before),
                    );
                }
                let para_y_before_lines = para_y;
                let projected_table_anchor = cut_units.and_then(|_| {
                    self.host_lines_following_projected_nested_table(
                        cell,
                        table,
                        styles,
                        cp_idx,
                        composed.lines.len(),
                    )
                });
                let first_end_line =
                    projected_table_anchor.map_or(end_line, |anchor| end_line.min(anchor));
                // 표 컨트롤이 없는 문단: 텍스트 먼저, 컨트롤 나중 (기존 동작)
                // 표 컨트롤이 있는 문단: 문단 앞 간격 적용 → 표 먼저 배치 → 텍스트(엔터 등) 나중
                if let Some(advance) = stored_empty_line_advances[cp_idx] {
                    para_y += advance;
                } else if (projected_table_anchor.is_none() || start_line < first_end_line)
                    && (!has_table_ctrl
                        || composed
                            .lines
                            .iter()
                            .any(|line| line.runs.iter().any(|run| !run.text.trim().is_empty())))
                {
                    let end_line = first_end_line;
                    let is_last_para = cp_idx == last_rendered_para_idx;
                    let numbered_comp = if start_line == 0 {
                        self.apply_paragraph_numbering(
                            Some(composed),
                            para,
                            styles,
                            outline_numbering_id,
                        )
                    } else {
                        None
                    };
                    let composed_for_layout = numbered_comp.as_ref().unwrap_or(composed);
                    // [Task #1728 v2] 셀-내 continuation 조각(cut su>0)의 첫 가시 문단
                    // (아직 텍스트 없음 + 문단 첫 줄부터 시작)은 셀-상단이라 layout_composed_paragraph
                    // 의 column-top 트림에 걸려 앞 간격이 사라진다. 한컴은 유지하므로 토글 on.
                    // 1×1 linear 셀(page-spanning 컨테이너, preserve_linear_single_cell_vpos
                    // 계열)의 continuation 은 자연 흐름으로 이미 정합하며 textbox/shape 를 품을 수
                    // 있어 spacing 추가 시 프레임 밖으로 밀린다(#issue_rowbreak_chart_overlap p17).
                    // 저장 프레임 경로의 기존 다행/다열 판정은 유지한다. 재조판 경로는
                    // 표 차원이 아니라 같은 컷의 첫 source unit이 앞 간격을 소유하는지 읽는다.
                    let keep_spacing = cut_units.is_some_and(|(su, eu)| {
                        // A complete unit window is the same cell flow as the
                        // uncut path. Only an actual fragment preserves spacing
                        // that column-top trimming would otherwise discard.
                        let is_fragment = su > 0 || eu < self.cell_units(cell, table, styles).len();
                        (is_fragment
                            && self.cell_cut_owns_reflow_paragraph_start(
                                cell, table, styles, su, cp_idx,
                            ))
                            || (su > 0
                                && !has_preceding_text
                                && start_line == 0
                                && !(table.row_count == 1 && table.col_count == 1))
                    });
                    let previous_keep_spacing =
                        self.keep_continuation_column_top_spacing_before.get();
                    self.keep_continuation_column_top_spacing_before
                        .set(keep_spacing);
                    if single_column_snap_spacing_before {
                        self.reapply_snap_anchored_spacing_before.set(true);
                    }
                    let wrap_anchor = stored_square_picture_wrap_anchor_for_para(cell, cp_idx);
                    // 측정과 같은 첫 저장 띠를 column-top 경로에서 한 번 소비한다.
                    // 단 설정·책갈피처럼 배치 상자가 없는 메타데이터는 그 소비를 막지 않는다.
                    // 각주·미주는 별도 흐름을 소유하며 본문에는 표지만 남긴다.
                    // 표지가 있다는 이유로 셀 본문의 저장 앞 띠를 버리지 않는다.
                    // 별도 저장 원점이 이미 띠를 품는 스냅·선형 셀은 기존 경로를 쓴다.
                    let allow_first_stored_lead = cp_idx == 0
                        && start_line == 0
                        && source_controls.iter().all(|control| {
                            matches!(control, Control::Footnote(_) | Control::Endnote(_))
                                || crate::renderer::composer::control_is_width_neutral_marker(
                                    control,
                                )
                        })
                        && single_column_flow.is_none()
                        && !preserve_linear_single_cell_vpos
                        && crate::renderer::cell_paragraph_spacing::paragraph_before(
                            para,
                            cp_idx,
                            styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |style| style.spacing_before),
                            self.dpi,
                        )
                        .stored_lead
                            > 0.0;
                    // 쌓인 그림 때문에 실제로 내려간 문단만 고친다(다른 문단의 앵커는 그대로).
                    if let Some((sequential_y, top)) = square_stack_text_top {
                        if top > sequential_y {
                            para_y = para_y.max(top);
                        }
                    }
                    let picture_closing_line = self
                        .stored_partitioned_picture_closing_line(cell, table, styles, cut_units);
                    let lines_before = cell_node.children.len();
                    para_y = self.layout_composed_paragraph_in_frame(
                        reflow_lead,
                        tree,
                        &mut cell_node,
                        composed_for_layout,
                        styles,
                        &inner_area,
                        picture_closing_line
                            .map_or(para_y, |(origin, _)| cell_y + pad_top + origin),
                        start_line,
                        end_line,
                        section_index,
                        cp_idx,
                        Some(cell_context.clone()),
                        !matches!(effective_align, VerticalAlign::Top) && !allow_first_stored_lead,
                        is_last_para,
                        0.0,
                        Some(para),
                        Some(bin_data_content),
                        wrap_anchor.as_ref(),
                        false,
                        false,
                        (picture_closing_line.is_some()
                            || crate::renderer::cell_paragraph_spacing::nested_closing_line_fills_frame(
                                table, cell, cp_idx, styles, self.dpi,
                            ))
                        .then_some(super::ParagraphVerticalSpacing {
                                before: 0.0,
                                after: 0.0,
                            })
                            .or_else(|| {
                                stored_linear_spacing_before.map(|before| {
                                    super::ParagraphVerticalSpacing {
                                        before,
                                        after: if end_line == composed_for_layout.lines.len() {
                                            styles
                                                .para_styles
                                                .get(para.para_shape_id as usize)
                                                .map_or(0.0, |style| style.spacing_after.max(0.0))
                                        } else {
                                            0.0
                                        },
                                    }
                                })
                            }),
                        picture_closing_line.map(|(origin, _)| {
                            cell_y + pad_top + origin
                                - hwpunit_to_px(para.line_segs[0].vertical_pos, self.dpi)
                        }),
                        cell.line_wrap == crate::model::table::CELL_LINE_WRAP_SQUEEZE,
                    );
                    if start_line == 0 && end_line > start_line {
                        para_first_line_top = cell_node.children[lines_before..]
                            .iter()
                            .find(|node| {
                                matches!(
                                    node.node_type,
                                    crate::renderer::render_tree::RenderNodeType::TextLine(_)
                                )
                            })
                            .map(|node| node.bbox.y);
                    }
                    if collapse_stored_wrap_spacers && start_line == 0 && end_line > start_line {
                        if let Some(step) = stored_square_picture_empty_anchor_advance(
                            cell, cp_idx, styles, self.dpi,
                        ) {
                            para_y += hwpunit_to_px(step, self.dpi);
                        }
                    }
                    self.keep_continuation_column_top_spacing_before
                        .set(previous_keep_spacing);

                    let has_visible_text = composed
                        .lines
                        .iter()
                        .any(|line| line.runs.iter().any(|run| !run.text.trim().is_empty()));
                    if has_visible_text {
                        has_preceding_text = true;
                    }
                } else {
                    // has_table_ctrl: 표가 포함된 문단
                    // LINE_SEG vpos가 문단 위치를 정확히 지정하므로,
                    // 추가 spacing 없이 para_y를 그대로 사용.
                }

                let mut stored_exclusion_successor = None;
                // 이 문단의 컨트롤(이미지/도형/중첩테이블) 배치
                // 제목행 반복 셀에서는 컨트롤을 건너뜀 (이미지/도형 중복 방지)
                if !is_repeated_header_cell {
                    let para_alignment = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map(|s| s.alignment)
                        .unwrap_or(Alignment::Left);

                    // 인라인 컨트롤의 시작 X 위치 (정렬 기반)
                    //
                    // [#6122] 개체 폭 합이 칸 내폭을 넘으면 아래 배치 루프가 저장
                    // lineseg 에 맞춰 줄을 나눈다 — 그때 첫 줄의 폭은 합이 아니라 첫
                    // 개체의 폭이다. 합으로 잡으면 `.max(0.0)` 이 0 이 되어 가운데
                    // 정렬 그림이 칸 왼쪽 끝에 붙었다.
                    let first_inline_width = source_controls
                        .iter()
                        .find_map(|ctrl| match ctrl {
                            Control::Picture(pic) if pic.common.treat_as_char => {
                                Some(hwpunit_to_px(pic.common.width as i32, self.dpi))
                            }
                            Control::Shape(shape) if shape.common().treat_as_char => {
                                Some(hwpunit_to_px(
                                    crate::renderer::composer::inline_shape_occupied_size_hu(shape)
                                        .0,
                                    self.dpi,
                                ))
                            }
                            Control::Equation(eq) => Some(hwpunit_to_px(
                                crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                    .occupied_width_hwp(),
                                self.dpi,
                            )),
                            _ => None,
                        })
                        .map(|width| width.min(inner_area.width))
                        .unwrap_or(total_inline_width);
                    let inline_align_width = if !unstored_tac_rows.is_empty() {
                        tac_line_widths
                            .first()
                            .copied()
                            .unwrap_or(total_inline_width)
                    } else if total_inline_width > inner_area.width + INLINE_WRAP_WIDTH_EPSILON_PX
                        && para.line_segs.len() > 1
                    {
                        first_inline_width
                    } else {
                        total_inline_width
                    };
                    // 이 지점에서 일반 표와 부분 표의 배치가 달랐다. 일반 경로는 그림만 있는 글자처럼 취급 개체를
                    // 저장 LINE_SEG 슬롯에 대응시키지만, 이 대체 경로는 모든 그림을 첫 슬롯에 누적했다.
                    // 이 상태는 빈 텍스트 런의 대체 경로 안에서만 유지한다.
                    // 텍스트가 있거나 같은 줄에 있는 글자처럼 취급 개체는 기존 경로로 처리한다.
                    let all_runs_empty = composed.lines.iter().all(|line| line.runs.is_empty());
                    let para_margin_left = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map(|style| style.margin_left)
                        .unwrap_or(0.0);
                    let para_margin_right = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map(|style| style.margin_right)
                        .unwrap_or(0.0);
                    let para_indent = styles
                        .para_styles
                        .get(para.para_shape_id as usize)
                        .map(|style| style.indent)
                        .unwrap_or(0.0);
                    let mut empty_tac_seq_index = 0usize;
                    let mut empty_tac_current_line = 0usize;
                    // 첫 줄도 일반 표와 같은 문단 여백과 들여쓰기를 쓴다.
                    let first_line_left =
                        inner_area.x + effective_margin_left_line(para_margin_left, para_indent, 0);
                    let mut inline_x = match para_alignment {
                        Alignment::Center | Alignment::Distribute => {
                            inner_area.x + (inner_area.width - inline_align_width).max(0.0) / 2.0
                        }
                        Alignment::Right => {
                            inner_area.x + (inner_area.width - inline_align_width).max(0.0)
                        }
                        _ => first_line_left,
                    };
                    let first_tac_width = tac_line_widths
                        .first()
                        .copied()
                        .unwrap_or(total_inline_width);
                    let picture_lines_own_columns =
                        single_column_flow.as_ref().is_some_and(|flow| {
                            flow.line_area(cp_idx, 0, &inner_area, self.dpi).is_some()
                        });
                    let picture_line_area = |line: usize| {
                        single_column_flow
                            .as_ref()
                            .and_then(|flow| flow.line_area(cp_idx, line, &inner_area, self.dpi))
                            .unwrap_or(inner_area)
                    };
                    let mut empty_tac_x = match para_alignment {
                        Alignment::Center | Alignment::Distribute => {
                            let line_area = picture_line_area(0);
                            line_area.x + (line_area.width - first_tac_width).max(0.0) / 2.0
                        }
                        Alignment::Right => {
                            let margin_right = styles
                                .para_styles
                                .get(para.para_shape_id as usize)
                                .map_or(0.0, |style| style.margin_right);
                            let right_edge =
                                super::table_inline_picture_origin::picture_only_saved_right_edge(
                                    para,
                                    inner_area.width,
                                    margin_right,
                                    self.dpi,
                                )
                                .unwrap_or(inner_area.width);
                            inner_area.x + (right_edge - first_tac_width).max(0.0)
                        }
                        _ => first_line_left,
                    };
                    let picture_paragraph_origin =
                        super::table_inline_picture_origin::rendered_picture_paragraph_origin(
                            &cell_node,
                            para,
                            section_index,
                            cp_idx,
                        )
                        .unwrap_or(para_y_before_compose);
                    let mut empty_tac_y = picture_paragraph_origin;
                    // [#6122] 텍스트를 가진 문단의 인라인 TAC 개체 폴백은 저장 lineseg 를
                    // 보지 않고 x 만 누적해 왔다 — 폭 초과 개행을 위해 현재 줄과 그 줄의
                    // 흐름 y 를 함께 들고 간다.
                    // 정렬과 여백으로 이동한 시작점은 이미 놓인 개체의 폭이 아니다.
                    let mut inline_line_start = inline_x;
                    let mut inline_tac_line = 0usize;
                    let mut inline_tac_y = picture_paragraph_origin;
                    // 폭 초과로 줄을 내린 개체의 하단(#6122). 쪽 분할 칸의 단독 TAC
                    // 그림(#6114)도 같은 값으로 흐름을 민다 — 일반 칸까지 밀면
                    // 칸 상자 밖 글이 아래 본문과 겹친다.
                    let split_cell_tac_flow = cut_units.is_some();
                    let mut wrapped_tac_flow_bottom: Option<f64> = None;
                    let mut rendered_top_and_bottom_non_inline = false;
                    // [#7418] 이 조각이 중첩 표를 **끝까지** 그렸나 — host 줄간격은 표 뒤에만 선다.
                    let nested_row_count = source_controls.iter().find_map(|c| match c {
                        Control::Table(t) => Some(t.row_count as usize),
                        _ => None,
                    });
                    let mut nested_table_continues = nested_cursor_split
                        .as_ref()
                        .zip(nested_row_count)
                        .is_some_and(|(split, rows)| !split.terminal || split.end_row < rows)
                        || nested_cut_rows
                            .zip(nested_row_count)
                            .is_some_and(|((_, end), rows)| end < rows);

                    let picture_slots = std::cell::OnceCell::new();
                    for (ctrl_idx, ctrl) in source_controls.iter().enumerate() {
                        match ctrl {
                            Control::Picture(pic) => {
                                // 보완 paint도 원본 줄 창의 그림 소유를 소비한다.
                                // 앞 공백 줄만 선택된 조각은 뒤 줄의 TAC 그림을 그리지 않는다.
                                if pic.common.treat_as_char
                                    && inline_picture_owned_by_line_window(
                                        para,
                                        ctrl_idx,
                                        start_line..end_line,
                                        cut_units.map(|_| composed),
                                    )
                                    .is_some_and(|owned| !owned)
                                {
                                    continue;
                                }
                                let visible_non_inline_control =
                                    cut_units.map_or(true, |(su, eu)| {
                                        self.cell_cut_starts_non_inline_control(
                                            cell, table, styles, su, eu, cp_idx, ctrl_idx,
                                        )
                                    });
                                let fragment_owned_square_flow =
                                    self.profile.get().hwp5_stored_pagination_layout()
                                        && !control_owned_empty
                                        && cut_units.is_some()
                                        && visible_non_inline_control
                                        && pic.common.flow_with_text
                                        && matches!(
                                            pic.common.text_wrap,
                                            crate::model::shape::TextWrap::Square
                                        );
                                if !pic.common.treat_as_char
                                    && cut_units.is_some()
                                    && !visible_non_inline_control
                                {
                                    continue;
                                }
                                if pic.common.treat_as_char {
                                    let pic_w = hwpunit_to_px(pic.common.width as i32, self.dpi);
                                    // 줄 끝 그림도 inline 경로에서 그릴 수 있다. 일반 셀과
                                    // 같이 실제 배치 기록을 확인해 보완 경로의 중복을 막는다.
                                    let will_render_inline = tree
                                        .get_inline_shape_position(
                                            section_index,
                                            cp_idx,
                                            ctrl_idx,
                                            Some(&cell_context),
                                        )
                                        .is_some();
                                    if !will_render_inline {
                                        // 저장 글줄은 공백과 개체를 함께 소유한다.
                                        // 인라인 표와 같은 순서의 펜 위치를 사용하며, 앞 텍스트와
                                        // 분리해 그림만 독립적으로 가운데 정렬하지 않는다.
                                        let stored_picture_left = tree
                                            .take_cell_picture_left(
                                                &cell_node,
                                                section_index,
                                                cp_idx,
                                                ctrl_idx,
                                            )
                                            .or_else(|| {
                                                self.stored_inline_control_pen(
                                                    para,
                                                    &composed,
                                                    ctrl_idx,
                                                    styles,
                                                    &inner_area,
                                                )
                                                .map(|pen| {
                                                    pen + hwpunit_to_px(
                                                        pic.common.margin.left as i32,
                                                        self.dpi,
                                                    )
                                                })
                                            })
                                            // 줄마다 단이 다른 그림은 그 줄의 단 영역이 원점이다.
                                            .filter(|_| !picture_lines_own_columns);
                                        if all_runs_empty && para.line_segs.len() > 1 {
                                            let target_line = cut_units
                                                .and_then(|_| {
                                                    control_lines.as_ref()?.get(ctrl_idx).copied()
                                                })
                                                .unwrap_or_else(|| {
                                                    empty_tac_seq_index
                                                        .min(para.line_segs.len() - 1)
                                                });
                                            empty_tac_seq_index += 1;
                                            if target_line > empty_tac_current_line {
                                                empty_tac_current_line = target_line;
                                                let line_width = tac_line_widths
                                                    .get(target_line)
                                                    .copied()
                                                    .unwrap_or(0.0);
                                                let line_margin = effective_margin_left_line(
                                                    para_margin_left,
                                                    para_indent,
                                                    target_line,
                                                );
                                                let line_area = picture_line_area(target_line);
                                                empty_tac_x = match para_alignment {
                                                    Alignment::Center | Alignment::Distribute => {
                                                        line_area.x
                                                            + (line_area.width - line_width)
                                                                .max(0.0)
                                                                / 2.0
                                                    }
                                                    Alignment::Right => {
                                                        line_area.x
                                                            + (line_area.width - line_width)
                                                                .max(0.0)
                                                    }
                                                    _ => line_area.x + line_margin,
                                                };
                                                let first_vpos = para
                                                    .line_segs
                                                    .first()
                                                    .map(|line| line.vertical_pos)
                                                    .unwrap_or(0);
                                                if let Some(segment) =
                                                    para.line_segs.get(target_line)
                                                {
                                                    empty_tac_y = picture_paragraph_origin
                                                        + hwpunit_to_px(
                                                            segment.vertical_pos - first_vpos,
                                                            self.dpi,
                                                        );
                                                }
                                            }
                                            let pic_h =
                                                hwpunit_to_px(pic.common.height as i32, self.dpi);
                                            let clamped_w = pic_w.min(inner_area.width);
                                            let clamped_h = if pic_w > 0.0 {
                                                pic_h * (clamped_w / pic_w)
                                            } else {
                                                pic_h
                                            };
                                            let (margin_t, margin_b) =
                                                super::table_inline_picture_origin::stored_line_picture_margins(
                                                    para,
                                                    empty_tac_current_line,
                                                    pic,
                                                )
                                                .map_or((0.0, 0.0), |(top, bottom)| {
                                                    (
                                                        hwpunit_to_px(top, self.dpi),
                                                        hwpunit_to_px(bottom, self.dpi),
                                                    )
                                                });
                                            let pic_area = LayoutRect {
                                                x: stored_picture_left.unwrap_or(empty_tac_x),
                                                y: empty_tac_y + margin_t,
                                                width: clamped_w,
                                                height: clamped_h,
                                            };
                                            self.layout_cell_inline_picture(
                                                tree,
                                                &mut cell_node,
                                                pic,
                                                &pic_area,
                                                bin_data_content,
                                                section_index,
                                                ctrl_idx,
                                                Some(&cell_context),
                                                styles,
                                                &cell.paragraphs[cp_idx],
                                                &picture_slots,
                                            );
                                            if split_cell_tac_flow {
                                                wrapped_tac_flow_bottom = Some(
                                                    wrapped_tac_flow_bottom
                                                        .unwrap_or(f64::MIN)
                                                        .max(
                                                            empty_tac_y
                                                                + margin_t
                                                                + clamped_h
                                                                + margin_b,
                                                        ),
                                                );
                                            }
                                            empty_tac_x += clamped_w;
                                            continue;
                                        }
                                        // 단독 이미지(텍스트 없는 문단): 직접 렌더링
                                        let pic_h =
                                            hwpunit_to_px(pic.common.height as i32, self.dpi);
                                        // [Task #477] 셀 폭 초과 시 비율 유지 클램프
                                        let clamped_w = pic_w.min(inner_area.width);
                                        let clamped_h = if pic_w > 0.0 {
                                            pic_h * (clamped_w / pic_w)
                                        } else {
                                            pic_h
                                        };
                                        // [#6122] 이미 이 줄에 개체가 있고 폭 합이 칸 내폭을
                                        // 넘으면 한글은 다음 줄로 내린다 — 저장 lineseg 가
                                        // 그 증거다(2181727 6쪽 [그림 7]: 줄 2개의 높이가
                                        // 각 그림 높이와 정확히 같다). 이 폴백은 저장 줄을
                                        // 보지 않고 x 만 누적해 둘째 그림이 칸·용지 밖으로
                                        // 나갔다(#4370·#6101 과 같은 인라인 개체 폭 초과
                                        // 미개행 계열).
                                        let unstored_slot_row = unstored_tac_rows
                                            .iter()
                                            .find(|slot| slot.control == ctrl_idx)
                                            .map(|slot| slot.row)
                                            .filter(|&row| row > inline_tac_line);
                                        let wrapped_to_next_line = unstored_slot_row.is_some()
                                            || (inline_x
                                                > inline_line_start + INLINE_WRAP_WIDTH_EPSILON_PX
                                                && inline_x + clamped_w
                                                    > inner_area.x
                                                        + inner_area.width
                                                        + INLINE_WRAP_WIDTH_EPSILON_PX
                                                && inline_tac_line + 1 < para.line_segs.len());
                                        if wrapped_to_next_line {
                                            inline_tac_line =
                                                unstored_slot_row.unwrap_or(inline_tac_line + 1);
                                            let line_margin = effective_margin_left_line(
                                                para_margin_left,
                                                para_indent,
                                                inline_tac_line,
                                            );
                                            let line_w = if unstored_slot_row.is_some() {
                                                tac_line_widths
                                                    .get(inline_tac_line)
                                                    .copied()
                                                    .unwrap_or(clamped_w)
                                            } else {
                                                clamped_w
                                            };
                                            inline_x = match para_alignment {
                                                Alignment::Center | Alignment::Distribute => {
                                                    inner_area.x
                                                        + (inner_area.width - line_w).max(0.0) / 2.0
                                                }
                                                Alignment::Right => {
                                                    inner_area.x
                                                        + (inner_area.width - line_w).max(0.0)
                                                }
                                                _ => inner_area.x + line_margin,
                                            };
                                            inline_line_start = inline_x;
                                            let first_vpos = para
                                                .line_segs
                                                .first()
                                                .map(|line| line.vertical_pos)
                                                .unwrap_or(0);
                                            if let Some(segment) =
                                                para.line_segs.get(inline_tac_line)
                                            {
                                                inline_tac_y = picture_paragraph_origin
                                                    + hwpunit_to_px(
                                                        segment.vertical_pos - first_vpos,
                                                        self.dpi,
                                                    );
                                            } else if let Some(top) =
                                                unstored_tac_row_tops.get(inline_tac_line)
                                            {
                                                inline_tac_y = picture_paragraph_origin + top;
                                            }
                                        }
                                        let has_unstored_slot = unstored_tac_rows
                                            .iter()
                                            .any(|slot| slot.control == ctrl_idx);
                                        let (margin_l, margin_r, margin_t, margin_b) =
                                            if has_unstored_slot && stored_picture_left.is_none() {
                                                super::paragraph_layout::tac_object_outer_margins_px(
                                                    &pic.common,
                                                    self.dpi,
                                                )
                                            } else {
                                                super::table_inline_picture_origin::stored_line_picture_margins(
                                                    para,
                                                    inline_tac_line,
                                                    pic,
                                                )
                                                .map_or((0.0, 0.0, 0.0, 0.0), |(top, bottom)| {
                                                    (
                                                        0.0,
                                                        0.0,
                                                        hwpunit_to_px(top, self.dpi),
                                                        hwpunit_to_px(bottom, self.dpi),
                                                    )
                                                })
                                            };
                                        // [#4068] `#2004` 정규화가 부동 그림 스택을 인라인으로
                                        // 재분류하며 버린 `horzOffset` 을 되살린다.
                                        let pic_area = LayoutRect {
                                            x: stored_picture_left.unwrap_or(inline_x + margin_l)
                                                + inline_para_horizontal_offset_px(
                                                    &pic.common,
                                                    para,
                                                    self.dpi,
                                                ),
                                            y: inline_tac_y + margin_t,
                                            width: clamped_w,
                                            height: clamped_h,
                                        };
                                        // [Task #1151 v4] 셀 안 inline picture (partial 표 path).
                                        self.layout_cell_inline_picture(
                                            tree,
                                            &mut cell_node,
                                            pic,
                                            &pic_area,
                                            bin_data_content,
                                            section_index,
                                            ctrl_idx,
                                            Some(&cell_context),
                                            styles,
                                            &cell.paragraphs[cp_idx],
                                            &picture_slots,
                                        );
                                        if split_cell_tac_flow || wrapped_to_next_line {
                                            wrapped_tac_flow_bottom = Some(
                                                wrapped_tac_flow_bottom.unwrap_or(f64::MIN).max(
                                                    inline_tac_y + margin_t + clamped_h + margin_b,
                                                ),
                                            );
                                        }
                                        inline_x += margin_l + clamped_w + margin_r;
                                        continue;
                                    }
                                    inline_x += pic_w;
                                } else {
                                    // 비인라인 이미지: TopAndBottom+Para 는 row height 증가와
                                    // 무관하게 LINE_SEG 기준 anchor 를 유지한다.
                                    let top_and_bottom_para = matches!(
                                        pic.common.text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    ) && matches!(
                                        pic.common.vert_rel_to,
                                        crate::model::shape::VertRelTo::Para
                                    );
                                    // #1921 p8: 빈 top-anchored 문단 안에 Square 부동 그림과
                                    // TAC 그림이 함께 있으면 compose가 TAC 높이만큼 para_y를
                                    // advance한다. Square 그림의 Para 기준은 advance 후 위치가
                                    // 아니라 그 문단이 시작한 physical cell content top이다.
                                    // vpos>0으로 실제로 밀린 빈 줄(#2226)과 일반 Square 셀은
                                    // 이 조건에 포함하지 않는다.
                                    let empty_top_anchored_square_with_inline_sibling = para
                                        .text
                                        .trim()
                                        .is_empty()
                                        && para
                                            .line_segs
                                            .first()
                                            .is_some_and(|seg| seg.vertical_pos == 0)
                                        && pic.common.flow_with_text
                                        && matches!(
                                            pic.common.text_wrap,
                                            crate::model::shape::TextWrap::Square
                                        )
                                        && source_controls.iter().any(|ctrl| {
                                            matches!(
                                                ctrl,
                                                Control::Picture(sibling) if sibling.common.treat_as_char
                                            )
                                        });
                                    let parallel_picture_owner = fragment_owned_square_flow
                                        && crate::renderer::float_placement::parallel_cell_picture_band_height(
                                            para, self.dpi,
                                        ).is_some();
                                    // 저장 줄 없는 칸에서 뒤 글줄을 그림 아래로 내리는 호스트의 그림.
                                    let square_floor_host_picture = square_stack_text_top.is_some()
                                        && !pic.common.treat_as_char
                                        && matches!(
                                            pic.common.text_wrap,
                                            crate::model::shape::TextWrap::Square
                                        )
                                        && crate::renderer::para_has_no_stored_line_segs(para)
                                        && crate::renderer::float_placement::cell_paragraph_square_text_obstacles(
                                            &cell.paragraphs, cp_idx, self.dpi,
                                        )
                                        .is_some();
                                    let anchor_y = if parallel_picture_owner
                                        || empty_top_anchored_square_with_inline_sibling
                                    {
                                        if parallel_picture_owner {
                                            para_y_before_compose
                                        } else {
                                            cell_y + pad_top
                                        }
                                    } else if stored_square_picture_has_adjacent_text(
                                        cell, cp_idx, ctrl_idx,
                                    ) {
                                        para_y_before_compose
                                    } else if top_and_bottom_para {
                                        if cut_units.is_some() && visible_non_inline_controls {
                                            // continuation 조각에 개체 flow 유닛이 실제 포함된 경우
                                            // 원본 line_seg vertical_pos 는 전체 셀 내부 좌표다. 그대로
                                            // 쓰면 다음 쪽 상단에 와야 할 그림이 조각 하단으로 밀린다.
                                            para_y_before_compose
                                        } else if let Some(origin) =
                                            crate::renderer::float_placement::stored_cell_picture_pushed_line_origin_hu(
                                                &cell.paragraphs, cp_idx, &pic.common,
                                            )
                                        {
                                            // [#8737] 그림이 자기 앵커 줄을 민 저장 형상: 그림은
                                            // 밀린 줄이 아니라 문단 시작에 있다. 잘리지 않은
                                            // 셀은 세로 정렬이 저장 내용 묶음 전체를 옮긴다.
                                            let shift = if cut_units.is_none() {
                                                crate::renderer::float_placement::stored_cell_block_align_shift(
                                                    effective_align,
                                                    inner_height,
                                                    &cell.paragraphs,
                                                    self.dpi,
                                                )
                                            } else {
                                                0.0
                                            };
                                            cell_y + pad_top + shift + hwpunit_to_px(origin, self.dpi)
                                        } else {
                                            para.line_segs
                                                .first()
                                                .filter(|seg| seg.vertical_pos >= 0)
                                                .map(|seg| {
                                                    cell_y
                                                        + pad_top
                                                        + hwpunit_to_px(seg.vertical_pos, self.dpi)
                                                })
                                                .unwrap_or(para_y_before_compose)
                                        }
                                    } else if control_owned_empty {
                                        para_y_before_compose
                                    } else if let Some(top) = para_first_line_top.filter(|_| {
                                        // 원본 HWP5 조각 소유 Square 흐름은 아래에서 오프셋 없이
                                        // 흐름 커서를 쓰는 별도 계약이라 그대로 둔다.
                                        !fragment_owned_square_flow
                                            && matches!(
                                                pic.common.vert_rel_to,
                                                crate::model::shape::VertRelTo::Para
                                            )
                                    }) {
                                        // 문단 기준 개체의 원점은 그 문단의 위(첫 줄 상단)다.
                                        // 문단 줄을 모두 구성한 뒤의 `para_y` 는 문단 끝이라
                                        // 그림을 줄 높이만큼 끌어내렸다 — 한/글 2024 PDF
                                        // 36308670 2쪽 빈 문단 1100HU=14.67px.
                                        top
                                    } else if square_floor_host_picture {
                                        // 저장 줄 없는 칸에서 뒤 글줄을 그림 아래로 내리는 호스트의
                                        // 그림은 문단 위가 원점이다(뒤 글은 위 바닥 규칙이 민다).
                                        // 구성 뒤 `para_y` 는 호스트 빈 줄 하나를 지난 자리다.
                                        para_y_before_compose
                                    } else if start_line == 0
                                        && end_line == 0
                                        && uncut_control_only_nested_table
                                        && para.line_segs.is_empty()
                                        && matches!(
                                            pic.common.vert_rel_to,
                                            crate::model::shape::VertRelTo::Para
                                        )
                                        && !cell.paragraphs[cp_idx + 1..].iter().any(|next| {
                                            next.text.chars().any(|ch| !ch.is_whitespace())
                                        })
                                    {
                                        // 저장 줄 없는 개체 전용 문단은 줄 수가 0 이라 첫 줄
                                        // 상단이 기록되지 않는다. 구성 뒤 `para_y` 는 빈 문단
                                        // 줄 하나를 지난 자리라, 문단 위를 원점으로 쓴다.
                                        //
                                        // 같은 칸에서 뒤에 글 문단이 오면 그 글은 한/글에서
                                        // 그림 아래로 밀리지만, 이 경로는 저장 줄 사다리가
                                        // 없는 뒤 문단을 그림 아래로 밀지 못한다. 그림만
                                        // 문단 위로 올리면 뒤 글을 덮으므로 그 경우는 종전
                                        // 원점을 둔다.
                                        para_y_before_compose
                                    } else {
                                        para_y
                                    };
                                    let anchor_y =
                                        super::table_inline_picture_origin::rendered_overlay_picture_origin(
                                            &cell_node, para, ctrl_idx, section_index, cp_idx, anchor_y,
                                        ).unwrap_or(anchor_y);
                                    // 음수 세로 오프셋은 칸 내용 위까지 그림을 올린다(높이 측정과 같은 값).
                                    let single_square_picture = source_controls
                                        .iter()
                                        .filter(|c| matches!(c, Control::Picture(p) if !p.common.treat_as_char))
                                        .count()
                                        == 1;
                                    let anchor_y = if square_floor_host_picture
                                        && single_square_picture
                                    {
                                        let room_above = square_stack_floor
                                            .content_top()
                                            .map_or(0.0, |top| para_y_before_compose - top);
                                        anchor_y
                                            + crate::renderer::float_placement::cell_square_host_picture_lift(
                                                &pic.common,
                                                room_above,
                                                self.dpi,
                                            )
                                    } else {
                                        anchor_y
                                    };
                                    // 칸 문단 기준 어울림 개체의 음수 오프셋은 측정 프레임 위
                                    // 공간을 만들지 않는다 — 일반 표 경로와 같은 계약
                                    // (`cell_wrap_vertical_offset_hu`).
                                    let flow_offset =
                                        crate::renderer::float_placement::cell_wrap_vertical_offset_hu(
                                            &pic.common,
                                        );
                                    let square_flow_common = (flow_offset
                                        != crate::renderer::float_placement::signed_hwpunit(
                                            pic.common.vertical_offset,
                                        ))
                                    .then(|| {
                                        let mut c = pic.common.clone();
                                        c.vertical_offset = flow_offset as u32;
                                        c
                                    });
                                    let pic_w = hwpunit_to_px(pic.common.width as i32, self.dpi);
                                    let pic_h = hwpunit_to_px(pic.common.height as i32, self.dpi);
                                    let unrestricted_take_place_cell_float =
                                        crate::renderer::float_placement::unrestricted_cell_float(
                                            &pic.common,
                                        );
                                    let picture_anchor_y = if unrestricted_take_place_cell_float {
                                        anchor_y
                                            - pic_h
                                            - hwpunit_to_px(
                                                pic.common.vertical_offset as i32,
                                                self.dpi,
                                            )
                                    } else {
                                        anchor_y
                                    };
                                    let cell_area = LayoutRect {
                                        y: picture_anchor_y,
                                        height: (inner_area.height
                                            - (picture_anchor_y - inner_area.y))
                                            .max(0.0),
                                        ..inner_area
                                    };
                                    let picture_box = paragraph_picture_band
                                        .as_ref()
                                        .and_then(|band| band.boxes.get(ctrl_idx));
                                    // 저장 줄이 없는 글자 없는 문단도 앞 내용 뒤에 놓이면 그 문단 원점이
                                    // 곧 자리차지 그림의 자리다(일반 표 경로와 같은 계약).
                                    let no_ls_paragraph_owned_picture = top_and_bottom_para
                                        && pic.common.flow_with_text
                                        && pic.common.vert_align
                                            == crate::model::shape::VertAlign::Top
                                        && crate::renderer::para_has_no_stored_line_segs(para)
                                        && para.text.trim().is_empty()
                                        && owns_paragraph_entry
                                        && start_line == 0;
                                    let paragraph_owned_picture = ((picture_box.is_some()
                                        && owns_paragraph_entry
                                        && start_line == 0
                                        && end_line > start_line
                                        && crate::renderer::float_placement::signed_hwpunit(
                                            pic.common.vertical_offset,
                                        ) >= 0)
                                        || no_ls_paragraph_owned_picture)
                                        && crate::renderer::float_placement::picture_host_follows_cell_content(
                                            &cell.paragraphs, cp_idx,
                                        );
                                    // 칸은 그림의 소유 경로일 뿐 `쪽`·`종이` 기준 영역이 아니다(#9833).
                                    let (page_body_rect, paper_rect) = self.page_reference_rects();
                                    let object_area = super::table_cell_content::cell_object_area(
                                        &pic.common,
                                        para,
                                        &cell_area,
                                        styles,
                                    );
                                    let (pic_x, pic_y) = self.compute_object_position(
                                        square_flow_common.as_ref().unwrap_or(&pic.common),
                                        picture_box.map_or(pic_w, |frame| frame.width),
                                        picture_box.map_or(pic_h, |frame| frame.height),
                                        &object_area,
                                        &inner_area,
                                        &page_body_rect,
                                        &paper_rect,
                                        picture_anchor_y,
                                        para_alignment,
                                    );
                                    // [Issue #2071] 셀 vertical_align 존중 (table_layout.rs 동일 수정).
                                    // 한컴은 셀 앵커 자리차지 그림을 **셀 valign 으로만** 배치하고
                                    // 그림 자체 pos vert_align 은 무시한다. compute_object_position
                                    // 은 그림 pos vert_align 을 따르므로 콘텐츠 box·그림 높이 기준
                                    // 셀 valign 위치를 강제한다.
                                    let pic_y = if crate::renderer::float_placement::page_anchored_cell_object(&pic.common) {
                                        // 쪽·종이 기준 그림은 칸 세로 정렬·흐름과 무관하게 용지 좌표에 놓인다.
                                        pic_y
                                    } else if let Some(band) = reflow_lead.filter(|band| band.control == ctrl_idx) {
                                        band.picture_top(&cell_node, section_index, cp_idx, para_y)
                                    } else if continued_square_picture == Some(cp_idx) {
                                        // 이어진 조각이 그림 띠보다 크면 남는 높이를 칸 세로 정렬로 나눈다
// (HACCP 연구보고서 40쪽 pi=633: 조각 162px, 범례 그림 126px, 가운데 정렬 18px).
{ let slack = (inner_height - pic_h - hwpunit_to_px(i32::from(pic.common.margin.bottom), self.dpi)).max(0.0);
cell_y + pad_top + match cell.vertical_align {
    crate::model::table::VerticalAlign::Top => 0.0,
    crate::model::table::VerticalAlign::Center => slack / 2.0,
    crate::model::table::VerticalAlign::Bottom => slack,
} }

                                    } else if fragment_owned_square_flow {
                                        // 조각의 원점에도 측정이 사용한 양수 흐름 앞 공간을
                                        // 보존한다. 이전 쪽의 음수 offset만 공통 판정으로
                                        // 제거하며 원본의 양수 변위를 함께 버리지 않는다.
                                        picture_anchor_y
                                            + hwpunit_to_px(
                                                crate::renderer::float_placement::cell_wrap_vertical_offset_hu(&pic.common),
                                                self.dpi,
                                            )
                                    } else if paragraph_owned_picture {
                                        // 현재 조각이 소유한 호스트 줄의 실제 원점이다.
                                        // 저장 전체 셀 vpos나 셀 상단으로 덮어쓰지 않는다.
                                        para_first_line_top.unwrap_or(para_y_before_compose)
                                            + hwpunit_to_px(
                                                crate::renderer::float_placement::topbottom_flow_vertical_offset_hu(&pic.common),
                                                self.dpi,
                                            )
                                    } else if let Some(offset) = (!cell_was_split && !is_rowbreak_straddle)
                                        .then(|| self.stored_picture_only_cell_alignment_offset(
                                            table, cell, styles, inner_height, effective_align,
                                        ))
                                        .flatten()
                                    {
                                        cell_y + pad_top + offset
                                    } else if let Some(frame) = (!cell_was_split
                                        && !is_rowbreak_straddle)
                                        .then(|| {
                                            crate::renderer::float_placement::stored_cell_flow_picture_frame(
                                                &cell.paragraphs,
                                                cp_idx,
                                                pic,
                                                !self.profile.get().session_edited()
                                                    && (self.profile.get().hwp5_stored_pagination_layout()
                                                        || self.profile.get().hwpx_stored_layout()),
                                            )
                                        })
                                        .flatten()
                                        .filter(|frame| frame.closed_by_next_line)
                                    {
                                        // 뒤 문단의 저장 줄이 닫은 그림 띠는 칸 내용 흐름의 일부다.
                                        // 정렬이 옮긴 내용 원점에서 저장 그림 상자 위끝을 쓴다
                                        // (일반 표 경로와 같은 계약).
                                        text_y_start + hwpunit_to_px(frame.top_hu, self.dpi)
                                    } else if top_and_bottom_para
                                        && pic.common.flow_with_text
                                        && !unrestricted_take_place_cell_float
                                        && !paragraph_owned_picture
                                    {
                                        let v_off = hwpunit_to_px(
                                            pic.common.vertical_offset as i32,
                                            self.dpi,
                                        );
                                        let content_top = cell_y + pad_top;
                                        // [#5734] 셀-valign 강제(#2071)는 그림이 셀의 첫
                                        // 콘텐츠일 때의 계약이다. 다문단 셀에서 한글은 앵커
                                        // 문단의 저장 lineseg vpos 로 흐름 배치한다 —
                                        // 156684746 9쪽 왼쪽 칸: 그림 셋이 전부 셀 상단
                                        // 616~640px 에 포개졌고, 한글은 655.6→854.4 로
                                        // 차곡차곡 쌓는다. continuation 조각(su>0) 소유
                                        // 그림은 저장 vpos 가 전체 셀 좌표라 제외하고,
                                        // 첫 조각(su==0)은 셀 상단=조각 상단이라 유효하다.
                                        let stored_flow_vpos = ((self
                                            .profile
                                            .get()
                                            .hwp5_stored_pagination_layout()
                                            || self.profile.get().hwpx_stored_layout())
                                            && !(cut_units.is_some_and(|(su, _)| su > 0)
                                                && visible_non_inline_controls))
                                            .then(|| para.line_segs.first())
                                            .flatten()
                                            .filter(|seg| seg.vertical_pos > 0)
                                            .map(|seg| {
                                                // [#8737] 자기 앵커 줄을 민 그림은 밀린 줄이
                                                // 아니라 문단 시작이 원점이다.
                                                crate::renderer::float_placement::stored_cell_picture_pushed_line_origin_hu(
                                                    &cell.paragraphs, cp_idx, &pic.common,
                                                )
                                                .map_or(
                                                    hwpunit_to_px(seg.vertical_pos, self.dpi),
                                                    |origin| {
                                                        let shift = if cut_units.is_none() {
                                                            crate::renderer::float_placement::stored_cell_block_align_shift(
                                                                effective_align,
                                                                inner_height,
                                                                &cell.paragraphs,
                                                                self.dpi,
                                                            )
                                                        } else {
                                                            0.0
                                                        };
                                                        shift + hwpunit_to_px(origin, self.dpi)
                                                    },
                                                )
                                            });
                                        if let Some(vpos_px) = stored_flow_vpos {
                                            content_top + vpos_px + v_off
                                        } else {
                                            // [#6782] **음수** 세로 오프셋이 그림을 칸 내용
                                            // 영역 **위로 통째로** 밀어내면 한/글은 그 오프셋을
                                            // 쓰지 않는다.
                                            //
                                            // 한/글 2020 오라클 실측
                                            // (`samples/issue6782/…-chemical-labeling-standards.hwp`
                                            // 77쪽 = idx 76, 표 `pi=118 ci=0` 의 `row=4 col=3` 칸,
                                            // 그림 `w=81.1 h=65.8`):
                                            //
                                            //   한/글 y = 235.9
                                            //   rhwp 종전 y = −233.4   ← 용지 위쪽 밖, 인쇄에서 소실
                                            //   이 가드   y = 238.7    (한/글과 2.8px)
                                            //
                                            //   voff −70,819HU = −944.25px, valign=Center 이므로
                                            //   232.1 + (79.05 − 65.8 − 944.25)/2 = −233.4.
                                            //
                                            // ⚠ **음수라고 무조건 버리면 안 된다.** `#5734`
                                            // (156684746 9쪽 왼쪽 칸)의 첫 그림도 저장 vpos 가
                                            // 0이라 이 갈래로 오는데 −1,079HU(14.4px)는
                                            // 적용되는 것이 정답이다(그 핀이 잠그고 있다).
                                            //
                                            //   #6782  y+h = −167.6 ≤ content_top 232.1  → 무시
                                            //   #5734  y+h =  701.1 >  content_top 631.0  → 적용
                                            //
                                            // ⚠ 이것은 "칸과 겹치는가"라는 일반 계약이 **아니다.**
                                            // Top/Center 의 아래쪽 이탈, Bottom 정렬에서 양수
                                            // 오프셋이 만드는 위쪽 이탈, 모든 정렬의 아래쪽 완전
                                            // 이탈은 이 갈래가 다루지 않는다. 오라클이 증명하는
                                            // 것이 음수 오프셋의 위쪽 이탈 하나뿐이라 이름·주석·
                                            // 시험을 그 범위로 맞췄다.
                                            //
                                            // 기준선이 실제 칸 상단(230.2)이 아니라 padding 뒤
                                            // `content_top`(232.1)인 것도 의도한 것이다 — 좌표를
                                            // 만드는 `place()` 가 `content_top` 을 기준점으로
                                            // 쓰므로 같은 기준으로 판정해야 부호가 뒤집히지 않는다.
                                            let aligned_visual_h =
                                                picture_box.map_or(pic_h, |frame| frame.height);
                                            let place = |off: f64| match effective_align {
                                                VerticalAlign::Top => content_top + off,
                                                VerticalAlign::Center => {
                                                    // 이어받는 셀도 측정에 쓰인 흐름 앞 공간으로
                                                    // 가운데를 정한다. 음수 저장값을 별도 이동으로
                                                    // 적용한 뒤 화면 이탈 여부로 되돌리지 않는다.
                                                    let flow_offset = hwpunit_to_px(
                                                        topbottom_flow_vertical_offset_hu(
                                                            &pic.common,
                                                        ),
                                                        self.dpi,
                                                    );
                                                    content_top
                                                        + (inner_height - aligned_visual_h
                                                            + flow_offset)
                                                            / 2.0
                                                }
                                                VerticalAlign::Bottom => {
                                                    content_top + inner_height
                                                        - aligned_visual_h
                                                        - off
                                                }
                                            };
                                            let with_offset = place(v_off);
                                            // 가운데 정렬은 위 공통 흐름 프레임에서 확정한다.
                                            // Top은 #5734처럼 작은 음수 오프셋이 실제 배치에
                                            // 쓰이므로 기존 완전 이탈 규칙을 유지한다.
                                            let escapes_above_cell_content = v_off < 0.0
                                                && !matches!(
                                                    effective_align,
                                                    VerticalAlign::Center
                                                )
                                                && with_offset + pic_h <= content_top;
                                            if escapes_above_cell_content {
                                                place(0.0)
                                            } else {
                                                with_offset
                                            }
                                        }
                                    } else {
                                        pic_y
                                    };
                                    // 같은 그림 띠의 공통 원점과 각 개체 오프셋을 소비한다.
                                    // 각 그림 높이로 하단을 역산하거나 화면 이탈 뒤에 되돌리지 않는다.
                                    let pic_y = stored_empty_picture_frame
                                        .map(|frame| {
                                            text_y_start
                                                - hwpunit_to_px(frame.line_offset_hu, self.dpi)
                                                + hwpunit_to_px(
                                                    frame.picture_band_origin_hu,
                                                    self.dpi,
                                                )
                                                + hwpunit_to_px(
                                                    pic.common.vertical_offset as i32,
                                                    self.dpi,
                                                )
                                        })
                                        .unwrap_or(pic_y);
                                    let deferred_band = self.cell_cut_owns_deferred_picture_band(
                                        cell, table, styles, cut_units, cp_idx,
                                    );
                                    let pic_x =
                                        pic_x + picture_box.map_or(0.0, |frame| frame.margin_left);
                                    let pic_y = if deferred_opening_picture_height.is_some() {
                                        let stacked_top = no_overlap_square_stack
                                            .as_ref()
                                            .and_then(|stack| {
                                                stack.members.iter().zip(&stack.boxes).find_map(
                                                    |(&member, &(_, _, top, _))| {
                                                        (member == ctrl_idx).then_some(top)
                                                    },
                                                )
                                            })
                                            .unwrap_or(0.0);
                                        cell_y + pad_top + stacked_top
                                    } else if deferred_band {
                                        para_y_before_compose
                                            + hwpunit_to_px(
                                                i32::from(pic.common.margin.top),
                                                self.dpi,
                                            )
                                    } else {
                                        pic_y + picture_box.map_or(0.0, |frame| frame.margin_top)
                                    };
                                    let pic_y = self
                                        .stored_partitioned_picture_origin(
                                            cell, table, styles, cut_units, ctrl_idx,
                                        )
                                        .map(|origin| cell_y + pad_top + origin)
                                        .unwrap_or(pic_y);
                                    let pic_y = stored_picture_cut_frame
                                        .as_ref()
                                        .map(|frame| {
                                            text_y_start
                                                + frame.picture_y(cp_idx, ctrl_idx, self.dpi)
                                        })
                                        .unwrap_or(pic_y);
                                    // 온전한 저장 칸의 첫 빈 문단은 작은 그림들을 나란히
                                    // 담을 수 있다. 셀 위를 가리키는 음수 오프셋은 이
                                    // 경우 원래 괘선 바깥으로 그림을 옮기지 않는다.
                                    let pic_y = if !cell_was_split
                                        && cell.row_span == 1
                                        && cp_idx == 0
                                        && cell.paragraphs.len() == 1
                                        && para.text.trim().is_empty()
                                        && !self.profile.get().session_edited()
                                        && (self.profile.get().hwp5_stored_pagination_layout()
                                            || self.profile.get().hwpx_stored_layout())
                                        && top_and_bottom_para
                                        && pic.common.flow_with_text
                                        && (pic.common.vertical_offset as i32) < 0
                                        && pad_top + pic_h <= cell_h
                                        && pic_y < cell_y
                                        && pic_y + pic_h > cell_y
                                        && para
                                            .controls
                                            .iter()
                                            .filter(|control| {
                                                matches!(control, Control::Picture(other)
                                                if other.common.flow_with_text
                                                    && is_para_topbottom_float(&other.common))
                                            })
                                            .count()
                                            > 1
                                    {
                                        cell_y + pad_top
                                    } else {
                                        pic_y
                                    };
                                    // 겹침 허용 안 함인 어울림 그림은 이 조각에 먼저 놓인 같은 문단
                                    // 그림과 겹치면 그 아래로 내린다. 이 경로는 문단 흐름으로 그림을
                                    // 이미 내려 놓기도 하므로 오프셋 이동량 대신 실제 자리로 판정한다.
                                    let pic_y = if deferred_opening_picture_height.is_some() {
                                        pic_y
                                    } else {
                                        no_overlap_placer.place(
                                            no_overlap_square_stack.as_ref(),
                                            ctrl_idx,
                                            &pic.common,
                                            pic_x,
                                            pic_y,
                                            self.dpi,
                                        )
                                    };
                                    let pic_y = no_overlap_topbottom_placer
                                        .place_topbottom_picture(
                                            &cell.paragraphs[cp_idx],
                                            &pic.common,
                                            pic_x,
                                            pic_y,
                                            self.dpi,
                                        );
                                    let pic_area = LayoutRect {
                                        x: pic_x,
                                        y: pic_y,
                                        width: pic_w,
                                        height: pic_h,
                                    };
                                    let mut pic_for_layout = pic.clone();
                                    pic_for_layout.common.horizontal_offset = 0;
                                    pic_for_layout.common.vertical_offset = 0;
                                    pic_for_layout.common.horz_align =
                                        crate::model::shape::HorzAlign::Left;
                                    pic_for_layout.common.vert_align =
                                        crate::model::shape::VertAlign::Top;
                                    // [Task #1151 v4] 셀 안 non-inline picture (partial 표 path).
                                    // 쪽·종이 기준 그림은 칸 밖 용지 좌표라 칸 클립에 싣지 않는다.
                                    if unrestricted_take_place_cell_float
                                        || crate::renderer::float_placement::page_anchored_cell_object(
                                            &pic.common,
                                        )
                                    {
                                        self.layout_picture(
                                            tree,
                                            &mut *table_node,
                                            &pic_for_layout,
                                            &pic_area,
                                            bin_data_content,
                                            Alignment::Left,
                                            Some(section_index),
                                            Some(cell_context.parent_para_index),
                                            Some(ctrl_idx),
                                            Some(&cell_context),
                                            styles,
                                        );
                                    } else {
                                        self.layout_picture(
                                            tree,
                                            &mut cell_node,
                                            &pic_for_layout,
                                            &pic_area,
                                            bin_data_content,
                                            Alignment::Left,
                                            Some(section_index),
                                            Some(cell_context.parent_para_index),
                                            Some(ctrl_idx),
                                            Some(&cell_context),
                                            styles,
                                        );
                                    }
                                    if matches!(
                                        pic.common.text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    ) {
                                        rendered_top_and_bottom_non_inline = true;
                                    } else if stored_square_picture_has_adjacent_text(
                                        cell, cp_idx, ctrl_idx,
                                    ) {
                                        // 인접한 저장 텍스트가 이 Square 그림의 세로 띠를 이미 소유한다.
                                        // 분할된 쪽에서도 같은 소유 관계를 적용한다.
                                    } else if fragment_owned_square_flow {
                                        para_y +=
                                            self.cell_non_inline_control_flow_height(&pic.common);
                                    } else {
                                        para_y += self.non_inline_control_flow_height(&pic.common);
                                    }
                                }
                                has_preceding_text = true;
                            }
                            Control::Shape(shape) => {
                                if paper_owned_by_first_fragment(shape.common()) {
                                    continue;
                                }
                                // TextBox를 포함한 Shape는 한 control이 여러 physical
                                // fragment에 걸쳐 내부 문단을 이어 그릴 수 있다. Picture의
                                // entry-only owner 규칙을 Shape에 적용하면 뒤 fragment의
                                // 잔여 TextBox가 통째로 사라진다(rowbreak p17).
                                // 종이·쪽 기준 개체도 흐름을 전진시키지 않는 겹침 개체다.
                                let owns_overlay_anchor = start_line == 0
                                    && end_line > start_line
                                    && (matches!(
                                        shape.common().text_wrap,
                                        crate::model::shape::TextWrap::InFrontOfText
                                            | crate::model::shape::TextWrap::BehindText
                                    ) || crate::renderer::float_placement::cell_object_detached_from_cell_flow(
                                        shape.common(),
                                    ));
                                // 흐름을 전진시키지 않는 겹침 개체는 첫 원본 줄에 속한다.
                                // 존재하지 않는 높이 예약에 속한 것으로 처리하지 않는다.
                                if !shape.common().treat_as_char
                                    && cut_units.is_some()
                                    && !visible_non_inline_controls
                                    && !owns_overlay_anchor
                                {
                                    continue;
                                }
                                if shape.common().treat_as_char {
                                    // 글줄이 예약한 위치에는 앞 텍스트, 문단 여백과
                                    // 실제 소유 줄의 기준선이 포함된다. 온전한 셀과
                                    // 같이 그 결과를 소비하고, 등록 없는 경로만
                                    // 기존 순차 배치를 사용한다.
                                    let shape_w =
                                        hwpunit_to_px(shape.common().width as i32, self.dpi);
                                    let occupied_width = hwpunit_to_px(
                                        crate::renderer::composer::inline_shape_occupied_size_hu(
                                            shape,
                                        )
                                        .0,
                                        self.dpi,
                                    );
                                    let (margin_left, _, margin_top, _) =
                                        super::paragraph_layout::tac_object_outer_margins_px(
                                            shape.common(),
                                            self.dpi,
                                        );
                                    let unstored_slot_row = unstored_tac_rows
                                        .iter()
                                        .find(|slot| slot.control == ctrl_idx)
                                        .map(|slot| slot.row);
                                    if let Some(row) =
                                        unstored_slot_row.filter(|&row| row > inline_tac_line)
                                    {
                                        inline_tac_line = row;
                                        let line_margin = effective_margin_left_line(
                                            para_margin_left,
                                            para_indent,
                                            inline_tac_line,
                                        );
                                        let line_w = tac_line_widths
                                            .get(inline_tac_line)
                                            .copied()
                                            .unwrap_or(occupied_width);
                                        inline_x = match para_alignment {
                                            Alignment::Center | Alignment::Distribute => {
                                                inner_area.x
                                                    + (inner_area.width - line_w).max(0.0) / 2.0
                                            }
                                            Alignment::Right => {
                                                inner_area.x + (inner_area.width - line_w).max(0.0)
                                            }
                                            _ => inner_area.x + line_margin,
                                        };
                                        inline_line_start = inline_x;
                                        if let Some(top) =
                                            unstored_tac_row_tops.get(inline_tac_line)
                                        {
                                            inline_tac_y = picture_paragraph_origin + top;
                                        }
                                    }
                                    let fallback_y = if unstored_slot_row.is_some() {
                                        inline_tac_y + margin_top
                                    } else {
                                        para_y_before_compose + margin_top
                                    };
                                    let (shape_x, shape_y) = tree
                                        .get_inline_shape_position(
                                            section_index,
                                            cp_idx,
                                            ctrl_idx,
                                            Some(&cell_context),
                                        )
                                        .unwrap_or((inline_x + margin_left, fallback_y));
                                    let shape_area = LayoutRect {
                                        x: shape_x,
                                        y: shape_y,
                                        width: shape_w,
                                        height: inner_area.height,
                                    };
                                    // [Task #1138] 분할 표 셀 컨텍스트
                                    let table_cell_ctx = Some((
                                        section_index,
                                        para_index,
                                        control_index,
                                        cell_idx,
                                        cp_idx,
                                        ctrl_idx,
                                    ));
                                    self.layout_cell_shape(
                                        tree,
                                        &mut cell_node,
                                        shape,
                                        &shape_area,
                                        shape_y,
                                        Alignment::Left,
                                        para.para_shape_id,
                                        styles,
                                        bin_data_content,
                                        clamp_header_negative_para_offset,
                                        table_cell_ctx,
                                        Some((section_index, ctrl_idx, &cell_context)),
                                    );
                                    inline_x = shape_x - margin_left + occupied_width;
                                } else {
                                    // 비인라인 도형: 기존 동작
                                    let shape_anchor_y = if matches!(
                                        shape.common().vert_rel_to,
                                        crate::model::shape::VertRelTo::Para
                                    ) {
                                        para_y_before_compose
                                    } else {
                                        para_y
                                    };
                                    // [Task #1138] 분할 표 셀 컨텍스트
                                    let table_cell_ctx = Some((
                                        section_index,
                                        para_index,
                                        control_index,
                                        cell_idx,
                                        cp_idx,
                                        ctrl_idx,
                                    ));
                                    let mut shape_for_layout = shape.clone();
                                    if self.cell_cut_owns_deferred_picture_band(
                                        cell, table, styles, cut_units, cp_idx,
                                    ) {
                                        // 이월된 띠는 새 조각의 원점에서 시작한다. 앞쪽 문단의
                                        // 세로 오프셋은 그 쪽에서 소비했다(그림과 같은 규칙).
                                        shape_for_layout.common_mut().vertical_offset = 0;
                                    }
                                    // 원본 저장 줄을 가진 자리차지 도형은 자기 가로 위치를 쓴다.
                                    let keeps_stored_position = matches!(
                                        shape.common().text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    ) && !para
                                        .stored_text_partition_is_dirty()
                                        && !crate::renderer::para_has_no_stored_line_segs(para);
                                    if cut_units.is_some()
                                        && visible_non_inline_controls
                                        && !keeps_stored_position
                                    {
                                        shape_for_layout.common_mut().horizontal_offset = 0;
                                        shape_for_layout.common_mut().horz_align =
                                            crate::model::shape::HorzAlign::Center;
                                        if start_line >= end_line
                                            && matches!(
                                                shape.common().text_wrap,
                                                crate::model::shape::TextWrap::Square
                                                    | crate::model::shape::TextWrap::Tight
                                                    | crate::model::shape::TextWrap::Through
                                            )
                                            && matches!(
                                                shape.common().vert_rel_to,
                                                crate::model::shape::VertRelTo::Para
                                            )
                                            && (shape.common().vertical_offset as i32) > 0
                                        {
                                            shape_for_layout.common_mut().vertical_offset = 0;
                                        }
                                    }
                                    // 종이·쪽 기준 개체는 칸 clip 밖 표 노드에 싣는다(온전한 칸과 같다).
                                    let detached = crate::renderer::float_placement::cell_object_detached_from_cell_flow(
                                        shape.common(),
                                    );
                                    let shape_parent = if detached {
                                        &mut *table_node
                                    } else {
                                        &mut cell_node
                                    };
                                    let first_new_child = shape_parent.children.len();
                                    self.layout_cell_shape(
                                        tree,
                                        shape_parent,
                                        &shape_for_layout,
                                        &inner_area,
                                        shape_anchor_y,
                                        para_alignment,
                                        para.para_shape_id,
                                        styles,
                                        bin_data_content,
                                        clamp_header_negative_para_offset,
                                        table_cell_ctx,
                                        Some((section_index, ctrl_idx, &cell_context)),
                                    );
                                    if detached {
                                        for child in &shape_parent.children[first_new_child..] {
                                            tree.mark_cell_overlay_node(
                                                child.id,
                                                shape.common().text_wrap,
                                            );
                                        }
                                    }
                                    let is_top_and_bottom_shape = matches!(
                                        shape.common().text_wrap,
                                        crate::model::shape::TextWrap::TopAndBottom
                                    );
                                    let mut shape_flow_h =
                                        self.cell_non_inline_control_flow_height(shape.common());
                                    if is_top_and_bottom_shape {
                                        rendered_top_and_bottom_non_inline = true;
                                        shape_flow_h = 0.0;
                                    }
                                    if !is_top_and_bottom_shape && shape_flow_h <= 0.0 {
                                        shape_flow_h =
                                            if cut_units.is_some() && visible_non_inline_controls {
                                                hwpunit_to_px(
                                                    shape.common().height as i32,
                                                    self.dpi,
                                                ) + hwpunit_to_px(
                                                    (shape.common().vertical_offset as i32).max(0),
                                                    self.dpi,
                                                ) + hwpunit_to_px(
                                                    shape.common().margin.top as i32,
                                                    self.dpi,
                                                ) + hwpunit_to_px(
                                                    shape.common().margin.bottom as i32,
                                                    self.dpi,
                                                )
                                            } else {
                                                0.0
                                            };
                                    }
                                    para_y += shape_flow_h;
                                }
                            }
                            Control::Equation(eq) => {
                                // 분할 표 내 수식: 항상 글자처럼 인라인 배치
                                let eq_w = hwpunit_to_px(
                                    crate::renderer::equation::inline_box::horizontal_metrics(eq)
                                        .occupied_width_hwp(),
                                    self.dpi,
                                );
                                let eq_h = hwpunit_to_px(
                                    crate::renderer::equation::flow_height_hwp(eq) as i32,
                                    self.dpi,
                                );

                                // 빈 runs 셀 + TAC 수식: paragraph_layout(Task #287 경로)이
                                // layout_composed_paragraph 안에서 이미 렌더 후
                                // set_inline_shape_position 호출. 중복 emit 방지
                                // (Issue #301 의 분할 표 경로 보강 — Task #318).
                                let already_rendered_inline = tree
                                    .get_inline_shape_position(
                                        section_index,
                                        cp_idx,
                                        ctrl_idx,
                                        cell_context_opt.as_ref(),
                                    )
                                    .is_some();
                                if already_rendered_inline {
                                    inline_x += eq_w;
                                    continue;
                                }

                                let (eq_x, eq_y) = {
                                    let x = inline_x;
                                    inline_x += eq_w;
                                    (x, para_y_before_compose)
                                };

                                let font_size_px = hwpunit_to_px(eq.font_size as i32, self.dpi);
                                let super::super::equation::PaintParts {
                                    layout_box,
                                    color_str,
                                    svg_content,
                                } = super::super::equation::paint_parts(eq, self.dpi);

                                let eq_node = RenderNode::new(
                                    tree.next_id(),
                                    RenderNodeType::Equation(EquationNode {
                                        svg_content,
                                        layout_box,
                                        color_str,
                                        color: eq.color,
                                        font_size: font_size_px,
                                        script: eq.script.clone(),
                                        section_index: Some(section_index),
                                        para_index: Some(para_index),
                                        control_index: Some(ctrl_idx),
                                        cell_index: Some(cell_idx),
                                        cell_para_index: Some(cp_idx),
                                        note_ref: None,
                                    }),
                                    BoundingBox::new(
                    crate::renderer::equation::inline_box::horizontal_metrics(eq).content_origin_x(eq_x, self.dpi),
                    eq_y,
                    hwpunit_to_px(crate::renderer::equation::inline_box::horizontal_metrics(eq).content_width_hwp, self.dpi),
                    eq_h,
                ),
                                );
                                cell_node.children.push(eq_node);
                            }
                            Control::Table(nested_table) => {
                                // 현재 컷이 글줄에서 끝나면 자식 표는 다음 조각이 배치한다.
                                // 셀 clip은 아직 선택되지 않은 자식의 쪽 소속을 정하지 않는다.
                                if carried_child_host == Some(cp_idx)
                                    || (projected_table_anchor.is_some()
                                        && nested_cursor_split.is_none())
                                {
                                    continue;
                                }
                                let frame_owner = composed
                                    .frame_owns_inline_table(ctrl_idx)
                                    .then(|| {
                                        crate::renderer::composer::control_slot_line_index(
                                            para, ctrl_idx,
                                        )
                                    })
                                    .flatten();
                                // 텍스트 줄만 선택된 조각은 같은 문단의 다른 저장 줄에
                                // 실린 TAC 표를 소유하지 않는다. 실제 중첩 행·재귀 컷이
                                // 선택된 경우에는 그 컷이 원본 줄 대신 소유권을 정한다.
                                if nested_table.common.treat_as_char
                                    && cut_units.is_some()
                                    && nested_cut_rows.is_none()
                                    && nested_cursor_split.is_none()
                                    && mixed_nested_split.is_none()
                                    && stored_control_owned_by_line_window(
                                        para, ctrl_idx, start_line, end_line,
                                    )
                                    .or_else(|| {
                                        frame_owner
                                            .map(|owner| start_line <= owner && owner < end_line)
                                    })
                                    .is_some_and(|owned| !owned)
                                {
                                    continue;
                                }
                                // 글줄 배치가 글자와 함께 이미 그린 표는 온전한 칸과 같이
                                // 다시 그리지 않는다. 그 줄의 전진이 표의 자리를 담는다.
                                if nested_table.common.treat_as_char
                                    && tree
                                        .get_inline_shape_position(
                                            section_index,
                                            cp_idx,
                                            ctrl_idx,
                                            cell_context_opt.as_ref(),
                                        )
                                        .is_some()
                                {
                                    inline_x += hwpunit_to_px(
                                        i32::from(nested_table.outer_margin_left)
                                            + nested_table.common.width as i32
                                            + i32::from(nested_table.outer_margin_right),
                                        self.dpi,
                                    );
                                    has_preceding_text = true;
                                    continue;
                                }
                                let nested_h = self.calc_nested_table_height(nested_table, styles);
                                let stored_line_holds_table = !self.profile.get().session_edited()
                                    && self.profile.get().hwp5_stored_pagination_layout()
                                    && !self
                                        .render_normalization
                                        .borrow()
                                        .cell_frame_reflowed(table, cell)
                                    && crate::renderer::float_placement::stored_line_holds_inline_table(para);

                                // [Task #993] 컷 모델: 중첩 표는 atomic 유닛이라
                                // line_ranges 가 가시 여부를 이미 결정했다. 가시
                                // 중첩 표는 전체 렌더하되 셀 가용 공간을 초과하면
                                // calc_nested_split_rows 로 행 범위를 필터한다.
                                {
                                    // 중첩 표가 셀 가용 공간을 초과하면 행 범위 필터 적용
                                    let stored_square_offset = (collapse_stored_wrap_spacers && start_line == 0)
                                        .then(|| super::super::height_measurer::stored_square_table_anchor_offset(cell, cp_idx))
                                        .flatten();
                                    let stored_float_frame = stored_mixed_opening_frame.as_ref()
                                        .and_then(|frame| frame.placement_for_host(cp_idx, ctrl_idx, text_y_start))
                                        .or_else(|| (start_line == 0)
                                        .then(|| {
                                            // 저장 위치에 맞춘 빈 호스트는 문단 앞 간격
                                            // 뒤의 저장 줄에서 시작한다. 블록 프레임은
                                            // 전체 셀 배치와 같이 그 간격 앞 원점을 쓴다.
                                            let origin = if table_host_line_only_fragment
                                                && (table_host_has_stored_origin
                                                    || single_column_snap_spacing_before)
                                            {
                                                para_y_before_lines
                                                    - styles
                                                        .para_styles
                                                        .get(para.para_shape_id as usize)
                                                        .map_or(0.0, |style| style.spacing_before)
                                            } else {
                                                para_y_before_lines
                                            };
                                            self.stored_nested_float_placement(
                                                table,
                                                cell,
                                                cp_idx,
                                                nested_table,
                                                ctrl_idx,
                                                origin,
                                                styles,
                                            ).filter(|frame| {
                                                // 표 앞 공간을 역산하는 프레임의 원점은
                                                // 저장 호스트 줄이다. 누적 흐름 커서는
                                                // 아직 자식 표를 소비하지 않았으므로 그
                                                // 커서에서 표 높이를 다시 빼면 앞 행에 겹친다.
                                                !matches!(frame.flow, crate::renderer::float_placement::ParagraphFloatFlow::NextLine)
                                                    || (table_host_has_stored_origin
                                                        && (cut_units.is_none()
                                                            || frame.stored_host_origin.is_some()))
                                            })
                                        })
                                        .flatten())
                                        .or_else(|| {
                                            stored_before_visible_host.map(|frame| {
                                                frame.with_cell_host_line_origin(para_y_before_lines)
                                            })
                                        })
                                        .map(|frame| {
                                            frame.with_cell_column_anchor(
                                                nested_table,
                                                &inner_area,
                                                hwpunit_to_px(
                                                    nested_table.common.width as i32,
                                                    self.dpi,
                                                ) * self.render_table_width_scale(nested_table),
                                                self.dpi,
                                            )
                                        });
                                    // 문단 앞/뒤 개체는 글자 뒤 커서가 아닌 문단 앵커를 쓴다.
                                    // 전체 셀과 같은 query를 소비한다. 부분 컷은 이 문단의
                                    // 첫 원본 유닛을 소유할 때만 앵커를 새로 연다.
                                    let overlay_frame = (owns_paragraph_entry && start_line == 0)
                                        .then(|| crate::renderer::float_placement::nested_overlay_outer_frame(
                                            para, ctrl_idx, nested_table, para_y_before_lines, nested_h, self.dpi,
                                        ))
                                        .flatten();
                                    let nested_origin = if stored_nested_block_frame
                                        .is_some_and(|(host, _)| host == cp_idx)
                                    {
                                        // 현재 행 조각이 자식 원점과 종료 줄을 함께 소유한다.
                                        NestedTableOrigin::Table(text_y_start)
                                    } else if let Some(owner) = frame_owner {
                                        let base = para
                                            .line_segs
                                            .get(start_line)
                                            .map_or(0, |line| line.vertical_pos);
                                        let origin = para.line_segs[owner].vertical_pos;
                                        NestedTableOrigin::Paragraph(
                                            para_y_before_lines
                                                + hwpunit_to_px(origin - base, self.dpi),
                                        )
                                    } else if matches!(
                                        stored_host_flow,
                                        Some(StoredNestedHostFlow::BeforeLine { .. })
                                    ) {
                                        // 앞 간격은 종료 줄을 소유한다. 본체는 앞 유닛이
                                        // 끝난 곳에서 시작하고 바깥 여백은 표 배치가 소비한다.
                                        NestedTableOrigin::Paragraph(stored_host_flow_entry)
                                    } else if let Some(frame) = stored_float_frame {
                                        NestedTableOrigin::Table(frame.table_top)
                                    } else if let Some(frame) = &overlay_frame {
                                        NestedTableOrigin::Table(frame.start)
                                    } else if let Some(offset) = stored_square_offset {
                                        NestedTableOrigin::Table(
                                            para_y_before_lines + hwpunit_to_px(offset, self.dpi),
                                        )
                                    } else if let Some((_, lead)) = first_stored_inline_owner_lead
                                        .filter(|(owner, _)| {
                                            *owner == cp_idx
                                                && !has_preceding_text
                                                && table_host_line_only_fragment
                                                && (cut_units.is_some()
                                                    || !table_host_has_stored_origin)
                                        })
                                    {
                                        // 첫 표의 앞 간격은 내용 유닛에 이미 포함되어 있다.
                                        // 뒤 문단은 자신의 저장 좌표 스냅을 계속 소비한다.
                                        NestedTableOrigin::Paragraph(para_y_before_lines + lead)
                                    } else if nested_table.common.treat_as_char
                                        && table_host_line_only_fragment
                                    {
                                        // 앞쪽 원본 줄이 비어 있어도 자신의 슬롯을 소유한다.
                                        // 그린 텍스트가 없다는 이유로 저장 개체 줄의 원점을 셀 상단으로 대체하지 않는다.
                                        NestedTableOrigin::Paragraph(
                                            para_y_before_lines
                                                + stored_nested_table_line_offset_px(
                                                    para, ctrl_idx, start_line, self.dpi,
                                                )
                                                .unwrap_or(0.0),
                                        )
                                    } else if owns_paragraph_entry
                                        && super::table_layout::visible_host_table_lead(
                                            para, self.dpi,
                                        )
                                        .is_some()
                                    {
                                        NestedTableOrigin::Paragraph(para_y_before_lines)
                                    } else if has_preceding_text {
                                        NestedTableOrigin::Paragraph(
                                            // 글줄과 같은 조각에 있어도, 표를 품은 저장 줄이
                                            // 표의 자리다. 글줄들 뒤에 표를 다시 쌓지 않는다.
                                            if table_host_line_only_fragment
                                                || stored_line_holds_table
                                            {
                                                // [#6653] 은 "표는 그 줄이 시작한 자리에 놓는다" 인데
                                                // `para_y_before_lines` 는 **문단**의 시작이다.
                                                // [#6923] 저장 사다리가 표를 별도 줄에 적어 둔 문단
                                                // (148738070 p69: ls[0] 글줄 49113HU · ls[1] 표
                                                // 51229HU)에서는 그 둘이 28.2px 다르고, 문단 시작에
                                                // 앉히면 표가 앞 글줄 위로 올라온다(4쪽: 줄
                                                // 735.0..753.7 위에 표 740.0 — 겹침 13건).
                                                // 저장이 말하는 **그 줄**까지의 델타를 더한다.
                                                para_y_before_lines
                                                    + stored_nested_table_line_offset_px(
                                                        para, ctrl_idx, start_line, self.dpi,
                                                    )
                                                    .unwrap_or(0.0)
                                            } else {
                                                para_y
                                            },
                                        )
                                    } else {
                                        // 문단 기준 표는 호스트 문단의 시작에 놓인다. 같은 조각의
                                        // 앞 문단이 전진시킨 흐름만큼 칸 위끝에서 내려간다
                                        // (docs#715 9쪽: 빈 줄 두 개 뒤의 조직도). 조각의 첫
                                        // 문단이면 종전과 같이 칸 위끝이다.
                                        NestedTableOrigin::Paragraph(
                                            inner_area.y
                                                + (para_y_before_compose - text_y_start).max(0.0),
                                        )
                                    };
                                    let owns_nested_start = owns_paragraph_entry;
                                    let nested_y = nested_origin.resolve(
                                        nested_table,
                                        self.dpi,
                                        owns_nested_start,
                                    );
                                    // 저장 줄 하나를 다른 글자처럼 취급 표가 소유하면 이 표는 그 표의
                                    // 기준선에 앉는다. 온전한 칸과 본문 글줄이 쓰는 규칙과 같다.
                                    // 바깥 위 여백은 표 배치가 다시 더하므로 여기서는 뺀다.
                                    let nested_y = if nested_table.common.treat_as_char
                                        && table_host_line_only_fragment
                                        && owns_paragraph_entry
                                    {
                                        let host_line =
                                            super::control_line_seg_index(para, ctrl_idx);
                                        host_line
                                            .and_then(|line| para.line_segs.get(line))
                                            .filter(|line| {
                                                line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                                            })
                                            .and_then(|line| {
                                                super::stored_tac_frame::line_table_owner(
                                                    para.controls.iter().enumerate().filter_map(
                                                        |(index, control)| match control {
                                                            Control::Table(other)
                                                                if index != ctrl_idx
                                                                    && other.common.treat_as_char
                                                                    && super::control_line_seg_index(
                                                                        para, index,
                                                                    ) == host_line =>
                                                            {
                                                                Some(other.as_ref())
                                                            }
                                                            _ => None,
                                                        },
                                                    ),
                                                    hwpunit_to_px(line.line_height, self.dpi),
                                                    styles,
                                                    self.dpi,
                                                )
                                            })
                                            .map_or(nested_y, |(owner_h, owner_om_top)| {
                                                (super::stored_tac_frame::companion_table_top(
                                                    nested_y,
                                                    owner_h,
                                                    owner_om_top,
                                                    // 중첩 표 높이에는 자신의 위아래 바깥 여백이 들어 있다.
                                                    nested_h
                                                        - hwpunit_to_px(
                                                            i32::from(nested_table.outer_margin_top)
                                                                + i32::from(
                                                                    nested_table
                                                                        .outer_margin_bottom,
                                                                ),
                                                            self.dpi,
                                                        ),
                                                ) - hwpunit_to_px(
                                                    i32::from(nested_table.outer_margin_top),
                                                    self.dpi,
                                                ))
                                                .max(nested_y)
                                            })
                                    } else {
                                        nested_y
                                    };
                                    let available_h =
                                        (inner_area.height - (nested_y - inner_area.y)).max(0.0);
                                    // TAC(글자처럼 취급) 표: 앞 텍스트 너비만큼 x 오프셋 적용.
                                    // 분할 표 내부에서는 composed 텍스트가 이전 줄까지 포함할 수
                                    // 있으므로, 표가 남은 폭에 들어가지 않으면 셀 좌측 기준으로
                                    // 배치해 페이지 오른쪽 밖으로 밀려나는 것을 막는다.
                                    // 이어받은 저장 프레임은 소유 줄의 가로 원점도 유지한다.
                                    // 같은 줄에서 이 개체 앞의 텍스트만 기여하며, 뒤따르는 런은 앞부분에 포함하지 않는다.
                                    let stored_owner_offset = if resumed_stored_frame_origin
                                        .is_some()
                                        && nested_table.common.treat_as_char
                                        && matches!(
                                            para_alignment,
                                            Alignment::Left | Alignment::Justify
                                        ) {
                                        crate::renderer::layout::control_line_seg_index(
                                            para, ctrl_idx,
                                        )
                                        .and_then(
                                            |owner| {
                                                let line = composed.lines.get(owner)?;
                                                let position =
                                                    *para.control_text_positions().get(ctrl_idx)?;
                                                let mut remaining =
                                                    position.saturating_sub(line.char_start);
                                                let mut prefix_width = 0.0;
                                                for run in &line.runs {
                                                    let prefix: String =
                                                        run.text.chars().take(remaining).collect();
                                                    remaining = remaining
                                                        .saturating_sub(prefix.chars().count());
                                                    prefix_width += estimate_text_width(
                                                        &prefix,
                                                        &run.text_style(styles),
                                                    );
                                                }
                                                Some(
                                                    effective_margin_left_line(
                                                        para_margin_left,
                                                        para_indent,
                                                        owner,
                                                    ) + prefix_width,
                                                )
                                            },
                                        )
                                    } else {
                                        None
                                    };
                                    let tac_text_offset = if let Some(offset) = stored_owner_offset
                                    {
                                        offset
                                    } else if nested_table.common.treat_as_char {
                                        let mut text_w = 0.0;
                                        for line in &composed.lines {
                                            for run in &line.runs {
                                                if !run.text.is_empty() {
                                                    let ts = run.text_style(styles);
                                                    text_w += estimate_text_width(&run.text, &ts);
                                                }
                                            }
                                        }
                                        text_w
                                    } else {
                                        0.0
                                    };
                                    let nested_w = if nested_table.common.width > 0 {
                                        hwpunit_to_px(nested_table.common.width as i32, self.dpi)
                                            * self.render_table_width_scale(nested_table)
                                    } else {
                                        inner_area.width
                                    };
                                    let tac_x_offset = if nested_table.common.treat_as_char
                                        && tac_text_offset > 0.0
                                        && tac_text_offset + nested_w > inner_area.width + 0.5
                                    {
                                        0.0
                                    } else {
                                        tac_text_offset.min(inner_area.width)
                                    };
                                    let empty_inline_table = nested_table.common.treat_as_char
                                        && table_host_line_only_fragment
                                        && all_runs_empty;
                                    let stored_inline_left = nested_table
                                        .common
                                        .treat_as_char
                                        .then(|| {
                                            self.stored_inline_control_pen(
                                                para,
                                                &composed,
                                                ctrl_idx,
                                                styles,
                                                &inner_area,
                                            )
                                        })
                                        .flatten()
                                        .map(|pen| {
                                            pen + hwpunit_to_px(
                                                nested_table.outer_margin_left as i32,
                                                self.dpi,
                                            )
                                        });
                                    if empty_inline_table {
                                        let owner = super::control_line_seg_index(para, ctrl_idx)
                                            .unwrap_or(empty_tac_current_line);
                                        if owner != empty_tac_current_line {
                                            empty_tac_current_line = owner;
                                            let line_width =
                                                tac_line_widths.get(owner).copied().unwrap_or(0.0);
                                            empty_tac_x = match para_alignment {
                                                Alignment::Center | Alignment::Distribute => {
                                                    inner_area.x
                                                        + (inner_area.width - line_width).max(0.0)
                                                            / 2.0
                                                }
                                                Alignment::Right => {
                                                    inner_area.x
                                                        + (inner_area.width - line_width).max(0.0)
                                                }
                                                _ => {
                                                    inner_area.x
                                                        + effective_margin_left_line(
                                                            para_margin_left,
                                                            para_indent,
                                                            owner,
                                                        )
                                                }
                                            };
                                        }
                                    }
                                    // 재귀 컷도 전체 표 경로가 사용하는 인라인 줄 원점을 받는다.
                                    // 자식 부분 표의 기본 Left 정렬로 이 원점을 다시 잃지 않는다.
                                    let mut ctrl_area = LayoutRect {
                                        x: inner_area.x + tac_x_offset,
                                        y: nested_y,
                                        width: (inner_area.width - tac_x_offset).max(0.0),
                                        height: available_h,
                                    };

                                    // 중첩 표가 가용 공간을 초과하면 NestedTableSplit 적용
                                    let split_info = if let Some(split) =
                                        mixed_nested_split.as_ref()
                                    {
                                        Some(NestedTableSplit {
                                            start_row: split.start_row,
                                            end_row: split.end_row,
                                            visible_height: split.visible_height,
                                            flow_height: split.flow_height,
                                            offset_within_start: split.offset_within_start,
                                            content_offset: split.content_offset,
                                            force_source_start_cut: split.force_source_start_cut,
                                            preserve_source_cut_origin: split
                                                .preserve_source_cut_origin,
                                            terminal: split.terminal,
                                            row_growth: split.row_growth.clone(),
                                            recursive_cut: split.recursive_cut.clone(),
                                        })
                                    } else if let Some(split) = nested_cursor_split.as_ref() {
                                        Some(NestedTableSplit {
                                            start_row: split.start_row,
                                            end_row: split.end_row,
                                            visible_height: split.visible_height,
                                            flow_height: split.flow_height,
                                            offset_within_start: split.offset_within_start,
                                            content_offset: split.content_offset,
                                            force_source_start_cut: split.force_source_start_cut,
                                            preserve_source_cut_origin: split
                                                .preserve_source_cut_origin,
                                            terminal: split.terminal,
                                            row_growth: split.row_growth.clone(),
                                            recursive_cut: split.recursive_cut.clone(),
                                        })
                                    } else if let Some((row_lo, row_hi)) = nested_cut_rows {
                                        // [Task #1073] 페이지네이션 컷의 중첩행 범위로 직접
                                        // NestedTableSplit 구성 — 연속 페이지가 start_row 부터
                                        // 렌더(available_h 휴리스틱의 row0 재렌더 결함 정정).
                                        let ncol = nested_table.col_count as usize;
                                        let nrow = nested_table.row_count as usize;
                                        let nrow_heights = self.resolve_row_heights(
                                            nested_table,
                                            ncol,
                                            nrow,
                                            None,
                                            styles,
                                            true,
                                        );
                                        let start_row = row_lo.min(nrow);
                                        let end_row = row_hi.min(nrow).max(start_row);
                                        // 행 컷이 자식 행을 정한다. 비끝 조각의 상자는 부모 칸
                                        // 조각 안의 쪽 프레임에서 닫히고, 앞 조각이 줄인 병합
                                        // 칸의 몫은 이번 조각의 마지막 병합 행이 이어받는다.
                                        let overlay = self.nested_table_takes_no_flow(cell, cp_idx, nested_table)
                                            && crate::renderer::float_placement::nested_table_is_overlay(nested_table);
                                        let page_band = self.nested_row_page_band(
                                            nested_table,
                                            &nrow_heights,
                                            start_row,
                                            end_row,
                                            self.resolved_nested_header_height(
                                                nested_table,
                                                start_row,
                                                styles,
                                            ),
                                            (!overlay).then(|| {
                                                available_h
                                                    - hwpunit_to_px(
                                                        i32::from(nested_table.outer_margin_top),
                                                        self.dpi,
                                                    )
                                            }),
                                            measured_table.and_then(|measured| {
                                                Self::incoming_nested_row_trim(
                                                    &measured.nested_row_trims,
                                                    cell_idx,
                                                    cp_idx,
                                                    start_row,
                                                )
                                            }),
                                            styles,
                                        );
                                        let mut vis_h = page_band.visible_height;
                                        // The row cut assigns the child rows. Their visible
                                        // frame also reserves the child's outer margins inside
                                        // the physical fragment of the parent cell.
                                        if overlay {
                                            let margins = i32::from(nested_table.outer_margin_top)
                                                + i32::from(nested_table.outer_margin_bottom);
                                            vis_h = vis_h.min(
                                                (available_h - hwpunit_to_px(margins, self.dpi))
                                                    .max(0.0),
                                            );
                                        }
                                        Some(NestedTableSplit {
                                            start_row,
                                            end_row,
                                            row_growth: page_band.row_growth,
                                            visible_height: vis_h,
                                            flow_height: vis_h,
                                            content_offset: 0.0,
                                            force_source_start_cut: false,
                                            preserve_source_cut_origin: false,
                                            // 행 컷은 자식의 마지막 행을 소유하면 종료다.
                                            // 부모 셀의 end_unit 센티널과 구분한다.
                                            terminal: end_row == nrow,
                                            offset_within_start: 0.0,
                                            recursive_cut: None,
                                        })
                                    } else if nested_h > available_h + 0.5 {
                                        let ncol = nested_table.col_count as usize;
                                        let nrow = nested_table.row_count as usize;
                                        let nrow_heights = self.resolve_row_heights(
                                            nested_table,
                                            ncol,
                                            nrow,
                                            None,
                                            styles,
                                            true,
                                        );
                                        let ncell_spacing = hwpunit_to_px(
                                            nested_table.cell_spacing as i32,
                                            self.dpi,
                                        );
                                        Some(calc_nested_split_rows(
                                            &nrow_heights,
                                            ncell_spacing,
                                            0.0,
                                            available_h,
                                        ))
                                    } else {
                                        None
                                    };
                                    let cursor_split_owns_header = mixed_nested_split.is_none()
                                        && nested_cursor_split.is_some()
                                        && cut_units.is_some_and(|range| {
                                            self.cursor_split_owns_repeated_header(
                                                cell, table, styles, range, cp_idx,
                                            )
                                        });
                                    let split_info = split_info.map(|mut split| {
                                        if let (Some((row, height)), Some(cut)) =
                                            (remaining_child_row, split.recursive_cut.as_ref())
                                        {
                                            if row == cut.start_row
                                                && super::table_layout::visible_host_table_lead(
                                                    para, self.dpi,
                                                )
                                                .is_some()
                                            {
                                                if let Some(estimated) = self.projected_row_tail(
                                                    nested_table,
                                                    cut,
                                                    styles,
                                                ) {
                                                    split.flow_height += height - estimated;
                                                    split.visible_height += height - estimated;
                                                }
                                            }
                                        }
                                        self.with_nested_header_reservation(
                                            nested_table,
                                            split,
                                            styles,
                                            cursor_split_owns_header,
                                        )
                                    });
                                    let split_ref = split_info.as_ref().filter(|s| {
                                        s.start_row > 0
                                            || s.end_row < nested_table.row_count as usize
                                            || s.offset_within_start > 0.5
                                            || s.visible_height + 0.5 < nested_h
                                    });
                                    if empty_inline_table
                                        && split_info
                                            .as_ref()
                                            .is_some_and(|split| split.recursive_cut.is_some())
                                    {
                                        ctrl_area.x = empty_tac_x
                                            + hwpunit_to_px(
                                                nested_table.outer_margin_left as i32,
                                                self.dpi,
                                            );
                                    }
                                    if split_ref.is_some_and(|s| {
                                        s.end_row < nested_table.row_count as usize
                                            || (nested_cursor_split.is_none()
                                                && nested_cut_rows.is_none()
                                                && s.visible_height + 0.5 < nested_h)
                                    }) {
                                        nested_table_continues = true;
                                    }

                                    let nested_ctx = cell_context_opt.as_ref().map(|ctx| {
                                        let mut new_ctx = ctx.clone();
                                        new_ctx.path.push(CellPathEntry {
                                            control_index: ctrl_idx,
                                            cell_index: 0,
                                            cell_para_index: 0,
                                            text_direction: 0,
                                        });
                                        new_ctx
                                    });
                                    // [#4334] 이 재귀 중첩 표는 `table_meta: None` 이라
                                    // TableNode.para_index/control_index 가 항상 비었다 —
                                    // 방금 확장한 `nested_ctx` 에서 이 중첩 표 자신의
                                    // 좌표를 읽는다. `section_index` 는 이미 항상 채워지는데
                                    // para/control 만 비는 게 #4334 stage3 가 실측한 42개 중
                                    // 다수의 원인이었다.
                                    let derived_table_meta = nested_ctx
                                        .as_ref()
                                        .and_then(CellContext::nested_table_meta);
                                    // 전체 셀 흐름을 만들 수 없는 혼합 호스트도 같은 컷
                                    // 소유를 사용한다. fallback 원점에서 여백을 다시 열지 않는다.
                                    let owns_reflow_host_anchor = owns_nested_start
                                        && external_frame.is_none_or(|frame| frame.parent_owned);
                                    let opens_reflow_outer_frame = owns_reflow_host_anchor
                                        || cut_units.is_some_and(|(start, end)| {
                                            let units = self.cell_units(cell, table, styles);
                                            let start = start.min(units.len());
                                            let end = end.clamp(start, units.len());
                                            Self::reflow_units_open_outer_frame(
                                                &units[start..end],
                                                split_info
                                                    .as_ref()
                                                    .and_then(|split| split.recursive_cut.as_ref()),
                                            )
                                        });
                                    let reflow_block_origin =
                                        reflow_block_flow.as_ref().and_then(|flow| {
                                            self.reflow_block_fragment_table_origin(
                                                flow,
                                                cp_idx,
                                                ctrl_idx,
                                                nested_table,
                                                ctrl_area.x,
                                                nested_y,
                                                owns_reflow_host_anchor,
                                                opens_reflow_outer_frame,
                                            )
                                        });
                                    let unrestricted_reflow_block = reflow_block_origin.is_some()
                                        && crate::renderer::float_placement::unrestricted_cell_float(
                                            &nested_table.common,
                                        );
                                    let ctrl_area = reflow_block_origin
                                        .filter(|_| unrestricted_reflow_block)
                                        .map_or(ctrl_area, |origin| {
                                            self.unrestricted_cell_float_area(&ctrl_area, origin)
                                        });
                                    let first_new_child = cell_node.children.len();
                                    let nested_parent = if unrestricted_reflow_block {
                                        &mut *table_node
                                    } else {
                                        &mut cell_node
                                    };
                                    let table_h_rendered = if let Some(recursive_cut) = split_info
                                        .as_ref()
                                        .and_then(|split| split.recursive_cut.as_ref())
                                    {
                                        // [#4069] 측정이 자식 표의 행·CellUnit 범위를
                                        // 재귀 투영한 경우 렌더도 같은 범위를 부분 표 경로에
                                        // 넘긴다. scalar y clip으로 표 전체를 매 쪽 재방출하면
                                        // vpos 리셋 프레임의 앞·뒤 문단이 서로 겹치므로, 동일
                                        // cursor가 선택한 문단/줄/자식 표만 방출해야 한다.
                                        // 이 cursor가 측정한 표는 문서 모델 안의 원본
                                        // `nested_table`이다. 매 페이지 clone을 만들면
                                        // `cell_units_cache`의 raw cell pointer가 allocator
                                        // 재사용으로 다른 clone을 가리킬 수 있다. 일반 wrapper가
                                        // 끝낸 table 해석 뒤의 구현을 원본 참조로 직접 호출한다.
                                        let source_frame_height = (recursive_cut.start_row == 0
                                            && recursive_cut.end_row == 1
                                            && !recursive_cut.is_block_split
                                            && !recursive_cut.start_cut_is_block)
                                            .then(|| {
                                                self.saved_nested_single_cell_frame_height(
                                                    nested_table,
                                                    &recursive_cut.start_cut,
                                                    &recursive_cut.end_cut,
                                                    styles,
                                                )
                                            })
                                            .flatten();
                                        let joint_opening_height = (recursive_cut.start_row == 0
                                            && !recursive_cut.is_block_split
                                            && !recursive_cut.start_cut_is_block)
                                            .then(|| {
                                                let rows = self.resolve_row_heights(
                                                    nested_table,
                                                    nested_table.col_count as usize,
                                                    nested_table.row_count as usize,
                                                    None,
                                                    styles,
                                                    true,
                                                );
                                                self.stored_joint_row_opening_height(
                                                    nested_table,
                                                    recursive_cut.end_row.checked_sub(1)?,
                                                    &rows,
                                                    &recursive_cut.start_cut,
                                                    &recursive_cut.end_cut,
                                                    styles,
                                                )
                                                .or_else(|| {
                                                    self.stored_nested_opening_cut_frame(
                                                        nested_table,
                                                        recursive_cut,
                                                        styles,
                                                    )
                                                    .map(|frame| frame.last_row_height)
                                                })
                                            })
                                            .flatten();
                                        // 물리 여유와 실제 paint가 같은 최종 원점을 소비한다.
                                        // 저장/재조판 경로의 위쪽 바깥 띠를 뒤에서 다시 더하지 않는다.
                                        let resolved_nested_table_top = reflow_block_origin
                                                    .map(|origin| origin.1)
                                                    .or_else(|| source_frame_height
                                                    .map(|_| {
                                                        nested_y
                                                            + hwpunit_to_px(
                                                                nested_table.outer_margin_top
                                                                    as i32,
                                                                self.dpi,
                                                            )
                                                    })
                                                    .or_else(|| {
                                                        stored_float_frame
                                                            .map(|f| f.table_top)
                                                            .or_else(|| overlay_frame.as_ref().map(|frame| {
                                                                frame.start + hwpunit_to_px(nested_table.outer_margin_top as i32, self.dpi)
                                                            }))
                                                            .or_else(|| {
                                                                self.stored_hwpx_cut_owns_outer_frame(para, nested_table).then(|| nested_y + hwpunit_to_px(nested_table.outer_margin_top as i32, self.dpi))
                                                            })
                                                            .or_else(|| {
                                                                self.reflow_nested_table_origin(
                                                                    para,
                                                                    styles,
                                                                    nested_table,
                                                                    &ctrl_area,
                                                                    nested_w,
                                                                    nested_y,
                                                                    opens_reflow_outer_frame,
                                                                )
                                                                .map(|(_, y)| y)
                                                            })
                                                            .or_else(|| {
                                                                self.stored_wrapper_opening_frame(
                                                                    table, start_cut, end_cut, styles,
                                                                )
                                                                .map(|frame| cell_y + frame.child_top)
                                                            })
                                                    })
                                                    .or_else(|| {
                                                        // 투영된 첫 행 유닛은 이 위쪽 바깥 띠를
                                                        // 이미 예약한다. 이어받는 하위 표의 커서는
                                                        // 그 띠를 다시 예약하지 않는다.
                                                        (recursive_cut.start_row == 0
                                                            && recursive_cut.start_cut.iter().all(|cut| *cut == 0))
                                                        .then(|| nested_y + hwpunit_to_px(
                                                            nested_table.outer_margin_top as i32, self.dpi))
                                                        .or_else(|| self.nested_row_continuation_outer_top(
                                                            nested_table, recursive_cut,
                                                        ).map(|top| nested_y + top))
                                                    }));
                                        let plain_source_height = recursive_cut
                                            .end_row
                                            .checked_sub(1)
                                            .and_then(|last_row| {
                                                let row_start =
                                                    if recursive_cut.start_row == last_row {
                                                        recursive_cut.start_cut.as_slice()
                                                    } else {
                                                        &[]
                                                    };
                                                let extra = self.stored_child_cut_frame_extra(
                                                    nested_table,
                                                    recursive_cut,
                                                    styles,
                                                )?;
                                                let content = self.row_cut_content_height(
                                                    nested_table,
                                                    last_row,
                                                    row_start,
                                                    &recursive_cut.end_cut,
                                                    styles,
                                                );
                                                // 자식 표의 아래 바깥여백도 칸 내용 영역 안에 남는다.
                                                let spare = (cell_y + cell_h
                                                    - pad_bottom
                                                    - resolved_nested_table_top
                                                        .unwrap_or(nested_y)
                                                    - hwpunit_to_px(
                                                        i32::from(nested_table.outer_margin_bottom),
                                                        self.dpi,
                                                    )
                                                    - self.nested_cut_physical_height(
                                                        nested_table,
                                                        recursive_cut,
                                                        styles,
                                                    ))
                                                .max(0.0);
                                                Some(content + extra.min(spare))
                                            })
                                            // 뒤 문단의 저장 줄이 새 쪽에 남은 행 높이를 알려
                                            // 주면 앞 조각은 그 나머지 높이를 그대로 차지한다.
                                            .or_else(|| {
                                                self.stored_split_row_opening_height(
                                                    cell,
                                                    cp_idx,
                                                    nested_table,
                                                    recursive_cut,
                                                    styles,
                                                )
                                            });
                                        let float_closing =
                                            end_row_height_override.and_then(|_| {
                                                self.continued_float_rows(
                                                    table,
                                                    usize::from(cell.row),
                                                    start_cut,
                                                    end_cut,
                                                    cell_h,
                                                    false,
                                                    styles,
                                                )
                                                .into_iter()
                                                .find(|band| {
                                                    band.cell_index == cell_idx
                                                        && band.para_index == cp_idx
                                                })
                                                .map(|band| band.last_row_height)
                                            });
                                        let reflow_closing_band = (!is_block_split
                                            && !start_cut_is_block)
                                            .then(|| {
                                                self.reflow_nested_band_at_height(
                                                    table,
                                                    usize::from(cell.row),
                                                    if usize::from(cell.row) == start_row {
                                                        start_cut
                                                    } else {
                                                        &[]
                                                    },
                                                    if usize::from(cell.row) + 1 == end_row {
                                                        end_cut
                                                    } else {
                                                        &[]
                                                    },
                                                    cell_h,
                                                    styles,
                                                )
                                            })
                                            .flatten();
                                        let stored_page_band = (enclosing_cell_ctx.is_none()
                                            && !is_block_split
                                            && !start_cut_is_block)
                                            .then(|| {
                                                self.stored_nested_page_band_at_height(
                                                    table,
                                                    usize::from(cell.row),
                                                    start_cut,
                                                    end_cut,
                                                    cell_h,
                                                    remaining_child_row,
                                                    styles,
                                                )
                                            })
                                            .flatten();
                                        let rendered_bottom = self.layout_partial_table_resolved(
                                            tree,
                                            nested_parent,
                                            nested_table.as_ref(),
                                            PartialTableHostContext {
                                                paragraphs: &[],
                                                para_index: 0,
                                                control_index: 0,
                                                repeat_fragment_outer_margin: false,
                                                pre_emitted_host_height: 0.0,
                                                pre_emitted_host_content_height: 0.0,
                                                host_line_spacing: 0.0,
                                                predecessor_flow_bottom: None,
                                                resolved_table_left: reflow_block_origin
                                                    .and_then(|origin| origin.0)
                                                    .or(stored_inline_left)
                                                    .or_else(|| {
                                                        stored_float_frame
                                                            .and_then(|f| f.table_left)
                                                    }),
                                                end_row_owns_stored_frame: false,
                                                computed_fragment_frame: false,
                                                remaining_child_row: None,
                                                // 같은 원본 프레임의 바깥여백은 부모 흐름에 예약했다.
                                                // 실제 표 원점에서는 위 여백만 한 번 소비한다.
                                                resolved_table_top: resolved_nested_table_top,
                                            },
                                            section_index,
                                            styles,
                                            outline_numbering_id,
                                            &ctrl_area,
                                            nested_y,
                                            bin_data_content,
                                            recursive_cut.start_row,
                                            recursive_cut.end_row,
                                            recursive_cut.start_row > 0
                                                || !recursive_cut.start_cut.is_empty(),
                                            &recursive_cut.start_cut,
                                            &recursive_cut.end_cut,
                                            recursive_cut.is_block_split,
                                            recursive_cut.start_cut_is_block,
                                            // recursive_cut의 행 cursor는 이미 이 호출의
                                            // `nested_table` 자신의 행 기준(#4069 재귀
                                            // 투영)이다. 투명 래퍼 벗기기는 별개 좌표계
                                            // 판정(#4326)이라 여기서는 항상 false.
                                            false,
                                            stored_page_band
                                                .map(|band| band.last_row_height)
                                                .or(float_closing)
                                                .or(source_frame_height
                                                    .filter(|_| !recursive_cut.end_cut.is_empty()))
                                                .or(joint_opening_height)
                                                .or(plain_source_height)
                                                .or_else(|| {
                                                    reflow_closing_band
                                                        .as_ref()
                                                        .map(|band| band.last_row_height)
                                                }),
                                            remaining_child_row
                                                .filter(|(row, _)| {
                                                    *row == recursive_cut.start_row
                                                        && !recursive_cut.start_cut.is_empty()
                                                        && !recursive_cut.start_cut_is_block
                                                })
                                                .map(|(_, height)| height)
                                                .or_else(|| {
                                                    super::table_layout::visible_host_table_lead(
                                                        para, self.dpi,
                                                    )
                                                    .and_then(|_| {
                                                        self.projected_row_tail(
                                                            nested_table,
                                                            recursive_cut,
                                                            styles,
                                                        )
                                                    })
                                                })
                                                .or(source_frame_height.filter(|_| {
                                                    !recursive_cut.start_cut.is_empty()
                                                }))
                                                // [#10555] 쪽 나눔이 예약한 부모 원장의 남은 행 상자.
                                                .or_else(|| {
                                                    let (su, eu) = cut_units?;
                                                    let accepted = self
                                                        .nested_row_ledger_accepted(
                                                            cell,
                                                            table,
                                                            styles,
                                                            su,
                                                            eu,
                                                            cp_idx,
                                                            nested_table,
                                                            recursive_cut.start_row,
                                                            &recursive_cut.start_cut,
                                                        )?;
                                                    // 한/글: 한 행의 높이는 max(선언, 내용) 이다. 남은 상자는
                                                    // 선언에서 앞 쪽 수용분을 뺀 값과 남은 내용 중 큰 쪽이다.
                                                    let declared = nested_table
                                                        .cells
                                                        .iter()
                                                        .filter(|c| {
                                                            usize::from(c.row)
                                                                == recursive_cut.start_row
                                                                && c.row_span <= 1
                                                        })
                                                        .map(|c| {
                                                            hwpunit_to_px(c.height as i32, self.dpi)
                                                        })
                                                        .fold(0.0, f64::max);
                                                    Some((declared - accepted).max(
                                                        self.row_cut_content_height(
                                                            nested_table,
                                                            recursive_cut.start_row,
                                                            &recursive_cut.start_cut,
                                                            &[],
                                                            styles,
                                                        ),
                                                    ))
                                                }),
                                            &[],
                                            &[],
                                            para_margin_left,
                                            para_margin_right,
                                            None,
                                            nested_ctx.as_ref(),
                                            clamp_header_negative_para_offset,
                                            // [#4149] 프로브는 최외곽 표에만 적용한다.
                                            None,
                                        );
                                        // [#3820/issue2007 p14] recursive cut은 현재 호출의
                                        // source 범위를 제한하지만 parent flow_height는 기존
                                        // 조각 높이를 유지한다. 새 child root만 clip에 포섭해
                                        // 현재 쪽 마지막 두 줄이 조상 clip에서 소실되지 않게
                                        // 하고 pagination cursor에는 영향을 주지 않는다.
                                        expand_cell_clip_to_new_source_bounded_children(
                                            &mut cell_node,
                                            first_new_child,
                                        );
                                        rendered_bottom - nested_y
                                    } else {
                                        let saved_opening_top = nested_cut_rows
                                            .and_then(|_| {
                                                self.stored_wrapper_opening_frame(
                                                    table, start_cut, end_cut, styles,
                                                )
                                            })
                                            .map(|frame| cell_y + frame.child_top);
                                        let rendered_height = self.layout_table(
                                            tree,
                                            nested_parent,
                                            nested_table,
                                            section_index,
                                            styles,
                                            outline_numbering_id,
                                            &ctrl_area,
                                            nested_y,
                                            bin_data_content,
                                            None,
                                            1,
                                            derived_table_meta,
                                            para_alignment,
                                            nested_ctx,
                                            para_margin_left,
                                            para_margin_right,
                                            stored_inline_left.or_else(|| {
                                                empty_inline_table.then(|| {
                                                    empty_tac_x
                                                        + hwpunit_to_px(
                                                            nested_table.outer_margin_left as i32,
                                                            self.dpi,
                                                        )
                                                })
                                            }),
                                            split_ref,
                                            None,
                                            None,
                                            false,
                                            clamp_header_negative_para_offset,
                                            0.0,
                                            reflow_block_origin
                                                .or_else(|| {
                                                    stored_inline_left.map(|left| {
                                                        (
                                                            Some(left),
                                                            self.compute_table_y_position(
                                                                nested_table,
                                                                nested_h,
                                                                nested_y,
                                                                &ctrl_area,
                                                                1,
                                                                0.0,
                                                                0.0,
                                                                None,
                                                                None,
                                                                false,
                                                                false,
                                                            ),
                                                        )
                                                    })
                                                })
                                                .or_else(|| {
                                                    empty_inline_table.then(|| {
                                                        (
                                                            Some(
                                                                empty_tac_x
                                                                    + hwpunit_to_px(
                                                                        nested_table
                                                                            .outer_margin_left
                                                                            as i32,
                                                                        self.dpi,
                                                                    ),
                                                            ),
                                                            // x만 재사용해도 기존 세로 바깥여백은
                                                            // 전체 표와 같은 원점 계산으로 보존한다.
                                                            self.compute_table_y_position(
                                                                nested_table,
                                                                nested_h,
                                                                nested_y,
                                                                &ctrl_area,
                                                                1,
                                                                0.0,
                                                                0.0,
                                                                None,
                                                                None,
                                                                false,
                                                                false,
                                                            ),
                                                        )
                                                    })
                                                })
                                                .or_else(|| {
                                                    stored_float_frame
                                                        .map(|f| (f.table_left, f.table_top))
                                                })
                                                .or_else(|| {
                                                    overlay_frame.as_ref().map(|frame| {
                                                        (
                                                            None,
                                                            frame.start
                                                                + hwpunit_to_px(
                                                                    nested_table.outer_margin_top
                                                                        as i32,
                                                                    self.dpi,
                                                                ),
                                                        )
                                                    })
                                                })
                                                .or_else(|| {
                                                    self.reflow_nested_table_origin(
                                                        para,
                                                        styles,
                                                        nested_table,
                                                        &ctrl_area,
                                                        nested_w,
                                                        nested_y,
                                                        owns_nested_start,
                                                    )
                                                    .map(|(x, y)| (Some(x), y))
                                                })
                                                .map(|(x, y)| (x, saved_opening_top.unwrap_or(y)))
                                                .or_else(|| saved_opening_top.map(|y| (None, y))),
                                            Self::standalone_table_char_border_fill(
                                                Some(para),
                                                nested_table,
                                                styles,
                                            ),
                                        );
                                        if owns_nested_start {
                                            if let Some(frame) = stored_float_frame.filter(|frame| {
                                                matches!(frame.flow, crate::renderer::float_placement::ParagraphFloatFlow::Exclusion)
                                                    && split_ref.is_none_or(|split| {
                                                        split.start_row == 0
                                                            && split.end_row == usize::from(nested_table.row_count)
                                                            && split.offset_within_start == 0.0
                                                            && split.content_offset == 0.0
                                                            && split.recursive_cut.is_none()
                                                            && frame.table_top + split.visible_height
                                                                + hwpunit_to_px(i32::from(nested_table.outer_margin_bottom), self.dpi)
                                                                >= frame.occupied_bottom
                                                    })
                                            }) {
                                                // 온전한 source child의 Exclusion 상자 끝까지
                                                // clip을 연다. 일부 행/내용 컷의 미소유 꼬리는
                                                // 이 원본 상자를 소유하지 않으므로 열지 않는다.
                                                if matches!(&cell_node.node_type, RenderNodeType::TableCell(cell) if cell.clip) {
                                                    cell_node.bbox.height = cell_node.bbox.height
                                                        .max(frame.occupied_bottom - cell_node.bbox.y);
                                                }
                                            }
                                        }
                                        rendered_height
                                    };
                                    let visible_table_h = split_info
                                        .as_ref()
                                        .filter(|_| {
                                            mixed_nested_split.is_some()
                                                || nested_cursor_split.is_some()
                                        })
                                        .map(|split| split.flow_height)
                                        .unwrap_or(table_h_rendered);
                                    if std::env::var_os("RHWP_DIAG_SCAN").is_some() {
                                        eprintln!("DIAG_SCAN INLINE_SLOT parent_pi={} cp={cp_idx} ctrl={ctrl_idx} tac={} table_only={table_host_line_only_fragment} empty_runs={all_runs_empty} alignment={para_alignment:?} recursive={} line={} line_widths={tac_line_widths:?} prepared_x={empty_tac_x:.3} area_x={:.3} area_w={:.3} nested_w={nested_w:.3} painted={:?}", cell_context.parent_para_index, nested_table.common.treat_as_char, split_info.as_ref().is_some_and(|split| split.recursive_cut.is_some()), empty_tac_current_line, ctrl_area.x, ctrl_area.width, cell_node.children.get(first_new_child).map(|child| child.bbox));
                                    }
                                    if empty_inline_table {
                                        empty_tac_x += nested_w
                                            + hwpunit_to_px(
                                                nested_table.outer_margin_left as i32
                                                    + nested_table.outer_margin_right as i32,
                                                self.dpi,
                                            );
                                    }
                                    // 컷 없는 저장 떠 있는 개체는 물리 본문과 여백을
                                    // 이미 확정했다. 배치가 반환한 전체 띠의 여백을
                                    // table_top에서 다시 더하지 않는다.
                                    let whole_stored_float_frame =
                                        stored_float_frame.filter(|_| {
                                            projected_table_anchor.is_none()
                                                && split_info.as_ref().is_none_or(|split| {
                                                    split.start_row == 0
                                                        && split.end_row
                                                            == usize::from(nested_table.row_count)
                                                        && split.offset_within_start == 0.0
                                                        && split.content_offset == 0.0
                                                        && split.recursive_cut.as_ref().is_none_or(
                                                            |cut| {
                                                                cut.start_cut
                                                                    .iter()
                                                                    .all(|n| *n == 0)
                                                                    && cut.end_cut.is_empty()
                                                            },
                                                        )
                                                })
                                        });
                                    let flow_end = whole_stored_float_frame
                                        .map_or_else(|| {
                                            // 투영한 유닛의 흐름은 종료 호스트와 여백을 이미 소유한다.
                                            // 본체 높이만 받은 경로에서만 같은 원본 종료 슬롯을 더한다.
                                            let trailing_host = (mixed_nested_split.is_none() && nested_cursor_split.is_none()
                                                && split_info.as_ref().is_none_or(|split| {
                                                    split.end_row == usize::from(nested_table.row_count)
                                                        && split.terminal
                                                }))
                                            .then(|| crate::renderer::float_placement::trailing_whitespace_line_in_flow_hu(&cell.paragraphs, cp_idx, nested_table, ctrl_idx))
                                            .flatten();
                                            // 반환된 표 높이는 바깥여백까지 소유한다.
                                            // 호스트 글줄만 더하고 아래 여백을 다시 소비하지 않는다.
                                            nested_y + visible_table_h + trailing_host.map_or(0.0, |h| {
                                                hwpunit_to_px(h, self.dpi)
                                            })
                                        }, |frame| {
                                            if matches!(frame.flow, crate::renderer::float_placement::ParagraphFloatFlow::NextLine) {
                                                frame.paragraph_end(para_y, 0.0)
                                            } else {
                                                // 프레임 끝은 다음 글줄 원점이다. 문단 시작으로
                                                // 환산해 다음 문단이 앞 간격을 한 번만 적용한다.
                                                let successor_before = (self.render_normalization.borrow().cell_frame_reflowed(table, cell)
                                                    && frame.stored_successor_line_origin.is_some())
                                                    .then(|| cell.paragraphs.get(cp_idx + 1))
                                                    .flatten()
                                                    .and_then(|next| styles.para_styles.get(next.para_shape_id as usize))
                                                    .map_or(0.0, |style| style.spacing_before);
                                                frame.occupied_bottom - successor_before
                                            }
                                        });
                                    let exclusion_band = stored_float_frame.filter(|frame| {
                                        frame.flow == crate::renderer::float_placement::ParagraphFloatFlow::Exclusion
                                            && matches!(nested_table.common.text_wrap, crate::model::shape::TextWrap::TopAndBottom)
                                    });
                                    if let Some(frame) = exclusion_band {
                                        // 다음 저장 줄이 표 바깥 상자 끝에서 시작하면 그 끝을
                                        // 뒤 문단의 앞 간격 계산에도 전달한다.
                                        if whole_stored_float_frame.is_some()
                                            && frame.stored_successor_line_origin == Some(flow_end)
                                        {
                                            stored_exclusion_successor = Some(flow_end);
                                        }
                                        // [#8686] 인증된 자리차지 표는 본문 흐름에서 빠진 배제 띠다.
                                        // 흐름은 호스트 문단의 글줄로만 전진하고, 이 조각이 그린
                                        // 표 끝까지를 띠로 남긴다.
                                        cell_float_bands.push(
                                            frame.table_top
                                                - hwpunit_to_px(
                                                    nested_table.outer_margin_top as i32,
                                                    self.dpi,
                                                )
                                                ..flow_end,
                                        );
                                    } else if let Some(offset) =
                                        super::table_layout::visible_host_table_lead(para, self.dpi)
                                            .filter(|_| owns_paragraph_entry)
                                    {
                                        // 표 위에 수용된 문단은 호스트 줄 뒤에서 전진한다.
                                        // 표를 이어받는 조각은 호스트 앞 공간을 다시 열지 않는다.
                                        cell_float_bands
                                            .push(para_y_before_lines + offset..flow_end);
                                    } else if stored_before_visible_host.is_none()
                                        && !self.nested_table_takes_no_flow(
                                            cell,
                                            cp_idx,
                                            nested_table,
                                        )
                                    {
                                        // 저장 호스트가 이미 예약한 표와 흐름 밖의 겹침 표는
                                        // 후속 문단의 원점을 한 번 더 전진시키지 않는다.
                                        // 표를 품은 저장 줄은 줄간격까지 이미 전진했다.
                                        para_y = if stored_line_holds_table {
                                            para_y.max(flow_end)
                                        } else {
                                            flow_end
                                        };
                                    }
                                    has_preceding_text = true;
                                }
                            }
                            _ => {}
                        }
                    }
                    if let Some(height) = deferred_opening_picture_height {
                        para_y = cell_y + pad_top + height;
                    } else if let Some(height) = self
                        .stored_partitioned_picture_fragment_height(cell, table, styles, cut_units)
                    {
                        para_y = cell_y + pad_top + height;
                    } else if rendered_top_and_bottom_non_inline
                        && !reflow_lead
                            .is_some_and(|band| (start_line..end_line).contains(&band.line))
                    {
                        if self.cell_cut_owns_deferred_picture_band(
                            cell, table, styles, cut_units, cp_idx,
                        ) {
                            if let Some(height) =
                                crate::renderer::float_placement::deferred_picture_band_height(
                                    para, self.dpi,
                                )
                            {
                                para_y = para_y_before_compose + height;
                            }
                        } else if let Some(advance) = self
                            .cell_picture_host_flow_advance(cell, table, styles, cut_units, cp_idx)
                        {
                            para_y = para_y_before_compose + advance;
                        } else {
                            para_y += self
                                .paragraph_top_and_bottom_non_inline_flow_height(&source_controls);
                        }
                    }
                    // [#7418] 저장 줄 없는 빈 host 의 TAC 표 줄 뒤에는 그 줄의 줄간격이 붙는다 —
                    // 측정(`no_ls_tac_table_host_trailing_spacing_px`)이 행 높이에 넣은 몫이다.
                    // 중첩 표가 이 조각에서 끝나지 않으면(쪽을 넘어 이어짐) 그 뒤 줄간격은
                    // 이 조각에 없다 — tac_object_host_line_height 2쪽: 3×3 표가 쪽 바닥까지
                    // 이어지는데 줄간격을 더해 칸 가운데 정렬이 6px 어긋났다.
                    // 줄간격은 **뒤에 이을 줄**이 이 조각에 있을 때만 공간을 쓴다 — 칸의
                    // 마지막 문단이거나 다음 문단이 다음 조각으로 가면 조각 끝의 말미다.
                    let next_para_in_fragment = match line_ranges.as_ref() {
                        Some(ranges) => ranges
                            .get(cp_idx + 1)
                            .is_some_and(|&(start, end)| start < end),
                        None => cp_idx + 1 < cell.paragraphs.len(),
                    };
                    if next_para_in_fragment && !nested_table_continues {
                        // 저장 successor 전진량은 호스트 전체 줄의 슬롯이다.
                        // 앞 조각이 입구를 소비했다면 현재 자식 컷의 전진 끝을
                        // 보존하고, 전체 높이로 이미 소비한 앞부분을 다시 싣지 않는다.
                        if !self.profile.get().session_edited()
                            && owns_paragraph_entry
                            && !self
                                .render_normalization
                                .borrow()
                                .cell_frame_reflowed(table, cell)
                        {
                            if let Some(advance) = cell.paragraphs.get(cp_idx + 1).and_then(|next| {
                                crate::renderer::float_placement::stored_inline_table_successor_advance(
                                    para, next, styles, self.dpi,
                                )
                            }) {
                                para_y = para_y_before_lines + advance;
                            }
                        }
                        // 재귀·혼합 컷은 CellUnit의 종료 간격을 flow_height에
                        // 이미 담는다. scalar 행 컷의 본체 높이에만 호스트의
                        // 줄 뒤·문단 뒤 간격을 한 번 더한다.
                        if let Some(spacing) =
                            crate::renderer::height_measurer::no_ls_tac_table_host_trailing_spacing_px(
                                para, styles, self.dpi,
                            )
                            .filter(|_| nested_cursor_split.is_none() && mixed_nested_split.is_none())
                        {
                            para_y += spacing
                                + styles
                                    .para_styles
                                    .get(para.para_shape_id as usize)
                                    .map_or(0.0, |style| style.spacing_after);
                        }
                    }
                    if !nested_table_continues
                        && nested_cursor_split.is_none()
                        && mixed_nested_split.is_none()
                        && !matches!(
                            stored_host_flow,
                            Some(StoredNestedHostFlow::BeforeLine { .. })
                        )
                    {
                        para_y += self.block_following_host_line_for_cut(
                            cell, table, styles, cp_idx, cut_units,
                        );
                    }
                    // [#6122] 폭 초과로 내린 개체는 composed 줄 높이에 없다 — 그 아래로
                    // 흐름을 밀지 않으면 다음 문단(캡션)이 그림 위에 겹쳐 그려진다.
                    if let Some(bottom) = wrapped_tac_flow_bottom {
                        // The signed overlap between these two source lines is local
                        // to the picture. A prior edit can move both to another page
                        // without changing their relative advance.
                        let stored_advance = next_para_in_fragment
                            .then(|| cell.paragraphs.get(cp_idx + 1).and_then(|next|
                                crate::renderer::float_placement::stored_inline_picture_successor_advance(
                                    para, next, styles, self.dpi,
                                )))
                            .flatten();
                        para_y = stored_advance.map_or_else(
                            || para_y.max(bottom),
                            |advance| para_y_before_compose + advance,
                        );
                    }
                }

                if let Some(anchor) = projected_table_anchor {
                    let first_after_table = start_line.max(anchor);
                    if first_after_table < end_line {
                        para_y = self.layout_composed_paragraph(
                            tree,
                            &mut cell_node,
                            composed,
                            styles,
                            &inner_area,
                            para_y,
                            first_after_table,
                            end_line,
                            section_index,
                            cp_idx,
                            Some(cell_context.clone()),
                            true,
                            cp_idx == last_rendered_para_idx,
                            0.0,
                            Some(para),
                            Some(bin_data_content),
                            None,
                        );
                        has_preceding_text = true;
                    }
                }
                let stored_empty_advance = (!self.profile.get().session_edited()
                    && !cell.dirty_flag
                    && !self
                        .render_normalization
                        .borrow()
                        .cell_frame_reflowed(table, cell))
                .then(|| {
                    crate::renderer::float_placement::stored_empty_successor_advance(
                        &cell.paragraphs,
                        cp_idx,
                        styles,
                        self.dpi,
                    )
                })
                .flatten();
                if let Some(advance) = stored_empty_advance {
                    let next_owned = line_ranges.as_ref().is_none_or(|ranges| {
                        ranges
                            .get(cp_idx + 1)
                            .is_some_and(|(start, end)| start < end)
                    });
                    if next_owned {
                        para_y = para_y_before_compose + advance;
                    }
                }
                // 쪽을 넘은 자식의 마지막 조각 바로 아래에 저장된 문단은 앞 간격을 따로 갖지
                // 않는다. 뒤 문단의 배치가 더할 몫을 빼서 유닛 높이와 같은 원점에 둔다.
                if mixed_nested_split.is_some()
                    && self.stored_split_child_owns_successor_spacing(cell, cp_idx + 1)
                    && cut_units.is_none_or(|(_, end)| {
                        self.cell_units(cell, table, styles)
                            .iter()
                            .take(end)
                            .any(|unit| unit.para_idx == cp_idx + 1)
                    })
                {
                    para_y -= crate::renderer::cell_paragraph_spacing_before(
                        &cell.paragraphs[cp_idx + 1],
                        cp_idx + 1,
                        styles
                            .para_styles
                            .get(cell.paragraphs[cp_idx + 1].para_shape_id as usize)
                            .map_or(0.0, |style| style.spacing_before),
                    );
                }
                let wrap_successor = collapse_stored_wrap_spacers
                    .then(|| stored_nested_table_wrap_successor(cell, cp_idx))
                    .flatten()
                    .filter(|&idx| {
                        line_ranges.as_ref().is_none_or(|ranges| {
                            ranges.get(idx).is_some_and(|&(start, end)| start < end)
                        })
                    });
                if has_table_ctrl
                    && (mixed_nested_split.is_none() || wrap_successor.is_some())
                    && !self
                        .render_normalization
                        .borrow()
                        .cell_frame_reflowed(table, cell)
                    // 이월된 띠의 다음 문단은 앞 조각에 있다. 그 저장 좌표로 이 조각을 밀지 않는다.
                    && !self.cell_cut_owns_deferred_picture_band(
                        cell, table, styles, cut_units, cp_idx,
                    )
                {
                    // LINE_SEG vpos 기반으로 para_y 보정.
                    let is_last_para = cp_idx + 1 == cell.paragraphs.len();
                    if !is_last_para {
                        if let Some(next_para) =
                            cell.paragraphs.get(wrap_successor.unwrap_or(cp_idx + 1))
                        {
                            if let Some(next_seg) = next_para.line_segs.first() {
                                // [#3637] `vertical_pos` 는 **셀 전체** 좌표라 조각 시작
                                // 유닛만큼의 원점이 빠져 있지 않다. 조각 후반부(start_cut 이
                                // 큰 연속 조각)에서 이 스냅은 문단을 셀 상자 밖으로 밀어내고,
                                // 그 글자는 어느 렌더 경로에도 보이지 않는다 — 텍스트 추출에만
                                // 남는다(156083443 보도자료 10쪽: cp=164 다음이 vpos=72846
                                // → y=1018.5, 셀 바닥 1005.1).
                                //
                                // 원점을 빼는 교정은 #3654 에서 실패했다. para_y 를 낮추면 그
                                // 값이 다시 컷 판정으로 되먹임되어 다른 문서에 새 넘침을
                                // 만든다. 이 스냅은 **밀어내기 전용**(`max`)이므로 셀 바닥으로
                                // 상한만 두면 밀림을 막으면서 기존 위치는 보존한다 — 스냅이
                                // 필요했던 쪽 안 문단은 상자 안이라 상한에 걸리지 않는다.
                                //
                                // 그래서 두 가지를 함께 건다.
                                //   ① 조각 원점(frag_vpos_origin)을 빼 조각-상대 좌표로
                                //   ② 그래도 남는 셀 내부 도약(#3654 가 걸린 자리, 소방방재
                                //      45,290 HU)에 대비해 셀 바닥으로 상한
                                // ①만으로는 #3654 처럼 도약 문서에서 여전히 밀려나고,
                                // ②만으로는 상한에서 멈춘 뒤 뒤 문단이 그 아래로 쌓인다.
                                // [#5995] 저장 vpos 는 다음 문단의 spacing_before 를
                                // 이미 포함한다. vpos 사다리를 신뢰하는 1×1 선형
                                // 셀에서는 layout_composed_paragraph 의 재가산 몫을
                                // 빼고 밀어야 이중 가산이 없다(위 preserve 스냅과
                                // 같은 규약). 그 외 형상은 기존 밀어내기 보존.
                                // 빈 host 의 글 위아래 블록 표가 밀어낸 흐름에서는 뒤 문단 앞 간격이
                                // 표 띠에 흡수된다(`absorbed_block_host_successor_y`). 저장 vpos
                                // 하한도 그 앞 간격을 빼고 적용해야 사다리를 넘어 밀지 않는다.
                                // 쪽을 넘는 host(앞 조각에서 이어받음·다음 조각으로 이어짐)는 host
                                // 글줄 끝과 표 하단이 이 조각에 함께 없다 — host 의 모든 유닛(글줄과
                                // 중첩 표 모든 행)을 이 컷이 소유할 때만.
                                let host_owned_here = self.cut_owns_whole_paragraph(
                                    cell, table, styles, cut_units, cp_idx,
                                );
                                let absorbed_spacing = if wrap_successor.is_none()
                                    && host_owned_here
                                {
                                    let occupied_bottom = stored_exclusion_successor
                                        .map_or(para_y, |end| para_y.max(end));
                                    self.absorbed_block_host_successor_y(
                                        para,
                                        &composed_store
                                            .get(cp_idx, cell, inner_width, styles, self)
                                            .lines,
                                        cp_idx,
                                        cell.paragraphs.len(),
                                        styles,
                                        para_y_before_compose,
                                        occupied_bottom,
                                        next_para,
                                    )
                                    .map(|(y, spacing)| {
                                        para_y = y;
                                        spacing
                                    })
                                } else {
                                    None
                                };
                                let next_spacing_before = if let Some(spacing) = absorbed_spacing {
                                    spacing
                                } else if preserve_linear_single_cell_vpos
                                    || wrap_successor.is_some()
                                    || (!self.profile.get().session_edited()
                                        && !self.render_normalization.borrow().cell_frame_reflowed(table, cell)
                                        && crate::renderer::float_placement::stored_column_top_spacing_before(
                                            &cell.paragraphs,
                                            wrap_successor.unwrap_or(cp_idx + 1),
                                            styles.para_styles.get(next_para.para_shape_id as usize)
                                                .map_or(0.0, |style| style.spacing_before),
                                            styles, self.dpi,
                                        ).is_some())
                                    // 저장 줄의 전진 등식이 다음 문단의 앞 간격까지 정확히 닫으면
                                    // 저장 vpos 에 그 간격이 이미 들어 있다.
                                    || (!self.profile.get().session_edited()
                                        && !self.render_normalization.borrow().cell_frame_reflowed(table, cell)
                                        && crate::renderer::float_placement::stored_inline_table_successor_advance(
                                            para, next_para, styles, self.dpi,
                                        ).is_some())
                                {
                                    styles
                                        .para_styles
                                        .get(next_para.para_shape_id as usize)
                                        .map(|s| s.spacing_before)
                                        .unwrap_or(0.0)
                                } else {
                                    0.0
                                };
                                // [#8810] 이 조각에서 host 앞에 저장 줄 없는 글 문단이
                                // 있으면 사다리의 절대 좌표는 낡았다(저장 뒤 글을 고치고 줄
                                // 정보를 지운 문단의 저장 당시 높이를 품는다). 그때는 저장
                                // vpos 를 **host 줄 원점에서의 거리**로만 읽어 host 가 실제로
                                // 놓인 자리(`stored_host_flow_entry`)에서 잰다 — 칸 유닛 측정
                                // (`cell_units`)이 host 줄을 재는 것과 같은 값이다. 사다리가
                                // 온전하면 종전대로 절대 좌표로 맞춘다(흐름이 저장보다 짧은
                                // host 를 저장 자리로 되돌린다).
                                //
                                // host 의 저장 원점은 이 조각에서 그리기 시작한 줄이다.
                                // 앞 쪽이 host 의 앞 유닛을 이미 소비했으면 조각 원점
                                // (`frag_vpos_origin`, #5880 소비분 포함)이 그 자리다.
                                let fragment_first_para = line_ranges
                                    .as_ref()
                                    .and_then(|ranges| {
                                        ranges.iter().position(|&(start, end)| start < end)
                                    })
                                    .unwrap_or(0);
                                let ladder_is_stale = cell
                                    .paragraphs
                                    .get(fragment_first_para..cp_idx)
                                    .is_some_and(|before| {
                                        before.iter().any(crate::renderer::para_is_unstored_text)
                                    });
                                let next_vpos_y = if ladder_is_stale {
                                    let host_origin_hu = cell
                                        .paragraphs
                                        .get(cp_idx)
                                        .and_then(|host| {
                                            host.line_segs
                                                .get(start_line)
                                                .or_else(|| host.line_segs.first())
                                        })
                                        .map_or(frag_vpos_origin, |seg| {
                                            seg.vertical_pos.max(frag_vpos_origin)
                                        });
                                    stored_host_flow_entry
                                        + hwpunit_to_px(
                                            (next_seg.vertical_pos - host_origin_hu).max(0),
                                            self.dpi,
                                        )
                                } else {
                                    text_y_start
                                        + hwpunit_to_px(
                                            (next_seg.vertical_pos - frag_vpos_origin).max(0),
                                            self.dpi,
                                        )
                                } - next_spacing_before;
                                let cell_content_bottom =
                                    cell_content_bottom(cell_y, cell_h, pad_bottom);
                                para_y = para_y.max(next_vpos_y.min(cell_content_bottom));
                            }
                        }
                    }
                }
                if let Some(StoredNestedHostFlow::BeforeLine { height }) = stored_host_flow {
                    // 행 컷이 수용한 같은 문단 유닛의 끝을 다음 흐름으로 전달한다.
                    // 자식의 반환 높이는 부모 종료 줄이나 예약 간격을 소유하지 않는다.
                    para_y = stored_host_flow_entry + height;
                    if std::env::var_os("RHWP_DIAG_SCAN").is_some() {
                        eprintln!("DIAG_STORED_NESTED_HOST_FLOW cp={cp_idx} entry={stored_host_flow_entry:.6} height={height:.6} end={para_y:.6}");
                    }
                }
            }
            // [#8686] 조각 내용은 흐름을 전진시키지 않은 자리차지 표의 띠 끝까지다.
            para_y = cell_float_bands
                .iter()
                .map(|band| band.end)
                .fold(para_y, f64::max);

            // [#7095] 쪽이 정한 비끝 조각 상자 안에서 칸 `valign=Center` 를 적용한다.
            //
            // 한/글 2020 정본(156060125, `pdf/tac_object_host_line_height-2020.pdf`)의
            // 3~9쪽 조각은 줄마다 `칸 내용 위 + 저장 vpos` 에 쪽별 상수 하나를 더한 자리에
            // 놓이고(쪽 안 편차 0.6px 이하), 그 상수는 `(상자 안 높이 − 조각 내용 높이) / 2`
            // 와 0.55~0.93px 안에서 맞는다. #4042 가 막은 것은 **칸 전체** 내용으로 잰
            // 가운데 정렬이고, 이 조각의 내용만 재면 한/글과 같은 가운데 정렬이 된다.
            // 같은 형상의 `valign=Top` 칸(148738070)은 정본이 상자 위에 붙으므로 건드리지 않는다.
            //
            // 조각 내용 높이는 실제 배치 커서(`para_y`)에 **이 조각이 소유했지만 그리지
            // 않은 꼬리 빈 문단**의 저장 줄 상자를 더한다. 글자가 없어도 줄 상자는 공간을
            // 차지한다 — 정본 4·5·6쪽은 그 빈 줄(p67·p96·p121) 바닥까지를 내용으로 센다.
            let mut placed_dy = 0.0_f64;
            if centers_pinned_fragment
                && matches!(effective_align, VerticalAlign::Top)
                // 이미 첫 원본 띠가 소유한 위치를 남은 여유로 다시 가운데로 옮기지 않는다.
                && !first_source_band_owns_position
            {
                let trailing_empty_extent = cut_units
                    .and_then(|(_, end_unit)| {
                        let units = self.cell_units(cell, table, styles);
                        let last_owned = units.get(end_unit.checked_sub(1)?)?.para_idx;
                        if last_owned <= last_rendered_para_idx
                            || !cell.paragraphs[last_rendered_para_idx + 1..=last_owned]
                                .iter()
                                .all(|para| para.text.is_empty() && para.controls.is_empty())
                        {
                            return None;
                        }
                        let rendered_end = line_ranges.as_ref()?.get(last_rendered_para_idx)?.1;
                        let rendered_seg = cell.paragraphs[last_rendered_para_idx]
                            .line_segs
                            .get(rendered_end.checked_sub(1)?)?;
                        let tail_seg = cell.paragraphs[last_owned].line_segs.last()?;
                        let delta = (tail_seg.vertical_pos + tail_seg.line_height)
                            - (rendered_seg.vertical_pos + rendered_seg.line_height);
                        (delta > 0).then(|| hwpunit_to_px(delta, self.dpi))
                    })
                    .unwrap_or(0.0);
                let content_height = (para_y - text_y_start) + trailing_empty_extent;
                // [#7063 레인②] 가운데정렬의 기준은 테두리 상자의 안높이다 —
                // `inner_height` 는 예산이 자른 내용 높이라 쪽 상자로 고정한 조각에서 갈린다.
                let dy = ((cell_h - pad_top - pad_bottom).max(0.0) - content_height) / 2.0;
                if dy > 0.0 {
                    placed_dy = dy;
                    let box_top = cell_node.bbox.y;
                    for child in &mut cell_node.children {
                        // 앞 조각이 소유한 줄은 상자 위 clip 밖에 남는다 — 내리면 보이게 된다.
                        if child.bbox.y + 0.5 >= box_top {
                            translate_render_subtree_y(child, dy);
                        }
                    }
                }
            }
            // 각주 참조 번호
            for para in &cell.paragraphs {
                self.add_footnote_superscripts(tree, &mut cell_node, para, styles);
            }

            // [#4159] `end_cut=[]`인 종료 유닛 창은 이후 continuation이 없다. 재귀
            // 중첩 표의 bottom stroke가 top padding만큼 셀 clip을 넘는 경우에만
            // 현재 셀 bbox를 포섭 확장한다. `eu < usize::MAX` 비종료 조각은 보존한다.
            let terminal_cell_fragment =
                cut_units.is_some_and(|(_, end_unit)| end_unit == usize::MAX);
            expand_terminal_cell_clip_to_nested_table_descendants(
                &mut cell_node,
                terminal_cell_fragment,
            );
            if terminal_cell_fragment && cell_end_row == row_count {
                // 뒤 조각은 경계를 넘는 마지막 줄을 소유할 수 없다.
                // 잔여 조각을 억제하기 전에 그 줄을 복구하되, 다른 행이나 꼬리말에는 넘기지 않는다.
                let (_, body_y, _, body_h) = self.current_body_area.get();
                let paint_bottom = if body_h > 0.0 {
                    (body_y + body_h).min(tree.page_size().1)
                } else {
                    tree.page_size().1
                };
                let previous_bottom = cell_node.bbox.y + cell_node.bbox.height;
                expand_page_fragment_clip_to_own_text_lines(&mut cell_node, paint_bottom, true);
                let recovered_bottom = cell_node.bbox.y + cell_node.bbox.height;
                if collapse_stored_wrap_spacers && recovered_bottom > previous_bottom + 0.01 {
                    cell_node.bbox.height = (recovered_bottom + pad_bottom.max(0.0))
                        .min(paint_bottom)
                        - cell_node.bbox.y;
                }
            }

            // 셀 테두리를 엣지 그리드에 수집 (인접 셀 중복 제거)
            {
                let cell_end_row_idx = cell_row + cell.row_span as usize;
                let first_ri = render_rows.iter().position(|&r| r == cell_row).or_else(|| {
                    render_rows
                        .iter()
                        .position(|&r| r > cell_row && r < cell_end_row_idx)
                });
                let last_ri = render_rows
                    .iter()
                    .rposition(|&r| r >= cell_row && r < cell_end_row_idx);
                if let (Some(fri), Some(lri)) = (first_ri, last_ri) {
                    if let Some(bs) = border_style {
                        collect_cell_borders(
                            &mut *h_edges,
                            &mut *v_edges,
                            cell_col,
                            fri,
                            cell.col_span as usize,
                            lri + 1 - fri,
                            &bs.borders,
                        );
                    }
                    mark_cell_span_interior_covered(
                        &mut *h_span_covered,
                        &mut *v_span_covered,
                        cell_col,
                        fri,
                        cell.col_span as usize,
                        lri + 1 - fri,
                    );
                }
            }

            // [#6976] 배치 뒤 행 단위 상자 접기 — 이 조각의 마지막 그린 행에서 바닥을
            // 공유하는 칸들이 실제로 남긴 여분의 **최솟값**을 모은다. 상자를 접어도 어느 칸의
            // 내용·아래여백도 잘리지 않는 상한이다.
            if let Some(fold_row) = fold_last_row {
                if row_band::owns_fragment_bottom(cell_row, cell.row_span as usize, fold_row)
                    && !is_repeated_header_cell
                {
                    // 배치 커서(`para_y`)는 줄 상자 바닥과 다를 수 있다 — 상자 **안에 있던**
                    // 가시 자손의 바닥도 함께 본다. 상자 밖으로 나간 자손은 이 조각이 이미
                    // 잘라 낸 것이므로 세지 않는다(세면 접기가 영영 멈춘다).
                    let box_top = cell_node.bbox.y;
                    let box_bottom = cell_y + cell_h;
                    fn in_box_bottom(node: &RenderNode, top: f64, bottom: f64) -> f64 {
                        let mut b: f64 = f64::NEG_INFINITY;
                        if node.visible {
                            let nb = node.bbox.y + node.bbox.height;
                            if node.bbox.y + 0.5 >= top && nb <= bottom + 0.5 {
                                b = nb;
                            }
                        }
                        for child in &node.children {
                            b = b.max(in_box_bottom(child, top, bottom));
                        }
                        b
                    }
                    let mut content_bottom = para_y + placed_dy;
                    for child in &cell_node.children {
                        content_bottom =
                            content_bottom.max(in_box_bottom(child, box_top, box_bottom));
                    }
                    *fold_slack =
                        fold_slack.min(box_bottom - (content_bottom + pad_bottom.max(0.0)));
                }
            }

            // [#8715] 행 블록 안에서 중첩 표가 이 조각 경계에서 행 단위로 나뉜 칸은 위 붙임(#4042)으로 배치한 뒤,
            // 이 조각에 실제로 그린 내용 범위를 칸 정렬로 조각 상자 안에 놓는다. 한/글 2020 정본
            // (상주시 별표 6~8쪽): 행 7·10 의 머리·꼬리 조각 내용은 남는 여백의 절반만큼 내려온다
            // (7쪽 행 10 머리 +4px = (304.96 − 296.9)/2). 다음 쪽으로 넘어갈 내용까지 세어 가운데
            // 두지 않는다 — 기준은 이 조각에 그린 범위다. 문단 경계에서 나뉜 칸(5쪽 행 3)은
            // 위 붙임 그대로다.
            // 행 블록(다른 열의 걸침 칸이 이 행을 덮는다) 안의 칸이 해당한다 — 걸침 칸 없는
            // 여러 행 표(9038 44쪽 25×1 · 6790 4×1)의 잘린 칸은 한/글도 위 붙임이다.
            let in_row_block = table.cells.iter().any(|other| {
                other.col != cell.col
                    && other.row_span > 1
                    && other.row <= cell.row
                    && cell.row < other.row + other.row_span
            });
            // 쪽에 바로 놓인 한 칸 표의 중간 조각도 같다. 앞뒤 경계가 모두 중첩 표를 나누면 한/글은 이
            // 조각에 놓인 내용을 상자 안에서 칸 정렬로 놓는다(문서 이슈 #866 107쪽: 여분 8.6px, 내용이
            // 4.4px 아래). 다른 칸 안에 든 한 칸 표의 조각은 부모 컷이 상자를 정하므로 위 붙임이다
            // (`table_giant_cell_overfill` 43쪽 · `18098267_nested_fragment_origin` 2쪽 인쇄본).
            // 첫 조각과 마지막 조각은 저장된 첫 줄 자리와 내용으로 닫는 상자를 그대로 쓴다.
            let single_cell = !in_row_block
                && enclosing_cell_ctx.is_none()
                && table.row_count == 1
                && table.col_count == 1;
            if effective_align == VerticalAlign::Top
                && cell.vertical_align != VerticalAlign::Top
                && (in_row_block || table.col_count > 1 || single_cell)
                && (is_in_split_row || is_rowbreak_straddle)
                && cut_units.is_some_and(|(start, end)| {
                    let units = self.cell_units(cell, table, styles);
                    let opens = Self::cut_boundary_splits_nested_table(&units, start);
                    let closes = Self::cut_boundary_splits_nested_table(&units, end);
                    // 여러 열은 한쪽 컷으로도 정렬한다. 독립 한 칸 표만 양쪽 컷이 필요하다.
                    if !single_cell {
                        opens || closes
                    } else {
                        opens && closes
                    }
                })
            {
                let inner_top = cell_y + pad_top;
                let inner_bottom = cell_y + cell_h - pad_bottom;
                let is_cell_frame = |node: &RenderNode| {
                    (node.bbox.y - cell_y).abs() < 0.1 && node.bbox.height >= cell_h - 0.1
                };
                let mut content_top = f64::INFINITY;
                let mut content_bottom = f64::NEG_INFINITY;
                let mut overflows = false;
                for child in cell_node
                    .children
                    .iter()
                    .filter(|c| c.visible && !is_cell_frame(c))
                {
                    content_top = content_top.min(child.bbox.y);
                    content_bottom = content_bottom.max(child.bbox.y + child.bbox.height);
                    overflows |= child.bbox.y + child.bbox.height > inner_bottom + 0.5;
                }
                // 조판이 이 조각 내용 높이를 계상하지 못한 경로(창 합성 등, 0)는 근거가 없으므로
                // 위 붙임 그대로 둔다(6790 1쪽 · 1949 102쪽 정본은 위 붙임).
                if content_top.is_finite()
                    && !overflows
                    && content_top >= inner_top - 0.5
                    && (centered_content_height > 0.5 || single_cell)
                {
                    // 내용 높이는 조판이 계상한 높이(끝 줄간격 포함)와 실제로 그린 범위(문단 기준
                    // 오프셋으로 내려간 중첩 표 포함) 중 큰 쪽이다. 어느 한쪽만 쓰면 다른 쪽이
                    // 빠뜨린 몫만큼 내용을 더 내린다(5884: 계상 = 안쪽 높이 → 0).
                    // 한 칸 표의 중간 조각은 나뉜 중첩 표의 아래 바깥 여백까지가 내용이다.
                    let closing_margin = cut_units
                        .filter(|_| single_cell)
                        .and_then(|(_, end)| {
                            let units = self.cell_units(cell, table, styles);
                            let host = units.get(end.checked_sub(1)?)?.para_idx;
                            cell.paragraphs
                                .get(host)?
                                .controls
                                .iter()
                                .find_map(|control| match control {
                                    Control::Table(nested) => Some(hwpunit_to_px(
                                        i32::from(nested.outer_margin_bottom),
                                        self.dpi,
                                    )),
                                    _ => None,
                                })
                        })
                        .unwrap_or(0.0);
                    let content_height =
                        centered_content_height.max(content_bottom + closing_margin - inner_top);
                    let slack = (inner_bottom - inner_top - content_height).max(0.0);
                    let dy = match cell.vertical_align {
                        VerticalAlign::Center => slack / 2.0,
                        VerticalAlign::Bottom => slack,
                        VerticalAlign::Top => 0.0,
                    };
                    if dy > 0.25 {
                        for child in cell_node.children.iter_mut().filter(|c| !is_cell_frame(c)) {
                            Self::translate_subtree_y(child, dy);
                        }
                    }
                }
            }

            table_node.children.push(cell_node);
            table_node.children.extend(cell_diagonals);
        }
    }

    /// [#7095] 본문을 통째로 담은 1×1 `RowBreak` 표의 쪽 조각인가.
    ///
    /// 이 형상에서 한컴은 조각 상자 상단을 본문 상단 + 표 `outer_margin_top` 에 둔다
    /// (정본 156060125 engine 2020: 2·3·10쪽 모두 47.15px = 45.35 + 141HU).
    /// 다중 행·열 분할 표는 이 근거가 없으므로 종전 계약을 유지한다.
    ///
    /// 마지막이 아닌 조각의 상자를 쪽이 정하는 축은 같은 술어로 아래에서 닫는다.
    /// 칸 내용을 그 상자 안에서 `valign` 으로 배치하는 축은 아직 열려 있다 — `#7095`.
    /// 쪽 경계로 잘리는 칸은 `effective_align` 이 `Top` 이라(이 파일 위쪽 #4042),
    /// 고정한 상자 아래에 빈 밴드가 남는다(7062 2쪽 1025.8..1043.9).
    fn single_cell_rowbreak_page_fragment(&self, table: &crate::model::table::Table) -> bool {
        // [#7063 레인①] `#7095` 의 조각 상자 계약에는 **계보 구분이 없다.** 그 이슈가
        // `hwp5_stored_pagination_layout` 을 요구한 것은 근거 문서가 native HWP5 저장본
        // (156060125 · 30269)뿐이었기 때문이고, 원본 HWPX 정본을 뜨면 같은 값이 나온다.
        //
        // 정본 실측(쪽 척도 제거 후, 조각 윗변 = 흐름 + `outMargin.top`):
        //
        // ```text
        //   pdf/hwpx_sample2-hwpx-2020.pdf        141HU  37.80 → 39.70   정본 39.64  (6쪽)
        //                                           0HU  37.80   불변    정본 37.72  ← 0 대조군
        //   pdf/rowbreak-problem-pages-hwpx-2020.pdf
        //                                         283HU  94.50 → 98.30   정본 98.29  (3쪽)
        //                                           0HU  94.50   불변    정본 94.46  ← 0 대조군
        //   pdf/issue2004_cell_image_stack-hwpx-2020.pdf
        //                                         283HU 123.90 → 127.70  정본 127.70 (4쪽)
        //                                         283HU  83.10 →  86.90  정본  86.95 (5~8쪽)
        // ```
        //
        // 잔차는 선언값 두 종에서 ≤0.06px 이고 `omT=0` 표는 이미 맞는다 — 상수 보정이 아니라
        // **선언 여백 그 자체**다. `issue2004` 는 같은 문서의 HWP 쌍둥이가 `#7095` 로 이미
        // 정본과 맞고 HWPX 만 여백만큼 위였던 자리라, 두 계보가 같은 정본으로 모인다.
        //
        // 형상 조건(1×1 · 비-TAC · RowBreak)은 `#7095` 그대로 둔다. 행·열을 열면 samples
        // 전수 overflow 가 2561 → 2614, text-overlap 3537 → 3551 로 34문서가 어긋난다(실측).
        //
        // **예산(`typeset` 조각 예산)은 종전 계보 게이트를 유지한다.** 이 술어가 paint 에서
        // 여는 상자는 종전보다 **크기만** 하므로(쪽이 정한 아래끝까지) 예산이 이미 정한 컷이
        // 상자 밖으로 나가지 않는다. 예산까지 함께 열면 `issue3236_split_table` 의 쪽수
        // 정답지(2쪽)가 3쪽으로 깨진다 — 2쪽 끝 한 줄이 밀린다(실측).
        //
        // `#7098` 이 기록한 `rowbreak-problem-pages.hwpx` 15쪽 text_overlap 1 → 2 는 남는다.
        // 그 쪽은 칸 안 글상자가 꼬리말을 파고드는 **선행** 결함 자리이고(정본 본문 마지막
        // 글자 1008.80 · 그 글상자는 정본에 없다), 겹침 **면적**은 325.6 → 312.9 로,
        // 최대 겹침 높이는 7.08 → 5.23 으로 줄어든다. 근거는 `text_overlap_baseline.tsv` 머리말.
        crate::renderer::float_placement::native_single_cell_rowbreak_page_fragment(true, table)
    }

    /// 표의 일부 행만 레이아웃한다 (페이지 분할).
    ///
    /// `start_row..end_row` 범위의 행만 렌더링한다.
    /// `is_continuation`이 true이고 repeat_header인 표면 행0(제목행)을 먼저 렌더링한다.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn layout_partial_table(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        paragraphs: &[Paragraph],
        para_index: usize,
        control_index: usize,
        section_index: usize,
        styles: &ResolvedStyleSet,
        outline_numbering_id: u16,
        col_area: &LayoutRect,
        y_start: f64,
        bin_data_content: &[BinDataContent],
        start_row: usize,
        end_row: usize,
        is_continuation: bool,
        start_cut: &[usize],
        end_cut: &[usize],
        is_block_split: bool,
        // [#6935] 시작 컷의 인덱스 공간 — 끝 컷과 다를 수 있다.
        start_cut_is_block: bool,
        row_cursor_is_nested: bool,
        end_row_owns_stored_frame: bool,
        computed_fragment_frame: bool,
        end_row_height_override: Option<f64>,
        start_row_height_override: Option<f64>,
        remaining_child_row: Option<(usize, f64)>,
        straddle_row_relief: &[(usize, f64)],
        straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
        host_margin_left: f64,
        host_margin_right: f64,
        measured_table: Option<&MeasuredTable>,
        enclosing_cell_ctx: Option<&CellContext>,
        clamp_header_negative_para_offset: bool,
        probe: Option<&PartialTableCellProbe>,
        resolved_table_top: Option<f64>,
        resolved_table_left: Option<f64>,
        predecessor_flow_bottom: Option<f64>,
    ) -> f64 {
        let para = match paragraphs.get(para_index) {
            Some(p) => p,
            None => return y_start,
        };
        let outer_table = match para.controls.get(control_index) {
            Some(Control::Table(t)) => t,
            _ => return y_start,
        };
        let repeat_fragment_outer_margin = computed_fragment_frame || repeats_native_empty_host_rowbreak_fragment_margin(
            self.profile.get().hwp5_stored_pagination_layout(),
            paragraphs,
            para_index,
            control_index,
        ) || crate::renderer::float_placement::stored_empty_offset_rowbreak_fragment_repeats_outer_margin(
            self.profile.get().hwp5_stored_pagination_layout() || self.profile.get().hwpx_stored_layout(),
            para, outer_table,
        ) || crate::renderer::float_placement::stored_repeated_header_rowbreak_outer_frame(
                self.profile.get(), para, outer_table,
        ) || crate::renderer::float_placement::computed_rowbreak_owns_outer_frame(
                para, outer_table, start_cut,
        ) || crate::renderer::float_placement::stored_rowbreak_owns_fragment_outer_frame(
                para, outer_table,
        ) || matches!(
            outer_table.layout_page_break(),
            crate::model::table::TablePageBreak::CellBreak
        )
            && crate::renderer::float_placement::empty_host_cellbreak_fragment_repeats_outer_margin(
                self.profile.get().hwp5_stored_pagination_layout()
                    || self.profile.get().hwpx_stored_layout(),
                para,
                outer_table,
            );
        let pre_emitted_host_height = self
            .pre_emitted_host_heights
            .borrow()
            .get(&para_index)
            .copied()
            .unwrap_or(0.0);
        let pre_emitted_host_content_height = self
            .pre_emitted_host_content_heights
            .borrow()
            .get(&para_index)
            .copied()
            .unwrap_or(pre_emitted_host_height);
        let host_line_spacing =
            crate::renderer::float_placement::block_table_caption_host_spacing_px(
                para,
                outer_table,
                self.dpi,
            );

        self.layout_partial_table_resolved(
            tree,
            col_node,
            outer_table.as_ref(),
            PartialTableHostContext {
                paragraphs,
                para_index,
                control_index,
                repeat_fragment_outer_margin,
                pre_emitted_host_height,
                pre_emitted_host_content_height,
                host_line_spacing,
                resolved_table_top,
                resolved_table_left,
                predecessor_flow_bottom,
                end_row_owns_stored_frame,
                computed_fragment_frame,
                remaining_child_row,
            },
            section_index,
            styles,
            outline_numbering_id,
            col_area,
            y_start,
            bin_data_content,
            start_row,
            end_row,
            is_continuation,
            start_cut,
            end_cut,
            is_block_split,
            start_cut_is_block,
            row_cursor_is_nested,
            end_row_height_override,
            start_row_height_override,
            straddle_row_relief,
            straddle_page_bands,
            host_margin_left,
            host_margin_right,
            measured_table,
            enclosing_cell_ctx,
            clamp_header_negative_para_offset,
            probe,
        )
    }

    /// 이미 원본 표와 host 문맥이 해석된 부분 표 렌더 구현.
    ///
    /// 재귀 child cursor는 이 경로를 직접 호출해 문서 소유 `&Table`의 안정 주소를
    /// 유지한다. 그러면 `cell_units_cache`와 `table_nested_text_flag_cache`가 페이지마다
    /// 생성·폐기되는 clone의 재사용 주소를 잘못 적중하지 않는다.
    #[allow(clippy::too_many_arguments)]
    fn layout_partial_table_resolved(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        outer_table: &crate::model::table::Table,
        host: PartialTableHostContext<'_>,
        section_index: usize,
        styles: &ResolvedStyleSet,
        outline_numbering_id: u16,
        col_area: &LayoutRect,
        y_start: f64,
        bin_data_content: &[BinDataContent],
        start_row: usize,
        end_row: usize,
        is_continuation: bool,
        start_cut: &[usize],
        end_cut: &[usize],
        is_block_split: bool,
        // [#6935] 시작 컷의 인덱스 공간 — 끝 컷과 다를 수 있다.
        start_cut_is_block: bool,
        row_cursor_is_nested: bool,
        end_row_height_override: Option<f64>,
        start_row_height_override: Option<f64>,
        straddle_row_relief: &[(usize, f64)],
        straddle_page_bands: &[crate::renderer::pagination::StraddleCellCarry],
        host_margin_left: f64,
        host_margin_right: f64,
        measured_table: Option<&MeasuredTable>,
        enclosing_cell_ctx: Option<&CellContext>,
        clamp_header_negative_para_offset: bool,
        probe: Option<&PartialTableCellProbe>,
    ) -> f64 {
        let PartialTableHostContext {
            paragraphs,
            para_index,
            control_index,
            repeat_fragment_outer_margin,
            pre_emitted_host_height,
            pre_emitted_host_content_height,
            host_line_spacing,
            resolved_table_top,
            resolved_table_left,
            predecessor_flow_bottom,
            end_row_owns_stored_frame,
            computed_fragment_frame,
            remaining_child_row,
        } = host;
        let _host_scope = self.reflow_block_host_scope(
            enclosing_cell_ctx.is_none(),
            col_area.x + host_margin_left,
            y_start,
        );

        // [Issue #4326] 쪽 나누기는 투명한 1×1 감싸기 표 안의 중첩 표 행을 의도적으로 사용할 수 있다.
        // 측정 경로는 감싸기 해제 규칙 도입 때부터 이 유효 표를 사용했지만, `PartialTable`은
        // 바깥 개체만으로 원본을 식별했다. `start_row`/`end_row`가 바깥 표의 행인지
        // 해제된 중첩 표의 행인지 여기서 `end_row <= outer_table.row_count`로 다시 추정했다.
        // 이 추정은 중첩 표의 실제 단일 행 조각(`end_row == 1`)을 바깥 감싸기 표의 행 0과 구분하지 못했다.
        // #4326의 `margin_bottom` 스윕에서는 40개 중 24개 값에서 표 조각이 중복 출력되고 본문을 넘쳤다.
        // 이제 `row_cursor_is_nested`가 쪽 나누기의 좌표계 판정을 데이터로 전달하므로
        // 두 번째 추정 없이 해당 경로로 직접 보낸다.
        //
        // Native HWP5의 RowBreak 감싸기 표는 부분 커서가 자신의 바깥 행을 가리킬 때만
        // 물리 클립과 프레임을 소유한다(#1921 16쪽, #3637, HWP 2020 7쪽).
        // `row_cursor_is_nested == false`일 때 이 경로를 그대로 유지한다.
        let table = if row_cursor_is_nested {
            transparent_nested_table(outer_table, styles)
        } else {
            outer_table
        };
        let _rows = self.table_rows_scope(table);
        let _row_heights = self.table_row_heights_scope(outer_table, styles);

        let external_frame = (!row_cursor_is_nested && !is_block_split && !start_cut_is_block)
            .then(|| self.reflow_unrestricted_fragment_frame(table, start_cut, end_cut, styles))
            .flatten();
        let parent_owned = external_frame.is_none_or(|frame| frame.parent_owned);
        let repeat_fragment_outer_margin = repeat_fragment_outer_margin && parent_owned;

        // 컷과 원본 물리 상자를 같은 확인 결과로 소비한다. 첫 조각의 남은 빈 띠와
        // 뒤 조각의 글줄 끝·패딩을 서로 다른 높이 추측으로 바꾸지 않는다.
        let stored_nested_text_frame = self.stored_nested_text_frame_for_cut(
            table,
            start_cut,
            end_cut,
            start_cut_is_block,
            is_block_split,
        );
        let end_row_height_override = stored_nested_text_frame
            .filter(|_| !is_continuation)
            .map(|frame| hwpunit_to_px(frame.body_height_hu, self.dpi))
            .or(end_row_height_override);
        let start_row_height_override = stored_nested_text_frame
            .filter(|_| is_continuation)
            .map(|frame| hwpunit_to_px(frame.body_height_hu, self.dpi))
            .or(start_row_height_override);
        let resolved_table_top = resolved_table_top.or_else(|| {
            stored_nested_text_frame
                .map(|_| y_start + hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi))
        });

        if table.cells.is_empty() {
            return y_start;
        }

        // PageItem에는 내용 소유를 나타내는 연속 소스 컷을 보존한다. 예약 경로와
        // 동일한 물리 시작점을 사용해 앞 저장 프레임의 빈 꼬리를 다시 그리지 않는다.
        // 블록 컷은 행 컷과 슬롯 공간이 다르므로 이 행별 변환의 대상이 아니다.
        let physical_start_cut = if start_cut_is_block {
            start_cut.to_vec()
        } else {
            self.skip_leading_free_spacers_in_row_cut(table, start_row, start_cut, styles)
        };
        let start_cut = physical_start_cut.as_slice();

        // [#3820 단계120] 원본 HWP5의 빈 호스트 1×1 RowBreak 표는 common.height에
        // 첫 조각의 물리 높이를 저장하고, 다음 쪽의 셀 LINE_SEG 사다리를 0에서
        // 재시작할 수 있다. 이 배치 근거를 쪽 나누기와 구분한다. 내용 소유는
        // PageItem 컷과 논리 소비 높이를 기준으로 유지한다.
        let stored_reset_paint_geometry =
            if enclosing_cell_ctx.is_none() && std::ptr::eq(table, outer_table) {
                paragraphs.get(para_index).and_then(|host_para| {
                    native_hwp5_stored_reset_fragment_paint_geometry(
                        self.profile.get().hwp5_stored_pagination_layout(),
                        host_para,
                        table,
                        is_continuation,
                        start_cut,
                        end_cut,
                    )
                })
            } else {
                None
            };

        // 분할 표 첫 부분: 문단 기준 양수 vert_offset 적용.
        // [Task #712] HwpUnit=u32 이라 `vertical_offset > 0` 는 음수 비트표현
        // (예: -1796 HU = 0xFFFFF8FC = 4294965500u32) 도 양수로 통과시켜
        // 후속 `as i32` 캐스트에서 음수가 적용 → 표가 위로 점프, 직전 인라인
        // 표 영역 침범. 비-Partial 경로(`table_layout.rs:1069+`)는 동일 분기에
        // `raw_y.max(y_start)` 클램프가 있어 음수 무력화. Partial 경로에는
        // 클램프가 없으므로 게이트를 signed 비교로 정정해 동등 효과.
        let vert_off_signed = table.common.vertical_offset as i32;
        // [#6143] 문단 기준 오프셋이 쪽 경계에서 이미 소진된 조각.
        //
        // 오프셋의 기준점은 **앵커 문단이 놓인 자리**다. 앵커가 이 쪽에 아무것도
        // 내지 않았는데(형제 노드 0 · host 선방출 0) 표 조각이 본문 최상단에서
        // 시작한다면, 그 기준점은 이 쪽에 없다 — 앵커는 앞 쪽에 있고 오프셋은
        // 거기서 이미 쓰였다. 그대로 다시 더하면 쪽 상단에 오프셋만큼 빈 띠가
        // 생기고, 그만큼 조각이 짧아져 표가 한 쪽 더 갈라진다(156555538 9쪽:
        // 저장 사다리는 앵커 vpos=32514 + off=41592 = 74106HU(988.1px)로 표
        // 상단을 앞 쪽 바닥에 두는데, 한 행도 안 들어가 표는 다음 쪽으로 넘어간다.
        // 한글은 그 쪽 상단에 붙여 그리고 17쪽으로 끝내는데 rhwp 는 630.1px 에서
        // 시작해 18쪽이 된다).
        //
        // 게이트는 좁다 — 코퍼스 140문서 34개 조각 중 발화 0건이고, 첫 조각 &
        // 양수 오프셋 5건은 모두 형제가 있고(쪽 중간) 오프셋도 1.7~17.6px 인
        // 통상적인 미세 이동이라 그대로 남는다.
        let para_offset_consumed_by_page_break = col_node.children.is_empty()
            && start_cut.is_empty()
            && pre_emitted_host_height <= 0.0
            && (y_start - col_area.y).abs() <= 0.5
            && (
                // [#10555] 앵커 글줄을 앞 쪽에 먼저 내고(선방출) 표만 이 쪽 맨 위로 넘어왔으면
                // 오프셋은 앞 쪽 앵커에서 이미 쓰였다(#9060 과 같은 한/글 규칙).
                self.offset_spent_hosts.borrow().contains(&host.para_index)
                    || host.paragraphs.get(host.para_index).is_some_and(|anchor| {
                        crate::renderer::float_placement::para_offset_consumed_by_page_break(
                            anchor,
                            table,
                            col_area.height,
                            self.dpi,
                        )
                    })
            );
        let effective_vertical_offset = if !is_continuation
            && !para_offset_consumed_by_page_break
            && !table.common.treat_as_char
            && matches!(
                table.common.vert_rel_to,
                crate::model::shape::VertRelTo::Para
            )
            && vert_off_signed > 0
        {
            // [#2015] host 텍스트가 pre-emit 된 경우, 진입 y_start 는 이미
            // para_start+host_h(host 텍스트 끝) 흐름 위치다. vert_offset 은 para_start 기준
            // 오프셋이므로 그대로 더하면 host_h 만큼 이중계상되어 표가 아래로 밀린다
            // (부동 RowBreak 표 91.2px 오버플로우). 표의 참 상단 = para_start+vert_off =
            // y_start+(vert_off−host_h). typeset 예산도 동일 감액을 적용한다.
            // host pre-emit 이 아니면 host_h=0 → 종전과 동일(회귀 없음).
            //
            // [#7418] 바닥은 host 글의 **내용** 끝이다 — 표는 host 마지막 줄의 줄간격 띠 안까지
            // 올라온다(표 위끝 = 문단 상단 + max(오프셋, host 내용 높이)). 70833 pi=83: host 줄
            // 20 + 줄간격 12, 오프셋 23.8 → 표는 host 끝(32)이 아니라 23.8 에 선다(한/글 정본).
            (hwpunit_to_px(vert_off_signed, self.dpi)
                + host
                    .paragraphs
                    .get(host.para_index)
                    .map(|anchor| {
                        crate::renderer::float_placement::para_square_first_fragment_outer_top_px(
                            anchor, table, self.dpi,
                        )
                    })
                    .unwrap_or(0.0))
            .max(pre_emitted_host_content_height.min(pre_emitted_host_height))
                - pre_emitted_host_height
        } else {
            // [#8810] 분할 예산(`budget.rs`)과 같은 조건 — 빈 쪽을 여는 첫 조각.
            crate::renderer::float_placement::page_relative_first_fragment_offset_px(
                table, self.dpi,
            )
            .filter(|_| {
                !is_continuation
                    && start_cut.is_empty()
                    && col_node.children.is_empty()
                    && pre_emitted_host_height <= 0.0
                    && (y_start - col_area.y).abs() <= 0.5
            })
            .unwrap_or_else(|| {
                if !is_continuation && start_cut.is_empty() && enclosing_cell_ctx.is_none() {
                    crate::renderer::float_placement::page_anchored_square_first_fragment_advance_px(
                        table,
                        y_start - col_area.y,
                        self.dpi,
                    )
                } else {
                    0.0
                }
            })
        };
        // [#2287 후속/1.hwpx p28] 같은 단의 직전 흐름 표와의 미세 겹침 방지
        // 안전망: 자리차지 표의 v_off/outer 흐름 미가산(#2097 반증 기록 축 —
        // 전면 가산은 82802 악화)으로 후속 TopAndBottom 표 조각의 typeset
        // 좌표가 직전 표 렌더 끝보다 소폭(6.4px) 이르게 잡히면 괘선이 겹쳐
        // 렌더된다. 흐름 표(vert=문단·비 TAC) 한정으로 직전 표 렌더 하단
        // 아래로 push-down — 겹침이 없으면 no-op.
        let is_para_flow_table = !table.common.treat_as_char
            && matches!(
                table.common.text_wrap,
                crate::model::shape::TextWrap::TopAndBottom
            )
            && matches!(
                table.common.vert_rel_to,
                crate::model::shape::VertRelTo::Para
            );
        let reclaim_previous_host_margin = if !is_continuation && start_cut.is_empty() {
            paragraphs.get(para_index).and_then(|host| {
                native_multirow_internal_reset_rowbreak_anchor_advance_hu(
                    self.profile.get().hwp5_stored_pagination_layout(),
                    host,
                    table,
                    paragraphs.get(para_index + 1),
                )
                .map(|advance| hwpunit_to_px(advance, self.dpi))
            })
        } else {
            None
        };
        // 표 조각의 바깥 상자는 현재 행의 저장/재조판 여부와 독립적으로
        // 문단을 따라가는 overlay의 물리 프레임에 속한다. 예산과 같은 계약이다.
        let recursive_overlay_frame =
            crate::renderer::float_placement::paragraph_following_overlay_rowbreak_frame(table);
        // [#8105] 쪽 위에서 시작하는 첫 조각이 문단 기준 양수 오프셋을 그대로 쓰면, 표 위끝은 문단
        // 윗변 + 오프셋 + 바깥 위 여백이다. 예산은 첫 조각 host_before 로 그 여백을 이미 예약한다
        // (`host_spacing.rs` 자리차지 표 before = outer_top). 표 여럿을 담은 빈 앵커(1342000 48쪽
        // 문단 1.3 ci=0: 정본 146 = 본문 위 132.3 + 752HU + 283HU, 1480000-201900698 11쪽)는 아래
        // 형상 규칙들이 열지 않는다. 칸 단위로 나누는(CellBreak) 표는 이 원점에 여백을 넣지 않는다
        // (1480000-201900698 156쪽 정본 표 위 135.5 = 여백 없는 원점).
        let page_top_offset_first_fragment_outer_top = !is_continuation
            && start_cut.is_empty()
            && is_para_flow_table
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && effective_vertical_offset > 0.0
            && pre_emitted_host_height <= 0.0
            && resolved_table_top.is_none()
            && enclosing_cell_ctx.is_none()
            && col_node.children.is_empty()
            && (y_start - col_area.y).abs() <= 0.5
            && paragraphs
                .get(para_index)
                .is_some_and(|host| !super::para_has_visible_text(host));

        // 아래 흐름 갈래가 이 조각의 바깥 위 여백을 이미 열었는가. 같은 여백을 다시 여는
        // 조각 형상 규칙(single_cell_page_fragment 등)이 한 번 더 더하지 않게 한다.
        let mut flow_branch_opened_outer_top = false;
        let first_fragment_budgets_outer_top = !is_continuation
            && start_row == 0
            && start_cut.is_empty()
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && enclosing_cell_ctx.is_none()
            && pre_emitted_host_height <= 0.0;
        let y_start = if let Some(top) = resolved_table_top {
            top
        } else if recursive_overlay_frame {
            y_start
                + effective_vertical_offset
                + hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
        } else if is_para_flow_table {
            let prev_table_end = col_node
                .children
                .iter()
                .filter_map(|child| {
                    let RenderNodeType::Table(meta) = &child.node_type else {
                        return None;
                    };
                    let repeated_previous_bottom = if repeat_fragment_outer_margin {
                        meta.para_index
                            .zip(meta.control_index)
                            .and_then(|(pi, ci)| paragraphs.get(pi)?.controls.get(ci))
                            .and_then(|control| match control {
                                Control::Table(previous) => Some(hwpunit_to_px(
                                    previous.outer_margin_bottom as i32,
                                    self.dpi,
                                )),
                                _ => None,
                            })
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    };
                    Some(child.bbox.y + child.bbox.height + repeated_previous_bottom)
                })
                .fold(f64::NEG_INFINITY, f64::max)
                .max(predecessor_flow_bottom.unwrap_or(f64::NEG_INFINITY));
            let reclaims_previous_host_margin = reclaim_previous_host_margin.is_some_and(|max| {
                prev_table_end.is_finite()
                    && y_start > prev_table_end
                    && y_start - prev_table_end <= max + 0.5
            });
            if reclaims_previous_host_margin {
                prev_table_end
            } else if repeat_fragment_outer_margin {
                flow_branch_opened_outer_top = true;
                // 엄격한 Native HWP 조건에 해당하는 형상은 그린 앞 조각과 그 하단 여백을 흐름 기준으로 삼고,
                // 현재 조각의 상단 여백을 연다. 양수 개체 오프셋은 첫 조각에만 적용한다.
                // 이 순서로 2쪽의 965HU 간격(앞 하단 283 + 현재 상단 283 + 오프셋 399)을 복원하고,
                // 3쪽 이어받기 상단에는 283HU만 반복한다.
                // [#9673] 앞 빈 앵커 표의 저장 사다리가 이 문단 첫 줄을 그 바깥 상자 아래끝에 두었으면
                // 상자가 민 것은 줄이고, 세로 오프셋을 재는 문단 윗변은 줄에서 앞 간격만큼 위다.
                // 한/글 2020 보도자료 156365417 1쪽: 앞 상자 아래 410.7 − 앞 간격 2.67 + 오프셋 38.2 +
                // 위 여백 1.84 = 448.1(Print 447.65).
                let line_floor_spacing_before = (para_index > 0
                    && (self.profile.get().hwp5_stored_pagination_layout()
                        || self.profile.get().hwpx_stored_layout())
                    && !self.profile.get().session_edited())
                .then(|| {
                    let previous = paragraphs.get(para_index - 1)?;
                    let host = paragraphs.get(para_index)?;
                    let closes = previous.controls.iter().any(|control| {
                        matches!(control, Control::Table(prev_table)
                            if crate::renderer::stored_float_anchor::stored_empty_anchor_stack_closes_at_outer_box(
                                previous, host, prev_table,
                                styles.para_styles.get(previous.para_shape_id as usize).map_or(0, |style| {
                                    i64::from(crate::renderer::px_to_hwpunit(style.spacing_before, self.dpi))
                                }),
                            ))
                    });
                    closes
                        .then(|| styles.para_styles.get(host.para_shape_id as usize))
                        .flatten()
                        .map(|style| style.spacing_before)
                })
                .flatten()
                .unwrap_or(0.0);
                let flow_base = if prev_table_end.is_finite() {
                    y_start.max(prev_table_end - line_floor_spacing_before)
                } else {
                    y_start
                };
                flow_base
                    + hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
                    + effective_vertical_offset
            } else if prev_table_end.is_finite()
                && y_start + effective_vertical_offset < prev_table_end - 0.5
            {
                prev_table_end
            } else if first_fragment_budgets_outer_top {
                // [#8481] 첫 조각의 예산(`partial_rowbreak_fragment_spacing_px` 첫 조각
                // host_before)은 바깥 위 여백을 이미 예약한다. 그리기도 같은 원점을 쓴다.
                flow_branch_opened_outer_top = true;
                y_start
                    + effective_vertical_offset
                    + hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
            } else {
                y_start + effective_vertical_offset
            }
        } else {
            y_start + effective_vertical_offset
        };
        // [#7095] 본문을 통째로 담은 1×1 RowBreak 표의 조각은 상단 바깥여백을 연다.
        //
        // 한컴 engine 2020 정본(156060125, `pdf/tac_object_host_line_height-2020.pdf`)의
        // 바깥 표 괘선은 2·3·10쪽 모두 **47.15px** 이고, 이는 본문 상단 45.35 +
        // `outer_margin_top` 141HU(1.88px)다. rhwp 는 본문 상단(45.35)에 그대로 그려
        // 조각 전체가 1.9px 위에 있었다. 비분할 경로는 이 여백을
        // `physical_outer_box_paint_inset`(단일 단 + 측정高==선언高) 에서만 열지만,
        // 분할 조각은 그 게이트가 성립하지 않으므로 이 형상에서 따로 연다.
        // 빈 host 저장 되감김 조각은 #3820 Stage 120(`stored_reset_paint_geometry`)이 이미
        // 칠하는 쪽에서 같은 여백을 연다 — 여기서 또 열면 표가 여백만큼 한 번 더 내려간다
        // (정책연구 보고서 168쪽 90.71 vs 정본 86.93).
        // 근거 문서(7062·30269·정책연구 보고서·KTX·hwpctl·issue2004)는 모두 본문 최상위 조각이다.
        // 칸 안에서 다시 조각을 그리는 중첩 1×1 표까지 열면 층마다 여백이 겹친다 — 42065
        // 11·15쪽 점선 위 테두리가 118.27 → 122.03 으로 두 번 내려갔다(정본 120.2). 한 층만
        // 여는 규칙은 근거가 없어 최상위 조각으로 좁히고, 중첩 조각은 종전 좌표를 유지한다.
        let single_cell_page_fragment =
            self.single_cell_rowbreak_page_fragment(table) && enclosing_cell_ctx.is_none();
        let empty_opening_continuation = (enclosing_cell_ctx.is_none()
            && is_continuation
            && start_row == 0
            && start_cut.iter().copied().eq([0]))
        .then(|| {
            let next = paragraphs.get(para_index + 1)?;
            self.saved_picture_row_empty_opening_frame(&paragraphs[para_index], next, table, styles)
        })
        .flatten()
        .filter(|frame| start_row_height_override == Some(frame.continuation_height));
        let empty_opening_first_fragment = enclosing_cell_ctx.is_none()
            && !is_continuation
            && start_row == 0
            && start_cut.is_empty()
            && end_row == 1
            && end_cut.iter().copied().eq([0])
            && paragraphs
                .get(para_index + 1)
                .and_then(|next| {
                    self.saved_picture_row_empty_opening_frame(
                        &paragraphs[para_index],
                        next,
                        table,
                        styles,
                    )
                })
                .is_some_and(|frame| end_row_height_override == Some(frame.opening_height));
        // 빈 호스트와 그림 띠는 서로 다른 조각 소유자다.
        // 그림 띠를 소유한 쪽에서 바깥 프레임을 다시 열고 셀의 기존 안 여백을 적용한다.
        // 예산도 같은 소유자의 컷을 소비한다.
        let parallel_picture_opening_continuation = enclosing_cell_ctx.is_none()
            && is_continuation
            && !start_cut_is_block
            && col_node.children.is_empty()
            && (y_start - col_area.y).abs() <= 0.5
            && start_row_height_override.is_some()
            && self
                .parallel_picture_row_opening_height(table, start_row, &[], start_cut, styles)
                .is_some();
        // 처음과 이어받기 조각은 예산이 이미 예약한 같은 바깥 위 여백을 연다.
        let multirow_reopens_outer_top = enclosing_cell_ctx.is_none()
            && crate::renderer::float_placement::native_multirow_rowbreak_reopens_outer_top(
                self.profile.get().hwp5_stored_pagination_layout(),
                table,
                is_continuation,
                start_cut,
            );
        // 저장된 자리차지 RowBreak 표는 저장 앵커(첫 조각) 또는
        // 다음 쪽 본문 상단(이어지는 조각) 뒤에 상단 바깥여백을 연다.
        // 중첩 표와 쪽 중간에서 이어지는 조각은 별도 흐름 좌표를 쓴다.
        let source_cut_reopens_outer_top = is_continuation
            && enclosing_cell_ctx.is_none()
            && col_node.children.is_empty()
            && (y_start - col_area.y).abs() <= 0.5
            && (self.intra_paragraph_rowbreak_reopens_outer_top(
                &paragraphs[para_index],
                table,
                start_row,
                start_cut,
                styles,
            ) || (start_row == 0
                && !start_cut_is_block
                && self.stored_nested_wrapper_cut_reopens_outer_top(table, start_cut, styles)));
        let rowbreak_reopens_outer_top = !repeat_fragment_outer_margin
            && enclosing_cell_ctx.is_none()
            && crate::renderer::float_placement::stored_rowbreak_fragment_opens_outer_top(
                self.profile.get(),
                (self.profile.get().hwpx_stored_layout()
                    || self.profile.get().hwp5_stored_pagination_layout())
                .then(|| paragraphs.get(para_index))
                .flatten(),
                table,
                is_continuation,
                start_row,
                start_cut,
                col_node.children.is_empty() && (y_start - col_area.y).abs() <= 0.5,
            );
        let body_filling_source_frame = enclosing_cell_ctx.is_none()
            && crate::renderer::float_placement::stored_body_filling_rowbreak_frame(
                &paragraphs[para_index],
                table,
                col_area.height,
                self.dpi,
                self.profile.get().hwpx_stored_layout()
                    || self.profile.get().hwp5_stored_pagination_layout(),
                self.profile.get().session_edited(),
            );
        let stored_body_frame_opens_outer_top = (body_filling_source_frame
            || (enclosing_cell_ctx.is_none()
                && paragraphs
                    .get(para_index)
                    .is_some_and(|host| self.stored_hwpx_cut_owns_outer_frame(host, table)))
            || (is_continuation
                && enclosing_cell_ctx.is_none()
                && paragraphs.get(para_index).is_some_and(|host| {
                    self.original_body_closed_table_frame(host, table, col_area.height)
                })))
            && col_node.children.is_empty()
            && (y_start - col_area.y).abs() <= 0.5;
        // 저장 HWP5의 반복 제목행을 가진 다행 RowBreak 표도 첫 저장 앵커와
        // 다음 쪽에서 반복 제목행을 여는 조각마다 바깥 위 여백을 다시 둔다.
        // 제목행 없는 이어지는 표(76076 34쪽)는 본문 상단에 붙는 별도 계약이다.
        let native_repeated_header_reopens_outer_top = self.profile.get().hwp5_stored_pagination_layout()
                && !table.common.treat_as_char
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && table.row_count > 1
                && table.repeat_header
                // 이 보정은 반복 제목행 바로 뒤에서 표 끝까지 걸친 가운데
                // 정렬 셀의 저장 물리 높이를 두 조각에 나누는 경우에만 필요하다.
                // 일반 83행 교육 표까지 열면 다른 조각이 본문 아래로 밀린다.
                // 제목행 수는 셀마다 다시 세지 않고 한 번만 센다.
                && {
                    let header_rows = table.leading_header_rows().len();
                    header_rows > 0
                        && table.cells.iter().any(|cell| {
                            cell.row as usize == header_rows
                                && cell.row_span > 1
                                && cell.row as usize + cell.row_span as usize
                                    == table.row_count as usize
                                && matches!(
                                    cell.vertical_align,
                                    crate::model::table::VerticalAlign::Center
                                )
                        })
                }
                && table.outer_margin_top > 0
                && enclosing_cell_ctx.is_none()
                && !repeat_fragment_outer_margin
                && ((!is_continuation && start_row == 0 && start_cut.is_empty())
                    || (is_continuation
                        && col_node.children.is_empty()
                        && (y_start - col_area.y).abs() <= 0.5));
        // [#7685] 이어지는 RowBreak 조각은 단 위에서 바깥 위 여백을 다시 연다(조판 예산과
        // 같은 규칙 — `fragment/budget.rs`). 1342000 124쪽 정본 77.44 = 본문 위 75.6 +
        // 141HU, 종전 rhwp 75.6. 아래의 좁은 형상들은 이 규칙의 부분집합이다.
        let generic_continuation_outer_top = is_continuation
            && start_cut.iter().all(|&unit| unit == 0)
            && !table.common.treat_as_char
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
                    | crate::model::table::TablePageBreak::CellBreak
            )
            && enclosing_cell_ctx.is_none()
            && col_node.children.is_empty()
            && (y_start - col_area.y).abs() <= 0.5;
        // [#8105] 문단 기준 오프셋을 앞 쪽에서 소진한 첫 조각도 이 쪽에서 바깥 위 여백을 연다 —
        // 예산(`budget.rs` 첫 조각 host_before)과 같은 원점이다. 한/글 2024 `hwpx_sample2` 6쪽 표
        // 위 괘선 = 본문 위 + 283HU, 156555538 9쪽 = 본문 위 + 140HU(다른 규칙이 이미 여는 형상).
        let consumed_offset_first_fragment_outer_top = !is_continuation
            && para_offset_consumed_by_page_break
            && col_node.children.is_empty()
            && (y_start - col_area.y).abs() <= 0.5;
        let y_start = if (single_cell_page_fragment
            || page_top_offset_first_fragment_outer_top
            || generic_continuation_outer_top
            || consumed_offset_first_fragment_outer_top
            || multirow_reopens_outer_top
            || rowbreak_reopens_outer_top
            || stored_body_frame_opens_outer_top
            || source_cut_reopens_outer_top
            || native_repeated_header_reopens_outer_top
            || empty_opening_continuation.is_some()
            || parallel_picture_opening_continuation
            || empty_opening_first_fragment)
            && stored_reset_paint_geometry.is_none()
            && resolved_table_top.is_none()
            && !recursive_overlay_frame
            // [#7840] 빈 host 반복 여백 갈래가 이미 연 위 여백을 조각 형상 규칙이 다시 열면
            // 이어받는 조각이 여백만큼 한 번 더 내려간다(148738070 2~5쪽 102.04 vs 정본 98.26).
            && !flow_branch_opened_outer_top
        {
            y_start + hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
        } else {
            y_start
        };

        let col_count = table.col_count as usize;
        let row_count = table.row_count as usize;
        let cell_spacing = hwpunit_to_px(table.cell_spacing as i32, self.dpi);

        // ── 1. 열 폭 계산 + 2. 행 높이 계산 (table_layout 공유 메서드) ──
        let col_widths = self.resolve_column_widths(table, col_count);
        let mut row_heights = self.resolve_row_heights_trusting_declared(
            table,
            col_count,
            row_count,
            measured_table,
            styles,
            table.common.treat_as_char,
            false,
        );
        let owns_block_row = |row: usize| {
            measured_table.is_some_and(|measured| {
                measured
                    .fragment_block_frames
                    .iter()
                    .any(|&(first, end)| first <= row && row < end)
            })
        };
        if let Some(measured) = measured_table {
            for (row, height) in row_heights.iter_mut().enumerate() {
                if owns_block_row(row) {
                    *height = measured.row_heights[row];
                }
            }
        }
        // [Task #1748] 컷 걸침 rowspan 셀의 이전 프래그먼트 소비 높이 재계산용 —
        // 2b 컷 오버라이드 이전의 원본 행 높이 (프래그먼트 무관 값).
        let resolved_row_heights = row_heights.clone();

        // ── 2b. 행 높이 오버라이드 (Task #993: 컷 기반) ──
        // 렌더 대상 모든 행의 높이를 페이지네이터와 동일한 컷 측정
        // (row_cut_content_height)으로 정정한다. 페이지네이터(typeset)와 렌더러가
        // 단일 측정 공간(advance_row_cut/cell_units)을 공유해야 분할 표가
        // 페이지를 넘지 않는다. 분할 행은 start_cut/end_cut 범위, 그 외 행은
        // 전체 콘텐츠. rowspan 연속 행(컷 0)은 resolve_row_heights 결과 유지.
        {
            let split_last_row = end_row.saturating_sub(1);
            let mut rows_to_set: std::collections::BTreeSet<usize> = (start_row..end_row).collect();
            // 연속분 머리행 반복 — start_row 이전의 반복 제목행도 렌더된다.
            // [Task #1716] 반복 대상은 표 상단의 연속 제목행 블록만(흩어진 하위 is_header 제외).
            // 페이지네이터(typeset.rs header_overhead)와 동일 leading_header_rows 사용 → 정합.
            if is_continuation && table.repeat_header && start_row > 0 {
                for r in table.leading_header_rows() {
                    if r < start_row {
                        rows_to_set.insert(r);
                    }
                }
            }
            // [Task #1025] page-larger 블록 분할(is_block_split)이면 컷이 rowspan
            // 블록-셀 인덱스 → 블록 범위(rowspan-확장)로 per-row 컷 매핑. 그 외(일반
            // 분할)는 기존 per-row(row_span==1) 경로 유지(rowspan 행은 atomic).
            let start_block = if start_cut_is_block && !start_cut.is_empty() {
                Some(rowspan_block_range(table, start_row))
            } else {
                None
            };
            let end_block = if is_block_split && !end_cut.is_empty() {
                Some(rowspan_block_range(table, split_last_row))
            } else {
                None
            };
            for r in rows_to_set {
                if r >= row_count || owns_block_row(r) {
                    continue;
                }
                let rowspan_touched = table.cells.iter().any(|c| {
                    c.row_span > 1
                        && (c.row as usize) <= r
                        && r < c.row as usize + c.row_span as usize
                });
                if start_cut_is_block || is_block_split {
                    // 시작/끝 컷은 독립적인 공간이다. 행 공간 컷을 블록 전체의
                    // 높이로 해석하면 이미 소비한 rowspan 내용을 다시 예약한다.
                    let in_start = if start_cut_is_block {
                        start_block.is_some_and(|(s, e)| s <= r && r < e)
                    } else {
                        !start_cut.is_empty() && r == start_row
                    };
                    let in_end = if is_block_split {
                        end_block.is_some_and(|(s, e)| s <= r && r < e)
                    } else {
                        !end_cut.is_empty() && r == split_last_row
                    };
                    if !in_start
                        && !in_end
                        && measured_table.is_some()
                        && self.stored_whole_row_padding_frame(
                            table,
                            r,
                            self.row_cut_content_height(table, r, &[], &[], styles),
                            resolved_row_heights[r],
                        )
                    {
                        continue;
                    }
                    // 분할 블록 밖 rowspan 행은 컷 모델 밖 — resolve_row_heights 유지.
                    if rowspan_touched && !in_start && !in_end {
                        continue;
                    }
                    let physical_block = end_block
                        .filter(|(bs, be)| *bs <= r && r < *be)
                        .or_else(|| start_block.filter(|(bs, be)| *bs <= r && r < *be));
                    if let Some(block) = physical_block {
                        let su = if start_block == Some(block) {
                            start_cut
                        } else {
                            &[]
                        };
                        let eu = if end_block == Some(block) {
                            end_cut
                        } else {
                            &[]
                        };
                        if let Some(height) = measured_table.and_then(|_| {
                            self.row_block_cut_physical_height(
                                table,
                                block,
                                (r, resolved_row_heights[r]),
                                su,
                                eu,
                                styles,
                            )
                        }) {
                            row_heights[r] = height;
                            continue;
                        }
                    }
                    // 행 r 의 row_span==1 셀(col 순)별 블록 컷 → per-row 컷 매핑.
                    let mut rcells: Vec<&crate::model::table::Cell> = table
                        .cells
                        .iter()
                        .filter(|c| c.row as usize == r && c.row_span == 1)
                        .collect();
                    rcells.sort_by_key(|c| c.col);
                    // [#2287/PR #2290 P1] 컷 블록 안의 rs=1 셀 없는 걸침-전용 행은
                    // 원본(resolve) 높이가 그대로 남아 rowspan 셀 bbox 가 컷과
                    // 무관하게 원본 크기(교육부 47×9 r3=2107px → 셀 2354.6px)로
                    // 유지됐다 — valign 이 콘텐츠를 셀 중앙(페이지 밖 y≈1259)으로
                    // 밀어 tail overflow 로 관측(리뷰 p26/p30). 컷 블록의 행높이는
                    // 아래 블록-합 보정이 권위이므로 여기서는 0 으로 둔다.
                    if rcells.is_empty() {
                        row_heights[r] = 0.0;
                        continue;
                    }
                    let mut per_start: Vec<usize> = Vec::with_capacity(rcells.len());
                    let mut per_end: Vec<usize> = Vec::with_capacity(rcells.len());
                    let mut has_visible_range = false;
                    let mut has_row_cut = false;
                    for c in &rcells {
                        let units = self.cell_units(c, table, styles);
                        let (su, eu) = cell_cut_window(
                            table,
                            c,
                            start_cut_is_block,
                            is_block_split,
                            in_start,
                            start_block,
                            in_end,
                            end_block,
                            start_cut,
                            end_cut,
                            Some(units.len()),
                            start_row,
                            end_row.saturating_sub(1),
                        );
                        if eu > su {
                            has_visible_range = true;
                        }
                        if su > 0 || eu < units.len() {
                            has_row_cut = true;
                        }
                        per_start.push(su);
                        per_end.push(eu);
                    }
                    // [#2287/PR #2290 P1] 컷 블록(in_start/in_end) 안 행은 rs=1
                    // 셀 컷이 "전체 소비"(su=0, eu=len)여도 whole-row 경로의 선언
                    // 셀높이 max 를 타면 안 된다 — 블록 분할 중 행높이는 콘텐츠
                    // 기반이어야 하고, rowspan 가시분은 아래 블록-합 보정이 채운다
                    // (교육부 r3: rs=1 셀 2개 전체 소비 17.1px 인데 선언 max 로
                    // 2107.1 유지 → 셀 bbox 2354.6 → valign 이 페이지 밖으로).
                    // 시작 블록 안에서 이 조각이 처음 여는 행(그 행에서 시작하는 칸이 아직 한
                    // 유닛도 소비하지 않음)은 온전한 행이다. 한/글은 이 행을 선언 행 높이로
                    // 그린다. 내용 높이로 줄이면 뒤 행이 위로 당겨진다.
                    let opened_whole_row = start_cut_is_block
                        && in_start
                        && !in_end
                        && !has_row_cut
                        && start_block.is_some_and(|(bs, be)| {
                            r > bs
                                && table.cells.iter().filter(|c| c.row as usize == r).all(|c| {
                                    block_cut_index(table, bs, be, c)
                                        .and_then(|i| start_cut.get(i).copied())
                                        .unwrap_or(0)
                                        == 0
                                })
                        });
                    let h = if !has_visible_range {
                        0.0
                    } else if opened_whole_row {
                        self.row_cut_content_height(table, r, &[], &[], styles)
                            .max(resolved_row_heights[r])
                    } else if has_row_cut || in_start || in_end {
                        self.row_cut_content_height(table, r, &per_start, &per_end, styles)
                    } else {
                        self.row_cut_content_height(table, r, &[], &[], styles)
                    };
                    if h > 0.0 {
                        row_heights[r] = h;
                    } else if has_row_cut {
                        // 컷 범위가 이 행에서 비가시(전부 다른 조각 소속)면 0.
                        row_heights[r] = 0.0;
                    }
                }
            }
            // [#2287/PR #2290 P1] 블록-합 보정: 컷 블록에 걸친 rowspan 셀의 컷
            // 가시 높이(su..eu 유닛 합 + pad)가 rs=1 기반 행높이 합보다 크면
            // 블록 마지막 행에 차액을 가산한다 — rowspan 셀 bbox 가 컷 가시
            // 높이와 정합해야 클립/valign 이 컷 의미대로 동작한다 (typeset 의
            // consumed_height 와 동일 좌표계).
            if start_cut_is_block || is_block_split {
                let mut blocks: Vec<(usize, usize)> = Vec::new();
                for b in [start_block, end_block].into_iter().flatten() {
                    if !blocks.contains(&b) {
                        blocks.push(b);
                    }
                }
                for (bs, be) in blocks {
                    if measured_table
                        .is_some_and(|measured| measured.fragment_block_frames.contains(&(bs, be)))
                    {
                        continue;
                    }
                    if start_block == Some((bs, be)) {
                        let stop = be.min(row_count).min(end_row);
                        let end = if end_block == Some((bs, be)) {
                            end_cut
                        } else {
                            &[]
                        };
                        self.reserve_block_continuation_span_heights(
                            table,
                            (bs, be),
                            &mut row_heights[bs..stop],
                            start_cut,
                            end,
                            styles,
                        );
                        continue;
                    }
                    let mut target = 0.0f64;
                    for c in table.cells.iter().filter(|c| {
                        c.row_span > 1 && (c.row as usize) >= bs && (c.row as usize) < be
                    }) {
                        let eu = if end_block == Some((bs, be)) {
                            block_cut_index(table, bs, be, c)
                                .and_then(|i| end_cut.get(i).copied())
                                .unwrap_or(usize::MAX)
                        } else {
                            usize::MAX
                        };
                        target = target.max(self.cell_cut_visible_height(c, table, styles, 0, eu));
                    }
                    if target <= 0.0 {
                        continue;
                    }
                    // [#7336] 차액은 **이 조각이 실제로 그리는** 마지막 행에 싣는다.
                    //
                    // 조각이 rowspan 블록 안쪽에서 끝나면(`end_row < be`) 블록의 마지막
                    // 행은 이 조각의 `render_rows` 에 없다. 거기에 차액을 더하면 조각
                    // 상자 높이(`partial_table_height`)에도, 걸침 셀 bbox 에도 반영되지
                    // 않아 컷이 소비한 내용이 통째로 clip 된다.
                    //
                    // `samples/issue7336/nested_table_fragment_cut.hwp` 4쪽 실측: 예산
                    // `consumed=603.6`(컷 인덱스 17 = 걸침 셀의 10×2 중첩 표까지)인데
                    // 그린 상자는 `tbl_h=81.8` 이고, 중첩 표가 칸 하단(486.2) 밖 y=535.3
                    // 에 놓여 clip 으로 전멸했다. 5쪽 이어짐 조각은 컷 17 **다음**부터
                    // 재개하므로 그 사이 9행이 어느 쪽에도 남지 않았다.
                    //
                    // 비교 기준(`cur`)도 같은 범위로 맞춘다 — 그리지 않는 행의 선언
                    // 높이가 섞이면 차액이 과소 계산된다.
                    let be_painted = be.min(row_count).min(end_row.max(bs + 1));
                    let cur: f64 = (bs..be_painted)
                        .map(|r| row_heights.get(r).copied().unwrap_or(0.0))
                        .sum();
                    if target > cur + 0.5 {
                        // 컷 범위 끝에 미수용 일반 행이 남을 수 있다. 그 0높이
                        // 행에 부족분을 싣으면 원문 내용 없는 빈 행이 새로 그려진다.
                        // 실제 물리 행이 있으면 그 마지막 행이 병합 슬롯을 소유한다.
                        let last = (bs..be_painted)
                            .rfind(|&row| row_heights[row] > 0.0)
                            .or_else(|| (bs..be_painted).next_back());
                        if let Some(last) = last {
                            row_heights[last] += target - cur;
                        }
                    }
                }
            }

            if start_cut_is_block || is_block_split {
                // [#7531] 쪽을 넘어온 걸침 칸의 끝 행은 앞 쪽 빈 띠만큼 덜어 낸다. 값은
                // 조판 scan 이 같은 helper(`straddle_page_band_relief`)로 쟀던 그대로다.
                // 끝 컷으로 잘린 행은 컷 높이가 이미 이 조각의 물리 높이다. 덜기는 온전한 행에만 쓴다
                // (scan 도 잘린 행은 컷 내용 높이로 잰다).
                for &(row, amount) in straddle_row_relief {
                    let cut_end_row = !end_cut.is_empty() && row + 1 == end_row;
                    let cut_start_row = !start_cut.is_empty() && row == start_row;
                    if (start_row..end_row).contains(&row)
                        && !cut_end_row
                        && !cut_start_row
                        && !owns_block_row(row)
                    {
                        if let Some(height) = row_heights.get_mut(row) {
                            *height = (*height - amount).max(0.0);
                        }
                    }
                }

                // 빈 꼬리 밴드도 이 조각의 실제 행 높이다. 걸침 셀 요구와 비교하기
                // 전에 적용해 typeset의 누적 예약과 같은 높이 공간을 사용한다.
                if let Some(limit) = start_row_height_override {
                    // [#8715] 앞 조각에서 다 소비한 블록 첫 행은 이어받을 상자가 없다. 잔여는
                    // 아직 내용이 남은 첫 행(머리 조각이 띠를 준 행)이 이어받는다.
                    let start_row = (start_cut_is_block
                        && row_heights
                            .get(start_row)
                            .is_some_and(|height| *height <= 0.0))
                    .then(|| {
                        (start_row..end_row.min(row_count)).find(|row| row_heights[*row] > 0.0)
                    })
                    .flatten()
                    .unwrap_or(start_row);
                    if start_row < row_count && !owns_block_row(start_row) {
                        // 이어받은 물리 높이는 남은 행의 최소 점유다. 스캐너의
                        // RowScanQuery::whole_row_height와 같이 현재 컷의 내용과
                        // 유효 여백을 보존한다. 이 조각을 다시 자른 경우에는 아래
                        // end_row_height_override가 수용한 컷의 정확한 높이를 소유한다.
                        row_heights[start_row] = row_heights[start_row].max(limit.max(0.0));
                    }
                }

                // [#6981] per-row 경로의 **이어받는 걸침 셀** 보정.
                //
                // 위 블록-합 보정은 `is_block_split` 조각만 돈다. 행별 경로에서 조각 경계가
                // rowspan 블록 안쪽에 떨어지면, 이어받는 조각의 걸친 셀은 `#1748` 의
                // 높이-컷으로 **남은 유닛 전부**를 받는데 그 셀이 덮는 행들의 높이는 같은
                // 행의 `row_span==1` 셀만 보고 정해진다. 어긋난 만큼 clip 이 글자를 지운다.
                //
                // 실측(`samples/task2287/1342000_edu_curriculum_map.hwp` 377쪽): 셀
                // `(62,8) row_span=2` 는 선언 51.76px 에 문단 3개(저장 사다리 vpos
                // 0·1300·2600 HU → 내용 바닥 48.00px, 여백 1.88×2 를 더하면 51.76 — 온전하면
                // 딱 맞는다). 그리드 행 62(30.65px)/63(21.11px) 사이에 쪽이 갈리면 앞 조각이
                // 문단 1개를, 이어받는 조각이 문단 2개(32.55px)를 21.11px 행에 받아
                // `선언문 작성` 이 11.4px 밖으로 나가 사라졌다.
                //
                // 요구 높이는 조판과 **같은 출처**(`straddle_continuation_demand`)에서 낸다.
                if !start_cut_is_block && !is_block_split {
                    for r in start_row..end_row.min(row_count) {
                        let Some(need) = self.straddle_continuation_demand(
                            table,
                            r,
                            start_row,
                            start_cut,
                            start_cut_is_block,
                            start_row_height_override,
                            &resolved_row_heights,
                            straddle_page_bands,
                            styles,
                            (end_row, end_cut.is_empty()),
                        ) else {
                            continue;
                        };
                        let need = need.required();
                        let have: f64 = (start_row..=r)
                            .map(|rr| row_heights.get(rr).copied().unwrap_or(0.0))
                            .sum::<f64>()
                            + cell_spacing * (r - start_row) as f64;
                        if std::env::var("RHWP_DIAG_6981").is_ok() {
                            eprintln!(
                            "D6981R r={r} start_row={start_row} end_row={end_row} need={need:.1} have={have:.1}"
                        );
                        }
                        if need > have + 0.5 {
                            row_heights[r] += need - have;
                        }
                    }
                }
            } else {
                row_heights = self.ordinary_rowbreak_fragment_heights(
                    table,
                    &resolved_row_heights,
                    start_row,
                    end_row,
                    start_cut,
                    end_cut,
                    is_continuation,
                    start_row_height_override,
                    end_row_height_override,
                    straddle_row_relief,
                    straddle_page_bands,
                    measured_table.is_some(),
                    styles,
                );
            }
        }

        // 이월 그림 띠가 온전히 들어간 시작 행은 scan에서 수용한 높이를 쓴다.
        // 일반 행의 최소 높이 재계산은 원래 문단의 오프셋을 다시 더할 수 있다.
        if let Some(height) = empty_opening_continuation
            .filter(|_| end_row > start_row + 1 || end_cut.is_empty())
            .and_then(|frame| frame.deferred_continuation_height(start_row_height_override))
        {
            row_heights[start_row] = height;
        }

        // [#3820 Stage 76] RowBreak 표의 rowspan-연속 밴드에서 실제 셀 내용은
        // 현재 쪽에 모두 들어가지만, 원본 선언 행 높이만 남은 공간보다 큰 경우가
        // 있다. 페이지네이터는 다음 조각을 다음 행부터 재개하고 이 조각의 마지막
        // 행만 남은 물리 높이에 맞춰 소비한다. 렌더러도 같은 마지막 행의 **정확한
        // 물리 높이**를 적용해야 p35의 `주요내용`을 보인 뒤 p36을 다음 행에서
        // 시작한다. auto layout이 내용 한 줄(23px)만으로 행을 축소한 경우에는
        // `min`이 남은 75px band를 다시 버리므로, 여기서 limit은 상한이 아니라
        // fragment-local row height다.
        if let Some(limit) = end_row_height_override {
            // [#8715] 행 순서 컷이 끝 행들을 다음 조각으로 넘긴 블록 분할은 내용을 받은 마지막 행이
            // 머리 띠를 소유한다(조판 `block_band_row` 와 같은 행).
            let last_row = end_row.checked_sub(1).map(|last| {
                if is_block_split && row_heights.get(last).is_some_and(|height| *height <= 0.0) {
                    (start_row..last)
                        .rev()
                        .find(|row| row_heights.get(*row).is_some_and(|height| *height > 0.0))
                        .unwrap_or(last)
                } else {
                    last
                }
            });
            if let Some(last) = last_row.filter(|r| *r < row_count && !owns_block_row(*r)) {
                row_heights[last] = limit.max(0.0);
            }
        }
        // 반복 제목행 바로 뒤의 가운데 정렬 rowspan 셀이 두 물리 쪽을 소유하면
        // 컷 유닛 높이의 합보다 저장 셀 높이가 클 수 있다. 첫 조각 상자는 쪽
        // 하단까지, 마지막 조각은 선언 셀 높이의 잔여분까지 연다. 그래야 두
        // 조각에서 valign 중심과 테두리가 같은 저장 좌표계를 사용한다.
        let mut center_saved_spanning_cell = None;
        let header_count = table.leading_header_rows().len();
        let centered_span = (self.profile.get().hwp5_stored_pagination_layout()
            && !table.common.treat_as_char
            && table.repeat_header
            && header_count > 0
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && matches!(
                table.common.text_wrap,
                crate::model::shape::TextWrap::TopAndBottom
            )
            && enclosing_cell_ctx.is_none())
        .then(|| {
            table.cells.iter().enumerate().find(|(_, cell)| {
                cell.row as usize == header_count
                    && cell.row_span > 1
                    && cell.row as usize + cell.row_span as usize == row_count
                    && matches!(
                        cell.vertical_align,
                        crate::model::table::VerticalAlign::Center
                    )
            })
        })
        .flatten();
        if let (Some((cell_idx, cell)), Some(saved_anchor)) = (
            centered_span,
            paragraphs
                .get(para_index)
                .and_then(|para| para.line_segs.first())
                .filter(|seg| seg.vertical_pos > 0),
        ) {
            let two_fragment_span = (!is_continuation
                && start_row == 0
                && end_row > header_count
                && end_row < row_count
                && is_block_split
                && rowspan_block_range(table, end_row - 1) == (header_count, row_count)
                && !end_cut.is_empty())
                || (is_continuation
                    && start_row == header_count
                    && end_row == row_count
                    && start_cut_is_block
                    && rowspan_block_range(table, start_row) == (header_count, row_count)
                    && !start_cut.is_empty()
                    && end_cut.is_empty());
            if two_fragment_span {
                let units = self.cell_units(cell, table, styles);
                let (_, _, pad_top, pad_bottom) = self.resolve_cell_padding(cell, table);
                let declared = hwpunit_to_px(cell.height.min(i32::MAX as u32) as i32, self.dpi);
                let content =
                    units.iter().map(|unit| unit.height).sum::<f64>() + pad_top + pad_bottom;
                let first_table_y = col_area.y
                    + hwpunit_to_px(saved_anchor.vertical_pos, self.dpi)
                    + hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
                let header_height = resolved_row_heights[..header_count].iter().sum::<f64>();
                let first_cell_y = first_table_y + header_height;
                let first_bottom =
                    crate::renderer::float_placement::single_cell_page_fragment_bottom(
                        table,
                        col_area.y + col_area.height,
                        self.dpi,
                    );
                let first_height = first_bottom - first_cell_y;
                let final_height = declared - first_height;
                let current = row_heights[header_count..end_row].iter().sum::<f64>();
                let target = if is_continuation {
                    final_height
                } else {
                    first_height
                };
                let extra = target - current;
                // 끝 조각은 저장 칸 높이에서 앞 조각 상자를 뺀 나머지 그대로다. 이 조각이 처음 여는
                // 행이 선언 높이를 쓰면 나머지보다 클 수 있어 줄이는 쪽도 맞춘다(#10869).
                if declared > content + 8.0
                    && first_height > 0.0
                    && final_height > 0.0
                    && (extra > 0.5 || (is_continuation && extra < -0.5))
                    && row_heights[end_row - 1] + extra > 0.0
                    && extra <= declared - content + 1.0
                    && (is_continuation || (first_table_y - y_start).abs() < 1.0)
                {
                    row_heights[end_row - 1] += extra;
                    center_saved_spanning_cell = Some(cell_idx);
                }
            }
        }
        // 저장 셀 높이가 쪽 조각 상자를 포함하면 시작 위치와 관계없이 프레임이 상자를 소유한다.
        // 저장 높이가 작은 가운데 정렬 셀은 내용 높이를 유지해 정렬 위치가 바뀌지 않게 한다.
        // [#7095] 끝 조각 상자는 페이지네이터가 `max(내용, 저장 칸 높이 − 앞 조각 상자 합)` 으로
        // 정해 `end_row_height_override` 로 넘긴다(7062 10쪽: 정본 상자 874.04). 그 상자도 칸
        // `valign` 을 조각 내용으로 적용한다 — 정본 10쪽 첫 줄은 상자 위에서 9.8px 아래다.
        // [#7063 레인②] 상자를 쪽이 정할 때 **내용이 쓸 높이**(예산이 자른 값)를 따로 든다.
        let mut budget_row_height_0: Option<f64> = None;
        let source_row_frames = paragraphs
            .get(para_index)
            .zip(paragraphs.get(para_index + 1))
            .and_then(|(host, next)| {
                self.stored_completed_row_frames(host, next, table, styles, col_area.height)
                    .or_else(|| {
                        self.native_single_cell_source_row_frames(host, next, table, styles)
                    })
            });
        let source_row_closing_frame = is_continuation
            && end_cut.is_empty()
            && source_row_frames.as_ref().is_some_and(|frame| {
                start_cut == frame.opening_cut.as_slice()
                    && end_row_height_override == Some(frame.closing_height)
            });
        // 종료 원점으로 입증된 마지막 저장 행은 컷 이후 내용의 정렬 프레임이다.
        // 페이지네이터가 예약한 같은 물리 높이일 때만 가운데 정렬을 재사용한다.
        let stored_terminal_frame = enclosing_cell_ctx.is_none()
            && is_continuation
            && start_row + 1 == end_row
            && end_row == row_count
            && end_cut.is_empty()
            && start_cut.iter().any(|&cut| cut > 0)
            && !self.profile.get().session_edited()
            && self.profile.get().hwpx_stored_layout()
            && paragraphs
                .get(para_index + 1)
                .and_then(|next| {
                    crate::renderer::float_placement::stored_rowbreak_closing_frame_height(
                        &paragraphs[para_index],
                        next,
                        table,
                        self.dpi,
                    )
                })
                .is_some_and(|height| {
                    end_row_height_override.is_some_and(|limit| (limit - height).abs() < 0.01)
                });
        let mut center_pinned_single_cell = stored_terminal_frame
            || source_row_closing_frame
            || (single_cell_page_fragment
                && row_count == 1
                && is_continuation
                && end_cut.is_empty()
                && end_row_height_override.is_some());
        let owns_declared_opening_frame = end_row_height_override
            == Some(hwpunit_to_px(table.common.height as i32, self.dpi))
            && row_count == 1
            && !is_continuation
            && start_cut.is_empty()
            && end_cut.len() == 1
            && paragraphs.get(para_index + 1).is_some_and(|next| {
                crate::renderer::float_placement::stored_two_frame_successor_origin_hu(table, next)
                    .is_some()
            })
            && table.cells.first().is_some_and(|cell| {
                self.stored_cut_closes_declared_opening_frame(cell, table, styles, end_cut[0])
                    || (paragraphs.get(para_index + 1).is_some_and(|next| {
                        crate::renderer::float_placement::stored_single_cell_closing_frame_height(
                            &paragraphs[para_index],
                            next,
                            table,
                            self.dpi,
                        )
                        .is_some()
                    }) && self
                        .cell_unit_opens_stored_page_frame(cell, table, styles, end_cut[0]))
            });
        // 스캔이 수용한 원본 첫 상자는 같은 컷의 정렬·클립·테두리를 소유한다.
        // 그 뒤 일반 쪽 하단 고정으로 상자를 늘리면 각주 영역까지 다시 침범한다.
        center_pinned_single_cell |= owns_declared_opening_frame;
        if single_cell_page_fragment
            && row_count == 1
            && !owns_declared_opening_frame
            && !(end_row_owns_stored_frame && end_row_height_override.is_some())
            && end_cut.iter().any(|&unit| unit > 0)
        {
            // [#8688] 쪽 나누기는 각주 영역을 뺀 높이로 이 조각을 잘랐다. 상자도 같은 끝에 둔다.
            let box_bottom = crate::renderer::float_placement::single_cell_page_fragment_bottom(
                table,
                self.column_flow_bottom(col_area),
                self.dpi,
            );
            let source_content_height = table.cells.first().and_then(|cell| {
                let padding = cell.effective_padding(&table.padding);
                (is_continuation
                    && start_cut.first().is_some_and(|&cut| cut > 0)
                    && self.profile.get().hwp5_stored_pagination_layout()
                    && !self.profile.get().session_edited()
                    && !cell.dirty_flag
                    && cell.vertical_align == crate::model::table::VerticalAlign::Top
                    && i64::from(cell.height) <= i64::from(padding.top) + i64::from(padding.bottom)
                    && cell.paragraphs.iter().all(|p| {
                        p.controls.is_empty()
                            && !p.stored_text_partition_is_dirty()
                            && !p.cell_format_vpos_dirty
                            && !crate::renderer::para_has_no_stored_line_segs(p)
                    }))
                // 원본 높이에 패딩만 있는 칸은 후속 글줄의 끝이 조각을 닫는다.
                // 칸 전체의 아래 패딩은 맨 마지막 조각에서 소비한다.
                .then(|| row_heights[0] - hwpunit_to_px(i32::from(padding.bottom), self.dpi))
                .filter(|&height| height > 0.0)
            });
            let pinned_height = (box_bottom - y_start)
                .max(0.0)
                .min(source_content_height.unwrap_or(f64::INFINITY));
            // 저장 칸 높이의 나머지로 닫은 중간 조각은 예산이 정한 그 상자를 그대로 그린다.
            let pinned_height = end_row_height_override
                .filter(|_| {
                    is_continuation
                        && table.cells.first().is_some_and(|cell| {
                            self.aligned_single_cell_cut_splits_nested_tables(
                                cell, table, styles, start_cut, end_cut,
                            )
                        })
                })
                .map_or(pinned_height, |height| pinned_height.min(height));
            // 호환성 투영은 떠 있는 그림의 세로 묶음을 독립적인 인라인 개체로 바꿀 수 있다.
            // 그 합성 줄 지오메트리는 저장된 전쪽 프레임이 아니다(issue2004 5쪽: PDF 끝은 1023px이 아닌 약 931px).
            // 1×1 표 모양만으로 프레임 소유를 추정하지 않고 같은 컷의 줄 출처를 소비한다.
            let projected_content = table.cells.first().is_some_and(|cell| {
                self.cell_cut_has_projected_lines(
                    cell,
                    table,
                    styles,
                    start_cut.first().copied().unwrap_or(0),
                    end_cut.first().copied().unwrap_or(0),
                )
            });
            // [#6923] 쪽 **중간**에서 시작하는 비끝 조각도, 칸 내용이 상자 상단에 붙는
            // (`valign=Top`) 형상이면 상자를 쪽이 정한다 — 늘려도 내용이 움직이지 않는다.
            // 148738070 1쪽(감싼 1×1 표, 표 상단 338.4)은 정본 상자 하단이 1021.9 인데
            // rhwp 는 내용 끝(1003.5)에서 끊어 18.4px 짧았다. 위 156645214 반례는
            // `Center` 칸이라 늘리면 내용이 8px 내려가므로 그 갈래는 종전대로 둔다.
            let content_is_top_anchored = table.cells.first().is_some_and(|cell| {
                matches!(cell.vertical_align, crate::model::table::VerticalAlign::Top)
            });
            // [#7095] 한/글은 분할된 칸의 저장 높이를 **조각 상자 높이의 합**으로 적는다
            // (1382000 `pi=95`: 칸 h 325144HU = 4335px ↔ 정본 상자 855+891×3+810 = 4338px,
            // 7062: 700976HU = 9346px ↔ 정본 합 9337px, 차는 PDF 쪽 척도). 저장 높이가 쪽 상자
            // 하나보다도 작은 칸(1382000 `pi=90`: h 282HU)은 상자를 쪽에 고정할 수 없고, 정본도
            // 네 조각 모두 내용에 맞춘다(16~19쪽 상자 아래 977·980·970·897). 그런 칸은 쪽 상자로
            // 늘리지 않는다 — 늘린 상자 안에서 칸 `valign` 을 적용하면 내용이 14~18px 내려간다.
            // `valign=Top` 칸은 저장 높이가 작아도 정본이 상자를 쪽에 둔다(synam-001 `pi=163`
            // h 282HU: 20쪽 내용 끝 1032 ↔ 상자 1054) — 위 #6923 갈래는 그대로 둔다.
            let stored_cell_spans_page_box = table.cells.first().is_some_and(|cell| {
                // 일반 재조판 줄에는 저장된 전쪽 상자가 없다. 위 정렬만으로
                // 스캔의 내용 컷을 쪽 하단까지 다시 늘리지 않는다.
                // [#8688] 저장 높이는 모든 조각 상자의 합이므로, 앞 조각이 이미 쓴 높이를
                // 더해도 이 쪽 상자를 덮어야 한다. 심결제도 보고서 pi=82(h 966px)는 앞 조각
                // 124px 뒤 이 쪽 상자 872px를 덮지 못하고, 한/글도 내용 끝(858px)에서 닫는다.
                let consumed_before = if is_continuation {
                    let start = start_cut.first().copied().unwrap_or(0);
                    let units = self.cell_units(cell, table, styles);
                    let padding = cell.effective_padding(&table.padding);
                    units[..start.min(units.len())]
                        .iter()
                        .map(|unit| unit.height)
                        .sum::<f64>()
                        + hwpunit_to_px(i32::from(padding.top), self.dpi)
                } else {
                    0.0
                };
                (content_is_top_anchored && !self.cell_uses_plain_reflow_units(cell, table))
                    || hwpunit_to_px(cell.height.min(i32::MAX as u32) as i32, self.dpi) + 0.5
                        >= consumed_before + pinned_height
            });
            if stored_cell_spans_page_box && !projected_content {
                // 내용 행 높이에는 조각 마지막 줄 뒤 줄간격이 들어 있어 상자보다 클 수 있다
                // (30269 10쪽: 줄 바닥 1010.2 + 줄간격 → 1032.1, 정본 상자 1022.9). 한/글은 그
                // 줄간격을 그리지 않으므로 상자는 줄이는 쪽으로도 쪽이 정한다. 예산이 같은 상자로
                // 잘랐으므로 보이는 줄은 상자 안에 있다.
                // [#7063 레인②] 상자(테두리)만 쪽이 정하고, **내용 높이는 예산이 정한 그대로**
                // 둔다. 둘을 함께 늘리면 칸 안 중첩 표가 더 큰 `inner_height` 를 보고 다시
                // 쪼개져 이미 다음 쪽에 배치된 행을 이 쪽에도 그린다(hwpx_sample2.hwp 8쪽:
                // 9쪽 첫 행 `구 분`·`조회방법` 이 8쪽 1086~1124px 에도 나온다).
                budget_row_height_0 = Some(row_heights[0]);
                row_heights[0] = pinned_height;
                center_pinned_single_cell = true;
            } else if stored_reset_paint_geometry.is_none() {
                // 쪽 중간에서 시작하는 비끝 조각은 늘리지는 않되(위 156645214 반례), 같은 이유로
                // 쪽 상자 아래를 넘기지도 않는다. KTX 25쪽 `pi406` 은 위 바깥 여백을 연 뒤 내용
                // 행 높이(뒤 줄간격 포함)로 끝나 본문 아래를 2.6px 넘었다 — 정본은 그 자리에
                // 괘선을 그리지 않고, 줄 위치는 정본과 같은 쪽 경계에 있다.
                row_heights[0] = row_heights[0].min(pinned_height);
            }
        }

        // 저장 위치 재시작의 첫 조각에서 구성한 컷에는 재시작 직전 줄의 끝 줄간격이 포함된다.
        // 이 값은 논리 흐름 소비량으로 유지하지만, 물리 행·셀 클립과 테두리는 독립적으로 저장된 첫 높이에서 끝난다.
        // 단일 행 조건이므로 함수 반환값에서 차이를 정확하게 복원할 수 있다.
        let mut stored_reset_logical_height_delta = 0.0;
        if let Some(stored_height_hu) =
            stored_reset_paint_geometry.and_then(|geometry| geometry.first_fragment_height_hu)
        {
            if let Some(row_height) = row_heights.first_mut() {
                let stored_height = hwpunit_to_px(stored_height_hu, self.dpi);
                let paint_height = (*row_height).min(stored_height);
                stored_reset_logical_height_delta = (*row_height - paint_height).max(0.0);
                *row_height = paint_height;
            }
        }

        // 저장 컷이 수용한 첫 조각의 원래 닫는 선을 최종 배치 원점에서 대조한다.
        // 쪽 스캔의 저장 호스트 원점과 실제 배치 원점이 다를 때에도, 컷은 그대로 두고
        // 선언 상자가 실제 쪽을 닫는 경우에만 끝 줄간격에 해당하는 물리 띠를 복원한다.
        if end_row_owns_stored_frame
            && !is_continuation
            && enclosing_cell_ctx.is_none()
            && !is_block_split
            && start_row == 0
            && start_cut.is_empty()
            && end_row > 0
            && end_row <= row_heights.len()
            && table.caption.is_none()
            && cell_spacing == 0.0
            && self.profile.get().hwpx_stored_layout()
            && !self.profile.get().session_edited()
            && table.common.height <= i32::MAX as u32
            && paragraphs.get(para_index).is_some_and(|host| {
                crate::renderer::float_placement::object_only_saved_table_anchor(host, table)
            })
        {
            let declared_height = hwpunit_to_px(table.common.height as i32, self.dpi);
            let actual_bottom = crate::renderer::float_placement::single_cell_page_fragment_bottom(
                table,
                col_area.y + col_area.height,
                self.dpi,
            );
            let band = declared_height - row_heights[..end_row].iter().sum::<f64>();
            let last = end_row - 1;
            if (y_start + declared_height - actual_bottom).abs() <= hwpunit_to_px(2, self.dpi)
                && band > 0.0
                && self.row_cut_ends_at_original_plain_text_reset(
                    table, last, start_cut, end_cut, styles,
                )
                && band <= self.stored_page_break_closing_advance(table, last, end_cut, styles)
            {
                row_heights[last] += band;
            }
        }

        if std::env::var_os("RHWP_DIAG_NESTED_FRAME").is_some() {
            eprintln!("NESTED_FRAME rows={} cols={} range={:?} start={:?} end={:?} block={} start_block={} measured={} resolved={:?} actual={:?} start_override={:?} end_override={:?}", table.row_count, table.col_count, start_row..end_row, start_cut, end_cut, is_block_split, start_cut_is_block, measured_table.is_some(), resolved_row_heights, row_heights, start_row_height_override, end_row_height_override);
        }
        // ── 3. 누적 위치 계산 ──
        let mut col_x = vec![cell_spacing; col_count + 1];
        for i in 0..col_count {
            col_x[i + 1] = col_x[i] + col_widths[i] + cell_spacing;
        }

        // 행별 열 위치 계산 (셀별 독립 너비 지원)
        let row_col_x = match build_row_col_x(
            table,
            &col_widths,
            col_count,
            row_count,
            cell_spacing,
            self.dpi,
            self.render_table_width_scale(table),
        ) {
            Ok(grid) => grid,
            Err(_) => return y_start,
        };

        let declared_table_width = if table.common.width > 0 {
            hwpunit_to_px(table.common.width as i32, self.dpi)
                * self.render_table_width_scale(table)
        } else {
            0.0
        };
        let table_width = super::table_grid_width::resolved_table_width(
            &row_col_x,
            col_x.last().copied().unwrap_or(0.0),
            declared_table_width,
        );

        // ── 표 수평 위치 (table_layout 공유 메서드) ──
        let pw = self.current_paper_width.get();
        let paper_w = if pw > 0.0 { Some(pw) } else { None };
        let table_x = resolved_table_left.unwrap_or_else(|| {
            self.compute_table_x_position(
                table,
                table_width,
                col_area,
                0,
                Alignment::Left,
                host_margin_left,
                host_margin_right,
                None,
                false,
                paper_w,
            )
        });

        // 예약은 source 컷이, 부모의 실제 격자는 parent frame owner가 소유한다.
        // 부모가 없는 이어받기는 가상 행을 유지해 자식 컷만 배치한다.
        let external_reserved_height = external_frame.map(|frame| frame.occupied_height);
        if let Some(frame) = external_frame.filter(|frame| frame.parent_owned) {
            row_heights[0] = frame.parent_height - cell_spacing * 2.0;
        }

        // ── 4. 렌더링할 행 목록 구성 ──
        // is_continuation && repeat_header → start_row 이전의 반복 제목행만 반복.
        // [Task #1716] 반복 대상은 표 상단의 연속 제목행 블록만(흩어진 하위 is_header 제외).
        // 페이지네이터(typeset.rs header_overhead)와 동일 leading_header_rows 사용 → 정합.
        let mut header_rows: Vec<usize> = Vec::new();
        if is_continuation && table.repeat_header && start_row > 0 {
            for r in table.leading_header_rows() {
                if r < start_row && r < row_count {
                    header_rows.push(r);
                }
            }
            header_rows.sort_unstable();
        }
        // 한/글은 나뉜 칸의 저장 높이를 조각 상자 높이의 합으로 적는다(#7095). 1열 표의 끝 행이
        // 이 쪽에서 나뉘고 그 칸의 저장 높이가 쪽이 남긴 상자 이상이면, 끝 행 상자는 쪽이 정한다.
        // 형제 칸이 없어 행 높이를 정하는 다른 내용이 없다. 내용 높이는 예산이 자른 값을 따로 든다.
        let mut pinned_end_row: Option<(usize, f64)> = None;
        if enclosing_cell_ctx.is_none()
            && row_count > 1
            && col_count == 1
            && header_rows.is_empty()
            && !table.common.treat_as_char
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && end_row > start_row
            && end_row <= row_count
            && end_cut.iter().any(|&unit| unit > 0)
            && end_row_height_override.is_none()
            && !self.profile.get().session_edited()
            && (self.profile.get().hwp5_stored_pagination_layout()
                || self.profile.get().hwpx_stored_layout())
        {
            let last = end_row - 1;
            let row_top = y_start
                + cell_spacing
                + (start_row..last)
                    .filter(|&row| row_heights[row] > 0.0)
                    .map(|row| row_heights[row] + cell_spacing)
                    .sum::<f64>();
            // [#8688] 쪽 나누기는 각주 영역을 뺀 높이로 이 조각을 잘랐다. 상자도 같은 끝에 둔다.
            let box_bottom = crate::renderer::float_placement::single_cell_page_fragment_bottom(
                table,
                self.column_flow_bottom(col_area),
                self.dpi,
            );
            let pinned_height = (box_bottom - row_top).max(0.0);
            let stored_cell_spans_page_box = table
                .cells
                .iter()
                .find(|cell| cell.row as usize == last && cell.row_span == 1)
                .is_some_and(|cell| {
                    matches!(
                        cell.vertical_align,
                        crate::model::table::VerticalAlign::Center
                    ) && hwpunit_to_px(cell.height.min(i32::MAX as u32) as i32, self.dpi) + 0.5
                        >= pinned_height
                        && !self.cell_cut_has_projected_lines(
                            cell,
                            table,
                            styles,
                            start_cut.first().copied().unwrap_or(0),
                            end_cut.first().copied().unwrap_or(0),
                        )
                });
            if stored_cell_spans_page_box && pinned_height > row_heights[last] + 0.5 {
                pinned_end_row = Some((last, row_heights[last]));
                row_heights[last] = pinned_height;
            }
        }
        let mut render_rows: Vec<usize> = Vec::new();
        render_rows.extend_from_slice(&header_rows);
        for r in start_row..end_row.min(row_count) {
            // 블록 컷 스캔은 현재 조각에 남긴 행 사이의 간격만 합산한다.
            // 내용 전부가 앞 조각에 속한 행은 여기서 물리 상자를 갖지 않는다.
            // 예약한 빈 띠는 위의 명시적 높이 보정을 포함해 양수 행 높이를 유지한다.
            if row_heights[r] > 0.0 {
                render_rows.push(r);
            }
        }

        // 렌더링 영역의 행별 y 위치 계산 (0부터 시작)
        let mut render_row_y: Vec<f64> = Vec::new(); // 각 render_rows 항목의 시작 y
        let mut y_accum = cell_spacing;
        for &r in &render_rows {
            render_row_y.push(y_accum);
            y_accum += row_heights[r] + cell_spacing;
        }
        let partial_table_height = y_accum;

        // 엣지 기반 테두리 수집을 위한 그리드 (렌더링 행 기준)
        let render_row_count = render_rows.len();
        let mut h_edges: Vec<Vec<Option<super::border_rendering::BorderEdge>>> =
            vec![vec![None; col_count]; render_row_count + 1];
        let mut v_edges: Vec<Vec<Option<super::border_rendering::BorderEdge>>> =
            vec![vec![None; render_row_count]; col_count + 1];
        // 병합 등으로 편집되어 h_edges/v_edges에 기록되지 않는 span 내부 위치를
        // 투명선 가이드에서 제외하기 위한 커버리지 그리드 (§투명선/셀 편집 정합성).
        let mut h_span_covered: Vec<Vec<bool>> = vec![vec![false; col_count]; render_row_count + 1];
        let mut v_span_covered: Vec<Vec<bool>> = vec![vec![false; render_row_count]; col_count + 1];
        let mut grid_row_y = render_row_y.clone();
        grid_row_y.push(partial_table_height);

        // ── 4b. 캡션 처리 (첫 번째 파트에서만 렌더링) ──
        let is_first_part = start_row == 0 && !is_continuation && start_cut.is_empty();
        let is_last_part = end_row >= row_count && end_cut.is_empty();
        let (caption_height, caption_spacing) = if is_first_part || is_last_part {
            let ch = self.calculate_caption_height(&table.caption, styles);
            let cs = table
                .caption
                .as_ref()
                .map(|c| hwpunit_to_px(c.spacing as i32, self.dpi))
                .unwrap_or(0.0);
            (ch, cs)
        } else {
            (0.0, 0.0)
        };

        let cap_dir = table.caption.as_ref().map(|c| c.direction);
        let is_left_cap = cap_dir == Some(CaptionDirection::Left);
        let is_right_cap = cap_dir == Some(CaptionDirection::Right);
        let is_lr_cap = is_left_cap || is_right_cap;
        let render_top_caption = is_first_part && cap_dir == Some(CaptionDirection::Top);
        let render_bottom_caption = is_last_part && cap_dir == Some(CaptionDirection::Bottom);
        // Left/Right 캡션은 모든 파트에서 렌더링 (표 옆에 배치)
        let render_lr_caption = is_lr_cap;

        // Left 캡션: 표를 오른쪽으로 이동
        let cap_width_px = table
            .caption
            .as_ref()
            .map(|c| hwpunit_to_px(c.width as i32, self.dpi))
            .unwrap_or(0.0);
        let table_x = if is_left_cap {
            table_x + cap_width_px + caption_spacing
        } else {
            table_x
        };

        // 바깥 여백은 조각의 논리 예약량에 이미 포함되어 있다.
        // 첫 조각과 뒤 조각 모두 표·셀·프레임의 그리기 하위 트리에서만 이 여백을 복원한다.
        //
        // [#7063] 가로는 여기서 복원하지 않는다 — 위 `compute_table_x_position` 이
        // `topbottom_float_outer_margin_left_hu` 로 이미 싣는다. `#3820 Stage 120` 의 술어
        // (자리차지 T&B · `HorzRelTo::Column` · `HorzAlign::Left` · 오프셋 0 ·
        // `outer_margin_left > 0`)는 그 일반 규칙의 **부분집합**이라 둘 다 실으면 두 번 든다
        // (p167 pi=1775 좌단이 본문 94.49 에서 98.27 이 아니라 102.04 로 갔다).
        // 세로는 저장 사다리가 세로 outer box 만 증명하므로 그대로 복원한다.

        // 글줄이 있는 CellBreak 첫 조각이 저장 문단 윗변 + 오프셋에 놓이면
        // 이 위치는 바깥 상자의 원점이다. 조판 예산에 포함한 위 여백을 괘선에
        // 한 번 반영한다. 이미 여백을 포함한 조각 원점은 저장 좌표가 걸러 낸다.
        // 심결제도 연구보고서 105쪽 (한/글 2024 Print): 문단 윗변 + 4232HU + 141HU.
        let visible_host_opening_inset = self.profile.get().hwp5_stored_pagination_layout()
            && !self.profile.get().session_edited()
            && !is_continuation
            && start_row == 0
            && start_cut.is_empty()
            && end_cut.is_empty()
            && enclosing_cell_ctx.is_none()
            && is_para_flow_table
            && matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
            && table.layout_page_break() == crate::model::table::TablePageBreak::CellBreak
            && table.caption.is_none()
            && vert_off_signed > 0
            && table.outer_margin_top > 0
            && !flow_branch_opened_outer_top
            && paragraphs.get(para_index).is_some_and(|anchor| {
                let [line] = anchor.line_segs.as_slice() else {
                    return false;
                };
                let Some(style) = styles.para_styles.get(anchor.para_shape_id as usize) else {
                    return false;
                };
                let stored_outer_top = col_area.y + hwpunit_to_px(line.vertical_pos, self.dpi)
                    - style.spacing_before
                    + hwpunit_to_px(vert_off_signed, self.dpi);
                matches!(anchor.controls.as_slice(), [Control::Table(_)])
                    && super::para_has_visible_text(anchor)
                    && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                    && (y_start - stored_outer_top).abs() <= hwpunit_to_px(1, self.dpi)
            });
        let visible_host_opening_inset_px = if visible_host_opening_inset {
            hwpunit_to_px(i32::from(table.outer_margin_top), self.dpi)
        } else {
            0.0
        };
        let table_y = if render_top_caption {
            y_start + caption_height + caption_spacing
        } else {
            y_start
        } + visible_host_opening_inset_px
            + stored_reset_paint_geometry
                // 조판이 넘긴 조각 윗변과 앞 흐름이 연 여백은 이미 물리 원점에 있다.
                // 저장 frame의 높이는 그대로 소비하고 같은 바깥 위 여백은 한 번만 연다.
                .filter(|_| resolved_table_top.is_none() && !flow_branch_opened_outer_top)
                .map(|geometry| hwpunit_to_px(geometry.outer_top_hu, self.dpi))
                .unwrap_or(0.0);

        // ── 5. 표 노드 생성 ──
        // 재귀 부분 표는 합성 `(para=0, control=0)`으로 table 데이터를 조회하지만,
        // RenderNode provenance에는 원본 부모 셀 문단과 현재 표 control을 기록한다.
        // TextRun이 없는 빈 셀 hit-test는 Table/TableCell traversal context만 사용하므로
        // 이 metadata까지 실제 IR 경로여야 한다 (#4252).
        let (node_para_index, node_control_index) = enclosing_cell_ctx
            .and_then(|context| {
                let table_entry = context.path.last()?;
                let parent_entry = context.path.get(context.path.len().checked_sub(2)?)?;
                Some((parent_entry.cell_para_index, table_entry.control_index))
            })
            .unwrap_or((para_index, control_index));
        let table_id = tree.next_id();
        let mut table_node = RenderNode::new(
            table_id,
            if parent_owned {
                RenderNodeType::Table(TableNode {
                    row_count: table.row_count,
                    col_count: table.col_count,
                    border_fill_id: table.border_fill_id,
                    section_index: Some(section_index),
                    para_index: Some(node_para_index),
                    control_index: Some(node_control_index),
                    // [#4334] 표 분할 조각(partial table)도 원본 부모 셀 경로를 그대로
                    // 옮겨 담는다 — provenance para/control 과 같은 근거(#4252).
                    cell_context: enclosing_cell_ctx.cloned(),
                })
            } else {
                RenderNodeType::Group(GroupNode {
                    paint_transform: None,
                    section_index: None,
                    para_index: None,
                    control_index: None,
                    cell_context: None,
                })
            },
            BoundingBox::new(table_x, table_y, table_width, partial_table_height),
        );

        Self::publish_table_paint_layer(table, &mut table_node);

        // ── 5-1. 표 배경 렌더링 (표 > 배경 > 색 > 면색) ──
        let table_border_style = table
            .border_fill_id
            .checked_sub(1)
            .and_then(|id| styles.border_styles.get(usize::from(id)));
        if parent_owned {
            if let Some(tbl_bs) = table_border_style {
                self.render_cell_background(
                    tree,
                    &mut table_node,
                    Some(tbl_bs),
                    table_x,
                    table_y,
                    table_width,
                    partial_table_height,
                    bin_data_content,
                );
            }
        }
        let zone_background_index = table_node.children.len();

        let source_first_row_frame =
            self.saved_first_row_opening_frame(table, styles, self.current_body_area.get().3);
        let saved_opening_alignment_height = self
            .saved_single_cell_full_prefix_frame_height(table, start_cut, end_cut, styles)
            .or_else(|| {
                (start_row == 0 && end_row == 1 && start_cut.is_empty())
                    .then_some(source_first_row_frame.as_ref())
                    .flatten()
                    .filter(|(cut, opening, _)| {
                        cut.as_slice() == end_cut && end_row_height_override == Some(*opening)
                    })
                    .map(|(_, opening, _)| *opening)
            })
            .or_else(|| {
                source_row_frames
                    .as_ref()
                    .filter(|frame| {
                        end_cut == frame.opening_cut.as_slice()
                            && end_row_height_override == Some(frame.opening_height)
                    })
                    .map(|frame| frame.opening_height)
            })
            .or_else(|| {
                end_row_height_override.and_then(|_| {
                    self.saved_multirow_opening_frame_height(
                        table, start_row, end_row, start_cut, end_cut, styles,
                    )
                })
            });
        let block_opening_height = (start_row == 0
            && start_cut.is_empty()
            && is_block_split
            && end_row_height_override.is_some()
            && resolved_table_top.is_some())
        .then(|| {
            paragraphs.get(para_index).and_then(|host| {
                self.stored_block_opening_frame_height(table, host, end_row, end_cut, styles)
            })
        })
        .flatten();
        // 완결 행 또는 저장 쪽 재시작에서 끝난 블록 컷은 선언된 첫 상자도 소유한다.
        // 예약과 같은 원본 프레임 소유자를 소비한다. 사용하지 않은 띠는 정렬 공간이며,
        // 그린 뒤 접어야 할 끝 줄간격이 아니다.
        let align_saved_opening_frame = !is_continuation
            && enclosing_cell_ctx.is_none()
            && block_opening_height
                .or(saved_opening_alignment_height.filter(|_| !is_block_split))
                .is_some_and(|frame_height| (partial_table_height - frame_height).abs() <= 0.5);

        // ── 6. 셀 렌더링 (render_rows 범위 내 셀만) ──
        // [#6976] 쪽을 끝내는 조각의 마지막 행 상자를 **배치 뒤에** 접는다.
        //
        // 행 높이에는 조각 마지막 줄 **뒤의 줄간격**이 들어 있는데 한/글은 그 띠를 그리지
        // 않는다. 그 여분은 행 높이를 정하는 단계에서는 알 수 없다 — 실제로 얼마가 남는지는
        // 칸 내용을 배치해 봐야 나오고, 배치는 행 높이가 정해진 **뒤**에 일어난다. 그래서
        // 행 높이(흐름·예약)는 그대로 두고 **그리는 상자만** 배치 뒤에 접는다.
        //
        // 조각이 쪽을 끝내므로(뒤 내용은 다음 쪽 소유) 이 축소는 뒤 내용을 밀지 않는다.
        // 쪽이 상자를 정한 조각(`budget_row_height_0`)은 제외한다 — 그 높이는 내용이 아니라
        // 쪽이 정한 값이고 정본도 그 자리를 채운다(hwpx_sample2 19쪽 pi=182 · 22~25쪽 pi=201).
        //
        // 접는 양은 그 행 **모든 칸**이 내놓는 여분의 최솟값이다. 셀 하나만 방출하는
        // `probe`(#4149 캐럿 fast path)는 그 행을 통째로 보지 못하므로, 대상 셀이 그 행의
        // 유일한 칸일 때만 접는다. 그 밖의 형상은 호출자가 legacy 로 폴백한다.
        // 줄간격 축소는 실제 이어받는 조각만 소유하지만, 완료 조각도 쪽 상한을 넘을 수 있다.
        let page_cap = crate::renderer::float_placement::rowbreak_fragment_frame_bottom(
            table,
            col_area.y + col_area.height,
            self.dpi,
            body_filling_source_frame,
        );
        let page_cap_fold = (table_y + partial_table_height - page_cap).max(0.0);
        let accepted_nested_opening_frame = (!is_continuation
            && start_row == 0
            && start_cut.is_empty()
            && !is_block_split
            && !start_cut_is_block)
            .then(|| {
                let frame = self.stored_nested_parent_opening_frame(
                    table,
                    end_row.checked_sub(1)?,
                    end_cut,
                    &resolved_row_heights,
                    styles,
                )?;
                let height = end_row_height_override?;
                ((height - frame.last_row_height).abs() <= hwpunit_to_px(2, self.dpi))
                    .then_some(frame)
            })
            .flatten();
        let owns_repeat_grid_terminal_band =
            !is_continuation
                && !is_block_split
                && !end_cut.is_empty()
                && start_cut.is_empty()
                && start_row == 0
                && end_row == row_count
                && end_row_height_override.is_some_and(|height| {
                    paragraphs.get(para_index).and_then(|host| {
                    crate::renderer::float_placement::native_repeat_grid_terminal_row_height_hu(
                        self.profile.get().hwp5_stored_pagination_layout()
                            && !self.profile.get().session_edited(),
                        host,
                        table,
                        paragraphs.get(para_index + 1),
                    )
                }).is_some_and(|declared| height < hwpunit_to_px(declared, self.dpi))
                });
        let owns_accepted_row_frame = end_row_height_override.is_some()
            && end_row.checked_sub(1).is_some_and(|row| {
                self.native_stored_row_has_text_frame_boundary(table, row, styles)
                    // 같은 첫 물리 상자를 다시 접지 않는다. 셀 정렬 소유와는 별도다.
                    || accepted_nested_opening_frame.is_some()
                    || owns_repeat_grid_terminal_band
                    // 독립 최소를 가진 칸이 수용한 빈 띠만 보존한다.
                    // scan과 같은 소유 판정으로 일반 내용 행의 여백을 늘리지 않는다.
                    || ((self.row_has_continuing_reflow_minimum(table, row, &resolved_row_heights, styles)
                        || self.reflow_row_physical_minimum(table, row, resolved_row_heights[row], Some(end_cut), styles).is_some_and(
                            |minimum| end_row_height_override.is_some_and(|height| height <= minimum + 0.5),
                        ))
                        && self.row_has_plain_reflow_line_units(table, row, styles))
                    // [#7870] scan 이 재조판 행 첫 조각에 예약한 선언 행 높이도 같은 소유다.
                    || (!(is_continuation && row == start_row)
                        && self.row_declared_first_frame(table, row, resolved_row_heights[row], end_cut, styles).is_some_and(
                            |declared| end_row_height_override.is_some_and(|height| height <= declared.height + 0.5),
                        ))
                    || (self.profile.get().hwpx_stored_layout()
                        && self
                            .stored_full_width_row_declared_height(
                                table,
                                row,
                                styles,
                                self.current_body_area.get().3,
                            )
                            .is_some())
            });
        // 예약한 원본 본문 프레임은 빈 띠도 소유한다. 공통 컷이 닫는 물리 행 높이를
        // paint에서 다시 접으면 예약과 외곽선의 높이가 갈라진다.
        let accepted_body_closed_frame = is_continuation
            && !is_block_split
            && end_row_height_override.is_some()
            && paragraphs.get(para_index).is_some_and(|host| {
                self.original_body_closed_table_frame(host, table, col_area.height)
            })
            && end_row.checked_sub(1).is_some_and(|row| {
                self.row_cut_closes_shared_original_frame(table, row, end_cut, styles)
                    || self.row_cut_closes_original_restart_frame(
                        table,
                        row,
                        end_cut,
                        &resolved_row_heights,
                        styles,
                    )
            });
        // 같은 원본 프레임 소유를 줄 구성과 최종 셀 정렬에 넘긴다.
        // 컷으로 고른 내용만 전달된 물리 상자 안에서 정렬하며 전체 셀 내용은
        // 다음 조각의 유닛까지 이 조각에 포함하지 않는다.
        let original_restart_alignment_rows = if is_continuation
            && enclosing_cell_ctx.is_none()
            && !is_block_split
            && !start_cut_is_block
            && paragraphs.get(para_index).is_some_and(|host| {
                self.original_body_closed_table_frame(host, table, col_area.height)
            }) {
            [
                start_row_height_override
                    .filter(|_| {
                        self.row_cut_closes_original_restart_frame(
                            table,
                            start_row,
                            start_cut,
                            &resolved_row_heights,
                            styles,
                        )
                    })
                    .map(|_| start_row),
                end_row_height_override.and_then(|_| {
                    let row = end_row.checked_sub(1)?;
                    (self.row_cut_closes_original_restart_frame(
                        table,
                        row,
                        end_cut,
                        &resolved_row_heights,
                        styles,
                    ) || self
                        .row_cut_closes_original_nested_object_frame(table, row, end_cut, styles))
                    .then_some(row)
                }),
            ]
        } else {
            [None, None]
        };
        let fold_last_row = render_rows.last().copied().filter(|&fold_row| {
            (end_row < table.row_count as usize
                || end_cut.iter().any(|&unit| unit > 0)
                || page_cap_fold > 0.5)
                && enclosing_cell_ctx.is_none()
                && !align_saved_opening_frame
                && !(end_row_height_override.is_some() && self.continued_float_row_height(table,fold_row,start_cut,end_cut,row_heights[fold_row],styles).is_some())
                && !end_row_owns_stored_frame
                && !(computed_fragment_frame && end_row_height_override.is_some())
                && !(end_row_height_override.is_some()
                    && !is_block_split && !start_cut_is_block
                    && self.reflow_nested_band_at_height(table, fold_row,
                        if fold_row == start_row { start_cut } else { &[] },
                        if fold_row + 1 == end_row { end_cut } else { &[] },
                        row_heights[fold_row], styles).is_some())
                && !(!is_block_split && !start_cut_is_block
                    && self.reflow_partial_row_frame_height(
                        table, fold_row,
                        if fold_row == start_row { start_cut } else { &[] },
                        if fold_row + 1 == end_row { end_cut } else { &[] }, styles,
                    ).is_some_and(|height| (height - row_heights[fold_row]).abs() <= 0.5))
                // 저장 걸침 칸의 두 조각에 이미 배분한 물리 높이는 옆 칸의
                // 후행 줄간격이 아니다. 다시 접으면 앞 조각의 공간만 유실된다.
                && center_saved_spanning_cell.is_none()
                && !owns_block_row(fold_row)
                // 이어받은 원본 행은 수용한 빈 띠도 소유한다.
                && !(fold_row == 0 && start_row == 0 && is_continuation
                    && source_first_row_frame.as_ref().is_some_and(|(cut, _, remaining)| {
                        cut.as_slice() == start_cut && start_row_height_override == Some(*remaining)
                    }))
                && !owns_accepted_row_frame
                && !accepted_body_closed_frame
                // 셀 저장 줄의 새 원점 재시작에서 자른 끝 행은 scan 이 공통 상자
                // (`stored_restart_end_row_box`)를 예약했다. 같은 컷·같은 상자면 끝 줄간격 접기로
                // 다시 줄이지 않는다(myeonjeok 1쪽 행 29).
                && !(!is_block_split
                    && end_row == fold_row + 1
                    && end_row_height_override.is_some_and(|height| {
                        self.row_plain_restart_capacity_cut(table, fold_row, styles)
                            .is_some_and(|cut| {
                                cut.as_slice() == end_cut
                                    && (self.stored_restart_end_row_box(
                                        table, fold_row, &cut, styles,
                                    ) - height)
                                        .abs()
                                        < 0.01
                            })
                    }))
                && !(end_row_height_override.is_some()
                    && !is_block_split
                    && self
                        .stored_ordinary_row_frame_owns_alignment(table, fold_row, end_cut, styles))
                && budget_row_height_0.is_none()
                // 내용을 모두 담고 자기 선언 높이 안에 있는 끝 행 상자는 선언이 만든 물리
                // 상자다. 한/글은 그 상자를 닫는 선까지 그리고 남은 선언을 다음 쪽 띠로 넘긴다
                // (1342000 58쪽 행 9 98.88px, #8105 합성 사다리 181.5px). 끝 줄간격으로 접지 않는다.
                && !(!is_block_split
                    && end_row == fold_row + 1
                    && end_row_height_override.is_some_and(|height| {
                        table.get_raw_row_heights().get(fold_row).is_some_and(|&declared| {
                            declared <= i32::MAX as u32
                                && height <= hwpunit_to_px(declared as i32, self.dpi) + 0.5
                        }) && self.row_cut_consumes_all_ordinary_units(
                            table, fold_row, end_cut, styles,
                        )
                    }))
                && probe.is_none_or(|p| {
                    table.cells.iter().enumerate().all(|(idx, cell)| {
                        cell.row as usize + cell.row_span as usize != fold_row + 1
                            || idx == p.cell_idx
                    })
                })
        });
        let mut fold_slack = f64::INFINITY;
        // 펼친 투명 래퍼도 셀 내용 주소의 한 단계다. 배치 분기는 계속 래퍼 문맥을 쓴다.
        let unwrapped_cell_ctx = if std::ptr::eq(table, outer_table) {
            None
        } else {
            unwrapped_table_cell_ctx(
                enclosing_cell_ctx,
                Some((para_index, control_index)),
                outer_table,
                table,
            )
        };
        self.layout_partial_table_cells(
            tree,
            &mut table_node,
            table,
            para_index,
            control_index,
            section_index,
            styles,
            outline_numbering_id,
            bin_data_content,
            start_row,
            end_row,
            end_row_height_override,
            start_row_height_override,
            is_continuation,
            start_cut,
            end_cut,
            is_block_split,
            start_cut_is_block,
            cell_spacing,
            col_count,
            row_count,
            table_x,
            table_y,
            &row_heights,
            &resolved_row_heights,
            straddle_page_bands,
            budget_row_height_0,
            pinned_end_row,
            &row_col_x,
            &header_rows,
            &render_rows,
            &render_row_y,
            &mut h_edges,
            &mut v_edges,
            &mut h_span_covered,
            &mut v_span_covered,
            measured_table,
            unwrapped_cell_ctx.as_ref().or(enclosing_cell_ctx),
            clamp_header_negative_para_offset,
            probe,
            center_pinned_single_cell,
            center_saved_spanning_cell,
            align_saved_opening_frame,
            end_row_owns_stored_frame,
            computed_fragment_frame,
            remaining_child_row,
            external_frame,
            original_restart_alignment_rows,
            empty_opening_continuation.and_then(|frame| frame.deferred_picture_band_height),
            fold_last_row,
            &mut fold_slack,
        );

        // [#6976] 접기 적용 — 자르는 양은 두 상한의 작은 쪽이다.
        //
        //   ① «마지막 줄의 저장 줄간격» — 한/글이 그리지 않는 띠. 선언 행 높이가 내용보다
        //      훨씬 큰 행이 내용 바닥까지 통째로 내려앉는 것을 막는다.
        //   ② «실제로 남은 여분» — 배치가 확정한 값(`fold_slack`). 행의 모든 칸이 내용과
        //      아래 여백을 지킨 채 내놓을 수 있는 최댓값이라 과다 절삭을 막는다.
        //
        // ①만 빼면 `table_giant_cell_overfill` 처럼 행 높이에 줄간격의 **일부만** 들어 있는
        // 조각에서 상자가 내용 아래로 내려간다. ②만 빼면 내용이 적은 선언 높이 행이 무너진다.
        if let Some(fold_row) = fold_last_row {
            let mut trail: f64 = 0.0;
            // 수용과 물리 높이가 함께 소유한 원본 병합 슬롯은 줄 뒤 여분이
            // 아니다. 마지막 paint 접기에서도 같은 컷의 소유 판정을 소비한다.
            // 실제 쪽 상한 초과분(cap_fold)은 아래에서 별도로 처리한다.
            let owns_closing_slot = is_block_split && {
                let (first, end) = rowspan_block_range(table, fold_row);
                table.cells.iter().any(|cell| {
                    let first_row = usize::from(cell.row);
                    first_row <= fold_row
                        && fold_row < first_row + usize::from(cell.row_span)
                        && block_cut_index(table, first, end, cell)
                            .and_then(|index| end_cut.get(index))
                            .is_some_and(|&end| {
                                let units = self.cell_units(cell, table, styles);
                                self.stored_reset_span_owns_closing_slot(table, cell, &units, end)
                            })
                })
            };
            let (su, eu) = (
                start_cut.first().copied().unwrap_or(0),
                end_cut.first().copied().unwrap_or(0),
            );
            if eu > 0 && !owns_closing_slot {
                for cell in table.cells.iter().filter(|c| c.row as usize == fold_row) {
                    let ranges = self.cell_line_ranges_from_cut(cell, table, styles, su, eu);
                    let Some(pi2) = ranges
                        .iter()
                        .enumerate()
                        .filter(|(_, &(a, b))| b > a)
                        .map(|(i, _)| i)
                        .next_back()
                    else {
                        continue;
                    };
                    let end = ranges[pi2].1;
                    let paragraph = &cell.paragraphs[pi2];
                    // 이어지는 빈 문단들을 가르는 컷은 마지막 빈 줄의 전진 거리까지
                    // 소유한다. 글자가 없다는 이유로 그 줄의 간격을 두 번 접지 않는다.
                    if paragraph.controls.is_empty()
                        && paragraph.text.trim().is_empty()
                        && cell.paragraphs.get(pi2 + 1).is_some_and(|next| {
                            next.controls.is_empty() && next.text.trim().is_empty()
                        })
                    {
                        continue;
                    }
                    if let Some(seg) = paragraph.line_segs.get(end.saturating_sub(1)) {
                        trail = trail.max(hwpunit_to_px(seg.line_spacing.max(0), self.dpi));
                    }
                }
            }
            // [#7095 확장] 쪽 상한 초과분. 정본은 `본문아래 − outMargin.bottom − 100HU` 에서
            // 조각 상자를 끊는다 — 그 형상 조건은 1×1 이 아니다. 정본 세 문서 10조각에서
            // 확인했다(양쪽 모두 괘선 병합으로 잰 값, 잔차 0.09~1.25px).
            //
            // ```text
            //   문서                          행×열   omB(HU)  본문아래  정본아래   잔차
            //   issue7336 p2·p5               16×1      283   1028.01  1022.99   1.25
            //   rowbreak-problem-pages p3·p4  25×7      141   1028.00  1026.03   0.09
            //   issue1853 … 6쪽                2×2      141   1020.48  1018.51   0.09
            // ```
            //
            // 내용이 상한보다 먼저 끝나는 조각(issue7336 p3·p4)은 이 값이 0 이라 접지 않는다.
            let cap_fold = page_cap_fold;
            // 두 사유(줄간격 · 쪽 상한) 중 **큰 쪽**만큼 접되, 실제로 남은 여분을 넘지 않는다.
            let fold = trail.max(cap_fold).min(fold_slack).max(0.0);
            if fold > 0.5 && partial_table_height > fold + 1.0 {
                for child in &mut table_node.children {
                    if let RenderNodeType::TableCell(meta) = &child.node_type {
                        if row_band::owns_fragment_bottom(
                            usize::from(meta.row),
                            usize::from(meta.row_span),
                            fold_row,
                        ) && child.bbox.height > fold + 1.0
                        {
                            child.bbox.height -= fold;
                        }
                    }
                }
                if let Some(last_edge) = grid_row_y.last_mut() {
                    *last_edge -= fold;
                }
                table_node.bbox.height -= fold;
                // [#6976 진단] 접은 조각과 두 상한. 동작 불변.
                if std::env::var("RHWP_DIAG_FOLD").is_ok() {
                    eprintln!(
                        "DIAG_FOLD pi={} rows={}..{} trail={:.2} slack={:.2} fold={:.2}",
                        para_index, start_row, end_row, trail, fold_slack, fold
                    );
                }
            }
        }

        if parent_owned {
            // cellzone·표 외곽 테두리 덮어쓰기를 비분할 표와 같게 적용한다. 아래의 조각 경계
            // 지우기보다 먼저 해야 열린 윗변·아랫변이 되살아나지 않는다. 그리드는 조각-지역
            // 행(`render_rows` 순서)이므로 칸·zone 행 주소를 그 공간으로 옮긴다.
            let fragment_zones = {
                // 원본 행 [row, end) 중 이 조각에 그려지는 첫·끝 조각-지역 행
                let local_rows = |row: usize, end: usize| {
                    let first = render_rows.iter().position(|&r| r >= row && r < end)?;
                    let last = render_rows.iter().rposition(|&r| r >= row && r < end)?;
                    Some((first, last))
                };
                let fragment_cells: Vec<Cell> = table
                    .cells
                    .iter()
                    .filter_map(|cell| {
                        let row = cell.row as usize;
                        let (first, last) = local_rows(row, row + (cell.row_span as usize).max(1))?;
                        Some(Cell {
                            row: first as u16,
                            row_span: (last + 1 - first) as u16,
                            col: cell.col,
                            col_span: cell.col_span,
                            border_fill_id: cell.border_fill_id,
                            ..Default::default()
                        })
                    })
                    .collect();
                let fragment_zones: Vec<_> = table
                    .zones
                    .iter()
                    .filter_map(|zone| {
                        // 끝 주소는 칸 주소라 병합 span 끝까지가 zone 이다 (#6619).
                        let end_cell = table
                            .cells
                            .iter()
                            .find(|c| c.row == zone.end_row && c.col == zone.end_col);
                        let (end_row, end_col) = end_cell.map_or(
                            (zone.end_row as usize + 1, zone.end_col as usize + 1),
                            |c| {
                                (
                                    c.row as usize + (c.row_span as usize).max(1),
                                    c.col as usize + (c.col_span as usize).max(1),
                                )
                            },
                        );
                        let (first, last) = local_rows(zone.start_row as usize, end_row)?;
                        let mut zone = zone.clone();
                        zone.start_row = first as u16;
                        zone.end_row = last as u16;
                        zone.end_col = end_col.saturating_sub(1) as u16;
                        Some(zone)
                    })
                    .collect();
                apply_table_border_overrides(
                    &mut h_edges,
                    &mut v_edges,
                    table.border_fill_id,
                    &fragment_zones,
                    &fragment_cells,
                    styles,
                );
                fragment_zones
            };

            // 별도 분할선이 꺼진 원본 표 프레임은 수집한 셀·구역 괘선을 쓴다.
            // 같은 표라도 열린 셀 변은 그대로 비고, 닫힌 변만 컷에서 이어진다.
            // 별도 분할선이 지정된 경우에는 아래에서 NONE을 포함해 덮어쓴다.
            let [keep_source_top, keep_source_bottom] = table_border_style
                .filter(|style| !style.break_cell_separate_line)
                .map_or([false; 2], |style| {
                    [2, 3].map(|side| style.borders[side].line_type != BorderLineType::None)
                });
            if is_continuation
                && !start_cut.is_empty()
                && header_rows.is_empty()
                && matches!(
                    table.common.text_wrap,
                    crate::model::shape::TextWrap::Square
                )
            {
                if let Some(first_edge) = h_edges.first_mut().filter(|_| !keep_source_top) {
                    // 부모의 내용 컷이 자식의 온전한 행 경계를 선택한 경우에는
                    // 새 물리 프레임의 윗변을 보존한다. 측정이 만든 같은
                    // CellUnit/자식 컷으로 글줄 안의 컷과 구분한다.
                    let nested_row_boundary = self.nested_row_cut_frame_columns(
                        table,
                        start_row,
                        start_cut,
                        start_cut_is_block,
                        styles,
                    );
                    for (edge, keep) in first_edge.iter_mut().zip(nested_row_boundary) {
                        if !keep {
                            *edge = None;
                        }
                    }
                }
                // 블록 커서에서 이미 소비한 행의 물리 높이는 0이다.
                // 내부 격자 경계도 조각 원점과 겹칠 수 있다. 새로 시작하는 원본 셀은 실제 경계를 유지하지만,
                // 유닛을 이미 소비한 셀에 새 상단 경계를 부여하지 않는다.
                if start_cut_is_block {
                    let (bs, be) = rowspan_block_range(table, start_row);
                    for (index, edge) in h_edges.iter_mut().enumerate().skip(1) {
                        if grid_row_y[index] != 0.0 {
                            break;
                        }
                        let Some(&row) = render_rows.get(index) else {
                            break;
                        };
                        let has_new_owner = table.cells.iter().any(|cell| {
                            cell.row as usize == row
                                && block_cut_index(table, bs, be, cell)
                                    .and_then(|ordinal| start_cut.get(ordinal))
                                    .is_none_or(|&cut| cut == 0)
                        });
                        if !has_new_owner {
                            edge.fill(None);
                        }
                    }
                }
            }

            // 원본 하단 프레임이 없는 Square 내부 컷은 완결한 자식 행의 변만 보존한다.
            if !is_last_part
                && !end_cut.is_empty()
                && !keep_source_bottom
                && table.layout_page_break() == crate::model::table::TablePageBreak::RowBreak
                && table.common.text_wrap == crate::model::shape::TextWrap::Square
            {
                if let Some(last_edge) = h_edges.last_mut() {
                    let nested_row_boundary = self.nested_row_cut_frame_columns(
                        table,
                        end_row.saturating_sub(1),
                        end_cut,
                        is_block_split,
                        styles,
                    );
                    for (edge, keep) in last_edge.iter_mut().zip(nested_row_boundary) {
                        if !keep {
                            *edge = None;
                        }
                    }
                }
            }

            // 셀·zone 기본선과 암묵적 wrap 정책 뒤에 명시적인 표 경계선을 적용한다.
            // 실제 끝 컷과 다음 시작 컷이 같은 선 종류를 소비한다.
            let automatic_break_edges = super::table_break_border::AutomaticBreakEdges {
                top_row: (is_continuation && !start_cut.is_empty() && header_rows.is_empty())
                    .then_some(start_row),
                bottom_row: (!is_last_part && !end_cut.is_empty())
                    .then_some(end_row.saturating_sub(1)),
            };
            if let Some(line) = super::table_break_border::separate_break_line(table, styles) {
                if automatic_break_edges.top_row.is_some() {
                    if let Some(edge) = h_edges.first_mut() {
                        super::table_break_border::replace_grid_edge(edge, line);
                    }
                }
                if automatic_break_edges.bottom_row.is_some() {
                    if let Some(edge) = h_edges.last_mut() {
                        super::table_break_border::replace_grid_edge(edge, line);
                    }
                }
            }

            // 복구한 Square 흐름의 마지막 줄은 최종 프레임 경계도 소유한다.
            // 쪽 나누기가 소비한 높이는 이 그리기 전용 확장과 구분한다.
            if self.profile.get().hwp5_stored_pagination_layout()
                && enclosing_cell_ctx.is_none()
                && is_continuation
                && end_cut.is_empty()
                && end_row >= row_count
                && !table.common.treat_as_char
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
            {
                // 끝 띠는 위에서 이미 접혔을 수 있으므로 수용한 현재 물리 상자에서 시작한다.
                // 접기 전 높이를 사용하면 복구한 줄이 없어도 버린 띠를 다시 되살린다.
                let mut frame_height = table_node.bbox.height;
                for child in &table_node.children {
                    let RenderNodeType::TableCell(meta) = &child.node_type else {
                        continue;
                    };
                    if !meta.clip
                        || !meta.page_fragment
                        || usize::from(meta.row) + usize::from(meta.row_span) != row_count
                    {
                        continue;
                    }
                    let Some(cell) = meta
                        .model_cell_index
                        .and_then(|idx| table.cells.get(idx as usize))
                    else {
                        continue;
                    };
                    let has_stored_wrap = cell.paragraphs.iter().enumerate().any(|(pi, para)| {
                        para.controls
                            .iter()
                            .enumerate()
                            .any(|(ci, _)| stored_square_picture_has_adjacent_text(cell, pi, ci))
                    });
                    if has_stored_wrap {
                        let body_bottom = col_area.y + col_area.height;
                        let recovered_bottom = (child.bbox.y + child.bbox.height).min(body_bottom);
                        frame_height = frame_height.max(recovered_bottom - table_y);
                    }
                }
                if let Some(last_edge) = grid_row_y.last_mut() {
                    *last_edge = frame_height;
                }
                table_node.bbox.height = frame_height;
            }

            // [#5877] `h_edges`/`v_edges`/`grid_row_y` 는 **조각-지역 행 인덱스**
            // (`render_rows` 순서)인데 `row_col_x` 는 **원본 행 전체**다. 테두리
            // 렌더러는 그 인덱스로 `row_col_x` 를 직접 참조하므로, 조각이 원본 행 18
            // 부터 시작해도 조각-지역 0·1 이 원본 행 0·1(전폭 단일 셀 제목 행 —
            // 행별 열 구획이 균등 보간된다)의 격자를 집는다. 그 결과 쪽을 넘어온
            // 조각 상단에만 표폭/열수 균등 간격의 유령 세로 괘선이 그려졌다
            // (2961515 150행×32열: 21.13px 간격, 셀 좌표는 정상).
            // 렌더 순서에 맞춰 조각용 격자를 만들어 넘긴다.
            let fragment_row_col_x: Vec<Vec<f64>> = render_rows
                .iter()
                .map(|&r| {
                    row_col_x
                        .get(r)
                        .or_else(|| row_col_x.last())
                        .cloned()
                        .unwrap_or_else(|| col_x.clone())
                })
                .collect();
            let fragment_row_col_x = if fragment_row_col_x.is_empty() {
                row_col_x.to_vec()
            } else {
                fragment_row_col_x
            };

            // 테두리와 배경은 반복 머리행과 접힌 마지막 행을 포함한 같은 조각을 쓴다.
            // 비분할 표와 같은 순서로 표 배경 위, 각 셀의 배경과 본문 아래에 놓는다.
            let zone_start = table_node.children.len();
            for zone in &fragment_zones {
                let row = usize::from(zone.start_row);
                let Some(columns) = fragment_row_col_x.get(row) else {
                    continue;
                };
                let Some(border_style) = zone
                    .border_fill_id
                    .checked_sub(1)
                    .and_then(|index| styles.border_styles.get(usize::from(index)))
                else {
                    continue;
                };
                let (Some(&left), Some(&right), Some(&top), Some(&bottom)) = (
                    columns.get(usize::from(zone.start_col)),
                    columns.get(usize::from(zone.end_col) + 1),
                    grid_row_y.get(row),
                    grid_row_y.get(usize::from(zone.end_row) + 1),
                ) else {
                    continue;
                };
                if right > left && bottom > top {
                    self.render_cell_background(
                        tree,
                        &mut table_node,
                        Some(border_style),
                        table_x + left,
                        table_y + top,
                        right - left,
                        bottom - top,
                        bin_data_content,
                    );
                }
            }
            let zone_count = table_node.children.len() - zone_start;
            table_node.children[zone_background_index..].rotate_right(zone_count);

            // 엣지 기반 테두리 렌더링
            let body_top_clip = (enclosing_cell_ctx.is_none()
                && self.is_body_flow_col_area(col_area)
                && (table_y - col_area.y).abs() <= 0.5)
                .then_some(col_area.y);
            if table.cell_spacing > 0 {
                let open_top_row = (is_continuation
                    && !start_cut.is_empty()
                    && header_rows.is_empty()
                    && matches!(
                        table.common.text_wrap,
                        crate::model::shape::TextWrap::Square
                    ))
                .then_some(start_row as u16);
                let borders = render_spaced_cell_borders(
                    tree,
                    table,
                    styles,
                    &table_node.children,
                    open_top_row,
                    automatic_break_edges,
                    self.show_transparent_borders.get(),
                );
                table_node.children.extend(borders);
                table_node
                    .children
                    .extend(super::table_layout::render_spaced_table_outer_frame(
                        tree,
                        table,
                        styles,
                        table_node.bbox,
                        open_top_row.is_some(),
                        automatic_break_edges,
                    ));
            } else {
                table_node.children.extend(render_edge_borders(
                    tree,
                    &h_edges,
                    &v_edges,
                    &fragment_row_col_x,
                    &grid_row_y,
                    table_x,
                    table_y,
                    body_top_clip,
                ));
                if self.show_transparent_borders.get() {
                    table_node.children.extend(render_transparent_borders(
                        tree,
                        &h_edges,
                        &v_edges,
                        &h_span_covered,
                        &v_span_covered,
                        &fragment_row_col_x,
                        &grid_row_y,
                        table_x,
                        table_y,
                    ));
                }
            }
        }

        // 부분 표의 셀은 조각 셀 반복이 끝난 뒤에 중첩 표 경계 노드를 받는다.
        // RowBreak 이어받기 뷰포트의 폭은 늘리지 않고 가로 클립 안에서 직계 중첩 표의 바깥 세로 테두리를
        // 보존한다(issue2007 2~3쪽).
        // [#6924] 이 조각이 어떤 글줄을 **소유**하는지는 컷 부기가 이미 안다
        // (`partial_table_page_contains_cell_position`). 그 판정을 clip 보정까지 날라
        // 소유하지 않는 줄만 지우게 한다 — 소유한 줄을 지우면 다시 그릴 조각이 없어
        // 문서에서 사라진다(148751598 1쪽 31자 · 148738070 1쪽 38자 · 156060125 6쪽).
        let owns_line = |cell_meta: &crate::renderer::render_tree::TableCellNode,
                         line: &crate::renderer::render_tree::TextLineNode|
         -> bool {
            let (Some(cell_idx), Some(para_index), Some(line_index)) =
                (cell_meta.model_cell_index, line.para_index, line.line_index)
            else {
                // 좌표를 모르면 판정하지 않는다 — 종전 계약(억제) 그대로 둔다.
                return false;
            };
            let Some(cell) = table.cells.get(cell_idx as usize) else {
                return false;
            };
            self.partial_table_page_contains_cell_position(
                table,
                cell,
                start_row,
                end_row,
                start_cut,
                end_cut,
                is_block_split,
                start_cut_is_block,
                Some((para_index, line_index as usize, true)),
                styles,
            )
        };
        // 아래 정리 단계가 글줄을 숨기기 전에 표시용 클립을 확보해야 한다.
        // 이미 visible=false가 된 줄을 나중에 클립만 넓혀 복구할 수는 없다.
        let owned_line_flow_bottoms =
            expand_fragment_cell_clip_for_owned_bottom_lines(&mut table_node, &owns_line);
        // 한컴은 저장된 행 경계에서 나눈 자식 표를 물리 부모 칸 안에서 그린다.
        // 첫 조각을 직접 이은 칸도 같은 가로 경계를 사용한다.
        let opening_cut = if is_continuation { start_cut } else { end_cut };
        let keep_parent_cell_clip = self
            .stored_wrapper_opening_frame(table, &[], opening_cut, styles)
            .is_some_and(|frame| frame.whole_rows);
        extend_completed_nested_table_border_clips(
            tree,
            &mut table_node,
            keep_parent_cell_clip,
            self.profile.get().hwp5_stored_pagination_layout()
                || self.profile.get().hwp5_origin_hwpx(),
            self.profile.get().hwpx_container(),
            &super::table_layout::tables_with_ladder_reserved_nested_overflow(table),
            // 상한은 **용지**다 — 한글은 본문 밖·용지 안에 그린다(3194097: 본문 우단
            // 720.0, 그림 749.4, 용지 793.7). 본문으로 잡으면 이 축이 통째로 닫힌다.
            self.current_paper_width.get(),
        );

        // [Task #1860/#3820] 노드-자식 포섭 불변: 분할 표 조각의 셀 내 절대위치 shape
        // (as-char 텍스트박스/그림 등)가 유닛 기반 셀 높이를 초과해 그려지면 표 노드
        // bbox 가 자식을 clip 한다(page17 pi=28 텍스트박스 하단 잘림). 렌더 완료 후 모든
        // **가시** 자손의 최하단을 구해 표 노드 높이를 그만큼 확장한다(확장만, 축소 없음).
        //
        // 단, RowBreak 조각의 `TableCell { clip: true }` 아래 일반 흐름 자손은 그 물리
        // cell viewport 밖에서 다음/이전 쪽의 흐름을 보유할 수 있다. 그 invisible tail까지
        // Table bbox에 포함하면 body clip도 수천 px로 확대되어 Canvas/WASM replay가
        // 현재 쪽 밖의 내용을 paint 후보로 보게 된다(42065 p8 이후). 반면 직접 배치된
        // 도형은 clip cell의 현재 쪽 표시물일 수 있으므로, **현재 column body 안에서 끝나는
        // 경우에만** 그 도형 subtree를 계속 포함한다. 이 경계는 p17의 textbox-backed
        // rectangle은 보존하면서, 다른 문서의 다음 쪽 밖 도형을 table/body clip으로
        // 역류시키지 않는다.
        if external_frame.is_none() || !parent_owned {
            let physical_page_bottom = col_area.y + col_area.height;
            let logical_table_bottom = table_node.bbox.y + table_node.bbox.height;
            let terminal_long_child_clip_only = is_continuation
                && end_row >= table.row_count as usize
                && end_cut.is_empty()
                && native_terminal_child_host_line_spacing(
                    self.profile.get().hwp5_stored_pagination_layout(),
                    self.render_normalization
                        .borrow()
                        .table_text_reflowed(table),
                    table,
                    self.dpi,
                ) > 0.5;
            fn descendant_bottom(
                node: &RenderNode,
                physical_page_bottom: f64,
                logical_table_bottom: f64,
                terminal_long_child_clip_only: bool,
                owned_line_flow_bottoms: &FragmentCellFlowBottoms,
            ) -> f64 {
                let clipped_cell = matches!(
                    node.node_type,
                    RenderNodeType::TableCell(TableCellNode { clip: true, .. })
                );
                // 마지막 셀은 자식 표의 하단 획을 보존하려고 그리기 클립을 넓힐 수 있다.
                // 이 클립은 부모 행의 새 흐름이 아니다. 잘린 셀은 논리 RowBreak 하단에서 시작하고,
                // 이 쪽에서 끝나는 것으로 확인된 직계 그리기 개체만 바깥 표 상자를 확장할 수 있다.
                let flow_bottom = owned_line_flow_bottoms
                    .get(&node.id)
                    .copied()
                    .unwrap_or(node.bbox.y + node.bbox.height);
                let mut b = if clipped_cell && terminal_long_child_clip_only {
                    flow_bottom.min(logical_table_bottom)
                } else {
                    flow_bottom
                };
                if clipped_cell {
                    for child in &node.children {
                        let is_direct_drawing = matches!(
                            child.node_type,
                            RenderNodeType::Rectangle(_)
                                | RenderNodeType::Ellipse(_)
                                | RenderNodeType::Path(_)
                                | RenderNodeType::Image(_)
                                | RenderNodeType::Group(_)
                                | RenderNodeType::TextBox
                                | RenderNodeType::Equation(_)
                                | RenderNodeType::FormObject(_)
                                | RenderNodeType::Placeholder(_)
                                | RenderNodeType::RawSvg(_)
                        );
                        if is_direct_drawing {
                            let drawing_bottom = descendant_bottom(
                                child,
                                physical_page_bottom,
                                logical_table_bottom,
                                terminal_long_child_clip_only,
                                owned_line_flow_bottoms,
                            );
                            if drawing_bottom <= physical_page_bottom + 0.5 {
                                b = b.max(drawing_bottom);
                            }
                        }
                    }
                    return b;
                }
                for c in &node.children {
                    b = b.max(descendant_bottom(
                        c,
                        physical_page_bottom,
                        logical_table_bottom,
                        terminal_long_child_clip_only,
                        owned_line_flow_bottoms,
                    ));
                }
                b
            }
            // 완결된 중첩 표는 전체 배치와 같은 논리 프레임을 사용한다.
            // 실제 분할 조각과 루트 표의 paint 상자는 바깥 반 획도 보존한다.
            let complete_nested_frame = enclosing_cell_ctx.is_some()
                && start_row == 0
                && end_row == usize::from(table.row_count)
                && start_cut.iter().all(|&unit| unit == 0)
                && end_cut.is_empty()
                && !is_block_split
                && !start_cut_is_block;
            let content_bottom = table_node
                .children
                .iter()
                .map(|child| {
                    if complete_nested_frame {
                        if let RenderNodeType::Line(line) = &child.node_type {
                            return line.y1.max(line.y2);
                        }
                    }
                    descendant_bottom(
                        child,
                        physical_page_bottom,
                        logical_table_bottom,
                        terminal_long_child_clip_only,
                        &owned_line_flow_bottoms,
                    )
                })
                .fold(table_node.bbox.y + table_node.bbox.height, f64::max);
            let grown = content_bottom - table_node.bbox.y;
            if grown > table_node.bbox.height {
                table_node.bbox.height = grown;
            }
        }

        tree.order_cell_overlay_nodes(&mut table_node);
        col_node.children.push(table_node);

        // ── 캡션 렌더링 ──
        // cell_index = 65534: 캡션 식별 센티널 (셀 0과 구분)
        let cap_cell_ctx = Some(if let Some(context) = enclosing_cell_ctx {
            let mut context = context.clone();
            if let Some(last) = context.path.last_mut() {
                last.cell_index = 65534;
                last.cell_para_index = 0;
                last.text_direction = 0;
            }
            context
        } else {
            CellContext {
                in_textbox: false,
                parent_para_index: para_index,
                path: vec![CellPathEntry {
                    control_index,
                    cell_index: 65534,
                    cell_para_index: 0,
                    text_direction: 0,
                }],
            }
        });
        if render_top_caption {
            if let Some(ref caption) = table.caption {
                self.layout_caption(
                    tree,
                    col_node,
                    caption,
                    styles,
                    col_area,
                    table_x,
                    table_width,
                    y_start,
                    bin_data_content,
                    cap_cell_ctx.clone(),
                    CaptionOwner::new(
                        Some(section_index),
                        Some(node_para_index),
                        Some(node_control_index),
                        CaptionControlKind::Table,
                    ),
                );
            }
        }
        if render_bottom_caption {
            if let Some(ref caption) = table.caption {
                // 아래 캡션은 통째 표와 같이 표 아래 + 캡션 간격에 놓는다. 호스트 줄간격은 캡션
                // 뒤 흐름 끝(`caption_total`)에만 속한다(1613000 128쪽 [표 12]: 한/글 2020 은 표
                // 아래 349 → 캡션 줄 위 12px, 통째 표 120·121쪽과 같은 간격).
                let caption_y = table_y + partial_table_height + caption_spacing;
                self.layout_caption(
                    tree,
                    col_node,
                    caption,
                    styles,
                    col_area,
                    table_x,
                    table_width,
                    caption_y,
                    bin_data_content,
                    cap_cell_ctx.clone(),
                    CaptionOwner::new(
                        Some(section_index),
                        Some(node_para_index),
                        Some(node_control_index),
                        CaptionControlKind::Table,
                    ),
                );
            }
        }
        if render_lr_caption {
            if let Some(ref caption) = table.caption {
                use crate::model::shape::CaptionVertAlign;
                let cap_x = if is_left_cap {
                    table_x - cap_width_px - caption_spacing
                } else {
                    table_x + table_width + caption_spacing
                };
                let cap_y = match caption.vert_align {
                    CaptionVertAlign::Top => table_y,
                    CaptionVertAlign::Center => {
                        table_y + (partial_table_height - caption_height).max(0.0) / 2.0
                    }
                    CaptionVertAlign::Bottom => {
                        table_y + (partial_table_height - caption_height).max(0.0)
                    }
                };
                self.layout_caption(
                    tree,
                    col_node,
                    caption,
                    styles,
                    col_area,
                    cap_x,
                    cap_width_px,
                    cap_y,
                    bin_data_content,
                    cap_cell_ctx.clone(),
                    CaptionOwner::new(
                        Some(section_index),
                        Some(node_para_index),
                        Some(node_control_index),
                        CaptionControlKind::Table,
                    ),
                );
            }
        }

        let caption_total = if render_top_caption {
            caption_height
                + if caption_height > 0.0 {
                    caption_spacing
                } else {
                    0.0
                }
        } else if render_bottom_caption {
            caption_height
                + host_line_spacing
                + if caption_height > 0.0 {
                    caption_spacing
                } else {
                    0.0
                }
        } else {
            // Left/Right 캡션은 표 높이에 영향 없음
            0.0
        };
        // [#3637 진단] 조각 렌더 높이 vs 페이지네이터 컷 예산. 동작 불변.
        // TABLE_SPLIT_RESULT 의 consumed 와 짝지어 보면 두 공간의 발산이 보인다.
        if std::env::var("RHWP_DIAG_FRAG").is_ok() {
            eprintln!(
                "DIAG_FRAG pi={} ci={} rows={}..{} cont={} blk={} start_cut={:?} end_cut={:?} y_start={:.1} tbl_h={:.1} logical_delta={:.1} cap={:.1}",
                para_index,
                control_index,
                start_row,
                end_row,
                is_continuation,
                is_block_split,
                start_cut,
                end_cut,
                y_start,
                partial_table_height,
                stored_reset_logical_height_delta,
                caption_total,
            );
        }
        // 후속 흐름을 이동하거나 PageItem 소유를 바꾸지 않는다. Stage 120은 그리는 프레임과 클립만 바꾼다.
        // 쪽 나누기는 원래 구성한 컷 높이를 소비했다.
        let caption_outer_bottom =
            if empty_opening_continuation.is_some() && end_row >= row_count && end_cut.is_empty() {
                hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi)
            } else if rowbreak_reopens_outer_top && end_row >= row_count && end_cut.is_empty() {
                crate::renderer::float_placement::column_rowbreak_caption_outer_spacing_px(
                    rowbreak_reopens_outer_top,
                    &paragraphs[para_index],
                    outer_table,
                    self.dpi,
                )
            } else {
                0.0
            };
        y_start
            + external_reserved_height.unwrap_or(partial_table_height)
            + stored_reset_logical_height_delta
            + caption_total
            + caption_outer_bottom
            + crate::renderer::float_placement::column_rowbreak_grid_bottom_margin_px(
                rowbreak_reopens_outer_top,
                outer_table,
                is_continuation,
                end_cut.is_empty() || is_block_split || start_cut_is_block,
                end_row < row_count || !end_cut.is_empty(),
                self.dpi,
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        cell_content_bottom, expand_cell_clip_to_new_source_bounded_children,
        expand_terminal_cell_clip_to_nested_table_descendants, fragment_vpos_origin,
    };
    use crate::model::paragraph::{LineSeg, Paragraph};
    use crate::model::table::Cell;
    use crate::renderer::render_tree::{
        BoundingBox, LineNode, RenderNode, RenderNodeType, TableCellNode, TableNode,
    };

    fn paragraph_with_vpos(vposes: &[i32]) -> Paragraph {
        Paragraph {
            line_segs: vposes
                .iter()
                .map(|&vertical_pos| LineSeg {
                    vertical_pos,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn split_cell_fragment_origin_uses_first_visible_line_not_paragraph_start() {
        let cell = Cell {
            paragraphs: vec![paragraph_with_vpos(&[4_000, 5_000, 6_000])],
            ..Default::default()
        };

        assert_eq!(
            fragment_vpos_origin(&cell, Some(&[(1, 3)])),
            5_000,
            "문단 중간에서 시작한 조각은 첫 줄 vpos를 다시 쓰면 안 된다"
        );
    }

    #[test]
    fn split_cell_snap_cap_uses_physical_content_bottom_not_valign_start() {
        // Center/Bottom valign의 text_y_start에는 이미 offset이 들어 있다. 물리 셀
        // 하단은 어떤 valign이든 cell_y + cell_h - pad_bottom으로 고정된다.
        assert_eq!(cell_content_bottom(100.0, 80.0, 7.0), 173.0);
    }

    fn clipped_cell_with_overflowing_nested_table() -> RenderNode {
        let mut cell = RenderNode::new(
            1,
            RenderNodeType::TableCell(TableCellNode {
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                border_fill_id: 0,
                text_direction: 0,
                clip: true,
                closed_reflow_frame: false,
                page_fragment: false,
                model_cell_index: Some(0),
                model_para_range: None,
            }),
            BoundingBox::new(10.0, 20.0, 100.0, 80.0),
        );
        let mut table = RenderNode::new(
            2,
            RenderNodeType::Table(TableNode {
                row_count: 1,
                col_count: 1,
                border_fill_id: 0,
                section_index: None,
                para_index: None,
                control_index: None,
                cell_context: None,
            }),
            BoundingBox::new(15.0, 25.0, 90.0, 80.0),
        );
        table.children.push(RenderNode::new(
            3,
            RenderNodeType::Line(LineNode::new(15.0, 104.0, 105.0, 104.0, Default::default())),
            BoundingBox::new(15.0, 104.0, 90.0, 2.0),
        ));
        cell.children.push(table);
        cell
    }

    #[test]
    fn issue_4159_terminal_cell_clip_contains_nested_table_stroke() {
        let mut cell = clipped_cell_with_overflowing_nested_table();
        expand_terminal_cell_clip_to_nested_table_descendants(&mut cell, true);
        assert_eq!(cell.bbox.height, 86.0);
    }

    #[test]
    fn issue_4159_nonterminal_cell_clip_does_not_expose_nested_tail() {
        let mut cell = clipped_cell_with_overflowing_nested_table();
        expand_terminal_cell_clip_to_nested_table_descendants(&mut cell, false);
        assert_eq!(cell.bbox.height, 80.0);
    }

    #[test]
    fn issue_2007_recursive_cut_clip_only_contains_new_source_bounded_child() {
        let mut cell = clipped_cell_with_overflowing_nested_table();
        let first_new_child = cell.children.len();
        cell.children.push(RenderNode::new(
            4,
            RenderNodeType::Table(TableNode {
                row_count: 1,
                col_count: 1,
                border_fill_id: 0,
                section_index: None,
                para_index: None,
                control_index: None,
                cell_context: None,
            }),
            BoundingBox::new(15.0, 25.0, 90.0, 78.0),
        ));

        expand_cell_clip_to_new_source_bounded_children(&mut cell, first_new_child);

        assert_eq!(cell.bbox.height, 83.0);
    }
}
