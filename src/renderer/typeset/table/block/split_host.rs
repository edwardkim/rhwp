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

impl FormattedHostTail {
    pub(in crate::renderer::typeset::table) fn shares_anchor_column(
        &self,
        placement: Option<ParagraphFloatPlacement>,
    ) -> bool {
        self.anchor_in_prefix
            && placement.and_then(|p| p.split_host_prefix()) == Some(self.first_line)
    }

    /// 표를 이월하기 직전과 마지막 조각 뒤에서 같은 줄 상자와 전진량을 쓴다.
    /// 앞 단은 들어가는 글줄만 수용하고, 빈 단에서는 너무 큰 한 줄도 한 번만 낸다.
    pub(in crate::renderer::typeset::table) fn emit_fitting_lines(
        &mut self,
        st: &mut TypesetState,
        owner: usize,
        para: &crate::model::paragraph::Paragraph,
        dpi: f64,
        split: bool,
    ) -> bool {
        let fmt = &self.paragraph;
        let start = self.next_line;
        let mut end = fmt.line_count();
        if split {
            let mut top = st.current_height;
            for line in start..end {
                if top + fmt.line_heights[line] > st.available_height() {
                    end = line;
                    break;
                }
                top += fmt.line_advance(line);
            }
            if end == start && st.current_items.is_empty() && start < fmt.line_count() {
                end += 1;
            }
        } else if st.current_height + fmt.line_content_height(start..end, 0.0)
            > st.available_height()
            && !st.current_items.is_empty()
        {
            return false;
        }
        if end == start {
            return false;
        }
        st.record_host_text_fragment(owner, start..end, para, fmt, dpi);
        st.append_item(PageItem::PartialParagraph {
            para_index: owner,
            start_line: start,
            end_line: end,
        });
        st.advance_flow_by(fmt.line_advances_sum(start..end));
        self.next_line = end;
        true
    }
}

impl TypesetEngine {
    /// 저장 글줄이 문단 중간에서 다음 쪽 위로 되감기고, 표는 마지막 줄 아래에 매달린 호스트.
    ///
    /// 한/글은 앞 줄을 앞 쪽에 남기고 되감긴 줄부터 다음 쪽에 이으며, 표를 그 쪽의 앵커 줄
    /// 위 + 세로 오프셋에 둔다. 조판 커서로 센 쪽 나눔이 저장 되감김과 같은 줄일 때만 쓴다.
    pub(super) fn rewound_stored_host_plan(
        &self,
        st: &TypesetState,
        input: BlockTableInput<'_>,
        para_start: f64,
        table_height: f64,
    ) -> Option<ParagraphFloatPlacement> {
        let (para, table, fmt) = (input.para, input.table, input.fmt);
        let lines = para.line_segs.as_slice();
        let last = lines.last()?;
        let px = |value: i32| crate::renderer::typeset::hwpunit_to_px(value, self.dpi);
        let offset = crate::renderer::float_placement::signed_hwpunit(table.common.vertical_offset);
        if st.profile.session_edited()
            || lines.len() != fmt.line_count()
            || lines
                .iter()
                .any(crate::renderer::typeset::is_synthetic_line_seg)
            || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            || table.common.vert_align != crate::model::shape::VertAlign::Top
            || offset < last.line_height
            || !para
                .control_utf16_positions()
                .get(input.ctrl_idx)
                .is_some_and(|position| *position >= last.text_start)
        {
            return None;
        }
        let mut rewinds = (1..lines.len())
            .filter(|&index| lines[index].vertical_pos < lines[index - 1].vertical_pos);
        let rewind = rewinds.next()?;
        if rewinds.next().is_some() || lines[rewind].vertical_pos != 0 {
            return None;
        }
        let origin = para_start + fmt.spacing_before;
        let bottom = |line: usize| origin + fmt.line_advances_sum(0..line) + fmt.line_heights[line];
        let outer_top = px(i32::from(table.outer_margin_top));
        let below_anchor =
            px(offset) + outer_top + table_height + px(i32::from(table.outer_margin_bottom));
        let count = fmt.line_count();
        if bottom(rewind - 1) > st.available_height()
            || bottom(rewind) <= st.available_height()
            || fmt.line_advances_sum(rewind..count - 1) + below_anchor > st.base_available_height()
        {
            return None;
        }
        let anchor_top = origin + fmt.line_advances_sum(0..count - 1);
        Some(ParagraphFloatPlacement {
            flow: crate::renderer::float_placement::ParagraphFloatFlow::SplitHost {
                prefix_lines: count,
            },
            anchor_y: origin + fmt.line_advances_sum(0..count),
            stored_host_origin: Some(origin),
            stored_successor_line_origin: None,
            table_left: None,
            table_top: anchor_top + px(offset) + outer_top,
            occupied_bottom: anchor_top + below_anchor,
        })
    }

    pub(super) fn place_computed_split_host(
        &self,
        st: &mut TypesetState,
        input: BlockTableInput<'_>,
        mut placement: ParagraphFloatPlacement,
        available: f64,
    ) -> Option<SplitHostHandoff> {
        let prefix = placement.split_host_prefix()?;
        let fmt = input.fmt;
        input.mt.filter(|table| !table.row_heights.is_empty())?;
        // 여러 개체의 공동 호스트는 전체 개체 순서의 기존 소유자가 처리한다.
        // 단일 개체 계획이 중간 표 뒤에서 호스트 꼬리를 먼저 소비하지 않는다.
        if !input.is_first_placed || !input.is_last_placed || prefix > fmt.line_count() {
            return None;
        }
        let table_distance = placement.table_top - placement.anchor_y;
        let mut table_extent = placement.occupied_bottom - placement.anchor_y;
        // 저장 줄 계획은 재조판 구성을 갖지 않는다. 제어문자가 든 줄부터 표 뒤에 놓이므로
        // 앞 글줄에 앵커가 남지 않는다. 모든 글줄이 표 앞에 있으면 앵커 줄이 표와 같은 쪽에
        // 있어 거리를 그대로 쓴다.
        let anchored_prefix = prefix != fmt.line_count()
            && fmt.host_composition.as_deref().is_some_and(|host| {
                placement.split_host_anchor_in_prefix(input.para, input.ctrl_idx, host)
            });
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
        if prefix != fmt.line_count() && fmt.host_composition.is_none() {
            // 저장 줄 계획은 앞 글줄·표·뒤 글줄이 모두 드는 쪽에서만 만든다. 표로 넘어간
            // 제어문자의 크기가 앞 줄 높이에 남아 있어도 표는 저장된 자리에서 시작한다.
            st.align_flow_to(placement.anchor_y);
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
        if owns_whole_object || placement.occupied_bottom + suffix_fit <= current_available {
            // 분할 경로에서는 실제로 수용된 조각만 해당 단의 점유를 기록한다.
            st.record_paragraph_float_placement((input.para_idx, input.ctrl_idx), placement);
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
            if anchored_prefix {
                // 표와 뒤 글줄이 한 단에 들어가도 분할 배치와 같은 문단 끝을 넘긴다.
                st.record_stored_paragraph_flow_end(input.para_idx, st.current_height);
            }
            Some(SplitHostHandoff::Placed)
        } else {
            Some(SplitHostHandoff::Fragment {
                placement,
                tail: Box::new(FormattedHostTail {
                    anchor_in_prefix: anchored_prefix,
                    opening_row_height: None,
                    first_line: prefix,
                    next_line: prefix,
                    paragraph: fmt.clone(),
                }),
                available: current_available,
            })
        }
    }
}
