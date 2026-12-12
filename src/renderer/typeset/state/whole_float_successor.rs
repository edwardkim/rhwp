//! 앞 단의 자리차지 표 뒤에서 수용한 문단 간격을 출력에도 전달한다.

use super::TypesetState;
use crate::model::{control::Control, paragraph::Paragraph, table::TablePageBreak};
use crate::renderer::pagination::PageItem;
use crate::renderer::{float_placement::is_para_topbottom_float, hwpunit_to_px};

impl TypesetState {
    pub(in crate::renderer::typeset) fn starts_after_float_with_reserved_spacing(
        &self,
        paragraphs: &[Paragraph],
        para_index: usize,
        spacing_before: f64,
        dpi: f64,
    ) -> bool {
        if !self.data.current_items.is_empty()
            || self.data.current_height != self.data.current_start_height
            || self.data.current_start_height != 0.0
            || self.data.current_endnote_flow
        {
            return false;
        }
        let Some((page, column)) = self
            .data
            .pages
            .iter()
            .rev()
            .find_map(|page| page.column_contents.last().map(|column| (page, column)))
        else {
            return false;
        };
        if page.section_index != self.data.section_index {
            return false;
        }
        // 표의 앵커 줄과 표 뒤 글줄까지 앞 단에서 마친 재조판 호스트다.
        // 다음 문단의 원래 첫 줄이 그 단의 실제 전진 끝 + 앞 간격에 있고
        // 본문 밖이면 새 단으로 이월된 줄이다. 줄 보충으로 다시 쌓은 vpos에는
        // 표의 점유가 빠져 있으므로 원본 사다리에서만 이 경계를 확인한다.
        if let [.., PageItem::Table {
            para_index: owner,
            control_index,
        }, PageItem::PartialParagraph {
            para_index: tail,
            start_line,
            end_line,
        }] = column.items.as_slice()
        {
            let next = &paragraphs[para_index];
            if owner != tail
                || owner.checked_add(1) != Some(para_index)
                || self.data.current_column != 0
                || self.data.profile.session_edited()
                || next.column_type != crate::model::paragraph::ColumnBreakType::None
                || next.stored_text_partition_is_dirty()
                || next.cell_format_vpos_dirty
                || spacing_before <= 0.0
                || !column
                    .paragraph_float_placements
                    .get(&(*owner, *control_index))
                    .is_some_and(|placement| {
                        placement.split_host_anchor_in_prefix()
                            && placement.split_host_prefix() == Some(*start_line)
                    })
                || column
                    .host_compositions
                    .get(owner)
                    .is_none_or(|host| host.lines.len() != *end_line)
            {
                return false;
            }
            return next.line_segs.first().is_some_and(|line| {
                let source = next
                    .source_line_seg_vertical_pos
                    .as_ref()
                    .and_then(|positions| positions.first().copied())
                    .unwrap_or(line.vertical_pos);
                let y = hwpunit_to_px(source, dpi);
                !crate::renderer::typeset::is_synthetic_line_seg(line)
                    && y > page.layout.body_area.height
                    && (y - column.used_height - spacing_before).abs() <= dpi / 7200.0
            });
        }
        // 실제로 앞 단이 소유한 통째 표를 확인한다. 좌표가 크다는 이유만으로
        // 일반 저장 줄이나 이어받기 조각의 앞 간격 계약을 바꾸지 않는다.
        let Some(PageItem::Table {
            para_index: owner,
            control_index,
        }) = column.items.last()
        else {
            return false;
        };
        if owner.checked_add(1) != Some(para_index) {
            return false;
        }
        let Some(Control::Table(table)) = paragraphs
            .get(*owner)
            .and_then(|host| host.controls.get(*control_index))
        else {
            return false;
        };
        table.layout_page_break() == TablePageBreak::None
            && !table.common.flow_with_text
            && is_para_topbottom_float(&table.common)
            && column
                .paragraph_float_placements
                .get(&(*owner, *control_index))
                .is_some_and(|placement| placement.occupied_bottom > page.layout.body_area.height)
            && paragraphs[para_index]
                .line_segs
                .first()
                .is_some_and(|line| {
                    !crate::renderer::typeset::is_synthetic_line_seg(line)
                        && hwpunit_to_px(line.vertical_pos, dpi) > page.layout.body_area.height
                })
    }
}

impl TypesetState {
    /// 앞 문단이 다음 쪽 첫머리로 넘긴 나누지 않는 표가 방금 연 쪽을 차지했는가.
    ///
    /// 그 표는 쪽 나누기 앞의 흐름이다. 한/글은 넘긴 표를 다음 쪽에 혼자 두고, 쪽 나누기
    /// 문단은 그 뒤 쪽에서 시작한다 — 표가 본문보다 길든 짧든 같다(#8471 합성 실측,
    /// 한/글 2020 엔진 `samples/issue8471/`).
    pub(in crate::renderer::typeset) fn page_start_owns_deferred_table_before(
        &self,
        para_index: usize,
    ) -> bool {
        self.data.page_start_stored_frames.iter().any(|frame| {
            matches!(
                frame.kind,
                crate::renderer::typeset::DeferredStoredFrameKind::Table
            ) && frame.para_index < para_index
        })
    }
}
