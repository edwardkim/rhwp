//! 확정한 항목·흐름·소유권 표시의 적용. fit 조건을 다시 계산하지 않는다.
use super::TypesetState;
use crate::model::control::Control;
use crate::renderer::typeset::{
    DeferredSquarePictureControl, EndnoteRef, HeaderFooterApply, HeaderFooterRef, PageItem,
    PaginationResult, Paragraph, VisibleFloatExclusion,
};

impl TypesetState {
    pub(in crate::renderer::typeset) fn set_hidden_line_reflow_active(&mut self, active: bool) {
        self.data.hidden_line_reflow_active = active;
    }

    pub(in crate::renderer::typeset) fn set_page_band_host_line(
        &mut self,
        line: Option<(usize, usize, f64, i32)>,
    ) {
        self.data.page_band_host_line = line;
    }

    pub(in crate::renderer::typeset) fn replace_deferred_table_successor_start(
        &mut self,
        start: Option<usize>,
    ) -> Option<usize> {
        std::mem::replace(&mut self.data.deferred_table_successor_start, start)
    }

    pub(in crate::renderer::typeset) fn defer_table_terminal_gap(
        &mut self,
        para_index: usize,
        control_index: usize,
    ) {
        self.data.pending_table_terminal_gap = Some(super::data::DeferredTableTerminalGap {
            para_index,
            control_index,
            flow_end: self.data.current_height,
            page_index: self.data.pages.len(),
            column_index: self.data.current_column,
        });
    }

    /// 지연 표 뒤 줄은 원래 host가 아니라 현재 물리 흐름에서 증명한다.
    /// 사이 문단이 공간을 소비하거나 쪽/단이 바뀌면 그 계약은 종료한다.
    pub(in crate::renderer::typeset) fn consume_pending_table_terminal_gap(
        &mut self,
        para_index: usize,
        paragraphs: &[Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) {
        let Some(witness) = self.data.pending_table_terminal_gap.take() else {
            return;
        };
        if witness.page_index != self.data.pages.len()
            || witness.column_index != self.data.current_column
            || witness.flow_end != self.data.current_height
        {
            return;
        }
        let Some(para) = paragraphs.get(para_index) else {
            return;
        };
        let Some(crate::model::control::Control::Table(table)) = paragraphs
            .get(witness.para_index)
            .and_then(|host| host.controls.get(witness.control_index))
        else {
            return;
        };
        if let Some(gap) = crate::renderer::float_placement::stored_terminal_empty_line_gap(
            para,
            table,
            styles,
            self.data.profile,
            witness.flow_end,
            dpi,
        ) {
            if std::env::var_os("RHWP_DIAG_SCAN").is_some() {
                eprintln!(
                    "DIAG_SCAN DEFERRED_TERMINAL_GAP pi={} ci={} next={} flow={:.3} gap={:.3}",
                    witness.para_index, witness.control_index, para_index, witness.flow_end, gap,
                );
            }
            self.advance_flow_by(gap);
            self.record_stored_paragraph_flow_end(witness.para_index, self.data.current_height);
        } else if para.controls.is_empty() && !super::super::para_has_visible_text(para) {
            // 글자가 없다고 줄 상자를 없애지 않는다. 기존 문단 fit가 그 줄을
            // 수용하면 실제 흐름 전진으로 다음 호출에서 witness가 폐기된다.
            self.data.pending_table_terminal_gap = Some(witness);
        }
    }

    pub(in crate::renderer::typeset) fn discard_terminal_blank_only_page(
        &mut self,
        paragraphs: &[Paragraph],
    ) {
        super::finalize::discard_terminal_blank_only_page(&mut self.data.pages, paragraphs);
    }
    pub(in crate::renderer::typeset) fn finalize_pages(
        &mut self,
        entries: &[(usize, HeaderFooterRef, bool, HeaderFooterApply)],
        number: &Option<crate::model::control::PageNumberPos>,
        paragraphs: &[Paragraph],
    ) {
        super::finalize::finalize_pages(&mut self.data.pages, entries, number, paragraphs);
    }
    pub(in crate::renderer::typeset) fn finalize_pages_with_storage<S: crate::storage::Storage>(
        &mut self,
        entries: &[(usize, HeaderFooterRef, bool, HeaderFooterApply)],
        number: &Option<crate::model::control::PageNumberPos>,
        paragraphs: &[Paragraph],
        storage: &S,
    ) -> Result<(), S::Error> {
        super::finalize::finalize_pages_with_storage(
            &mut self.data.pages,
            entries,
            number,
            paragraphs,
            storage,
        )
    }
    pub(in crate::renderer::typeset) fn append_item(&mut self, item: PageItem) {
        match self.append_item_with_storage(item, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn append_item_with_storage<S: crate::storage::Storage>(
        &mut self,
        item: PageItem,
        storage: &S,
    ) -> Result<(), S::Error> {
        // 본문 표의 공통 이어받기도 등록된 미주 문단의 소속을 유지한다.
        // 단 전환은 이 표시를 초기화하므로 각 조각의 소유에서 다시 게시한다.
        if crate::renderer::typeset::page_item_para_index(&item).is_some_and(|index| {
            self.data.endnote_para_base.is_some_and(|base| {
                index >= base && index - base < self.data.endnote_paragraphs.len()
            })
        }) {
            self.data.current_endnote_flow = true;
        }
        storage.push(&mut self.data.current_items, item)?;

        Ok(())
    }
    pub(in crate::renderer::typeset) fn remove_last_item(&mut self) -> Option<PageItem> {
        self.data.current_items.pop()
    }
    pub(in crate::renderer::typeset) fn advance_flow_by(&mut self, height: f64) {
        self.data.current_height += height;
    }
    pub(in crate::renderer::typeset) fn reclaim_flow_by(&mut self, height: f64) {
        self.data.current_height -= height;
    }
    pub(in crate::renderer::typeset) fn align_flow_to(&mut self, height: f64) {
        self.data.current_height = height;
    }
    pub(in crate::renderer::typeset) fn collect_endnote(&mut self, note: EndnoteRef) {
        self.data.endnotes.push(note);
    }
    pub(in crate::renderer::typeset) fn suppress_endnotes(&mut self) {
        self.data.endnotes.clear();
    }
    pub(in crate::renderer::typeset) fn extend_synthetic_wrap_rects(
        &mut self,
        rects: Vec<(f64, f64, f64, f64)>,
    ) {
        self.data.wrap_synth_rects.extend(rects);
    }
    pub(in crate::renderer::typeset) fn defer_behind_wrap_absorption<S: crate::storage::Storage>(
        &mut self,
        anchor: usize,
        para_index: usize,
        paragraphs: &[Paragraph],
        dpi: f64,
        storage: &S,
    ) -> Result<(), S::Error> {
        let origin = crate::renderer::typeset::controls::overlay_blank_run::stored_blank(
            self, paragraphs, para_index, dpi,
        );
        let wrap = crate::renderer::pagination::WrapAroundPara {
            para_index,
            table_para_index: anchor,
            has_text: false,
            start_line: 0,
            end_line: usize::MAX,
        };
        storage.push(&mut self.data.behind_pending_absorbs, (wrap, origin))
    }
    /// 겹침 불허 그림 무리에서 다음 새 쪽 맨 위로 옮길 그림을 줄 세운다.
    pub(in crate::renderer::typeset) fn queue_cascaded_pile_picture(
        &mut self,
        para_index: usize,
        control_index: usize,
    ) {
        self.data
            .cascaded_pile_pictures
            .push_back((para_index, control_index));
    }
    /// 쪽이 모자라 아직 옮기지 못한 무리 그림을 현재 쪽 맨 앞에 둔다.
    pub(in crate::renderer::typeset) fn place_remaining_pile_pictures_on_current_page(&mut self) {
        let data = &mut *self.data;
        data.page_start_pile_pictures
            .extend(data.cascaded_pile_pictures.drain(..));
    }
    pub(in crate::renderer::typeset) fn defer_square_picture(
        &mut self,
        picture: DeferredSquarePictureControl,
    ) {
        self.data.deferred_next_page_square_pictures.push(picture);
    }
    /// 이 쪽 맨 위로 이월한 어울림 그림이 문단의 자기 그림을 밀어 내린 앵커(단 위끝 기준 px).
    pub(in crate::renderer::typeset) fn anchor_below_page_start_picture(
        &self,
        paragraphs: &[Paragraph],
        (para_index, control_index): (usize, usize),
        host_top: f64,
        dpi: f64,
    ) -> Option<f64> {
        let Control::Picture(own) = paragraphs.get(para_index)?.controls.get(control_index)? else {
            return None;
        };
        self.data
            .page_start_square_pictures
            .iter()
            .filter(|deferred| deferred.wrap_target_para_indices.contains(&para_index))
            .find_map(|deferred| {
                let Control::Picture(opened) = paragraphs
                    .get(deferred.para_index)?
                    .controls
                    .get(deferred.control_index)?
                else {
                    return None;
                };
                crate::renderer::typeset::controls::deferred_picture::picture_below_page_start_picture(
                    opened, own, host_top, dpi,
                )
            })
    }
    /// [#10692] 본문 아래 끝을 넘어 다음 쪽 맨 위로 가는 개체의 자리를, 먼저 이월한 개체와 함께 정한다.
    ///
    /// `overflow_para_object_next_page_placement` 는 개체 하나만 보고 다음 쪽 맨 위를 정한다. 한/글은
    /// 두 자리차지 개체가 모두 겹침을 허용하지 않고 가로로 겹치면 뒤 개체를 먼저 이월한 개체 아래에
    /// 놓고, 남은 높이에 들지 않으면 그다음 쪽 맨 위로 보낸다. 한쪽이라도 겹침을 허용하거나 가로로
    /// 떨어진 개체는 같은 위 끝에 둔다. 쌓지 않는 개체는 맨 위에 두되, 먼저 놓인 자리차지 개체가 민
    /// 글의 시작을 되돌리지 않는다. 저장 줄이 자리를 증명한 이월은 이 경로를 지나지 않는다. 쪽 번호
    /// `None` 은 바로 다음 쪽이다.
    pub(in crate::renderer::typeset) fn place_with_deferred_frames(
        &self,
        paragraphs: &[Paragraph],
        (para_index, control_index): (usize, usize),
        placement: crate::renderer::float_placement::ParagraphFloatPlacement,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) -> (
        crate::renderer::float_placement::ParagraphFloatPlacement,
        Option<usize>,
    ) {
        let next_page = self.data.pages.len() + 1;
        let frames = &self.data.deferred_next_page_stored_frames;
        let page_of = |frame: &crate::renderer::typeset::DeferredStoredFrameControl| {
            frame.target_page.unwrap_or(next_page)
        };
        let allows_overlap = |para: usize, control: usize| match paragraphs
            .get(para)
            .and_then(|para| para.controls.get(control))
        {
            Some(Control::Picture(picture)) => picture.common.allow_overlap,
            Some(Control::Shape(shape)) => shape.common().allow_overlap,
            Some(Control::Table(table)) => table.common.allow_overlap,
            _ => true,
        };
        let (mut page, mut top) = (next_page, 0.0);
        if !allows_overlap(para_index, control_index) && placement.occupied_bottom > 0.0 {
            let range = |para: usize, control: usize| {
                self.float_outer_horizontal_range(paragraphs.get(para)?, control, styles, dpi)
            };
            let own = range(para_index, control_index);
            page = frames
                .iter()
                .filter(|frame| frame.placement.occupied_bottom > 0.0)
                .map(page_of)
                .fold(next_page, usize::max);
            top = frames
                .iter()
                .filter(|frame| page_of(frame) == page)
                .filter(|frame| !allows_overlap(frame.para_index, frame.control_index))
                .filter(|frame| {
                    own.zip(range(frame.para_index, frame.control_index))
                        .is_none_or(|(own, other)| {
                            crate::renderer::float_placement::ranges_overlap(
                                own.0, own.1, other.0, other.1,
                            )
                        })
                })
                .map(|frame| frame.placement.occupied_bottom)
                .fold(0.0, f64::max);
            if top > 0.0 && top + placement.occupied_bottom > self.base_available_height() + 0.5 {
                page += 1;
                top = 0.0;
            }
        }
        let reserved = frames
            .iter()
            .filter(|frame| page_of(frame) == page)
            .map(|frame| frame.placement.occupied_bottom)
            .fold(0.0, f64::max);
        (
            placement.on_shared_page_top(top, reserved),
            (page > next_page).then_some(page),
        )
    }

    /// 떠 있는 개체가 바깥 여백까지 차지하는 가로 구간(쪽 좌표, px).
    fn float_outer_horizontal_range(
        &self,
        para: &Paragraph,
        control_index: usize,
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) -> Option<(f64, f64)> {
        use crate::renderer::float_placement::{
            horizontal_range, signed_hwpunit, FloatPlacementContext,
        };
        let (common, left, right) = match para.controls.get(control_index)? {
            Control::Picture(picture) => (
                &picture.common,
                picture.common.margin.left,
                picture.common.margin.right,
            ),
            Control::Shape(shape) => {
                let common = shape.common();
                (common, common.margin.left, common.margin.right)
            }
            Control::Table(table) => (
                &table.common,
                table.outer_margin_left,
                table.outer_margin_right,
            ),
            _ => return None,
        };
        let px = |hu: i32| crate::renderer::hwpunit_to_px(hu, dpi);
        let (host_left, host_right) =
            styles
                .para_styles
                .get(para.para_shape_id as usize)
                .map_or((0.0, 0.0), |style| {
                    (
                        style.margin_left + style.indent.max(0.0),
                        style.margin_right,
                    )
                });
        let context = FloatPlacementContext::new(self.inline_flow_column())
            .with_body_area(self.data.layout.body_area)
            .with_paper_width(self.data.layout.page_width)
            .with_host_margins(host_left, host_right);
        let (start, end) = horizontal_range(common, px(signed_hwpunit(common.width)), context, dpi);
        Some((start - px(i32::from(left)), end + px(i32::from(right))))
    }

    /// 저장 프레임의 다음 쪽 소유를 현재 호스트 흐름과 분리해 보관한다.
    pub(in crate::renderer::typeset) fn defer_stored_frame(
        &mut self,
        picture: crate::renderer::typeset::DeferredStoredFrameControl,
    ) {
        match self.defer_stored_frame_with_storage(picture, &crate::storage::Unbounded) {
            Ok(()) => (),
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn defer_stored_frame_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        picture: crate::renderer::typeset::DeferredStoredFrameControl,
        storage: &S,
    ) -> Result<(), S::Error> {
        let data = &mut *self.data;
        if let Some(index) = picture.following_body_para_index {
            storage.insert_map(
                &mut data.deferred_source_frame_body_pages,
                index,
                picture.target_page.unwrap_or(data.pages.len() + 2),
            )?;
        }
        if matches!(
            picture.kind,
            super::super::DeferredStoredFrameKind::AbsoluteShape
        ) {
            // 원래 호스트에 도달하기 전 쪽 시작에서 이미 소유한 개체다.
            storage.insert_set(
                &mut data.page_tail_spilled_floats,
                (picture.para_index, picture.control_index),
            )?;
        }
        storage.push(&mut data.deferred_next_page_stored_frames, picture)
    }
    /// 앞 쪽에서 넘쳐 이 쪽 맨 위로 온 어울림 그림이 하단 고정 표 위 `room` 에 들지 않으면 그림만
    /// 한 쪽 더 넘긴다(문서 #968).
    ///
    /// 한/글 2020 Print: 본문 74268, 표 28991, 앵커 줄 1200 에서 그림 높이 44070 은 표와 같은 쪽,
    /// 44090 은 그다음 쪽이다. 앵커 줄을 3000 으로 키우면 경계도 42200 과 42400 사이로 내려간다.
    /// 그림의 위아래 바깥 여백은 높이에 들고, 겹침 허용 여부는 결과를 바꾸지 않는다. 표에 세로
    /// 오프셋이 있으면 넘기지 않는다.
    pub(in crate::renderer::typeset) fn carry_pictures_past_bottom_fixed_band(
        &mut self,
        paragraphs: &[Paragraph],
        room: f64,
        dpi: f64,
    ) {
        use crate::model::shape::TextWrap;
        let data = &mut *self.data;
        if data.col_count != 1 || !data.current_items.is_empty() {
            return;
        }
        let next_page = data.pages.len() + 1;
        let overflows = |frame: &crate::renderer::typeset::DeferredStoredFrameControl| {
            if !matches!(frame.kind, super::super::DeferredStoredFrameKind::Picture)
                || frame.following_body_para_index.is_some()
                || frame.placement.occupied_bottom > 0.0
            {
                return false;
            }
            let Some(Control::Picture(picture)) = paragraphs
                .get(frame.para_index)
                .and_then(|para| para.controls.get(frame.control_index))
            else {
                return false;
            };
            let common = &picture.common;
            let height = crate::renderer::layout::picture_flow_frame_size_hu(picture).1
                + i32::from(common.margin.top)
                + i32::from(common.margin.bottom);
            common.text_wrap == TextWrap::Square
                && crate::renderer::hwpunit_to_px(height, dpi) > room
        };
        let (carried, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut data.page_start_stored_frames)
            .into_iter()
            .partition(overflows);
        data.page_start_stored_frames = kept;
        for mut frame in carried {
            data.paragraph_float_placements
                .remove(&(frame.para_index, frame.control_index));
            frame.target_page = Some(next_page);
            data.deferred_next_page_stored_frames.push(frame);
        }
    }

    /// 앞 쪽에서 이어진 표 조각은 이 쪽으로 넘어온 자리차지 그림에 밀리지 않고 본문 맨 위에서
    /// 시작한다(#11061, 한/글 2024 Print: 조각과 그림이 같은 자리에서 시작한다). 그림의 흐름
    /// 높이를 거두고, 표가 끝나면 `resume_flow_below_carried_pictures` 가 뒤 글에 되돌린다.
    pub(in crate::renderer::typeset) fn open_page_with_continued_table(&mut self) {
        let data = &mut *self.data;
        if data.col_count != 1 || !data.current_items.is_empty() {
            return;
        }
        let bottom = |picture: bool| {
            data.page_start_stored_frames
                .iter()
                .filter(|frame| frame.yields_to_continued_table() == picture)
                .map(|frame| super::carried_frame_flow_bottom(&frame.placement))
                .fold(0.0, f64::max)
        };
        let (carried, others) = (bottom(true), bottom(false));
        if carried <= others || (data.current_height - carried).abs() > 0.01 {
            return;
        }
        data.current_height = others;
        for frame in &data.page_start_stored_frames {
            if !frame.yields_to_continued_table() {
                continue;
            }
            let mut placement = frame.placement;
            placement.flow = crate::renderer::float_placement::ParagraphFloatFlow::StoredPicture {
                next_flow_y: others,
            };
            data.paragraph_float_placements
                .insert((frame.para_index, frame.control_index), placement);
        }
    }

    /// 이어진 표가 끝난 쪽에서, 넘어온 그림이 표보다 아래까지 내려가면 뒤 글은 그림 아래에서 잇는다.
    /// 그 그림 항목만 표 조각 뒤로 옮겨 그리기도 같은 순서로 흐름을 진행한다.
    pub(in crate::renderer::typeset) fn resume_flow_below_carried_pictures(&mut self) {
        let data = &mut *self.data;
        let opened_by_table = |frame: &crate::renderer::typeset::DeferredStoredFrameControl| {
            frame.yields_to_continued_table()
                && super::carried_frame_flow_bottom(&frame.placement) > data.current_height
                && data
                    .paragraph_float_placements
                    .get(&(frame.para_index, frame.control_index))
                    .is_some_and(|placement| placement.flow != frame.placement.flow)
        };
        let (pictures, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut data.page_start_stored_frames)
            .into_iter()
            .partition(opened_by_table);
        data.page_start_stored_frames = rest;
        for mut frame in pictures {
            self.data.current_height = self
                .data
                .current_height
                .max(super::carried_frame_flow_bottom(&frame.placement));
            frame.placement.flow =
                crate::renderer::float_placement::ParagraphFloatFlow::StoredPicture {
                    next_flow_y: self.data.current_height,
                };
            self.data
                .paragraph_float_placements
                .insert((frame.para_index, frame.control_index), frame.placement);
            self.append_item(PageItem::Shape {
                para_index: frame.para_index,
                control_index: frame.control_index,
            });
        }
    }

    /// 첫 쪽의 인증된 시작 밴드를 측정 커서에 설정한다.
    pub(in crate::renderer::typeset) fn initialize_stored_column_band(&mut self, band: f64) {
        self.data.stored_initial_column_band = band;
        self.data.current_height = band;
        self.data.current_start_height = band;
    }

    /// OLE를 넘겨도 현재 단의 뒤 본문은 남은 예산을 계속 소비한다.
    /// 다음 단의 확정 원점은 첫 쪽 공통 밴드를 소비한다.
    pub(in crate::renderer::typeset) fn defer_table_host_ole_to_next_column(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        ctrl: &crate::model::control::Control,
        dpi: f64,
    ) -> bool {
        if self.data.current_column + 1 >= self.data.col_count {
            return false;
        }
        let crate::model::control::Control::Shape(shape) = ctrl else {
            return false;
        };
        let anchor_y = self
            .data
            .deferred_next_column_stored_frames
            .iter()
            .map(|frame| frame.placement.occupied_bottom)
            .fold(
                self.data
                    .pending_body_wide_top_reserve
                    .max(self.data.stored_initial_column_band),
                f64::max,
            );
        let Some(placement) =
            crate::renderer::float_placement::column_ole_placement(shape, anchor_y, dpi)
        else {
            return false;
        };
        let required_height = placement.occupied_bottom - placement.anchor_y;
        if self.data.current_height < 1.0
            || self.data.current_height + required_height <= self.available_height() + 0.5
            || placement.occupied_bottom > self.available_height()
        {
            return false;
        }
        self.data.deferred_next_column_stored_frames.push(
            crate::renderer::typeset::DeferredStoredFrameControl {
                target_page: None,
                kind: crate::renderer::typeset::DeferredStoredFrameKind::Picture,
                para_index: para_idx,
                control_index: ctrl_idx,
                placement,
                following_body_para_index: None,
            },
        );
        true
    }
    pub(in crate::renderer::typeset) fn activate_next_column_stored_frames(&mut self) {
        match self.activate_next_column_stored_frames_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn activate_next_column_stored_frames_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        if self.data.deferred_next_column_stored_frames.is_empty() {
            return Ok(());
        }
        for deferred in std::mem::take(&mut self.data.deferred_next_column_stored_frames) {
            self.data.current_height = self
                .data
                .current_height
                .max(deferred.placement.occupied_bottom);
            storage.insert_map(
                &mut self.data.paragraph_float_placements,
                (deferred.para_index, deferred.control_index),
                deferred.placement,
            )?;
            storage.push(&mut self.data.page_start_stored_frames, deferred)?;
        }
        self.data.current_start_height = self.data.current_height;
        Ok(())
    }

    /// 뒤 본문이 없거나 명시적 쪽 나눔이 있어도 이월 개체의 원래 쪽 소유를 닫는다.
    pub(in crate::renderer::typeset) fn finish_next_column_stored_frames(&mut self) {
        match self.finish_next_column_stored_frames_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn finish_next_column_stored_frames_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        if !self.data.deferred_next_column_stored_frames.is_empty() {
            self.advance_column_or_new_page_with_storage(storage)?;
            self.flush_column_with_storage(storage)?;
        }
        Ok(())
    }
    pub(in crate::renderer::typeset) fn apply_deferred_source_frame_body_page(
        &mut self,
        index: usize,
    ) {
        match self
            .apply_deferred_source_frame_body_page_with_storage(index, &crate::storage::Unbounded)
        {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn apply_deferred_source_frame_body_page_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        index: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        if let Some(page) = self.data.deferred_source_frame_body_pages.remove(&index) {
            while self.data.pages.len() < page {
                self.advance_column_or_new_page_with_storage(storage)?;
            }
        }
        Ok(())
    }
    pub(in crate::renderer::typeset) fn mark_pre_emitted_host(&mut self, index: usize) {
        self.data.pre_emitted_host_paras.insert(index);
    }
    pub(in crate::renderer::typeset) fn mark_offset_spent_host(&mut self, index: usize) {
        self.data.offset_spent_hosts.insert(index);
    }
    /// 저장 되감김 앞 줄만 이월 전 쪽에 낸 호스트의 남은 줄 범위를 기록한다(#9698).
    pub(in crate::renderer::typeset) fn record_pre_emitted_host_tail(
        &mut self,
        index: usize,
        lines: (usize, usize),
    ) {
        self.data.pre_emitted_host_tails.insert(index, lines);
    }
    /// 이월한 표를 놓은 뒤 낼 호스트의 남은 줄 범위를 꺼낸다(#9698).
    pub(in crate::renderer::typeset) fn take_pre_emitted_host_tail(
        &mut self,
        index: usize,
    ) -> Option<(usize, usize)> {
        self.data.pre_emitted_host_tails.remove(&index)
    }
    /// 같은 호출이 이 쪽에 낸 호스트 글줄을 거둘 때 그 기록을 함께 지운다(#8652).
    pub(in crate::renderer::typeset) fn retract_pre_emitted_host(&mut self, index: usize) {
        self.data.pre_emitted_host_paras.remove(&index);
        self.data.pre_emitted_host_tails.remove(&index);
        self.data.pre_emitted_host_heights.remove(&index);
        self.data.pre_emitted_host_content_heights.remove(&index);
    }
    /// [#9060] 호스트 글줄은 앞 쪽에 남고 표만 다음 쪽으로 넘어갈 때, 그 글줄 높이는 표 쪽의
    /// 오프셋 감액(#2015)·쪽 경계 오프셋 소진(#6143) 판정 근거가 아니다. 선방출 표시는 남겨
    /// 같은 글줄을 다시 내지 않게 하고 높이 기록만 지운다.
    pub(in crate::renderer::typeset) fn forget_pre_emitted_host_height(&mut self, index: usize) {
        self.data.pre_emitted_host_heights.remove(&index);
        self.data.pre_emitted_host_content_heights.remove(&index);
    }
    pub(in crate::renderer::typeset) fn request_block_table_restart(&mut self, index: usize) {
        self.data.restart_block_table_para = Some(index);
    }
    pub(in crate::renderer::typeset) fn take_block_table_restart(&mut self, index: usize) -> bool {
        if self.data.restart_block_table_para == Some(index) {
            self.data.restart_block_table_para = None;
            true
        } else {
            false
        }
    }
    pub(in crate::renderer::typeset) fn record_pre_emitted_host_height(
        &mut self,
        index: usize,
        height: f64,
        content_height: f64,
    ) {
        self.data.pre_emitted_host_heights.insert(index, height);
        self.data
            .pre_emitted_host_content_heights
            .insert(index, content_height);
    }
    pub(in crate::renderer::typeset) fn mark_prefilled_paragraph(&mut self, index: usize) {
        self.data.prefilled_paras.insert(index);
    }
    pub(in crate::renderer::typeset) fn record_prefilled_line_prefix(
        &mut self,
        index: usize,
        end_line: usize,
    ) {
        self.data.prefilled_line_prefixes.insert(index, end_line);
    }
    pub(in crate::renderer::typeset) fn take_prefilled_line_prefix(
        &mut self,
        index: usize,
    ) -> usize {
        self.data
            .prefilled_line_prefixes
            .remove(&index)
            .unwrap_or(0)
    }
    pub(in crate::renderer::typeset) fn add_visible_float_exclusion(
        &mut self,
        exclusion: VisibleFloatExclusion,
    ) {
        self.data.visible_float_exclusions.push(exclusion);
    }
    pub(in crate::renderer::typeset) fn require_strict_following_text_fit(&mut self) {
        self.data.strict_plain_text_fit_after_empty_host_float_once = true;
    }
    pub(in crate::renderer::typeset) fn mark_vpos_ladder_dirty(&mut self) {
        self.data.vpos_ladder_dirty = true;
    }
    pub(in crate::renderer::typeset) fn record_compacted_stored_rows(&mut self, delta: f64) {
        self.data.vpos_compacted_stored_delta += delta.max(0.0);
    }
    pub(in crate::renderer::typeset) fn request_vpos_reset_after_queued_footnote(&mut self) {
        self.data.reset_vpos_after_queued_table_footnote_page = true;
    }
    /// 이어지는 쪽에서 저장 reset 으로 끝낸 문단 조각을 기록한다(그 안 표시의 각주 소유).
    pub(in crate::renderer::typeset) fn record_stored_reset_note_fragment(
        &mut self,
        para_idx: usize,
        start_line: usize,
    ) {
        match self.record_stored_reset_note_fragment_with_storage(
            para_idx,
            start_line,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }
    pub(in crate::renderer::typeset) fn record_stored_reset_note_fragment_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        para_idx: usize,
        start_line: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(
            &mut self.data.stored_reset_note_fragments,
            (para_idx, start_line),
        )
    }
    pub(in crate::renderer::typeset) fn finish_behind_float_absorption(&mut self) {
        self.data.behind_float_table_para = None;
    }
    pub(in crate::renderer::typeset) fn mark_compact_endnote_rewind(&mut self) {
        self.data.column_had_compact_endnote_rewind = true;
    }
    pub(in crate::renderer::typeset) fn mark_endnote_flow(&mut self) {
        self.data.current_endnote_flow = true;
    }
    pub(in crate::renderer::typeset) fn allow_tail_safety_margin_once(&mut self) {
        self.data.skip_safety_margin_once = true;
    }
    pub(in crate::renderer::typeset) fn mark_page_absolute_top_table(&mut self) {
        self.data.page_has_page_abs_top_table = true;
    }
    pub(in crate::renderer::typeset) fn finish_deferred_host_line(&mut self) {
        self.data.defer_host_line_item_para = None;
    }
}

impl TypesetState {
    pub(in crate::renderer::typeset) fn reserve_saved_tail_bounds(
        &mut self,
        value: Option<(f64, f64)>,
    ) {
        self.data.tail_saved_bounds_once = value;
    }
    pub(in crate::renderer::typeset) fn acknowledge_queued_footnote_reset(&mut self, value: bool) {
        self.data.reset_vpos_after_queued_table_footnote_page = value;
    }
    pub(in crate::renderer::typeset) fn record_previous_layout_paragraph(
        &mut self,
        value: Option<usize>,
    ) {
        self.data.vpos_prev_layout_para = value;
    }
    pub(in crate::renderer::typeset) fn record_previous_partial_table(&mut self, value: bool) {
        self.data.vpos_prev_partial_table = value;
    }
    pub(in crate::renderer::typeset) fn record_vpos_snapped_flow_start(
        &mut self,
        para_idx: usize,
        y: f64,
    ) {
        self.data.vpos_snapped_flow_start = Some((para_idx, y));
        self.data.vpos_snapped_flow_page = Some((self.data.pages.len(), self.data.current_column));
    }
    pub(in crate::renderer::typeset) fn record_vpos_lazy_origin(&mut self, value: Option<i32>) {
        self.data.vpos_lazy_base = value;
    }
    pub(in crate::renderer::typeset) fn record_rejected_gap_snap(&mut self, value: i32) {
        self.data.vpos_rejected_gap_hu = self.data.vpos_rejected_gap_hu.saturating_add(value);
    }
    pub(in crate::renderer::typeset) fn record_synthetic_forward_rejected(&mut self, hu: i32) {
        self.data.synthetic_forward_rejected_hu += hu;
    }
    pub(in crate::renderer::typeset) fn record_rejected_stored_forward_origin(
        &mut self,
        value: Option<(usize, i32)>,
    ) {
        self.data.rejected_stored_forward_origin = value;
    }
    /// [#8845] 공통 vpos 질의가 낡은 전방 원점을 거절하고 기준을 옮겼으면 단이 끝날
    /// 때까지 남긴다. 한 번 옮긴 기준은 뒤 문단에서도 유효하다.
    pub(in crate::renderer::typeset) fn record_rebased_after_unstored_forward(
        &mut self,
        rebased: bool,
    ) {
        self.data.vpos_rebased_after_unstored_forward |= rebased;
    }
    pub(in crate::renderer::typeset) fn record_stored_column_origin(
        &mut self,
        value: Option<(i32, f64)>,
    ) {
        self.data.vpos_stored_column_origin = value;
    }
    /// 수용한 줄의 구성 결과를 같은 단의 실제 배치에 전달한다.
    pub(in crate::renderer::typeset) fn record_computed_paragraph<S: crate::storage::Storage>(
        &mut self,
        index: usize,
        composed: &crate::renderer::composer::ComposedParagraph,
        storage: &S,
    ) -> Result<(), S::Error> {
        let composed = crate::storage::try_clone(composed, storage)?;
        storage.insert_map(&mut self.data.computed_paragraphs, index, composed)?;
        Ok(())
    }

    /// 전폭으로 돌아온 빈 줄은 fit에서 쓴 높이·간격을 지키고, 예전 어울림 차선을 해제한다.
    pub(in crate::renderer::typeset) fn record_square_blank_body_row<S: crate::storage::Storage>(
        &mut self,
        index: usize,
        composed: &crate::renderer::composer::ComposedParagraph,
        body_box: std::ops::Range<i32>,
        storage: &S,
    ) -> Result<(), S::Error> {
        let mut body_row = crate::storage::try_clone(composed, storage)?;
        body_row.lines[0].column_start = body_box.start;
        body_row.lines[0].segment_width = body_box.end - body_box.start;
        storage.insert_map(&mut self.data.computed_paragraphs, index, body_row)?;
        self.data.current_column_wrap_anchors.remove(&index);
        Ok(())
    }

    pub(in crate::renderer::typeset) fn discard_pending_paragraph_origins(&mut self) {
        self.data.pending_paragraph_origins.clear();
    }
    /// 같은 단에서 실제로 이웃한 전체 문단만 하나의 미확정 소비로 이어 받는다.
    pub(in crate::renderer::typeset) fn queue_paragraph_origin(
        &mut self,
        paragraph_index: usize,
        spacing_before: f64,
        advance: f64,
        tolerance: f64,
    ) {
        let data = &mut *self.data;
        let continues = data.pending_paragraph_origins.last().is_some_and(|last| {
            last.paragraph_index.checked_add(1) == Some(paragraph_index)
                && (last.flow_end - data.current_height).abs() <= tolerance
                && data.current_items.len().checked_sub(2).is_some_and(|index| {
                    matches!(data.current_items.get(index), Some(PageItem::FullParagraph { para_index })
                        if *para_index == last.paragraph_index)
                })
        });
        if !continues {
            data.pending_paragraph_origins.clear();
        }
        data.pending_paragraph_origins
            .push(super::data::PendingParagraphOrigin {
                paragraph_index,
                spacing_before,
                flow_start: data.current_height,
                flow_end: data.current_height + advance,
            });
    }

    /// 후속 원본 줄이 연속 소비를 입증한 뒤에만 배치 결과로 공개한다.
    pub(in crate::renderer::typeset) fn confirm_pending_paragraph_origins(&mut self, base: i32) {
        for pending in std::mem::take(&mut self.data.pending_paragraph_origins) {
            self.record_paragraph_origin(crate::renderer::pagination::ParagraphOrigin {
                paragraph_index: pending.paragraph_index,
                spacing_before: pending.spacing_before,
                source_vpos_base: base,
                flow_start: pending.flow_start,
                flow_end: pending.flow_end,
            });
        }
    }

    /// fit 뒤 확정한 문단 소비와 원본 단 축을 함께 기록한다.
    pub(in crate::renderer::typeset) fn record_paragraph_origin(
        &mut self,
        origin: crate::renderer::pagination::ParagraphOrigin,
    ) {
        match self.record_paragraph_origin_with_storage(origin, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn record_paragraph_origin_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        origin: crate::renderer::pagination::ParagraphOrigin,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.insert_map(
            &mut self.data.paragraph_origins,
            origin.paragraph_index,
            origin,
        )?;
        self.data.vpos_page_base = Some(origin.source_vpos_base);
        self.data.vpos_lazy_base = None;
        self.data.vpos_col_anchor = 0.0;
        self.data.vpos_page_base_stored = true;
        self.data.vpos_ladder_dirty = false;

        Ok(())
    }
    pub(in crate::renderer::typeset) fn record_vpos_page_origin(&mut self, value: Option<i32>) {
        self.data.vpos_page_base = value;
    }
    pub(in crate::renderer::typeset) fn record_vpos_origin_provenance(&mut self, value: bool) {
        self.data.vpos_page_base_stored = value;
    }
    pub(in crate::renderer::typeset) fn record_vpos_ladder_validity(&mut self, value: bool) {
        self.data.vpos_ladder_dirty = value;
    }
    pub(in crate::renderer::typeset) fn record_vpos_column_anchor(&mut self, value: f64) {
        self.data.vpos_col_anchor = value;
    }
    pub(in crate::renderer::typeset) fn arm_behind_float_absorption(
        &mut self,
        value: Option<usize>,
    ) {
        self.data.behind_float_table_para = value;
    }
    pub(in crate::renderer::typeset) fn reserve_body_wide_top(
        &mut self,
        value: f64,
        stored_square: bool,
    ) {
        self.data.pending_body_wide_top_reserve = value;
        self.data.stored_square_section_flow |= stored_square;
    }
    pub(in crate::renderer::typeset) fn defer_host_line(&mut self, value: Option<usize>) {
        self.data.defer_host_line_item_para = value;
    }
    pub(in crate::renderer::typeset) fn record_inline_flow_bottom(&mut self, value: f64) {
        self.data.inline_box_flow_bottom = value;
    }
    pub(in crate::renderer::typeset) fn record_column_flow_origin(&mut self, value: f64) {
        self.data.current_start_height = value;
    }
    pub(in crate::renderer::typeset) fn record_endnote_between_margin(&mut self, value: i32) {
        self.data.endnote_between_notes_hu = value;
    }
    pub(in crate::renderer::typeset) fn record_endnote_separator_above(&mut self, value: i32) {
        self.data.endnote_separator_above_hu = value;
    }
    pub(in crate::renderer::typeset) fn record_endnote_separator_below(&mut self, value: i32) {
        self.data.endnote_separator_below_hu = value;
    }
    pub(in crate::renderer::typeset) fn finish_stored_wrap_matching(&mut self) {
        self.data.wrap_around_cs = -1;
        self.data.wrap_around_sw = -1;
        self.data.wrap_around_any_seg = false;
        self.data.wrap_around_derived_band = false;
        self.data.wrap_around_stored_flow = false;
    }
    /// 표 배치가 host 줄만 전진시켰다. 이 host 가 여는 밴드 옆의 문단은 흡수하지 않는다.
    pub(in crate::renderer::typeset) fn record_stored_flow_wrap_host(&mut self, para_index: usize) {
        self.data.stored_flow_wrap_host = Some(para_index);
    }
    pub(in crate::renderer::typeset) fn arm_control_wrap(
        &mut self,
        cs: i32,
        sw: i32,
        para_index: usize,
        any_segment: bool,
    ) {
        self.data.wrap_around_cs = cs;
        self.data.wrap_around_sw = sw;
        self.data.wrap_around_table_para = para_index;
        self.data.wrap_around_any_seg = any_segment;
        self.data.wrap_around_derived_band = false;
        self.data.wrap_around_stored_flow = self.data.stored_flow_wrap_host == Some(para_index);
    }
    pub(in crate::renderer::typeset) fn protect_current_ladder_floor(&mut self) {
        self.data.ladder_band_floor = self.data.ladder_band_floor.max(self.data.current_height);
    }
    /// Keep the source host origin separate from the object's physical box.
    /// Following stored paragraph offsets use this origin; closing flow uses
    /// the occupied bottom supplied by the accepted object placement.
    /// 저장 줄 없는 host 의 어울림 표 바깥 상자를 현재 쪽·단과 함께 남긴다(단 흐름 px).
    pub(in crate::renderer::typeset) fn record_unstored_square_box(
        &mut self,
        para_index: usize,
        x: std::ops::Range<f64>,
        y: std::ops::Range<f64>,
    ) {
        let page = self.data.pages.len();
        let column = self.data.current_column;
        self.data
            .unstored_square_boxes
            .push((page, column, para_index, x.start, x.end, y.start, y.end));
    }
    pub(in crate::renderer::typeset) fn register_square_band(
        &mut self,
        source_origin: f64,
        bottom: f64,
    ) {
        self.data.square_band_bottom = self.data.square_band_bottom.max(bottom);
        if self.data.square_band_top != Some(source_origin) {
            self.data.square_band_source_pen = None;
        }
        self.data.square_band_top = Some(source_origin);
    }
    pub(in crate::renderer::typeset) fn record_ladder_band_table(&mut self, key: (usize, usize)) {
        self.data.current_ladder_band_tables.push(key);
    }
    pub(in crate::renderer::typeset) fn record_inline_placement(
        &mut self,
        key: (usize, usize),
        placement: crate::renderer::float_placement::InlineBoxPlacement,
    ) {
        self.data.inline_placements.insert(key, placement);
    }
    /// [#7330] 자리차지 표가 민 host 첫 글줄의 앞 간격을 흐름에 한 번 소비하고 기록한다.
    /// 배치는 이 기록을 확정 앞 간격으로 받아 같은 값을 소비한다.
    pub(in crate::renderer::typeset) fn consume_float_pushed_line_spacing(
        &mut self,
        para_idx: usize,
        spacing: f64,
    ) {
        self.data.current_height += spacing;
        self.data
            .float_pushed_line_spacings
            .entry(para_idx)
            .and_modify(|line| line.spacing_before = spacing)
            .or_insert_with(|| {
                crate::renderer::float_placement::FloatPushedFirstLine::spacing(spacing)
            });
    }
    /// [#7677] 흐름이 이미 전진한 몫(마지막 표 조각 뒤 바깥 아래 여백)을 host 첫 글줄의 확정
    /// 앞 간격으로 **기록만** 한다 — 배치는 조각 하단에서 그만큼 내려 같은 자리에 줄을 둔다.
    pub(in crate::renderer::typeset) fn record_float_pushed_line_spacing(
        &mut self,
        para_idx: usize,
        spacing: f64,
    ) {
        self.data
            .float_pushed_line_spacings
            .entry(para_idx)
            .and_modify(|line| line.spacing_before = spacing)
            .or_insert_with(|| {
                crate::renderer::float_placement::FloatPushedFirstLine::spacing(spacing)
            });
    }
    pub(in crate::renderer::typeset) fn record_paragraph_float_placement(
        &mut self,
        key: (usize, usize),
        placement: crate::renderer::float_placement::ParagraphFloatPlacement,
    ) {
        match self.record_paragraph_float_placement_with_storage(
            key,
            placement,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn record_paragraph_float_placement_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        key: (usize, usize),
        placement: crate::renderer::float_placement::ParagraphFloatPlacement,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.insert_map(&mut self.data.paragraph_float_placements, key, placement)?;

        Ok(())
    }
    /// fit이 수용한 저장 문단 끝을 paint에 그대로 전달한다.
    pub(in crate::renderer::typeset) fn record_stored_paragraph_flow_end(
        &mut self,
        para_idx: usize,
        end: f64,
    ) {
        match self.record_stored_paragraph_flow_end_with_storage(
            para_idx,
            end,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn record_stored_paragraph_flow_end_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        para_idx: usize,
        end: f64,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.insert_map(&mut self.data.stored_paragraph_flow_ends, para_idx, end)?;

        Ok(())
    }

    pub(in crate::renderer::typeset) fn record_stored_column_top_spacing(
        &mut self,
        para_idx: usize,
        frame: crate::renderer::float_placement::StoredColumnTopSpacing,
    ) {
        match self.record_stored_column_top_spacing_with_storage(
            para_idx,
            frame,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn record_stored_column_top_spacing_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        para_idx: usize,
        frame: crate::renderer::float_placement::StoredColumnTopSpacing,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.data.vpos_page_base = Some(frame.source_origin_hu);
        self.data.vpos_lazy_base = None;
        self.data.vpos_col_anchor = self.data.current_height;
        self.data.vpos_stored_column_origin =
            Some((frame.source_origin_hu, self.data.current_height));
        storage.insert_map(&mut self.data.stored_column_top_spacings, para_idx, frame)?;

        Ok(())
    }
    /// 뒤 줄간격과 문단 아래 여백을 제외한 확정 본문 하단을 보존한다.
    pub(in crate::renderer::typeset) fn record_paragraph_content_bottom(
        &mut self,
        key: (usize, usize),
        content_height: f64,
        flow_advance: f64,
        last_line_spacing: Option<f64>,
    ) {
        match self.record_paragraph_content_bottom_with_storage(
            key,
            content_height,
            flow_advance,
            last_line_spacing,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn record_paragraph_content_bottom_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        key: (usize, usize),
        content_height: f64,
        flow_advance: f64,
        last_line_spacing: Option<f64>,
        storage: &S,
    ) -> Result<(), S::Error> {
        let data = &mut *self.data;
        storage.insert_map(
            &mut data.paragraph_fragment_content_bottoms,
            key,
            super::paragraph_fragment::ParagraphFragmentBounds {
                content_bottom: data.current_height + content_height,
                flow_end: data.current_height + flow_advance,
                last_line_spacing,
                stored_frame: None,
            },
        )?;

        Ok(())
    }
    pub(in crate::renderer::typeset) fn append_endnote_paragraph(
        &mut self,
        paragraph: crate::model::paragraph::Paragraph,
    ) {
        self.data.endnote_paragraphs.push(paragraph);
    }
    pub(in crate::renderer::typeset) fn begin_endnote_paragraphs(&mut self, base: usize) {
        self.data.endnote_para_base = Some(base);
    }
    pub(in crate::renderer::typeset) fn record_reissued_endnote_rows(
        &mut self,
        local_index: usize,
        tail_leading_consumed_hu: i32,
    ) {
        self.data
            .reissued_endnote_rows
            .insert(local_index, tail_leading_consumed_hu);
    }
    pub(in crate::renderer::typeset) fn append_endnote_measured_table(
        &mut self,
        table: crate::renderer::height_measurer::MeasuredTable,
    ) {
        self.data.endnote_measured_tables.push(table);
    }
    pub(in crate::renderer::typeset) fn append_endnote_source(
        &mut self,
        mut source: crate::renderer::pagination::EndnoteParaSource,
    ) {
        source.tail_leading_consumed_hu = self
            .data
            .reissued_endnote_rows
            .get(&self.data.endnote_para_sources.len())
            .copied()
            .unwrap_or(0);
        self.data.endnote_para_sources.push(source);
    }
    pub(in crate::renderer::typeset) fn mark_fragment_footnotes_queued(
        &mut self,
        key: (usize, usize),
    ) {
        self.data.fragment_queued_table_footnotes.insert(key);
    }
}

impl TypesetState {
    pub(in crate::renderer::typeset) fn initialize_source(
        &mut self,
        hide_empty_line: bool,
        profile: crate::model::provenance::LayoutCompatibilityProfile,
        has_stored_line_segs: bool,
        skip_spacing_before_prededuct: bool,
    ) {
        self.data.hide_empty_line = hide_empty_line;
        self.data.profile = profile;
        self.data.has_stored_line_segs = has_stored_line_segs;
        self.data.skip_spacing_before_prededuct = skip_spacing_before_prededuct;
    }
    pub(in crate::renderer::typeset) fn classify_omitted_spacing(&mut self, omitted: bool) {
        self.data.omit_fresh_recalc_doc = omitted;
    }
    pub(in crate::renderer::typeset) fn mark_stored_spacing_omitted(&mut self) {
        self.data.stored_ladder_spacing_omitted = true;
    }
    pub(in crate::renderer::typeset) fn initialize_zone_spacing(
        &mut self,
        spacing: f64,
        plain_text: bool,
    ) {
        self.data.current_zone_design_spacing_px = spacing;
        self.data.current_zone_plain_text = plain_text;
    }
    pub(in crate::renderer::typeset) fn observe_following_paragraph(
        &mut self,
        vpos: Option<i32>,
        empty_float: bool,
        plain_text: bool,
        lane_probe: Option<crate::renderer::float_placement::StoredLineLaneProbe>,
        prev_end_vpos: Option<i32>,
    ) {
        self.data.next_para_first_stored_vpos = vpos;
        self.data.prev_para_stored_end_vpos = prev_end_vpos;
        self.data.next_para_lane_probe = lane_probe;
        self.data.next_para_is_empty_float_table_anchor = empty_float;
        self.data.next_para_is_plain_text = plain_text;
    }
    pub(in crate::renderer::typeset) fn observe_stored_empty_line_ladder(&mut self, keeps: bool) {
        self.data.stored_ladder_keeps_empty_line = keeps;
    }
    pub(in crate::renderer::typeset) fn enter_column_definition(&mut self, count: u16) {
        self.data.col_count = count;
    }
    pub(in crate::renderer::typeset) fn install_zone_layout(
        &mut self,
        layout: crate::renderer::page_layout::PageLayoutInfo,
        column_type: crate::model::page::ColumnType,
    ) {
        self.data.current_zone_layout = Some(layout.clone());
        self.data.layout = layout;
        self.data.current_zone_column_type = column_type;
    }
    /// 명시적으로 만든 새 쪽의 첫 영역과 편집용 쪽 정보에 같은 단 배치를 발행한다.
    /// 쪽 중간 영역 전환은 install_zone_layout을 사용해 기존 쪽 정보를 보존한다.
    pub(in crate::renderer::typeset) fn install_page_start_layout(
        &mut self,
        layout: crate::renderer::page_layout::PageLayoutInfo,
        column_type: crate::model::page::ColumnType,
    ) {
        if let Some(page) = self.data.pages.last_mut() {
            page.layout = layout.clone();
        }
        self.install_zone_layout(layout, column_type);
    }
    pub(in crate::renderer::typeset) fn advance_zone_origin(&mut self, height: f64) {
        self.data.current_zone_y_offset += height;
    }
    pub(in crate::renderer::typeset) fn align_zone_origin(&mut self, height: f64) {
        self.data.current_zone_y_offset = height;
    }
    pub(in crate::renderer::typeset) fn restart_zone_columns(&mut self) {
        self.data.current_column = 0;
        self.data.current_height = 0.0;
        // 저장 줄 위치의 기준과 앞 문단도 앞 존의 것이다. 새 존의 저장 줄은 0 에서 다시 시작하므로,
        // 물려받으면 첫 문단이 앞 존의 끝 위치로 밀려 존 높이를 두 번 센다(배치는 존마다 새로 잰다).
        self.reset_vpos_cursor();
        // 표 띠 교정 바닥과 저장 줄 없는 어울림 상자는 앞 존의 단 흐름 좌표다. 새 존은 흐름
        // 높이를 0 에서 다시 세므로 물려받으면 새 존 첫 문단이 앞 존 표 높이만큼 밀린다.
        self.data.ladder_band_floor = 0.0;
        // 문단 기준 자리차지 개체의 밴드도 이전 단의 흐름 원점을 사용한다.
        // 새 다단 영역은 그 높이를 이미 세로 원점에 포함했다 (#9312).
        self.data.visible_float_exclusions.clear();
        let page = self.data.pages.len();
        self.data
            .unstored_square_boxes
            .retain(|entry| entry.0 != page);
        // 저장 첫 줄의 밴드는 첫 존이 소유한다. 뒤 존의 측정과 paint가
        // 이전 존의 시작 높이를 물려받지 않도록 소유 상태를 함께 닫는다.
        if self.data.stored_initial_column_band > 0.0 {
            self.data.stored_initial_column_band = 0.0;
            self.data.current_start_height = 0.0;
        }
        self.data.on_first_multicolumn_page = true;
    }
    pub(in crate::renderer::typeset) fn reserve_bottom_fixed_flow(
        &mut self,
        consumed: f64,
        exclusion: f64,
        band_bottom: f64,
    ) {
        self.data.bottom_fixed_consumed_flow += consumed;
        self.data.current_bottom_fixed_exclusion = exclusion;
        self.data.current_bottom_fixed_band_bottom =
            self.data.current_bottom_fixed_band_bottom.max(band_bottom);
    }
    /// 흐름이 하단 고정 표 띠 아래로 내려왔으면 그 아래 본문은 배타 영역이 아니다.
    pub(in crate::renderer::typeset) fn release_bottom_fixed_exclusion_below_band(&mut self) {
        if self.data.current_bottom_fixed_exclusion > 0.0
            && self.data.current_bottom_fixed_band_bottom > 0.0
            && self.data.current_height >= self.data.current_bottom_fixed_band_bottom - 0.5
        {
            self.data.current_bottom_fixed_exclusion = 0.0;
        }
    }
    pub(in crate::renderer::typeset) fn prepend_endnotes(
        &mut self,
        mut notes: Vec<crate::renderer::pagination::EndnoteRef>,
    ) {
        notes.append(&mut self.data.endnotes);
        self.data.endnotes = notes;
    }
    pub(in crate::renderer::typeset) fn record_current_footnote(
        &mut self,
        note: crate::renderer::pagination::FootnoteRef,
    ) {
        match self.record_current_footnote_with_storage(note, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn record_current_footnote_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        mut note: crate::renderer::pagination::FootnoteRef,
        storage: &S,
    ) -> Result<(), S::Error> {
        note.column_index = self.data.current_column;
        if let Some(page) = self.data.pages.last_mut() {
            storage.push(&mut page.footnotes, note)?;
        }
        Ok(())
    }
    pub(in crate::renderer::typeset) fn mark_deferred_hwpx_note_body(&mut self) {
        self.data.deferred_hwpx_note_body = true;
    }
    pub(in crate::renderer::typeset) fn set_flow_shifted_from_stored_pages(&self, shifted: bool) {
        self.data.flow_shifted_from_stored_pages.set(shifted);
    }
    pub(in crate::renderer::typeset) fn shift_endnote_render_lines(
        &mut self,
        index: usize,
        delta: i32,
    ) {
        if let Some(render_para) = self.data.endnote_paragraphs.get_mut(index) {
            for ls in &mut render_para.line_segs {
                ls.vertical_pos += delta;
            }
        }
    }
    pub(in crate::renderer::typeset) fn retract_endnote_render_lines(
        &mut self,
        index: usize,
        delta: i32,
    ) {
        if let Some(render_para) = self.data.endnote_paragraphs.get_mut(index) {
            for ls in &mut render_para.line_segs {
                ls.vertical_pos -= delta;
            }
        }
    }
    pub(in crate::renderer::typeset) fn behind_anchor_column(
        page: &super::PageContent,
        anchor: usize,
    ) -> Option<usize> {
        page.column_contents.iter().position(|col| {
            col.items.iter().any(|item| match item {
                PageItem::Table { para_index, .. }
                | PageItem::PartialTable {
                    para_index,
                    is_continuation: false,
                    ..
                } => *para_index == anchor,
                _ => false,
            })
        })
    }

    /// 미리보기와 최종 배치가 같은 표 조각을 선택한다. 저장 근거가 없으면
    /// 기존처럼 첫 조각에 붙이고 미리보기 범위 밖인 조각은 다음 확정까지 기다린다.
    pub(in crate::renderer::typeset) fn attach_behind_blank<S: crate::storage::Storage>(
        pages: &mut [super::PageContent],
        wrap: crate::renderer::pagination::WrapAroundPara,
        origin: Option<crate::renderer::typeset::controls::overlay_blank_run::StoredBlank>,
        complete: bool,
        storage: &S,
    ) -> Result<(), S::Error> {
        let anchor = wrap.table_para_index;
        let first = pages
            .iter()
            .enumerate()
            .find_map(|(pi, page)| Self::behind_anchor_column(page, anchor).map(|ci| (pi, ci)));
        let Some((first_page, first_col)) = first else {
            if complete {
                if let Some(col) = pages.last_mut().and_then(|p| p.column_contents.last_mut()) {
                    storage.push(&mut col.wrap_around_paras, wrap)?;
                }
            }
            return Ok(());
        };
        let mut owner = (first_page, first_col);
        if let Some(line) = origin {
            let page = first_page + line.page_offset;
            if page >= pages.len() && !complete {
                return Ok(());
            }
            let column = if line.page_offset == 0 {
                Some(first_col)
            } else {
                pages.get(page).and_then(|p| {
                    p.column_contents.iter().position(|col| {
                        col.items.iter().any(|item| {
                            matches!(
                                item,
                                PageItem::PartialTable {
                                    para_index,
                                    is_continuation: true,
                                    ..
                                } if *para_index == anchor
                            )
                        })
                    })
                })
            };
            if let Some(ci) = column {
                owner = (page, ci);
                storage.insert_map(
                    &mut pages[page].column_contents[ci].page_band_flow_starts,
                    wrap.para_index,
                    line.top,
                )?;
            }
        }
        let col = &mut pages[owner.0].column_contents[owner.1];
        storage.push(&mut col.wrap_around_paras, wrap)
    }

    pub(in crate::renderer::typeset) fn attach_pending_behind_absorptions<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        for (wrap, origin) in std::mem::take(&mut self.data.behind_pending_absorbs) {
            Self::attach_behind_blank(&mut self.data.pages, wrap, origin, true, storage)?;
        }
        Ok(())
    }
    pub(in crate::renderer::typeset) fn into_result(
        self,
    ) -> crate::renderer::pagination::PaginationResult {
        let data = self.data.value;
        PaginationResult {
            pages: data.pages,
            wrap_around_paras: Vec::new(),
            hidden_empty_paras: data.hidden_empty_paras,
            pre_emitted_host_paras: data.pre_emitted_host_paras,
            offset_spent_hosts: data.offset_spent_hosts,
            pre_emitted_host_heights: data.pre_emitted_host_heights,
            pre_emitted_host_content_heights: data.pre_emitted_host_content_heights,
            endnotes: data.endnotes,
            endnote_paragraphs: data.endnote_paragraphs.into_vec(),
            endnote_para_sources: data.endnote_para_sources,
            endnote_measured_tables: data.endnote_measured_tables,
            endnote_between_notes_hu: data.endnote_between_notes_hu,
            endnote_separator_above_hu: data.endnote_separator_above_hu,
            endnote_separator_below_hu: data.endnote_separator_below_hu,
        }
    }
}

impl TypesetState {
    pub(in crate::renderer::typeset) fn record_reclaimed_host_spacing(&mut self, height: f64) {
        self.data.hangul2024_reclaimed += height;
    }
    pub(in crate::renderer::typeset) fn invalidate_vpos_after_clearance(&mut self, clearance: f64) {
        self.data.vpos_ladder_dirty |= clearance > 0.0;
    }
    fn owns_endnote_tail(&self, paragraph_index: usize, line_count: usize) -> bool {
        self.data.current_items.iter().any(|item| match item {
            PageItem::FullParagraph { para_index } => *para_index == paragraph_index,
            PageItem::PartialParagraph {
                para_index,
                end_line,
                ..
            } => *para_index == paragraph_index && *end_line == line_count,
            _ => false,
        })
    }
    /// 미주 사이 0 경계는 앞 미주의 내용 높이를 보존하고 마지막 줄 간격만 회수한다.
    /// 앞 단의 tail이나 아직 마지막 줄을 소비하지 않은 조각은 변경하지 않는다.
    pub(in crate::renderer::typeset) fn reclaim_endnote_tail_spacing(
        &mut self,
        index: usize,
        paragraph_index: usize,
        dpi: f64,
    ) -> i32 {
        let Some(paragraph) = self.data.endnote_paragraphs.get(index) else {
            return 0;
        };
        let Some(line) = paragraph.line_segs.last() else {
            return 0;
        };
        let spacing = line.line_spacing.max(0);
        if spacing == 0 || !self.owns_endnote_tail(paragraph_index, paragraph.line_segs.len()) {
            return 0;
        }
        if let Some(line) = self
            .data
            .endnote_paragraphs
            .get_mut(index)
            .and_then(|paragraph| paragraph.line_segs.last_mut())
        {
            line.line_spacing = 0;
        }
        self.data.current_height -= crate::renderer::hwpunit_to_px(spacing, dpi);
        spacing
    }
    pub(in crate::renderer::typeset) fn apply_endnote_tail_spacing(
        &mut self,
        index: usize,
        paragraph_index: usize,
        spacing: i32,
        dpi: f64,
    ) -> f64 {
        // 내용 높이에 옮겨 담은 leading을 새 미주 간격으로 다시 예약하지 않는다.
        // source vpos의 전체 전진은 보존하며 실제 남은 빈 밴드만 발행한다.
        let consumed = self
            .data
            .reissued_endnote_rows
            .get(&index)
            .copied()
            .unwrap_or(0);
        let spacing = spacing.saturating_sub(consumed).max(0);
        let Some(paragraph) = self.data.endnote_paragraphs.get_mut(index) else {
            return 0.0;
        };
        let line_count = paragraph.line_segs.len();
        let Some(line) = paragraph.line_segs.last_mut() else {
            return 0.0;
        };
        let added = spacing.saturating_sub(line.line_spacing).max(0);
        line.line_spacing = spacing;
        // 간격은 완성된 마지막 줄이 소유한다. 앞 단의 tail이나 현재 단의
        // 미완성 조각에 같은 공간을 다시 청구하지 않는다.
        let owns_tail = self.owns_endnote_tail(paragraph_index, line_count);
        if owns_tail {
            let reserved = crate::renderer::hwpunit_to_px(added, dpi);
            self.data.current_height += reserved;
            reserved
        } else {
            0.0
        }
    }
    pub(in crate::renderer::typeset) fn append_routed_item(
        &mut self,
        page_idx: usize,
        col_idx: usize,
        item: PageItem,
    ) {
        if let Some(col) = self
            .data
            .pages
            .get_mut(page_idx)
            .and_then(|p| p.column_contents.get_mut(col_idx))
        {
            col.items.push(item);
        } else {
            self.data.current_items.push(item);
        }
    }
    pub(in crate::renderer::typeset) fn finish_paragraph_float_flow(
        &mut self,
        para_idx: usize,
        spacing_after: f64,
        closed_stack_lift: Option<f64>,
    ) {
        let data = &mut *self.data;
        for (&(owner, _), placement) in &data.paragraph_float_placements {
            if owner == para_idx
                && matches!(
                    placement.flow,
                    crate::renderer::float_placement::ParagraphFloatFlow::ComputedEmptyHost { .. }
                )
            {
                data.current_height = placement.paragraph_end(data.current_height, spacing_after);
            }
            if owner == para_idx
                && matches!(
                    placement.flow,
                    crate::renderer::float_placement::ParagraphFloatFlow::NextLine
                        | crate::renderer::float_placement::ParagraphFloatFlow::CoanchoredTable
                        | crate::renderer::float_placement::ParagraphFloatFlow::SplitHost { .. }
                        | crate::renderer::float_placement::ParagraphFloatFlow::EmptyHost
                )
            {
                data.current_height = placement.paragraph_end_before_successor(
                    data.current_height,
                    spacing_after,
                    closed_stack_lift,
                );
                data.ladder_band_floor = data.ladder_band_floor.max(data.current_height);
            }
        }
    }
}
