//! 앞 쪽에 이어 저장된 줄로 시작한 단에서 저장 위치를 그 단의 좌표로 읽는다.

use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::renderer::pagination::PageItem;

use super::control_line_seg_index;

/// 이어받은 단 원점에서 잰 저장 위치. 원점보다 위면 이미 이 단의 좌표이므로 그대로 둔다.
pub(super) fn from_carried_origin(vertical_pos: i32, origin: i32) -> i32 {
    if vertical_pos >= origin {
        vertical_pos - origin
    } else {
        vertical_pos
    }
}

/// 단을 연 문단의 첫 줄이 같은 문단의 자리차지 개체에 밀려 아래에 있으면 그 문단의 색인.
/// 이 줄의 저장 위치는 앞 쪽에서 이어진 자리가 아니다.
pub(super) fn opened_below_own_float(
    items: &[PageItem],
    paragraphs: &[Paragraph],
) -> Option<usize> {
    let para_index = match *items.first()? {
        PageItem::FullParagraph { para_index }
        | PageItem::PartialParagraph {
            para_index,
            start_line: 0,
            ..
        } => para_index,
        _ => return None,
    };
    paragraphs
        .get(para_index)?
        .controls
        .iter()
        .any(|control| {
            let common = match control {
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                Control::Table(table) => &table.common,
                _ => return false,
            };
            crate::renderer::float_placement::is_para_topbottom_float(common)
        })
        .then_some(para_index)
}

/// 넘쳐서 새 단으로 온 첫 줄이 앞 줄·앞 문단에 이어 저장돼 있으면 그 vpos, 아니면 0.
///
/// 저장 vpos는 저장 당시 단 맨 위에서 0으로 돌아간다. 앞 내용이 자라 넘어온 줄에는 그 되돌림이
/// 없어, 같은 단의 저장 위치는 모두 이 값만큼 아래를 가리킨다.
pub(super) fn carried_column_origin_hu(items: &[PageItem], paragraphs: &[Paragraph]) -> i32 {
    let carried = || {
        let (para_index, row) = match *items.first()? {
            PageItem::FullParagraph { para_index } => (para_index, 0),
            PageItem::PartialParagraph {
                para_index,
                start_line,
                ..
            } => (para_index, start_line),
            PageItem::Table {
                para_index,
                control_index,
            } => {
                let para = paragraphs.get(para_index)?;
                let Control::Table(table) = para.controls.get(control_index)? else {
                    return None;
                };
                let row = if table.common.treat_as_char {
                    control_line_seg_index(para, control_index)?
                } else {
                    0
                };
                (para_index, row)
            }
            _ => return None,
        };
        if opened_below_own_float(items, paragraphs).is_some() {
            return None;
        }
        let line = paragraphs.get(para_index)?.line_segs.get(row)?;
        let previous = match row.checked_sub(1) {
            Some(previous) => paragraphs.get(para_index)?.line_segs.get(previous)?,
            None => paragraphs
                .get(para_index.checked_sub(1)?)?
                .line_segs
                .last()?,
        };
        let stored = |line: &LineSeg| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0;
        (stored(line) && stored(previous) && line.vertical_pos > previous.vertical_pos)
            .then_some(line.vertical_pos)
    };
    carried().unwrap_or(0)
}
