//! Proven bounds only. Estimated text/SVG/effect bounds cannot justify culling.

use std::collections::HashMap;

use crate::model::image::ImageEffect;
use crate::paint::{GroupKind, LayerNode, LayerNodeKind, PageLayerTree, PaintOp, RenderProfile};
use crate::renderer::image_header::{canvaskit_encoded_image_header, CanvasKitEncodedImageFormat};
use crate::renderer::render_tree::{BoundingBox, ImageNode};
use crate::renderer::{ShapeStyle, StrokeDash};
use skia_safe::Canvas;

const MAX_PROOF_ITEMS: usize = 65_536;
// A JPEG may place its frame after arbitrary application metadata. Decline
// that proof if the prefix is insufficient instead of scanning the payload.
const MAX_BITMAP_HEADER_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy)]
struct ProvenBounds {
    edges: [f32; 4],
    stroke: f32,
    screen_tile_bitmap: bool,
}

impl ProvenBounds {
    // Include the device stroke floor, miter extent, antialiasing and snapping.
    // Keep the same f32 arithmetic as the actual Skia draw.
    fn expanded(self, unit: f32) -> Option<[f32; 4]> {
        let padding = self.stroke.max(unit) * 2.0 + unit * 2.0;
        let [left, top, right, bottom] = self.edges;
        let expanded = [
            left - padding,
            top - padding,
            right + padding,
            bottom + padding,
        ];
        expanded.iter().all(|v| v.is_finite()).then_some(expanded)
    }

    fn union(self, other: Self) -> Self {
        Self {
            edges: [
                self.edges[0].min(other.edges[0]),
                self.edges[1].min(other.edges[1]),
                self.edges[2].max(other.edges[2]),
                self.edges[3].max(other.edges[3]),
            ],
            stroke: self.stroke.max(other.stroke),
            screen_tile_bitmap: self.screen_tile_bitmap || other.screen_tile_bitmap,
        }
    }
}

#[derive(Default)]
pub(super) struct CullingIndex {
    known: HashMap<*const LayerNode, ProvenBounds>,
}

impl CullingIndex {
    /// One bounded, iterative post-order walk per immutable replay index.
    pub fn new(root: &LayerNode, enabled: bool, screen_tile_culling: bool) -> Self {
        let mut index = Self::default();
        if !enabled {
            return index;
        }
        let mut work = 0usize;
        let mut stack = vec![(root, false)];
        while let Some((node, visited)) = stack.pop() {
            if !visited {
                work += 1;
                if work > MAX_PROOF_ITEMS {
                    return Self::default();
                }
                stack.push((node, true));
                match &node.kind {
                    LayerNodeKind::Group { children, .. } => {
                        if children.len().saturating_add(stack.len()) > MAX_PROOF_ITEMS {
                            return Self::default();
                        }
                        stack.extend(children.iter().rev().map(|child| (child, false)));
                    }
                    LayerNodeKind::ClipRect { child, .. }
                    | LayerNodeKind::ClipPath { child, .. } => stack.push((child, false)),
                    LayerNodeKind::Leaf { .. } => {}
                }
                continue;
            }
            let proof = match &node.kind {
                LayerNodeKind::Leaf { ops } => {
                    work = work.saturating_add(ops.len());
                    if work > MAX_PROOF_ITEMS {
                        return Self::default();
                    }
                    ops.iter()
                        .map(|op| prove_op(op, screen_tile_culling))
                        .try_fold(None, |bounds, next| {
                            let next = next?;
                            Some(Some(
                                bounds.map_or(next, |old: ProvenBounds| old.union(next)),
                            ))
                        })
                        .flatten()
                }
                LayerNodeKind::Group {
                    children,
                    group_kind,
                    ..
                } => {
                    if matches!(group_kind, GroupKind::Group(group) if group.paint_transform.is_some())
                    {
                        None
                    } else {
                        children
                            .iter()
                            .try_fold(None, |bounds, child| {
                                let next = *index.known.get(&(child as *const LayerNode))?;
                                Some(Some(
                                    bounds.map_or(next, |old: ProvenBounds| old.union(next)),
                                ))
                            })
                            .flatten()
                    }
                }
                // Ignoring a clip only overestimates ink. An unknown child
                // remains unknown even if its estimated bounds miss the clip.
                LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                    index.known.get(&(&**child as *const LayerNode)).copied()
                }
            };
            if let Some(proof) = proof {
                index.known.insert(node, proof);
            }
        }
        index
    }

    pub fn is_outside(&self, node: &LayerNode, canvas: &Canvas, screen_tile_culling: bool) -> bool {
        let Some(bounds) = self.known.get(&(node as *const LayerNode)) else {
            return false;
        };
        // The same replay preparation is used to record reusable pictures.
        // Bitmap proofs apply only to drawing onto the actual tile surface.
        if bounds.screen_tile_bitmap && !screen_tile_culling {
            return false;
        }
        let matrix = canvas.local_to_device_as_3x3();
        // The first subset proves device padding for axis-aligned transforms.
        // Rotations, skew, perspective and degenerate matrices retain replay.
        if matrix.has_perspective()
            || matrix.skew_x() != 0.0
            || matrix.skew_y() != 0.0
            || ![
                matrix.scale_x(),
                matrix.scale_y(),
                matrix.translate_x(),
                matrix.translate_y(),
            ]
            .into_iter()
            .all(f32::is_finite)
        {
            return false;
        }
        let unit = (1.0 / matrix.scale_x().abs()).max(1.0 / matrix.scale_y().abs());
        if !unit.is_finite() || unit <= 0.0 {
            return false;
        }
        let Some(clip) = canvas.local_clip_bounds() else {
            return canvas.is_clip_empty();
        };
        if !clip.is_finite() {
            return false;
        }
        let Some(expanded) = bounds.expanded(unit) else {
            return false;
        };
        expanded[2] < clip.left
            || expanded[3] < clip.top
            || expanded[0] > clip.right
            || expanded[1] > clip.bottom
    }
}

impl super::SkiaRegionPlan {
    /// A one-shot exact crop can omit trailing rows and columns. Never move
    /// the device origin, even by an integer. Keep the entire effective clip
    /// or ink bounds of every operation that can reach the requested pixels.
    pub(super) fn transient_size(self, tree: &PageLayerTree, scale: f32) -> (i32, i32) {
        self.proven_size(tree, scale)
            .unwrap_or((self.page_width(), self.page_height()))
    }

    fn proven_size(self, tree: &PageLayerTree, scale: f32) -> Option<(i32, i32)> {
        if tree.profile != RenderProfile::Screen || tree.uses_raster_clip_coverage() {
            return None;
        }
        let (l, t, r, b) = self.patch_bounds()?;
        let (mut width, mut height) = (r, b);
        let full = (self.page_width(), self.page_height());
        if (width, height) == full {
            return None;
        }
        let mut include = |bounds: ProvenBounds| {
            let [left, top, right, bottom] = bounds.expanded(1.0 / scale)?.map(|v| v * scale);
            if ![left, top, right, bottom].into_iter().all(f32::is_finite) {
                return None;
            }
            if left < r as f32 && top < b as f32 && right > l as f32 && bottom > t as f32 {
                width = width.max(right.ceil() as i32).min(full.0);
                height = height.max(bottom.ceil() as i32).min(full.1);
            }
            ((width, height) != full).then_some(())
        };
        let mut remaining = MAX_PROOF_ITEMS;
        let mut stack = vec![&tree.root];
        while let Some(node) = stack.pop() {
            remaining = remaining.checked_sub(1)?;
            match &node.kind {
                LayerNodeKind::Group {
                    children,
                    group_kind,
                    ..
                } => {
                    if children.len().saturating_add(stack.len()) > remaining
                        || matches!(group_kind, GroupKind::Group(g) if g.paint_transform.is_some())
                    {
                        return None;
                    }
                    stack.extend(children);
                }
                // The applied rectangle constrains all descendants, even
                // glyphs and effects whose layout boxes cannot bound ink.
                LayerNodeKind::ClipRect { clip, .. } if tree.output_options.clip_enabled => {
                    include(prove_rect_bounds(*clip, 0.0, false)?)?;
                }
                LayerNodeKind::ClipRect { child, .. } => stack.push(child),
                LayerNodeKind::ClipPath { .. } => return None,
                LayerNodeKind::Leaf { ops } => {
                    remaining = remaining.checked_sub(ops.len())?;
                    for op in ops {
                        // Solid paper is a single axis-aligned fill. Its
                        // coverage inside the guarded window is local.
                        if matches!(op, PaintOp::PageBackground { background, .. }
                            if background.pattern.is_none() && background.image.is_none()
                                && background.gradient.is_none() && background.border_color.is_none())
                        {
                            continue;
                        }
                        include(prove_op(op, false)?)?;
                    }
                }
            }
        }
        Some((width, height))
    }
}

fn prove_op(op: &PaintOp, screen_tile_culling: bool) -> Option<ProvenBounds> {
    let (bbox, style) = match op {
        PaintOp::Rectangle { bbox, rect }
            if !rect.transform.has_transform()
                && rect.gradient.is_none()
                && !rect.picture_border
                && rect.print_picture_pen.is_none()
                && rect.corner_radius.is_finite()
                && (rect.corner_radius as f32).is_finite()
                && rect.corner_radius >= 0.0 =>
        {
            (bbox, &rect.style)
        }
        PaintOp::Ellipse { bbox, ellipse }
            if !ellipse.transform.has_transform() && ellipse.gradient.is_none() =>
        {
            (bbox, &ellipse.style)
        }
        PaintOp::Image {
            bbox,
            image,
            resolved: None,
        } if screen_tile_culling => return prove_tile_bitmap(*bbox, image),
        _ => return None,
    };
    prove_shape(*bbox, style)
}

fn prove_tile_bitmap(bbox: BoundingBox, image: &ImageNode) -> Option<ProvenBounds> {
    if image.hancom2024_print_bitmap
        || image.transform.has_transform()
        || image.content_inset.is_some()
        || image.pre_rotation_ratio.is_some()
        || image.source_rect.is_some()
        || image.fill_mode.is_some()
        || image.external_path.is_some()
        || image.soft_edge_radius_hu.is_some()
        || image.outer_shadow.is_some()
        || image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.opacity != 1.0
        || image.crop.is_some_and(|(left, top, right, bottom)| {
            !image.original_size_hu.is_some_and(|(width, height)| {
                left == 0
                    && top == 0
                    && right > 0
                    && bottom > 0
                    && i64::from(right) == i64::from(width)
                    && i64::from(bottom) == i64::from(height)
            })
        })
    {
        return None;
    }
    let bytes = image.data.as_deref()?;
    let header =
        canvaskit_encoded_image_header(&bytes[..bytes.len().min(MAX_BITMAP_HEADER_BYTES)])?;
    match header.format {
        CanvasKitEncodedImageFormat::Png => {}
        // A mipmapped draw can honor this JPEG's own device-space placement
        // instead of the op rectangle, including under a Screen cache hint.
        CanvasKitEncodedImageFormat::Jpeg
            if crate::renderer::print_raster::PrintRasterFrame::read(bytes).is_none() => {}
        _ => return None,
    }
    // A valid header is not a successful codec decode. Its raster fallback
    // is still contained by the destination plus a one-unit placeholder stroke.
    prove_rect_bounds(bbox, 1.0, true)
}

fn prove_shape(bbox: BoundingBox, style: &ShapeStyle) -> Option<ProvenBounds> {
    if style.shadow.is_some()
        || style.pattern.is_some()
        || style.stroke_dash != StrokeDash::Solid
        || !style.opacity.is_finite()
        || !(0.0..=1.0).contains(&style.opacity)
        || !style.stroke_width.is_finite()
        || style.stroke_width < 0.0
    {
        return None;
    }
    let stroke = if style.stroke_color.is_some() {
        if style.stroke_width > 0.0 {
            style.stroke_width as f32
        } else {
            1.0
        }
    } else {
        0.0
    };
    prove_rect_bounds(bbox, stroke, false)
}

fn prove_rect_bounds(
    bbox: BoundingBox,
    stroke: f32,
    screen_tile_bitmap: bool,
) -> Option<ProvenBounds> {
    let left = bbox.x as f32;
    let top = bbox.y as f32;
    let width = bbox.width as f32;
    let height = bbox.height as f32;
    let edges = [left, top, left + width, top + height];
    if ![bbox.x, bbox.y, bbox.width, bbox.height]
        .iter()
        .all(|value| value.is_finite())
        || !edges.iter().all(|value| value.is_finite())
        || width <= 0.0
        || height <= 0.0
        || edges[2] <= left
        || edges[3] <= top
    {
        return None;
    }
    stroke.is_finite().then_some(ProvenBounds {
        edges,
        stroke,
        screen_tile_bitmap,
    })
}
