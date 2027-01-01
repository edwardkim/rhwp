//! 표를 소유한 문단의 진입·컨트롤 순회·후처리 조정.
//! 개별 경로의 조회/배치 담당자를 순서대로 연결하며 새 조판 규칙은 정의하지 않는다.

use super::super::{controls, notes, TypesetEngine, TypesetState};
use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::{
    composer::ComposedParagraph, float_placement::FloatLaneSet, height_measurer::MeasuredTable,
    style_resolver::ResolvedStyleSet,
};

pub(in crate::renderer::typeset) struct TableParagraphInput<'a> {
    pub para_idx: usize,
    pub para: &'a Paragraph,
    pub composed: Option<&'a ComposedParagraph>,
    pub next_para: Option<&'a Paragraph>,
    pub styles: &'a ResolvedStyleSet,
    pub measured_tables: &'a [MeasuredTable],
    pub paragraphs_all: &'a [Paragraph],
    pub composed_all: &'a [ComposedParagraph],
}

fn try_place_reflowed_table_rows_with_storage<S: crate::storage::Storage>(
    engine: &TypesetEngine,
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    measured_tables: &[MeasuredTable],
    storage: &S,
) -> Result<bool, S::Error> {
    if !crate::renderer::inline_flow::supports_table_text_rows_with_storage(
        para,
        styles.legacy_body_symbols,
        storage,
    )? && !crate::renderer::inline_flow::supports_page_square_table_rows(para)
        && !crate::renderer::inline_flow::supports_wrap_table_rows(para)
    {
        return Ok(false);
    }
    // 저장 줄이 글자처럼 취급 표의 줄 아래에 뜬 표를 두고 글을 그 밑으로 내린 문단은 기존 저장 줄
    // 순서로 놓는다. 행 계획은 뜬 표를 문단 위끝에 놓으므로 두 표의 위아래가 뒤바뀐다.
    if !st.profile.session_edited()
        && !para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && controls::order::stored_line_follows_float_below_inline_table(para)
    {
        return Ok(false);
    }
    let build = |st: &TypesetState, start: f64, preceding: bool| {
        crate::renderer::typeset::inline_flow::plan::build_plan_with_storage(
            st.inline_flow_input(start, preceding),
            para,
            para_idx,
            styles,
            measured_tables,
            engine.dpi,
            storage,
        )
    };
    let Some(mut plan) = build(st, st.current_height, true)? else {
        return Ok(false);
    };
    if crate::renderer::inline_flow::supports_wrap_table_rows(para) {
        return place_wrap_table_rows_with_storage(
            engine, st, para, para_idx, plan, &build, storage,
        );
    }
    // Fragmented tables and footnote reservation retain their existing owner.
    // A fitting prefix must stay in this column, even if later rows need a cut.
    if plan.occupied_end() > st.available_height() {
        // 단독 행 나눔 표도 전체가 들어가면 공백과 같은 물리 줄을 공유한다.
        // 들어가지 않는 조각은 상태를 바꾸기 전에 기존 분할 소유자에게 돌려준다.
        if crate::renderer::inline_flow::standalone_table_fragment_owner_with_storage(
            para,
            styles.legacy_body_symbols,
            storage,
        )? {
            return Ok(false);
        }
        let count = fitting_rows(&plan, st.available_height());
        if count > 0
            && count < plan.rows.len()
            && !styles
                .para_styles
                .get(para.para_shape_id as usize)
                .is_some_and(|style| style.keep_lines || style.widow_orphan)
            && plan.rows[count..]
                .iter()
                .all(|row| row.height <= st.base_available_height())
        {
            // 표 줄도 문단의 한 줄이다. 앞줄이 이 쪽에 들어가면 그 줄은 남고 넘치는 줄부터
            // 다음 쪽 맨 위에서 잇는다(한/글 2020: 문서 #674 2·3쪽 — 공백 줄은 2쪽 끝, 표 줄은
            // 3쪽 맨 위).
            let last = commit_rows_across_columns(
                st,
                para,
                para_idx,
                plan,
                count,
                &|_, plan, available| fitting_rows(plan, available),
                storage,
            )?;
            st.commit_inline_flow_with_storage(para_idx, last, storage)?;
            register_anchored_square_tables(st, para_idx, para, storage)?;
            return Ok(true);
        }
        if st.current_items.is_empty() || plan.rows.is_empty() || count > 0 {
            return Ok(false);
        }
        let Some(candidate) = build(st, 0.0, false)? else {
            return Ok(false);
        };
        if candidate.occupied_end() > st.base_available_height() {
            return Ok(false);
        }
        st.advance_column_or_new_page_with_storage(storage)?;
        let Some(candidate) = build(st, st.current_height, true)? else {
            return Ok(false);
        };
        if candidate.occupied_end() > st.available_height() {
            return Ok(false);
        }
        plan = candidate;
    }
    st.commit_inline_flow_with_storage(para_idx, plan, storage)?;
    register_anchored_square_tables(st, para_idx, para, storage)?;
    Ok(true)
}

fn register_anchored_square_tables<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para_idx: usize,
    para: &Paragraph,
    storage: &S,
) -> Result<(), S::Error> {
    for (control, item) in para.controls.iter().enumerate() {
        if let Control::Table(table) = item {
            st.register_page_anchored_square_table_with_storage(
                para_idx, control, para, table, storage,
            )?;
        }
    }
    Ok(())
}

/// 이 단에 놓을 수 있는 앞쪽 행 수.
fn fitting_rows(plan: &crate::renderer::inline_flow::InlineFlowPlan, available: f64) -> usize {
    plan.rows
        .iter()
        .take_while(|row| row.y + row.height <= available)
        .count()
}

/// 행 계획을 이 단에 놓는다. 글줄은 수식과 그림까지만 그리므로, 글자처럼 취급한 도형은 도형 항목으로 이어 그린다.
fn commit_rows_with_shapes<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para: &Paragraph,
    para_index: usize,
    plan: crate::renderer::inline_flow::InlineFlowPlan,
    storage: &S,
) -> Result<(), S::Error> {
    use crate::renderer::{inline_flow::InlineFlowContent, pagination::PageItem};
    let shapes: Vec<usize> = storage.collect(plan.boxes.iter().filter_map(|item| {
        let InlineFlowContent::Picture { control, .. } = item.content else {
            return None;
        };
        matches!(para.controls.get(control), Some(Control::Shape(_))).then_some(control)
    }))?;
    st.commit_inline_flow_with_storage(para_index, plan, storage)?;
    for control_index in shapes {
        st.append_item_with_storage(
            PageItem::Shape {
                para_index,
                control_index,
            },
            storage,
        )?;
    }
    Ok(())
}

/// 앞쪽 `count`행을 이 단에 놓고 남은 행을 다음 단 맨 위에서 이어 놓는다.
fn commit_rows_across_columns<S: crate::storage::Storage>(
    st: &mut TypesetState,
    para: &Paragraph,
    para_idx: usize,
    mut plan: crate::renderer::inline_flow::InlineFlowPlan,
    mut count: usize,
    fitting: &impl Fn(&TypesetState, &crate::renderer::inline_flow::InlineFlowPlan, f64) -> usize,
    storage: &S,
) -> Result<crate::renderer::inline_flow::InlineFlowPlan, S::Error> {
    while count < plan.rows.len() {
        // 빈 단에도 들어가지 않는 줄은 그 단에 그대로 둔다.
        let mut rest = plan.split_off_rows_with_storage(count.max(1), 0.0, storage)?;
        commit_rows_with_shapes(st, para, para_idx, plan, storage)?;
        st.advance_column_or_new_page_with_storage(storage)?;
        rest.move_to(st.current_height);
        plan = rest;
        count = fitting(st, &plan, st.available_height());
        if count == 0 && plan.rows.len() == 1 {
            break;
        }
    }
    Ok(plan)
}

/// 문단 기준으로 뜬 표와 그 표를 피한 글줄을 놓는다. 뜬 표와 첫 줄은 같은 쪽에 두고, 넘치는 줄은
/// 다음 쪽에서 잇는다.
fn place_wrap_table_rows_with_storage<S: crate::storage::Storage>(
    engine: &TypesetEngine,
    st: &mut TypesetState,
    para: &Paragraph,
    para_idx: usize,
    mut plan: crate::renderer::inline_flow::InlineFlowPlan,
    build: &impl Fn(
        &TypesetState,
        f64,
        bool,
    ) -> Result<Option<crate::renderer::inline_flow::InlineFlowPlan>, S::Error>,
    storage: &S,
) -> Result<bool, S::Error> {
    use crate::renderer::inline_flow::InlineFlowPlan;
    // 표가 모두 들어갈 때 이 단에 놓을 수 있는 앞쪽 행 수.
    let fitting = |st: &TypesetState, plan: &InlineFlowPlan, available: f64| {
        let column_y = st.inline_flow_column().y;
        let tables_fit = plan.wrap_zones.iter().all(|(_, zone)| {
            crate::renderer::hwpunit_to_px(zone.vertical.end, engine.dpi) - column_y <= available
        });
        if !tables_fit {
            return 0;
        }
        fitting_rows(plan, available)
    };
    let mut count = fitting(st, &plan, st.available_height());
    if count == 0 {
        if st.current_items.is_empty() {
            return Ok(false);
        }
        let Some(candidate) = build(st, 0.0, false)? else {
            return Ok(false);
        };
        if fitting(st, &candidate, st.base_available_height()) == 0 {
            return Ok(false);
        }
        st.advance_column_or_new_page_with_storage(storage)?;
        let Some(candidate) = build(st, st.current_height, true)? else {
            return Ok(false);
        };
        plan = candidate;
        count = fitting(st, &plan, st.available_height());
    }
    let plan = commit_rows_across_columns(st, para, para_idx, plan, count, &fitting, storage)?;
    let zones = storage.collect(plan.wrap_zones.iter().cloned())?;
    let flow_end = plan.end;
    commit_rows_with_shapes(st, para, para_idx, plan, storage)?;
    for (control, zone) in zones {
        st.keep_wrap_zone_below_flow(para_idx, control, para, zone, flow_end);
    }
    Ok(true)
}

pub(in crate::renderer::typeset) fn place(
    engine: &TypesetEngine,
    st: &mut TypesetState,
    input: TableParagraphInput<'_>,
) {
    match place_with_storage(engine, st, input, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(in crate::renderer::typeset) fn place_with_storage<S: crate::storage::Storage>(
    engine: &TypesetEngine,
    st: &mut TypesetState,
    input: TableParagraphInput<'_>,
    storage: &S,
) -> Result<(), S::Error> {
    let TableParagraphInput {
        para_idx,
        para,
        composed,
        next_para,
        styles,
        measured_tables,
        paragraphs_all,
        composed_all,
    } = input;
    st.trace_table_paragraph_entry(para_idx);
    let page_band_host_line = para.controls.iter().enumerate().find_map(|(ci, control)| {
        let Control::Table(table) = control else {
            return None;
        };
        crate::renderer::float_placement::page_band_pushed_empty_host_line(
            para,
            next_para,
            table,
            st.body_top(),
            st.base_available_height(),
            st.page_height(),
            engine.dpi,
        )
        .map(|(band_bottom, advance)| (para_idx, ci, band_bottom, advance))
    });
    st.set_page_band_host_line(page_band_host_line);
    // [#2322] 자리차지 float(양수 v_off) 표가 만든 배타 영역을 표 문단 경로도
    // 소비한다 — 종전에는 텍스트 경로(typeset_paragraph)만 소비해, 후속 표
    // 문단의 블록 표 fit 이 존 위에 겹쳐 배치됐다 (19439117: 870px 서식 표
    // 존 [31..902] 위에 866px 표가 y≈36 에 통배치 → 1쪽, 한글 2쪽).
    // 글자처럼 취급한 표 줄도 글줄이다. 앞 표 위 틈에 다 들어가지 않으면 그 표 아래로 간다.
    let tac_line_probe = para
        .controls
        .iter()
        .any(|control| matches!(control, Control::Table(table) if table.common.treat_as_char))
        .then(|| para.line_segs.first())
        .flatten()
        .map_or(0.0, |line| {
            crate::renderer::hwpunit_to_px(line.line_height.max(0), engine.dpi)
        });
    let host_col_w = st.prepare_table_paragraph_column(tac_line_probe, para_idx);
    if tac_line_probe > 0.0 {
        let spacing_before = styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before);
        st.resolve_computed_float_table_line(para_idx, spacing_before, tac_line_probe);
    }
    if !st.profile.session_edited()
        && controls::table_entry::blank_break_line_owns_previous_page(para)
    {
        st.append_item_with_storage(
            crate::renderer::pagination::PageItem::PartialParagraph {
                para_index: para_idx,
                start_line: 0,
                end_line: 1,
            },
            storage,
        )?;
        st.advance_column_or_new_page_with_storage(storage)?;
    }
    if st.place_mixed_host_line(para_idx, para, styles, measured_tables, engine.dpi) {
        return Ok(());
    }
    if try_place_reflowed_table_rows_with_storage(
        engine,
        st,
        para_idx,
        para,
        styles,
        measured_tables,
        storage,
    )? {
        return Ok(());
    }
    let mut fmt = engine.format_paragraph_for_flow_with_storage(
        para,
        composed,
        styles,
        Some(host_col_w),
        styles.hwp3_variant,
        false,
        storage,
    )?;
    // 문서의 다른 개체를 편집해도 이 호스트의 저장 줄과 현재 표 프레임은 유효할 수 있다.
    // 계획이 현재 측정 높이와 앞뒤 저장 원점을 검증하므로 문서 전체 편집 플래그로 거절하지 않는다.
    let stored_body_wide_host = st
        .profile
        .hwp5_container()
        .then(|| st.stored_body_wide_host_frame())
        .flatten()
        .and_then(|(body, page_height)| {
            crate::renderer::inline_flow::plan_stored_body_wide_host(
                para,
                next_para?,
                styles,
                &body,
                page_height,
                engine.dpi,
                para_idx,
                measured_tables,
            )
        });

    // 원문 줄을 보존할 때 현재 표 하나가 그 줄의 어울림 차선을 소유해야 한다.
    let allow_opening_stored_rows = matches!(para.controls.as_slice(), [Control::Table(table)]
        if !table.common.treat_as_char
            && table.common.text_wrap == crate::model::shape::TextWrap::Square)
        && (st.profile.hwp5_container() || st.profile.hwpx_container())
        && !st.profile.session_edited()
        && !st.current_endnote_flow
        && st.current_zone_y_offset == 0.0
        && !st.current_column_wrap_anchors.contains_key(&para_idx)
        && {
            let frame = st.inline_flow_input(0.0, true);
            frame
                .exclusions
                .is_none_or(|exclusions| exclusions.is_empty())
                && frame
                    .visible_float_exclusions
                    .is_none_or(|exclusions| exclusions.is_empty())
        };
    if let Some(plan) = crate::renderer::inline_flow::plan_square_table_host(
        para,
        para_idx,
        styles,
        measured_tables,
        host_col_w,
        engine.dpi,
        allow_opening_stored_rows,
    ) {
        if let Some(origin) = super::square_host_frame::stored_host_origin(
            st,
            para_idx,
            paragraphs_all,
            composed_all,
            engine.dpi,
        ) {
            // fit 전에 같은 원점을 선택한다. 이월 뒤에는 새 프레임의 흐름을 사용한다.
            st.align_flow_to(origin);
        }
        fmt.use_square_host_plan(plan, engine.dpi);
    }
    engine.observe_stored_table_origin(st, para_idx, paragraphs_all, composed_all, styles);
    if controls::try_place_stored_tac_paragraph(
        st,
        para_idx,
        para,
        &fmt,
        measured_tables,
        engine,
        paragraphs_all,
        styles,
        composed,
    ) {
        return Ok(());
    }
    let controls::tac_fit::TacFitPlan {
        tac_count,
        has_tac,
        measured_tac_floor,
        ..
    } = controls::prepare_tac_paragraph(
        st,
        para_idx,
        para,
        &fmt,
        measured_tables,
        engine.tac_flow_query(),
        storage,
    )?;

    st.ensure_page_with_storage(storage)?;
    // 저장 줄 없는 글앞/글뒤 표 host(서식 머리의 제목과 작은 표)는 자기 줄과 거기 앵커된
    // 표가 함께 남은 자리에 들어가야 한다. 데코 경로는 표·host 줄을 fit 없이 방출하므로
    // 쪽 끝에서 host 만 남으면 표가 꼬리 글자와 겹치거나 작은 표의 행이 쪽 경계에서
    // 쪼개진다. 한/글은 이 블록을 통째로 다음 쪽에 둔다. 표가 쪽 하나보다 크면 넘겨도
    // 들어가지 않으므로 그 자리에 둔다.
    // 묶음은 host 줄 안에서 시작하는 표만이다 — 문단에서 멀리 떨어진 위치 지정 표는
    // host 줄과 한 블록이 아니어서 그 높이로 host 를 새 쪽으로 밀면 한/글에 없는 쪽이
    // 생긴다.
    if crate::renderer::para_is_unstored_overlay_table_host(para)
        && st.table_control_page().has_items
    {
        let need = para
            .controls
            .iter()
            .filter_map(|c| match c {
                Control::Table(t)
                    if matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                        && crate::renderer::hwpunit_to_px(
                            t.common.vertical_offset as i32,
                            engine.dpi,
                        ) < fmt.height_for_fit =>
                {
                    Some(crate::renderer::hwpunit_to_px(
                        t.common.vertical_offset as i32 + t.common.height as i32,
                        engine.dpi,
                    ))
                }
                _ => None,
            })
            .fold(fmt.height_for_fit, f64::max);
        if st.decoration_table_flow_height() + need > st.available_height()
            && need <= st.base_available_height()
        {
            st.advance_column_or_new_page_with_storage(storage)?;
        }
    }
    // 저장 줄 없는 글앞/글뒤 표 host 가 제목 글자를 가지면, 데코 경로가 나중에 그 글줄을
    // fit 없이 방출한다. 한/글은 글줄이 남은 자리에 들어가지 않으면 문단을 통째로 다음 쪽
    // 맨 위에 두고, 글앞 표는 그 문단을 따라간다. 글줄만 들어가면 표가 쪽 아래로 넘쳐도 같은
    // 쪽에 둔다(표 높이는 묶지 않는다). 용지·쪽 기준 그림처럼 host 줄과 무관하게 놓이는
    // 개체가 함께 있어도 같다.
    if controls::decoration_host::unstored_overlay_title_host(para)
        && st.table_control_page().has_items
        && st.decoration_table_flow_height() + fmt.height_for_fit > st.available_height() + 0.5
        && fmt.height_for_fit <= st.base_available_height()
    {
        st.advance_column_or_new_page_with_storage(storage)?;
    }
    // 같은 서식 머리의 자리차지 작은 표(host 줄 바로 아래에서 시작)도 host 줄과
    // 한 블록이다. 쪽 끝에서 블록이 안 들어가면 표만 다음 쪽으로 넘어가 host 줄(제목)이
    // 어느 쪽에도 발행되지 않거나, 작은 표의 행이 쪽 경계에서 쪼개진다. 한/글은 제목과
    // 작은 표를 통째로 다음 쪽 위에 둔다. 묶음이 쪽 하나보다 크면 넘겨도 들어가지 않으므로
    // 그 자리에 둔다.
    // 묶음은 표가 host 줄 높이 아래(오프셋 ≥ 줄 fit 높이)에서 시작해 줄과 표가 세로로
    // 쌓이는 형상만이다. 표가 host 줄과 겹쳐 시작하면 표 경로가 이미 통째로 넘기므로,
    // 여기서 앞서 쪽을 넘기면 다음 서식 머리 표의 행이 쪽 끝에서 쪼개진다.
    // host 가 제목 글자를 가질 때만 묶는다. 빈 host 줄은 앞 쪽 끝에 남고 작은 표만 다음 쪽
    // 맨 위(본문 상단 + 바깥여백)로 간다 — 빈 줄까지 넘기면 표가 오프셋만큼 내려가 뒤
    // 본문 표가 쪽을 넘는다.
    if !has_tac
        && para.text.chars().any(|c| !c.is_whitespace())
        && crate::renderer::para_has_no_stored_line_segs(para)
        && st.table_control_page().has_items
    {
        let px = |hu: i32| crate::renderer::hwpunit_to_px(hu, engine.dpi);
        let block_tables: Vec<_> = storage.collect(para.controls.iter().enumerate().filter_map(
            |(ci, c)| match c {
                Control::Table(t) => Some((ci, t)),
                _ => None,
            },
        ))?;
        let header_block_need = if block_tables.is_empty() {
            None
        } else {
            block_tables
                .iter()
                .try_fold(fmt.height_for_fit, |need, (_, t)| {
                    let v_off = px(t.common.vertical_offset as i32);
                    (!t.common.treat_as_char
                        && matches!(
                            t.common.text_wrap,
                            crate::model::shape::TextWrap::TopAndBottom
                        )
                        && matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                        && (fmt.height_for_fit..fmt.total_height).contains(&v_off))
                    .then(|| {
                        need.max(
                            v_off
                                + px(t.outer_margin_top as i32)
                                + px(t.common.height as i32)
                                + px(t.outer_margin_bottom as i32),
                        )
                    })
                })
        };
        // 저장된 표 높이는 행 합보다 작을 수 있다(서울 중구 별표 5: 표 62708, 행 합 103335). 나눌 수
        // 있는 표의 실제 행이 새 쪽에도 다 들어가지 않으면 "작은 표" 묶음이 아니다. 한/글 2020은 그런
        // 표를 제목 아래에서 시작해 행 경계에서 나눈다.
        let rows_exceed_page = || {
            block_tables.iter().any(|&(ci, t)| {
                !matches!(
                    t.layout_page_break(),
                    crate::model::table::TablePageBreak::None
                ) && measured_tables
                    .iter()
                    .find(|m| m.para_index == para_idx && m.control_index == ci)
                    .and_then(|m| m.cumulative_heights.last())
                    .is_some_and(|&rows| {
                        px(t.common.vertical_offset as i32)
                            + px(t.outer_margin_top as i32)
                            + rows
                            + px(t.outer_margin_bottom as i32)
                            > st.base_available_height()
                    })
            })
        };
        if let Some(need) = header_block_need {
            if st.decoration_table_flow_height() + need > st.available_height()
                && need <= st.base_available_height()
                && !rows_exceed_page()
            {
                st.advance_column_or_new_page_with_storage(storage)?;
            }
        }
    }

    // A candidate rejected in the previous column does not describe the new
    // column. Recompose at its origin so fit and paint still consume one plan.
    if try_place_reflowed_table_rows_with_storage(
        engine,
        st,
        para_idx,
        para,
        styles,
        measured_tables,
        storage,
    )? {
        return Ok(());
    }

    // pre-fit가 단을 넘겼으면 그 단의 원점·예산으로 확정 줄 배치를 다시 계산한다.
    // 앞 단에서 거절된 후보를 이유로 새 단에서도 legacy 높이 상한을 쓰지 않는다.
    engine.observe_stored_table_origin(st, para_idx, paragraphs_all, composed_all, styles);
    if controls::try_place_stored_tac_paragraph(
        st,
        para_idx,
        para,
        &fmt,
        measured_tables,
        engine,
        paragraphs_all,
        styles,
        composed,
    ) {
        return Ok(());
    }

    let (mut height_before, page_count_before) = st.table_paragraph_flow_position();
    // 같은 문단의 글 위아래(비-TAC) 표가 실제로 전진시킨 흐름 끝. TAC 줄 높이 상한은
    // TAC 줄의 과전진만 되돌린다 — 측정 높이로 자란 블록 표가 이미 차지한 공간은 회수하지 않는다.
    let mut block_table_flow_bottom: Option<f64> = None;
    let para_start_height = height_before;
    // 머리 표 아래에 저장된 host 줄의 글자처럼 취급한 표는 표 상자 뒤에서 시작한다. 줄 높이 상한도
    // 문단 시작이 아니라 그 줄 위끝에서 잰다.
    let mut inline_line_top_below_float = st
        .current_items
        .is_empty()
        .then(|| {
            crate::renderer::float_placement::stored_inline_host_line_top_below_float(
                para, next_para,
            )
        })
        .flatten();
    // 연속된 두 표가 함께 놓일 때만 문단 시작 높이를 기준으로 삼는다.
    let mut offset_line_top = crate::renderer::float_placement::offset_float_before_inline_line_hu(
        para, next_para, engine.dpi,
    )
    .map(|distance| para_start_height + crate::renderer::hwpunit_to_px(distance, engine.dpi));
    let mut para_float_lanes = FloatLaneSet::new();

    let preserve_split_pair_order = engine.profile.get().hwp5_stored_pagination_layout()
        && !engine.profile.get().session_edited()
        && controls::order::stored_split_float_pair_closes_host(
            para,
            para_idx,
            measured_tables,
            st.available_height() - height_before,
            engine.dpi,
        );
    let rowbreak_stacks = controls::order::rowbreak_float_stacks_in_storage_order(
        para,
        controls::order::RowbreakStackInput {
            para_index: para_idx,
            measured: measured_tables,
            column_height: st.base_available_height(),
            remaining: st.available_height() - height_before,
            dpi: engine.dpi,
        },
        |table, measured, budget| {
            let (_, block_end, _) = measured.row_block_for(0);
            if block_end != 1
                || !measured.is_row_splittable(0)
                || (measured.repeat_header && measured.has_header_cells)
            {
                return false;
            }
            let layout_engine = crate::renderer::layout::LayoutEngine::new(engine.dpi);
            engine.prime_section_cell_context(&layout_engine);
            layout_engine.set_layout_profile(st.profile);
            layout_engine.prime_column_layout_env(&st.layout);
            layout_engine.set_render_normalization_overlay(std::sync::Arc::clone(
                &engine.render_normalization,
            ));
            let (cut, _) =
                layout_engine.advance_row_cut_for_physical_band(table, 0, &[], budget, styles);
            cut.end_cut.iter().any(|&units| units > 0)
                && layout_engine.row_content_fits_page_rest(
                    cut.consumed_height + measured.max_padding_for_row(0),
                    budget,
                )
                && (cut.fully_consumed
                    || super::super::row_split_meets_min_top_keep(
                        cut.consumed_height,
                        cut.consumed_height,
                        false,
                    ))
        },
        storage,
    )?;
    let controls::order::ControlPlacementOrder {
        ctrl_order,
        mut first_placed_table,
        mut last_placed_table,
    } = controls::order::for_paragraph_with_storage(
        para,
        &fmt,
        engine.tac_flow_query(),
        st.base_available_height(),
        preserve_split_pair_order,
        &rowbreak_stacks,
        storage,
    )?;

    let host_width_hu = crate::renderer::px_to_hwpunit(host_col_w, engine.dpi);
    let rides_host_text = |ctrl_idx: usize| {
        matches!(&para.controls[ctrl_idx], Control::Table(table)
            if controls::order::table_rides_float_host_text(para, table, fmt.line_heights.len(), host_width_hu, styles))
    };
    let host_text_owns_tac = ctrl_order.iter().any(|&index| rides_host_text(index));
    if host_text_owns_tac {
        let mut placed = ctrl_order.iter().copied().filter(|&index| {
            matches!(para.controls[index], Control::Table(_)) && !rides_host_text(index)
        });
        first_placed_table = placed.next();
        last_placed_table = placed.next_back().or(first_placed_table);
    }

    // [#703 잔여] 데코레이션(글앞/글뒤) 표 단축은 표만 방출하고 흐름을 0
    // 소비했다. host 문단에 제목 등 가시 텍스트가 있으면 그 텍스트가
    // 발행되지 않아 렌더에서 통째로 사라지고(제목 미노출), 텍스트 높이가
    // 흐름에 안 실려 다음 표가 위로 붙는다(표 틀어짐). 단축 진입 시 host
    // 텍스트를 한 번 발행하도록 문단 단위로 추적한다.
    let mut decoration_host_text_pending = false;
    let mut flow_table_owns_host_text = false;
    for (order_pos, ctrl_idx) in ctrl_order.iter().copied().enumerate() {
        let ctrl = &para.controls[ctrl_idx];
        match ctrl {
            Control::Table(table) if host_text_owns_tac && rides_host_text(ctrl_idx) => {
                // 표는 글줄과 함께 그린다. 칸 안의 각주만 등록한다.
                notes::register_unqueued_table_cells(
                    st,
                    table,
                    para_idx,
                    ctrl_idx,
                    |st, footnote, source| {
                        engine.register_unqueued_table_footnote(
                            st,
                            footnote,
                            source,
                            paragraphs_all,
                            styles,
                        );
                    },
                );
            }
            Control::Table(table) => {
                if table.common.treat_as_char {
                    if let Some(line_top) = offset_line_top.take().filter(|_| {
                        st.flow_table_page_count() == page_count_before
                            && st.current_height >= para_start_height
                    }) {
                        if line_top > st.current_height {
                            st.align_flow_to(line_top);
                        }
                        // 뒤의 높이 상한은 인라인 줄에만 적용한다.
                        height_before = st.current_height;
                    }
                    if let Some(top) = inline_line_top_below_float.take() {
                        let line_top = st.tac_height_page().vpos_col_anchor
                            + crate::renderer::hwpunit_to_px(top, engine.dpi);
                        if line_top > st.current_height {
                            st.align_flow_to(line_top);
                        }
                        height_before = st.current_height;
                    }
                }
                if controls::prepare_table_control_with_storage(
                    st,
                    para,
                    table,
                    para_idx,
                    ctrl_idx,
                    order_pos,
                    next_para,
                    paragraphs_all.get(para_idx + 1..).unwrap_or(&[]),
                    measured_tables,
                    has_tac,
                    host_col_w,
                    engine.dpi,
                    || !engine.profile.get().hwp5_stored_pagination_layout(),
                    storage,
                )? {
                    controls::place_decoration_table_with_storage(
                        st,
                        para_idx,
                        ctrl_idx,
                        para,
                        table,
                        next_para,
                        paragraphs_all,
                        engine.dpi,
                        None,
                        |is_column_top| {
                            engine.format_table_with_storage(
                                para,
                                para_idx,
                                ctrl_idx,
                                table,
                                measured_tables,
                                styles,
                                composed,
                                para_idx.checked_sub(1).and_then(|i| paragraphs_all.get(i)),
                                next_para,
                                is_column_top,
                                storage,
                            )
                        },
                        engine,
                        styles,
                        storage,
                    )?;
                    // [#703 잔여] host 문단의 가시 텍스트(제목 등)를 흐름 문단으로
                    // 방출한다. 종전에는 표만 방출하고 `continue` 해서 이 텍스트를
                    // 위한 PageItem 이 어디에서도 발행되지 않아 렌더에서 통째로
                    // 사라졌고(제목 미노출), 텍스트 높이가 흐름에 실리지 않아 뒤
                    // 문단·표가 제목 자리로 올라붙었다(표 겹침).
                    //
                    // 방출은 **표 배치와 흐름 전진을 모두 끝낸 뒤**여야 한다 —
                    // 이 표의 앵커(위 anchor_y)는 vert=Para 의 문단 시작 기준
                    // 좌표라, 텍스트를 먼저 전진시키면 글앞으로 표가 제목 높이만큼
                    // 아래로 밀려 본문표를 파고든다(실측 +44px 겹침).
                    // PartialParagraph = 텍스트 줄만이고 표는 Shape 가 따로
                    // 그리므로 중복 렌더는 없다(place_table_with_text 의 pre-text
                    // 발행과 같은 계약).
                    // 모든 공동 앵커 표가 원점과 이월 경계를 계산한 뒤
                    // 호스트 글줄을 한 번 방출한다.
                    decoration_host_text_pending = true;
                    continue;
                }
                // 일반/TAC 경로는 지연 방출과 배치 폴백까지 호스트 글줄을 소유한다.
                // 혼합 컨트롤에 전체 PartialParagraph를 다시 추가하지 않는다.
                flow_table_owns_host_text = true;
                let flow_before_table = st.current_height;
                // [#9038] 같은 문단의 앞 표가 쪽을 넘겨 나뉘고 그 이어지는 조각이 이 쪽에 놓였으면
                // 문단 시작 높이는 지난 쪽의 좌표다. 그 값을 문단 기준 원점으로 쓰면 뒤 표의 쪽
                // 예산이 지난 쪽 위치에서 계산돼 남은 공간을 넘겨 담는다. 이 쪽에서 뒤 표는 앞 표
                // 조각 끝(현재 흐름)에서 이어진다. 문단 전체가 새 쪽으로 옮겨진 경우(이 쪽에 앞 표의
                // 분할 조각이 없음)는 종전 원점을 그대로 쓴다.
                let table_para_start_height = if st.flow_table_page_count() != page_count_before
                    && st.current_items.iter().any(|item| {
                        matches!(item, crate::renderer::pagination::PageItem::PartialTable {
                            para_index, control_index, ..
                        } if *para_index == para_idx && *control_index != ctrl_idx)
                    }) {
                    st.current_height
                } else {
                    para_start_height
                };
                let break_after_current_table = controls::flow_table::place(
                    engine,
                    st,
                    controls::flow_table::FlowTableInput {
                        para_idx,
                        ctrl_idx,
                        para,
                        table,
                        fmt: &fmt,
                        measured_tables,
                        styles,
                        composed,
                        next_para,
                        tac_count,
                        first_placed_table,
                        last_placed_table,
                        para_start_height: table_para_start_height,
                        paragraphs_all,
                        composed_all,
                        ctrl_order: &ctrl_order,
                        order_pos,
                    },
                    &mut para_float_lanes,
                );
                if engine.table_call_suspended() {
                    return Ok(());
                }
                if !table.common.treat_as_char
                    && st.flow_table_page_count() == page_count_before
                    && st.current_height > flow_before_table
                    && !stored_ladder_routes_around_block_table(paragraphs_all, para_idx, table)
                {
                    block_table_flow_bottom = Some(
                        block_table_flow_bottom
                            .map_or(st.current_height, |b| b.max(st.current_height)),
                    );
                }

                notes::register_unqueued_table_cells(
                    st,
                    table,
                    para_idx,
                    ctrl_idx,
                    |st, footnote, source| {
                        engine.register_unqueued_table_footnote(
                            st,
                            footnote,
                            source,
                            paragraphs_all,
                            styles,
                        );
                    },
                );
                if break_after_current_table {
                    break;
                }
            }
            Control::Shape(_) | Control::Picture(_) | Control::Equation(_) => {
                // [#10019] 표 뒤 저장 줄이 vpos 0 으로 되감기면 한/글이 그 줄을 새 쪽 첫머리에서
                // 시작했다는 명시 신호다(TAC 표의 #1152 가드와 같은 규칙). 그 줄이 소유한 개체는
                // 앞 줄의 표가 놓인 쪽이 아니라 새 쪽에 두고, 원점도 새 쪽의 그 줄에서 잡는다.
                let shape_line_start = if stored_reset_line_after_placed_table(
                    para,
                    para_idx,
                    ctrl_idx,
                    &st.current_items,
                ) {
                    st.advance_column_or_new_page();
                    st.current_height
                } else {
                    para_start_height
                };
                controls::place_table_host_shape_with_storage(
                    st,
                    para_idx,
                    ctrl_idx,
                    ctrl,
                    para,
                    shape_line_start,
                    styles,
                    engine.dpi,
                    storage,
                )?;
            }
            _ => {}
        }
    }

    // 글자 없는 host 에 문단 기준 자리차지 표가 둘 이상 쌓이면 빈 host 줄은 스택 마지막 표
    // 뒤에 온다. 그 자리에 줄 높이가 남지 않으면 줄은 다음 쪽 첫 줄이 된다 — 저장 줄도 쪽
    // 첫머리(vpos 0)를, 뒤 문단은 그 줄 다음을 기록한다(성북구 자원순환집행계획 pi261:
    // 1×1·5×2 표가 22쪽을 채우고 host 줄은 23쪽 0, 문단 262 는 vpos 1900; 한/글 2020
    // Print 23쪽 장 제목 상자가 줄 하나만큼 아래).
    super::super::place_empty_stack_host_line_on_next_page(st, para_idx, para, &fmt);
    super::super::place_empty_host_line_below_table_and_picture_stack(
        st,
        para_idx,
        para,
        para_idx.checked_sub(1).and_then(|i| paragraphs_all.get(i)),
        next_para,
        &fmt,
    );

    // 모든 컨트롤 원점이 정해진 뒤, TAC 높이 조정 전에 호스트 글줄을 한 번 방출한다.
    controls::place_decoration_host_text_with_storage(
        st,
        para_idx,
        para,
        next_para,
        &fmt,
        decoration_host_text_pending,
        flow_table_owns_host_text,
        styles,
        engine.dpi,
        || {
            engine.profile.get().hwp5_stored_pagination_layout()
                || engine.profile.get().hwpx_stored_layout()
        },
        storage,
    )?;

    super::composed_tail::place_with_storage(st, para_idx, para, &fmt, engine.dpi, storage)?;

    if let Some(plan) = stored_body_wide_host {
        // 최초 host의 모든 글줄이 같은 단에 실제 수용됐을 때만 원점과 끝을 확정한다.
        st.commit_stored_body_wide_host_with_storage(para_idx, para, plan, storage)?;
    }

    // TAC 표 높이 보정 (Paginator engine.rs:123-179 동일)
    // [#2319] 저장 lineseg 없는(기계생성) 문단은 스킵 — cap 의 두 축(tac_seg_total
    // 의 seg.lh, fallback 의 fmt.total_height)이 모두 lineseg/컴포즈에 표 높이가
    // 반영돼 있음을 전제한다. lineseg 없는 텍스트-host 문단에서는 fmt 가 표를
    // 모르므로 cap 이 측정 높이(예: 858px)를 텍스트 줄합(34.7px)으로 되감아
    // 서식 문서 과소분할을 만든다 (20544835 r15 재검증 −1 계열).
    if has_tac
        && !host_text_owns_tac
        && fmt.total_height > 0.0
        && !para.line_segs.is_empty()
        && st.flow_table_page_count() == page_count_before
    {
        controls::reconcile_tac_height(
            st,
            para_idx,
            para,
            next_para,
            &fmt,
            styles,
            measured_tables,
            tac_count,
            height_before,
            measured_tac_floor,
            engine.tac_flow_query(),
        );
        if let Some(bottom) = block_table_flow_bottom {
            st.restore_block_table_flow_bottom(bottom);
        }
    }

    Ok(())
}

/// 저장 사다리가 이 블록 표(글 위아래, 문단 기준)를 돌아 흐르는가 — 뒤 문단의 저장 줄이
/// 표의 저장 띠 안쪽에 있다가 같은 저장 쪽 안에서 띠 아래로 건너뛰면, 그 사다리는 표를
/// 비켜 가는 줄 위치를 담고 있으므로 그대로 따른다(36374873: 뒤 문단 첫 줄 vpos 13575 가
/// 표 띠 안, 둘째 줄 67877 이 표 아래). 뒤 문단이 띠 아래에서 시작하거나(36481164: 선언 높이로
/// 계상한 사다리) 띠 안에만 머무르는(표를 계상하지 않은 사다리) 경우는 측정 높이로 자란 표의
/// 흐름 끝이 뒤 흐름의 하한이다.
fn stored_ladder_routes_around_block_table(
    paragraphs: &[Paragraph],
    host_index: usize,
    table: &crate::model::table::Table,
) -> bool {
    use crate::renderer::float_placement::signed_hwpunit;
    if !matches!(
        table.common.vert_rel_to,
        crate::model::shape::VertRelTo::Para
    ) || !matches!(
        table.common.text_wrap,
        crate::model::shape::TextWrap::TopAndBottom
    ) {
        return true;
    }
    let Some(host_top) = paragraphs
        .get(host_index)
        .and_then(|host| host.line_segs.first())
        .filter(|line| !crate::renderer::typeset::is_synthetic_line_seg(line))
        .map(|line| i64::from(line.vertical_pos))
    else {
        return true;
    };
    let band_top = host_top + i64::from(signed_hwpunit(table.common.vertical_offset));
    let band_bottom = band_top
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    let mut inside_band = false;
    let mut previous = host_top;
    let mut previous_end = host_top;
    for paragraph in &paragraphs[host_index + 1..] {
        for (index, line) in paragraph.line_segs.iter().enumerate() {
            if crate::renderer::typeset::is_synthetic_line_seg(line) {
                return true;
            }
            let top = i64::from(line.vertical_pos);
            if top < previous {
                // 다음 저장 쪽으로 넘어갔다 — 이 쪽 안에서 띠 아래로 건너뛴 줄이 없었다. 다만 같은 문단의
                // 뒤 줄이 표가 없으면 이 쪽 띠 안에 들어갔을 줄이면, 표를 비켜 다음 쪽으로 간 것이다.
                return index > 0
                    && inside_band
                    && previous_end + i64::from(line.line_height) <= band_bottom;
            }
            previous = top;
            previous_end = top + i64::from(line.line_height) + i64::from(line.line_spacing);
            if top >= band_bottom {
                return inside_band;
            }
            inside_band = true;
        }
    }
    false
}

/// [#10019] 개체의 소유 저장 줄이 같은 문단 앞 줄 뒤에서 vpos 0 으로 되감기고, 그 앞 줄의
/// 표가 현재 쪽에 놓였는가. 한/글은 되감긴 줄을 새 쪽 첫머리에 두었으므로 그 줄의 개체도
/// 새 쪽에 속한다(issue-docs #243 pi=31: 쪽 높이 TAC 목차 표 줄 뒤 vpos 0 줄의 용지 기준
/// 전면 그림). 문단 기준 개체는 제외한다.
fn stored_reset_line_after_placed_table(
    para: &Paragraph,
    para_idx: usize,
    ctrl_idx: usize,
    current_items: &[crate::renderer::pagination::PageItem],
) -> bool {
    use crate::model::shape::VertRelTo;
    use crate::renderer::pagination::PageItem;
    // 문단 기준 세로 위치는 문단이 시작한 쪽에서 잰다. 한/글은 되감긴 줄의 문단 기준 개체를
    // 떠나는 쪽 표 아래에 남긴다(issue #8446 로고). 용지·쪽 기준 개체만 그 줄이 놓인 새 쪽을 따른다.
    let common = match para.controls.get(ctrl_idx) {
        Some(Control::Shape(shape)) => shape.common(),
        Some(Control::Picture(picture)) => &picture.common,
        Some(Control::Equation(equation)) => &equation.common,
        _ => return false,
    };
    if common.treat_as_char || common.vert_rel_to == VertRelTo::Para {
        return false;
    }
    let stored = |seg: &crate::model::paragraph::LineSeg| {
        seg.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
    };
    let Some(line) = crate::renderer::layout::control_line_seg_index(para, ctrl_idx) else {
        return false;
    };
    let (Some(previous), Some(owner)) = (
        line.checked_sub(1)
            .and_then(|index| para.line_segs.get(index)),
        para.line_segs.get(line),
    ) else {
        return false;
    };
    if !stored(previous) || !stored(owner) || owner.vertical_pos != 0 {
        return false;
    }
    // 되감김 줄에 글자처럼 취급한 표가 있으면 그 표의 #1152 가드가 새 쪽을 연다.
    // 앞 개체만 먼저 넘기면 표 경로가 쪽을 한 번 더 열어 개체만 남은 쪽이 생긴다.
    let reset_line_has_tac_table = para.controls.iter().enumerate().any(|(index, control)| {
        matches!(control, Control::Table(table) if table.common.treat_as_char)
            && crate::renderer::layout::control_line_seg_index(para, index) == Some(line)
    });
    if reset_line_has_tac_table {
        return false;
    }
    let previous_end = i64::from(previous.vertical_pos) + i64::from(previous.line_height);
    previous_end > 0
        && current_items.iter().any(|item| match item {
            PageItem::Table {
                para_index,
                control_index,
            }
            | PageItem::PartialTable {
                para_index,
                control_index,
                ..
            } => {
                *para_index == para_idx
                    && crate::renderer::layout::control_line_seg_index(para, *control_index)
                        .is_some_and(|table_line| table_line < line)
            }
            _ => false,
        })
}
