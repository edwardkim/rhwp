//! 한컴 2020에서 묶음의 사각 채움이 뒤따르는 HFT 문자 래스터에 남는 범위.
use super::{BoundingBox, ClipKind, HashMap, LayerNode, PaintOp, RenderNode, RenderNodeType};
use crate::renderer::render_tree::PathNode;
use crate::renderer::{
    gradient_geometry::square_corners, square_gradient_geometry, PathCommand, ShapeStyle,
};

/// Type3 연결선은 첫 잉크 원점부터 마지막 잉크 원점 뒤 한 래스터 셀까지 덮는다.
/// 600dpi 인쇄의 83점 글자는 106점 셀, 108점 글자는 138점 셀이다.
fn raster_frame(node: &RenderNode, context: super::PagePaintContext) -> Option<BoundingBox> {
    let RenderNodeType::TextRun(run) = &node.node_type else {
        return None;
    };
    let text = run.display_or_text();
    let size = run.style.font_size;
    if !node.visible
        || node.editor_only
        || !run.style.hft_print_frame
        || node.paint_clip.is_some()
        || !run.style.source_font_is_hft
        || run.is_vertical
        || run.rotation != 0.0
        || text.is_empty()
        || !text.bytes().all(|c| c == b' ' || c.is_ascii_punctuation())
        || (node.bbox.width - size * 0.5 * text.len() as f64).abs() > 0.01
    {
        return None;
    }
    let start = text.bytes().position(|c| c != b' ')?;
    let end = text.bytes().rposition(|c| c != b' ')?;
    let advance = size * 0.5;
    // 한컴 PDF의 600dpi 장치 좌표를 정수 포인트 용지로 옮긴다.
    // 67..125점의 Type3 래스터 10,521개에서 확인한 셀 크기 근사.
    let (sx, sy) = context.print_device_scale();
    if ![sx, sy, size].iter().all(|v| v.is_finite() && *v > 0.0) {
        return None;
    }
    let dot = 96.0 / 600.0;
    let em = (size / dot).round();
    let cell = (em * 1.274).round();
    let baseline = ((node.bbox.y + run.baseline) / dot).round();
    let left = ((node.bbox.x + start as f64 * advance) / dot).round();
    let right = ((node.bbox.x + end as f64 * advance) / dot).round() + cell;
    Some(BoundingBox::new(
        left * dot * sx,
        (baseline - em) * dot * sy,
        (right - left) * dot * sx,
        cell * dot * sy,
    ))
}

fn append_bands(
    node: &RenderNode,
    context: super::PagePaintContext,
    clip: BoundingBox,
    ops: &mut Vec<PaintOp>,
) {
    let RenderNodeType::Path(path) = &node.node_type else {
        return;
    };
    let Some(fill) = path.gradient.as_deref() else {
        return;
    };
    let (sx, sy) = context.print_device_scale();
    let b = BoundingBox::new(
        node.bbox.x * sx,
        node.bbox.y * sy,
        node.bbox.width * sx,
        node.bbox.height * sy,
    );
    if !node.visible
        || node.editor_only
        || node.paint_clip.is_some()
        || fill.gradient_type != 4
        || !fill.colors.len().is_multiple_of(2)
        || fill.positions.last() != Some(&1.0)
        || fill.colors.chunks_exact(2).any(|pair| pair[0] != pair[1])
        || fill.colors.len() != fill.positions.len()
        || path.style.opacity != 1.0
        || b.y + b.height > clip.y
        || path.transform.rotation != 0.0
        || path.transform.skew.is_some()
        || path.transform.horz_flip
        || path.transform.vert_flip
    {
        return;
    }
    let (cx, cy, radius, cos, sin) = square_gradient_geometry(fill, b.x, b.y, b.width, b.height);
    // 바깥 띠부터 겹쳐 그린다. stepCenter가 끝점이면 폭이 0인 띠가 생긴다.
    for (colors, stops) in fill
        .colors
        .chunks_exact(2)
        .zip(fill.positions.chunks_exact(2))
        .rev()
    {
        if stops[0] >= stops[1] {
            continue;
        }
        let r = radius * stops[1];
        let half = r * (cos.abs() + sin.abs());
        let bounds = BoundingBox::new(cx - half, cy - half, 2.0 * half, 2.0 * half);
        if !bounds.intersects(&clip) {
            break;
        }
        let [a, b, c, d] = square_corners(cx, cy, r, cos, sin);
        let commands = vec![
            PathCommand::MoveTo(a.0, a.1),
            PathCommand::LineTo(b.0, b.1),
            PathCommand::LineTo(c.0, c.1),
            PathCommand::LineTo(d.0, d.1),
            PathCommand::ClosePath,
        ];
        let style = ShapeStyle {
            fill_color: Some(colors[0]),
            ..Default::default()
        };
        ops.push(PaintOp::path(bounds, PathNode::new(commands, style, None)));
    }
}

pub(super) fn insert_text_backdrops(
    column: &RenderNode,
    context: super::PagePaintContext,
    children: &mut Vec<LayerNode>,
) {
    let mut groups = HashMap::new();
    for node in &column.children {
        let RenderNodeType::Group(group) = &node.node_type else {
            continue;
        };
        let (Some(section), Some(para)) = (group.section_index, group.para_index) else {
            continue;
        };
        if node.visible && !node.editor_only && node.paint_clip.is_none()
            && group.paint_transform.is_none() && group.cell_context.is_none()
            && node.children.iter().any(|child| matches!(&child.node_type,
                RenderNodeType::Path(path) if path.gradient.as_ref().is_some_and(|fill| fill.gradient_type == 4)))
        {
            groups.entry((section,para)).or_insert_with(Vec::new).push(node);
        }
    }
    if groups.is_empty() {
        return;
    }
    let mut backgrounds = Vec::new();
    for line in &column.children {
        let RenderNodeType::TextLine(text) = &line.node_type else {
            continue;
        };
        let (Some(section), Some(previous)) = (
            text.section_index,
            text.para_index.and_then(|p| p.checked_sub(1)),
        ) else {
            continue;
        };
        if !line.visible || line.editor_only || line.paint_clip.is_some() {
            continue;
        }
        let Some(owners) = groups.remove(&(section, previous)) else {
            continue;
        };
        let [run] = line.children.as_slice() else {
            continue;
        };
        let Some(clip) = raster_frame(run, context) else {
            continue;
        };
        let mut ops = Vec::new();
        for group in owners {
            for shape in &group.children {
                append_bands(shape, context, clip, &mut ops);
            }
        }
        if !ops.is_empty() {
            let ink = LayerNode::leaf(clip, None, ops);
            backgrounds.push(LayerNode::clip_rect(
                clip,
                None,
                clip,
                ink,
                ClipKind::Generic,
            ));
        }
    }
    if !backgrounds.is_empty() {
        children.splice(0..0, backgrounds);
    }
}
