//! 블록 표의 통째 배치·분할 준비·이어받기 호출 경로.

use crate::renderer::typeset::{
    table, BlockTableContinuationContext, ComposedParagraph, FormattedParagraph, FormattedTable,
    MeasuredTable, Paragraph, ResolvedStyleSet, TypesetEngine, TypesetState,
};

use host_placement::HostPlacementConstraint;

mod computed_host_frame;
mod deferred_float;
mod entry;
pub(in crate::renderer::typeset) mod host_placement;
mod prepare;
mod rewound_host;
mod split_host;
mod unrestricted_float;
mod whole_fit;

#[derive(Clone, Copy)]
struct BlockTableInput<'a> {
    para_idx: usize,
    ctrl_idx: usize,
    para: &'a Paragraph,
    table: &'a crate::model::table::Table,
    ft: &'a FormattedTable,
    fmt: &'a FormattedParagraph,
    mt: Option<&'a MeasuredTable>,
    styles: &'a ResolvedStyleSet,
    para_start_height: f64,
    budget_para_start_height: f64,
    is_first_placed: bool,
    is_last_placed: bool,
    paragraphs_all: &'a [Paragraph],
    composed_all: &'a [ComposedParagraph],
}

/// 통째 배치 시도 뒤 분할 준비로 넘기는 값과 저장 프레임의 소유 단 식별자.
struct SplitTableEntry<'a> {
    computed_host_tail: Option<crate::renderer::typeset::paragraph::metrics::FormattedHostTail>,
    total_footnote: f64,
    next_starts_new_page: bool,
    next_rewinds_after_table: bool,
    host_spacing_total: f64,
    table_total: f64,
    stored_ordinary_rowbreak_rewind_uses_actual_footnote_boundary: bool,
    available: f64,
    declared_object_total: f64,
    native_hwp5_internal_reset_rewind_needs_anchor_resync: bool,
    placement_para_start_height: f64,
    source_host_origin: Option<f64>,
    source_anchor_splits_here: bool,
    stored_rewinding_rowbreak_uses_painted_row_footprint: bool,
    closed_source_frame_placement:
        Option<crate::renderer::float_placement::ParagraphFloatPlacement>,
    closed_source_frame_key: (usize, u16, u64),
    unconstrained_host_placement: Option<crate::renderer::float_placement::ParagraphFloatPlacement>,
    constrain_host_placement: HostPlacementConstraint<'a>,
    mt: &'a MeasuredTable,
    row_geometry_table: &'a crate::model::table::Table,
    declared_table_height: f64,
    stored_completed_row_frames: Option<crate::renderer::float_placement::StoredRowFrames>,
}

impl TypesetEngine {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn typeset_block_table(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        ctrl_idx: usize,
        para: &Paragraph,
        table: &crate::model::table::Table,
        ft: &FormattedTable,
        fmt: &FormattedParagraph,
        mt: Option<&MeasuredTable>,
        styles: &ResolvedStyleSet,
        para_start_height: f64,
        budget_para_start_height: f64,
        is_first_placed: bool,
        is_last_placed: bool,
        paragraphs_all: &[Paragraph],
        composed_all: &[ComposedParagraph],
        allow_viewport_slice: bool,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        let issue2424_profile_enabled =
            std::env::var("RHWP_2424_PROFILE").is_ok_and(|value| !value.is_empty() && value != "0");
        #[cfg(target_arch = "wasm32")]
        let issue2424_profile_enabled = false;
        let issue2424_started = issue2424_profile_enabled.then(std::time::Instant::now);
        let issue2424_pages_before = st.pages.len();

        use super::super::section::table_slice::TableCall;
        let mut call = self.table_call.borrow_mut();
        if allow_viewport_slice
            && matches!(&*call, Some(TableCall::Rejoin(p, c, _)) if (*p, *c) == (para_idx, ctrl_idx))
        {
            if let Some(TableCall::Rejoin(_, _, completed)) = call.take() {
                *st = *completed;
                if ft.strict_following_plain_text_fit && is_last_placed {
                    st.require_strict_following_text_fit();
                }
            }
            return;
        }
        let suspend = allow_viewport_slice
            && matches!(&*call, Some(TableCall::Capture(p, c)) if (*p, *c) == (para_idx, ctrl_idx));
        drop(call);
        let paused = self.typeset_block_table_inner(
            st,
            para_idx,
            ctrl_idx,
            para,
            table,
            ft,
            fmt,
            mt,
            styles,
            para_start_height,
            budget_para_start_height,
            is_first_placed,
            is_last_placed,
            paragraphs_all,
            composed_all,
            suspend,
        );
        if let Some(block) = paused {
            *self.table_call.borrow_mut() = Some(TableCall::Suspended(Box::new(block)));
            return;
        }

        if let Some(started) = issue2424_started {
            eprintln!(
                "RHWP_2424_BLOCK_TABLE_PROFILE section={} para={} control={} rows={} elapsed_ms={:.3} pages_added={}",
                st.section_index,
                para_idx,
                ctrl_idx,
                table.row_count,
                started.elapsed().as_secs_f64() * 1000.0,
                st.pages.len().saturating_sub(issue2424_pages_before),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn typeset_block_table_inner(
        &self,
        st: &mut TypesetState,
        para_idx: usize,
        ctrl_idx: usize,
        para: &Paragraph,
        table: &crate::model::table::Table,
        ft: &FormattedTable,
        fmt: &FormattedParagraph,
        mt: Option<&MeasuredTable>,
        styles: &ResolvedStyleSet,
        para_start_height: f64,
        // [Task #1860] 예산 전용 참 para_start(문단의 참 시작 흐름 높이). 대부분
        // para_start_height 와 같으나, 지연 co-anchored 배치에선 para_start_height 가
        // 라이브 current_height(선행 캡션 반영)라 out-of-flow float 예산이 이중차감된다.
        // 렌더 위치는 para_start_height, 빈-host float 예산만 이 값을 쓴다.
        budget_para_start_height: f64,
        is_first_placed: bool,
        is_last_placed: bool,
        // [Task #1753] 지연 이월 직전 후속 문단 prefill 용 전체 슬라이스.
        paragraphs_all: &[Paragraph],
        composed_all: &[ComposedParagraph],
        suspend_before_drain: bool,
    ) -> Option<BlockTableContinuationContext> {
        let input = BlockTableInput {
            para_idx,
            ctrl_idx,
            para,
            table,
            ft,
            fmt,
            mt,
            styles,
            para_start_height,
            budget_para_start_height,
            is_first_placed,
            is_last_placed,
            paragraphs_all,
            composed_all,
        };
        let entry = self.prepare_block_table_entry(st, input)?;
        let (mut context, source) = self.prepare_block_table_continuation(st, input, entry);
        if context.flow_state.take_block_table_restart(para_idx) {
            *st = context.into_flow_state();
            // [#8652] 호스트와 표를 다음 쪽에서 처음부터 다시 준비한다.
            let start = st.current_height;
            return self.typeset_block_table_inner(
                st,
                para_idx,
                ctrl_idx,
                para,
                table,
                ft,
                fmt,
                mt,
                styles,
                start,
                start,
                is_first_placed,
                is_last_placed,
                paragraphs_all,
                composed_all,
                suspend_before_drain,
            );
        }
        if suspend_before_drain {
            return Some(context);
        }
        self.drain_block_table_continuation(st, context, source);
        if ft.strict_following_plain_text_fit && is_last_placed {
            st.require_strict_following_text_fit();
        }
        None
    }
}
