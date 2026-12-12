//! 현재 줄 범위의 앞부분·표·뒷부분을 통째 수용과 행 분할에 함께 전달한다.

use super::BlockTableInput;
use crate::renderer::{
    float_placement::ParagraphFloatPlacement,
    typeset::{paragraph::metrics::FormattedHostTail, PageItem, TypesetEngine, TypesetState},
};

pub(super) enum SplitHostHandoff {
    Placed,
    Fragment {
        placement: ParagraphFloatPlacement,
        tail: Box<FormattedHostTail>,
        available: f64,
    },
}

impl TypesetEngine {
    pub(super) fn place_computed_split_host(
        &self,
        st: &mut TypesetState,
        input: BlockTableInput<'_>,
        mut placement: ParagraphFloatPlacement,
        available: f64,
    ) -> Option<SplitHostHandoff> {
        let prefix = placement.split_host_prefix()?;
        let fmt = input.fmt;
        fmt.host_composition.as_ref()?;
        input.mt.filter(|table| !table.row_heights.is_empty())?;
        // 여러 개체의 공동 호스트는 전체 개체 순서의 기존 소유자가 처리한다.
        // 단일 개체 계획이 중간 표 뒤에서 호스트 꼬리를 먼저 소비하지 않는다.
        if !input.is_first_placed || !input.is_last_placed || prefix >= fmt.line_count() {
            return None;
        }
        let table_distance = placement.table_top - placement.anchor_y;
        let mut table_extent = placement.occupied_bottom - placement.anchor_y;
        let anchored_prefix = placement.split_host_anchor_in_prefix();
        let fresh_distance = if anchored_prefix {
            // 표가 앵커 줄과 같은 단에 있으면 뒤 줄 기준 거리가 음수일 수 있다.
            // 앵커 줄이 앞 단에 남으면 그 거리는 소진되고 위 바깥 여백에서 시작한다.
            crate::renderer::typeset::hwpunit_to_px(
                i32::from(input.table.outer_margin_top),
                self.dpi,
            )
        } else {
            table_distance
        };
        let fresh_extent = fresh_distance + (placement.occupied_bottom - placement.table_top);
        // 앞줄 0개는 아무 글줄도 방출하지 않았다. 이 문단을 pre-emitted로
        // 표시하면 표 뒤의 같은 호스트까지 이미 그렸다고 오인해 누락한다.
        if prefix > 0 && !st.pre_emitted_host_paras.contains(&input.para_idx) {
            let mut column_prefix_height = 0.0;
            let mut column_prefix_content: f64 = 0.0;
            st.finish_deferred_host_line();
            for line in 0..prefix {
                let before = if line == 0 { fmt.spacing_before } else { 0.0 };
                let required = before + fmt.line_heights[line];
                if st.current_height + required > st.available_height()
                    && !st.current_items.is_empty()
                {
                    st.advance_column_or_new_page();
                    column_prefix_height = 0.0;
                    column_prefix_content = 0.0;
                }
                st.record_host_text_fragment(
                    input.para_idx,
                    line..line + 1,
                    input.para,
                    fmt,
                    self.dpi,
                );
                st.append_item(PageItem::PartialParagraph {
                    para_index: input.para_idx,
                    start_line: line,
                    end_line: line + 1,
                });
                column_prefix_content = column_prefix_content.max(column_prefix_height + required);
                let advance = before + fmt.line_advance(line);
                column_prefix_height += advance;
                st.advance_flow_by(advance);
            }
            st.record_pre_emitted_host_height(
                input.para_idx,
                column_prefix_height,
                column_prefix_content,
            );
            st.mark_pre_emitted_host(input.para_idx);
        }
        placement.anchor_y = st.current_height;
        placement.table_top = st.current_height + table_distance;
        placement.occupied_bottom = st.current_height + table_extent;
        // prefix가 다른 단에 남을 수 있다. 이전 문단 원점은 suffix 원점이 아니다.
        placement.stored_host_origin = None;
        placement.stored_successor_line_origin = None;
        let suffix_fit = fmt.line_content_height(prefix..fmt.line_count(), 0.0);
        // 앞 단에서 이미 소비한 앵커 줄은 표 전체나 뒤 글줄과 묶이지 않는다.
        // 분할 가능한 표는 첫 행의 실제 수용 여부를 행 예산에서 결정한다.
        let scan_before_deferral = anchored_prefix
            && input.table.common.flow_with_text
            && input.table.layout_page_break() != crate::model::table::TablePageBreak::None;
        let group_height = fresh_extent + suffix_fit;
        // 쪽 제한을 끈 NONE 표 등은 본체의 통째 배치 소유자가 우선한다.
        // TopAndBottom의 뒤 글줄 흐름과 쪽 영역 제한을 같은 조건으로 취급하지 않는다.
        let owns_whole_object = super::unrestricted_float::owns_whole_object(
            input,
            available - placement.anchor_y,
            st.base_available_height(),
        );
        let mut current_available = available.min(st.available_height());
        if !owns_whole_object
            && !scan_before_deferral
            && placement.occupied_bottom + suffix_fit > current_available
            && group_height <= st.base_available_height()
            && !st.current_items.is_empty()
        {
            st.advance_column_or_new_page();
            let footnotes = st.projected_footnote_height(
                input.ft.table_footnote_height,
                input.ft.table_footnote_count,
            );
            current_available = (st.base_available_height() - footnotes - st.current_zone_y_offset)
                .max(0.0)
                .min(st.available_height());
            placement.anchor_y = st.current_height;
            placement.table_top = st.current_height + fresh_distance;
            table_extent = fresh_extent;
            placement.occupied_bottom = st.current_height + table_extent;
        }
        st.record_paragraph_float_placement((input.para_idx, input.ctrl_idx), placement);
        if owns_whole_object || placement.occupied_bottom + suffix_fit <= current_available {
            self.place_table_with_text(
                st,
                input.para_idx,
                input.ctrl_idx,
                input.para,
                input.table,
                fmt,
                input.para_start_height,
                table_extent,
                input.is_first_placed,
                input.is_last_placed,
                input.ft.strict_following_plain_text_fit,
                input.styles,
            );
            Some(SplitHostHandoff::Placed)
        } else {
            Some(SplitHostHandoff::Fragment {
                placement,
                tail: Box::new(FormattedHostTail {
                    opening_row_height: None,
                    first_line: prefix,
                    paragraph: fmt.clone(),
                }),
                available: current_available,
            })
        }
    }
}
