//! 쪽/단의 확정·전이·초기화. 기존 실행 순서를 보존한다.
use super::data::StateView;
use super::Revised;
use crate::renderer::typeset::{
    hwpunit_to_px, ColumnContent, ColumnType, Control, PageContent, PageItem, PageLayoutInfo,
    Paragraph, ResolvedStyleSet, TypesetState,
};
impl TypesetState {
    pub(in crate::renderer::typeset) fn new(
        layout: PageLayoutInfo,
        col_count: u16,
        section_index: usize,
        footnote_separator_overhead: f64,
        footnote_between_notes_margin: f64,
        column_type: ColumnType,
    ) -> Self {
        Self {
            data: Revised::new(StateView {
                pages: Vec::new(),
                current_items: Vec::new(),
                saved_empty_run: None,
                empty_prefix_consumed_reset: false,
                paragraph_fragment_content_bottoms: Default::default(),
                current_height: 0.0,
                current_start_height: 0.0,
                stored_initial_column_band: 0.0,
                current_endnote_flow: false,
                column_had_compact_endnote_rewind: false,
                prev_body_bottom_vpos: None,
                flow_underrun: 0.0,
                hangul2024_reclaimed: 0.0,
                hangul2024_spill_para: None,
                stored_ladder_spacing_omitted: false,
                omit_fresh_recalc_doc: false,
                ladder_band_floor: 0.0,
                block_table_growth_page: None,
                current_ladder_band_tables: Vec::new(),
                current_column: 0,
                col_count,
                layout,
                section_index,
                square_band_bottom: 0.0,
                square_band_top: None,
                square_band_source_pen: None,
                current_footnote_height: 0.0,
                footnote_placement: Default::default(),
                footnote_frames: Vec::new(),
                deferred_body_footnotes: Vec::new(),
                own_line_notes: Vec::new(),
                note_refold: None,
                line_registered_notes: std::collections::HashSet::new(),
                current_footnote_body_bottom_reserved: false,
                deferred_hwpx_note_body: false,
                flow_shifted_from_stored_pages: std::cell::Cell::new(false),
                current_bottom_fixed_exclusion: 0.0,
                bottom_fixed_consumed_flow: 0.0,
                current_bottom_fixed_band_bottom: 0.0,
                page_has_page_abs_top_table: false,
                defer_host_line_item_para: None,
                is_first_footnote_on_page: true,
                current_page_has_footnote_separator: false,
                footnote_separator_overhead,
                footnote_between_notes_margin,
                current_zone_y_offset: 0.0,
                current_zone_layout: None,
                on_first_multicolumn_page: false,
                pending_body_wide_top_reserve: 0.0,
                stored_square_section_flow: false,
                visible_float_exclusions: Vec::new(),
                page_anchored_bands: Vec::new(),
                page_band_flow_starts: std::collections::HashMap::new(),
                unstored_square_boxes: Vec::new(),
                side_wrap_exclusions: std::collections::BTreeMap::new(),
                unwitnessed_side_wraps: std::collections::BTreeSet::new(),
                inline_placements: std::collections::HashMap::new(),
                inline_flow_plans: std::collections::HashMap::new(),
                paragraph_origins: Default::default(),
                computed_paragraphs: Default::default(),
                pending_paragraph_origins: Vec::new(),
                stored_paragraph_flow_ends: std::collections::HashMap::new(),
                host_compositions: std::collections::HashMap::new(),
                stored_column_top_spacings: std::collections::HashMap::new(),
                paragraph_float_placements: std::collections::HashMap::new(),
                float_pushed_line_spacings: std::collections::HashMap::new(),
                inline_box_flow_bottom: 0.0,
                deferred_table_controls: Vec::new(),
                deferred_column_shapes: Vec::new(),
                deferred_table_successor_start: None,
                page_band_host_line: None,
                pending_table_terminal_gap: None,
                deferred_next_page_square_pictures: Vec::new(),
                page_start_square_pictures: Vec::new(),
                cascaded_pile_pictures: std::collections::VecDeque::new(),
                page_start_pile_pictures: Vec::new(),
                deferred_next_page_stored_frames: Vec::new(),
                stored_reset_note_fragments: Vec::new(),
                deferred_next_column_stored_frames: Vec::new(),
                deferred_source_frame_body_pages: std::collections::HashMap::new(),
                page_start_stored_frames: Vec::new(),
                fragment_queued_table_footnotes: std::collections::HashSet::new(),
                reset_vpos_after_queued_table_footnote_page: false,
                prefilled_paras: std::collections::HashSet::new(),
                prefilled_line_prefixes: std::collections::HashMap::new(),
                pre_emitted_host_paras: std::collections::HashSet::new(),
                offset_spent_hosts: std::collections::HashSet::new(),
                pre_emitted_host_tails: std::collections::HashMap::new(),
                restart_block_table_para: None,
                pre_emitted_host_heights: std::collections::HashMap::new(),
                pre_emitted_host_content_heights: std::collections::HashMap::new(),
                skip_safety_margin_once: false,
                tail_saved_bounds_once: None,
                strict_plain_text_fit_after_empty_host_float_once: false,
                profile: Default::default(),
                has_stored_line_segs: false,
                hide_empty_line: false,
                hidden_empty_lines: 0,
                hidden_line_reflow_active: false,
                hidden_empty_page_idx: usize::MAX,
                hidden_empty_paras: std::collections::HashSet::new(),
                page_tail_spilled_floats: std::collections::HashSet::new(),
                endnotes: Vec::new(),
                endnote_paragraphs: Default::default(),
                reissued_endnote_rows: std::collections::HashMap::new(),
                endnote_para_sources: Vec::new(),
                endnote_para_base: None,
                endnote_measured_tables: Vec::new(),
                endnote_between_notes_hu: 0,
                endnote_separator_above_hu: 0,
                endnote_separator_below_hu: 0,
                wrap_around_cs: -1,
                wrap_synth_rects: Vec::new(),
                wrap_around_sw: -1,
                wrap_around_table_para: 0,
                wrap_around_any_seg: false,
                wrap_around_stored_flow: false,
                stored_flow_wrap_host: None,
                wrap_around_derived_band: false,
                behind_float_table_para: None,
                next_para_first_stored_vpos: None,
                prev_para_stored_end_vpos: None,
                stored_ladder_keeps_empty_line: false,
                next_para_lane_probe: None,
                next_para_is_empty_float_table_anchor: false,
                next_para_is_plain_text: false,
                behind_pending_absorbs: Vec::new(),
                overlay_shape_shortcut_para: None,
                pending_overlay_continuations: Vec::new(),
                current_column_overlay_continuations: Vec::new(),
                current_column_overlay_cuts: Vec::new(),
                current_column_wrap_around_paras: Vec::new(),
                current_column_wrap_anchors: std::collections::HashMap::new(),
                current_zone_column_type: column_type,
                current_zone_design_spacing_px: 0.0,
                current_zone_plain_text: false,
                vpos_page_base: None,
                stored_paragraph_boundary_carry: None,
                vpos_lazy_base: None,
                vpos_stored_column_origin: None,
                vpos_page_base_stored: false,
                vpos_ladder_dirty: false,
                vpos_compacted_stored_delta: 0.0,
                vpos_snapped_flow_start: None,
                vpos_snapped_flow_page: None,
                rejected_stored_forward_origin: None,
                vpos_rejected_gap_hu: 0,
                synthetic_forward_rejected_hu: 0,
                vpos_rebased_after_unstored_forward: false,
                vpos_prev_layout_para: None,
                vpos_prev_partial_table: false,
                vpos_col_anchor: 0.0,
                skip_spacing_before_prededuct: false,
                vpos_prev_trimmed_sb_px: 0.0,
            }),
        }
    }

    /// [#2424] page-flow state를 continuation context로 이동할 때 잠시 남겨둘 빈 자리.
    /// context drain 직후 원래 state로 교체되며 placeholder 자체는 조판에 사용되지 않는다.
    pub(in crate::renderer::typeset) fn transfer_placeholder(&self) -> Self {
        Self::new(
            self.data.layout.clone(),
            self.data.col_count,
            self.data.section_index,
            self.data.footnote_separator_overhead,
            self.data.footnote_between_notes_margin,
            self.data.current_zone_column_type,
        )
    }

    /// [Task #1027 Stage D] 컬럼 경계에서 vpos 스냅 상태 초기화.
    /// 렌더러 build_single_column 진입 정합: page/lazy base·prev 초기화,
    /// anchor 를 현 current_height(컬럼 시작값)로 설정.
    pub(in crate::renderer::typeset) fn reset_vpos_cursor(&mut self) {
        self.data.stored_paragraph_boundary_carry = None;
        self.data.vpos_prev_trimmed_sb_px = 0.0;
        self.data.vpos_page_base = None;
        self.data.vpos_lazy_base = None;
        self.data.vpos_stored_column_origin = None;
        self.data.empty_prefix_consumed_reset = false;
        self.data.vpos_page_base_stored = false;
        self.data.vpos_ladder_dirty = false;
        self.data.vpos_compacted_stored_delta = 0.0;
        self.data.rejected_stored_forward_origin = None;
        self.data.vpos_rejected_gap_hu = 0;
        self.data.synthetic_forward_rejected_hu = 0;
        self.data.vpos_rebased_after_unstored_forward = false;
        self.data.vpos_prev_layout_para = None;
        self.data.vpos_prev_partial_table = false;
        self.data.vpos_col_anchor = self.data.current_height;
    }

    /// [#8660] 쪽 영역 안 제한 개체의 다음 쪽 이월 판정에 쓸 기준 문단 위 끝 y.
    ///
    /// 한컴이 저장한 첫 줄 위치(`vertical_pos`)가 있으면 흐름 누적과 저장 위치 중 작은
    /// 쪽을 쓴다. 어울림 표 옆 글줄처럼 흐름 누적이 한컴보다 커지는 경우가 있다(실측 33px).
    /// 저장 줄이 없는 문서는 rhwp 가 다시 조판한 흐름 위치를 쓰되, 이 단에서 기준 문단
    /// 앞에 놓인 항목이 모두 문단 항목(글줄·글자처럼 개체)일 때만 쓴다. 앞에 떠 있는
    /// 표·개체 항목이 있으면 그 둘레 글 흐름 재계산이 한컴과 어긋날 수 있어(실측 14~70px)
    /// 이월을 판정하지 않고 기존 같은 쪽 하단 끌어올림을 유지한다.
    pub(in crate::renderer::typeset) fn restricted_object_host_top(
        &self,
        para_index: usize,
        para: &Paragraph,
        flow_y: f64,
        dpi: f64,
    ) -> Option<f64> {
        let profile = &self.data.profile;
        if profile.session_edited() {
            // 편집 후에는 앞 문단의 변경으로 저장 vpos가 더 이상 현재 쪽 원점이
            // 아니다. 보통 문단과 표 호스트가 수용한 같은 조판 흐름 원점을 쓴다.
            // 개체의 쪽 영역 제한 속성 자체는 편집 여부로 해제되지 않는다.
            return flow_y.is_finite().then_some(flow_y);
        }
        let stored_layout = profile.hwp5_stored_pagination_layout() || profile.hwpx_stored_layout();
        // 저장기가 편집 줄에 붙인 구현용 LineSeg의 vpos는 문단 내부 좌표다.
        // 이를 실제 저장 쪽 좌표로 재사용하면 재열기 때 앵커가 쪽 위로 이동한다.
        let stored_line = para
            .line_segs
            .iter()
            .find(|line| !crate::renderer::typeset::is_synthetic_line_seg(line));
        if let (true, Some(seg)) = (stored_layout, stored_line) {
            // 저장 원점(`vpos_page_base`)은 단의 흐름 기준점(`vpos_col_anchor`)에 놓인다. 쪽
            // 첫머리를 앞 쪽에서 이월한 개체가 차지하면 그 기준점은 0 이 아니다(2006 동해명칭
            // 보고서 22쪽: 이월 그림 793.2px 아래 첫 문단 vpos 59491 이 원점, 다음 그림의 기준
            // 문단 pi=266 vpos 64491 은 66.7px 이 아니라 859.9px).
            let column_anchor = if self.data.vpos_page_base.is_some() {
                self.data.vpos_col_anchor
            } else {
                0.0
            };
            let stored_y = column_anchor
                + crate::renderer::hwpunit_to_px(
                    seg.vertical_pos
                        .saturating_sub(self.data.vpos_page_base.unwrap_or(0)),
                    dpi,
                );
            return (stored_y.is_finite() && stored_y >= 0.0).then(|| flow_y.min(stored_y));
        }
        if stored_line.is_some() {
            return None;
        }
        let text_only_before = self
            .data
            .current_items
            .iter()
            .filter(|item| item.para_index() < para_index)
            .all(|item| {
                matches!(
                    item,
                    crate::renderer::pagination::PageItem::FullParagraph { .. }
                        | crate::renderer::pagination::PageItem::PartialParagraph { .. }
                )
            });
        text_only_before.then_some(flow_y)
    }

    /// 사용 가능한 본문 높이 (각주, 존 오프셋 차감)
    pub(in crate::renderer::typeset) fn available_height(&self) -> f64 {
        let base = self.base_available_height();
        let footnote_penalty = self.data.current_footnote_height.max(0.0);
        let available = (base
            - footnote_penalty
            - self.data.current_zone_y_offset
            - self.data.current_bottom_fixed_exclusion)
            .max(0.0);
        let available = if self.data.profile.hwpx_stored_layout()
            && self.data.deferred_hwpx_note_body
            && self.data.current_footnote_height > 0.0
        {
            // HWPX의 FootnoteArea는 본문 하단에서 위로 자리를 차지한다.
            // 본문을 각주 영역 안으로 허용하지 않는다.
            // 측정과 줄 분할이 같은 물리 경계를 쓴다.
            available.min(
                (base
                    - self.data.current_footnote_height
                    - self.data.current_zone_y_offset
                    - self.data.current_bottom_fixed_exclusion)
                    .max(0.0),
            )
        } else {
            available
        };
        // [#3707 진단] 가용 높이의 차감 내역과 최종 물리 경계를 함께 기록한다.
        if std::env::var("RHWP_DIAG_AVAIL").is_ok() {
            eprintln!(
                "DIAG_AVAIL base={:.1} fn_h={:.1} penalty={:.1} zone_y={:.1} bottom_fixed={:.1} → {:.1}",
                base,
                self.data.current_footnote_height,
                footnote_penalty,
                self.data.current_zone_y_offset,
                self.data.current_bottom_fixed_exclusion,
                available,
            );
        }
        available
    }

    /// 본문 영역 위끝(용지 기준 px).
    pub(in crate::renderer::typeset) fn body_top(&self) -> f64 {
        self.data.layout.body_area.y
    }

    /// 용지 높이(px).
    pub(in crate::renderer::typeset) fn page_height(&self) -> f64 {
        self.data.layout.page_height
    }

    /// 기본 가용 높이 (각주/존 미차감)
    pub(in crate::renderer::typeset) fn base_available_height(&self) -> f64 {
        self.data.layout.physical_body_height() + self.endnote_flow_tolerance()
    }

    pub(in crate::renderer::typeset) fn endnote_flow_tolerance(&self) -> f64 {
        // HWP3 원본의 미주는 물리 단에서 분할한다. 본문 끝줄에 붙는
        // 한글97 허용치를 더하면 미주 한 줄을 앞 단에 수용할 수 있다.
        if self.data.current_endnote_flow && !self.data.profile.hwp3_native_layout() {
            self.data.layout.pagination_tolerance_px
        } else {
            0.0
        }
    }

    /// 동일 표의 terminal fragment가 아직 current column에 있는지, 직전에 flush된
    /// page에 있는지 구분한다. `Some(true)`는 current, `Some(false)`는 flushed다.
    pub(in crate::renderer::typeset) fn table_host_terminal_fragment_placement(
        &self,
        para_index: usize,
        control_index: usize,
        row_count: u16,
    ) -> Option<bool> {
        let is_terminal = |item: &PageItem| match item {
            PageItem::Table {
                para_index: item_para_index,
                control_index: item_control_index,
            } => *item_para_index == para_index && *item_control_index == control_index,
            PageItem::PartialTable {
                para_index: item_para_index,
                control_index: item_control_index,
                end_row,
                end_cut,
                ..
            } => {
                *item_para_index == para_index
                    && *item_control_index == control_index
                    && *end_row == usize::from(row_count)
                    && end_cut.is_empty()
            }
            _ => false,
        };

        if self.data.current_items.iter().any(&is_terminal) {
            return Some(true);
        }
        self.data
            .pages
            .iter()
            .rev()
            .flat_map(|page| page.column_contents.iter().rev())
            .flat_map(|column| column.items.iter().rev())
            .any(is_terminal)
            .then_some(false)
    }

    /// [#4090] Square 어울림 밴드 종료 — 흐름을 밴드 바닥으로 스냅한다.
    ///
    /// 한글은 어울림 개체 옆으로 글을 흘리되 **개체 바닥까지만** 흘리고 그 아래는
    /// 전폭으로 복귀한다. 밴드 안에서는 흐름이 글줄만큼만 전진하므로, 밴드를 벗어날
    /// 때(또는 쪽이 끝날 때) 개체 높이를 반영해 끌어올려야 후속 내용이 개체 안으로
    /// 들어가지 않는다.
    pub(in crate::renderer::typeset) fn close_square_band(&mut self) {
        if self.data.square_band_bottom > 0.0 {
            self.data.current_height = self.data.current_height.max(self.data.square_band_bottom);
            self.data.square_band_bottom = 0.0;
            self.data.square_band_top = None;
            self.data.square_band_source_pen = None;
        }
    }

    /// 실제로 현재 단에 방출한 그림만 등록한다. 미래/다른 쪽의 그림은 예약하지 않는다.
    ///
    /// [#8282] 어울림 도형은 저장 줄이 없는 host 의 것만 등록한다. 저장 host 의 뒤 문단
    /// 위치는 저장 vpos 가 증언하므로(`register_page_anchored_square_table` 과 같은 계약)
    /// 저장 경로는 바꾸지 않는다.
    pub(in crate::renderer::typeset) fn register_side_wrap_picture(
        &mut self,
        para_index: usize,
        control_index: usize,
        para: &Paragraph,
        paragraph_top: Option<f64>,
        styles: &ResolvedStyleSet,
    ) {
        let common = match para.controls.get(control_index) {
            Some(Control::Picture(picture)) => &picture.common,
            Some(Control::Shape(shape)) if crate::renderer::para_has_no_stored_line_segs(para) => {
                shape.common()
            }
            _ => return,
        };
        if common.vert_rel_to == crate::model::shape::VertRelTo::Para && paragraph_top.is_none() {
            // 배치 소유자가 아직 문단 원점을 전달하지 않은 경로는 원시 vpos로 추정하지 않는다.
            return;
        }
        if !self.data.current_items.iter().any(|item| {
            matches!(item, PageItem::Shape { para_index: pi, control_index: ci }
            if *pi == para_index && *ci == control_index)
        }) {
            return;
        }
        let column = self.inline_flow_column();
        let style = styles.para_styles.get(para.para_shape_id as usize);
        let left = style.map_or(0.0, |s| s.margin_left);
        let right = style.map_or(0.0, |s| s.margin_right);
        let container = crate::renderer::page_layout::LayoutRect {
            x: column.x + left,
            width: (column.width - left - right).max(0.0),
            ..column
        };
        let paper = crate::renderer::page_layout::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.data.layout.page_width,
            height: self.data.layout.page_height,
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: &container,
            column: &column,
            body: &self.data.layout.body_area,
            paper: &paper,
            paragraph_y: column.y + paragraph_top.unwrap_or(0.0),
            alignment: style.map_or(crate::model::style::Alignment::Left, |s| s.alignment),
            dpi: self.data.layout.dpi,
            page_number: 0,
        };
        let exclusion = match &para.controls[control_index] {
            Control::Picture(picture) => {
                frame.picture_exclusion(picture, para, control_index, styles)
            }
            Control::Shape(shape) => frame.shape_exclusion(shape),
            _ => None,
        };
        if let Some(exclusion) = exclusion {
            if crate::renderer::para_has_no_stored_line_segs(para) {
                self.data
                    .unwitnessed_side_wraps
                    .insert((para_index, control_index));
            }
            self.data
                .side_wrap_exclusions
                .insert((para_index, control_index), exclusion);
        }
    }

    /// 같은 쪽/단에 실제로 배치한 그림 프레임이 후속 문단의 저장 차선을 소유하는가.
    /// 원본 줄 전체가 같은 차선을 쓰고 실제 배제 상자의 세로 밴드와 교차할 때만
    /// 기존 wrap-anchor 경로로 전달한다. 폭만 같은 다른 그림·다른 쪽의 그림은 제외한다.
    pub(in crate::renderer::typeset) fn register_stored_side_wrap_anchor_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        para_index: usize,
        para: &Paragraph,
        storage: &S,
    ) -> Result<(), S::Error> {
        use crate::model::paragraph::LineSeg;
        let rows = &para.line_segs;
        let Some(first) = rows.first() else {
            return Ok(());
        };
        if self
            .data
            .current_column_wrap_anchors
            .contains_key(&para_index)
            || rows.iter().any(|row| {
                row.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || !row.is_first_segment()
                    || !row.is_last_segment()
                    || row.column_start != first.column_start
                    || row.segment_width != first.segment_width
            })
            || rows
                .windows(2)
                .any(|pair| pair[0].vertical_pos >= pair[1].vertical_pos)
        {
            return Ok(());
        }
        let Some(base) = self.data.vpos_page_base.or(self.data.vpos_lazy_base) else {
            return Ok(());
        };
        let column = self.inline_flow_column();
        let hu = |px| crate::renderer::px_to_hwpunit(px, self.data.layout.dpi);
        let column_left = hu(column.x);
        let column_width = hu(column.width);
        let origin = hu(column.y) + hu(self.data.vpos_col_anchor);
        let Some(end) = first.column_start.checked_add(first.segment_width) else {
            return Ok(());
        };
        if first.column_start < 0 || first.segment_width <= 0 || end > column_width {
            return Ok(());
        }
        let anchor = self
            .data
            .side_wrap_exclusions
            .iter()
            .find_map(|(&(host, control), frame)| {
                if self.data.unwitnessed_side_wraps.contains(&(host, control)) {
                    return None;
                }
                // 같은 물리 경계의 HU 변환에서 생기는 1HU 정수 반올림만 허용한다.
                let left_lane = first.column_start == 0
                    && (column_left + end).abs_diff(frame.horizontal.start) <= 1;
                let right_lane = end == column_width
                    && (column_left + first.column_start).abs_diff(frame.horizontal.end) <= 1;
                let shares_band = rows.iter().all(|row| {
                    let top = origin.saturating_add(row.vertical_pos.saturating_sub(base));
                    top < frame.vertical.end
                        && frame.vertical.start < top.saturating_add(row.line_height.max(1))
                });
                ((left_lane || right_lane) && shares_band).then_some(
                    crate::renderer::pagination::WrapAnchorRef {
                        anchor_para_index: host,
                        anchor_cs: first.column_start,
                        anchor_sw: first.segment_width,
                        band_y_range: None,
                        host_line_start: None,
                    },
                )
            });
        if let Some(anchor) = anchor {
            storage.insert_map(
                &mut self.data.current_column_wrap_anchors,
                para_index,
                anchor,
            )?;
        }
        Ok(())
    }

    /// [#7696] 쪽·종이 기준 자리차지(TopAndBottom) 그림·도형의 바깥 여백 포함 세로 밴드를
    /// 현재 단의 흐름 배제 구간으로 등록한다.
    ///
    /// 자리차지 개체는 위치와 무관하게 그 세로 구간에서 본문을 받지 않는다. 문단 기준 개체는
    /// 흐름 전진(pushdown)으로 계상되지만, 쪽·종이 기준 개체는 흐름 밖의 절대 위치라 흐름이
    /// 밴드에 들어와도 아무도 밀어내지 않았다. 한/글은 밴드 안에서 시작하는 문단을 밴드 아래로
    /// 보내고, 밴드가 본문 아래까지 이어지면 다음 쪽으로 보낸다(hwpspec 구역 3 표제 쪽:
    /// 종이 기준 그림 아래 빈 문단의 저장 vpos 가 그림 하단과 같고 정본은 다음 쪽에 둔다).
    ///
    /// 실제로 현재 단에 방출한 개체만, 현재 단과 가로로 겹칠 때만 등록한다.
    pub(in crate::renderer::typeset) fn register_page_anchored_topbottom_band(
        &mut self,
        para_index: usize,
        control_index: usize,
        para: &Paragraph,
    ) {
        let Some(control) = para.controls.get(control_index) else {
            return;
        };
        if !self.data.current_items.iter().any(|item| {
            matches!(item, PageItem::Shape { para_index: pi, control_index: ci }
            if *pi == para_index && *ci == control_index)
        }) {
            return;
        }
        let column = self.inline_flow_column();
        let paper = crate::renderer::page_layout::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.data.layout.page_width,
            height: self.data.layout.page_height,
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: &column,
            column: &column,
            body: &self.data.layout.body_area,
            paper: &paper,
            paragraph_y: column.y,
            alignment: crate::model::style::Alignment::Left,
            dpi: self.data.layout.dpi,
            page_number: 0,
        };
        let Some((top, bottom)) = frame.page_anchored_topbottom_band(control) else {
            return;
        };
        let (top, bottom) = (top - column.y, bottom - column.y);
        if bottom <= self.data.current_height + 0.5 {
            return;
        }
        self.data
            .page_anchored_bands
            .push(crate::renderer::typeset::VisibleFloatExclusion {
                para_index,
                table_index: None,
                top,
                bottom,
            });
    }

    /// [#9274] 쪽·종이 기준 자리차지 표의 밴드 `(top, bottom)` — 현재 단 위끝 기준 px.
    /// 그림 밴드와 같은 틀(`ObjectPlacementFrame`)에서 계산한다.
    pub(in crate::renderer::typeset) fn page_anchored_table_band(
        &self,
        table: &crate::model::table::Table,
    ) -> Option<(f64, f64)> {
        let column = self.inline_flow_column();
        let paper = crate::renderer::page_layout::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.data.layout.page_width,
            height: self.data.layout.page_height,
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: &column,
            column: &column,
            body: &self.data.layout.body_area,
            paper: &paper,
            paragraph_y: column.y,
            alignment: crate::model::style::Alignment::Left,
            dpi: self.data.layout.dpi,
            page_number: 0,
        };
        let (top, bottom) = frame.page_anchored_topbottom_table_band(table)?;
        Some((top - column.y, bottom - column.y))
    }

    /// [#9274] host 줄이 닿지 않은 쪽·종이 기준 자리차지 표 밴드를 뒤 문단의 시작 판정에 싣는다.
    pub(in crate::renderer::typeset) fn push_page_anchored_band(
        &mut self,
        para_index: usize,
        top: f64,
        bottom: f64,
    ) {
        self.data
            .page_anchored_bands
            .push(crate::renderer::typeset::VisibleFloatExclusion {
                para_index,
                table_index: None,
                top,
                bottom,
            });
    }

    /// 문단 자기 쪽·종이 기준 자리차지 개체의 밴드도 그 문단의 첫 줄을 민다. 개체는 문단
    /// 흐름 뒤에 방출되므로(`place_paragraph_controls`) 방출 전 첫 줄 시작 판정에 먼저
    /// 싣는다. 위치가 문단 흐름과 무관해 지금 쪽의 상자가 그대로 확정 상자다. 한/글 저장
    /// 사다리: 6500000-201700118 부록 앵커 빈 문단의 첫 줄 vpos 57964 = 종이 오프셋
    /// 10684 + 높이 57200 − 본문 위 9920, 같은 형상 다음 그림 58100 = 10620 + 57400 − 9920.
    pub(in crate::renderer::typeset) fn register_own_page_anchored_topbottom_bands(
        &mut self,
        para_index: usize,
        para: &Paragraph,
    ) {
        let column = self.inline_flow_column();
        let paper = crate::renderer::page_layout::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.data.layout.page_width,
            height: self.data.layout.page_height,
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: &column,
            column: &column,
            body: &self.data.layout.body_area,
            paper: &paper,
            paragraph_y: column.y,
            alignment: crate::model::style::Alignment::Left,
            dpi: self.data.layout.dpi,
            page_number: 0,
        };
        let current_height = self.data.current_height;
        // 떠나는 쪽 말미에 남긴 개체(#7696 spill)는 이 쪽에 밴드가 없다.
        let spilled = &self.data.page_tail_spilled_floats;
        let bands: Vec<_> = para
            .controls
            .iter()
            .enumerate()
            .filter(|(ci, _)| !spilled.contains(&(para_index, *ci)))
            .filter_map(|(_, control)| frame.page_anchored_topbottom_band(control))
            .map(|(top, bottom)| (top - column.y, bottom - column.y))
            .filter(|(_, bottom)| *bottom > current_height + 0.5)
            .collect();
        for (top, bottom) in bands {
            self.data
                .page_anchored_bands
                .push(crate::renderer::typeset::VisibleFloatExclusion {
                    para_index,
                    table_index: None,
                    top,
                    bottom,
                });
        }
    }

    /// [#8481] 쪽 첫 문단의 저장 줄이 **같은 저장 쪽의 뒤 문단**이 품은 쪽·종이 기준 자리차지
    /// 개체의 밴드 아래끝에서 시작하면, 그 밴드를 쪽 머리 문단의 시작 판정에 먼저 싣는다.
    ///
    /// 쪽·종이 기준 개체의 상자는 host 문단의 흐름 위치와 무관하게 그 쪽의 절대 위치에 놓인다.
    /// 한/글은 host 가 쪽 중간에 있어도 쪽 머리의 밴드에서 앞 문단을 밴드 아래로 보낸다.
    /// 저장 사다리: 1490000-201900079 9쪽 「그림 목차」(pi=127) 제목 상자 — 종이 오프셋 7654 +
    /// 높이 4801 + 바깥 아래 2835 − 본문 위 11625 = 3665, 쪽 첫 문단(pi=111) 첫 줄 vpos 3668.
    ///
    /// 뒤 문단이 이 쪽에 놓인다는 근거는 저장 줄뿐이므로, 저장 쪽 안에서(첫 줄 vpos 가
    /// 되감기지 않는 동안) 찾은 밴드가 단 위끝을 덮고 아래끝이 쪽 첫 저장 줄과 1px 안에서
    /// 같을 때만 싣는다. 저장 줄이 없거나 맞지 않는 입력은 종전처럼 host 방출 뒤에만 민다.
    pub(in crate::renderer::typeset) fn register_stored_later_host_page_anchored_bands(
        &mut self,
        para_index: usize,
        paragraphs: &[Paragraph],
    ) {
        if !self.data.current_items.is_empty()
            || self.data.current_height > 0.5
            || !(self.data.profile.hwp5_stored_pagination_layout()
                || self.data.profile.hwpx_stored_layout())
        {
            return;
        }
        let Some(first_vpos) = paragraphs
            .get(para_index)
            .and_then(|para| para.line_segs.first())
            .map(|seg| seg.vertical_pos)
            .filter(|vpos| *vpos > 0)
        else {
            return;
        };
        let dpi = self.data.layout.dpi;
        let first_y = crate::renderer::hwpunit_to_px(first_vpos, dpi);
        let column = self.inline_flow_column();
        let paper = crate::renderer::page_layout::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.data.layout.page_width,
            height: self.data.layout.page_height,
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: &column,
            column: &column,
            body: &self.data.layout.body_area,
            paper: &paper,
            paragraph_y: column.y,
            alignment: crate::model::style::Alignment::Left,
            dpi,
            page_number: 0,
        };
        let mut found = Vec::new();
        let mut prev_vpos = paragraphs[para_index]
            .line_segs
            .iter()
            .map(|seg| seg.vertical_pos)
            .max()
            .unwrap_or(first_vpos);
        if paragraphs[para_index]
            .line_segs
            .windows(2)
            .any(|pair| pair[1].vertical_pos <= pair[0].vertical_pos)
        {
            return;
        }
        for (host_index, host) in paragraphs.iter().enumerate().skip(para_index + 1) {
            let Some(host_first) = host.line_segs.first().map(|seg| seg.vertical_pos) else {
                break;
            };
            // 첫 줄이 되감기면 다음 저장 쪽이다.
            if host_first <= prev_vpos {
                break;
            }
            for control in &host.controls {
                let Some((top, bottom)) = frame.page_anchored_topbottom_band(control) else {
                    continue;
                };
                let (top, bottom) = (top - column.y, bottom - column.y);
                if top <= 0.5 && (bottom - first_y).abs() <= 1.0 {
                    found.push((host_index, top, bottom));
                }
            }
            if host
                .line_segs
                .windows(2)
                .any(|pair| pair[1].vertical_pos <= pair[0].vertical_pos)
            {
                break;
            }
            prev_vpos = host
                .line_segs
                .last()
                .map_or(host_first, |seg| seg.vertical_pos);
        }
        for (host_index, top, bottom) in found {
            self.data
                .page_anchored_bands
                .push(crate::renderer::typeset::VisibleFloatExclusion {
                    para_index: host_index,
                    table_index: None,
                    top,
                    bottom,
                });
        }
    }

    /// [#7548] 저장 줄이 없는 host 의 쪽·종이 기준 어울림 표를 뒤 재조판 문단의 배제
    /// 영역으로 등록한다. 뒤 문단의 측정(`typeset_inline_flow`)과 배치(layout 의
    /// `inline_flow_plans` 소비)가 이 한 상자로 만든 같은 줄 구성을 쓴다. 저장 host 의
    /// 뒤 문단 위치는 저장 vpos 가 증언하므로 등록하지 않는다(저장 경로 무변화).
    pub(in crate::renderer::typeset) fn register_page_anchored_square_table(
        &mut self,
        para_index: usize,
        control_index: usize,
        para: &Paragraph,
        table: &crate::model::table::Table,
    ) {
        match self.register_page_anchored_square_table_with_storage(
            para_index,
            control_index,
            para,
            table,
            &crate::storage::Unbounded,
        ) {
            Ok(()) => {}
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn register_page_anchored_square_table_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        para_index: usize,
        control_index: usize,
        para: &Paragraph,
        table: &crate::model::table::Table,
        storage: &S,
    ) -> Result<(), S::Error> {
        if !crate::renderer::para_has_no_stored_line_segs(para) {
            return Ok(());
        }
        if let Some(exclusion) = self.page_anchored_square_table_exclusion(table) {
            self.data
                .unwitnessed_side_wraps
                .insert((para_index, control_index));
            storage.insert_tree_map(
                &mut self.data.side_wrap_exclusions,
                (para_index, control_index),
                exclusion,
            )?;
        }
        Ok(())
    }

    /// 글줄보다 아래까지 내려간 떠 있는 표는 뒤 문단의 글줄도 막는다.
    pub(in crate::renderer::typeset) fn keep_wrap_zone_below_flow(
        &mut self,
        para_index: usize,
        control_index: usize,
        para: &Paragraph,
        zone: crate::renderer::layout_frame::FrameExclusion,
        flow_end: f64,
    ) {
        let column_y = self.inline_flow_column().y;
        let px = |value| crate::renderer::hwpunit_to_px(value, self.data.layout.dpi) - column_y;
        let (top, bottom) = (px(zone.vertical.start), px(zone.vertical.end));
        if bottom <= flow_end {
            return;
        }
        let Some(crate::model::control::Control::Table(table)) = para.controls.get(control_index)
        else {
            return;
        };
        if table.common.text_wrap == crate::model::shape::TextWrap::Square {
            // 표를 피한 저장 줄은 한 줄이 여러 조각이다. 그런 줄이 없으면 뒤 문단의 저장 줄도 이 표를 모른다.
            let witnessed = !crate::renderer::para_has_no_stored_line_segs(para)
                && para.line_segs.iter().any(|line| {
                    let whole = crate::model::paragraph::LineSeg::TAG_SINGLE_SEGMENT_LINE;
                    line.tag & whole != whole
                });
            if !witnessed {
                self.data
                    .unwitnessed_side_wraps
                    .insert((para_index, control_index));
            }
            self.data
                .side_wrap_exclusions
                .insert((para_index, control_index), zone);
        } else {
            self.add_visible_float_exclusion(crate::renderer::typeset::VisibleFloatExclusion {
                para_index,
                table_index: Some(control_index),
                top,
                bottom,
            });
        }
    }

    /// 쪽·종이 기준 어울림 표의 상자. 위치가 host 흐름과 무관하므로 단 원점만 쓴다.
    fn page_anchored_square_table_exclusion(
        &self,
        table: &crate::model::table::Table,
    ) -> Option<crate::renderer::layout_frame::FrameExclusion> {
        let column = self.inline_flow_column();
        let paper = crate::renderer::page_layout::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.data.layout.page_width,
            height: self.data.layout.page_height,
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: &column,
            column: &column,
            body: &self.data.layout.body_area,
            paper: &paper,
            paragraph_y: column.y,
            alignment: crate::model::style::Alignment::Left,
            dpi: self.data.layout.dpi,
            page_number: 0,
        };
        frame.page_anchored_square_table_exclusion(table)
    }

    /// 본문 항목 외에 이 쪽에서 실제 방출할 개체·어울림도 단의 내용이다.
    /// 일반 전환과 문서 끝 확정이 같은 소유 판정을 사용한다.
    pub(in crate::renderer::typeset) fn has_column_content(&self) -> bool {
        !self.data.current_items.is_empty()
            || !self.data.current_column_wrap_around_paras.is_empty()
            || !self.data.page_start_square_pictures.is_empty()
            || !self.data.page_start_stored_frames.is_empty()
            || !self.data.page_start_pile_pictures.is_empty()
    }

    /// 현재 항목을 ColumnContent로 만들어 마지막 페이지에 push
    pub(in crate::renderer::typeset) fn flush_column(&mut self) {
        match self.flush_column_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn flush_column_with_storage<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.data.pending_paragraph_origins.clear();
        // [#4090] 쪽이 끝나면 어울림 밴드도 끝난다 — 개체 높이를 used 에 반영한다.
        self.close_square_band();
        self.data.inline_box_flow_bottom = 0.0;
        if !self.has_column_content() {
            return Ok(());
        }
        let col_content = ColumnContent {
            paragraph_origins: std::mem::take(&mut self.data.paragraph_origins),
            computed_paragraphs: std::mem::take(&mut self.data.computed_paragraphs),
            column_index: self.data.current_column,
            start_height: self.data.current_start_height,
            endnote_flow: self.data.current_endnote_flow,
            items: self.take_current_page_items_with_storage(storage)?,
            zone_layout: crate::storage::try_clone(&self.data.current_zone_layout, storage)?,
            zone_y_offset: self.data.current_zone_y_offset,
            wrap_around_paras: std::mem::take(&mut self.data.current_column_wrap_around_paras),
            used_height: self.data.current_height,
            wrap_anchors: std::mem::take(&mut self.data.current_column_wrap_anchors),
            overlay_continuations: std::mem::take(
                &mut self.data.current_column_overlay_continuations,
            ),
            overlay_cuts: std::mem::take(&mut self.data.current_column_overlay_cuts),
            inline_placements: std::mem::take(&mut self.data.inline_placements),
            inline_flow_plans: std::mem::take(&mut self.data.inline_flow_plans),
            stored_paragraph_flow_ends: std::mem::take(&mut self.data.stored_paragraph_flow_ends),
            host_compositions: std::mem::take(&mut self.data.host_compositions),
            stored_column_top_spacings: std::mem::take(&mut self.data.stored_column_top_spacings),
            paragraph_float_placements: std::mem::take(&mut self.data.paragraph_float_placements),
            float_pushed_line_spacings: std::mem::take(&mut self.data.float_pushed_line_spacings),
            page_band_flow_starts: std::mem::take(&mut self.data.page_band_flow_starts),
        };
        if let Some(page) = self.data.pages.last_mut() {
            storage.push(&mut page.column_contents, col_content)?;
        } else {
            let columns = storage.collect([col_content])?;
            let page = self.new_page_content_with_storage(columns, storage)?;
            storage.push(&mut self.data.pages, page)?;
        }
        // [#5699 H1] 이번 단에서 발동한 사다리-미계상 표를 소속 쪽에 기록.
        if !self.data.current_ladder_band_tables.is_empty() {
            let data = &mut *self.data;
            if let Some(page) = data.pages.last_mut() {
                storage.reserve(
                    &mut page.ladder_band_tables,
                    data.current_ladder_band_tables.len(),
                )?;
                page.ladder_band_tables
                    .append(&mut data.current_ladder_band_tables);
            } else {
                self.data.current_ladder_band_tables.clear();
            }
        }
        // [Task #1082] 단 flush 시 본문 last bottom vpos 리셋(미주 vpos-delta 시드 정합).
        self.data.prev_body_bottom_vpos = None;
        // [#2279] flow 과소 누계도 단 단위 — 리셋.
        self.data.flow_underrun = 0.0;
        // [compat 2024] hangul2024_reclaimed 는 여기서 리셋하지 않는다 —
        // flush_column 은 Square 밴드 마감 등 쪽/단 전환 없이도 불리므로,
        // 리셋은 실제 전환 지점(advance_column_or_new_page/reset_for_new_page)에서.
        Ok(())
    }

    /// deferred Square picture는 layout의 z/order상 이 column의 첫 item이어야 하지만,
    /// typeset 중에는 height·vpos·fit에 관여하면 안 된다. 실제 column을 flush할 때만
    /// 앞에 materialize해 두 성질을 함께 보존한다.
    pub(in crate::renderer::typeset) fn take_current_page_items(&mut self) -> Vec<PageItem> {
        match self.take_current_page_items_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn take_current_page_items_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<Vec<PageItem>, S::Error> {
        let mut items = storage.collect(
            std::mem::take(&mut self.data.page_start_pile_pictures)
                .into_iter()
                .map(|(para_index, control_index)| PageItem::Shape {
                    para_index,
                    control_index,
                }),
        )?;
        storage.extend(
            &mut items,
            std::mem::take(&mut self.data.page_start_square_pictures)
                .into_iter()
                .map(|deferred| PageItem::Shape {
                    para_index: deferred.para_index,
                    control_index: deferred.control_index,
                }),
        )?;
        storage.extend(
            &mut items,
            std::mem::take(&mut self.data.page_start_stored_frames)
                .into_iter()
                .map(|deferred| match deferred.kind {
                    crate::renderer::typeset::DeferredStoredFrameKind::Picture
                    | crate::renderer::typeset::DeferredStoredFrameKind::AbsoluteShape => {
                        PageItem::Shape {
                            para_index: deferred.para_index,
                            control_index: deferred.control_index,
                        }
                    }
                    crate::renderer::typeset::DeferredStoredFrameKind::Table => PageItem::Table {
                        para_index: deferred.para_index,
                        control_index: deferred.control_index,
                    },
                }),
        )?;
        storage.reserve(&mut items, self.data.current_items.len())?;
        items.append(&mut self.data.current_items);
        Ok(items)
    }

    /// 비어있어도 flush
    pub(in crate::renderer::typeset) fn flush_column_always(&mut self) {
        match self.flush_column_always_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn flush_column_always_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.data.pending_paragraph_origins.clear();
        self.data.inline_box_flow_bottom = 0.0;
        let col_content = ColumnContent {
            paragraph_origins: std::mem::take(&mut self.data.paragraph_origins),
            computed_paragraphs: std::mem::take(&mut self.data.computed_paragraphs),
            column_index: self.data.current_column,
            start_height: self.data.current_start_height,
            endnote_flow: self.data.current_endnote_flow,
            items: self.take_current_page_items_with_storage(storage)?,
            zone_layout: crate::storage::try_clone(&self.data.current_zone_layout, storage)?,
            zone_y_offset: self.data.current_zone_y_offset,
            wrap_around_paras: std::mem::take(&mut self.data.current_column_wrap_around_paras),
            used_height: self.data.current_height,
            wrap_anchors: std::mem::take(&mut self.data.current_column_wrap_anchors),
            overlay_continuations: std::mem::take(
                &mut self.data.current_column_overlay_continuations,
            ),
            overlay_cuts: std::mem::take(&mut self.data.current_column_overlay_cuts),
            inline_placements: std::mem::take(&mut self.data.inline_placements),
            inline_flow_plans: std::mem::take(&mut self.data.inline_flow_plans),
            stored_paragraph_flow_ends: std::mem::take(&mut self.data.stored_paragraph_flow_ends),
            host_compositions: std::mem::take(&mut self.data.host_compositions),
            stored_column_top_spacings: std::mem::take(&mut self.data.stored_column_top_spacings),
            paragraph_float_placements: std::mem::take(&mut self.data.paragraph_float_placements),
            float_pushed_line_spacings: std::mem::take(&mut self.data.float_pushed_line_spacings),
            page_band_flow_starts: std::mem::take(&mut self.data.page_band_flow_starts),
        };
        if let Some(page) = self.data.pages.last_mut() {
            storage.push(&mut page.column_contents, col_content)?;
        } else {
            let columns = storage.collect([col_content])?;
            let page = self.new_page_content_with_storage(columns, storage)?;
            storage.push(&mut self.data.pages, page)?;
        }
        // [#5699 H1] 이번 단에서 발동한 사다리-미계상 표를 소속 쪽에 기록.
        if !self.data.current_ladder_band_tables.is_empty() {
            let data = &mut *self.data;
            if let Some(page) = data.pages.last_mut() {
                storage.reserve(
                    &mut page.ladder_band_tables,
                    data.current_ladder_band_tables.len(),
                )?;
                page.ladder_band_tables
                    .append(&mut data.current_ladder_band_tables);
            } else {
                self.data.current_ladder_band_tables.clear();
            }
        }
        Ok(())
    }

    /// 다음 단 또는 새 페이지
    /// [#6146] 저장 vpos 리셋으로 다음 쪽에 넘어가는 문단의 **자리차지 밴드**를 떠나는
    /// 쪽의 흐름 말미에 남긴다.
    ///
    /// 한글은 보도자료 꼬리의 로고 글상자처럼 쪽 말미에 걸린 비-TAC 자리차지
    /// (TopAndBottom, vert=문단) 개체를 다음 쪽으로 옮기지 않고 본문 아래 여백으로
    /// 흘려 그 쪽에 남긴다 — 한글 2024 PDF 실측 4/4 (156583583 1쪽 y 1029.4..1079.5
    /// vs 본문 하단 1039.3, 156597957·156535759·156742932 동형). 옮기면 다음 쪽
    /// 상단의 제목 표와 겹쳐 글자가 가려진다(#6146).
    ///
    /// 판별은 물리적으로 — **개체 아래끝이 용지 안에 남을 때만** 흘린다. 쪽을 넘겨야
    /// 하는 큰 개체(#1156 의 80mm 차트 OLE 계열)는 아래끝이 용지를 벗어나 제외된다.
    /// 밴드 뒤의 줄·표는 리셋대로 다음 쪽에 놓이므로 쪽수는 바뀌지 않는다.
    pub(in crate::renderer::typeset) fn spill_page_tail_floats(
        &mut self,
        para_idx: usize,
        para: &Paragraph,
        previous: Option<&Paragraph>,
        next: Option<&Paragraph>,
    ) {
        use crate::model::shape::{TextWrap, VertRelTo};
        if self.data.current_items.is_empty() || self.data.col_count > 1 {
            return;
        }
        let dpi = self.data.layout.dpi;
        for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
            let common = match ctrl {
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                // 표는 자기 배치 경로(place_table_with_text)가 있으므로 제외한다.
                _ => continue,
            };
            // 단 폭을 채운 어울림 개체는 옆에 글 차선이 없어 자리차지 밴드와 같이 글줄을
            // 아래로 민다. 리셋된 첫 줄의 자리(문단 위끝부터 줄 높이)가 밴드와 겹치는데
            // 저장 줄이 새 쪽 맨 위에 있으면, 밴드는 그 쪽에 없다 — 떠나는 쪽에 남았다.
            let column_wide_square_band = !common.treat_as_char
                && matches!(common.text_wrap, TextWrap::Square)
                && matches!(common.vert_rel_to, VertRelTo::Para)
                && self.column_wide_square_band_pushed_reset_line(para, common);
            // 쪽·종이 기준 어울림 개체도 양옆에 글줄이 설 폭이 없으면 같다. 저장 첫 줄이 새 쪽
            // 맨 위(0)일 때만 떠나는 쪽의 밴드로 본다.
            let page_square = matches!(common.text_wrap, TextWrap::Square)
                && matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper)
                && para
                    .line_segs
                    .first()
                    .is_some_and(|line| line.vertical_pos == 0);
            if common.treat_as_char
                || !(matches!(common.text_wrap, TextWrap::TopAndBottom)
                    || column_wide_square_band
                    || page_square)
            {
                continue;
            }
            // [#7696] 쪽·종이 기준 개체는 흐름이 아니라 떠나는 쪽의 절대 위치에 밴드를 만든다.
            // 이 문단의 첫 줄이 그 밴드와 겹쳐 위에 들어가지 못해 다음 쪽으로 넘어간 것이면
            // 한/글은 줄만 넘기고 개체는 떠나는 쪽에 남긴다(1130000-201300023 정본 105쪽:
            // 그림은 쪽 아래, 앵커 문단 글은 106쪽 첫머리). 흐름 높이는 소비하지 않는다.
            if matches!(common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper) {
                let column = self.inline_flow_column();
                let paper = crate::renderer::page_layout::LayoutRect {
                    x: 0.0,
                    y: 0.0,
                    width: self.data.layout.page_width,
                    height: self.data.layout.page_height,
                };
                let frame = crate::renderer::float_placement::ObjectPlacementFrame {
                    container: &column,
                    column: &column,
                    body: &self.data.layout.body_area,
                    paper: &paper,
                    paragraph_y: column.y,
                    alignment: crate::model::style::Alignment::Left,
                    dpi,
                    page_number: 0,
                };
                let first_line = para
                    .line_segs
                    .first()
                    .map_or(0.0, |seg| hwpunit_to_px(seg.line_height, dpi));
                let line_top = self.data.current_height;
                let band = if page_square {
                    frame.page_anchored_square_band(ctrl)
                } else {
                    frame.page_anchored_topbottom_band(ctrl)
                };
                let pushed_by_own_band = band.is_some_and(|(top, bottom)| {
                    let (top, bottom) = (top - column.y, bottom - column.y);
                    // 밴드가 떠나는 쪽에 이미 놓인 내용 위에서 시작하면 그 쪽에는 이
                    // 개체가 있을 수 없다 — 있었다면 앞 내용이 밴드 아래로 밀렸어야
                    // 한다. 그런 개체는 앵커 문단과 함께 다음 쪽으로 간다(6500000-201700118
                    // 부록: 쪽을 거의 채우는 종이 기준 그림 둘이 한 쪽에 겹치던 것).
                    //
                    // 앞 글줄 뒤의 줄 간격은 글자가 차지한 자리가 아니므로 밴드는 그 안에서
                    // 시작할 수 있다. 다만 앞 글줄의 저장 끝이 밴드 위에 있을 때만이다 — 아래에
                    // 있으면 그 사이에 다른 개체의 밴드가 이미 놓여 있다(같은 부록의 둘째 그림).
                    let spacing = previous
                        .and_then(|paragraph| paragraph.line_segs.last())
                        .filter(|line| {
                            let end = line.vertical_pos.saturating_add(line.line_height);
                            hwpunit_to_px(end, dpi) <= top + 0.5
                        })
                        .map_or(0.0, |line| hwpunit_to_px(line.line_spacing.max(0), dpi));
                    top + 0.5 >= line_top - spacing
                        && line_top < bottom
                        && line_top + first_line > top + 0.5
                });
                if pushed_by_own_band {
                    self.data.current_items.push(PageItem::Shape {
                        para_index: para_idx,
                        control_index: ctrl_idx,
                    });
                    self.data
                        .page_tail_spilled_floats
                        .insert((para_idx, ctrl_idx));
                }
                continue;
            }
            if !matches!(common.vert_rel_to, VertRelTo::Para) {
                continue;
            }
            // [#8435] 앞 TAC 줄 뒤 줄에 앵커돼 그 줄을 자기 아래로 민 개체는 이 문단의
            // 저장 사다리 안(새 쪽)에 자기 밴드를 이미 갖는다. 리셋된 첫 줄과 함께 다음
            // 쪽에 놓이며 떠나는 쪽 말미로 흘리지 않는다 (156638890 3쪽: 담당 부서 표
            // 아래 로고 글상자, 한컴 2022 Print 도 3쪽).
            let caption_free = match ctrl {
                Control::Picture(picture) => picture.caption.is_none(),
                _ => true,
            };
            if caption_free
                && crate::renderer::layout::stored_pushed_anchor_line_offset_hu(
                    para,
                    common,
                    i64::from(common.margin.top) + i64::from(common.margin.bottom),
                    ctrl_idx,
                )
                .is_some()
            {
                continue;
            }
            // [#10447] 첫 줄에 앵커돼 그 첫 줄을 자기 아래로 민 개체도 같다. 첫 줄 vpos 가
            // `문단 원점 + 개체 상자` 인 사다리에서 띠는 리셋된 첫 줄 위, 새 쪽에 있다
            // (2006 동해명칭 보고서 문단 561·722, 한/글 2020 Print 는 그림을 다음 쪽 맨 위에 그린다).
            if crate::renderer::layout::control_line_seg_index(para, ctrl_idx) == Some(0)
                && crate::renderer::layout::stored_own_band_first_line_origin_hu(para).is_some()
            {
                continue;
            }
            // [#9396] 마지막 줄 앵커 개체가 다음 문단을 밀어낸 띠는 새 쪽의 저장 사다리
            // 안에 있다. 한/글은 개체를 host 의 줄과 함께 새 쪽에 그린다.
            if crate::renderer::layout::stored_band_after_last_anchor_line_offset_hu(
                para, next, common, dpi, ctrl_idx,
            )
            .is_some()
            {
                continue;
            }
            let height = hwpunit_to_px(common.height as i32, dpi)
                + hwpunit_to_px(i32::from(common.margin.bottom), dpi)
                + if column_wide_square_band {
                    hwpunit_to_px(common.vertical_offset as i32, dpi)
                } else {
                    0.0
                };
            if height <= 0.0
                || self.data.layout.body_area.y + self.data.current_height + height
                    > self.data.layout.page_height + 0.5
            {
                continue;
            }
            self.data.current_items.push(PageItem::Shape {
                para_index: para_idx,
                control_index: ctrl_idx,
            });
            self.data.current_height += height;
            self.data
                .page_tail_spilled_floats
                .insert((para_idx, ctrl_idx));
        }
    }

    /// 문단·단 기준으로 단 폭을 채운 어울림 개체가 리셋된 첫 줄의 자리와 겹치는가.
    fn column_wide_square_band_pushed_reset_line(
        &self,
        para: &Paragraph,
        common: &crate::model::shape::CommonObjAttr,
    ) -> bool {
        use crate::model::shape::HorzRelTo;
        let Some(first) = para.line_segs.first() else {
            return false;
        };
        let dpi = self.data.layout.dpi;
        let column_width = self.inline_flow_column().width;
        let left = hwpunit_to_px(
            common.horizontal_offset as i32 - i32::from(common.margin.left),
            dpi,
        );
        let right = hwpunit_to_px(
            (common.horizontal_offset as i32)
                .saturating_add(common.width as i32)
                .saturating_add(i32::from(common.margin.right)),
            dpi,
        );
        let top = common.vertical_offset as i32;
        let bottom = top.saturating_add(common.height as i32);
        matches!(common.horz_rel_to, HorzRelTo::Para | HorzRelTo::Column)
            && left <= 0.5
            && right + 0.5 >= column_width
            && first.vertical_pos == 0
            && first.line_height > 0
            && top >= 0
            && top < first.line_height
            && bottom > 0
    }

    #[track_caller]
    pub(in crate::renderer::typeset) fn advance_column_or_new_page(&mut self) {
        match self.advance_column_or_new_page_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    #[track_caller]
    pub(in crate::renderer::typeset) fn advance_column_or_new_page_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        if std::env::var("RHWP_FLOW_BREAK_DEBUG").is_ok() {
            eprintln!(
                "FLOW_BREAK caller={} page={} column={} height={} next_note={:?}",
                std::panic::Location::caller(),
                self.data.pages.len(),
                self.data.current_column,
                self.data.current_height,
                self.data.endnote_para_sources.last()
            );
        }
        self.flush_column_with_storage(storage)?;
        self.data.visible_float_exclusions.clear();
        self.data.page_anchored_bands.clear();
        if self.data.current_column + 1 < self.data.col_count {
            self.data.current_column += 1;
            self.select_footnote_frame();
            // Task #321: col 0 상단의 body-wide TopAndBottom 표/도형이 차지한 높이를
            // current_height의 시작값으로 사용 (가용 공간만 줄임, zone_y_offset은 건드리지 않음).
            // layout은 body_wide_reserved로 별도 처리하므로 여기서 zone_y_offset에
            // 넣으면 double-shift가 발생.
            self.data.current_height = self
                .data
                .pending_body_wide_top_reserve
                .max(self.data.stored_initial_column_band);
            self.data.current_start_height = self.data.current_height;
            self.data.current_endnote_flow = false;
            // [#5699 H1] 밴드 교정 바닥은 단 흐름 좌표 — 새 단에서 리셋.
            self.data.ladder_band_floor = 0.0;
            // [compat 2024] 앵커 줄 회수 누계는 단 단위 — 새 단에서 리셋.
            if self.data.hangul2024_reclaimed > 0.0 && std::env::var("RHWP_DIAG_COMPAT24").is_ok() {
                eprintln!(
                    "DIAG_COMPAT24 clear@column-advance reclaimed={:.1}",
                    self.data.hangul2024_reclaimed
                );
            }
            self.data.hangul2024_reclaimed = 0.0;
            self.data.column_had_compact_endnote_rewind = false;
            self.reset_vpos_cursor();
            self.activate_next_column_stored_frames_with_storage(storage)?;
            // 예약한 개체 상자와 항목을 같은 단에서 확정한다. 본문은 그 뒤에 이어진다.
            for (para_idx, ctrl_idx, flow) in std::mem::take(&mut self.data.deferred_column_shapes)
            {
                self.commit_table_host_shape_with_storage(para_idx, ctrl_idx, flow, None, storage)?;
            }
            // 각 단 아래 각주가 앞 단 영역을 넘쳤으면 남은 조각을 이 단 각주 영역에 먼저 잇는다.
            if self.footnote_frame_policy().continues_in_next_column() {
                self.drain_deferred_body_footnotes_with_storage(storage)?;
            }
        } else {
            self.push_new_page_with_storage(storage)?;
        }
        Ok(())
    }

    /// 강제 새 페이지
    pub(in crate::renderer::typeset) fn force_new_page(&mut self) {
        match self.force_new_page_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn force_new_page_with_storage<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.finish_deferred_column_shapes_with_storage(storage)?;
        self.flush_column_with_storage(storage)?;
        self.push_new_page_with_storage(storage)?;
        Ok(())
    }

    /// 페이지 보장
    pub(in crate::renderer::typeset) fn ensure_page(&mut self) {
        match self.ensure_page_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn ensure_page_with_storage<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        if self.data.pages.is_empty() {
            let page = self.new_page_content_with_storage(Vec::new(), storage)?;
            storage.push(&mut self.data.pages, page)?;
        }
        Ok(())
    }

    /// 새 페이지 push + 상태 리셋
    pub(in crate::renderer::typeset) fn push_new_page(&mut self) {
        match self.push_new_page_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn push_new_page_with_storage<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.finish_next_column_stored_frames_with_storage(storage)?;
        if !self.data.deferred_column_shapes.is_empty() {
            self.finish_deferred_column_shapes_with_storage(storage)?;
            self.flush_column_with_storage(storage)?;
        }
        let page_number = self.data.pages.len() as u32 + 1;
        self.data.layout.apply_column_page_number(page_number);
        let page = self.new_page_content_with_storage(Vec::new(), storage)?;
        storage.push(&mut self.data.pages, page)?;
        // 합성 어울림 배제 사각형은 쪽 단위 — 새 쪽에서 비운다.
        self.data.wrap_synth_rects.clear();
        self.reset_for_new_page();
        // [#3738 Stage 22] current page의 본문/각주 흐름을 먼저 확정한 뒤, tail
        // Square picture만 새 physical page의 layout item 앞에 둔다. 즉시
        // `current_items`에 넣지 않아 다음 paragraph의 height/vpos fit은 기존과
        // 같게 유지하고, flush 때만 Shape로 materialize한다.
        for deferred in std::mem::take(&mut self.data.deferred_next_page_square_pictures) {
            // typeset_wrap_around_paragraph는 next paragraph가 page break를 일으키기
            // 전에 호출된다. 따라서 이 지점에서 다음 page column에 직접 anchor를
            // 등록해야 p1356처럼 whole-narrow paragraph도 stored cs/sw를 보존한다.
            for wrap_target_para_index in &deferred.wrap_target_para_indices {
                let anchor = crate::storage::try_clone(&deferred.wrap_anchor, storage)?;
                storage.insert_map(
                    &mut self.data.current_column_wrap_anchors,
                    *wrap_target_para_index,
                    anchor,
                )?;
            }
            storage.push(&mut self.data.page_start_square_pictures, deferred)?;
        }
        // 저장 그림과 첫 본문이 같은 상단 프레임을 소비한다. 실제 출력도 이 계획을 쓴다.
        for deferred in std::mem::take(&mut self.data.deferred_next_page_stored_frames) {
            // 호스트가 같은 앞 쪽에 남아도 그림마다 자기 저장 재시작 쪽을 가진다.
            // 뒤 그림까지 첫 전환에 모두 꺼내 같은 상단에 겹치지 않는다.
            if deferred
                .target_page
                .is_some_and(|page| page > self.data.pages.len())
            {
                storage.push(&mut self.data.deferred_next_page_stored_frames, deferred)?;
                continue;
            }
            let next_flow_y = match deferred.placement.flow {
                crate::renderer::float_placement::ParagraphFloatFlow::StoredPicture {
                    next_flow_y,
                }
                | crate::renderer::float_placement::ParagraphFloatFlow::StoredPictureGroup {
                    next_flow_y,
                }
                | crate::renderer::float_placement::ParagraphFloatFlow::InlineHostPicture {
                    next_flow_y,
                } => next_flow_y,
                _ => deferred.placement.occupied_bottom,
            };
            self.data.current_height = self.data.current_height.max(next_flow_y);
            self.data.vpos_page_base = Some(0);
            storage.insert_map(
                &mut self.data.paragraph_float_placements,
                (deferred.para_index, deferred.control_index),
                deferred.placement,
            )?;
            storage.push(&mut self.data.page_start_stored_frames, deferred)?;
        }
        // 겹침 불허 그림 무리의 다음 그림은 새 쪽 맨 위로 간다(쪽당 하나).
        if let Some(picture) = self.data.cascaded_pile_pictures.pop_front() {
            storage.push(&mut self.data.page_start_pile_pictures, picture)?;
        }
        // Task #321: 새 페이지에서는 body-wide top reserve 초기화
        self.data.pending_body_wide_top_reserve = 0.0;
        // [#4568] 앞 쪽에서 잘린 overlay 표의 잔여 행을 이 쪽 최상단에 이어 그린다.
        // `current_items` 가 아니라 단 전용 목록으로 넘긴다 — 흐름 항목이 아니라
        // z-layer 장식이고, 항목으로 섞으면 이 조각이 단의 첫 항목이 되어
        // `items.first()` 를 보는 휴리스틱이 조각을 본문으로 읽는다.
        let mut overlay_top_reserve = 0.0f64;
        let data = &mut *self.data;
        storage.extend(
            &mut data.current_column_overlay_continuations,
            std::mem::take(&mut data.pending_overlay_continuations)
                .into_iter()
                .inspect(|continuation| {
                    overlay_top_reserve = overlay_top_reserve.max(continuation.reserve_px);
                }),
        )?;
        // 잔여 높이를 새 쪽 흐름에 무조건 예약하면 안 된다 — #4514 기제에서 필러
        // 문단들이 이미 표 높이만큼 흐름 공간을 만들므로 이중 계상이 된다(실측:
        // 예약 시 48 → 56쪽, 한컴 46쪽에서 더 멀어짐). 그래서 대기열 등록부(#5792
        // 게이트)가 "뒤따르는 흐름이 자리를 만들지 못한다"고 판정한 조각만 0 아닌
        // 값을 싣는다 — 필러 형상은 종전대로 0 이라 불변이다.
        if overlay_top_reserve > 0.0 {
            self.data.current_height = self.data.current_height.max(overlay_top_reserve);
            self.data.current_start_height = self.data.current_height;
        }
        self.drain_deferred_body_footnotes_with_storage(storage)?;
        Ok(())
    }

    pub(in crate::renderer::typeset) fn reset_for_new_page(&mut self) {
        self.data.side_wrap_exclusions.clear();
        self.data.unwitnessed_side_wraps.clear();
        self.data.current_column = 0;
        self.data.current_height = 0.0;
        self.data.current_start_height = 0.0;
        self.data.stored_initial_column_band = 0.0;
        // [#5699 H1] 밴드 교정 바닥은 쪽 단위.
        self.data.ladder_band_floor = 0.0;
        // [compat 2024] 앵커 줄 회수 누계는 쪽 단위 — 새 쪽에서 리셋.
        if self.data.hangul2024_reclaimed > 0.0 && std::env::var("RHWP_DIAG_COMPAT24").is_ok() {
            eprintln!(
                "DIAG_COMPAT24 clear@new-page reclaimed={:.1}",
                self.data.hangul2024_reclaimed
            );
        }
        self.data.hangul2024_reclaimed = 0.0;
        self.data.current_endnote_flow = false;
        self.data.column_had_compact_endnote_rewind = false;
        self.data.current_footnote_height = 0.0;
        self.data.footnote_frames.clear();
        self.data.current_footnote_body_bottom_reserved = false;
        self.data.deferred_hwpx_note_body = false;
        self.data.current_bottom_fixed_exclusion = 0.0;
        self.data.bottom_fixed_consumed_flow = 0.0;
        self.data.current_bottom_fixed_band_bottom = 0.0;
        self.data.page_has_page_abs_top_table = false;
        self.data.is_first_footnote_on_page = true;
        self.data.current_page_has_footnote_separator = false;
        self.data.current_zone_y_offset = 0.0;
        self.data.current_zone_layout = None;
        self.data.on_first_multicolumn_page = false;
        self.data.visible_float_exclusions.clear();
        self.data.page_anchored_bands.clear();
        self.reset_vpos_cursor();
    }

    /// 문단 시작만 쪽·종이 기준 밴드를 소비하고 확정 원점을 배치에 전달한다.
    pub(in crate::renderer::typeset) fn apply_visible_float_exclusions(
        &mut self,
        probe_height: f64,
        para_index: Option<usize>,
    ) {
        self.apply_visible_float_exclusions_absorbing(probe_height, 0.0, para_index);
    }

    /// 첫 줄 상자로 배제 띠를 짚고 같은 문단의 앞 간격은 띠 안에서 한 번 흡수한다.
    /// 쪽/종이 밴드는 별도 소유 원점을 유지하고 문단 시작에서만 적용한다.
    pub(in crate::renderer::typeset) fn apply_visible_float_exclusions_absorbing(
        &mut self,
        probe_height: f64,
        absorbed_spacing_before: f64,
        para_index: Option<usize>,
    ) {
        let page_bands = para_index.is_some() && !self.data.page_anchored_bands.is_empty();
        if self.data.visible_float_exclusions.is_empty() && !page_bands {
            return;
        }

        let use_overlap_probe = probe_height > 0.0;
        let current_height = self.data.current_height;
        self.data
            .visible_float_exclusions
            .retain(|zone| current_height < zone.bottom - 0.5);
        // 밴드 아래끝에 정확히 놓인 시작(저장 vpos 스냅)도 아래에서 배치에 넘기므로 남긴다.
        self.data
            .page_anchored_bands
            .retain(|zone| current_height < zone.bottom + 0.5);

        let hits = |jump_to: f64, top: f64, bottom: f64| {
            let starts_in_zone = jump_to + 0.5 >= top && jump_to < bottom;
            let overlaps_zone =
                use_overlap_probe && jump_to < top && jump_to + probe_height > top + 0.5;
            starts_in_zone || overlaps_zone
        };
        let mut jump_to = current_height;
        for zone in &self.data.visible_float_exclusions {
            // 계산 호스트의 첫 줄은 자체 앞 간격·높이 계약에서 밴드를 소비한다.
            if self.computed_float_owns_band(zone.para_index) {
                continue;
            }
            if hits(jump_to, zone.top, zone.bottom) {
                let target = (zone.bottom - absorbed_spacing_before.max(0.0)).max(zone.top);
                jump_to = jump_to.max(target);
            }
        }
        let mut pushed_by_page_band = false;
        if page_bands {
            for zone in &self.data.page_anchored_bands {
                if hits(jump_to, zone.top, zone.bottom) {
                    // 밴드 아래로 보낸 첫 줄은 앞 간격을 밴드 안에서 흡수한다 — 위 문단 기준 띠와
                    // 같은 계약. 저장 사다리: 1351000-201600227 6쪽 「표 목차」(앞 간격 3400)의
                    // 첫 줄 vpos 3668 ≈ 종이 기준 제목 상자 밴드 아래끝 3665.
                    let target = (zone.bottom - absorbed_spacing_before.max(0.0)).max(zone.top);
                    jump_to = jump_to.max(target);
                    pushed_by_page_band = true;
                } else if (jump_to - zone.bottom).abs() <= 0.5 {
                    // [#9274] 흐름이 이미 밴드 아래끝에 있다(저장 vpos 스냅). 밴드가 정한 시작과
                    // 같으므로 배치가 밴드 위에서 순차로 그리지 않게 같은 원점을 넘긴다.
                    pushed_by_page_band = true;
                }
            }
        }

        if jump_to > current_height + 0.5 {
            self.data.current_height = jump_to;
        }
        // 밴드가 시작을 확정했으면 흐름이 이미 그 자리에 있어도(저장 vpos 스냅이 앞 간격을
        // 뺀 문단 상단에 둔 경우) 배치에 같은 원점을 넘긴다. 배치는 밴드를 따로 판정하지
        // 않는다(6500000-201700118 15쪽 pi319: 저장 줄 38653 = 밴드 아래끝, 상단 511.4).
        if let Some(para_index) = para_index.filter(|_| pushed_by_page_band) {
            self.data
                .page_band_flow_starts
                .insert(para_index, jump_to.max(current_height));
        }
    }

    /// #2439: layout resolves an empty para-relative float's natural top against the visible
    /// float lane before painting it. Native pagination must consume the same lane when the
    /// upcoming natural top (flow + positive offset/outer lead) intersects it; the generic
    /// paragraph probe above intentionally does not enable native overlap probing.
    pub(in crate::renderer::typeset) fn apply_visible_float_exclusions_for_para_float(
        &mut self,
        natural_top_lead: f64,
    ) {
        if self.data.visible_float_exclusions.is_empty() || natural_top_lead <= 0.0 {
            return;
        }

        let current_height = self.data.current_height;
        self.data
            .visible_float_exclusions
            .retain(|zone| current_height < zone.bottom - 0.5);
        let mut jump_to = self.data.current_height;
        for zone in &self.data.visible_float_exclusions {
            let natural_top = jump_to + natural_top_lead;
            if natural_top + 0.5 >= zone.top && natural_top < zone.bottom {
                jump_to = jump_to.max(zone.bottom);
            }
        }
        if jump_to > self.data.current_height + 0.5 {
            self.data.current_height = jump_to;
        }
    }

    /// [#6764] 블록 표를 이 쪽에 앉히기 전에, **다른 문단**이 남긴 자리차지 밴드를
    /// 표 높이로 한 번 짚는다.
    ///
    /// 문단 흐름용 `apply_visible_float_exclusions` 의 겹침 프로브는 HWPX 저장
    /// 프로파일 전용이라, 네이티브 HWP5 에서 `vertical_offset` 이 앵커와 표 상단
    /// 사이를 벌려 놓으면 그 틈에서 시작하는 표가 밴드를 **그냥 통과한다.**
    /// 계상은 틈 위에 남고 페인트는 밴드 아래로 가므로 분할 예산이 통째로 어긋난다
    /// (1613000-202200037 182쪽: 예산 817.6px 로 23행을 잘라 넣었는데 페인트는
    /// 용지 밖 885.6px). 표는 한 덩어리라 어긋남이 쪽 규모로 드러난다.
    ///
    /// 같은 문단이 만든 밴드는 건드리지 않는다 — co-anchored float 스택은 자기
    /// 밴드를 넘겨 짚으면 안 된다(`#1510`).
    pub(in crate::renderer::typeset) fn apply_float_band_before_block_table(
        &mut self,
        para_index: usize,
        probe_height: f64,
    ) {
        if self.data.visible_float_exclusions.is_empty() || probe_height <= 0.5 {
            return;
        }
        let current_height = self.data.current_height;
        self.data
            .visible_float_exclusions
            .retain(|zone| current_height < zone.bottom - 0.5);

        let mut jump_to = self.data.current_height;
        for zone in &self.data.visible_float_exclusions {
            if zone.para_index == para_index {
                continue;
            }
            let starts_in_zone = jump_to + 0.5 >= zone.top && jump_to < zone.bottom;
            let crosses_zone = jump_to < zone.top && jump_to + probe_height > zone.top + 0.5;
            if starts_in_zone || crosses_zone {
                jump_to = jump_to.max(zone.bottom);
            }
        }
        if jump_to > self.data.current_height + 0.5 {
            self.data.current_height = jump_to;
        }
    }

    /// [#10691] 다른 문단의 자리차지 표가 남긴 띠를 이 표가 위에서 가로지르면, 내려갈 띠의 아래 끝.
    ///
    /// 띠 안에서 시작하는 표는 문단 흐름이 이미 내렸으므로 여기서 보지 않는다. 한 띠 아래로 내린
    /// 자리가 다음 띠 안이면 그 띠도 지난다. 그리기의 표 자리 계산과 같은 판정을 쓴다.
    pub(in crate::renderer::typeset) fn crossed_table_band_bottom(
        &self,
        para_index: usize,
        table: &crate::model::table::Table,
        table_offset: f64,
        table_height: f64,
        paragraphs: &[Paragraph],
    ) -> Option<f64> {
        let flow_top = self.data.current_height;
        self.data
            .visible_float_exclusions
            .iter()
            .filter(|zone| zone.para_index != para_index && flow_top < zone.bottom - 0.5)
            .fold(None, |moved, zone| {
                let owner = zone
                    .table_index
                    .and_then(|control| paragraphs.get(zone.para_index)?.controls.get(control));
                let Some(Control::Table(owner)) = owner else {
                    return moved;
                };
                let starts_inside = moved.is_some_and(|top| top >= zone.top && top < zone.bottom);
                let crosses = crate::renderer::float_placement::float_table_crosses_band(
                    table,
                    owner,
                    moved.unwrap_or(flow_top + table_offset),
                    table_height,
                    zone.top,
                );
                if starts_inside || crosses {
                    Some(zone.bottom)
                } else {
                    moved
                }
            })
    }

    pub(in crate::renderer::typeset) fn new_page_content(
        &self,
        column_contents: Vec<ColumnContent>,
    ) -> PageContent {
        match self.new_page_content_with_storage(column_contents, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn new_page_content_with_storage<
        S: crate::storage::Storage,
    >(
        &self,
        column_contents: Vec<ColumnContent>,
        storage: &S,
    ) -> Result<PageContent, S::Error> {
        Ok(PageContent {
            page_index: self.data.pages.len() as u32,
            page_number: 0,
            page_number_restarted: false,
            page_number_parity: None,
            section_index: self.data.section_index,
            layout: crate::storage::try_clone(&self.data.layout, storage)?,
            column_contents,
            active_header: None,
            active_footer: None,
            page_number_pos: None,
            page_hide: None,
            footnotes: Vec::new(),
            active_master_page: None,
            extra_master_pages: Vec::new(),
            ladder_band_tables: Vec::new(),
        })
    }
}
