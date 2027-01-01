//! 현재 흐름에서 통째 표의 수용 여부와 원본 프레임을 조회한다.
//! 실제 배치와 흐름 전진은 호출자가 같은 결과로 처리한다.

use crate::renderer::typeset::{
    controls, hwpunit_to_px, is_para_topbottom_float, is_synthetic_line_seg,
    line_seg_visible_bounds_px, native_hwp5_saved_rowbreak_tail_frame_matches,
    para_has_non_whitespace_text, para_has_visible_text,
    rowbreak_table_has_internal_saved_vpos_reset, signed_hwpunit, table,
    table_declared_height_has_stored_cell_content_frame,
    table_declared_object_covers_cell_row_frames, PageItem, TypesetEngine, TypesetState,
};

use super::BlockTableInput;

pub(super) struct WholeFitInput {
    pub(super) next_starts_new_page: bool,
    pub(super) next_rewinds_after_table: bool,
    pub(super) host_spacing_total: f64,
    pub(super) table_total: f64,
    pub(super) available: f64,
    pub(super) declared_object_total: f64,
    pub(super) single_row_object_declared_fits_current: bool,
}

pub(super) struct WholeFit {
    pub(super) para_has_stored_line_seg: bool,
    pub(super) fits_after_overlay_shapes: bool,
    pub(super) stored_rewinding_rowbreak_uses_painted_row_footprint: bool,
    pub(super) whole_fit_table_total: f64,
    pub(super) hwpx_noninline_tac_measured_fit: bool,
    pub(super) declared_table_whole_fits: bool,
    pub(super) saved_table_source_frame: Option<(f64, f64)>,
    pub(super) closed_source_frame_placement:
        Option<crate::renderer::float_placement::ParagraphFloatPlacement>,
}

impl TypesetEngine {
    /// 저장할 때 쪽을 넘어 나뉜 표는 지금 통째로 들어가도 행 조각 경로에서 놓는다. 앞 흐름이 옮기기만 한
    /// 표는 저장된 컷을 다시 쓰지 못할 뿐 나뉜 기록은 그대로다. 통째 경로는 저장 사다리로 세로 오프셋과
    /// 바깥 여백을 되찾는데, 나뉜 표의 뒤 줄은 끝 조각 아래의 자리라 되찾을 수 없다(문서 #652 36쪽:
    /// 오프셋 548HU, 뒤 문단 28142HU).
    pub(in crate::renderer::typeset) fn stored_cell_page_frames_require_split(
        &self,
        table: &crate::model::table::Table,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) -> bool {
        self.stored_cell_frames_cross_pages(table, styles)
            || (self.profile.get().hwp5_stored_pagination_layout()
                && !self.profile.get().session_edited()
                && is_para_topbottom_float(&table.common)
                && self.render_normalization.table_text_reflowed(table)
                && !self.render_normalization.table_lines_reflowed(table)
                && rowbreak_table_has_internal_saved_vpos_reset(table))
    }

    /// 완전한 원본 셀도 여러 물리 프레임을 소유할 수 있다. 통째 수용과
    /// 빈 호스트 빠른 경로가 실제 스캐너의 같은 저장 경계를 보존한다.
    pub(in crate::renderer::typeset) fn stored_cell_frames_cross_pages(
        &self,
        table: &crate::model::table::Table,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) -> bool {
        if !self.profile.get().hwp5_stored_pagination_layout()
            || self.profile.get().session_edited()
            || table.common.treat_as_char
            || table.layout_page_break() != crate::model::table::TablePageBreak::RowBreak
        {
            return false;
        }
        let engine = crate::renderer::layout::LayoutEngine::new(self.dpi);
        self.prime_section_cell_context(&engine);
        engine.set_layout_profile(self.profile.get());
        engine.set_render_normalization_overlay(std::sync::Arc::clone(&self.render_normalization));
        engine.native_stored_table_has_intra_paragraph_frames(table, styles)
            || engine.native_stored_table_has_cross_paragraph_frames(table)
            || engine.native_stored_table_has_split_child(table)
            || (0..usize::from(table.row_count))
                .any(|row| engine.native_saved_two_line_row_frame(table, row, styles))
    }

    /// 원본 공동 앵커의 첫 수용 원점과 이월 후 소비된 오프셋을 함께 조회한다.
    /// 예약 하단과 출력 원점을 한 계획으로 반환하며, 편집·분할·절대 배치는 제외한다.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn query_stored_whole_flow_anchor(
        &self,
        st: &TypesetState,
        para_idx: usize,
        ctrl_idx: usize,
        para: &crate::model::paragraph::Paragraph,
        table: &crate::model::table::Table,
        effective_height: f64,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        use crate::renderer::float_placement as placement;
        if !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            || st.profile.session_edited()
            || st.col_count != 1
            || !st.current_items.is_empty()
            || st.current_height > 0.5
            || para.stored_text_partition_is_dirty()
            || para.line_segs.is_empty()
            || para.line_segs.iter().any(is_synthetic_line_seg)
            || para_has_non_whitespace_text(para)
            || !is_para_topbottom_float(&table.common)
            || !table.common.flow_with_text
            || table.common.allow_overlap
            || !matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::None
            )
            || !matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
            || table.caption.is_some()
            || self.render_normalization.table_text_reflowed(table)
        {
            return None;
        }
        let line = controls::order::stored_cross_column_flow_line(
            para,
            ctrl_idx,
            st.base_available_height(),
            self.dpi,
        );
        // 실제 앞쪽에 놓인 같은 줄의 흐름 표만 앵커 소비를 증명한다.
        // 배열상 앞 형제나 다른 저장 줄의 TAC는 아직 놓이지 않은 표를 대신하지 않는다.
        let prior_line_flow = line.is_some_and(|line| {
            // 새 쪽을 만들면 마지막 PageContent는 아직 빈 현재 쪽이다.
            // 같은 구역의 실제 소유 단이 있는 직전 쪽을 찾아야 한다.
            st.pages
                .iter()
                .rev()
                .find(|page| !page.column_contents.is_empty())
                .filter(|page| page.section_index == st.section_index)
                .is_some_and(|page| {
                    page.column_contents
                        .iter()
                        .flat_map(|column| &column.items)
                        .any(|item| {
                            matches!(item, PageItem::Table { para_index, control_index }
                            | PageItem::PartialTable { para_index, control_index, .. }
                    if *para_index == para_idx
                        && *control_index != ctrl_idx
                        && controls::order::stored_cross_column_flow_line(
                            para, *control_index, st.base_available_height(), self.dpi,
                        ) == Some(line))
                        })
                })
        });
        let consumed = prior_line_flow
            || placement::para_offset_consumed_by_page_break(
                para,
                table,
                st.base_available_height(),
                self.dpi,
            );
        if line.is_none() && !consumed {
            return None;
        }
        let top = st.current_height
            + hwpunit_to_px(table.outer_margin_top as i32, self.dpi)
            + if consumed {
                0.0
            } else {
                hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi)
            };
        Some(placement::ParagraphFloatPlacement {
            flow: placement::ParagraphFloatFlow::NextLine,
            anchor_y: st.current_height,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top: top,
            occupied_bottom: top
                + effective_height
                + hwpunit_to_px(table.outer_margin_bottom as i32, self.dpi),
        })
    }

    /// 선방출한 Native 캡션과 첫 표 조각은 저장 문단 앵커를 함께 사용한다.
    /// 줄 전진량을 뺀 오프셋을 문단 기준 좌표로 다시 해석하지 않는다.
    pub(in crate::renderer::typeset) fn query_pre_emitted_caption_rowbreak_placement(
        &self,
        st: &TypesetState,
        para_idx: usize,
        para: &crate::model::paragraph::Paragraph,
        table: &crate::model::table::Table,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        use crate::renderer::float_placement as placement;
        if !st.profile.hwp5_stored_pagination_layout()
            || st.profile.session_edited()
            || st.col_count != 1
            || para.stored_text_partition_is_dirty()
            || !crate::renderer::typeset::native_hwp5_rowbreak_host_precedes_first_fragment(
                para, table,
            )
            || !matches!(table.common.vert_align, crate::model::shape::VertAlign::Top)
            || para.line_segs.iter().any(is_synthetic_line_seg)
            || para.line_segs.windows(2).any(|pair| {
                pair[1].vertical_pos < pair[0].vertical_pos
                    || pair[1].text_start < pair[0].text_start
            })
            || !st.current_items.iter().any(|item| {
                matches!(item,
                PageItem::PartialParagraph { para_index, start_line: 0, end_line }
                    if *para_index == para_idx && *end_line == para.line_segs.len())
            })
        {
            return None;
        }
        let first = para.line_segs.iter().find(|seg| seg.line_height > 0)?;
        let last = para
            .line_segs
            .iter()
            .rev()
            .find(|seg| seg.line_height > 0)?;
        let frame_vpos = st.vpos_page_base.unwrap_or(0);
        let (anchor, _) = line_seg_visible_bounds_px(first, frame_vpos, self.dpi)?;
        let (_, end) = line_seg_visible_bounds_px(last, frame_vpos, self.dpi)?;
        if end > st.base_available_height() + 0.5 {
            return None;
        }
        // 저장 위치는 쪽 본문 기준이고 공통 계획은 현재 단 영역 기준이다.
        let anchor = anchor - st.current_zone_y_offset;
        if anchor < 0.0 {
            return None;
        }
        let top = anchor
            + hwpunit_to_px(signed_hwpunit(table.common.vertical_offset), self.dpi)
            + hwpunit_to_px(table.outer_margin_top as i32, self.dpi);
        Some(placement::ParagraphFloatPlacement {
            flow: placement::ParagraphFloatFlow::NextLine,
            anchor_y: anchor,
            stored_host_origin: Some(anchor),
            stored_successor_line_origin: None,
            table_left: None,
            table_top: top,
            occupied_bottom: top,
        })
    }

    /// 실제 조각 예산으로 저장된 닫힌 개체 프레임의 유효성을 확인한다.
    /// 통째 배치와 이월 후 스캐너 진입이 이 결과를 함께 소비한다.
    pub(in crate::renderer::typeset) fn query_closed_source_frame_placement(
        &self,
        st: &TypesetState,
        paragraphs: &[crate::model::paragraph::Paragraph],
        para_idx: usize,
        table: &crate::model::table::Table,
        effective_height: f64,
        available: f64,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        if st.col_count != 1
            || st.current_height > 0.5
            || !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
            || st.profile.session_edited()
            || self.render_normalization.table_text_reflowed(table)
        {
            return None;
        }
        let frame = crate::renderer::float_placement::stored_table_frame_with_guides(
            paragraphs, para_idx, table,
        )?;
        if (effective_height - hwpunit_to_px(table.common.height as i32, self.dpi)).abs() > 0.5 {
            return None;
        }
        let bottom = hwpunit_to_px(frame.bottom_hu, self.dpi);
        (bottom <= available).then_some(crate::renderer::float_placement::ParagraphFloatPlacement {
            flow: crate::renderer::float_placement::ParagraphFloatFlow::NextLine,
            anchor_y: 0.0,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top: hwpunit_to_px(frame.top_hu, self.dpi),
            occupied_bottom: bottom,
        })
    }

    /// 페이지 기준 장식 호스트가 원본 쪽 축을 열면, 뒤의 표가 닫는 저장
    /// 프레임을 같은 축에서 계산한다. 표의 양쪽 여백과 호스트 글줄은 한 번만 소유한다.
    #[allow(clippy::too_many_arguments)]
    fn stored_overlay_page_table_frame(
        &self,
        st: &TypesetState,
        paragraphs: &[crate::model::paragraph::Paragraph],
        para_idx: usize,
        ctrl_idx: usize,
        table: &crate::model::table::Table,
        measured_height: f64,
        host_spacing_before: f64,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        use crate::model::{
            control::Control,
            paragraph::Paragraph,
            shape::{TextWrap, VertAlign, VertRelTo},
        };
        use crate::renderer::float_placement::{ParagraphFloatFlow, ParagraphFloatPlacement};
        let PageItem::Shape {
            para_index: opener, ..
        } = st.current_items.first()?
        else {
            return None;
        };
        let opening = paragraphs.get(*opener)?;
        let opening_line = crate::renderer::float_placement::stored_overlay_host_flow_line(
            opening,
            paragraphs.get(opener + 1),
        )?;
        let opening_before = styles
            .para_styles
            .get(opening.para_shape_id as usize)?
            .spacing_before;
        if !st.profile.hwp5_stored_pagination_layout()
            || st.current_zone_y_offset != 0.0
            || opening_line.vertical_pos <= 0
            || opening_line.vertical_pos != crate::renderer::px_to_hwpunit(opening_before, self.dpi)
            || !opening.controls.iter().any(|control| {
                matches!(control, Control::Table(table)
                if matches!(table.common.vert_rel_to, VertRelTo::Page | VertRelTo::Paper))
            })
            || !is_para_topbottom_float(&table.common)
            || !table.common.flow_with_text
            || table.common.vert_align != VertAlign::Top
            || table.caption.is_some()
            || table.common.height == 0
            || (measured_height * 7200.0 / self.dpi).round() != f64::from(table.common.height)
        {
            return None;
        }
        let host = paragraphs.get(para_idx)?;
        let next = paragraphs.get(para_idx + 1)?;
        let prev = paragraphs.get(para_idx.checked_sub(1)?)?;
        let valid = |p: &Paragraph| {
            !p.stored_text_partition_is_dirty()
                && !p.cell_format_vpos_dirty
                && p.line_segs.len() == 1
                && !is_synthetic_line_seg(&p.line_segs[0])
        };
        if !valid(host) || !valid(next) || !valid(prev) || ctrl_idx != 0 {
            return None;
        }
        let line = &host.line_segs[0];
        let following = &next.line_segs[0];
        let previous = &prev.line_segs[0];
        fn single_flow_table(p: &Paragraph) -> Option<&crate::model::table::Table> {
            let Control::Table(t) = p.controls.first()? else {
                return None;
            };
            (is_para_topbottom_float(&t.common) && t.caption.is_none()
                && p.controls.iter().skip(1).all(|control| matches!(control, Control::Footer(_))
                    || matches!(control, Control::Shape(shape) if !shape.common().treat_as_char
                        && matches!(shape.common().text_wrap, TextWrap::InFrontOfText | TextWrap::BehindText))))
                .then_some(t.as_ref())
        }
        let extent = |t: &crate::model::table::Table| {
            i64::from(signed_hwpunit(t.common.vertical_offset))
                + i64::from(t.outer_margin_top)
                + i64::from(t.common.height)
                + i64::from(t.outer_margin_bottom)
        };
        single_flow_table(host)?;
        let anchor = i64::from(line.vertical_pos);
        let following_origin = i64::from(following.vertical_pos);
        let prior_table_end =
            single_flow_table(prev).map(|t| i64::from(previous.vertical_pos) + extent(t));
        let (origin, end, host_origin, successor_origin) = if !host.text.trim().is_empty()
            && previous.vertical_pos + previous.line_height + previous.line_spacing
                == line.vertical_pos
            && anchor + extent(table) == following_origin
            && signed_hwpunit(table.common.vertical_offset) >= line.line_height
        {
            (
                anchor,
                following_origin,
                Some(anchor),
                Some(following_origin),
            )
        } else if host.text.is_empty()
            && line.segment_width == 0
            && prior_table_end == Some(anchor)
            && following_origin < anchor
        {
            let origin = anchor
                - i64::from(crate::renderer::px_to_hwpunit(
                    host_spacing_before,
                    self.dpi,
                ));
            (origin, origin + extent(table), None, None)
        } else if host.text.is_empty()
            && line.segment_width == 0
            && host.controls.len() == 1
            && previous.vertical_pos + previous.line_height + previous.line_spacing
                == line.vertical_pos
            && next.text.is_empty()
            && next.controls.len() > 1
            && single_flow_table(next)
                .is_some_and(|t| anchor + extent(table) + extent(t) == following_origin)
        {
            (anchor, anchor + extent(table), None, None)
        } else if host.text.is_empty()
            && host.controls.len() > 1
            && prev.text.is_empty()
            && single_flow_table(prev).is_some_and(|t| {
                i64::from(previous.vertical_pos) + extent(t) + extent(table) == anchor
            })
            && anchor + i64::from(line.line_height) + i64::from(line.line_spacing)
                == following_origin
        {
            (
                anchor - extent(table),
                following_origin,
                Some(anchor),
                Some(following_origin),
            )
        } else {
            return None;
        };
        let top = origin
            + i64::from(signed_hwpunit(table.common.vertical_offset))
            + i64::from(table.outer_margin_top);
        let px = |hu: i64| hu as f64 * self.dpi / 7200.0;
        if top < 0 || px(end) > st.available_height() || px(end) < st.current_height {
            return None;
        }
        Some(ParagraphFloatPlacement {
            flow: ParagraphFloatFlow::NextLine,
            anchor_y: px(origin),
            stored_host_origin: host_origin.map(px),
            stored_successor_line_origin: successor_origin.map(px),
            table_left: None,
            table_top: px(top),
            occupied_bottom: px(end),
        })
    }

    /// 원본 호스트와 뒤 저장 줄이 닫는 전체 개체 프레임을 조회한다.
    /// 수용 예산 때문에 유효 원점을 버리지 않는다. 호출자가 같은 하단으로 fit을 판정한다.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn query_original_control_table_frame(
        &self,
        st: &TypesetState,
        paragraphs: &[crate::model::paragraph::Paragraph],
        para_idx: usize,
        ctrl_idx: usize,
        table: &crate::model::table::Table,
        effective_height: f64,
        host_spacing_before: f64,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        let para = paragraphs.get(para_idx)?;
        let next = paragraphs.get(para_idx + 1)?;
        // 다른 문단만 편집했으면 이 표를 둘러싼 저장 줄과 표는 원본 그대로이므로 프레임이 유효하다.
        if st.col_count != 1
            || !(st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            || (st.profile.session_edited()
                && !(crate::renderer::float_placement::stored_line_origins_are_current(para)
                    && crate::renderer::float_placement::stored_line_origins_are_current(next)
                    && crate::renderer::float_placement::stored_complete_table_source_is_current(
                        table,
                    )))
            || self.render_normalization.table_text_reflowed(table)
        {
            return None;
        }
        let opening = (st.current_items.is_empty()
            && st.current_height == 0.0
            && st.current_zone_y_offset == 0.0)
            .then(|| {
                crate::renderer::float_placement::stored_opening_table_before_host_frame(
                    para,
                    next,
                    table,
                    ctrl_idx,
                    effective_height,
                    self.dpi,
                ).or_else(|| {
                    // 새 단 첫 빈 호스트의 저장 줄은 앞 간격 뒤이지만 개체는
                    // 단 위끝에서 오프셋을 잰다. 다음 저장 줄과 전체 바깥 상자가
                    // 정확히 닫힐 때만 같은 원점을 예약과 paint에 공급한다.
                    let [line] = para.line_segs.as_slice() else { return None; };
                    if line.vertical_pos != crate::renderer::px_to_hwpunit(host_spacing_before, self.dpi) {
                        return None;
                    }
                    crate::renderer::float_placement::ParagraphFloatPlacement::from_empty_stored_ladder_host(
                        para, next, table, 0.0, host_spacing_before, effective_height, false, self.dpi,
                    )
                })
            })
            .flatten();
        let overlay_frame = self.stored_overlay_page_table_frame(
            st,
            paragraphs,
            para_idx,
            ctrl_idx,
            table,
            effective_height,
            host_spacing_before,
            styles,
        );
        let mut placement = overlay_frame
            .or_else(|| {
                (para_idx == 0
                    && st
                        .current_items
                        .iter()
                        .all(|item| matches!(item, PageItem::Table { para_index: 0, .. })))
                .then(|| {
                    crate::renderer::float_placement::stored_opening_serial_table_stack_frame(
                        para,
                        next,
                        ctrl_idx,
                        effective_height,
                        self.dpi,
                    )
                })
                .flatten()
            })
            .or(opening)
            .or_else(|| {
                crate::renderer::float_placement::stored_float_frame_before_tac_line(
                    para,
                    ctrl_idx,
                    table,
                    effective_height,
                    self.dpi,
                )
            })
            .or_else(|| {
                crate::renderer::float_placement::stored_interior_control_table_frame(
                    para,
                    next,
                    ctrl_idx,
                    table,
                    effective_height,
                    st.vpos_page_base.unwrap_or(0),
                    self.dpi,
                )
            })
            .or_else(|| {
                crate::renderer::float_placement::stored_captioned_table_after_host_frame(
                    para,
                    next,
                    ctrl_idx,
                    table,
                    effective_height,
                    st.vpos_page_base.unwrap_or(0),
                    self.dpi,
                )
            })
            .or_else(|| {
                crate::renderer::float_placement::stored_empty_control_table_frame(
                    para,
                    next,
                    table,
                    effective_height,
                    host_spacing_before,
                    // 빈 호스트의 닫힌 개체 프레임은 물리 쪽 기준 저장 좌표다.
                    // 글줄 호스트의 상대 원점처럼 page base를 다시 빼지 않는다.
                    0,
                    self.dpi,
                )
            })
            .or_else(|| {
                crate::renderer::float_placement::stored_float_before_whitespace_line_frame(
                    paragraphs.get(para_idx.checked_sub(1)?)?,
                    para,
                    next,
                    table,
                    effective_height,
                    styles
                        .para_styles
                        .get(next.para_shape_id as usize)
                        .map_or(0.0, |style| style.spacing_before),
                    self.dpi,
                )
            })
            .or_else(|| {
                crate::renderer::float_placement::stored_adjacent_line_table_frame(
                    paragraphs.get(para_idx.checked_sub(1)?)?,
                    para,
                    next,
                    table,
                    effective_height,
                    self.dpi,
                )
            })?;
        // 앞 실제 쪽이 소비한 원본 prefix는 이 단에서 다시 점유하지 않는다.
        // 같은 변환 결과를 fit·예약·paint가 사용한다.
        let consumed =
            crate::renderer::typeset::stored_reset_ownership::consumed_prefix_before_float(
                st, paragraphs, para_idx,
            )
            .map_or(0.0, |origin| hwpunit_to_px(origin, self.dpi));
        let origin = st.current_zone_y_offset + consumed;
        placement.anchor_y -= origin;
        placement.table_top -= origin;
        placement.occupied_bottom -= origin;
        placement.stored_successor_line_origin = placement
            .stored_successor_line_origin
            .map(|end| end - origin);
        // 앞 문단의 편집으로 흐름이 저장 줄의 자리에서 벗어났으면 저장 프레임도 이 자리의 것이
        // 아니다. 글줄을 쌓으며 생기는 반올림 차이만 허용한다.
        const STORED_ANCHOR_ROUNDING_PX: f64 = 1.0;
        if (st.profile.session_edited() || para.stored_flow_shifted)
            && (st.current_height - placement.anchor_y).abs() > STORED_ANCHOR_ROUNDING_PX
        {
            return None;
        }
        (placement.table_top >= 0.0).then_some(placement)
    }

    /// 앞 문단의 저장 줄 끝에서 되감긴 host 가 쪽을 여는 표 아래의 글줄을 저장했는지 확인한다.
    /// 되감김은 원본이 이 문단에서 새 쪽을 열었다는 근거이고, 표 바깥 상자·host 줄·다음 줄이
    /// 닫는 등식은 그 쪽 위끝부터 표 전체가 놓였다는 근거다(문서 이슈 #867 76쪽).
    pub(super) fn stored_opening_host_frame_restarts_page(
        &self,
        st: &TypesetState,
        paragraphs: &[crate::model::paragraph::Paragraph],
        para_idx: usize,
        ctrl_idx: usize,
        table: &crate::model::table::Table,
        effective_height: f64,
    ) -> bool {
        let Some([previous, para, next]) = para_idx
            .checked_sub(1)
            .and_then(|start| paragraphs.get(start..start + 3))
        else {
            return false;
        };
        let (Some(line), Some(before)) = (para.line_segs.first(), previous.line_segs.last()) else {
            return false;
        };
        st.col_count == 1
            && st.current_height > 0.5
            && !st.current_items.is_empty()
            && (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
            && !st.profile.session_edited()
            && !self.render_normalization.table_text_reflowed(table)
            && !is_synthetic_line_seg(before)
            && line.vertical_pos < before.vertical_pos.saturating_add(before.line_height)
            && effective_height <= st.base_available_height()
            && crate::renderer::float_placement::stored_opening_table_before_host_frame(
                para,
                next,
                table,
                ctrl_idx,
                effective_height,
                self.dpi,
            )
            .is_some()
    }

    /// 폭0 개체 앵커는 표·캡션 바깥 상자를 소유한다. 선언된 표 높이만으로
    /// 본문 예산을 넘는 캡션을 수용할 수 없다.
    pub(in crate::renderer::typeset) fn query_captioned_column_rowbreak_placement(
        &self,
        st: &TypesetState,
        para: &crate::model::paragraph::Paragraph,
        table: &crate::model::table::Table,
        host_before: f64,
        table_and_caption_height: f64,
        anchor_offset_consumed: bool,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        // This plan opens a column from its flow origin. Within a populated
        // column the saved paragraph anchor owns the table and caption; the
        // measured cursor alone cannot replace that anchor.
        if !st.current_items.is_empty() || st.current_height > 0.5 {
            return None;
        }
        self.query_captioned_rowbreak_frame(
            st,
            para,
            table,
            host_before,
            table_and_caption_height,
            None,
            anchor_offset_consumed,
        )
    }

    /// A caption closes the same object frame as its rows. A declared row
    /// height cannot substitute for the caption or its closing outer space.
    /// Preserve an independently resolved origin within a populated column.
    pub(in crate::renderer::typeset) fn query_captioned_rowbreak_frame(
        &self,
        st: &TypesetState,
        para: &crate::model::paragraph::Paragraph,
        table: &crate::model::table::Table,
        host_before: f64,
        table_and_caption_height: f64,
        resolved_origin: Option<crate::renderer::float_placement::ParagraphFloatPlacement>,
        anchor_offset_consumed: bool,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        use crate::renderer::float_placement as placement;
        let opens = placement::stored_hwpx_cut_owns_outer_frame(
            st.profile.hwpx_stored_layout()
                && !st.profile.hwp5_origin_hwpx()
                && !st.profile.session_edited(),
            para,
            table,
        ) || placement::column_rowbreak_fragment_opens_outer_top(
            st.profile.hwpx_stored_layout(),
            (st.profile.hwpx_stored_layout() || st.profile.hwp5_stored_pagination_layout())
                .then_some(para),
            table,
            false,
            0,
            &[],
            st.current_height <= 0.5,
        );
        let signed_offset = signed_hwpunit(table.common.vertical_offset);
        // 이 계획은 문단에 고정된 개체를 앞으로 전진시킨다. 절대 기준 좌표,
        // 가운데·아래 정렬과 뒤쪽 앵커는 기존 위치 결정 경로를 유지하며,
        // 앞으로 진행하는 흐름 상자로 재해석하지 않는다.
        if !opens
            || !matches!(
                table.common.vert_rel_to,
                crate::model::shape::VertRelTo::Para
            )
            || !matches!(
                table.common.vert_align,
                crate::model::shape::VertAlign::Top | crate::model::shape::VertAlign::Inside
            )
            || signed_offset < 0
            || !placement::object_only_saved_table_anchor(para, table)
            || !table.caption.as_ref().is_some_and(|caption| {
                matches!(
                    caption.direction,
                    crate::model::shape::CaptionDirection::Top
                        | crate::model::shape::CaptionDirection::Bottom
                )
            })
        {
            return None;
        }
        // [#9060] 앞 쪽에서 첫 유닛을 받지 못해 이월한 표는 그 쪽의 앵커에서 이미 문단
        // 거리를 썼다. 새 쪽에서는 본문 위끝 + 바깥 위 여백 + 위 캡션에서 연다(한/글
        // 2020·2024 Print 합성 M2_full 3쪽 164px, ODA 보고서 148쪽 164px). 앵커가 실제로
        // 이 쪽 위끝에 놓인 표(쪽 나눔·흐름으로 넘어온 문단)는 거리를 그대로 쓴다.
        let offset_consumed = anchor_offset_consumed
            || st.current_items.is_empty()
                && st.current_height < 1.0
                && placement::para_offset_consumed_by_page_break(
                    para,
                    table,
                    st.base_available_height(),
                    self.dpi,
                );
        let top = st.current_height
            + host_before
            + if offset_consumed {
                0.0
            } else {
                hwpunit_to_px(signed_offset, self.dpi)
            };
        let mut frame = resolved_origin.unwrap_or(placement::ParagraphFloatPlacement {
            flow: placement::ParagraphFloatFlow::NextLine,
            anchor_y: st.current_height,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
            table_top: top,
            occupied_bottom: top,
        });
        frame.occupied_bottom = frame.table_top
            + table_and_caption_height
            + placement::column_rowbreak_caption_outer_spacing_px(opens, para, table, self.dpi);
        Some(frame)
    }

    pub(super) fn query_whole_table_fit(
        &self,
        st: &TypesetState,
        input: BlockTableInput<'_>,
        fit: WholeFitInput,
    ) -> WholeFit {
        let BlockTableInput {
            para_idx,
            ctrl_idx,
            para,
            table,
            ft,
            fmt,
            mt,
            styles,
            paragraphs_all,
            ..
        } = input;
        let WholeFitInput {
            next_starts_new_page,
            next_rewinds_after_table,
            host_spacing_total,
            table_total,
            available,
            declared_object_total,
            single_row_object_declared_fits_current,
        } = fit;
        let para_has_stored_line_seg = para.line_segs.iter().any(|ls| !is_synthetic_line_seg(ls));

        let fits_after_overlay_shapes =
            st.current_column_has_only_overlay_shapes() && table_total <= available + 12.0;
        // [#3820] 저장된 쪽 끝 일반 RowBreak 표는 whole-fit 판단이
        // 저장 common.height(`table_total`)만 보면, renderer가 실제로 paint할 행
        // footprint보다 작게 판정해 footer 아래까지 행을 보존한다. source의 다음
        // 문단 vpos rewind가 physical fragment 경계를 명시하고, rowspan/cell-footnote가
        // 없는 ordinary-row 형상에서만 measured row footprint를 권위로 삼는다.
        // 같은 저장 경계를 가진 미편집 HWPX도 동일 계약을 소비한다. 편집·재조판
        // HWPX, 쪽 상단 표, 행 병합 및 실제 행 내부 컷은 기존 경로를 유지한다.
        let stored_rewinding_rowbreak_uses_painted_row_footprint = (st.profile.hwp5_stored_pagination_layout()
                || (st.profile.hwpx_stored_layout()
                    && !st.profile.session_edited()
                    && st.col_count == 1
                    && !self.render_normalization.table_text_reflowed(table)))
                && !table.common.treat_as_char
                && is_para_topbottom_float(&table.common)
                && matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                )
                && table.row_count > 1
                && ft.table_footnotes.is_empty()
                && st.current_height >= st.base_available_height() * 0.5
                && table.cells.iter().all(|cell| cell.row_span == 1)
                // 물리 조각 경계는 뒤 호스트뿐 아니라 마지막 셀의 저장 줄에도
                // 기록될 수 있다. 둘 다 원본이 소유한 되감김이며, 셀 안 경계를
                // 무시하면 선언 높이만 보는 판단이 실제 행을 하나 더 수용한다.
                && (next_rewinds_after_table
                    || rowbreak_table_has_internal_saved_vpos_reset(table));
        let measured_row_table_height = mt.as_ref().and_then(|measured| {
            (!measured.row_heights.is_empty()).then(|| {
                measured.row_heights.iter().sum::<f64>()
                    + measured.cell_spacing * measured.row_heights.len().saturating_sub(1) as f64
            })
        });
        // 통째 표는 중첩 셀을 포함한 모든 측정 행을 실제로 그린다.
        // 부분 컷의 저장 프레임/viewport 술어로 이 전체 footprint를 제외하면
        // 한 정상 셀 때문에 실제 행 합보다 작은 개체 선언 높이만 수용하게 된다.
        // 내용 컷이 필요한 경우의 예약·배치는 fragment 경로가 별도로 소유한다.
        let reflowed_table_uses_painted_whole_rows = table.row_count > 0
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && self.render_normalization.table_text_reflowed(table);
        let uses_painted_row_footprint_for_whole_fit =
            (stored_rewinding_rowbreak_uses_painted_row_footprint
                || reflowed_table_uses_painted_whole_rows)
                && measured_row_table_height
                    .is_some_and(|height| height > ft.effective_height + 0.5);
        let whole_fit_table_total = if uses_painted_row_footprint_for_whole_fit {
            table_total.max(measured_row_table_height.unwrap_or(0.0) + host_spacing_total)
        } else {
            table_total
        };
        if std::env::var("RHWP_TABLE_DRIFT").is_ok() {
            eprintln!(
                "TABLE_PAINT_FOOTPRINT pi={} native={} rewind={} measured={:.1} effective={:.1} whole_fit={}",
                para_idx,
                st.profile.hwp5_stored_pagination_layout(),
                next_rewinds_after_table,
                measured_row_table_height.unwrap_or(0.0),
                ft.effective_height,
                uses_painted_row_footprint_for_whole_fit,
            );
        }
        // [#2097/#2105] 한글의 실제 행높이 합은 저장 선언 높이와 일치한다(1730000
        // 새만금 COM 3자 비교: 저장 910.5px = 한글 910.6px vs rhwp 실측 954.1px).
        // 셀 내용 실측 팽창으로 측정 fit 이 실패해도 선언 높이가 현재 쪽에 들어가면
        // 통째 배치해 마지막 행 sliver 여분 페이지를 막는다. 쪽나눔=None(#2097)은
        // 한글이 행 컷하지 않는 표, RowBreak(#2105, 19378753 밀양시 907.7px 선언
        // vs 955.9px 실측)는 "나눔 허용"이지 강제가 아니라 선언 fit 시 한글도 나누지
        // 않는다 — 선언이 fit 하지 않는 다쪽 표의 분할 의미론은 불변. CellBreak 는
        // 셀 중간 컷 의미론이 별개라 비대상. advance 는 측정 table_total 을 유지해
        // 같은 쪽 후속 겹침을 차단한다.
        // 새 조각의 RowBreak 표는 앞 흐름이 없어 선언 높이와 충돌하지 않는다.
        // 조각 중간에서는 원본 호스트가 개체 하단을 같은 본문 안에 기록했을 때만
        // 선언을 신뢰한다. 실측 초과량만으로 글꼴 메트릭 차이와 원본 조각 경계를
        // 구분할 수 없다.
        let rowbreak_at_fragment_start = st.current_items.is_empty();
        let midpage_rowbreak_has_saved_object_bottom = para
            .line_segs
            .iter()
            .find(|ls| !is_synthetic_line_seg(ls))
            .is_some_and(|seg| {
                let base = st.vpos_page_base.unwrap_or(0);
                let v_off = signed_hwpunit(table.common.vertical_offset);
                let top_hu = seg
                    .vertical_pos
                    .saturating_add(v_off.max(0))
                    .saturating_sub(base);
                let bottom_hu =
                    top_hu.saturating_add(table.common.height.min(i32::MAX as u32) as i32);
                hwpunit_to_px(bottom_hu, self.dpi) <= available
            });
        // 저장 개체 높이가 앞 행 몇 개의 합과 정확히 같으면 그 높이는 표 전체가 아니라
        // 첫 조각의 프레임이다. 전체 행이 남은 본문을 넘을 때 이 값으로 통째 수용하면
        // 다음 쪽이 소유한 행까지 본문 아래에 그린다. 표가 차지하는 자리에는 바깥 여백도
        // 들어간다(문서 #510 26쪽: 스물네 행은 들어가지만 위 여백 141HU를 더하면 넘친다).
        let declared_height_is_first_fragment = st.current_height + table_total > available + 0.5
            && mt.as_ref().is_some_and(|measured| {
                leading_rows_own_declared_height(
                    &measured.row_heights,
                    measured.cell_spacing,
                    hwpunit_to_px(signed_hwpunit(table.common.height), self.dpi),
                    hwpunit_to_px(1, self.dpi),
                )
            });
        let declared_fit_scope_ok = match table.layout_page_break() {
            crate::model::table::TablePageBreak::None => true,
            crate::model::table::TablePageBreak::RowBreak => {
                !declared_height_is_first_fragment
                    && (rowbreak_at_fragment_start || midpage_rowbreak_has_saved_object_bottom)
            }
            crate::model::table::TablePageBreak::CellBreak => false,
        };
        // 텍스트 셀의 저장 줄 프레임이 각 선언 셀 안에 들어가고 표 개체 프레임이
        // 선언 행 형상을 소유할 때만 선언 셀 상자를 신뢰한다. 비율이나 상한만으로
        // 브라우저 측정 팽창과 실제로 큰 원본 행을 구분할 수 없다. 셀 프레임만으로도
        // 오래된 짧은 표 개체와 원본이 소유한 RowBreak 조각을 구분할 수 없다.
        let declared_excess_has_source_frame =
            table_declared_height_has_stored_cell_content_frame(table, self.dpi)
                && (!matches!(
                    table.layout_page_break(),
                    crate::model::table::TablePageBreak::RowBreak
                ) || table_declared_object_covers_cell_row_frames(table, self.dpi));
        // HWPX에서는 `treatAsChar` bit만으로 inline 표가 되지 않는다. stored-layout
        // 문서의 `flowWithText=0` 표는 block table인데, raw bit를 그대로 사용하면
        // declared whole-fit에서 제외되어 generic row cut이 저장 row height를 다시
        // 팽창시키고, 실제로 들어가는 표까지 다음 쪽으로 조기 이월한다 (#3820 p144).
        // 이 좁은 경로는 쪽나눔=None·footnote 없음·실측 높이 fit을 함께 요구한다.
        // 진짜 inline TAC와 native HWP5의 기존 정책은 `uses_tac_table_flow`에 맡긴다.
        let hwpx_noninline_tac_measured_fit = self.profile.get().hwpx_stored_layout()
            && table.common.treat_as_char
            && !self.uses_tac_table_flow(table)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::None
            )
            && ft.table_footnotes.is_empty()
            && st.current_height + ft.effective_height <= available + 0.5;
        // [편집 세션] 셀 편집으로 실측이 선언을 넘게 자란 표는 선언 기준 whole-fit
        // 이 무의미하다 — 선언으로는 "들어간다"인데 실측은 본문 하단을 넘어,
        // 표가 앞 쪽에 잘린 채 남는다(셀 Enter 재현). 실측을 fit 기준으로 써서
        // 넘치면 이월·스캔 경로로 넘긴다.
        let session_grown_measured_fit = self.profile.get().session_edited()
            && ft.effective_height > declared_object_total + 8.0;
        let declared_fit_height = if hwpx_noninline_tac_measured_fit || session_grown_measured_fit {
            ft.effective_height
        } else {
            declared_object_total
        };
        // 저장 RowBreak 개체 프레임은 본문에 들어가지만 브라우저 측정이 표를
        // 반올림 정도 아래로 둘 수 있다. 비TAC·각주 없음 형상에서는 HWP/HWPX
        // 모두 선언 프레임을 원본 소유 경계로 유지한다. 실제로 큰 표는 실측 본문이
        // 좁은 변환 경계2px를 넘으므로 행 스캐너로 간다.
        const NEAR_MEASURED_ROWBREAK_FIT_PX: f64 = 2.0;
        // 첫 논리 행에서 시작하는 세로 병합은 그 행과 다음 행을 하나의 저장
        // 밴드로 만든다. 선언 개체가 본문에 들어가는데 밴드 앞에서 나누면
        // 테두리만 있는 조각이 남는다.
        let has_leading_rowspan_band = table
            .cells
            .iter()
            .any(|cell| cell.row == 0 && cell.row_span > 1);
        // 저장 원본 프레임이 아니므로 host 줄과 바깥 여백도 물리 예산에 남는다.
        // 그림 전용 재조판 셀의 내용 하한과 같은 소유 질의를 사용한다.
        let near_measured_occupied_height = if table
            .cells
            .iter()
            .any(crate::renderer::height_measurer::unstored_square_picture_cell_owns_padding)
        {
            table_total
        } else {
            ft.effective_height
        };
        let near_measured_rowbreak_fits = !table.common.treat_as_char
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && ft.table_footnotes.is_empty()
            // HWPX 저장 조판은 Native HWP5 표 선언과 별도의 페이지 프레임을
            // 보존한다. 실측이 근접한 경우의 수용은 변환 출처의 계약이다.
            // Native HWP5와 HWP5 출처 HWPX는 개체 프레임이 모든 선언 행 형상을
            // 소유함도 입증해야 한다(#5128 표174/193/203/284 통째 흡수 방지).
            && (!st.profile.hwp5_stored_pagination_layout()
                || declared_excess_has_source_frame
                || has_leading_rowspan_band)
            && !declared_height_is_first_fragment
            && declared_object_total > host_spacing_total
            && st.current_height + declared_object_total <= available
            && st.current_height + near_measured_occupied_height
                <= available + NEAR_MEASURED_ROWBREAK_FIT_PX;
        // HWPX CELL(RowBreak) TAC 표는 일반적으로 선언 높이가 current fragment의
        // source-owned table frame이다. 단, 단일 빈 host의 유일한 non-synthetic
        // LINE_SEG가 다행 measured table보다 짧으면 그 line은 table band를 소유하지
        // 않는다. 이 예외만 declared-fit에서 제외해 measured table과 뒤 문단이
        // 같은 쪽에 겹치는 것을 막는다. 나머지 CELL/TAC 문서는 기존 declared-fit
        // 호환 경로를 유지한다.
        let hwpx_tac_cell_leftover_missing_owned_line = st.profile.hwpx_stored_layout()
            && table.common.treat_as_char
            && table.common.flow_with_text
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && para.controls.len() == 1
            && table.row_count == 3
            && table.col_count == 1
            && table.cells.len() == 3
            && !table.repeat_header
            && !para_has_visible_text(para)
            && fmt.line_heights.len() == 1
            && para.line_segs.len() == 1
            && para.line_segs.first().is_some_and(|seg| {
                !is_synthetic_line_seg(seg)
                    && hwpunit_to_px(seg.line_height, self.dpi) + 0.5 < ft.total_height
            });
        // [#6448] HWPX `pageBreak="CELL"`은 모델 RowBreak다. 글자처럼 취급 표는
        // 일반 declared-fit에서 제외되어 measured expansion으로 다음 쪽에 통째
        // 이월될 수 있다. leftover에 declaration이 들어가면 source frame을
        // 존중하되, 위의 누락 host-line 형상은 physical band 경로로 보낸다.
        let hwpx_tac_cell_leftover_declared_fits = st.profile.hwpx_stored_layout()
            && table.common.treat_as_char
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && ft.table_footnotes.is_empty()
            && declared_object_total > host_spacing_total
            && !st.current_items.is_empty()
            && st.current_height + declared_object_total <= available
            && !hwpx_tac_cell_leftover_missing_owned_line;
        let declared_table_whole_fits = near_measured_rowbreak_fits
            || hwpx_tac_cell_leftover_declared_fits
            || (!uses_painted_row_footprint_for_whole_fit
                && declared_fit_scope_ok
                // 이 HWPX 호환 경로는 선언 개체 대신 실측 표 높이를 사용한다.
                // 이 프로필에서 높이의 권위가 아닌 선언 개체에 모든 셀 행을
                // 덮도록 요구하면 실제로 들어가는 flowWithText=0 표도
                // 선언만을 이유로 행 내부에서 나뉜다.
                && (hwpx_noninline_tac_measured_fit || declared_excess_has_source_frame)
                && !ft.strict_following_plain_text_fit
                && (!table.common.treat_as_char || hwpx_noninline_tac_measured_fit)
                && declared_object_total > host_spacing_total
                && st.current_height + declared_fit_height <= available);
        // 빈 host의 단일 inline 표에서 저장 LineSeg 높이와 table common 높이가
        // 정확히 같으면, 그 LineSeg는 표의 실제 physical frame이다. 누적 측정이
        // source top을 지나쳤더라도 frame 전체가 현재 body 안에 있으면 source
        // frame이 generic table_total보다 page owner를 우선한다.
        let saved_single_inline_table_source_frame = (table.common.treat_as_char
            && table.row_count == 1
            && table.col_count == 1
            && table.cells.len() == 1
            && para.controls.len() == 1
            && !para_has_visible_text(para)
            && ft.table_footnotes.is_empty())
        .then(|| {
            let mut source_lines = para
                .line_segs
                .iter()
                .filter(|seg| !is_synthetic_line_seg(seg));
            let seg = source_lines.next()?;
            if source_lines.next().is_some()
                || seg.line_height != table.common.height.min(i32::MAX as u32) as i32
            {
                return None;
            }
            line_seg_visible_bounds_px(seg, st.vpos_page_base.unwrap_or(0), self.dpi)
        })
        .flatten()
        .filter(|(source_top, source_bottom)| {
            *source_top < st.current_height && *source_bottom <= available
        });
        // RowBreak 표는 common.height가 첫 fragment만 뜻할 수도 있다. cell
        // 내부 reset 없이 다음 host가 새 물리 page를 명시할 때만, object frame을
        // 현 page 전체를 소유한 frame으로 쓴다.
        // 전체 저장 프레임은 컨테이너가 아니라 원본 조판 계보의 계약이다.
        // HWPX에서 저장한 HWP와 HWP5 원본에서 내보낸 HWPX도 같은 근거를 소비한다.
        let saved_rowbreak_object_frame = ((st.profile.hwpx_stored_layout()
            || st.profile.hwp5_stored_pagination_layout())
            && !table.common.treat_as_char
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && para.controls.len() == 1
            && !para_has_visible_text(para)
            && ft.table_footnotes.is_empty()
            && signed_hwpunit(table.common.vertical_offset) <= 0
            && next_starts_new_page
            && !declared_height_is_first_fragment
            // [#7336] 저장 object frame 은 **현재 쪽**의 소유권만 말한다. 선언
            // `common.height` 가 첫 조각만 뜻할 수 있다는 위 계약은 그대로 두되,
            // 실측 표가 본문 한 쪽에도 들어가지 않으면 그 표는 반드시 여러 조각으로
            // 나뉘어야 하므로 선언 frame 이 쪽 소유의 권위가 될 수 없다.
            //
            // `samples/issue7336/stored_frame_page_larger_rowbreak.hwpx` 실측:
            // 선언 frame 901.2px 로 통째 배치했는데 페인터가 3,676px 를 그려 본문
            // 아래로 2,742px 가 넘쳤고 '2-3. 추진일정' 절이 통째로 사라졌다
            // (한/글 2024 7쪽 vs rhwp 4쪽). 이 경우 종전대로 행 컷 스캐너에 맡긴다.
            && table_total - host_spacing_total <= st.base_available_height() + 0.5
            && !rowbreak_table_has_internal_saved_vpos_reset(table))
        .then(|| {
            let mut source_lines = para
                .line_segs
                .iter()
                .filter(|seg| !is_synthetic_line_seg(seg));
            let seg = source_lines.next()?;
            (source_lines.next().is_none())
                .then(|| line_seg_visible_bounds_px(seg, st.vpos_page_base.unwrap_or(0), self.dpi))
                .flatten()
        })
        .flatten()
        .and_then(|(source_top, _)| {
            let source_bottom = source_top + declared_object_total - host_spacing_total;
            // 선언 높이는 첫 조각의 프레임일 수 있다. 표 전체가 빈 쪽에 들어가도
            // 현재 저장 원점에서 실측 행을 놓으면 용지 밖으로 나갈 수 있으므로,
            // 같은 원점의 실제 점유 끝도 검사한다. 글앞으로/rowspan 표 역시
            // 블록 흐름에 들어온 뒤에는 선언 프레임으로 남은 행을 숨길 수 없다.
            let below_body_slack = (st.layout.page_height
                - (st.layout.body_area.y + st.layout.body_area.height))
                .max(0.0);
            let painted_source_bottom = source_top + (table_total - host_spacing_total).max(0.0);
            if painted_source_bottom > available + below_body_slack + 0.5 {
                return None;
            }
            // A ZIP container does not change the origin of its saved frames.
            // HWP5-origin HWPX keeps the HWP5 frame-acceptance contract.
            let source_frame_matches_profile = if st.profile.hwpx_stored_layout() {
                // A preceding paragraph can finish exactly at the stored table
                // origin. This is the same complete frame as one whose origin
                // the measured cursor has passed; trailing host spacing must
                // not split its last row. The frame/one-page/reset guards above
                // still exclude a first-fragment height of a multi-page table.
                source_top <= st.current_height + source_top.abs().max(1.0) * 1e-9
                    && source_bottom <= available
            } else {
                native_hwp5_saved_rowbreak_tail_frame_matches(
                    source_top,
                    source_bottom,
                    st.current_height,
                    available,
                )
            };
            source_frame_matches_profile.then_some((source_top, source_bottom))
        });
        let saved_table_source_frame =
            saved_single_inline_table_source_frame.or(saved_rowbreak_object_frame);
        let closed_source_frame_placement = self
            .query_closed_source_frame_placement(
                st,
                paragraphs_all,
                para_idx,
                table,
                ft.effective_height,
                available,
            )
            .or_else(|| {
                self.query_original_control_table_frame(
                    st,
                    paragraphs_all,
                    para_idx,
                    ctrl_idx,
                    table,
                    ft.effective_height,
                    fmt.spacing_before,
                    styles,
                )
            });
        WholeFit {
            para_has_stored_line_seg,
            fits_after_overlay_shapes,
            stored_rewinding_rowbreak_uses_painted_row_footprint,
            whole_fit_table_total,
            hwpx_noninline_tac_measured_fit,
            declared_table_whole_fits,
            saved_table_source_frame,
            closed_source_frame_placement,
        }
    }
}

/// 저장 개체 높이가 마지막 행을 뺀 앞쪽 행들의 합과 일치하는지 본다.
/// 행 높이는 HWPUNIT 정수를 px로 바꾼 값이므로 행마다 1 HWPUNIT의 오차만 허용한다.
fn leading_rows_own_declared_height(
    row_heights: &[f64],
    cell_spacing: f64,
    declared: f64,
    unit: f64,
) -> bool {
    let Some((_, leading)) = row_heights.split_last() else {
        return false;
    };
    let mut end = 0.0;
    leading.iter().enumerate().any(|(row, height)| {
        end += height + if row > 0 { cell_spacing } else { 0.0 };
        (end - declared).abs() <= (row + 1) as f64 * unit
    })
}
