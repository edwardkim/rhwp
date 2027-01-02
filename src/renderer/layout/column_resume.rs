//! [#10177] 단 조판 이어 하기.
//!
//! 미주 단 맞춤 판정은 같은 단을 항목 하나씩 늘려 가며 여러 번 재생한다. 재생마다
//! `build_single_column` 이 단의 첫 항목부터 다시 놓으므로, 한 단에 항목이 n개면 배치가
//! n² 에 비례한다. 여기서는 항목 반복이 항목 사이에 넘기는 상태를 한곳에 모아, 앞 재생이
//! 어느 항목 직전까지 놓은 상태에서 다음 재생이 이어 갈 수 있게 한다.
//!
//! 이어 가도 되는지는 호출자가 정한다. 이 모듈은 상태를 빠짐없이 저장하고 되돌리는 일만 맡는다.
//! 상태에는 그때까지 만든 단의 렌더 노드 트리가 들어 있어 복제가 비싸다. 호출자가 남겨 둔
//! 상태를 더 쓰지 않으면 [`ColumnRestore::Taken`] 으로 넘겨 복제 없이 이어 간다.
//! 항목 반복의 상태는 세 군데에 있다.
//! - 반복 전에 선언한 가변 지역 변수: [`ColumnFlowLocals`]
//! - 엔진의 `Cell`/`RefCell` 필드: [`LayoutEngine::copy_flow_state_from`]
//! - 호출자가 넘긴 프레임과 용지 그림 목록: [`ColumnResumePoint`] 가 함께 든다.

use super::{
    paragraph_layout::ParaInlineState, EndnoteParaSource, LayoutEngine, ParaFloatLanes,
    VisibleFloatExclusion,
};
use crate::renderer::endnote_spacing::ParagraphLineBoxEnd;
use crate::renderer::height_cursor::HeightCursor;
use crate::renderer::render_tree::{PageLayoutContext, RenderNode};
use std::collections::HashMap;

/// `build_single_column` 이 항목 반복 전에 선언하고 반복 안에서 고치는 지역 변수 전부.
///
/// 이름과 순서는 함수의 선언과 같다. 반복이 항목 사이에 넘기는 지역 변수를 더하면 여기에도
/// 더해야 하고, `tests/cases/issue_10177_column_resume_contract.rs` 가 둘이 같은지 본다.
#[derive(Clone)]
pub(crate) struct ColumnFlowLocals {
    pub(super) col_node: RenderNode,
    pub(super) y_offset: f64,
    pub(super) endnote_sep_body_floor: Option<f64>,
    pub(super) pending_topbottom_post_jump: Option<(f64, i32)>,
    pub(super) para_start_y: HashMap<usize, f64>,
    pub(super) para_float_lanes: ParaFloatLanes,
    pub(super) visible_float_exclusions: Vec<VisibleFloatExclusion>,
    pub(super) para_inline_state: HashMap<usize, ParaInlineState>,
    pub(super) prev_tac_seg_applied: bool,
    pub(super) tac_seg_applied_para: Option<usize>,
    pub(super) paragraph_line_box_end: ParagraphLineBoxEnd,
    pub(super) prev_endnote_title_gap_px: f64,
    pub(super) prev_endnote_title_gap_from_continued_partial: bool,
    pub(super) pending_textless_equation_tail_gap_restore: Option<(EndnoteParaSource, f64)>,
    pub(super) fix_table_start_y: f64,
    pub(super) fix_table_visual_h: f64,
    pub(super) fix_table_host: usize,
    pub(super) fix_overlay_active: bool,
    pub(super) hcursor: HeightCursor,
    pub(super) square_beside_band: Option<(f64, i32, i32)>,
    pub(super) deferred_paragraph_spacing: HashMap<usize, f64>,
    pub(super) last_endnote_content_bottom_y: Option<f64>,
    pub(super) prev_item_first_child: usize,
    pub(super) last_endnote_para_top: Option<(usize, f64)>,
    pub(super) prev_item_ink_bottom_y: Option<f64>,
}

/// 어느 항목을 놓기 직전의 상태.
pub(crate) struct ColumnResumePoint {
    /// 이 항목부터 다시 놓는다.
    pub(crate) item_ordinal: usize,
    pub(super) engine: LayoutEngine,
    pub(super) frame: PageLayoutContext,
    pub(super) paper_images: Vec<RenderNode>,
    pub(super) locals: ColumnFlowLocals,
}

impl ColumnResumePoint {
    /// 남겨 둔 상태를 그대로 두고 쓸 복제본.
    fn duplicate(&self) -> ColumnResumePoint {
        // 필드를 더하면 여기서 컴파일이 멈춘다.
        let ColumnResumePoint {
            item_ordinal,
            engine,
            frame,
            paper_images,
            locals,
        } = self;
        ColumnResumePoint {
            item_ordinal: *item_ordinal,
            engine: engine.snapshot_flow_state(),
            frame: frame.clone(),
            paper_images: paper_images.clone(),
            locals: locals.clone(),
        }
    }
}

/// 이어 갈 상태를 넘기는 방법.
pub(crate) enum ColumnRestore<'a> {
    /// 남겨 둔 상태를 그대로 두고 복제해서 쓴다.
    Shared(&'a ColumnResumePoint),
    /// 남겨 둔 상태를 받아서 쓴다. 복제하지 않는다.
    Taken(Box<ColumnResumePoint>),
}

impl ColumnRestore<'_> {
    /// 이 항목부터 다시 놓는다.
    pub(crate) fn item_ordinal(&self) -> usize {
        match self {
            ColumnRestore::Shared(point) => point.item_ordinal,
            ColumnRestore::Taken(point) => point.item_ordinal,
        }
    }

    /// 복제하지 않고 받아서 쓰는가.
    pub(crate) fn is_taken(&self) -> bool {
        matches!(self, ColumnRestore::Taken(_))
    }

    /// 조판이 가져다 쓸 상태. 받은 것은 그대로, 빌린 것은 복제해서 준다. 어느 쪽이든 조판은
    /// 같은 코드로 되돌린다.
    pub(super) fn into_point(self) -> ColumnResumePoint {
        match self {
            ColumnRestore::Shared(point) => point.duplicate(),
            ColumnRestore::Taken(point) => *point,
        }
    }
}

/// `build_single_column` 한 번에 대한 이어 하기 요청.
#[derive(Default)]
pub(crate) struct ColumnResume<'a> {
    /// 여기서 이어 간다. `None` 이면 첫 항목부터 놓는다. 조판이 꺼내 쓴다.
    pub(crate) restore: Option<ColumnRestore<'a>>,
    /// 이 항목을 놓기 직전의 상태를 `captured` 에 남긴다.
    pub(crate) capture_at: Option<usize>,
    pub(crate) captured: Option<ColumnResumePoint>,
}

macro_rules! copy_cells {
    ($to:ident; $($field:ident),* $(,)?) => { $( $to.$field.set($field.get()); )* };
}
macro_rules! clone_ref_cells {
    ($to:ident; $($field:ident),* $(,)?) => { $( $to.$field.borrow_mut().clone_from(&$field.borrow()); )* };
}

impl LayoutEngine {
    /// 지금의 흐름 상태를 새 엔진에 담는다.
    pub(super) fn snapshot_flow_state(&self) -> LayoutEngine {
        let snapshot = LayoutEngine::new(self.dpi);
        snapshot.copy_flow_state_from(self);
        snapshot
    }

    /// `from` 의 흐름 상태를 이 엔진으로 옮긴다. 저장과 복원이 같은 함수를 쓴다.
    ///
    /// 구조 분해에 `LayoutEngine` 의 필드를 모두 적고 네 갈래로 나눈다. 테스트 빌드에만 있는
    /// 필드가 하나 있어 `..` 을 써야 하므로, 빠진 필드는 컴파일러가 아니라
    /// `tests/cases/issue_10177_column_resume_contract.rs` 가 잡는다. 새 필드는 네 갈래 가운데
    /// 하나에 넣는다.
    pub(super) fn copy_flow_state_from(&self, from: &LayoutEngine) {
        let LayoutEngine {
            // 조판 중에 바뀌지 않는 값. 엔진을 만들 때 정한다.
            dpi: _,
            exact_font_sources: _,
            horizontal_shaping_instance_requests: _,
            // `clear_layout_caches` 가 언제든 비울 수 있는 캐시. 옮기지 않아도 결과가 같고,
            // 옮기면 다른 재생의 주소를 키로 가진 항목이 따라온다.
            // 셀의 문맥 변경 여부도 캐시 소유 엔진에 남겨 둔다.
            cell_context_changed: _,
            cell_units_cache: _,
            nested_table_ptrs: _,
            stored_frame_row_plans: _,
            superseded_opening_frames: _,
            table_nested_text_flag_cache: _,
            nested_table_body_height_cache: _,
            table_row_heights: _,
            table_row_index_cache: _,
            cursor_probe_block_cache: _,
            single_line_overflow_cache: _,
            // 재생마다 호출자가 다시 주는 입력(`set_endnote_para_sources`).
            endnote_para_base: _,
            endnote_para_sources: _,
            endnote_tail_leading_hu: _,
            endnote_note_first_paras: _,
            // 흐름 상태: 값
            section_column_spacing_hu,
            show_transparent_borders,
            clip_enabled,
            cell_has_square_float,
            total_pages,
            current_page_number,
            current_page_is_section_first,
            page_border_fill_first_page_only,
            collect_cell_para_borders,
            border_box_override,
            last_item_content_bottom,
            last_item_flow_line_bottom,
            last_item_endnote_equation_tail_line_box,
            host_text_content_bottom,
            stored_textless_host_end,
            table_push_floor,
            uniform_filler_ladder,
            endnote_between_notes_hu,
            column_is_endnote_flow,
            column_carried_origin_hu,
            endnote_separator_above_hu,
            endnote_separator_below_hu,
            show_control_codes,
            show_editor_visuals,
            current_paper_width,
            current_paper_origin_x,
            header_footer_paper_frame,
            current_body_area,
            cell_object_size_frame,
            reflow_block_host_anchor,
            current_page_height,
            overflow_cell_lines,
            profile,
            use_hwp3_origin_flow_spacing_before,
            keep_continuation_column_top_spacing_before,
            reapply_snap_anchored_spacing_before,
            page_top_float_caption_spacing_para,
            unreset_column_vpos_base_hu,
            page_top_axis_restart_spacing,
            confirmed_paragraph_spacing,
            float_skipping_para,
            para_float_host_has_text,
            para_float_host_is_whitespace,
            para_float_host_spacing_before_hu,
            whitespace_float_host_line_owner,
            whitespace_host_pending_frame,
            item_flow_snap_context,
            declared_trust_allowed,
            section_tab_key,

            // 흐름 상태: 컬렉션
            auto_counter,
            numbering_state,
            hidden_header_footer,
            body_float_carve_evidence,
            file_name,
            para_border_ranges,
            paragraph_spacing_consumed,
            layout_overflows,
            layout_table_overlaps,
            hidden_empty_paras,
            pre_emitted_host_paras,
            offset_spent_hosts,
            pre_emitted_host_heights,
            pre_emitted_host_content_heights,
            active_field,
            current_footnote_area_tops,
            render_normalization,
            page_spanning_float_frames,
            whitespace_host_frames,
            hwpx_page_preview,
            // 테스트 빌드에만 있는 계수기(`table_nested_text_flag_scan_count`) 몫이다.
            ..
        } = from;
        copy_cells!(self; section_column_spacing_hu, show_transparent_borders, clip_enabled, cell_has_square_float, total_pages, current_page_number, current_page_is_section_first, page_border_fill_first_page_only, collect_cell_para_borders, border_box_override, last_item_content_bottom, last_item_flow_line_bottom, last_item_endnote_equation_tail_line_box, host_text_content_bottom, stored_textless_host_end, table_push_floor, uniform_filler_ladder, endnote_between_notes_hu, column_is_endnote_flow, column_carried_origin_hu, endnote_separator_above_hu, endnote_separator_below_hu, show_control_codes, show_editor_visuals, current_paper_width, current_paper_origin_x, header_footer_paper_frame, current_body_area, cell_object_size_frame, reflow_block_host_anchor, current_page_height, overflow_cell_lines, profile, use_hwp3_origin_flow_spacing_before, keep_continuation_column_top_spacing_before, reapply_snap_anchored_spacing_before, page_top_float_caption_spacing_para, unreset_column_vpos_base_hu, page_top_axis_restart_spacing, confirmed_paragraph_spacing, para_float_host_has_text, para_float_host_is_whitespace, para_float_host_spacing_before_hu, whitespace_float_host_line_owner, whitespace_host_pending_frame, item_flow_snap_context, declared_trust_allowed, section_tab_key);
        clone_ref_cells!(self; auto_counter, numbering_state, hidden_header_footer, body_float_carve_evidence, file_name, para_border_ranges, paragraph_spacing_consumed, layout_overflows, layout_table_overlaps, hidden_empty_paras, pre_emitted_host_paras, offset_spent_hosts, pre_emitted_host_heights, pre_emitted_host_content_heights, active_field, current_footnote_area_tops, render_normalization, page_spanning_float_frames, whitespace_host_frames, hwpx_page_preview);
        copy_cells!(self; float_skipping_para);
    }
}
