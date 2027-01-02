//! 조판 상태의 조회 입력과 확정 결과 반영 경계.
//! inline 흐름, 문단 fit의 1회성 보정 소비와 일반 전체/분할 배치 반영을 소유한다.
//! 지연 표 큐의 인출·복원과 배치 후 vpos 반영도 이 경계에서 수행한다.
//! 빈 호스트 float의 예산 조회와 항목·lane·흐름 확정도 담당한다.
//! 표 문단의 비표 개체 조회 입력과 항목·흐름 확정도 담당한다.
//! 배치 후 TAC 높이 보정의 사다리 상태와 최종 높이 확정도 담당한다.
//! 데코레이션 host 텍스트는 trim 상태를 바꾸지 않고 항목/전진량만 반영한다.
//! 장식 표의 Shape 발행과 이어받기 예약/현재 단 컷·앵커 확정도 담당한다.
//! 일반 표 배치 전 float 배타 영역 소비와 배치 후 지연 판단의 페이지 관측도 담당한다.
//! 표 소유 문단의 진입 진단·배타 영역 소비 후 너비·배치 전 흐름 관측도 담당한다.
//! 상태 데이터는 private이며 관측면에는 DerefMut을 제공하지 않는다.

use super::controls::decoration_table::OverlayContinuation;
use super::controls::deferred::DeferredTableControl;
use super::controls::empty_float::{EmptyFloatPage, EmptyFloatPlacement};
use super::controls::host_wrap::StoredHostBand;
use super::controls::shape_flow::{TableHostShapeFlow, TableHostShapePage};
use super::controls::stored_tac::{StoredTacControlPlacement, StoredTacPage};
use super::controls::table_entry::TableControlPage;
use super::controls::tac_fit::TacFitPage;
use super::controls::tac_reconcile::TacHeightPage;
use super::controls::wrap_match::WrapBand;
use super::inline_flow::plan::InlineFlowInput;
use super::paragraph::fit::saved_tail_overflow_to_fit;
use super::paragraph::overflow::OverflowPage;
use super::paragraph::placement::ParagraphFragment;
use super::paragraph::scan::LineScanPage;
use super::paragraph::split_entry::SplitEntryPage;

use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::float_placement::FloatLaneSet;
use crate::renderer::inline_flow::InlineFlowPlan;
use crate::renderer::page_layout::LayoutRect;
use crate::renderer::pagination::{PageContent, PageItem};

/// 앞 쪽에서 넘어와 쪽 위에 먼저 놓인 개체 아래에서 본문이 시작하는 높이(px).
fn carried_frame_flow_bottom(
    placement: &crate::renderer::float_placement::ParagraphFloatPlacement,
) -> f64 {
    use crate::renderer::float_placement::ParagraphFloatFlow;
    match placement.flow {
        ParagraphFloatFlow::StoredPicture { next_flow_y }
        | ParagraphFloatFlow::StoredPictureGroup { next_flow_y }
        | ParagraphFloatFlow::InlineHostPicture { next_flow_y } => next_flow_y,
        _ => placement.occupied_bottom,
    }
}

impl TypesetState {
    /// 같은 호스트의 다른 표가 이미 이전 쪽에 통째로 배치됐는지 확인한다.
    pub(in crate::renderer::typeset) fn sibling_tables_emitted_on_previous_pages(
        &self,
        paragraph_index: usize,
        current_control: usize,
        host: &Paragraph,
    ) -> bool {
        host.controls.len() > 1
            && host.controls.iter().enumerate().all(|(index, control)| {
                index == current_control
                    || matches!(control, Control::Table(table) if table.common.treat_as_char
                        && self.data.pages.iter().filter(|page| page.section_index == self.data.section_index)
                            .flat_map(|page| &page.column_contents)
                            .flat_map(|column| &column.items)
                            .any(|item| matches!(item, PageItem::Table { para_index, control_index }
                                if *para_index == paragraph_index && *control_index == index)))
            })
    }

    pub(in crate::renderer::typeset) fn table_flow_successor<'a>(
        &self,
        host_index: usize,
        paragraphs: &'a [crate::model::paragraph::Paragraph],
    ) -> Option<(usize, &'a crate::model::paragraph::Paragraph)> {
        paragraphs
            .iter()
            .enumerate()
            .skip(
                self.data
                    .deferred_table_successor_start
                    .unwrap_or(host_index + 1)
                    .max(host_index + 1),
            )
            .find(|(index, _)| {
                !self.data.prefilled_paras.contains(index)
                    && !self.data.pre_emitted_host_paras.contains(index)
            })
    }

    /// 빈 단은 배경 개체가 있는 단이 아니다. 통째 표의 별도 여유 경로는
    /// 실제 Shape가 있고 흐름을 점유한 다른 항목이 없을 때만 사용한다.
    pub(super) fn current_column_has_only_overlay_shapes(&self) -> bool {
        self.data.current_height <= 0.5
            && !self.data.current_items.is_empty()
            && self
                .data
                .current_items
                .iter()
                .all(|item| matches!(item, PageItem::Shape { .. }))
    }

    /// 항목은 있지만 흐름을 조금도 쓰지 않았고 예약한 자리도 없는 단. 새 단과 높이가 같으므로
    /// 단보다 큰 개체를 다음 단으로 넘겨도 넓어지지 않고 빈 쪽만 남는다.
    pub(super) fn current_column_is_unspent(&self) -> bool {
        self.data.current_height <= 0.5
            && self.data.visible_float_exclusions.is_empty()
            && self.data.page_start_stored_frames.is_empty()
            && self.available_height() + 0.5 >= self.base_available_height()
    }

    /// 지연 그림 조회의 불변 관측값. 가용 높이는 이 snapshot에 넣지 않는다.
    pub(super) fn deferred_picture_page(
        &self,
    ) -> super::controls::deferred_picture::DeferredPicturePage<'_> {
        super::controls::deferred_picture::DeferredPicturePage {
            profile: self.data.profile,
            col_count: self.data.col_count,
            current_items: &self.data.current_items,
            current_footnote_height: self.data.current_footnote_height,
            current_height: self.data.current_height,
        }
    }

    pub(super) fn following_wrap_active(&self) -> bool {
        self.data.wrap_around_cs >= 0
    }

    pub(super) fn following_wrap_is_derived(&self) -> bool {
        self.data.wrap_around_derived_band
    }

    pub(super) fn following_wrap_is_stored_flow(&self) -> bool {
        self.data.wrap_around_stored_flow
    }

    pub(super) fn following_wrap_layout(&self) -> &crate::renderer::page_layout::PageLayoutInfo {
        &self.data.layout
    }

    pub(super) fn following_wrap_column_width(&self) -> f64 {
        self.data
            .layout
            .column_areas
            .get(self.data.current_column as usize)
            .map(|area| area.width)
            .unwrap_or(self.data.layout.body_area.width)
    }

    pub(super) fn following_wrap_has_items(&self) -> bool {
        !self.data.current_items.is_empty()
    }

    pub(super) fn following_wrap_column_count(&self) -> u16 {
        self.data.col_count
    }

    /// 밴드 종료 후 호출한다. 빈 단에서는 가용 높이 진단을 실행하지 않는다.
    pub(super) fn wrap_tail_needs_advance(&self, suffix_height: f64) -> bool {
        !self.data.current_items.is_empty()
            && self.data.current_height + suffix_height > self.available_height() + 0.5
    }

    /// 저장 어울림 자격을 비운 뒤 밴드 바닥을 흐름 높이에 반영한다.
    /// 뒤따르는 fit은 종료 후의 높이/예산을 다시 조회해야 한다.
    pub(super) fn end_following_wrap(&mut self) {
        self.data.wrap_around_cs = -1;
        self.data.wrap_around_sw = -1;
        self.data.wrap_around_any_seg = false;
        self.data.wrap_around_derived_band = false;
        self.data.wrap_around_stored_flow = false;
        self.close_square_band();
    }

    /// 밴드를 닫고, 그 바닥이 다음 문단의 시작을 내렸으면 배치도 같은 시작을 쓴다.
    pub(super) fn end_following_wrap_before(&mut self, para_idx: usize) {
        let before = self.data.current_height;
        self.end_following_wrap();
        let after = self.data.current_height;
        if after > before + 0.5 {
            self.data.page_band_flow_starts.insert(para_idx, after);
        }
    }

    /// 꼬리 항목 → 높이 전진 → 사다리 dirty 순서를 보존한다. 쪽 전환은 호출자 책임이다.
    pub(super) fn commit_wrap_tail(
        &mut self,
        para_idx: usize,
        wrap_prefix_len: usize,
        end_line: usize,
        suffix_height: f64,
        content_height: f64,
        last_line_spacing: Option<f64>,
    ) {
        self.record_paragraph_content_bottom(
            (para_idx, end_line),
            content_height,
            suffix_height,
            last_line_spacing,
        );
        self.data.current_items.push(PageItem::PartialParagraph {
            para_index: para_idx,
            start_line: wrap_prefix_len,
            end_line,
        });
        self.data.current_height += suffix_height;
        self.data.vpos_ladder_dirty = true;
    }

    /// 저장 끝점으로 밴드를 먼저 늘린 뒤 표의 첫 조각 소유 단에 기록한다.
    pub(super) fn commit_wrap_absorption(
        &mut self,
        absorption: super::controls::wrap_absorption::WrapAbsorption,
    ) {
        if let Some(source_offset_px) = absorption.source_offset_px {
            self.extend_square_band_to_source_bottom(source_offset_px);
        }
        // 되감긴 옆 문단은 이어진 조각이 있는 이 칸의 띠에 놓인다. 다음 본문은 그 저장 끝
        // 아래에서 시작한다. 빈 옆 문단의 기록 위치(첫 조각 칸)는 종전대로 둔다.
        let anchor = absorption.paragraph.table_para_index;
        if let Some(bottom) = absorption.continuation_page_bottom_px.filter(|_| {
            self.data.current_items.iter().any(|item| {
                matches!(item, PageItem::PartialTable { para_index, is_continuation: true, .. }
                    if *para_index == anchor)
            })
        }) {
            let pen = self.data.vpos_col_anchor + bottom;
            if pen > self.data.current_height {
                self.data.current_height = pen;
                // 그리기도 표 끝 조각 뒤 흐름을 같은 저장 끝에서 잇는다.
                self.record_stored_paragraph_flow_end(anchor, pen);
            }
        }
        self.record_wrap_around_para(absorption.paragraph);
    }

    /// Square 표 옆으로 흐른 문단이 표보다 아래까지 이어지면, 그 저장 좌표의 마지막
    /// 줄까지 배제 밴드를 확장한다. 표 자체만 예약하면 전폭 복귀 뒤의 fit 경로가 그
    /// 텍스트 높이를 잃어 뒤쪽 본문을 과도하게 같은 쪽에 배치한다.
    fn extend_square_band_to_source_bottom(&mut self, source_offset_px: f64) {
        if source_offset_px <= 0.0 {
            return;
        }
        if let Some(top) = self.data.square_band_top {
            self.data.square_band_bottom = self.data.square_band_bottom.max(top + source_offset_px);
            let pen = top + source_offset_px;
            self.data.square_band_source_pen = Some(
                self.data
                    .square_band_source_pen
                    .map_or(pen, |current| current.max(pen)),
            );
        }
    }

    /// [Task #1745] 흡수된 어울림 문단 기록 — 다쪽 분할 표는 첫 fragment column 에 소급.
    ///
    /// 한글은 어울림 문단을 anchor 표의 시작 쪽(첫 fragment) 옆 wrap 띠에 배치한다.
    /// RowBreak 분할 표는 흡수 시점에 첫 fragment column 이 이미 flush 되어 있으므로,
    /// 현재 column 에 anchor 의 첫 fragment(비연속 PartialTable/Table)가 없으면
    /// `pages` 에서 찾아 그 column 의 wrap_around_paras 에 push 한다.
    fn record_wrap_around_para(&mut self, wrap_para: crate::renderer::pagination::WrapAroundPara) {
        let anchor = wrap_para.table_para_index;
        let is_first_fragment = |it: &PageItem| match it {
            PageItem::Table { para_index, .. } => *para_index == anchor,
            PageItem::PartialTable {
                para_index,
                is_continuation,
                ..
            } => *para_index == anchor && !*is_continuation,
            _ => false,
        };
        if !self.data.current_items.iter().any(is_first_fragment) {
            for page in self.data.pages.iter_mut() {
                for col in page.column_contents.iter_mut() {
                    if col.items.iter().any(is_first_fragment) {
                        col.wrap_around_paras.push(wrap_para);
                        return;
                    }
                }
            }
        }
        self.data.current_column_wrap_around_paras.push(wrap_para);
    }

    /// 열린 Square 배제 밴드 안에서 다음 본문이 시작할 흐름 펜.
    /// 흡수한 옆 문단의 끝과 현재 흐름 중 아래쪽이며, 표 바닥에 닿으면 밴드 밖이다.
    pub(super) fn square_band_lane_pen(&self) -> Option<f64> {
        self.data.square_band_top?;
        let pen = self
            .data
            .square_band_source_pen
            .map_or(self.data.current_height, |pen| {
                pen.max(self.data.current_height)
            });
        (pen + 0.5 < self.data.square_band_bottom).then_some(pen)
    }

    /// 저장 줄이 확정한 다음 문단의 시작을 실제 흐름과 그리기에 게시한다.
    pub(in crate::renderer::typeset) fn place_stored_overlay_guide_successor<
        S: crate::storage::Storage,
    >(
        &mut self,
        paragraphs: &[Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        index: usize,
        dpi: f64,
        storage: &S,
    ) -> Result<(), S::Error> {
        use crate::renderer::pagination::PageItem;
        let Some(PageItem::PartialTable {
            para_index: anchor,
            control_index,
            is_continuation: true,
            ..
        }) = self.current_items.first()
        else {
            return Ok(());
        };
        let (anchor, control_index) = (*anchor, *control_index);
        if !self.current_items.iter().skip(1).all(|item| {
            matches!(item, PageItem::FullParagraph { para_index }
                if *para_index > anchor && *para_index < index &&
                    paragraphs.get(*para_index).is_some_and(|p| p.controls.is_empty()
                        && p.text.chars().all(char::is_whitespace)))
        }) || !self.pages.iter().rev().nth(1).is_some_and(|previous| {
            previous.column_contents.iter().flat_map(|column| &column.items).any(|item| {
                matches!(item, PageItem::PartialTable { para_index, control_index: owner, is_continuation: false, .. }
                    if *para_index == anchor && *owner == control_index)
            })
        }) {
            return Ok(());
        }
        let origin = crate::renderer::float_placement::ParagraphFloatPlacement::stored_overlay_guide_successor_origin(
            paragraphs, anchor, index, self.layout.body_area.height, styles, dpi,
        );
        if let Some(origin) = origin
            .filter(|origin| *origin > self.current_height && *origin < self.available_height())
        {
            storage.insert_map(&mut self.data.page_band_flow_starts, index, origin)?;
            self.align_flow_to(origin);
        }
        Ok(())
    }

    /// 앞 쪽에 내용이 모두 놓인 한 행 표의 빈 끝 조각이 새 쪽 맨 위에 남긴 자리 아래에서
    /// 다음 문단을 시작한다. 한/글은 나뉜 표의 저장 높이에 앞 쪽 조각만 적고 칸에는 행 전체
    /// 높이를 적으므로, 끝 조각은 두 값의 차와 바깥 여백이다. 다음 문단의 저장 줄이 그 자리와
    /// 같을 때만 따른다(문서 이슈 #342 5쪽: 3487HU = 8750 - 5545 + 141×2).
    pub(in crate::renderer::typeset) fn place_stored_row_tail_successor<
        S: crate::storage::Storage,
    >(
        &mut self,
        paragraphs: &[Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        index: usize,
        dpi: f64,
        storage: &S,
    ) -> Result<(), S::Error> {
        use crate::renderer::pagination::PageItem;
        let Some((host, next)) = index
            .checked_sub(1)
            .and_then(|host| paragraphs.get(host).zip(paragraphs.get(index)))
        else {
            return Ok(());
        };
        let [Control::Table(table)] = host.controls.as_slice() else {
            return Ok(());
        };
        let (Some(anchor), Some(line)) = (host.line_segs.first(), next.line_segs.first()) else {
            return Ok(());
        };
        let row = table
            .cells
            .iter()
            .map(|cell| cell.height)
            .max()
            .unwrap_or(0);
        let Some(tail) = row
            .checked_sub(table.common.height)
            .filter(|tail| *tail > 0)
            .and_then(|tail| i32::try_from(tail).ok())
        else {
            return Ok(());
        };
        let spacing_before = styles
            .para_styles
            .get(next.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before);
        let origin = crate::renderer::hwpunit_to_px(line.vertical_pos, dpi) - spacing_before;
        let expected = crate::renderer::hwpunit_to_px(
            tail + i32::from(table.outer_margin_top) + i32::from(table.outer_margin_bottom),
            dpi,
        );
        if table.row_count != 1
            || table.page_break != crate::model::table::TablePageBreak::RowBreak
            || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            || host.stored_text_partition_is_dirty()
            || next.stored_text_partition_is_dirty()
            || super::is_synthetic_line_seg(anchor)
            || super::is_synthetic_line_seg(line)
            || line.vertical_pos >= anchor.vertical_pos
            || (origin - expected).abs() > crate::renderer::hwpunit_to_px(2, dpi)
        {
            return Ok(());
        }
        let owns_whole_table = |item: Option<&PageItem>| matches!(item, Some(PageItem::Table { para_index, .. }) if *para_index + 1 == index);
        if self.current_items.is_empty() {
            let closed_by_table = self.pages.iter().rev().nth(1).is_some_and(|page| {
                owns_whole_table(
                    page.column_contents
                        .last()
                        .and_then(|column| column.items.last()),
                )
            });
            if !closed_by_table {
                return Ok(());
            }
        } else if owns_whole_table(self.current_items.last()) {
            self.advance_column_or_new_page_with_storage(storage)?;
        } else {
            return Ok(());
        }
        self.align_flow_to(origin);
        self.record_page_band_flow_start(index);
        Ok(())
    }

    /// 띠가 정한 현재 흐름 위치를 뒤 문단의 시작으로 배치에 넘긴다.
    pub(in crate::renderer::typeset) fn record_page_band_flow_start(&mut self, para_idx: usize) {
        let start = self.data.current_height;
        self.data.page_band_flow_starts.insert(para_idx, start);
    }

    /// 밴드 안 차선의 펜에서 문단을 시작한다. 배치도 같은 시작을 소비한다.
    pub(super) fn start_paragraph_at_band_pen(&mut self, para_idx: usize, pen: f64) {
        self.data.current_height = pen;
        self.data.page_band_flow_starts.insert(para_idx, pen);
    }

    /// 활성 여부를 확인한 후, 상태 변경 없는 매칭 구간에서만 사용하는 관측값.
    pub(super) fn following_wrap_band(&self) -> WrapBand {
        WrapBand {
            cs: self.data.wrap_around_cs,
            sw: self.data.wrap_around_sw,
            anchor_para: self.data.wrap_around_table_para,
            any_seg: self.data.wrap_around_any_seg,
        }
    }

    /// 저장된 빈 글줄이 현재 단의 아직 소비하지 않은 흐름 펜에서 시작하는가.
    /// 개체의 가시 영역이나 밴드 부재만으로 빈 줄의 본문 소유를 추정하지 않는다.
    pub(super) fn stored_wrap_rows_start_at_flow_pen(&self, para: &Paragraph, dpi: f64) -> bool {
        let Some(base) = self.data.vpos_page_base.or(self.data.vpos_lazy_base) else {
            return false;
        };
        let Some(offset) = para
            .line_segs
            .first()
            .and_then(|line| line.vertical_pos.checked_sub(base))
        else {
            return false;
        };
        let top = self.data.vpos_col_anchor + crate::renderer::hwpunit_to_px(offset, dpi);
        (top - self.data.current_height).abs() <= dpi / 7200.0
    }

    /// 앞 쪽에서 이월한 왼쪽 그림이 이미 소유한 줄은 자기 그림의 띠로 다시 등록하지 않는다.
    /// 저장 줄의 들어감은 이월한 그림이 만든 것이라 호스트 기준 시작 좌표를 잃으면 안 된다.
    fn register_wrap_anchor(
        &mut self,
        para_idx: usize,
        anchor: crate::renderer::pagination::WrapAnchorRef,
    ) {
        let anchors = &mut self.data.current_column_wrap_anchors;
        if anchor.host_line_start.is_none()
            && anchors
                .get(&para_idx)
                .is_some_and(|owner| owner.host_line_start.is_some())
        {
            return;
        }
        anchors.insert(para_idx, anchor);
    }

    pub(super) fn register_following_wrap_anchor(
        &mut self,
        para_idx: usize,
        anchor: crate::renderer::pagination::WrapAnchorRef,
    ) {
        self.register_wrap_anchor(para_idx, anchor);
    }

    pub(super) fn host_wrap_column_width_hu(&self) -> i32 {
        self.data.layout.column_width_hu()
    }

    pub(super) fn host_wrap_needs_derived_lane(&self) -> bool {
        self.data.wrap_around_cs < 0
    }

    pub(super) fn arm_stored_host_wrap(&mut self, para_idx: usize, band: StoredHostBand) {
        self.data.wrap_around_cs = band.anchor_cs;
        self.data.wrap_around_sw = band.anchor_sw;
        self.data.wrap_around_table_para = para_idx;
        self.data.wrap_around_any_seg = true;
        self.data.wrap_around_derived_band = false;
        self.data.wrap_around_stored_flow = false;
    }

    pub(super) fn register_host_wrap_anchor(
        &mut self,
        para_idx: usize,
        anchor: crate::renderer::pagination::WrapAnchorRef,
    ) {
        self.register_wrap_anchor(para_idx, anchor);
    }

    pub(super) fn arm_derived_host_wrap(&mut self, para_idx: usize, lane: i32) {
        self.data.wrap_around_cs = 0;
        self.data.wrap_around_sw = lane;
        self.data.wrap_around_table_para = para_idx;
        self.data.wrap_around_any_seg = false;
        self.data.wrap_around_derived_band = true;
        self.data.wrap_around_stored_flow = false;
    }

    /// 강제 경계 준비 뒤의 문단 흐름 힌트에 사용할 현재 상태의 profile.
    pub(super) fn paragraph_flow_profile(
        &self,
    ) -> crate::model::provenance::LayoutCompatibilityProfile {
        self.data.profile
    }

    /// 지연 배치는 새 문단 진입이 아니므로 float 배타 영역을 추가로 소비하지 않는다.
    pub(super) fn deferred_table_column_width(&self) -> f64 {
        self.data
            .layout
            .column_areas
            .get(self.data.current_column as usize)
            .map(|a| a.width)
            .unwrap_or(self.data.layout.body_area.width)
    }

    /// 원 배치 시점의 예산 앵커와 구분되는, 현재 지연 배치의 렌더 앵커.
    pub(super) fn deferred_table_anchor_height(&self) -> f64 {
        self.data.current_height
    }

    /// 표 문단 진입의 관측은 float 배타 영역 소비보다 먼저 수행한다.
    pub(super) fn trace_table_paragraph_entry(&self, para_idx: usize) {
        // [#2243 진단] 표 문단 진입 누적 — 동작 불변.
        if std::env::var("RHWP_DIAG_TAC").is_ok() {
            eprintln!(
                "DIAG_TBLP pi={} cur_h={:.1} items={} page_base={:?} anchor={:.1}",
                para_idx,
                self.data.current_height,
                self.data.current_items.len(),
                self.data.vpos_page_base,
                self.data.vpos_col_anchor,
            );
        }
    }

    /// 기존 배타 영역을 소비한 뒤 그 시점의 가용 단 너비를 반환한다.
    /// `line_probe_height` 는 글자처럼 취급한 표 줄의 높이다. 일반 글줄과 같이 줄 상자가
    /// 띠에 걸리면 띠 아래로 간다. 그 밖의 표 문단은 0 으로 띠 안 시작만 짚는다.
    /// 표 문단도 글 문단처럼 시작이 쪽·종이 기준 자리차지 밴드 안이면 밴드 아래에서
    /// 시작한다(배치는 같은 확정 원점을 `page_band_flow_starts` 로 받는다).
    pub(super) fn prepare_table_paragraph_column(
        &mut self,
        line_probe_height: f64,
        para_idx: usize,
    ) -> f64 {
        self.apply_visible_float_exclusions(line_probe_height, Some(para_idx));
        self.data
            .layout
            .column_areas
            .get(self.data.current_column as usize)
            .map(|a| a.width)
            .unwrap_or(self.data.layout.body_area.width)
    }

    /// 배치가 시작되기 전 문단 앵커와 완료 쪽 수를 함께 관측한다.
    pub(super) fn table_paragraph_flow_position(&self) -> (f64, usize) {
        (self.data.current_height, self.data.pages.len())
    }

    pub(super) fn has_fragment_queued_table_footnotes(
        &self,
        para_idx: usize,
        ctrl_idx: usize,
    ) -> bool {
        self.data
            .fragment_queued_table_footnotes
            .contains(&(para_idx, ctrl_idx))
    }

    pub(super) fn flow_table_column_top(&self) -> bool {
        self.data.current_height < 1.0
    }

    pub(super) fn prepare_flow_table_anchor(
        &mut self,
        natural_top_lead: Option<f64>,
        para_start_height: f64,
    ) -> f64 {
        if let Some(natural_top_lead) = natural_top_lead {
            self.apply_visible_float_exclusions_for_para_float(natural_top_lead);
            self.data.current_height
        } else {
            para_start_height
        }
    }

    pub(super) fn flow_table_page_count(&self) -> usize {
        self.data.pages.len()
    }

    pub(super) fn coanchored_table_page(&self) -> (usize, &[PageItem]) {
        (self.data.pages.len(), &self.data.current_items)
    }

    /// 현재 단에 남은 흐름 높이(px).
    pub(super) fn remaining_flow_height(&self) -> f64 {
        self.available_height() - self.data.current_height
    }

    /// 앞 형제 아래로 밀린 같은 문단 표의 윗변 기준(px). 현재 단에 놓인 같은 문단
    /// 다른 표의 점유 끝과 흐름 커서 중 큰 값이다 — 앞 형제가 흐름을 전진시키지 않는
    /// 배제 띠여도 밀린 표는 그 아래에서 시작한다.
    pub(super) fn pushed_stack_top(&self, para_idx: usize, ctrl_idx: usize) -> f64 {
        self.data
            .paragraph_float_placements
            .iter()
            .filter(|((owner, control), _)| {
                *owner == para_idx
                    && *control != ctrl_idx
                    && self.data.current_items.iter().any(|item| {
                        matches!(item, PageItem::Table { para_index, control_index }
                            | PageItem::PartialTable { para_index, control_index, .. }
                            if *para_index == para_idx && control_index == control)
                    })
            })
            .map(|(_, placement)| placement.occupied_bottom)
            .fold(self.data.current_height, f64::max)
    }

    pub(super) fn decoration_table_flow_height(&self) -> f64 {
        self.data.current_height
    }

    pub(super) fn emit_decoration_table(&mut self, para_idx: usize, ctrl_idx: usize) {
        match self.emit_decoration_table_with_storage(
            para_idx,
            ctrl_idx,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn emit_decoration_table_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(
            &mut self.data.current_items,
            PageItem::Shape {
                para_index: para_idx,
                control_index: ctrl_idx,
            },
        )?;

        Ok(())
    }

    pub(super) fn finish_decoration_table(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        continuation: Option<OverlayContinuation>,
    ) {
        match self.finish_decoration_table_with_storage(
            para_idx,
            ctrl_idx,
            continuation,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn finish_decoration_table_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        continuation: Option<OverlayContinuation>,
        storage: &S,
    ) -> Result<(), S::Error> {
        if let Some(continuation) = continuation {
            let fragment = continuation.row_fragment;
            let resumed = fragment.as_ref().filter(|row| !row.fully_consumed);
            // 잔여 행이 없는 컷(모든 행을 이 쪽에 그림)은 다음 쪽 대기열에 올리지 않는다.
            let carries_rows = continuation.remaining_px > 0.0 || resumed.is_some();
            if carries_rows {
                storage.push(
                    &mut self.data.pending_overlay_continuations,
                    crate::renderer::pagination::OverlayContinuation {
                        para_index: para_idx,
                        control_index: ctrl_idx,
                        start_row: continuation.first_unfit
                            + usize::from(fragment.as_ref().is_some_and(|f| f.fully_consumed)),
                        start_cut: match resumed {
                            Some(f) => storage.copy_slice(&f.end_cut)?,
                            None => Vec::new(),
                        },
                        start_row_height: resumed.map(|f| f.remaining_height),
                        reserve_px: continuation.reserve_px,
                    },
                )?;
            }
            storage.push(
                &mut self.data.current_column_overlay_cuts,
                (
                    para_idx,
                    ctrl_idx,
                    crate::renderer::pagination::OverlayCut {
                        end_row: continuation.first_unfit + usize::from(fragment.is_some()),
                        end_row_height: fragment.as_ref().map(|f| f.opening_height),
                        owns_stored_frame: fragment.as_ref().is_some_and(|f| f.owns_stored_frame),
                        end_cut: fragment.map_or_else(Vec::new, |f| f.end_cut),
                        body_clip: continuation.body_clip,
                    },
                ),
            )?;
        }
        // [#4514] 흐름 소비 0 배치 — 이 앵커는 #1955 흡수 대상이 아니다.
        self.data.overlay_shape_shortcut_para = Some(para_idx);

        Ok(())
    }

    pub(super) fn table_control_page(&self) -> TableControlPage {
        TableControlPage {
            has_items: !self.data.current_items.is_empty(),
            col_count: self.data.col_count,
            profile: self.data.profile,
        }
    }

    pub(super) fn commit_decoration_host_text(&mut self, fragment: ParagraphFragment) {
        match self.commit_decoration_host_text_with_storage(fragment, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_decoration_host_text_with_storage<S: crate::storage::Storage>(
        &mut self,
        fragment: ParagraphFragment,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(&mut self.data.current_items, fragment.item)?;
        self.data.current_height += fragment.height;

        Ok(())
    }

    pub(super) fn tac_height_page(&self) -> TacHeightPage<'_> {
        TacHeightPage {
            profile: self.data.profile,
            current_height: self.data.current_height,
            vpos_page_base: self.data.vpos_page_base,
            vpos_col_anchor: self.data.vpos_col_anchor,
            inline_placements: &self.data.inline_placements,
            inline_box_flow_bottom: self.data.inline_box_flow_bottom,
        }
    }

    /// 두 상태 변경 사이의 기존 진단 시점을 유지한다.
    pub(super) fn commit_tac_spacing_omission(&mut self, trace: impl FnOnce()) {
        self.data.stored_ladder_spacing_omitted = true;
        trace();
        self.data.vpos_ladder_dirty = true;
    }

    pub(super) fn commit_tac_capped_bottom(&mut self, capped_bottom: f64) {
        if self.data.current_height > capped_bottom {
            self.data.current_height = capped_bottom;
        }
    }

    /// TAC 줄 높이 상한 뒤에도 같은 문단 블록 표가 전진시킨 흐름 끝은 유지한다.
    pub(super) fn restore_block_table_flow_bottom(&mut self, bottom: f64) {
        if bottom > self.data.current_height {
            self.data.block_table_growth_page = Some(self.data.pages.len());
        }
        self.data.current_height = self.data.current_height.max(bottom);
    }

    pub(super) fn has_spilled_page_tail_float(&self, para_idx: usize, ctrl_idx: usize) -> bool {
        self.data
            .page_tail_spilled_floats
            .contains(&(para_idx, ctrl_idx))
    }

    pub(super) fn table_host_shape_page(&self) -> TableHostShapePage {
        TableHostShapePage {
            has_items: !self.data.current_items.is_empty(),
            current_height: self.data.current_height,
            host_tail_line_spacing: 0.0,
        }
    }

    /// 같은 문단에서 이미 열었던 표가 현재 쪽에 이어질 때 고정 장식을
    /// 그 표의 첫 조각에 추가한다. 문단의 흐름 높이는 변경하지 않는다.
    pub(super) fn place_paper_overlay_on_opening_table_fragment<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        storage: &S,
    ) -> Result<bool, S::Error> {
        let Some(table_control) =
            self.data
                .current_items
                .iter()
                .rev()
                .find_map(|item| match item {
                    PageItem::PartialTable {
                        para_index,
                        control_index,
                        is_continuation: true,
                        ..
                    } if *para_index == para_idx && *control_index < ctrl_idx => {
                        Some(*control_index)
                    }
                    _ => None,
                })
        else {
            return Ok(false);
        };
        let section = self.data.section_index;
        let first_column = self
            .data
            .pages
            .iter_mut()
            .rev()
            .take_while(|page| page.section_index == section)
            .flat_map(|page| &mut page.column_contents)
            .find(|column| {
                column.items.iter().any(|item| {
                    matches!(item, PageItem::PartialTable {
                    para_index, control_index, is_continuation: false, ..
                } if *para_index == para_idx && *control_index == table_control)
                })
            });
        if let Some(column) = first_column {
            storage.push(
                &mut column.items,
                PageItem::Shape {
                    para_index: para_idx,
                    control_index: ctrl_idx,
                },
            )?;
            return Ok(true);
        }
        Ok(false)
    }

    /// 표의 바로 앞 조각이 첫 조각인가. 확정된 단에서 가장 최근 조각만 본다.
    pub(super) fn previous_table_fragment_is_opening(
        &self,
        para_idx: usize,
        table_control: usize,
    ) -> bool {
        self.data
            .pages
            .iter()
            .rev()
            .flat_map(|page| page.column_contents.iter().rev())
            .flat_map(|column| column.items.iter().rev())
            .find_map(|item| match item {
                PageItem::PartialTable {
                    para_index,
                    control_index,
                    is_continuation,
                    ..
                } if *para_index == para_idx && *control_index == table_control => {
                    Some(!*is_continuation)
                }
                _ => None,
            })
            .unwrap_or(false)
    }

    /// 단/쪽 전환 뒤 현재 페이지에 항목을 추가하고 기존 우선순위대로 높이를 반영한다.
    pub(super) fn commit_table_host_shape(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        flow: TableHostShapeFlow,
        accepted_frame: Option<crate::renderer::float_placement::ParagraphFloatPlacement>,
    ) {
        match self.commit_table_host_shape_with_storage(
            para_idx,
            ctrl_idx,
            flow,
            accepted_frame,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_table_host_shape_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        flow: TableHostShapeFlow,
        accepted_frame: Option<crate::renderer::float_placement::ParagraphFloatPlacement>,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(
            &mut self.data.current_items,
            PageItem::Shape {
                para_index: para_idx,
                control_index: ctrl_idx,
            },
        )?;
        if let Some(frame) = accepted_frame {
            self.data.current_height = frame.occupied_bottom;
            storage.insert_map(
                &mut self.data.paragraph_float_placements,
                (para_idx, ctrl_idx),
                frame,
            )?;
        } else if let Some(line_h) = flow.tac_separate_line_h {
            self.data.current_height += line_h;
        } else if let Some(extra) = flow.non_tac_pushdown_h {
            self.data.current_height += extra;
        }
        Ok(())
    }

    /// 현재 단을 비우지 않고 다음 단의 실제 개체 상자만 예약한다.
    pub(super) fn defer_table_host_shape_to_next_column(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        flow: TableHostShapeFlow,
    ) -> bool {
        let Some(height) = flow.non_tac_pushdown_h else {
            return false;
        };
        if self.data.current_column + 1 >= self.data.col_count {
            return false;
        }
        let reserved: f64 = self
            .data
            .deferred_column_shapes
            .iter()
            .filter_map(|(_, _, flow)| flow.non_tac_pushdown_h)
            .sum();
        if self.data.pending_body_wide_top_reserve + reserved + height > self.available_height() {
            return false;
        }
        self.data
            .deferred_column_shapes
            .push((para_idx, ctrl_idx, flow));
        true
    }

    /// 구역 종료·강제 쪽 전환에서도 예약 개체를 기존 쪽의 다음 단에 남긴다.
    pub(in crate::renderer::typeset) fn finish_deferred_column_shapes(&mut self) {
        match self.finish_deferred_column_shapes_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(in crate::renderer::typeset) fn finish_deferred_column_shapes_with_storage<
        S: crate::storage::Storage,
    >(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        if !self.data.deferred_column_shapes.is_empty() {
            self.advance_column_or_new_page_with_storage(storage)?;
        }
        Ok(())
    }

    /// Lane 조회용 페이지 관측값. 예산은 별도 지연 조회로 제공한다.
    pub(super) fn empty_float_page(
        &self,
        paragraphs: &[crate::model::paragraph::Paragraph],
        para_index: usize,
    ) -> EmptyFloatPage<'_> {
        EmptyFloatPage {
            layout: &self.data.layout,
            current_column: self.data.current_column,
            profile: self.data.profile,
            current_height: self.data.current_height,
            current_items: &self.data.current_items,
            visible_float_exclusions: &self.data.visible_float_exclusions,
            left_stored_ladder: super::controls::empty_float::page_left_stored_ladder(
                &self.data.current_items,
                paragraphs,
            ),
            crosses_stored_page: crate::renderer::pagination::continued_column_crosses_stored_page(
                &self.data.current_items,
                paragraphs,
            ),
            source_prefix_origin_hu: super::stored_reset_ownership::accepted_source_prefix_origin(
                self, paragraphs, para_index,
            )
            .or_else(|| self.shifted_page_origin(paragraphs, para_index))
            .or_else(|| {
                // 저장 쪽 첫 줄들이 앞쪽에 들어갔으면 이 단은 이어진 글줄의 저장 자리에서 열린다.
                Some(crate::renderer::pagination::continued_opening_line_origin_hu(
                    &self.data.current_items,
                    paragraphs,
                ))
                .filter(|origin| *origin > 0)
            }),
            // 원본 0 줄이 실제 첫 완전한 본문 항목으로 수용된 단만 원점을
            // 증명한다. 이어받기 조각·첫 표·추가 zone의 raw vpos는 다른 축이다.
            original_column_origin: self.data.current_zone_y_offset == 0.0
                && self.data.vpos_col_anchor == 0.0
                && self.data.current_items.first().is_some_and(|item| {
                    let PageItem::FullParagraph { para_index } = item else { return false; };
                    paragraphs.get(*para_index).is_some_and(|first| {
                        first.controls.is_empty()
                            && !first.stored_text_partition_is_dirty()
                            && first.source_line_seg_vertical_pos.is_none()
                            && first.line_segs.first().is_some_and(|line| {
                                line.vertical_pos == 0
                                    && line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                            })
                    })
                }),
        }
    }

    /// 앞 쪽에서 넘어온 자리차지 개체로 시작한 이 쪽에서 `para_idx`가 첫 글줄이면 그 개체들의 아래끝.
    pub(super) fn host_top_below_carried_frames(&self, para_idx: usize) -> Option<f64> {
        let first_line = self
            .current_items
            .iter()
            .find(|item| !matches!(item, PageItem::Shape { .. }))?;
        let bottom = self
            .page_start_stored_frames
            .iter()
            .map(|frame| carried_frame_flow_bottom(&frame.placement))
            .fold(0.0, f64::max);
        (bottom > 0.0
            && matches!(first_line, PageItem::FullParagraph { para_index } if *para_index == para_idx))
        .then_some(bottom)
    }

    /// 이 쪽을 연 문단이 앞 쪽에서 넘어온 그림 바로 아래에 있으면, 그 문단의 위 간격을 흐름과 쪽의 원점에서 뺀다.
    /// 그릴 때는 이 간격을 두지 않으므로 그대로 두면 남은 자리가 그만큼 작아져 쪽 끝의 줄이 먼저 넘어간다.
    pub(super) fn drop_spacing_below_carried_picture(
        &mut self,
        paragraphs: &[crate::model::paragraph::Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) {
        use crate::renderer::float_placement::ParagraphFloatFlow;
        let &[PageItem::FullParagraph { para_index }] = self.data.current_items.as_slice() else {
            return;
        };
        let pictures: Option<Vec<f64>> = self
            .data
            .page_start_stored_frames
            .iter()
            .map(|frame| match frame.placement.flow {
                ParagraphFloatFlow::StoredPicture { next_flow_y } => Some(next_flow_y),
                _ => None,
            })
            .collect();
        let (Some(bottom), Some(para)) = (
            pictures.and_then(|bottoms| bottoms.into_iter().reduce(f64::max)),
            paragraphs.get(para_index),
        ) else {
            return;
        };
        let (Some(line), Some(style)) = (
            crate::renderer::float_placement::line_below_carried_picture(para, bottom, dpi),
            styles.para_styles.get(para.para_shape_id as usize),
        ) else {
            return;
        };
        let lines: i32 = para
            .line_segs
            .iter()
            .map(|line| line.line_height.saturating_add(line.line_spacing))
            .sum();
        let end = bottom
            + style.spacing_before
            + crate::renderer::hwpunit_to_px(lines, dpi)
            + style.spacing_after;
        if style.spacing_before <= 0.0 || (self.data.current_height - end).abs() > 0.5 {
            return;
        }
        self.reclaim_flow_by(style.spacing_before);
        // 방금 [`Self::moved_origin_below_carried_frames`]로 잰 원점은 위 간격을 둔 자리에서 거꾸로 잰 값이다.
        let origin = line - crate::renderer::px_to_hwpunit(bottom, dpi);
        let spacing = crate::renderer::px_to_hwpunit(style.spacing_before, dpi);
        if self
            .data
            .vpos_page_base
            .is_some_and(|base| base > 0 && (base - (origin - spacing)).abs() <= 1)
        {
            self.record_vpos_page_origin(Some(origin));
        }
    }

    /// 앞 쪽에서 넘어온 그림 아래에서 편집으로 옮긴 문단이 쪽을 열었으면 그 쪽의 원점. 새 쪽의 원점은 0으로
    /// 두지만 옮긴 문단의 저장 위치는 앞 쪽에 이어 적은 값이므로, 첫 줄이 놓인 자리에서 거꾸로 잰다.
    pub(super) fn moved_origin_below_carried_frames(
        &self,
        paragraphs: &[crate::model::paragraph::Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) -> Option<i32> {
        if self.data.vpos_page_base != Some(0) || self.data.vpos_col_anchor != 0.0 {
            return None;
        }
        let bottom = self
            .data
            .page_start_stored_frames
            .iter()
            .map(|frame| carried_frame_flow_bottom(&frame.placement))
            .reduce(f64::max)?;
        let first = match *self.data.current_items.first()? {
            PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                paragraphs.get(para_index)?
            }
            _ => return None,
        };
        let line = first
            .line_segs
            .first()
            .filter(|line| first.stored_flow_shifted && !super::is_synthetic_line_seg(line))?;
        let spacing_before = styles
            .para_styles
            .get(first.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before.max(0.0));
        line.vertical_pos
            .checked_sub(crate::renderer::px_to_hwpunit(bottom + spacing_before, dpi))
            .filter(|&origin| origin > 0)
    }

    /// `para_index` 문단의 글줄은 앞 쪽에 남고 개체만 이 쪽으로 넘어왔는가.
    pub(super) fn line_stayed_behind(&self, para_index: usize) -> bool {
        // 끝의 쪽은 지금 채우는 쪽일 수 있다.
        self.data.pages.iter().rev().take(2).any(|page| {
            page.column_contents.iter().any(|column| {
                column.items.iter().any(|item| {
                    matches!(item, PageItem::FullParagraph { para_index: index }
                        | PageItem::PartialParagraph { para_index: index, .. } if *index == para_index)
                })
            })
        })
    }

    /// 편집으로 밀려 글줄을 앞 쪽에 두고 넘어온 자리차지 표의 자리. 한글은 이 표를 세로 오프셋 없이 쪽 맨 위에
    /// 두고, 뒤 글은 표 상자 바로 아래에서 시작한다.
    pub(super) fn carried_table_placement(
        &self,
        para_index: usize,
        para: &crate::model::paragraph::Paragraph,
        table: &crate::model::table::Table,
        table_height: f64,
        dpi: f64,
    ) -> Option<crate::renderer::float_placement::ParagraphFloatPlacement> {
        (para.stored_flow_shifted
            && crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            && self.data.current_items.is_empty()
            && self.data.current_height == 0.0
            && self.data.current_start_height == 0.0
            && self.data.col_count == 1
            && self.line_stayed_behind(para_index))
        .then(|| {
            let margin = |margin| crate::renderer::hwpunit_to_px(i32::from(margin), dpi);
            let table_top = margin(table.outer_margin_top);
            crate::renderer::float_placement::ParagraphFloatPlacement {
                flow: crate::renderer::float_placement::ParagraphFloatFlow::Exclusion,
                anchor_y: 0.0,
                stored_host_origin: None,
                stored_successor_line_origin: None,
                table_left: None,
                table_top,
                occupied_bottom: table_top + table_height + margin(table.outer_margin_bottom),
            }
        })
    }

    /// 글줄을 앞 쪽에 두고 표 하나만 넘어온 쪽에서 편집으로 옮긴 첫 문단을 그 표 바로 아래에 둔다. 한글은 이
    /// 문단의 위 간격을 두지 않으므로 그만큼 위에서 시작한다. 표가 든 문단의 저장 위치는 앞 쪽의 것이라
    /// 이 쪽의 기준이 되지 못하므로, 쪽의 원점도 이 문단에서 거꾸로 잰다.
    pub(super) fn start_below_carried_table(
        &mut self,
        para_index: usize,
        paragraphs: &[crate::model::paragraph::Paragraph],
        styles: &crate::renderer::style_resolver::ResolvedStyleSet,
        dpi: f64,
    ) {
        let [PageItem::Table {
            para_index: host,
            control_index,
        }] = *self.data.current_items.as_slice()
        else {
            return;
        };
        let Some(next) = paragraphs.get(para_index) else {
            return;
        };
        // 글자처럼 취급한 표는 자기 글줄과 함께 넘어오므로 뒤 글의 위 간격이 그대로 남는다.
        if !matches!(
            paragraphs.get(host).and_then(|host| host.controls.get(control_index)),
            Some(crate::model::control::Control::Table(table))
                if crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        ) {
            return;
        }
        let Some(line) = next
            .line_segs
            .first()
            .filter(|line| next.stored_flow_shifted && !super::is_synthetic_line_seg(line))
        else {
            return;
        };
        if host >= para_index
            || !self.line_stayed_behind(host)
            || self.data.col_count != 1
            || self.data.current_start_height != 0.0
        {
            return;
        }
        // 표의 자리를 `carried_table_placement`가 정하므로 표 상자 끝이 곧 이 쪽이 채워진 높이다.
        let bottom = self.data.current_height;
        let spacing_before = styles
            .para_styles
            .get(next.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before.max(0.0));
        let Some(origin) = line
            .vertical_pos
            .checked_sub(crate::renderer::px_to_hwpunit(bottom, dpi))
            .filter(|&origin| origin > 0)
        else {
            return;
        };
        self.start_paragraph_at_band_pen(para_index, bottom - spacing_before);
        self.record_vpos_page_origin(Some(origin));
    }

    /// 편집으로 옮긴 문단이 넘쳐서 연 쪽의 저장 원점. 뒤 문단의 저장 위치도 이 값에서 잰다.
    fn shifted_page_origin(
        &self,
        paragraphs: &[crate::model::paragraph::Paragraph],
        para_index: usize,
    ) -> Option<i32> {
        let first = match *self.data.current_items.first()? {
            PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                para_index
            }
            _ => return None,
        };
        let origin = self.data.vpos_page_base.filter(|&base| base > 0)?;
        let first = paragraphs.get(first)?;
        let host = paragraphs.get(para_index)?;
        (self.data.vpos_col_anchor == 0.0
            && first.stored_flow_shifted
            && host.stored_flow_shifted
            && first.line_segs.first()?.vertical_pos == origin
            && host.line_segs.first()?.vertical_pos >= origin)
            .then_some(origin)
    }

    pub(super) fn empty_float_available_height(
        &self,
        note_content_height: f64,
        note_count: usize,
    ) -> f64 {
        let total_footnote = self.projected_footnote_height(note_content_height, note_count);
        (self.base_available_height() - total_footnote - self.data.current_zone_y_offset).max(0.0)
    }

    /// 항목 추가 → lane 예약 → 흐름 높이 반영 순서를 보존한다.
    pub(super) fn commit_empty_float_table(
        &mut self,
        para_idx: usize,
        ctrl_idx: usize,
        placement: EmptyFloatPlacement,
        lanes: &mut FloatLaneSet,
    ) {
        let EmptyFloatPlacement {
            x_start,
            x_end,
            raw_top,
            reserved_height,
            resolved,
        } = placement;
        if let Some(resolved) = resolved {
            self.record_paragraph_float_placement((para_idx, ctrl_idx), resolved);
        }
        self.data.current_items.push(PageItem::Table {
            para_index: para_idx,
            control_index: ctrl_idx,
        });
        lanes.place(Some(ctrl_idx), x_start, x_end, raw_top, reserved_height);
        let flow_end = match resolved {
            Some(frame)
                if matches!(
                    frame.flow,
                    crate::renderer::float_placement::ParagraphFloatFlow::ComputedEmptyHost { .. }
                ) =>
            {
                frame.paragraph_end(self.data.current_height, 0.0)
            }
            _ => lanes.max_bottom(),
        };
        self.data.current_height = self.data.current_height.max(flow_end);
    }

    pub(super) fn opens_deferred_table_page(&self, index: usize) -> bool {
        self.data
            .deferred_table_controls
            .first()
            .is_some_and(|item| item.before_break == Some(index))
    }

    pub(super) fn has_deferred_table_controls(&self) -> bool {
        !self.data.deferred_table_controls.is_empty()
    }

    pub(super) fn enqueue_deferred_table_controls(&mut self, deferred: Vec<DeferredTableControl>) {
        self.data.deferred_table_controls.extend(deferred);
    }

    pub(super) fn take_deferred_table_controls(&mut self) -> Vec<DeferredTableControl> {
        std::mem::take(&mut self.data.deferred_table_controls)
    }

    /// flush에서 남은 후보를 기존 순서로 복원한다. 종전처럼 교체하며 추가 병합하지 않는다.
    pub(super) fn restore_deferred_table_controls(&mut self, remaining: Vec<DeferredTableControl>) {
        self.data.deferred_table_controls = remaining;
    }

    /// 일반 TAC 배치 전 판단에 필요한 읽기 전용 상태만 전달한다.
    pub(super) fn tac_fit_page(&self) -> TacFitPage<'_> {
        TacFitPage {
            empty_prefix_consumed_reset: self.data.empty_prefix_consumed_reset,
            profile: self.data.profile,
            current_height: self.data.current_height,
            base_column_height: self.base_available_height(),
            vpos_page_base: self.data.vpos_page_base,
            vpos_lazy_base: self.data.vpos_lazy_base,
            vpos_col_anchor: self.data.vpos_col_anchor,
            current_items: &self.data.current_items,
            carried_frame: !self.data.page_start_stored_frames.is_empty()
                && self.data.current_height > 0.0,
            column_is_unspent: self.current_column_is_unspent(),
        }
    }

    /// 확정 좌표 → 표 항목 → 흐름 끝점의 기존 적용 순서를 유지한다.
    pub(super) fn commit_stored_tac_control(
        &mut self,
        para_idx: usize,
        placement: StoredTacControlPlacement,
    ) {
        self.data
            .inline_placements
            .insert((para_idx, placement.control_index), placement.inline);
        self.data.current_items.push(PageItem::Table {
            para_index: para_idx,
            control_index: placement.control_index,
        });
        self.data.current_height = placement.end;
    }

    /// 전체 fit의 관측값을 빌린다. 가용 높이의 진단 조회는 Query의 기존 단락 위치에 남긴다.
    pub(super) fn paragraph_whole_fit_page(&self) -> super::paragraph::whole_fit::WholeFitPage<'_> {
        super::paragraph::whole_fit::WholeFitPage {
            profile: self.data.profile,
            omit_fresh_recalc_doc: self.data.omit_fresh_recalc_doc,
            col_count: self.data.col_count,
            current_items: &self.data.current_items,
            current_height: self.data.current_height,
            body_height: self.base_available_height(),
            visible_float_exclusions: &self.data.visible_float_exclusions,
            hangul2024_reclaimed: self.data.hangul2024_reclaimed,
            hidden_empty_paras: &self.data.hidden_empty_paras,
        }
    }

    /// hide_empty_line 경로에 진입했을 때만 페이지별 횟수를 초기화한다.
    pub(super) fn begin_empty_paragraph_page(&mut self) {
        let current_page_idx = self.data.pages.len();
        if current_page_idx != self.data.hidden_empty_page_idx {
            self.data.hidden_empty_lines = 0;
            self.data.hidden_empty_page_idx = current_page_idx;
        }
    }

    /// guide와 앞선 빈 문단 drift 경로: 항목·높이·횟수는 변경하지 않는다.
    pub(super) fn hide_empty_paragraph(&mut self, para_idx: usize) {
        match self.hide_empty_paragraph_with_storage(para_idx, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn hide_empty_paragraph_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.insert_set(&mut self.data.hidden_empty_paras, para_idx)?;

        Ok(())
    }

    /// 옵션에 의해 감춘 빈 문단은 횟수 → 숨김 표시 → 항목 순으로 기록한다.
    pub(super) fn commit_counted_hidden_paragraph(&mut self, para_idx: usize) {
        match self
            .commit_counted_hidden_paragraph_with_storage(para_idx, &crate::storage::Unbounded)
        {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_counted_hidden_paragraph_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.data.hidden_empty_lines += 1;
        storage.insert_set(&mut self.data.hidden_empty_paras, para_idx)?;
        // height=0 으로 page 진행 — fit 분기에서 추가 처리하지 않음
        storage.push(
            &mut self.data.current_items,
            PageItem::FullParagraph {
                para_index: para_idx,
            },
        )?;

        Ok(())
    }

    /// 구역 끝 안전여백/각주 예산 흡수는 항목만 남기며 숨김 표시를 추가하지 않는다.
    pub(super) fn place_unadvanced_empty_paragraph(&mut self, para_idx: usize) {
        match self
            .place_unadvanced_empty_paragraph_with_storage(para_idx, &crate::storage::Unbounded)
        {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn place_unadvanced_empty_paragraph_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(
            &mut self.data.current_items,
            PageItem::FullParagraph {
                para_index: para_idx,
            },
        )?;

        Ok(())
    }

    pub(super) fn paragraph_empty_tail_page(&self) -> super::paragraph::empty::EmptyTailPage<'_> {
        super::paragraph::empty::EmptyTailPage {
            col_count: self.data.col_count,
            current_items: &self.data.current_items,
            current_height: self.data.current_height,
            body_height: self.base_available_height(),
            current_zone_y_offset: self.data.current_zone_y_offset,
            current_footnote_height: self.data.current_footnote_height,
            painted_footnote_area_reserved: self.data.current_footnote_body_bottom_reserved,
        }
    }

    /// 저장 꼬리가 쪽 끝을 채운 경우에만 호출한다. 판정 이후 가용 높이를 다시 조회한다.
    pub(super) fn fill_paragraph_entry_page_tail(&mut self) {
        self.data.current_height = self.data.current_height.max(self.available_height());
    }

    /// 빈 host float 뒤의 엄격 fit 자격을 기존 조건으로 한 번 소비한다.
    pub(super) fn take_strict_paragraph_fit(
        &mut self,
        para: &crate::model::paragraph::Paragraph,
    ) -> bool {
        super::take_strict_plain_text_fit_after_empty_host_float_once(
            &mut self.data.strict_plain_text_fit_after_empty_host_float_once,
            para,
        )
    }

    /// 구성된 줄이 없더라도 원래 FullParagraph 항목을 보존한 뒤 높이를 계산한다.
    pub(super) fn begin_empty_line_paragraph(&mut self, para_idx: usize) {
        match self.begin_empty_line_paragraph_with_storage(para_idx, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn begin_empty_line_paragraph_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(
            &mut self.data.current_items,
            PageItem::FullParagraph {
                para_index: para_idx,
            },
        )?;

        Ok(())
    }

    pub(super) fn paragraph_split_entry_page(&self) -> SplitEntryPage<'_> {
        SplitEntryPage {
            profile: self.data.profile,
            col_count: self.data.col_count,
            current_height: self.data.current_height,
            current_items: &self.data.current_items,
            zone_y_offset: self.data.current_zone_y_offset,
            plain_text_zone: self.data.current_zone_plain_text,
            body_height: self.base_available_height(),
            stored_ladder_spacing_omitted: self.data.stored_ladder_spacing_omitted,
            hangul2024_reclaimed: self.data.hangul2024_reclaimed,
        }
    }

    /// 호환성 재수용을 택한 빈 문단의 spill 소유만 기록한다. 쪽 전환은 별도다.
    pub(super) fn mark_blank_paragraph_spill(&mut self, para_idx: usize) {
        self.data.hangul2024_spill_para = Some(para_idx);
    }

    /// 넘침 판단에 필요한 읽기 전용 값만 전달한다. base 높이 조회에는 부수효과가 없다.
    pub(super) fn paragraph_overflow_page(
        &self,
        current_page_vpos_base: Option<i32>,
    ) -> OverflowPage {
        OverflowPage {
            col_count: self.data.col_count,
            current_height: self.data.current_height,
            has_items: !self.data.current_items.is_empty(),
            body_height: self.base_available_height(),
            body_area_height: self.data.layout.body_area.height,
            hwp3_layout: self.data.profile.hwp3_layout(),
            // 변환 계보의 호환 profile로 실제 저장 줄 상자를 제외하지 않는다.
            // 문단의 dirty 여부와 구현 생성 태그는 소비 지점에서 함께 확인한다.
            stored_layout_valid: !self.data.profile.session_edited(),
            current_page_vpos_base,
            flow_vpos_base: self.vpos_page_base.or(self.vpos_lazy_base),
        }
    }

    pub(super) fn record_stored_paragraph_boundary_carry(
        &mut self,
        para: usize,
        start_line: usize,
    ) {
        self.data.stored_paragraph_boundary_carry = Some((para, start_line));
    }

    /// 저장 본문 밖의 줄을 이어받은 쪽에는 뒤의 같은 추론 경계를 다시 발행하지 않는다.
    /// 선언된 나누기와 다른 실내용이 소비된 쪽의 경계는 유지한다.
    pub(super) fn stored_paragraph_boundary_already_open(
        &self,
        paragraphs: &[Paragraph],
        para_idx: usize,
    ) -> bool {
        let Some((owner, cut)) = self.data.stored_paragraph_boundary_carry else {
            return false;
        };
        self.data.col_count == 1
            && !self.data.profile.session_edited()
            && owner < para_idx
            && paragraphs[para_idx].column_type == super::ColumnBreakType::None
            && paragraphs[owner + 1..para_idx]
                .iter()
                .all(|p| p.controls.is_empty() && p.text.trim().is_empty())
            && matches!(self.data.current_items.first(), Some(PageItem::PartialParagraph {
                para_index, start_line, ..
            }) if *para_index == owner && *start_line == cut)
            && self.data.current_items.iter().skip(1).all(|item| {
                super::page_item_para_index(item)
                    .and_then(|idx| paragraphs.get(idx))
                    .is_some_and(|p| p.controls.is_empty() && p.text.trim().is_empty())
            })
    }

    /// 저장 쪽 경계(직전 문단보다 작은 vpos)가 가리키는 옛 쪽 끝을 이미 넘침으로 건넜는가.
    ///
    /// 저장 사다리의 쪽 경계는 저장 당시 배치의 결과다. 현재 쪽이 저장 경계가 아니라 넘침으로
    /// 열렸고(첫 문단의 저장 vpos 가 앞 문단 뒤로 이어짐), 그 뒤 직전 문단까지 저장 경계가
    /// 없었다면, 지금 쪽은 이미 그 옛 쪽의 뒷부분을 담고 있다. 그 옛 쪽을 닫는 저장 경계에서
    /// 다시 쪽을 넘기면 옛 쪽 하나가 두 쪽으로 나뉜다(36481164: 측정 높이로 자란 표 뒤 상자가
    /// 2쪽으로 넘어간 뒤, 저장상 2쪽 첫 문단 `vpos=0` 에서 3쪽을 또 열었다. 한/글은 2쪽).
    pub(super) fn stored_boundary_crossed_by_overflow(
        &self,
        paragraphs: &[Paragraph],
        para_idx: usize,
        dpi: f64,
    ) -> bool {
        if self.data.col_count != 1 {
            return false;
        }
        let Some(first) = self.data.current_items.first() else {
            return false;
        };
        if !matches!(
            first,
            PageItem::FullParagraph { .. } | PageItem::Table { .. }
        ) {
            return false;
        }
        let Some(start) = super::page_item_para_index(first) else {
            return false;
        };
        if start == 0 || start >= para_idx {
            return false;
        }
        let stored_first = |p: &Paragraph| {
            p.line_segs
                .first()
                .filter(|line| !super::is_synthetic_line_seg(line))
                .map(|line| line.vertical_pos)
        };
        let stored_last = |p: &Paragraph| {
            p.line_segs
                .last()
                .filter(|line| !super::is_synthetic_line_seg(line))
                .map(|line| line.vertical_pos)
        };
        // 저장 쪽 경계는 문단 안의 줄에서도 일어난다(되감긴 줄). 쪽을 연 문단의 앞 문단부터
        // 직전 문단까지 어느 문단 안에서도 저장 줄이 되감기지 않아야, 지금 쪽이 저장 경계가
        // 아니라 넘침으로 열렸다고 볼 수 있다.
        let rows_never_rewind = |p: &Paragraph, from: usize| {
            p.line_segs
                .get(from..)
                .unwrap_or_default()
                .windows(2)
                .all(|pair| pair[1].vertical_pos >= pair[0].vertical_pos)
        };
        // 앞 물리 쪽이 같은 저장 쪽의 처음부터 시작했어야 한다 — 그 쪽 첫 문단만 저장 쪽
        // 시작일 수 있다. 저장 쪽 경계가 앞 쪽 중간에 있었다면 rhwp 가 저장보다 늦게 쪽을
        // 나눈 것이지 넘침으로 일찍 넘어간 것이 아니므로 다음 저장 경계는 그대로 유효하다.
        // 옛 경계가 낡은 근거: 앞 쪽에서 블록 표가 측정 높이로 자라 흐름을 저장 사다리보다
        // 실제로 밀어 올렸다. 표 자신의 미세한 측정 차로 일반 이월된 쪽은 해당하지 않는다
        // (`tac_group_page_bottom_overflow::sub_pixel_host_spacing_drift_…`).
        // 편집으로 함께 이동한 줄의 물리 하단이 본문을 넘어 이미 쪽을 열었으면
        // 그 뒤의 자동 리셋도 같은 쪽 경계다. 저장 시 실제로 이월한 줄이 원점이 된다.
        let stored_bottom_px = paragraphs[start]
            .line_segs
            .last()
            .filter(|line| !super::is_synthetic_line_seg(line))
            .map(|line| {
                crate::renderer::hwpunit_to_px(
                    line.vertical_pos.saturating_add(line.line_height),
                    dpi,
                )
            });
        // 옮기지 않은 문단도 저장 줄이 본문 끝에 걸쳐 있으면 한글이 저장할 때 이미 다음 쪽으로 넘긴 줄이다.
        let body_height = self.data.layout.body_area.height;
        let stored_across_bottom = paragraphs[start].line_segs.first().is_some_and(|line| {
            crate::renderer::hwpunit_to_px(line.vertical_pos, dpi) <= body_height
        });
        let shifted_overflow = self.data.profile.session_edited()
            && (stored_across_bottom
                || paragraphs[start..para_idx]
                    .iter()
                    .all(|p| p.stored_flow_shifted))
            && stored_bottom_px.is_some_and(|bottom| bottom > body_height);
        if !shifted_overflow
            && (self.data.profile.session_edited()
                || !(self.data.profile.hwpx_stored_layout()
                    || self.data.profile.hwp5_stored_pagination_layout())
                || self.data.block_table_growth_page
                    != Some(self.data.pages.len().saturating_sub(1)))
        {
            return false;
        }
        let previous_first = self
            .data
            .pages
            .iter()
            .rev()
            .nth(1)
            .and_then(|page| page.column_contents.first())
            .and_then(|column| column.items.first());
        let Some(previous_start) = previous_first.and_then(super::page_item_para_index) else {
            return false;
        };
        // 앞 쪽이 문단 중간 줄에서 시작했으면 그 앞의 줄은 더 앞 쪽의 것이다.
        let previous_row = match previous_first {
            Some(PageItem::PartialParagraph { start_line, .. }) => *start_line,
            _ => 0,
        };
        if previous_start >= start {
            return false;
        }
        // 저장 사다리상으로 지금 쪽 첫 문단은 앞 쪽 본문 안에 들어 있었어야 한다. 그래야 앞
        // 내용이 저장보다 자라서 넘친 것이다. 저장 사다리 자체가 본문 아래로 이어지는 문서
        // (되감지 않는 HWP3 변환 사다리)는 이 경계를 판정할 근거가 없다.
        if !shifted_overflow
            && !stored_bottom_px
                .is_some_and(|bottom| bottom <= self.data.layout.body_area.height + 0.5)
        {
            return false;
        }
        if !(previous_start..para_idx).all(|index| {
            let from = if index == previous_start {
                previous_row
            } else {
                0
            };
            rows_never_rewind(&paragraphs[index], from)
        }) {
            return false;
        }
        // 앞 쪽 첫 문단 다음부터 직전 문단까지 저장 사다리가 문단 사이에서도 끊기지 않아야 한다.
        (previous_start + 1..para_idx).all(|index| {
            let para = &paragraphs[index];
            para.column_type == super::ColumnBreakType::None
                && matches!(
                    (stored_last(&paragraphs[index - 1]), stored_first(para)),
                    (Some(previous), Some(current)) if current > 0 && current >= previous
                )
        })
    }

    /// atomic 항목을 먼저 넣고 조정자가 기존 flow 메트릭을 계산하게 한다.
    pub(super) fn begin_atomic_overflow_paragraph(&mut self, para_idx: usize) {
        match self
            .begin_atomic_overflow_paragraph_with_storage(para_idx, &crate::storage::Unbounded)
        {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn begin_atomic_overflow_paragraph_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(
            &mut self.data.current_items,
            PageItem::FullParagraph {
                para_index: para_idx,
            },
        )?;

        Ok(())
    }

    /// atomic 넘침은 기존 trimmed spacing을 덮지 않는다.
    pub(super) fn advance_atomic_overflow_paragraph(
        &mut self,
        advance: f64,
        total_height: f64,
        body_bottom_vpos: Option<i32>,
    ) {
        self.data.current_height += advance;
        self.data.flow_underrun += (total_height - advance).max(0.0);
        if let Some(v) = body_bottom_vpos {
            self.data.prev_body_bottom_vpos = Some(v);
        }
    }

    /// tail 넘침은 total_height를 그대로 전진하며 underrun을 누적하지 않는다.
    pub(super) fn commit_tail_overflow_paragraph(
        &mut self,
        para_idx: usize,
        total_height: f64,
        body_bottom_vpos: Option<i32>,
    ) {
        match self.commit_tail_overflow_paragraph_with_storage(
            para_idx,
            total_height,
            body_bottom_vpos,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_tail_overflow_paragraph_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        total_height: f64,
        body_bottom_vpos: Option<i32>,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(
            &mut self.data.current_items,
            PageItem::FullParagraph {
                para_index: para_idx,
            },
        )?;
        self.data.vpos_prev_trimmed_sb_px = 0.0;
        self.data.current_height += total_height;
        let _: () = if let Some(v) = body_bottom_vpos {
            self.data.prev_body_bottom_vpos = Some(v);
        };
        Ok(())
    }

    /// 항목 순서만 확정한다. 높이 계산과 진단은 이 변경 뒤 조정자가 실행한다.
    pub(super) fn insert_fitted_paragraph(&mut self, para_idx: usize, defer_preceding_float: bool) {
        match self.insert_fitted_paragraph_with_storage(
            para_idx,
            defer_preceding_float,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn insert_fitted_paragraph_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_idx: usize,
        defer_preceding_float: bool,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.reserve(&mut self.data.current_items, 1)?;

        let paragraph_item = PageItem::FullParagraph {
            para_index: para_idx,
        };
        let _: () = if defer_preceding_float {
            // 빈 host의 양수-offset 자리차지 표는 다음 계산 본문 문단이 표 위 빈칸을
            // 채운 뒤에 그려진다. 표를 먼저 놓으면 그 본문이 표 하단으로 밀린다.
            let table_item = self
                .data
                .current_items
                .pop()
                .expect("checked trailing table item");
            storage.push(&mut self.data.current_items, paragraph_item)?;
            storage.push(&mut self.data.current_items, table_item)?;
        } else {
            storage.push(&mut self.data.current_items, paragraph_item)?;
        };
        Ok(())
    }

    /// 일반 전체/빈 구성 결과 경로에서 계산한 trim, 높이, underrun, 저장 하단을 순서대로 반영한다.
    pub(super) fn apply_full_paragraph_flow(
        &mut self,
        advance: f64,
        total_height: f64,
        trimmed_spacing_before: f64,
        body_bottom_vpos: Option<i32>,
    ) {
        self.data.vpos_prev_trimmed_sb_px = trimmed_spacing_before;
        self.data.current_height += advance;
        self.data.flow_underrun += (total_height - advance).max(0.0);
        if let Some(v) = body_bottom_vpos {
            self.data.prev_body_bottom_vpos = Some(v);
        }
    }

    /// 확정된 조각을 항목 추가 → trim 초기화 → 높이 전진 순서로 반영한다.
    /// 페이지 전환과 다음 컷 선택은 조정자의 책임이다.
    pub(super) fn commit_split_paragraph_fragment(&mut self, fragment: ParagraphFragment) {
        match self
            .commit_split_paragraph_fragment_with_storage(fragment, &crate::storage::Unbounded)
        {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_split_paragraph_fragment_with_storage<S: crate::storage::Storage>(
        &mut self,
        fragment: ParagraphFragment,
        storage: &S,
    ) -> Result<(), S::Error> {
        if let (
            PageItem::PartialParagraph {
                para_index,
                end_line,
                ..
            },
            Some(height),
        ) = (&fragment.item, fragment.content_height)
        {
            self.record_paragraph_content_bottom_with_storage(
                (*para_index, *end_line),
                height,
                fragment.height,
                fragment.last_line_spacing,
                storage,
            )?;
        }
        storage.push(&mut self.data.current_items, fragment.item)?;
        self.data.vpos_prev_trimmed_sb_px = 0.0;
        self.data.current_height += fragment.height;

        Ok(())
    }

    /// 저장 다단 조각은 일반 split과 달리 trim 복원값을 초기화하지 않는다.
    pub(super) fn commit_multicolumn_paragraph_fragment(&mut self, fragment: ParagraphFragment) {
        match self.commit_multicolumn_paragraph_fragment_with_storage(
            fragment,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_multicolumn_paragraph_fragment_with_storage<S: crate::storage::Storage>(
        &mut self,
        fragment: ParagraphFragment,
        storage: &S,
    ) -> Result<(), S::Error> {
        storage.push(&mut self.data.current_items, fragment.item)?;
        self.data.current_height += fragment.height;

        Ok(())
    }

    /// [Task #2320] 마지막 단에서의 분할은 새 페이지 단 0으로 진행한다.
    /// 중간 단에서는 기존 flush → 단 증가 → 높이 초기화 순서를 유지한다.
    pub(super) fn advance_after_multicolumn_fragment(&mut self) {
        match self.advance_after_multicolumn_fragment_with_storage(&crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn advance_after_multicolumn_fragment_with_storage<S: crate::storage::Storage>(
        &mut self,
        storage: &S,
    ) -> Result<(), S::Error> {
        let _: () = if self.data.current_column + 1 < self.data.col_count
            && self.data.deferred_column_shapes.is_empty()
        {
            self.flush_column_with_storage(storage)?;
            self.data.current_column += 1;
            self.data.current_height = 0.0;
            self.activate_next_column_stored_frames_with_storage(storage)?;
        } else {
            // 예약 개체가 있으면 공통 전환이 같은 항목·상자를 새 단에 발행한다.
            self.advance_column_or_new_page_with_storage(storage)?;
        };
        Ok(())
    }

    /// 줄 후보 계산에 필요한 값만 관측한다. 페이지 전환 뒤 다시 호출해야 한다.
    pub(super) fn paragraph_line_scan_page(&self) -> LineScanPage {
        LineScanPage {
            profile: self.data.profile,
            col_count: self.data.col_count,
            body_height: self.base_available_height(),
            current_height: self.data.current_height,
            has_items: !self.data.current_items.is_empty(),
            vpos_ladder_dirty: self.data.vpos_ladder_dirty,
            stored_vpos_base: self.data.vpos_page_base,
            current_footnote_height: self.data.current_footnote_height,
            footnote_separator_overhead: self.data.footnote_separator_overhead,
            footnote_between_notes_margin: self.data.footnote_between_notes_margin,
            current_zone_y_offset: self.data.current_zone_y_offset,
            current_bottom_fixed_exclusion: self.data.current_bottom_fixed_exclusion,
            next_page_stored_body_origin: self
                .data
                .deferred_next_page_stored_frames
                .iter()
                .filter(|frame| {
                    matches!(
                        frame.kind,
                        super::DeferredStoredFrameKind::Table
                            | super::DeferredStoredFrameKind::AbsoluteShape
                    )
                })
                .map(|frame| frame.placement.occupied_bottom)
                .reduce(f64::max),
            counts_lines_on_earlier_page: false,
        }
    }

    /// 다음 쪽으로 넘어간 그림이 하나이고 본문이 다시 시작하는 자리가 그 그림의 아래끝인가.
    pub(super) fn has_pending_picture_reset(&self, origin: f64) -> bool {
        let [frame] = self.data.deferred_next_page_stored_frames.as_slice() else {
            return false;
        };
        matches!(
            frame.placement.flow,
            crate::renderer::float_placement::ParagraphFloatFlow::StoredPicture { next_flow_y }
                if (next_flow_y - origin).abs() <= 0.5
        )
    }

    /// 완전한 저장 그림 행의 다음 쪽 하단이 이 본문 재시작과 같은지 조회한다.
    pub(super) fn has_pending_picture_group_reset(&self, origin: f64, dpi: f64) -> bool {
        self.data
            .deferred_next_page_stored_frames
            .iter()
            .any(|frame| {
                matches!(
                    frame.placement.flow,
                    crate::renderer::float_placement::ParagraphFloatFlow::StoredPictureGroup { .. }
                ) && (frame.placement.occupied_bottom - origin).abs() <= dpi / 7200.0
            })
    }

    pub(super) fn inline_flow_column(&self) -> LayoutRect {
        let layout = self
            .data
            .current_zone_layout
            .as_ref()
            .unwrap_or(&self.data.layout);
        let mut column = layout
            .column_areas
            .get(self.data.current_column as usize)
            .copied()
            .unwrap_or(layout.body_area);
        column.y += self.data.current_zone_y_offset;
        column.height = (column.height - self.data.current_zone_y_offset).max(0.0);
        column
    }

    pub(super) fn inline_flow_input(&self, start: f64, preceding: bool) -> InlineFlowInput<'_> {
        InlineFlowInput {
            column: self.inline_flow_column(),
            body: &self.data.layout.body_area,
            page_width: self.data.layout.page_width,
            page_height: self.data.layout.page_height,
            start,
            exclusions: preceding.then_some(&self.data.side_wrap_exclusions),
            visible_float_exclusions: preceding.then_some(&self.data.visible_float_exclusions),
            reflow_stored_text: false,
        }
    }

    /// 새 다단 쪽의 첫 host에만 절대 전폭 예약의 좌표계를 제공한다.
    pub(super) fn stored_body_wide_host_frame(&self) -> Option<(LayoutRect, f64)> {
        (self.data.current_items.is_empty()
            && self.data.current_column == 0
            && self.data.col_count > 1
            && self.data.current_start_height == 0.0
            && self.data.current_zone_y_offset == 0.0
            && !self.data.current_endnote_flow)
            .then_some((self.data.layout.body_area, self.data.layout.page_height))
    }

    /// 부분 수용/이월이면 기존 소유자를 유지한다. 전체 수용한 줄의 원점과 전진 끝을 공유한다.
    pub(super) fn commit_stored_body_wide_host(
        &mut self,
        para_index: usize,
        para: &crate::model::paragraph::Paragraph,
        plan: InlineFlowPlan,
    ) {
        match self.commit_stored_body_wide_host_with_storage(
            para_index,
            para,
            plan,
            &crate::storage::Unbounded,
        ) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_stored_body_wide_host_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_index: usize,
        para: &crate::model::paragraph::Paragraph,
        plan: InlineFlowPlan,
        storage: &S,
    ) -> Result<(), S::Error> {
        if self.data.current_column != 0
            || !matches!(self.data.current_items.first(),
                Some(PageItem::PartialParagraph { para_index: owner, start_line: 0, end_line })
                    if *owner == para_index && *end_line == para.line_segs.len())
            || plan.end > self.available_height()
        {
            return Ok(());
        }
        // PartialParagraph의 측정은 이미 앞 간격을 제외한 글줄 전진량이다.
        // 표 배치가 뒤 문단까지 수용했을 수 있으므로 그 소비 높이·좌표축을 되감지 않는다.
        storage.insert_map(&mut self.data.inline_flow_plans, para_index, plan)?;

        Ok(())
    }

    /// fit을 통과한 동일 plan을 배치 metadata와 높이에 함께 반영한다.
    pub(super) fn commit_inline_flow(&mut self, para_index: usize, plan: InlineFlowPlan) {
        match self.commit_inline_flow_with_storage(para_index, plan, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }

    pub(super) fn commit_inline_flow_with_storage<S: crate::storage::Storage>(
        &mut self,
        para_index: usize,
        plan: InlineFlowPlan,
        storage: &S,
    ) -> Result<(), S::Error> {
        for item in &plan.floating_shapes {
            if let Some(exclusion) = &item.exclusion {
                let exclusion = crate::storage::try_clone(exclusion, storage)?;
                storage.insert_tree_map(
                    &mut self.data.side_wrap_exclusions,
                    (para_index, item.control),
                    exclusion,
                )?;
            }
            storage.insert_map(
                &mut self.data.paragraph_float_placements,
                (para_index, item.control),
                item.placement,
            )?;
            storage.push(
                &mut self.data.current_items,
                PageItem::Shape {
                    para_index,
                    control_index: item.control,
                },
            )?;
        }
        let item = match plan.fragment {
            Some(fragment) => PageItem::PartialParagraph {
                para_index,
                start_line: fragment.first_row,
                end_line: fragment.first_row + plan.rows.len(),
            },
            None => PageItem::FullParagraph { para_index },
        };
        storage.push(&mut self.data.current_items, item)?;
        self.data.current_height = plan.end;
        self.data.inline_box_flow_bottom = self.data.inline_box_flow_bottom.max(plan.end);
        storage.insert_map(&mut self.data.inline_flow_plans, para_index, plan)?;
        self.data.vpos_ladder_dirty = true;

        Ok(())
    }

    /// Preserve host-only rows; the table item owns the object and flow advance.
    pub(super) fn record_square_host_flow(&mut self, para_index: usize, plan: InlineFlowPlan) {
        if let (Some(control), Some(mut exclusion)) =
            (plan.square_host_control, plan.square_host_exclusion.clone())
        {
            let column = self.inline_flow_column();
            let dx = crate::renderer::px_to_hwpunit(column.x, self.data.layout.dpi);
            let dy = crate::renderer::px_to_hwpunit(column.y + plan.start, self.data.layout.dpi);
            exclusion.horizontal.start += dx;
            exclusion.horizontal.end += dx;
            exclusion.vertical.start += dy;
            exclusion.vertical.end += dy;
            self.data
                .side_wrap_exclusions
                .insert((para_index, control), exclusion);
        }
        if let Some(placement) = plan.square_host_placement {
            if let Some(control) = plan.square_host_control {
                self.data
                    .paragraph_float_placements
                    .insert((para_index, control), placement);
            }
        }
        self.data.inline_flow_plans.insert(para_index, plan);
        self.data.vpos_ladder_dirty = true;
    }

    /// 다음 fit의 안전여백 면제를 한 번 소비한다. float 배제 영역 적용 전에 호출한다.
    pub(super) fn take_paragraph_safety_margin(
        &mut self,
        strict_after_empty_host_float: bool,
        prev_is_partial_table: bool,
        layout_drift_safety_px: f64,
    ) -> f64 {
        if strict_after_empty_host_float {
            // The preceding table established a hard painted-bottom flow floor, so the generic
            // tail-before-vpos-reset safety exemption must not leak across this boundary.
            self.data.skip_safety_margin_once = false;
        }
        if self.data.skip_safety_margin_once {
            self.data.skip_safety_margin_once = false;
            0.0
        } else if prev_is_partial_table {
            0.0
        } else if self.data.vpos_page_base_stored && self.data.vpos_page_base.is_some() {
            // [#2243] 현재 위치가 **저장** lineseg page-path 앵커로 스냅된 상태면
            // 누적 drift 가 정의상 없으므로 safety 마진을 면제한다 (#361 의
            // PartialTable 정밀 누적 면제와 동일 근거). 156631374: stored 정위치
            // 881.3 + fit 49.6 = 930.9 ≤ 933.6 인데 마진 4px 가 razor 를 기각해
            // 1쪽 문서가 2쪽으로 밀리던 회귀.
            0.0
        } else {
            layout_drift_safety_px
        }
    }

    /// 각주 보정 다음에 저장 꼬리 증거를 소비하고 순수 fit 계산으로 넘긴다.
    pub(super) fn take_paragraph_tail_overflow(
        &mut self,
        strict_after_empty_host_float: bool,
        fit_height: f64,
    ) -> f64 {
        // vpos-reset 직전 tail은 저장 line의 실제 bottom이 body 안에 있을 때만, 현재
        // flow가 그 bottom까지 닿는 정확한 차이를 1회 반영한다.
        if strict_after_empty_host_float {
            self.data.tail_saved_bounds_once = None;
            0.0
        } else {
            self.data
                .tail_saved_bounds_once
                .take()
                .and_then(|bounds| {
                    saved_tail_overflow_to_fit(
                        bounds,
                        self.data.current_height,
                        fit_height,
                        self.base_available_height(),
                        self.data.current_footnote_height,
                    )
                })
                .unwrap_or(0.0)
        }
    }
}

mod commands;
mod computed_float_line;
mod data;
mod empty_run;
mod endnote_paragraphs;
pub(super) mod finalize;
mod footnote_frames;
mod mixed_host_line;
mod notes;
mod paragraph_fragment;
mod picture_line_after_float;
mod stored_tac;
mod transition;
mod whole_float_successor;

pub(super) struct TypesetState {
    data: Revised<data::StateView>,
}

impl std::ops::Deref for TypesetState {
    type Target = data::StateView;
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl TypesetState {
    /// Store the live page separately from the immutable section prefix. Repeated
    /// checkpoints on the same revision copy each completed page to the prefix once.
    pub(super) fn checkpoint(&mut self, closed: usize, raw_prefix: &mut Vec<PageContent>) -> Self {
        raw_prefix.extend_from_slice(&self.data.pages[raw_prefix.len()..closed]);
        self.snapshot_tail(closed)
    }

    pub(super) fn snapshot_tail(&mut self, closed: usize) -> Self {
        let all = std::mem::take(&mut self.data.pages);
        let mut snapshot = self.data.value.clone();
        snapshot.pages.extend_from_slice(&all[closed..]);
        self.data.pages = all;
        Self {
            data: Revised::new(snapshot),
        }
    }

    pub(super) fn restore_checkpoint(&self, prefix: &[PageContent]) -> Self {
        let mut snapshot = self.data.value.clone();
        let mut pages = Vec::with_capacity(prefix.len() + snapshot.pages.len());
        pages.extend_from_slice(prefix);
        pages.append(&mut snapshot.pages);
        snapshot.pages = pages;
        Self {
            data: Revised::new(snapshot),
        }
    }

    /// 상태 내용의 세대. 같은 값이면 마지막 조회 이후 어떤 필드도 쓰지 않았다.
    pub(in crate::renderer::typeset) fn revision(&self) -> u64 {
        self.data.revision
    }
}

/// 쓰기 접근마다 프로세스 전역에서 새 세대를 받는 값.
///
/// 상태의 쓰기는 모두 `DerefMut`를 거치므로 세대가 같은 두 시점의 내용은 같다.
/// 복제본도 다음 쓰기에서 다른 세대를 받으므로 서로의 세대와 겹치지 않는다.
struct Revised<T> {
    value: T,
    revision: u64,
}

static NEXT_STATE_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_state_revision() -> u64 {
    NEXT_STATE_REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl<T> Revised<T> {
    fn new(value: T) -> Self {
        Self {
            value,
            revision: next_state_revision(),
        }
    }
}

impl<T> std::ops::Deref for Revised<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> std::ops::DerefMut for Revised<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.revision = next_state_revision();
        &mut self.value
    }
}
