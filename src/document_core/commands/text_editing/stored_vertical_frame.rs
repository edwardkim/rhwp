//! 텍스트 편집이 원본 줄의 수직 프레임을 실제로 바꿨는지 확인한다.

use crate::model::paragraph::{ColumnBreakType, LineSeg, Paragraph};
use crate::renderer::composer::paragraph_flow_end;

#[derive(PartialEq, Eq)]
pub(super) struct StoredVerticalFrame {
    lines: Vec<(i32, i32, i32)>,
    controls: usize,
    empty: bool,
    whitespace_only: bool,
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
