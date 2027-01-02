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
        // 표 조각 뒤 이어 쓴 글줄이 확정한 흐름 끝을 먼저 쓴다.
        // 확정 흐름이 없는 통째 배치는 원래 첫 줄의 저장 좌표와 대조한다.
        if let [.., PageItem::Table {
            para_index: owner,
            control_index,
        }, PageItem::PartialParagraph {
            para_index: tail,
            start_line,
            end_line,
        }] = column.items.as_slice()
        {
            let (Some(previous), Some(next), Some(host)) = (
                paragraphs.get(*owner),
                paragraphs.get(para_index),
                column.host_compositions.get(owner),
            ) else {
                return false;
            };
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
                        placement.split_host_prefix() == Some(*start_line)
                            && placement.split_host_anchor_in_prefix(previous, *control_index, host)
                    })
                || host.lines.len() != *end_line
            {
                return false;
            }
            // 마지막 표 조각과 뒷줄까지 수용한 뒤 확정한 값이다. 열 너비나
            // 셀 간격이 달라져도 이전 문서의 vpos로 현재 전진량을 취소하지 않는다.
            if let Some(&end) = column.stored_paragraph_flow_ends.get(owner) {
                return (end - column.used_height).abs() <= dpi / 7200.0
                    && end + spacing_before > page.layout.body_area.height;
            }
            return next.line_segs.first().is_some_and(|line| {
                let Some(source) = crate::renderer::float_placement::source_line_position(next, 0)
                else {
                    return false;
                };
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
    /// 앞 문단이 다음 쪽 첫머리로 넘긴 표·그림·도형이 방금 연 쪽을 차지했는가.
    ///
    /// 그 개체는 쪽 나누기 앞의 흐름이다. 한/글은 넘긴 개체를 다음 쪽에 혼자 두고, 쪽 나누기
    /// 문단은 그 뒤 쪽에서 시작한다 — 표가 본문보다 길든 짧든 같다(#8471 합성 실측,
    /// 한/글 2020 엔진 `samples/issue8471/`). 그림, 글상자, 사각형도 같다(한/글 2024 인쇄).
    ///
    /// 어울림 그림도 같다. 한/글 2020 Print(문서 #608): 10쪽 끝 문단의 그림은 11쪽에 혼자 있고
    /// 쪽 나누기 제목 「제2장」은 12쪽에서, 18쪽 그림 뒤 「제3장」은 20쪽에서 시작한다.
    /// 저장 줄이 쪽 나누기 문단을 그림과 같은 쪽에 둔 이월은 대상이 아니다.
    /// HWP3의 저장 쪽 경계를 옮긴 표시도 사용자의 쪽 나누기가 아니므로 그림 쪽에 이어진다
    /// (`hwp3-sample4.hwp` 26쪽: NASM 로고와 그 아래 제목이 한 쪽이다).
    pub(in crate::renderer::typeset) fn page_start_owns_carried_object_before(
        &self,
        paragraphs: &[Paragraph],
        para_index: usize,
    ) -> bool {
        use crate::model::shape::TextWrap;
        use crate::renderer::float_placement::ParagraphFloatFlow;
        use crate::renderer::typeset::DeferredStoredFrameKind;
        let user_break = paragraphs
            .get(para_index)
            .is_some_and(|para| !para.page_break_synthesized);
        // 어울림 그림은 옆에 글이 놓이므로 본문이 시작하는 높이를 내리지 않아도 쪽을 차지한다.
        let square_picture = |para: usize, control: usize| {
            matches!(
                paragraphs.get(para).and_then(|para| para.controls.get(control)),
                Some(Control::Picture(picture)) if picture.common.text_wrap == TextWrap::Square
            )
        };
        self.data.page_start_stored_frames.iter().any(|frame| {
            frame.para_index < para_index
                && match frame.kind {
                    DeferredStoredFrameKind::Table => true,
                    DeferredStoredFrameKind::Picture => {
                        user_break
                            && frame.following_body_para_index.is_none()
                            && (super::carried_frame_flow_bottom(&frame.placement) > 0.0
                                || (matches!(
                                    frame.placement.flow,
                                    ParagraphFloatFlow::StoredPicture { .. }
                                ) && square_picture(frame.para_index, frame.control_index)))
                    }
                    DeferredStoredFrameKind::AbsoluteShape => false,
                }
        })
    }
}
