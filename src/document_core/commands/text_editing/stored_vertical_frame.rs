//! 텍스트 편집이 원본 줄의 수직 프레임을 실제로 바꿨는지 확인한다.

use crate::model::control::Control;
use crate::model::paragraph::{ColumnBreakType, LineSeg, Paragraph};
use crate::model::shape::VertAlign;
use crate::renderer::composer::paragraph_flow_end;
use crate::renderer::float_placement::{
    is_para_topbottom_float, para_relative_float_table_host, stored_float_box_end,
    stored_float_successor_origin_at_flow_end,
};
use crate::renderer::pagination::{PageContent, PageItem};
use crate::renderer::style_resolver::ResolvedStyleSet;

#[derive(PartialEq, Eq)]
pub(super) struct StoredVerticalFrame {
    lines: Vec<(i32, i32, i32)>,
    controls: usize,
    empty: bool,
    whitespace_only: bool,
}

/// 직전 쪽에서 시작한 표를 끝까지 수용한 뒤, 실제 같은 단에 이어진 저장 원점.
/// 표가 다시 배치되기 전에 캡처해 본문 재조판의 시작에 전달한다.
pub(super) fn terminal_float_successor_origin(
    paragraphs: &[Paragraph],
    successor_index: usize,
    pages: &[PageContent],
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let host_index = successor_index.checked_sub(1)?;
    let host = paragraphs.get(host_index)?;
    let successor = paragraphs.get(successor_index)?;
    if !para_relative_float_table_host(host)
        || host.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
    {
        return None;
    }
    pages.iter().find_map(|page| {
        let [column] = page.column_contents.as_slice() else {
            return None;
        };
        if column.zone_layout.is_some() || column.start_height != 0.0 || column.endnote_flow {
            return None;
        }
        let end = *column.stored_paragraph_flow_ends.get(&host_index)?;
        let consecutive = column.items.windows(2).any(|items| {
            let [PageItem::PartialTable {
                para_index,
                control_index,
                end_row,
                end_cut,
                is_continuation: true,
                ..
            }, next] = items
            else {
                return false;
            };
            *para_index == host_index
                && end_cut.is_empty()
                && matches!(host.controls.get(*control_index), Some(Control::Table(table))
                    if usize::from(table.row_count) == *end_row
                        && is_para_topbottom_float(&table.common)
                        && table.common.flow_with_text)
                && matches!(next,
                    PageItem::FullParagraph { para_index }
                    | PageItem::PartialParagraph { para_index, start_line: 0, .. }
                    if *para_index == successor_index)
        });
        consecutive
            .then(|| stored_float_successor_origin_at_flow_end(successor, styles, end, dpi))?
    })
}

/// 같은 단의 본문 뒤에서 시작해 내용 중간에서 끝난 표의 원래 호스트 위치.
#[derive(Clone, Copy)]
pub(super) struct FollowingSplitFloat {
    pub(super) control_index: usize,
    pub(super) source_origin: i32,
    pub(super) tail_origin: i32,
}

pub(super) fn following_split_float_origin(
    paragraphs: &[Paragraph],
    preceding_index: usize,
    pages: &[PageContent],
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<FollowingSplitFloat> {
    let host_index = preceding_index.checked_add(1)?;
    let host = paragraphs.get(host_index)?;
    if !para_relative_float_table_host(host) || StoredVerticalFrame::capture(host).is_none() {
        return None;
    }
    let origin = host.line_segs.first()?.vertical_pos;
    let tail_origin =
        terminal_float_successor_origin(paragraphs, host_index + 1, pages, styles, dpi)?;
    pages.iter().find_map(|page| {
        let [column] = page.column_contents.as_slice() else {
            return None;
        };
        if !page.footnotes.is_empty()
            || column.zone_layout.is_some()
            || column.start_height != 0.0
            || column.endnote_flow
        {
            return None;
        }
        column.items.windows(2).find_map(|items| {
            let [PageItem::FullParagraph {
                para_index: preceding,
            }, PageItem::PartialTable {
                para_index,
                control_index,
                is_continuation: false,
                end_cut,
                is_block_split: false,
                row_cursor_is_nested: false,
                ..
            }] = items
            else {
                return None;
            };
            (*preceding == preceding_index
                && *para_index == host_index
                && !end_cut.is_empty()
                && matches!(host.controls.get(*control_index), Some(Control::Table(table))
                    if is_para_topbottom_float(&table.common) && table.common.flow_with_text))
            .then_some(FollowingSplitFloat {
                control_index: *control_index,
                source_origin: origin,
                tail_origin,
            })
        })
    })
}

/// 끝 조각이 소비한 단 상대 좌표로 그 뒤 저장 줄의 동일 쪽 이동량을 계산한다.
pub(super) fn recut_float_tail_shift(
    paragraphs: &[Paragraph],
    host_index: usize,
    source: FollowingSplitFloat,
    pages: &[PageContent],
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let successor_index = host_index + 1;
    let next = paragraphs.get(successor_index)?;
    if next.line_segs.first()?.vertical_pos != source.tail_origin {
        return None;
    }
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)?
        .spacing_before;
    pages.iter().find_map(|page| {
        let [column] = page.column_contents.as_slice() else {
            return None;
        };
        let consecutive = column.items.windows(2).any(|items| matches!(items,
            [PageItem::PartialTable { para_index, control_index, is_continuation: true, end_cut, .. },
             PageItem::FullParagraph { para_index: successor }]
            if *para_index == host_index && *control_index == source.control_index
                && end_cut.is_empty() && *successor == successor_index));
        if !consecutive {
            return None;
        }
        let end = *column.stored_paragraph_flow_ends.get(&host_index)?;
        let origin = ((end + before) * 7200.0 / dpi).round() as i32;
        source.tail_origin.checked_sub(origin).filter(|delta| *delta > 0)
    })
}

/// 지우기에 포함된 마지막 문단이 새 쪽의 첫 줄을 전부 점유했고 바로 뒤 표 호스트가
/// 그 끝에서 시작하면, 병합이 앞 쪽에 남은 뒤 새 쪽에서 걷어낼 높이를 돌려준다.
pub(super) fn deleted_page_prefix(
    previous: &Paragraph,
    last: &Paragraph,
    next: &Paragraph,
) -> Option<i32> {
    let [line] = last.line_segs.as_slice() else {
        return None;
    };
    let end = paragraph_flow_end(last)?;
    (line.vertical_pos == 0
        && end > 0
        && last.controls.is_empty()
        && last.column_type == ColumnBreakType::None
        && next.column_type == ColumnBreakType::None
        && paragraph_flow_end(previous).is_some_and(|previous_end| previous_end > 0)
        && StoredVerticalFrame::capture(last).is_some()
        && StoredVerticalFrame::capture(next).is_some()
        && next.line_segs.first()?.vertical_pos == end
        && crate::renderer::float_placement::para_relative_float_table_host(next))
    .then_some(end)
}

/// 첫 문단을 당긴 만큼 같은 저장 쪽의 줄도 당긴다. 원본의 다음 저장 리셋이나
/// 명시적인 단·쪽 나눔부터는 다른 좌표계이므로 이동을 끝낸다.
pub(super) fn remove_stored_page_prefix(paragraphs: &mut [Paragraph], height: i32) {
    let mut previous_end = None;
    for paragraph in paragraphs {
        let Some(first) = paragraph.line_segs.first() else {
            break;
        };
        if paragraph.column_type != ColumnBreakType::None
            || first.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || first.vertical_pos < height
            || previous_end.is_some_and(|end| first.vertical_pos < end)
        {
            break;
        }
        previous_end = paragraph_flow_end(paragraph);
        let mut previous_origin = None;
        let mut source_origins = paragraph.source_line_seg_vertical_pos.as_deref_mut();
        for (index, line) in paragraph.line_segs.iter_mut().enumerate() {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.vertical_pos < height
                || previous_origin.is_some_and(|origin| line.vertical_pos < origin)
            {
                return;
            }
            previous_origin = Some(line.vertical_pos);
            // HWPX 저장에 사용하는 원본 쪽 상대 좌표도 현재 줄과 함께 옮긴다.
            if let Some(origin) = source_origins
                .as_deref_mut()
                .and_then(|origins| origins.get_mut(index))
            {
                if *origin < height {
                    return;
                }
                *origin -= height;
            }
            if index == 0 {
                paragraph.layout_stored_first_origin = paragraph
                    .layout_stored_first_origin
                    .and_then(|origin| origin.checked_sub(height));
            }
            line.vertical_pos -= height;
        }
    }
}

/// 원본 쪽의 마지막 완전한 표 뒤에서 끊긴 본문 한 줄. 표가 소비한 높이와
/// 실제 단의 본문 높이가 원본 저장 경계를 뒷받침할 때만 편집 뒤 다시 판정한다.
pub(super) struct StoredFloatPageBreak {
    previous_table_end: i32,
    body_height: i32,
    source_line_advance: i32,
}

impl StoredFloatPageBreak {
    pub(super) fn capture(
        paragraphs: &[Paragraph],
        host_index: usize,
        pages: &[PageContent],
        styles: &ResolvedStyleSet,
        dpi: f64,
    ) -> Option<Self> {
        let host = paragraphs.get(host_index)?;
        let text = paragraphs.get(host_index + 1)?;
        let next = paragraphs.get(host_index + 2)?;
        let [Control::Table(table)] = host.controls.as_slice() else {
            return None;
        };
        let [line] = text.line_segs.as_slice() else {
            return None;
        };
        let source_line_advance = paragraph_flow_end(text)?;
        let style = styles.para_styles.get(text.para_shape_id as usize)?;
        let host_style = styles.para_styles.get(host.para_shape_id as usize)?;
        if !para_relative_float_table_host(host)
            || !table.common.flow_with_text
            || table.common.vert_align != VertAlign::Top
            || table.caption.is_some()
            || text.text.trim().is_empty()
            || !text.controls.is_empty()
            || text.column_type != ColumnBreakType::None
            || style.keep_with_next
            || style.page_break_before
            || style.spacing_before != 0.0
            || host_style.spacing_after != 0.0
            || line.vertical_pos != 0
            || source_line_advance <= 0
            || StoredVerticalFrame::capture(text).is_none()
            || StoredVerticalFrame::capture(next).is_none()
            || next.column_type != ColumnBreakType::None
            || next.line_segs.first()?.vertical_pos != source_line_advance
            || next
                .source_line_seg_vertical_pos
                .as_ref()
                .and_then(|origins| origins.first())
                .is_some_and(|&origin| origin != source_line_advance)
        {
            return None;
        }

        let saved_end = stored_float_box_end(host, table)?;
        let (used_height, body_height) = pages.iter().find_map(|page| {
            let [column] = page.column_contents.as_slice() else {
                return None;
            };
            if page.footnotes.is_empty()
                && column.zone_layout.is_none()
                && !column.endnote_flow
                && matches!(column.items.last(), Some(PageItem::Table { para_index, control_index: 0 }) if *para_index == host_index)
            {
                let to_hu = |px: f64| (px * 7200.0 / dpi).round() as i32;
                return Some((to_hu(column.used_height), to_hu(page.layout.physical_body_height())));
            }
            None
        })?;
        (saved_end == used_height && saved_end.checked_add(source_line_advance)? > body_height)
            .then_some(Self {
                previous_table_end: saved_end,
                body_height,
                source_line_advance,
            })
    }

    pub(super) fn reflow(self, paragraphs: &mut [Paragraph]) -> Option<()> {
        let [host, text, remaining @ ..] = paragraphs else {
            return None;
        };
        let [Control::Table(table)] = host.controls.as_slice() else {
            return None;
        };
        let first_remaining = remaining.first()?;
        let end = stored_float_box_end(host, table)?;
        if end >= self.previous_table_end
            || end.checked_add(self.source_line_advance)? > self.body_height
            || text.line_segs.first()?.vertical_pos != 0
            || first_remaining.line_segs.first()?.vertical_pos != self.source_line_advance
        {
            return None;
        }

        text.line_segs[0].vertical_pos = end;
        if let Some([origin]) = text.source_line_seg_vertical_pos.as_deref_mut() {
            *origin = end;
        }
        text.layout_stored_first_origin = text.layout_stored_first_origin.map(|_| end);
        remove_stored_page_prefix(remaining, self.source_line_advance);
        Some(())
    }
}

impl StoredVerticalFrame {
    /// 생성 줄이나 무효화한 원본은 보존 근거가 아니다.
    pub(super) fn capture(paragraph: &Paragraph) -> Option<Self> {
        if paragraph.line_segs.is_empty()
            || paragraph.stored_text_partition_is_dirty()
            || paragraph.cell_format_vpos_dirty
            || paragraph.line_segs.iter().any(|line| {
                line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                    || line.vertical_pos < 0
                    || line.line_height <= 0
                    || line.line_spacing < 0
            })
        {
            return None;
        }
        Some(Self {
            lines: paragraph
                .line_segs
                .iter()
                .map(|line| (line.vertical_pos, line.line_height, line.line_spacing))
                .collect(),
            controls: paragraph.controls.len(),
            empty: paragraph.text.is_empty(),
            whitespace_only: paragraph.text.trim().is_empty(),
        })
    }

    /// 문자 시작점은 달라도 같은 수직 줄 상자·소유는 저장 컷을 바꾸지 않는다.
    pub(super) fn matches(&self, paragraph: &Paragraph) -> bool {
        Self::capture(paragraph).as_ref() == Some(self)
    }
}
