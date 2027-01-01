//! 용지에 고정한 통과 그림 양옆으로 이어지는 HWPX의 한 줄 본문.
use super::{BoundingBox, Control, Paragraph, RenderNode, RenderNodeType};
use crate::model::shape::{HorzRelTo, TextFlow, TextWrap, VertRelTo};
use crate::renderer::render_tree::NodeId;

pub(super) fn wrap_body(
    body: &mut RenderNode,
    images: &[RenderNode],
    paragraphs: &[Paragraph],
    mut next_id: impl FnMut() -> NodeId,
) {
    for node in images {
        let RenderNodeType::Image(image) = &node.node_type else {
            continue;
        };
        let (Some(owner), Some(index)) = (image.para_index, image.control_index) else {
            continue;
        };
        let Some(Control::Picture(picture)) =
            paragraphs.get(owner).and_then(|p| p.controls.get(index))
        else {
            continue;
        };
        let c = &picture.common;
        if c.treat_as_char
            || !c.flow_with_text
            || c.text_wrap != TextWrap::Through
            || c.text_flow != TextFlow::BothSides
            || c.horz_rel_to != HorzRelTo::Paper
            || c.vert_rel_to != VertRelTo::Paper
            || [c.margin.left, c.margin.right, c.margin.top, c.margin.bottom]
                .iter()
                .any(|&m| m != 0)
            || node.bbox.width <= 0.0
            || node.bbox.height <= 0.0
        {
            continue;
        }
        for column in &mut body.children {
            if !matches!(column.node_type, RenderNodeType::Column(_)) {
                continue;
            }
            for line in &mut column.children {
                let RenderNodeType::TextLine(row) = &line.node_type else {
                    continue;
                };
                let Some(pi) = row.para_index.filter(|&pi| pi > owner) else {
                    continue;
                };
                let Some(p) = paragraphs.get(pi) else {
                    continue;
                };
                if p.line_segs.len() != 1
                    || !p.controls.is_empty()
                    || p.stored_text_partition_is_dirty()
                {
                    continue;
                }
                wrap_line(line, node.bbox, &mut next_id);
            }
        }
    }
}

fn wrap_line(line: &mut RenderNode, image: BoundingBox, next_id: &mut impl FnMut() -> NodeId) {
    let right = image.x + image.width;
    let limit = line.bbox.x + line.bbox.width;
    if line.bbox.y >= image.y + image.height
        || line.bbox.y + line.bbox.height <= image.y
        || line.bbox.x >= image.x
        || right >= limit
    {
        return;
    }
    let mut cut = None;
    let mut end = line.bbox.x;
    for (index, node) in line.children.iter().enumerate() {
        let RenderNodeType::TextRun(run) = &node.node_type else {
            return;
        };
        if run.display_text.is_some()
            || run.is_vertical
            || run.rotation != 0.0
            || run.char_start.is_none()
            || run.char_overlap.is_some()
            || run.cell_context.is_some()
            || run.text.contains('\t')
            || !node.children.is_empty()
        {
            return;
        }
        end = end.max(node.bbox.x + node.bbox.width);
        if cut.is_some() || end <= image.x {
            continue;
        }
        let positions = run.replay_positions_for(&run.text);
        if positions.len() != run.text.chars().count() + 1
            || positions.windows(2).any(|pair| pair[0] > pair[1])
        {
            return;
        }
        for (i, (byte, ch)) in run.text.char_indices().enumerate() {
            let x = node.bbox.x + positions[i];
            if x >= right {
                return;
            }
            if !ch.is_whitespace() && node.bbox.x + positions[i + 1] > image.x {
                cut = Some((index, i, byte, right - x, positions.into_owned()));
                break;
            }
        }
    }
    let Some((mut index, first, byte, shift, positions)) = cut else {
        return;
    };
    if end + shift > limit || shift <= 0.0 {
        return;
    }
    // 두 선택 주소와 전진은 원래 문자 경계에서 나눈다. 그림의 폭을
    // 왼쪽 글자의 폭에 더하면 글자 맞춤에서 글리프까지 늘어난다.
    if first > 0 {
        let left = &mut line.children[index];
        let mut tail = left.clone();
        let (RenderNodeType::TextRun(a), RenderNodeType::TextRun(b)) =
            (&mut left.node_type, &mut tail.node_type)
        else {
            return;
        };
        let Some(start) = a.char_start.and_then(|start| start.checked_add(first)) else {
            return;
        };
        if positions[first] >= left.bbox.width {
            return;
        }
        b.text = a.text.split_off(byte);
        b.char_start = Some(start);
        a.is_para_end = false;
        a.is_line_break_end = false;
        let prefix = positions[first];
        a.layout_positions = Some(positions[..=first].to_vec());
        b.layout_positions = Some(positions[first..].iter().map(|x| x - prefix).collect());
        tail.id = next_id();
        tail.bbox.x += prefix;
        tail.bbox.width -= prefix;
        left.bbox.width = prefix;
        index += 1;
        line.children.insert(index, tail);
    }
    for child in &mut line.children[index..] {
        child.bbox.x += shift;
    }
}
