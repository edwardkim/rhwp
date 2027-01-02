//! 소유 문단 안의 컨트롤 배치 경로 조정.
//!
//! 저장 TAC 줄의 수용·계산은 stored_tac, 확정 좌표와 흐름 반영은 state가 소유한다.
//! 일반 TAC의 배치 전 판단은 tac_fit, 공유 판별은 tac_flow가 소유한다.
//! 컨트롤 순서와 첫/마지막 표 선택은 order가 소유한다.
//! 같은 문단의 형제 표 이월 판별·후보 선택·flush 시점 조회는 deferred가 소유한다.
//! 지연 큐 순회는 이 모듈이, 큐·vpos 상태 반영은 state가 소유한다.
//! 빈 호스트 float lane 조회는 empty_float가, 확정 예약은 state가 소유한다.
//! 표 문단의 그림·도형·수식 흐름 조회는 shape_flow가 소유하고 이 모듈이 배치를 조정한다.
//! 배치 후 TAC 높이 보정은 tac_reconcile 조회와 state 확정을 이 모듈에서 조정한다.
//! 데코레이션 host 텍스트의 항목/전진량은 decoration_host가 조회하고 state가 확정한다.
//! 표 진입의 저장 줄 이월·데코레이션 선택은 table_entry가 조회하고 이 모듈이 순서를 조정한다.
//! 장식 표의 컷/예약량은 decoration_table이 조회하고 이 모듈이 발행·포맷·확정을 조정한다.
//! 일반/TAC 표의 포맷·배치 선택과 후행 표 지연 등록은 flow_table이 조정한다.
//! 표 소유 문단 전체의 진입·컨트롤 순회·후처리는 paragraph_flow가 연결한다.
//! 개별 지연 표의 재조회·포맷·배치는 deferred_placement가 조정한다.
//! 표 없는 host 밴드 준비는 host_wrap의 조회와 state 적용을 순서대로 연결한다.
//! 후속 문단의 저장 어울림 매칭·그림 anchor 조회는 wrap_match가 소유한다.
//! 표 옆 문단의 흡수 기록·저장 끝점 조회는 wrap_absorption이, 적용은 state가 소유한다.
//! 전폭 꼬리와 매칭 실패의 저장 쪽 경계는 wrap_tail이 조회한다.
//! 후속 문단의 매칭·흡수·꼬리 배치 연결 순서는 wrap_flow가 조정한다.
//! 다음 쪽 Square 그림 후보와 저장 밴드 소유 문단 조회는 deferred_picture가 담당한다.
//! 표 포맷/분할 본체와 나머지 float 경로는 상위 구현에 남아 있다.

mod composed_tail;
pub(super) mod decoration_host;
pub(super) mod decoration_table;
pub(super) mod deferred;
pub(super) mod deferred_picture;
pub(super) mod deferred_placement;
pub(super) mod empty_float;
pub(super) mod flow_table;
pub(super) mod host_wrap;
pub(super) mod mixed_host_line;
pub(super) mod order;
pub(super) mod overlay_blank_run;
pub(super) mod paragraph_flow;
pub(super) mod physical_tac;
pub(super) mod shape_flow;
mod square_host_frame;
pub(super) mod stored_tac;
pub(super) mod table_entry;
pub(super) mod tac_fit;
pub(super) mod tac_flow;
pub(super) mod tac_reconcile;
pub(super) mod wrap_absorption;
pub(super) mod wrap_flow;
pub(super) mod wrap_match;
pub(super) mod wrap_tail;

use super::paragraph::metrics::FormattedParagraph;
use super::{FormattedTable, TypesetState};
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::table::Table;
use crate::renderer::composer::ComposedParagraph;
use crate::renderer::float_placement::FloatLaneSet;
use crate::renderer::height_measurer::MeasuredTable;
use crate::renderer::hwpunit_to_px;
use crate::renderer::layout::TacNextLineShapeOrigin;
use crate::renderer::style_resolver::ResolvedStyleSet;

/// 저장 밴드 적용 → 자기 anchor 등록 → 비활성 상태의 유도 lane 준비.
pub(super) fn prepare_no_table_host_wrap(
    st: &mut TypesetState,
    page_def: &crate::model::page::PageDef,
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    para_idx: usize,
    has_table: bool,
) {
    if !has_table {
        if let Some(band) = host_wrap::stored_candidate(para) {
            let col_w_hu = st.host_wrap_column_width_hu();
            if host_wrap::can_arm(band, col_w_hu) {
                st.arm_stored_host_wrap(para_idx, band);
                if let Some(anchor) = host_wrap::host_anchor(para, page_def, para_idx, band) {
                    st.register_host_wrap_anchor(para_idx, anchor);
                }
            }
        }
    }

    // [#6175] 저장 밴드를 적용하지 못했고 기존 밴드도 없을 때만 자기 기하로 유도한다.
    // 저장 cs/sw와 달리 any_seg를 켜지 않으며, 그룹 개체도 기존 helper가 판별한다.
    // 글자처럼 취급한 표는 host 줄 흐름 안의 내용이라 어울림 개체의 레인을 바꾸지 않는다
    // (1054_산업활동동향 6쪽: 제목 TAC 표와 어울림 OLE 차트가 한 host). 자리차지·어울림
    // 표가 있는 host 는 표 흐름이 밴드를 소유한다.
    let only_inline_tables = para
        .controls
        .iter()
        .all(|control| !matches!(control, Control::Table(table) if !table.common.treat_as_char));
    if (!has_table || only_inline_tables) && st.host_wrap_needs_derived_lane() {
        let col_w_hu = st.host_wrap_column_width_hu();
        if let Some(lane) = super::square_float_left_lane_width(para, next_para, col_w_hu) {
            st.arm_derived_host_wrap(para_idx, lane);
        }
    }
}

/// Shape 발행 → 포맷 → 컷 조회/진단 → 대기열·앵커 확정 순서를 보존한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_decoration_table(
    st: &mut TypesetState,
    para_idx: usize,
    ctrl_idx: usize,
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
    paragraphs: &[Paragraph],
    dpi: f64,
    anchor_origin: Option<f64>,
    format: impl FnOnce(bool) -> FormattedTable,
    engine: &super::TypesetEngine,
    styles: &ResolvedStyleSet,
) {
    match place_decoration_table_with_storage(
        st,
        para_idx,
        ctrl_idx,
        para,
        table,
        next_para,
        paragraphs,
        dpi,
        anchor_origin,
        |top| Ok(format(top)),
        engine,
        styles,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn place_decoration_table_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    ctrl_idx: usize,
    para: &Paragraph,
    table: &Table,
    next_para: Option<&Paragraph>,
    paragraphs: &[Paragraph],
    dpi: f64,
    anchor_origin: Option<f64>,
    format: impl FnOnce(bool) -> Result<FormattedTable, S::Error>,
    engine: &super::TypesetEngine,
    styles: &ResolvedStyleSet,
    storage: &S,
) -> Result<(), S::Error> {
    if anchor_origin.is_none()
        && !st.profile.session_edited()
        && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        && st.col_count == 1
        && st.current_zone_y_offset.abs() < f64::EPSILON
        && st.current_items.iter().skip(1).all(|item| {
            matches!(item, crate::renderer::pagination::PageItem::FullParagraph { para_index }
                if st.hidden_empty_paras.contains(para_index))
        })
    {
        let anchor = st.current_items.first().and_then(|item| match item {
            crate::renderer::pagination::PageItem::PartialTable {
                para_index,
                is_continuation: true,
                ..
            } => Some(*para_index),
            _ => None,
        });
        let placement = anchor.and_then(|anchor| {
            crate::renderer::float_placement::ParagraphFloatPlacement::from_stored_overlay_guide_chain(
                paragraphs, anchor, para_idx, st.current_height,
                st.layout.body_area.height, styles, dpi,
            )
        });
        if let Some(placement) = placement {
            st.align_flow_to(placement.anchor_y);
            let base = para.line_segs.first().map(|line| {
                line.vertical_pos - crate::renderer::px_to_hwpunit(placement.anchor_y, dpi)
            });
            st.record_vpos_lazy_origin(base);
            st.record_paragraph_float_placement_with_storage(
                (para_idx, ctrl_idx),
                placement,
                storage,
            )?;
        }
    }
    // 저장 줄이 바로 다음 쪽에서 재시작하고 분할 금지인 부동 표가 새 쪽에
    // 온전히 들어가면, 현재 앵커의 장식으로 잘라 그리지 않고 표 전체를 넘긴다.
    let origin = anchor_origin.unwrap_or_else(|| st.decoration_table_flow_height());
    let ft = format(origin < 1.0)?;
    if decoration_table::whole_overlay_moves_to_next_page(
        para,
        table,
        &ft,
        next_para,
        origin,
        st.base_available_height(),
        st.profile,
        dpi,
    ) {
        let offset = crate::renderer::hwpunit_to_px(
            crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset),
            dpi,
        );
        st.defer_stored_frame_with_storage(
            super::DeferredStoredFrameControl {
                target_page: None,
                kind: super::DeferredStoredFrameKind::AbsoluteShape,
                para_index: para_idx,
                control_index: ctrl_idx,
                placement: crate::renderer::float_placement::ParagraphFloatPlacement {
                    flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
                    anchor_y: -offset,
                    stored_host_origin: Some(0.0),
                    stored_successor_line_origin: None,
                    table_left: None,
                    table_top: crate::renderer::hwpunit_to_px(
                        i32::from(table.outer_margin_top),
                        dpi,
                    ),
                    occupied_bottom: 0.0,
                },
                following_body_para_index: None,
            },
            storage,
        )?;
        st.finish_decoration_table_with_storage(para_idx, ctrl_idx, None, storage)?;
        return Ok(());
    }
    st.emit_decoration_table_with_storage(para_idx, ctrl_idx, storage)?;
    // [#4568] 현재 쪽을 넘는 잔여 행만 다음 쪽 대기열에 남긴다.
    // 앵커/가용 영역 조회에는 위에서 확정한 동일 표 포맷을 쓴다.
    let continuation = decoration_table::continuation(
        para,
        table,
        next_para,
        &ft,
        origin,
        dpi,
        || st.base_available_height(),
        |row, available| {
            decoration_table::whole_row_fits_query(engine, st, table, &ft, styles, row, available)
        },
        |row, available| {
            decoration_table::partial_row_query(engine, st, table, &ft, styles, row, available)
        },
        |next, available| {
            decoration_table::closing_whole_row_query(engine, st, table, &ft, next, available)
        },
    );
    if let Some(ref continuation) = continuation {
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            eprintln!(
                "OVERLAY_CONT: pi={} ci={} start_row={} remaining={:.1} reserve={:.1} room={:.1}",
                para_idx,
                ctrl_idx,
                continuation.first_unfit,
                continuation.remaining_px,
                continuation.reserve_px,
                continuation.room,
            );
        }
    }
    st.finish_decoration_table_with_storage(para_idx, ctrl_idx, continuation, storage)?;

    Ok(())
}

/// 저장 줄 경계의 이월을 먼저 적용한 뒤, 갱신된 단 상태로 장식 표 경로를 선택한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_table_control(
    st: &mut TypesetState,
    para: &Paragraph,
    table: &Table,
    para_idx: usize,
    ctrl_idx: usize,
    order_pos: usize,
    next_para: Option<&Paragraph>,
    following: &[Paragraph],
    measured_tables: &[MeasuredTable],
    has_tac: bool,
    host_col_w: f64,
    spacing_before: f64,
    dpi: f64,
    original_hwpx: impl FnOnce() -> bool,
) -> bool {
    match prepare_table_control_with_storage(
        st,
        para,
        table,
        para_idx,
        ctrl_idx,
        order_pos,
        next_para,
        following,
        measured_tables,
        has_tac,
        host_col_w,
        spacing_before,
        dpi,
        original_hwpx,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn prepare_table_control_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para: &Paragraph,
    table: &Table,
    para_idx: usize,
    ctrl_idx: usize,
    order_pos: usize,
    next_para: Option<&Paragraph>,
    following: &[Paragraph],
    measured_tables: &[MeasuredTable],
    has_tac: bool,
    host_col_w: f64,
    spacing_before: f64,
    dpi: f64,
    original_hwpx: impl FnOnce() -> bool,
    storage: &S,
) -> Result<bool, S::Error> {
    let page = st.table_control_page();
    let follows_tac_frame = !page.profile.session_edited()
        && (page.profile.hwpx_stored_layout() || page.profile.hwp5_stored_pagination_layout())
        && crate::renderer::stored_control_frame::following_first_tac_frame(
            para,
            (st.base_available_height() * 7200.0 / dpi).round() as i32,
        )
        .is_some_and(|frame| {
            crate::renderer::layout::control_line_seg_index(para, ctrl_idx) == Some(frame.line)
                && st.coanchored_table_page().1.iter().any(|item| {
                    use crate::renderer::pagination::PageItem;
                    matches!(item,
                        PageItem::Table { para_index, control_index }
                        | PageItem::PartialTable { para_index, control_index, .. }
                        | PageItem::Shape { para_index, control_index }
                        if *para_index == para_idx && *control_index == frame.before_control)
                })
        });
    // 앞 줄 개체가 현재 쪽에 남아 있을 때만 경계를 건넌다. 새 줄 형제는 다시 넘기지 않는다.
    if follows_tac_frame {
        st.advance_column_or_new_page_with_storage(storage)?;
    }
    let stored_owner = super::stored_control_only_reset_host(para, page.profile)
        && table.common.treat_as_char
        && crate::renderer::layout::control_line_seg_index(para, ctrl_idx).is_some();
    let needs_advance = if stored_owner {
        let next_page = if para.stored_flow_shifted {
            // 밀린 문단의 표 줄은 앞 줄 아래 남은 자리에 들어가지 않을 때 다음 쪽에서 시작한다.
            // 첫 줄을 이룬 그림·도형의 높이는 이때까지 흐름에 더해지지 않았다.
            crate::renderer::layout::control_line_seg_index(para, ctrl_idx)
                .and_then(|line| para.line_segs.get(line).map(|seg| (line, seg)))
                .is_some_and(|(line, seg)| {
                    let above = (0..ctrl_idx)
                        .filter(|_| line == 1)
                        .find_map(|index| shape_flow::own_first_line_height_px(para, index, dpi))
                        .unwrap_or(0.0);
                    let height = crate::renderer::hwpunit_to_px(seg.line_height, dpi);
                    st.table_host_shape_page().current_height + above + height
                        > st.available_height() + 0.5
                })
        } else {
            shape_flow::anchor_line_rewinds_to_next_page(para, ctrl_idx)
        };
        next_page
            && shape_flow::page_still_holds_lines_before_anchor(
                para_idx,
                para,
                ctrl_idx,
                &st.current_items,
            )
    } else {
        // 앞 글줄이 아직 놓이지 않았으면 쪽은 그 줄을 앞 쪽에 둔 뒤 표 배치가 넘긴다.
        !super::stored_table_stack_prefix_pending(st, para, para_idx, ctrl_idx, dpi)
            && table_entry::needs_stored_line_advance(
                para,
                table,
                order_pos,
                st.table_control_page().has_items,
                dpi,
            )
            && !super::stored_terminal_tac_reset_prefix(
                // 문서 #727 3쪽: 앞줄이 이 쪽 저장 위치에 그대로 놓이면 표 배치가 앞줄을 먼저
                // 소비한 뒤 넘긴다. 여기서 먼저 넘기면 앞줄이 소유한 꼬리말과 새 쪽 번호까지
                // 다음 쪽부터 적용된다.
                para,
                1,
                st.profile,
                st.current_height,
                st.vpos_page_base.or(st.vpos_lazy_base),
                st.vpos_col_anchor,
                spacing_before,
                dpi,
            )
    };
    let composed_row_moves = !needs_advance
        && shape_flow::page_still_holds_lines_before_anchor(
            para_idx,
            para,
            ctrl_idx,
            &st.current_items,
        )
        && table_entry::composed_row_exceeds_page(
            para,
            ctrl_idx,
            st.tac_height_page().current_height,
            st.base_available_height(),
            dpi,
        );
    if needs_advance || composed_row_moves {
        st.advance_column_or_new_page_with_storage(storage)?;
    }
    let frame = st.inline_flow_input(0.0, false);
    Ok(table_entry::uses_decoration_placement(
        para,
        table,
        para_idx,
        ctrl_idx,
        next_para,
        measured_tables,
        st.table_control_page().col_count,
        has_tac,
        host_col_w,
        *frame.body,
        frame.page_height,
        dpi,
        st.decoration_table_flow_height(),
        following,
        || st.base_available_height(),
        original_hwpx,
    ))
}

/// 모든 컨트롤 앵커 확정 뒤, TAC 높이 정산 전에 host 텍스트를 한 번 반영한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_decoration_host_text(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    fmt: &FormattedParagraph,
    decoration_host_text_pending: bool,
    flow_table_owns_host_text: bool,
    styles: &ResolvedStyleSet,
    dpi: f64,
    stored_layout: impl FnOnce() -> bool,
) {
    match place_decoration_host_text_with_storage(
        st,
        para_idx,
        para,
        next_para,
        fmt,
        decoration_host_text_pending,
        flow_table_owns_host_text,
        styles,
        dpi,
        stored_layout,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn place_decoration_host_text_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    fmt: &FormattedParagraph,
    decoration_host_text_pending: bool,
    flow_table_owns_host_text: bool,
    styles: &ResolvedStyleSet,
    dpi: f64,
    stored_layout: impl FnOnce() -> bool,
    storage: &S,
) -> Result<(), S::Error> {
    let _: () = if let Some(fragment) = decoration_host::plan(
        para_idx,
        para,
        next_para,
        fmt,
        decoration_host_text_pending,
        flow_table_owns_host_text,
        styles,
        dpi,
        stored_layout,
    ) {
        st.commit_decoration_host_text_with_storage(fragment, storage)?;
    };
    Ok(())
}

/// 재조판한 개체 줄 가운데 표 줄이 앞 줄을 앞쪽에 두고 새 쪽에서 시작했는가.
pub(super) fn composed_table_row_opened_page(
    para_idx: usize,
    para: &Paragraph,
    row: usize,
    items: &[crate::renderer::pagination::PageItem],
) -> bool {
    row < para.line_segs.len()
        && table_entry::composed_object_rows_before(para, row)
        && !shape_flow::page_holds_line_before(para_idx, para, row, items)
}

/// TAC 높이 조회 → 누락 표시/진단/무효화 → 앵커·상한 확정 순서를 보존한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn reconcile_tac_height(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    next_para: Option<&Paragraph>,
    fmt: &FormattedParagraph,
    styles: &ResolvedStyleSet,
    measured_tables: &[MeasuredTable],
    tac_count: usize,
    height_before: f64,
    measured_tac_floor: Option<f64>,
    flow: tac_flow::TacFlowQuery<'_>,
) {
    let dpi = flow.dpi();
    let tac_reconcile::TacHeightCap {
        tac_seg_total,
        cap,
        stored_step_px,
        ladder_total,
        ladder_omits_spacing,
    } = tac_reconcile::measure(
        para_idx,
        para,
        next_para,
        fmt,
        styles,
        measured_tables,
        tac_count,
        height_before,
        st.tac_height_page().profile,
        &flow,
        |ci, prior_tac_count, lh, ls_extra| {
            if std::env::var("RHWP_DIAG_TACSIB").is_ok() {
                eprintln!(
                    "DIAG_TACSIB pi={} ci={} line_idx={} add={:.1} first_seg={:.1}",
                    para_idx,
                    ci,
                    prior_tac_count,
                    lh + ls_extra,
                    para.line_segs
                        .first()
                        .map(|s0| hwpunit_to_px(
                            s0.line_height.saturating_add(s0.line_spacing),
                            dpi
                        ))
                        .unwrap_or(0.0),
                );
            }
        },
    );
    if ladder_omits_spacing {
        st.commit_tac_spacing_omission(|| {
            if std::env::var("RHWP_DIAG_LADSP").is_ok() {
                eprintln!(
                    "DIAG_LADSP pi={} OMIT step={:.1} cap={:.1} fmt_total={:.1} sb={:.1} sa={:.1}",
                    para_idx,
                    stored_step_px.unwrap_or(0.0),
                    cap,
                    fmt.total_height,
                    fmt.spacing_before,
                    fmt.spacing_after
                );
            }
        });
    }
    let snapped_base = tac_reconcile::snapped_base(
        para,
        height_before,
        ladder_omits_spacing,
        st.tac_height_page(),
        dpi,
    );
    let cap =
        tac_reconcile::effective_cap(cap, ladder_total, ladder_omits_spacing, measured_tac_floor);
    // 현재 조판한 단일 표 줄의 확정 끝점에는 바깥 여백과 후행 간격도 들어 있다.
    // 셀 실측 본체만으로 다시 상한을 걸면 이미 예약한 물리 공간을 회수하게 된다.
    let cap = if measured_tac_floor.is_some()
        && para
            .controls
            .iter()
            .enumerate()
            .any(|(control_index, control)| match control {
                Control::Table(table) => {
                    let measured = measured_tables.iter().find(|measured| {
                        measured.para_index == para_idx && measured.control_index == control_index
                    });
                    flow.single_tac_line_has_current_cell_rows(
                        para,
                        table,
                        fmt,
                        tac_count,
                        measured.map_or(&[], |measured| measured.cells.as_slice()),
                    )
                }
                _ => false,
            }) {
        cap.max(st.tac_height_page().current_height - snapped_base)
    } else {
        cap
    };
    if std::env::var("RHWP_DIAG_TACCAP").is_ok() {
        eprintln!(
            "DIAG_TACCAP pi={} tac_seg_total={:.1} cap={:.1} fmt_total={:.1} sb={:.1} cur_h={:.1} snapped_base={:.1} clamp={}",
            para_idx,
            tac_seg_total,
            cap,
            fmt.total_height,
            fmt.spacing_before,
            st.tac_height_page().current_height,
            snapped_base,
            st.tac_height_page().current_height - snapped_base > cap
        );
    }

    let capped_bottom =
        tac_reconcile::capped_bottom(para_idx, snapped_base, cap, st.tac_height_page());
    // 재조판한 개체 전용 문단은 표의 확정 끝 뒤에 별도 그림 줄도 수용한다.
    // 표의 metadata 끝만으로 상한을 정하면 이미 소비한 그림 줄을 회수한다.
    // 앞 줄이 앞쪽에 남았으면 이 쪽에는 넘어온 줄만 있으므로 문단 전체 높이로 올리지 않는다.
    let capped_bottom = if crate::renderer::para_has_composed_object_rows(para)
        && !shape_flow::page_holds_only_later_lines(para_idx, para, &st.current_items)
    {
        capped_bottom.max(snapped_base + cap)
    } else {
        capped_bottom
    };
    st.commit_tac_capped_bottom(capped_bottom);
}

/// 표 문단의 비표 개체 배치 순서만 조정한다. 뒤쪽 문단 높이 보정은 호출자에 남는다.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_table_host_shape(
    st: &mut TypesetState,
    para_idx: usize,
    ctrl_idx: usize,
    ctrl: &Control,
    para: &Paragraph,
    para_start_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    match place_table_host_shape_with_storage(
        st,
        para_idx,
        ctrl_idx,
        ctrl,
        para,
        para_start_height,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(super) fn place_table_host_shape_with_storage<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    ctrl_idx: usize,
    ctrl: &Control,
    para: &Paragraph,
    para_start_height: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
    storage: &S,
) -> Result<(), S::Error> {
    // [#6146] 저장 리셋 경계에서 떠나는 쪽의 흐름 말미에 이미 흘려
    // 놓은 자리차지 밴드는 다시 배치하지 않는다.
    if st.has_spilled_page_tail_float(para_idx, ctrl_idx) {
        return Ok(());
    }
    // 활성 표 조각이 여러 쪽으로 이어져도 같은 호스트의 고정 장식은
    // 원본 문단의 첫 표 조각이 있는 용지에 한 번만 놓는다.
    if (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
        && !st.profile.session_edited()
    {
        use crate::model::shape::{HorzRelTo, TextWrap, VertRelTo};
        let fixed_paper_overlay = matches!(ctrl, Control::Shape(shape)
            if !shape.common().treat_as_char
                && !shape.common().flow_with_text
                && shape.common().allow_overlap
                && shape.common().horz_rel_to == HorzRelTo::Paper
                && shape.common().vert_rel_to == VertRelTo::Paper
                && shape.common().text_wrap == TextWrap::InFrontOfText);
        if fixed_paper_overlay
            && st.place_paper_overlay_on_opening_table_fragment(para_idx, ctrl_idx, storage)?
        {
            return Ok(());
        }
    }
    // [#8660] 쪽 영역 안으로 제한한 문단 기준 개체가 본문 아래 끝을 넘으면 개체만 다음 쪽
    // 본문 맨 위에 놓는다. 표를 품은 기준 문단도 본문 문단과 같다(표 칸 안 개체는 무관).
    if st.col_count == 1 {
        if let Some(placement) = st
            .restricted_object_host_top(para_idx, para, para_start_height, dpi)
            .and_then(|host_top| {
                crate::renderer::float_placement::overflow_para_object_next_page_placement(
                    ctrl,
                    host_top,
                    false,
                    st.available_height(),
                    dpi,
                )
            })
        {
            st.defer_stored_frame(super::DeferredStoredFrameControl {
                following_body_para_index: None,
                kind: super::DeferredStoredFrameKind::Picture,
                para_index: para_idx,
                control_index: ctrl_idx,
                placement,
                target_page: None,
            });
            return Ok(());
        }
    }
    let stored_owner = super::stored_control_only_reset_host(para, st.profile);
    let mut flow = shape_flow::prepare(ctrl, para, ctrl_idx, dpi, stored_owner);
    // [#8435] 앞 TAC 줄 뒤 줄에 앵커된 도형의 원점은 문단 첫 줄이 아니라 앵커 줄 자리다.
    let next_line_origin = match ctrl {
        Control::Shape(shape) => {
            crate::renderer::layout::tac_next_line_shape_origin_hu(para, shape, ctrl_idx)
        }
        _ => None,
    };
    if matches!(
        next_line_origin,
        Some(TacNextLineShapeOrigin::PushedLine(_))
    ) {
        // 어울림 도형도 앵커 줄을 민 만큼 본문 흐름을 차지한다.
        flow.reserve_pushing_shape(ctrl, dpi);
    }
    // [#8458] 자기 줄이 이미 글줄 항목으로 이 쪽에 놓였으면 그 줄 높이는 소비됐다.
    // 글자처럼 취급한 개체는 그 줄 안에 있으므로 줄 높이를 다시 판정·누적하지 않는다
    // (156759019 pi=29 줄1: 공백 글자 + TAC 로고, 글줄 53.1px 를 두 번 세어 로고만 다음 쪽).
    if flow.tac_separate_line_h.is_some()
        && shape_flow::own_line_already_placed(para_idx, para, ctrl_idx, &st.current_items)
    {
        flow.tac_separate_line_h = None;
    }
    // [#8462] 문단 위끝에서 용지 밖에 놓인 비-TAC 개체는 이 쪽 본문 흐름을 밀지 않는다.
    let unpushed_top = (matches!(ctrl, Control::Shape(_)) && flow.non_tac_pushdown_h.is_some())
        .then(|| shape_flow::para_offset_top_px(ctrl, dpi))
        .flatten()
        .filter(|top| para_start_height + top >= st.available_height())
        // 겹침을 허용한 개체가 앞 표의 띠 안에 있을 때도 원점은 문단 위끝이고 흐름은 그대로다.
        .or_else(|| {
            shape_flow::overlapped_by_placed_table_top_px(
                ctrl,
                para_idx,
                para,
                ctrl_idx,
                &st.current_items,
                flow.non_tac_pushdown_h?,
                dpi,
            )
        });
    // [#8491] 자기 저장 줄들 아래에서 시작하는 개체는 자기 줄을 밀지 않고
    // 개체 띠를 뒤 문단의 배제 영역으로 남긴다.
    let below_own_lines = if unpushed_top.is_some() {
        None
    } else if let Some(TacNextLineShapeOrigin::BelowLine(hu)) = next_line_origin {
        flow.non_tac_pushdown_h
            .zip(shape_flow::para_offset_top_px(ctrl, dpi))
            .map(|(height, top)| {
                let anchor = para_start_height + crate::renderer::hwpunit_to_px(hu, dpi);
                (anchor, anchor + top, height)
            })
            // 이 쪽에 다 들어가지 않으면 종전 이월 판정을 따른다.
            .filter(|(_, top, height)| top + height <= st.available_height() + 0.5)
    } else {
        flow.non_tac_pushdown_h
            .and_then(|height| {
                shape_flow::below_own_lines_top_px(ctrl, para, dpi).map(|top| (top, height))
            })
            .map(|(top, height)| (para_start_height, para_start_height + top, height))
    };
    if unpushed_top.is_some() || below_own_lines.is_some() {
        flow.non_tac_pushdown_h = None;
    }
    if st.defer_table_host_ole_to_next_column(para_idx, ctrl_idx, ctrl, dpi) {
        return Ok(());
    }
    // [#8446] 앵커 줄이 저장 사다리에서 다음 쪽으로 되감긴(vpos 리셋) 비-TAC 자리차지 개체는
    // 그 줄을 따라 넘기지 않고 떠나는 쪽의 흐름 말미에 남긴다. 줄 머리 리셋의 #6146 과 같은
    // 규칙을 문단 중간 줄 리셋에 적용한다(156571452 로고: 한컴 1쪽 y 1030.7, 본문 아래끝 1028.1).
    // 개체 아래끝이 용지 안에 남을 때만이다. 같은 줄의 뒤 내용은 리셋대로 다음 쪽에 놓인다.
    let spills_to_leaving_page = flow.non_tac_pushdown_h.is_some_and(|extra| {
        shape_flow::anchor_line_rewinds_to_next_page(para, ctrl_idx)
            && shape_flow::page_still_holds_lines_before_anchor(
                para_idx,
                para,
                ctrl_idx,
                &st.current_items,
            )
            && st.layout.body_area.y + st.current_height + extra <= st.layout.page_height + 0.5
    });
    // 편집으로 밀린 문단의 첫 줄을 이룬 개체는 그 줄이 남은 자리에 들어가지 않으면 다음 쪽에서 시작한다.
    if para.stored_flow_shifted
        && flow.tac_separate_line_h.is_none()
        && shape_flow::own_first_line_height_px(para, ctrl_idx, dpi).is_some_and(|height| {
            let page = st.table_host_shape_page();
            page.has_items && page.current_height + height > st.available_height() + 0.5
        })
    {
        st.advance_column_or_new_page_with_storage(storage)?;
    }
    while !spills_to_leaving_page
        && flow.needs_advance(
            shape_flow::TableHostShapePage {
                host_tail_line_spacing: shape_flow::placed_host_tail_line_spacing_px(
                    para_idx,
                    para,
                    &st.current_items,
                    dpi,
                ),
                ..st.table_host_shape_page()
            },
            || st.available_height(),
        )
    {
        // 단 기준 개체가 다음 단에 들어가면 개체만 이월한다. 뒤 본문은 남은
        // 현재 단을 채우며, 저장 줄의 단 경계에서 예약 개체 뒤로 이어진다.
        let common = match ctrl {
            Control::Shape(shape) => Some(shape.common()),
            Control::Picture(picture) => Some(&picture.common),
            _ => None,
        };
        let column_frame = common.is_some_and(|common| {
            matches!(common.horz_rel_to, crate::model::shape::HorzRelTo::Column)
                && common.width as f64 <= st.layout.column_width_hu() as f64
        });
        if column_frame && st.defer_table_host_shape_to_next_column(para_idx, ctrl_idx, flow) {
            return Ok(());
        }
        st.advance_column_or_new_page_with_storage(storage)?;
    }
    // [#8435] 앞 TAC 줄 뒤 줄을 밀어낸 개체의 원점은 저장 사다리의 앵커 줄 자리다.
    // TAC 줄의 흐름 전진은 마지막 줄 간격을 쓸 수 있어 그 자리와 다를 수 있다.
    // 떠나는 쪽에 남긴 개체의 앵커 줄은 앞 줄 바로 뒤에 놓일 줄이다. 세로 오프셋도 거기서
    // 잰다(문서 이슈 #81 2쪽: 표 줄 끝 + 오프셋 262 = 한/글의 로고 글상자 위끝).
    let pushed_anchor_origin = match (ctrl, next_line_origin) {
        (Control::Shape(shape), _)
            if spills_to_leaving_page
                && shape.common().vert_align == crate::model::shape::VertAlign::Top =>
        {
            Some(st.current_height)
        }
        (_, Some(TacNextLineShapeOrigin::PushedLine(hu))) => {
            Some(para_start_height + crate::renderer::hwpunit_to_px(hu, dpi))
        }
        _ => None,
    };
    let accepted_frame = if let Some(top) = unpushed_top {
        Some(shape_flow::offpage_shape_frame(
            para_start_height,
            top,
            st.current_height,
        ))
    } else if let Some((anchor, top, _)) = below_own_lines {
        Some(shape_flow::below_own_lines_frame(
            anchor,
            top,
            st.current_height,
        ))
    } else {
        match pushed_anchor_origin {
            Some(origin) => flow.pushed_anchor_shape_frame(ctrl, origin, dpi),
            None => flow.accepted_shape_frame(ctrl, st.current_height),
        }
    };
    st.commit_table_host_shape_with_storage(para_idx, ctrl_idx, flow, accepted_frame, storage)?;
    if let Some((_, top, height)) = below_own_lines {
        st.add_visible_float_exclusion(super::VisibleFloatExclusion {
            para_index: para_idx,
            table_index: None,
            top,
            bottom: top + height,
        });
    }
    st.register_side_wrap_picture(para_idx, ctrl_idx, para, Some(para_start_height), styles);
    // 쪽·종이 기준 자리차지 개체의 밴드는 표를 품은 문단에서도 뒤 문단의 시작을 민다. 글 문단의
    // 개체 배치(`section/controls.rs`)와 같은 등록을 쓴다([#9698] 2016 본예산 교육자료 10쪽 문단 110: 종이 기준 그림
    // 밴드 아래끝 28344 = 다음 문단 저장 줄).
    st.register_page_anchored_topbottom_band(para_idx, ctrl_idx, para);
    if spills_to_leaving_page {
        // 개체만 남기고 그 줄은 저장 리셋대로 다음 쪽에서 시작한다. 줄에 다른 내용이 없어도
        // 쪽은 열린다(156569782: 한컴 2쪽은 빈 줄 하나뿐인 쪽).
        st.advance_column_or_new_page_with_storage(storage)?;
    }

    Ok(())
}

/// 조회가 후보를 수용한 경우에만 표 항목·lane·흐름 상태를 함께 반영한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn try_place_empty_para_float_table(
    st: &mut TypesetState,
    para_idx: usize,
    ctrl_idx: usize,
    para: &Paragraph,
    table: &crate::model::table::Table,
    ft: &FormattedTable,
    composed: Option<&ComposedParagraph>,
    prev_para: Option<&Paragraph>,
    next_para: Option<&Paragraph>,
    styles: &ResolvedStyleSet,
    para_start_height: f64,
    lanes: &mut FloatLaneSet,
    paragraphs: &[Paragraph],
    table_reflowed: bool,
    preceding_fragment_reflowed: bool,
    dpi: f64,
) -> bool {
    // 기준 줄과 뒤 빈 줄이 표 위 틈에 남는 표는 그 틈까지 아는 block 경로가 놓는다(문서 #730 59쪽).
    if st.col_count == 1
        && !st.profile.session_edited()
        && (st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        && super::table::deferred_float_flow::stored_gap_host_placement(
            paragraphs,
            para_idx,
            para,
            table,
            para_start_height,
            ft.effective_height,
            dpi,
        )
        .is_some_and(|placement| placement.occupied_bottom <= st.available_height())
    {
        return false;
    }
    let Some(placement) = empty_float::prepare(
        para_idx,
        ctrl_idx,
        para,
        table,
        ft,
        composed,
        prev_para,
        next_para,
        styles,
        para_start_height,
        lanes,
        st.empty_float_page(paragraphs, para_idx),
        table_reflowed,
        preceding_fragment_reflowed,
        || empty_float::stored_column_text_end(st, paragraphs, para_idx, styles, dpi),
        || st.empty_float_available_height(ft.table_footnote_height, ft.table_footnote_count),
        dpi,
    ) else {
        return false;
    };
    st.commit_empty_float_table(para_idx, ctrl_idx, placement, lanes);
    // 빈 host 의 글줄은 자리차지 표들 아래로 흐르는 본문 한 줄이다. 저장 줄 사다리가
    // 없는(재조판한) host 는 뒤 문단의 저장 vpos 가 그 줄을 기록하지 않으므로, 마지막
    // 표를 놓은 뒤 줄 전진량을 흐름에 더한다(#10071: issue1639 양수 오프셋 fixture,
    // 한/글 2020 Print 의 C11 표 아래 첫 글줄이 rhwp 보다 한 줄 = 21.3px 아래).
    let all_floats_placed = para.controls.iter().enumerate().all(|(index, control)| {
        !matches!(control, crate::model::control::Control::Table(other)
            if crate::renderer::float_placement::is_para_topbottom_float(&other.common))
            || st.current_items.iter().any(|item| {
                matches!(item, crate::renderer::pagination::PageItem::Table { para_index, control_index }
                    if *para_index == para_idx && *control_index == index)
            })
    });
    if all_floats_placed && para.line_segs.iter().all(super::is_synthetic_line_seg) {
        if let Some(line) = para.line_segs.first() {
            let advance = crate::renderer::hwpunit_to_px(
                line.line_height.saturating_add(line.line_spacing),
                dpi,
            );
            if advance > 0.0 {
                st.advance_flow_by(advance);
                // 그리기도 같은 흐름 끝에서 뒤 문단을 시작한다.
                st.record_stored_paragraph_flow_end(para_idx, st.current_height);
            }
        }
    }
    true
}

/// 큐 처리 순서만 조정한다. 표 하나의 측정·배치는 기존 엔진 경로가 담당한다.
pub(super) fn flush_deferred_tables(
    st: &mut TypesetState,
    paragraphs: &[Paragraph],
    flush_point: deferred::DeferredTableFlushPoint,
    mut place: impl FnMut(&mut TypesetState, deferred::DeferredTableControl),
) {
    if !st.has_deferred_table_controls() {
        return;
    }
    let pending = st.take_deferred_table_controls();
    let mut remaining = Vec::new();
    for deferred in pending {
        let keep_pending = flush_point.keeps_pending(&deferred, paragraphs);
        if keep_pending {
            remaining.push(deferred);
            continue;
        }
        // 지연 표의 원래 host 뒤 문단은 이미 출력됐을 수 있다. 배치 시점의
        // 실제 문단 cursor를 마지막 조각의 후속 줄 조회에 전달한다.
        let previous = st.replace_deferred_table_successor_start(Some(
            flush_point.successor_start(paragraphs.len()),
        ));
        place(st, deferred);
        st.replace_deferred_table_successor_start(previous);
    }
    st.restore_deferred_table_controls(remaining);
}

/// Query 결과를 확정한 뒤에만 기존 페이지 전이를 수행한다.
pub(super) fn prepare_tac_paragraph<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    measured_tables: &[MeasuredTable],
    flow: tac_flow::TacFlowQuery<'_>,
    storage: &S,
) -> Result<tac_fit::TacFitPlan, S::Error> {
    let prepare = |st: &TypesetState| {
        tac_fit::prepare(
            para_idx,
            para,
            fmt,
            measured_tables,
            st.tac_fit_page(),
            || st.available_height(),
            flow,
            storage,
        )
    };
    let plan = prepare(st)?;
    if plan.advance_before_place {
        st.advance_column_or_new_page_with_storage(storage)?;
        // 앞 문단이 넘긴 표가 새 쪽 위를 차지하면 새 쪽도 빈 쪽이 아니다. 남은 자리에
        // 들어가지 않으면 한/글처럼 넘긴 표만 그 쪽에 두고 이 문단은 다음 쪽에서 시작한다.
        if st.tac_fit_page().carried_frame && prepare(st)?.advance_before_place {
            st.advance_column_or_new_page_with_storage(storage)?;
        }
    }
    Ok(plan)
}

/// 기존 저장 줄 경로가 문단 전체를 수용한 경우에만 일반 컨트롤 경로를 생략한다.
#[allow(clippy::too_many_arguments)]
pub(super) fn try_place_stored_tac_paragraph(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    fmt: &FormattedParagraph,
    measured_tables: &[MeasuredTable],
    engine: &super::TypesetEngine,
    paragraphs: &[Paragraph],
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    composed: Option<&ComposedParagraph>,
) -> bool {
    let dpi = engine.dpi;
    // 커진 인라인 줄은 원본 저장 TAC 계획의 수용 증거가 아니다.
    // 공통 표 경로가 실제 상자와 뒤 본문의 전체 점유를 함께 검사한다.
    if para.controls.iter().any(|control| {
        matches!(control, Control::Table(table)
            if engine.render_normalization.inline_host_frame_expanded(table))
    }) {
        return false;
    }
    // 쪽을 거의 채운 뒤 저장 줄이 되돌아가면 한글이 이 표를 다음 쪽에 둔 자리다. 편집 화면에서는 앞 줄의 흐름이
    // 조금 줄어 표가 남은 자리에 들어갈 수 있으므로, 옮기지 않은 문단은 일반 표 경로가 그 경계에서 넘긴다.
    if st.profile.session_edited()
        && st.col_count == 1
        && !st.current_items.is_empty()
        && !paragraphs[..=para_idx]
            .iter()
            .rev()
            .take(2)
            .any(|near| near.stored_flow_shifted)
        && st.current_height >= st.available_height() * super::STORED_VPOS_REWIND_MIN_FILL
        && super::stored_vpos_rewinds(super::preceding_stored_vpos(paragraphs, para_idx), para)
    {
        return false;
    }
    let source_frame = st.stored_tac_line_frame(para, paragraphs.get(para_idx + 1), styles);
    // A closed preceding object frame already owns its successor's leading
    // spacing. The stored TAC plan must use that same origin for fit and paint.
    let shared_spacing_before =
        crate::renderer::float_placement::stored_frame_successor_shared_spacing_px(
            &st.paragraph_float_placements,
            para_idx,
            fmt.spacing_before,
            st.current_height,
        );
    let stored_plan = |st: &TypesetState| {
        stored_tac::prepare(
            para_idx,
            para,
            fmt,
            measured_tables,
            styles,
            st.stored_tac_page(paragraphs),
            shared_spacing_before,
            para_idx
                .checked_sub(1)
                .and_then(|index| paragraphs.get(index)),
            para_idx
                .checked_sub(1)
                .and_then(|index| paragraphs.get(index))
                .and_then(|previous| styles.para_styles.get(previous.para_shape_id as usize))
                .map_or(0.0, |shape| shape.spacing_after),
            paragraphs.get(para_idx + 1),
            paragraphs
                .get(para_idx + 1)
                .and_then(|next| styles.para_styles.get(next.para_shape_id as usize))
                .map_or(0.0, |shape| shape.spacing_before),
            styles
                .para_styles
                .get(para.para_shape_id as usize)
                .is_some_and(|style| style.page_break_before),
            || st.available_height(),
            source_frame,
            dpi,
        )
    };
    // HWP5 쪽·단 맨 위 저장 간격 경로는 일반 저장 TAC 계획이 같은 저장 원점에 표를 두지
    // 못할 때만 쓴다. 같은 원점이면 일반 계획이 단 저장 축을 세운다(07966 250쪽: 뒤 글줄이
    // 한/글 위치). 일반 계획이 위 간격을 버려 표를 끌어올리면 저장 간격 경로가 맞다(0254
    // 5쪽: 위 간격 1500 + 표 70735 가 본문에 들고 뒤 줄 간격만 넘친다).
    let computed = stored_tac::prepare_computed(
        para_idx,
        para,
        paragraphs.get(para_idx + 1),
        paragraphs
            .get(para_idx + 1)
            .and_then(|next| styles.para_styles.get(next.para_shape_id as usize))
            .map_or(0.0, |style| style.spacing_before),
        fmt,
        measured_tables,
        styles,
        st.stored_tac_page(paragraphs),
        || st.available_height(),
        source_frame,
        dpi,
    )
    .filter(|placement| {
        placement.stored_page_origin.is_none()
            || stored_plan(st)
                .and_then(|plan| plan.control_origin(placement.control_index, dpi))
                .is_none_or(|origin| (origin - placement.inline.y).abs() > 0.5)
    });
    if let Some(placement) = computed {
        // 합성 표 줄의 간격은 확정 끝에 이미 포함된다. 같은 끝점에서 좌표축을
        // 연결해 다음 문단의 lazy 역산이 그 간격을 다시 더하지 않게 한다.
        let rebase_line_origin = placement.rebase_line_origin;
        let stored_page_origin = placement.stored_page_origin;
        let lazy_origin = para.line_segs.first().map(|seg| {
            seg.vertical_pos
                .saturating_add(seg.line_height)
                .saturating_add(seg.line_spacing)
                .saturating_sub(crate::renderer::px_to_hwpunit(placement.end, dpi))
        });
        // 일반 표 문단 경로는 장식 개체도 원래 컨트롤 순서대로 발행한다.
        // 줄 계획의 단축이 그 경로를 생략해도, 흐름을 점유하지 않는 장식의
        // paint 소유권은 남는다. 표의 저장 pen을 같은 문단 앵커로 전달한다.
        let owner = placement.control_index;
        let host_origin = placement.inline.y;
        let emit_decoration = |st: &mut TypesetState, index: usize, control: &Control| {
            if let Control::Table(table) = control {
                place_decoration_table(
                    st,
                    para_idx,
                    index,
                    para,
                    table,
                    paragraphs.get(para_idx + 1),
                    paragraphs,
                    dpi,
                    Some(host_origin),
                    |is_column_top| {
                        engine.format_table(
                            para,
                            para_idx,
                            index,
                            table,
                            measured_tables,
                            styles,
                            composed,
                            para_idx.checked_sub(1).and_then(|i| paragraphs.get(i)),
                            paragraphs.get(para_idx + 1),
                            is_column_top,
                        )
                    },
                    engine,
                    styles,
                );
            } else {
                place_table_host_shape(
                    st,
                    para_idx,
                    index,
                    control,
                    para,
                    host_origin,
                    styles,
                    dpi,
                );
            }
        };
        for (index, control) in para.controls.iter().enumerate().take(owner) {
            emit_decoration(st, index, control);
        }
        st.commit_stored_tac_control(para_idx, placement);
        for (index, control) in para.controls.iter().enumerate().skip(owner + 1) {
            emit_decoration(st, index, control);
        }
        // 원본 저장 줄의 좌표축은 이미 확립돼 있다. 합성 줄의 확정 끝만
        // lazy 원점으로 역산하며, 실제 저장 표 뒤 사다리는 유지한다.
        if rebase_line_origin {
            st.commit_deferred_table_anchor(para_idx, paragraphs, styles);
            st.record_vpos_lazy_origin(lazy_origin);
            st.mark_vpos_ladder_dirty();
        } else if let Some(frame) = stored_page_origin {
            // 저장 줄이 세운 단 축은 일반 저장 TAC 계획과 같은 방식으로 기록한다.
            st.commit_deferred_table_anchor(para_idx, paragraphs, styles);
            st.record_vpos_page_origin(Some(frame.source_origin_hu));
            st.record_vpos_column_anchor(frame.column_anchor_y);
            st.record_vpos_origin_provenance(true);
            st.record_vpos_lazy_origin(None);
        }
        return true;
    }
    let Some(plan) = stored_plan(st) else {
        return false;
    };
    for line in &plan.lines {
        let placement = plan.placement(line, fmt.spacing_after, dpi);
        st.commit_stored_tac_control(para_idx, placement);
    }
    if let Some(frame) = plan.source_frame {
        st.commit_deferred_table_anchor(para_idx, paragraphs, styles);
        st.record_vpos_page_origin(Some(frame.source_origin_hu));
        st.record_vpos_column_anchor(frame.column_anchor_y);
        st.record_vpos_origin_provenance(true);
        st.record_vpos_lazy_origin(None);
    }
    true
}
