//! 앞 문단에 고정된 표를 피해 둘째 줄이 다음 쪽으로 밀린 경우를 처리한다 (#11139).
//! 둘째 줄의 시작과 표의 바깥 아래끝이 일치하고 첫 쪽이 마지막 행의 글을 모두
//! 담으면, 다음 쪽에는 마지막 행의 남은 높이와 테두리만 이어진다.

use super::placement::ParagraphFragment;
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::VertAlign;
use crate::model::table::TablePageBreak;
use crate::renderer::float_placement::{
    is_para_topbottom_float, signed_hwpunit, ParagraphFloatFlow, ParagraphFloatPlacement,
};
use crate::renderer::hwpunit_to_px;
use crate::renderer::pagination::PageItem;
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::typeset::{para_has_non_whitespace_text, TypesetEngine, TypesetState};

pub(super) struct Split {
    key: (usize, usize),
    last: usize,
    opening: ParagraphFloatPlacement,
    opening_height: f64,
    remaining: f64,
    top: f64,
    bottom: f64,
    repeat_outer: bool,
    cut: Vec<usize>,
}

pub(super) fn plan(
    st: &TypesetState,
    para_idx: usize,
    paragraphs: &[Paragraph],
    fragment: &ParagraphFragment,
    styles: &ResolvedStyleSet,
    engine: &TypesetEngine,
) -> Option<Split> {
    let content = fragment.content_height?;
    let advance = fragment.height;
    let available = st.available_height();
    let remaining = st.current_height + advance - available;
    if remaining <= 0.0
        || remaining > fragment.last_line_spacing?
        || st.col_count != 1
        || !st.vpos_ladder_dirty
        || !st.page_band_flow_starts.contains_key(&para_idx)
        || st.current_footnote_height > 0.0
        || st.current_zone_y_offset != 0.0
        || st.current_bottom_fixed_exclusion > 0.0
    {
        return None;
    }

    // 앞 문단의 인라인 표는 이미 자기 줄을 배치했다. 그 줄과 같은 문단에
    // 고정된 자리차지 표 하나가 다음 인라인 줄 아래를 차지해야 한다.
    let [.., PageItem::Table {
        para_index: owner,
        control_index: inline,
    }, PageItem::Table {
        para_index,
        control_index,
    }] = st.current_items.as_slice()
    else {
        return None;
    };
    if *owner != *para_index || *para_index != para_idx.checked_sub(1)? {
        return None;
    }
    let host = paragraphs.get(*para_index)?;
    let next = paragraphs.get(para_idx)?;
    let [line] = host.line_segs.as_slice() else {
        return None;
    };
    let Control::Table(table) = host.controls.get(*control_index)? else {
        return None;
    };
    if host.controls.len() != 2
        || !matches!(host.controls.get(*inline), Some(Control::Table(t)) if t.common.treat_as_char)
        || !matches!(next.controls.as_slice(), [Control::Table(t)] if t.common.treat_as_char)
        || para_has_non_whitespace_text(host)
        || para_has_non_whitespace_text(next)
        || !is_para_topbottom_float(&table.common)
        || !table.common.flow_with_text
        || table.common.vert_align != VertAlign::Top
        || table.caption.is_some()
        || table.layout_page_break() != TablePageBreak::RowBreak
        || table.cell_spacing != 0
        || table.row_count < 2
    {
        return None;
    }

    let dpi = engine.dpi;
    let px = |value| hwpunit_to_px(value, dpi);
    let anchor_y = st.current_height - px(line.line_height.checked_add(line.line_spacing)?);
    let top = px(i32::from(table.outer_margin_top));
    let bottom = px(i32::from(table.outer_margin_bottom));
    let table_top = anchor_y + px(signed_hwpunit(table.common.vertical_offset)) + top;
    let end = table_top + px(i32::try_from(table.common.height).ok()?) + bottom;
    // 건너뛴 구간이 이 표의 바깥 상자와 같은 끝을 가리키는지 원본 단위로 확인한다.
    if top < 0.0
        || bottom < 0.0
        || st.current_height + content > table_top
        || (end - st.current_height - advance).abs() > px(1)
        || top + remaining + bottom >= st.base_available_height()
        || table.cells.iter().any(|cell| {
            cell.row_span != 1
                || cell.is_header
                || cell.paragraphs.iter().any(|p| {
                    p.controls
                        .iter()
                        .any(|c| !matches!(c, Control::ColumnDef(_)))
                })
        })
    {
        return None;
    }
    let rows = table.get_raw_row_heights();
    if rows.contains(&0)
        || rows.iter().copied().try_fold(0u32, u32::checked_add)? != table.common.height
    {
        return None;
    }
    let last = rows.len() - 1;
    let opening_height = px(i32::try_from(rows[last]).ok()?) - remaining;
    let pad = px(table
        .cells
        .iter()
        .filter(|c| usize::from(c.row) == last)
        .map(|c| c.effective_vertical_padding_hu(&table.padding))
        .max()?
        .max(0));
    if opening_height <= pad {
        return None;
    }

    // 컷 계산은 진행을 위해 첫 단위를 강제로 담기도 한다. 남은 내용과
    // 실제 점유 높이를 함께 확인해야 빈 테두리만 다음 쪽으로 넘길 수 있다.
    let layout = crate::renderer::layout::LayoutEngine::new(dpi);
    engine.prime_section_cell_context(&layout);
    layout.set_layout_profile(st.profile);
    layout.prime_column_layout_env(&st.layout);
    layout.set_render_normalization_overlay(std::sync::Arc::clone(&engine.render_normalization));
    let _geometry = layout.table_rows_scope(table);
    let _heights = layout.table_row_heights_scope(table, styles);
    let cut = layout.advance_row_cut(table, last, &[], opening_height - pad, styles);
    if !cut.fully_consumed
        || cut.hit_hard_break
        || cut.occupied_height() + pad > opening_height
        || !layout.row_cut_units_exhausted(table, last, &cut.end_cut, styles)
    {
        return None;
    }
    Some(Split {
        key: (*para_index, *control_index),
        last,
        opening: ParagraphFloatPlacement {
            flow: ParagraphFloatFlow::Exclusion,
            anchor_y,
            table_top,
            occupied_bottom: available,
            stored_host_origin: None,
            stored_successor_line_origin: None,
            table_left: None,
        },
        opening_height,
        remaining,
        top,
        bottom,
        repeat_outer: crate::renderer::float_placement::stored_empty_offset_rowbreak_fragment_repeats_outer_margin(
            st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout(),
            host,
            table,
        ),
        cut: cut.end_cut,
    })
}

impl Split {
    pub(super) fn open<S: crate::storage::Storage>(
        &mut self,
        st: &mut TypesetState,
        fragment: &mut ParagraphFragment,
        storage: &S,
    ) -> Result<(), S::Error> {
        // 첫 쪽의 이동량과 마지막 줄 간격에서 다음 쪽이 맡은 높이만 뺀다.
        fragment.height -= self.remaining;
        fragment.last_line_spacing = fragment.last_line_spacing.map(|h| h - self.remaining);
        st.remove_last_item();
        st.mark_pre_emitted_host(self.key.0);
        self.emit(st, false, storage)
    }

    pub(super) fn resume<S: crate::storage::Storage>(
        mut self,
        st: &mut TypesetState,
        storage: &S,
    ) -> Result<(), S::Error> {
        self.emit(st, true, storage)
    }

    fn emit<S: crate::storage::Storage>(
        &mut self,
        st: &mut TypesetState,
        continuation: bool,
        storage: &S,
    ) -> Result<(), S::Error> {
        let mut placement = self.opening;
        if continuation {
            placement.flow = ParagraphFloatFlow::NextLine;
            placement.anchor_y = 0.0;
            placement.table_top = self.top;
            // 배치에서 조각의 아래 여백을 별도로 더하는 경우에는 테두리 끝만
            // 넘긴다. 조판은 어느 경우나 여백까지 포함한 표 끝으로 전진한다.
            let frame_end = self.top + self.remaining + self.bottom;
            placement.occupied_bottom = if self.repeat_outer {
                self.top + self.remaining
            } else {
                frame_end
            };
            st.advance_flow_by(frame_end);
        }
        st.record_paragraph_float_placement_with_storage(self.key, placement, storage)?;
        st.append_item_with_storage(
            PageItem::PartialTable {
                para_index: self.key.0,
                control_index: self.key.1,
                start_row: if continuation { self.last } else { 0 },
                end_row: self.last + 1,
                is_continuation: continuation,
                start_cut: if continuation {
                    std::mem::take(&mut self.cut)
                } else {
                    Vec::new()
                },
                // 모든 글줄을 소진해도 행 테두리는 다음 쪽에 이어진다.
                // 행 안에서 잘린 자리를 저장 측에도 알려 표 높이를 보존한다.
                end_cut: if continuation {
                    Vec::new()
                } else {
                    crate::storage::try_clone(&self.cut, storage)?
                },
                is_block_split: false,
                start_cut_is_block: false,
                row_cursor_is_nested: false,
                end_row_height_override: (!continuation).then_some(self.opening_height),
                start_row_height_override: continuation.then_some(self.remaining),
                remaining_child_row: None,
                straddle_row_relief: Vec::new(),
                straddle_page_bands: Vec::new(),
                fragment_row_heights: None,
                fragment_block_frames: Vec::new(),
                nested_row_trims: None,
                end_row_owns_stored_frame: false,
            },
            storage,
        )
    }
}
