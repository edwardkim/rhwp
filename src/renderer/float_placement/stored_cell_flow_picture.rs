//! 저장 셀 흐름의 그림 원점과 물리 점유 끝을 측정·정렬·배치에 공유한다.

use crate::model::{
    control::Control,
    image::Picture,
    paragraph::{ColumnBreakType, LineSeg, Paragraph},
    shape::{CaptionDirection, SizeCriterion, TextWrap, VertAlign, VertRelTo},
    table::{Cell, Table},
};

pub(crate) struct StoredCellFlowPictureFrame {
    pub top_hu: i32,
    pub bottom_hu: i32,
    /// 다음 문단의 첫 저장 줄이 이 그림 바닥에서 시작한다(뒤 문단이 띠를 닫는다).
    pub closed_by_next_line: bool,
    leading_top_caption: bool,
}

pub(crate) struct StoredCellFlowPictureExtent {
    pub content_end_hu: i32,
    pub leading_top_caption: bool,
}

/// 앞 내용 또는 다음 저장 글줄이 닫는 실제 셀 그림은 같은 흐름 원점을 쓴다.
/// 그림이 밀어낸 빈 앵커, 재조판 줄과 저장 리셋은 이 계약의 근거가 아니다.
pub(crate) fn stored_cell_flow_picture_frame(
    paragraphs: &[Paragraph],
    index: usize,
    picture: &Picture,
    stored_layout: bool,
) -> Option<StoredCellFlowPictureFrame> {
    let para = paragraphs.get(index)?;
    let common = &picture.common;
    if !stored_layout
        || common.treat_as_char
        || !common.flow_with_text
        || !matches!(common.text_wrap, TextWrap::TopAndBottom)
        || !matches!(common.vert_rel_to, VertRelTo::Para)
        || para.line_segs.len() != 1
        || !crate::renderer::cell_vpos_ladder_is_intact(paragraphs)
        || paragraphs.iter().any(|p| {
            p.stored_text_partition_is_dirty()
                || p.cell_format_vpos_dirty
                || p.line_segs.is_empty()
                || p.line_segs.iter().any(|s| {
                    s.vertical_pos < 0 || s.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                })
        })
        || paragraphs.windows(2).any(|pair| {
            pair[1].line_segs[0].vertical_pos
                < pair[0].line_segs.last().expect("저장 줄 확인").vertical_pos
        })
    {
        return None;
    }
    // 첫 빈 호스트의 다음 본문이 그림의 물리 바닥에서 시작하면 그림과 본문이
    // 하나의 저장 흐름을 소유한다. 그림만 셀 중앙에 다시 정렬하면 뒤 글줄 높이의
    // 절반만큼 그림이 내려간다. 음수 offset은 이 비겹침 흐름의 앞 공간이 아니다.
    let height_hu = i32::try_from(common.height).ok()?;
    if let Some(caption) = &picture.caption {
        // 위 캡션을 포함한 그림 띠가 바로 다음 저장 줄에서 끝나면 그림과
        // 뒤 문단은 같은 저장 묶음이다. 폭 없는 그림 호스트는 띠 안의
        // 표시 위치일 뿐, 캡션 위에 별도로 예약할 글줄이 아니다.
        let host = &para.line_segs[0];
        let [caption_para] = caption.paragraphs.as_slice() else {
            return None;
        };
        let [caption_line] = caption_para.line_segs.as_slice() else {
            return None;
        };
        if index != 0
            || caption.direction != CaptionDirection::Top
            || caption_para.text.trim().is_empty()
            || !caption_para.controls.is_empty()
            || caption_para.stored_text_partition_is_dirty()
            || caption_line.vertical_pos != 0
            || caption_line.line_height <= 0
            || caption_line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || para.controls.len() != 1
            || host.line_height <= 0
            || common.allow_overlap
            || common.vert_align != VertAlign::Top
            || common.margin.top != 0
            || common.margin.bottom != 0
            || paragraphs
                .iter()
                .any(|p| p.column_type != ColumnBreakType::None)
            || paragraphs[1..].iter().any(|p| !p.controls.is_empty())
        {
            return None;
        }
        let top_hu = super::topbottom_flow_vertical_offset_hu(common);
        let picture_top_hu = caption_line
            .line_height
            .checked_add(i32::from(caption.spacing))?
            .checked_add(top_hu)?;
        let bottom_hu = picture_top_hu.checked_add(height_hu)?;
        // 캡션 띠가 독립 문단이 아니라 그림을 가진 자기 문단의 텍스트 줄을
        // 아래로 밀 때도 저장 상자의 끝은 그림의 하단이다.
        let closed_by_host = !para.text.trim().is_empty()
            && host.segment_width > 0
            && host.vertical_pos == bottom_hu
            && paragraphs.len() == 1;
        let closed_by_successor = para.text.trim().is_empty()
            && host.segment_width == 0
            && host.vertical_pos.checked_add(host.line_height)? <= picture_top_hu
            && paragraphs
                .get(1)
                .is_some_and(|next| next.line_segs[0].vertical_pos == bottom_hu)
            && paragraphs[1..].iter().any(|p| !p.text.trim().is_empty());
        if height_hu <= 0 || !(closed_by_host || closed_by_successor) {
            return None;
        }
        return Some(StoredCellFlowPictureFrame {
            top_hu,
            bottom_hu,
            closed_by_next_line: true,
            leading_top_caption: true,
        });
    }
    let host = &para.line_segs[0];
    // 앞 문단 끝에 그림 높이를 더한 자리가 저장 줄이면 그림이 제 줄을 아래로 민 것이다. 그림은
    // 그 줄 위에 있고 줄 위끝이 그림 바닥이다. 줄에서 그림을 시작하면 같은 높이를 두 번 센다.
    let pushed_top = (common.margin.top == 0 && common.margin.bottom == 0)
        .then(|| super::stored_origin_above_pushed_line_hu(paragraphs, index))
        .flatten()
        .and_then(|origin| origin.checked_add(super::topbottom_flow_vertical_offset_hu(common)));
    if let Some(top_hu) = pushed_top {
        return Some(StoredCellFlowPictureFrame {
            top_hu,
            bottom_hu: top_hu.checked_add(height_hu)?,
            closed_by_next_line: true,
            leading_top_caption: false,
        });
    }
    let host = &para.line_segs[0];
    let top_without_overlap = !common.allow_overlap
        && common.vert_align == VertAlign::Top
        && common.margin.top == 0
        && common.margin.bottom == 0;
    let first_closed_frame = index == 0
        && para.text.trim().is_empty()
        && para.controls.len() == 1
        && host.vertical_pos == 0
        && top_without_overlap
        && paragraphs.get(1).is_some_and(|next| {
            !next.text.trim().is_empty()
                && next.controls.is_empty()
                && super::topbottom_flow_vertical_offset_hu(common).checked_add(height_hu)
                    == Some(next.line_segs[0].vertical_pos)
        });
    // 호스트 줄 원점 + 양수 오프셋 + 그림 높이 = 다음 문단의 첫 저장 줄이면 그 그림 띠는
    // 뒤 문단이 닫는다. 호스트에 글이 있든 뒤 문단이 글자처럼 취급 그림 줄이든 같은 흐름이다.
    let signed_offset = super::signed_hwpunit(common.vertical_offset);
    let closed_by_next_line = signed_offset >= 0
        && top_without_overlap
        && para
            .controls
            .iter()
            .filter(|c| matches!(c, Control::Picture(p) if !p.common.treat_as_char))
            .count()
            == 1
        && paragraphs.get(index + 1).is_some_and(|next| {
            host.vertical_pos
                .checked_add(signed_offset)
                .and_then(|top| top.checked_add(height_hu))
                == Some(next.line_segs[0].vertical_pos)
        });
    // 앞 글줄의 전진이 칸의 마지막 빈 그림 호스트를 열면, 음수 위치는
    // 앞 글줄이 차지한 흐름을 되감지 않는다. 농촌진흥청 2025 업무계획 21쪽.
    // 앞 줄이 글자 없는 빈 줄이어도 저장 줄 상자를 차지하면 같다(문서 #1135 16쪽: 빈 줄 전진
    // 1920 + 그림 27699 + 안 여백 282 = 행 29901, 네 행의 합 = 표 저장 높이 66123).
    let opens_after_line = signed_offset < 0
        && top_without_overlap
        && !common.affect_line_spacing
        && common.width_criterion == SizeCriterion::Absolute
        && common.height_criterion == SizeCriterion::Absolute
        && index + 1 == paragraphs.len()
        && para.column_type == ColumnBreakType::None
        && para.text.trim().is_empty()
        && matches!(para.controls.as_slice(), [Control::Picture(_)])
        && host.text_start == 0
        && host.line_height > 0
        && host.segment_width == 0
        && !host.is_first_line_of_page()
        && !host.is_first_line_of_column()
        && paragraphs[..index].last().is_some_and(|previous| {
            let [line] = previous.line_segs.as_slice() else {
                return false;
            };
            previous.column_type == ColumnBreakType::None
                && previous.controls.is_empty()
                && line.text_start == 0
                && line.segment_width > 0
                && line.line_height > 0
                && line.line_spacing >= 0
                && line
                    .vertical_pos
                    .checked_add(line.line_height)
                    .and_then(|end| end.checked_add(line.line_spacing))
                    == Some(host.vertical_pos)
        });
    if !first_closed_frame
        && !closed_by_next_line
        && !opens_after_line
        && !paragraphs[..index].iter().any(|p| {
            !p.text.trim().is_empty()
                || p.controls
                    .iter()
                    .any(|c| matches!(c, Control::Table(_) | Control::Picture(_)))
        })
    {
        return None;
    }
    let offset = if first_closed_frame || opens_after_line {
        super::topbottom_flow_vertical_offset_hu(common)
    } else {
        signed_offset
    };
    let top_hu = host.vertical_pos.checked_add(offset)?;
    let bottom_hu = top_hu.checked_add(height_hu)?;
    if top_hu < 0 || bottom_hu <= top_hu {
        return None;
    }
    Some(StoredCellFlowPictureFrame {
        top_hu,
        bottom_hu,
        // [#10466] 첫 빈 호스트의 그림 띠도 다음 본문이 닫는다. 음수 오프셋은 0 으로 본
        // 바닥에서 다음 저장 줄이 시작하므로, 띠만 정렬하면 뒤 글줄 높이의 절반만큼 내려간다.
        closed_by_next_line: closed_by_next_line || first_closed_frame,
        leading_top_caption: false,
    })
}

pub(crate) fn stored_cell_flow_picture_extent(
    paragraphs: &[Paragraph],
    stored_layout: bool,
) -> Option<StoredCellFlowPictureExtent> {
    let mut closed_by_next_line = false;
    let mut leading_top_caption = false;
    let picture_end = paragraphs
        .iter()
        .enumerate()
        .flat_map(|(index, para)| {
            para.controls.iter().filter_map(move |control| {
                let Control::Picture(picture) = control else {
                    return None;
                };
                stored_cell_flow_picture_frame(paragraphs, index, picture, stored_layout)
            })
        })
        .map(|frame| {
            closed_by_next_line |= frame.closed_by_next_line;
            leading_top_caption |= frame.leading_top_caption;
            frame.bottom_hu
        })
        .max()?;
    // 뒤 문단이 그림 띠를 닫은 칸은 줄 전진의 합이 띠를 세지 못한다. 같은 저장 사다리의
    // 마지막 줄 끝이 칸 내용의 끝이다(프레임 인증이 사다리의 온전함과 단조 증가를 확인했다).
    let content_end = closed_by_next_line
        .then(|| super::stored_cell_content_extent_hu(paragraphs))
        .flatten()
        .unwrap_or(picture_end);
    Some(StoredCellFlowPictureExtent {
        content_end_hu: picture_end.max(content_end),
        leading_top_caption,
    })
}

/// 한 행짜리 표에서 마지막 문단의 자리차지 그림까지 잰 칸 내용의 끝(HWPUNIT).
///
/// 글자 없는 앵커 줄은 그림 자리에 들어간다. 앞 그림은 다음 문단의 저장 줄이 그 바닥에서 시작하는
/// 것으로, 마지막 그림은 가장 높은 칸의 끝이 표의 저장 높이를 정확히 닫는 것으로 확인한다.
pub(crate) fn stored_picture_tail_cell_end_hu(cell: &Cell, table: &Table) -> Option<i32> {
    if table.row_count != 1 || table.cells.iter().any(|other| other.dirty_flag) {
        return None;
    }
    let framed = |other: &Cell| {
        let padding = other.effective_padding(&table.padding);
        picture_tail_end_hu(&other.paragraphs)?
            .checked_add(i32::from(padding.top))?
            .checked_add(i32::from(padding.bottom))
    };
    let tallest = table
        .cells
        .iter()
        .map(framed)
        .try_fold(0, |end, next| Some(end.max(next?)))?;
    (u32::try_from(tallest).ok()? == table.common.height)
        .then(|| picture_tail_end_hu(&cell.paragraphs))
        .flatten()
}

fn picture_tail_end_hu(paragraphs: &[Paragraph]) -> Option<i32> {
    let mut end = 0;
    for (index, para) in paragraphs.iter().enumerate() {
        let (first, last) = (para.line_segs.first()?, para.line_segs.last()?);
        if para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
            || para
                .line_segs
                .iter()
                .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
            || first.vertical_pos < end
        {
            return None;
        }
        end = last.vertical_pos.checked_add(last.line_height)?;
        if crate::renderer::cell_paragraph_has_only_text_metadata(para) {
            continue;
        }
        let [Control::Picture(picture)] = para.controls.as_slice() else {
            return None;
        };
        let common = &picture.common;
        if !para.text.trim().is_empty()
            || para.line_segs.len() != 1
            || common.treat_as_char
            || !common.flow_with_text
            || common.text_wrap != TextWrap::TopAndBottom
            || common.vert_rel_to != VertRelTo::Para
            || common.vertical_offset != 0
            || common.margin.top != 0
            || common.margin.bottom != 0
            || picture.caption.is_some()
        {
            return None;
        }
        end = first
            .vertical_pos
            .checked_add(i32::try_from(common.height).ok()?)?;
        if let Some(next) = paragraphs.get(index + 1) {
            if next.line_segs.first()?.vertical_pos != end {
                return None;
            }
        }
    }
    matches!(
        paragraphs.last()?.controls.as_slice(),
        [Control::Picture(_)]
    )
    .then_some(end)
}
