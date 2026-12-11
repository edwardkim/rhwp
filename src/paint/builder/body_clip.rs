//! 본문 안에서 출력 위치가 정해진 그림과 글자 그림자의 잉크 경계.
use super::LayerBuilder;
use crate::paint::{GroupKind, LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use crate::renderer::render_tree::BoundingBox;

fn union(a: BoundingBox, b: BoundingBox) -> BoundingBox {
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    BoundingBox::new(
        x,
        y,
        (a.x + a.width).max(b.x + b.width) - x,
        (a.y + a.height).max(b.y + b.height) - y,
    )
}

impl LayerBuilder {
    pub(super) fn body_flow_clip(&self, node: &LayerNode, clip: BoundingBox) -> BoundingBox {
        self.body_flow_bounds(node, clip)
            .map_or(clip, |bounds| union(clip, bounds))
    }

    // Preserve clipping owned by cells, text boxes and transformed groups.
    fn body_flow_bounds(&self, node: &LayerNode, clip: BoundingBox) -> Option<BoundingBox> {
        match &node.kind {
            LayerNodeKind::Leaf { ops } => ops
                .iter()
                .filter_map(|op| {
                    // A 600-dpi device frame may start just outside its logical margin.
                    // Include it only when the original picture fits inside this body.
                    if let PaintOp::Image {
                        bbox,
                        resolved: Some(payload),
                        ..
                    } = op
                    {
                        if self.profile == RenderProfile::Print
                            && !clip.contains(bbox)
                            && self
                                .image_frames
                                .get(&node.source_node_id?)
                                .is_some_and(|frame| clip.contains(&frame.source))
                            && crate::renderer::print_raster::PrintRasterFrame::read(&payload.data)
                                .is_some()
                        {
                            return Some(*bbox);
                        }
                        return None;
                    }
                    let PaintOp::TextRun {
                        bbox,
                        run,
                        paint_transform: None,
                        ..
                    } = op
                    else {
                        return None;
                    };
                    if run.style.shadow_type != 2
                        || run.rotation != 0.0
                        || run.is_vertical
                        || crate::renderer::text_glyph_visibility::is_nonprinting_cluster(
                            run.display_or_text(),
                        )
                    {
                        return None;
                    }
                    let [dx, dy] = run.style.continuous_shadow.as_ref()?.extent();
                    Some(union(
                        *bbox,
                        BoundingBox::new(bbox.x + dx, bbox.y + dy, bbox.width, bbox.height),
                    ))
                })
                .reduce(union),
            LayerNodeKind::Group {
                group_kind: GroupKind::TextBox | GroupKind::Group(_),
                ..
            }
            | LayerNodeKind::ClipRect { .. }
            | LayerNodeKind::ClipPath { .. } => None,
            LayerNodeKind::Group { children, .. } => children
                .iter()
                .filter_map(|child| self.body_flow_bounds(child, clip))
                .reduce(union),
        }
    }
}
