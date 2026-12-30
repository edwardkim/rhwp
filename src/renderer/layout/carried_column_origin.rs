//! 앞 쪽에 이어 저장된 줄로 시작한 단에서 저장 위치를 그 단의 좌표로 읽는다.

use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::VertRelTo;
use crate::renderer::composer::shifted_picture_top;
use crate::renderer::float_placement::signed_hwpunit;
use crate::renderer::pagination::{PageContent, PageItem};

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

/// 다음 쪽으로 이어지는 문단의 앞 줄들이 자기 자리차지 표의 위쪽 빈자리에 모두 들어가고, 이 쪽에서
/// 표 뒤 항목으로 그려지는가. 그때 글은 표 위에 있으므로 흐름을 표 아래끝으로 내리지 않는다.
pub(super) fn text_before_reset_sits_above_table(
    para: &Paragraph,
    control_index: usize,
    page: &PageContent,
    para_index: usize,
) -> bool {
    let Some(Control::Table(table)) = para.controls.get(control_index) else {
        return false;
    };
    let Some(reset) = para
        .line_segs
        .windows(2)
        .position(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
        .map(|index| index + 1)
    else {
        return false;
    };
    let (first, last) = (&para.line_segs[0], &para.line_segs[reset - 1]);
    let text_height =
        i64::from(last.vertical_pos) + i64::from(last.line_height) - i64::from(first.vertical_pos);
    table.common.vert_rel_to == VertRelTo::Para
        && text_height <= i64::from(signed_hwpunit(table.common.vertical_offset))
        && page.column_contents.iter().any(|column| {
            column
                .items
                .iter()
                .skip_while(|item| {
                    !matches!(item, PageItem::Table { para_index: owner, control_index: table }
                        if *owner == para_index && *table == control_index)
                })
                .any(|item| {
                    matches!(item, PageItem::PartialParagraph { para_index: owner, start_line: 0, end_line }
                        if *owner == para_index && *end_line == reset)
                })
        })
}

/// 한 번에 이어 넣은 문단으로 볼 수 있는 가장 긴 수.
const INSERTED_RUN: usize = 32;

/// 넘쳐서 새 단으로 온 첫 줄이 앞 줄·앞 문단에 이어 저장돼 있으면 그 vpos, 아니면 0.
///
/// 저장 vpos는 저장 당시 단 맨 위에서 0으로 돌아간다. 앞 내용이 자라 넘어온 줄에는 그 되돌림이
/// 없어, 같은 단의 저장 위치는 모두 이 값만큼 아래를 가리킨다. 단이 앞 쪽에서 넘어온 그림으로 시작하면
/// 첫 줄은 그 그림 바로 아래이므로 그림 높이를 뺀다.
pub(super) fn carried_column_origin_hu(items: &[PageItem], paragraphs: &[Paragraph]) -> i32 {
    let picture = carried_picture_height_hu(items, paragraphs);
    let items = if picture.is_some() {
        &items[1..]
    } else {
        items
    };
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
        let own_float_elsewhere = picture.is_some()
            && !items.iter().any(
                |item| matches!(item, PageItem::Shape { para_index: owner, .. } if *owner == para_index),
            );
        if !own_float_elsewhere {
            if let Some(opener) = opened_below_own_float(items, paragraphs) {
                return shifted_picture_top(paragraphs, opener);
            }
        }
        let opener = paragraphs.get(para_index)?;
        if opener.line_segs.is_empty() {
            return origin_above_unrecorded_opener(para_index, paragraphs)
                .map(|origin| origin - picture.unwrap_or(0));
        }
        let line = opener.line_segs.get(row)?;
        let (previous_owner, previous) = match row.checked_sub(1) {
            Some(previous) => (
                para_index,
                paragraphs.get(para_index)?.line_segs.get(previous)?,
            ),
            None => {
                let owner = para_index.checked_sub(1)?;
                (owner, paragraphs.get(owner)?.line_segs.last()?)
            }
        };
        // 편집으로 밀린 문단과 그 앞에 넣은 문단은 새로 만든 줄도 앞 문단에 이어 적는다. 다시 연 문서에는 밀린
        // 표시가 없으므로, 새로 만든 줄 뒤의 저장된 문단이 그 아래에 이어지는지 본다.
        let computed = |line: &LineSeg| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0;
        let stored = |owner: usize, line: &LineSeg| {
            !computed(line)
                || paragraphs[owner..]
                    .iter()
                    .take(INSERTED_RUN)
                    .find(|para| {
                        para.stored_flow_shifted || !para.line_segs.first().is_some_and(computed)
                    })
                    .is_some_and(|para| {
                        para.stored_flow_shifted
                            || para
                                .line_segs
                                .first()
                                .is_some_and(|next| next.vertical_pos > line.vertical_pos)
                    })
        };
        // 저장 위치가 앞 줄의 아래끝까지 내려오지 않았으면 단 맨 위에서 새로 센 값이다. 단의 첫 줄에도 문단 위
        // 간격이나 납작한 윗줄만큼 0이 아닌 위치가 저장된다.
        let previous_end =
            previous.vertical_pos + previous.line_height + previous.line_spacing.min(0);
        (stored(para_index, line)
            && stored(previous_owner, previous)
            && line.vertical_pos > previous.vertical_pos
            && line.vertical_pos >= previous_end)
            .then(|| line.vertical_pos - picture.unwrap_or(0))
    };
    carried().unwrap_or(0).max(0)
}

/// 줄이 기록되지 않은 문단이 단을 열고 그 뒤 문단이 앞 단에 이어 저장돼 있으면 앞 단이 끝난 위치.
/// HWPX는 편집으로 다시 만든 줄을 파일에 적지 않는다.
fn origin_above_unrecorded_opener(para_index: usize, paragraphs: &[Paragraph]) -> Option<i32> {
    let previous = paragraphs
        .get(para_index.checked_sub(1)?)?
        .line_segs
        .last()?;
    let next = paragraphs[para_index..]
        .iter()
        .take(INSERTED_RUN)
        .find_map(|para| para.line_segs.first())?;
    let recorded = |line: &LineSeg| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0;
    (recorded(previous) && recorded(next) && next.vertical_pos > previous.vertical_pos)
        .then(|| previous.vertical_pos + previous.line_height + previous.line_spacing)
}

/// 단이 앞 쪽 문단에서 넘어온 자리차지 그림 하나로 시작하면 그 그림이 차지하는 높이(바깥 여백 포함).
fn carried_picture_height_hu(items: &[PageItem], paragraphs: &[Paragraph]) -> Option<i32> {
    let [PageItem::Shape {
        para_index,
        control_index,
        ..
    }, rest @ ..] = items
    else {
        return None;
    };
    if rest.is_empty()
        || matches!(rest[0], PageItem::Shape { .. })
        || rest.iter().any(|item| item.para_index() == *para_index)
    {
        return None;
    }
    let Control::Picture(picture) = paragraphs.get(*para_index)?.controls.get(*control_index)?
    else {
        return None;
    };
    (crate::renderer::float_placement::is_para_topbottom_float(&picture.common)
        && picture.caption.is_none())
    .then(|| {
        (picture.common.height as i32)
            .saturating_add(i32::from(picture.common.margin.top))
            .saturating_add(i32::from(picture.common.margin.bottom))
    })
}
