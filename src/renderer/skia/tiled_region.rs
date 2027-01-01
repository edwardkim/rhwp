//! Opt-in region replay on a fixed page-pixel tile grid.

use skia_safe::{surfaces, Canvas, Color, Image, ImageInfo, Picture, PictureRecorder, Rect};
use std::cell::OnceCell;

use super::cache::CheckedReplayPreparation;
use super::prepared_page::{clear_color, read_region};
use super::{SkiaLayerRenderer, SkiaRegionPlan};
use crate::error::HwpError;
use crate::paint::PageLayerTree;
use crate::renderer::layer_renderer::{LayerRenderResult, RasterRenderOptions};
use crate::renderer::raster_pixels::{
    RasterPixelFormat, RasterPixels, RasterRegion, RasterRegionPixels,
};

/// Allocation-free preflight for a bounded tiled region.
///
/// Every page pixel belongs to a fixed 512-pixel tile, independent of the
/// requested window. The direct path needs one tile surface. Its two-pixel
/// guard is clipped to the scaled page, never to the requested window.
///
/// This is a separate raster contract from the full-page exact-crop API:
/// translating Skia's device can change antialiasing and floating-point
/// rounding. The guard is not a bound on arbitrary filter footprints. It does
/// not establish subtree culling, a persistent tile cache, or GPU ownership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkiaTilePlan {
    region: SkiaRegionPlan,
}

/// Expanded bounds are fixed by the page grid, never by a viewport window.
#[derive(Clone, Copy)]
pub(crate) struct SkiaTileBounds {
    pub origin: (i32, i32),
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl SkiaTileBounds {
    fn paint(
        self,
        clear: Color,
        draw: impl FnOnce(&Canvas) -> LayerRenderResult<()>,
    ) -> LayerRenderResult<PreparedSkiaTile> {
        let bounds = self;
        let mut surface = surfaces::raster_n32_premul((
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
        ))
        .ok_or_else(|| HwpError::RenderError("Skia tile surface allocation failed".into()))?;
        let canvas = surface.canvas();
        canvas.clear(clear);
        canvas.translate((-(bounds.left as f32), -(bounds.top as f32)));
        draw(canvas)?;
        let tile = PreparedSkiaTile {
            image: surface.image_snapshot(),
            bounds,
        };
        debug_assert_eq!(tile.retained_bytes(), bounds.retained_bytes());
        Ok(tile)
    }

    pub(crate) fn retained_bytes(self) -> usize {
        (self.right - self.left) as usize * (self.bottom - self.top) as usize * 4
    }
}

/// Immutable N32 storage. The mutable surface is dropped before this escapes.
#[derive(Clone)]
pub(crate) struct PreparedSkiaTile {
    image: Image,
    bounds: SkiaTileBounds,
}

impl PreparedSkiaTile {
    pub(crate) fn retained_bytes(&self) -> usize {
        self.image.image_info().compute_min_byte_size()
    }
}

impl SkiaTilePlan {
    pub const TILE_SIZE: i32 = 512;
    pub const GUARD_PIXELS: i32 = 2;
    pub const MAX_WORKING_DIMENSION: i32 = Self::TILE_SIZE + 2 * Self::GUARD_PIXELS;

    pub fn new(
        page_width: f64,
        page_height: f64,
        region: RasterRegion,
        options: RasterRenderOptions,
    ) -> LayerRenderResult<Self> {
        Ok(Self {
            region: SkiaRegionPlan::for_tiles(page_width, page_height, region, options)?,
        })
    }

    pub fn origin_x(self) -> i32 {
        self.region.origin_x()
    }
    pub fn origin_y(self) -> i32 {
        self.region.origin_y()
    }
    pub fn width(self) -> i32 {
        self.region.width()
    }
    pub fn height(self) -> i32 {
        self.region.height()
    }
    pub fn stride(self) -> usize {
        self.region.stride()
    }
    pub fn output_bytes(self) -> usize {
        self.region.output_bytes()
    }

    /// Conservative upper bound for one expanded N32 tile, zero off-page.
    pub fn working_bytes(self) -> u64 {
        self.region.working_bytes()
    }
    pub fn peak_bitmap_bytes(self) -> u64 {
        self.region.peak_bitmap_bytes()
    }

    fn bounds(self, (x, y): (i32, i32)) -> SkiaTileBounds {
        SkiaTileBounds {
            origin: (x, y),
            left: (x - Self::GUARD_PIXELS).max(0),
            top: (y - Self::GUARD_PIXELS).max(0),
            right: (x + Self::TILE_SIZE + Self::GUARD_PIXELS).min(self.region.page_width()),
            bottom: (y + Self::TILE_SIZE + Self::GUARD_PIXELS).min(self.region.page_height()),
        }
    }

    /// Follow exactly the same row-major order as the output copy loop.
    pub(crate) fn following_tile(self, (x, y): (i32, i32)) -> Option<SkiaTileBounds> {
        let (left, _, right, bottom) = self.region.intersection()?;
        if x + Self::TILE_SIZE < right {
            Some(self.bounds((x + Self::TILE_SIZE, y)))
        } else if y + Self::TILE_SIZE < bottom {
            Some(self.bounds((
                left / Self::TILE_SIZE * Self::TILE_SIZE,
                y + Self::TILE_SIZE,
            )))
        } else {
            None
        }
    }

    fn grid_size(self) -> Option<(u64, u64)> {
        let (left, top, right, bottom) = self.region.intersection()?;
        let columns = (right - 1) / Self::TILE_SIZE - left / Self::TILE_SIZE + 1;
        let rows = (bottom - 1) / Self::TILE_SIZE - top / Self::TILE_SIZE + 1;
        Some((columns as u64, rows as u64))
    }

    /// Number of complete tile replays required by this request.
    pub fn tile_count(self) -> u64 {
        self.grid_size().map_or(0, |(columns, rows)| columns * rows)
    }

    /// 이 창의 타일과 다음 스크롤에서 새로 들어올 한 행·한 열을 함께 보관하는 데
    /// 필요한 넉넉한 바이트 수. 들어오는 타일이 보이는 타일을 밀어내지 않게 한다.
    pub(crate) fn scroll_retention_bytes(self) -> u64 {
        self.grid_size().map_or(0, |(columns, rows)| {
            (columns + 1) * (rows + 1) * self.working_bytes()
        })
    }
}

impl SkiaLayerRenderer {
    /// Replay only the fixed tiles intersecting a region, one surface at a time.
    ///
    /// Overlapping requests use the same tile origin, transform and clip for
    /// each page pixel. Results need not equal a crop of a full-page raster;
    /// use `render_region_pixels_with_options` when that contract is required.
    /// Each tile replays the complete ordered tree. The bitmap bound includes
    /// final RGBA output and one N32 tile, not retained renderer resources,
    /// caller-owned outputs, Skia intermediates or whole-process memory.
    pub fn render_tiled_region_pixels_with_options(
        &self,
        tree: &PageLayerTree,
        region: RasterRegion,
        options: RasterRenderOptions,
    ) -> LayerRenderResult<RasterRegionPixels> {
        self.render_tiled_region_with_provider_cancellable(
            tree,
            region,
            options,
            |bounds, replay| replay.rasterize(bounds),
            || true,
        )?
        .ok_or_else(|| HwpError::RenderError("uninterrupted tiled render stopped".into()))
    }

    /// Draw a transient editing patch at the requested display scale. A single
    /// guarded raster covers the on-page part of the request. It is discarded
    /// after readback. As with fixed tiles, translation can affect antialiasing.
    pub(crate) fn render_patch_pixels(
        &self,
        tree: &PageLayerTree,
        region: RasterRegion,
        options: RasterRenderOptions,
    ) -> LayerRenderResult<RasterRegionPixels> {
        let plan = SkiaRegionPlan::for_patch(tree.page_width, tree.page_height, region, options)?;
        let Some((left, top, right, bottom)) = plan.patch_bounds() else {
            return read_region(None, plan, options);
        };
        let bounds = SkiaTileBounds {
            origin: (left, top),
            left,
            top,
            right,
            bottom,
        };
        // 표면 밖 증명은 실제 장치 클립을 쓰므로 패치 크기와 위치에 의존하지 않는다.
        let patch = self.prepare_tile(tree, bounds, options, &OnceCell::new())?;
        read_region(Some((&patch.image, (left, top))), plan, options)
    }

    fn prepare_tile(
        &self,
        tree: &PageLayerTree,
        bounds: SkiaTileBounds,
        options: RasterRenderOptions,
        preparation: &OnceCell<CheckedReplayPreparation>,
    ) -> LayerRenderResult<PreparedSkiaTile> {
        bounds.paint(clear_color(options), |canvas| {
            if options.scale != 1.0 {
                canvas.scale((options.scale as f32, options.scale as f32));
            }
            self.render_prepared_raster(canvas, tree, options.scale as f32, Some(preparation))
        })
    }

    /// Poll only between complete native tile operations. Returning false drops
    /// the output window; immutable tiles already returned by the provider may
    /// stay cached. An active Skia replay/read is never forcibly interrupted.
    pub(crate) fn render_tiled_region_with_provider_cancellable(
        &self,
        tree: &PageLayerTree,
        region: RasterRegion,
        options: RasterRenderOptions,
        mut tile_provider: impl FnMut(
            SkiaTileBounds,
            &SkiaTileReplay<'_>,
        ) -> LayerRenderResult<PreparedSkiaTile>,
        should_continue: impl FnMut() -> bool,
    ) -> LayerRenderResult<Option<RasterRegionPixels>> {
        let tile_plan = SkiaTilePlan::new(tree.page_width, tree.page_height, region, options)?;
        let replay = SkiaTileReplay {
            renderer: self,
            tree,
            options,
            preparation: OnceCell::new(),
        };
        tile_plan.read_tiles(
            options,
            |bounds| tile_provider(bounds, &replay),
            should_continue,
        )
    }
}

impl SkiaTilePlan {
    pub(crate) fn covered_by(self, mut has: impl FnMut((i32, i32)) -> bool) -> bool {
        let Some((left, top, _, _)) = self.region.intersection() else {
            return false;
        };
        let mut origin = (
            left / Self::TILE_SIZE * Self::TILE_SIZE,
            top / Self::TILE_SIZE * Self::TILE_SIZE,
        );
        while has(origin) {
            let Some(next) = self.following_tile(origin) else {
                return true;
            };
            origin = next.origin;
        }
        false
    }

    pub(crate) fn read_tiles(
        self,
        options: RasterRenderOptions,
        mut tile_provider: impl FnMut(SkiaTileBounds) -> LayerRenderResult<PreparedSkiaTile>,
        mut should_continue: impl FnMut() -> bool,
    ) -> LayerRenderResult<Option<RasterRegionPixels>> {
        let plan = self.region;
        if !should_continue() {
            return Ok(None);
        }
        let clear = clear_color(options);
        let mut bytes = vec![0; plan.output_bytes()];
        let intersection = plan.intersection();
        let covers_output = intersection.is_some_and(|(left, top, right, bottom)| {
            right - left == plan.width() && bottom - top == plan.height()
        });
        if !covers_output && clear.a() != 0 {
            for pixel in bytes.chunks_exact_mut(4) {
                pixel.copy_from_slice(&[clear.r(), clear.g(), clear.b(), clear.a()]);
            }
        }
        if let Some((left, top, right, bottom)) = intersection {
            for tile_y in top / SkiaTilePlan::TILE_SIZE..=(bottom - 1) / SkiaTilePlan::TILE_SIZE {
                for tile_x in left / SkiaTilePlan::TILE_SIZE..=(right - 1) / SkiaTilePlan::TILE_SIZE
                {
                    if !should_continue() {
                        return Ok(None);
                    }
                    let x = tile_x * SkiaTilePlan::TILE_SIZE;
                    let y = tile_y * SkiaTilePlan::TILE_SIZE;
                    let tile_right = (x + SkiaTilePlan::TILE_SIZE).min(plan.page_width());
                    let tile_bottom = (y + SkiaTilePlan::TILE_SIZE).min(plan.page_height());
                    let tile = tile_provider(self.bounds((x, y)))?;

                    let copy_left = left.max(x);
                    let copy_top = top.max(y);
                    let copy_right = right.min(tile_right);
                    let copy_bottom = bottom.min(tile_bottom);
                    let info = ImageInfo::new(
                        (copy_right - copy_left, copy_bottom - copy_top),
                        skia_safe::ColorType::RGBA8888,
                        skia_safe::AlphaType::Premul,
                        None,
                    );
                    let destination_x =
                        (i64::from(copy_left) - i64::from(plan.origin_x())) as usize;
                    let destination_y = (i64::from(copy_top) - i64::from(plan.origin_y())) as usize;
                    let destination = destination_y
                        .checked_mul(plan.stride())
                        .and_then(|row| {
                            destination_x
                                .checked_mul(4)
                                .and_then(|col| row.checked_add(col))
                        })
                        .ok_or_else(|| {
                            HwpError::ResourceLimit("tile copy offset overflow".into())
                        })?;
                    if !tile.image.read_pixels(
                        &info,
                        &mut bytes[destination..],
                        plan.stride(),
                        (copy_left - tile.bounds.left, copy_top - tile.bounds.top),
                        skia_safe::image::CachingHint::Disallow,
                    ) {
                        return Err(HwpError::RenderError("Skia tile RGBA read failed".into()));
                    }
                }
            }
        }
        if !should_continue() {
            return Ok(None);
        }
        Ok(Some(RasterRegionPixels {
            pixels: RasterPixels {
                bytes,
                width: plan.width(),
                height: plan.height(),
                stride: plan.stride(),
                format: RasterPixelFormat::Rgba8Premultiplied,
                color_space: options.color_space,
                dpi: options.dpi,
            },
            origin_x: plan.origin_x(),
            origin_y: plan.origin_y(),
        }))
    }
}

/// Cache only inputs that belong to this page and raster request. A warm tile
/// read never needs to create the preparation.
pub(crate) struct SkiaTileReplay<'a> {
    renderer: &'a SkiaLayerRenderer,
    tree: &'a PageLayerTree,
    options: RasterRenderOptions,
    preparation: OnceCell<CheckedReplayPreparation>,
}

/// Contains no session, font-provider callbacks or mutable replay state.
pub(crate) struct SkiaPagePicture {
    picture: Picture,
    logical: bool,
    playback_scale: f32,
    bytes: usize,
    clear: Color,
}

// Restrict logical recording to plain screen text and solid paper. Embedded
// rasters, device-width strokes, transformed runs, and static groups all
// depend on the recording scale. Unknown future operations stay scale-keyed.
fn logical_recording(tree: &PageLayerTree) -> bool {
    use crate::paint::{CacheHint, GroupKind, LayerNodeKind, PaintOp, RenderProfile};
    if tree.profile != RenderProfile::Screen {
        return false;
    }
    let mut stack = vec![&tree.root];
    while let Some(node) = stack.pop() {
        match &node.kind {
            // Empty headers and footers carry a static hint but draw nothing.
            LayerNodeKind::Group { children, .. } if children.is_empty() => continue,
            LayerNodeKind::Group {
                cache_hint: CacheHint::None,
                group_kind:
                    GroupKind::Generic | GroupKind::Body | GroupKind::Column(_) | GroupKind::TextLine(_),
                children,
            } => stack.extend(children),
            LayerNodeKind::ClipRect { child, .. } => stack.push(child),
            LayerNodeKind::Leaf { ops }
                if ops.iter().all(|op| match op {
                    PaintOp::PageBackground { background, .. } => {
                        background.image.is_none()
                            && background.gradient.is_none()
                            && background.border_color.is_none()
                    }
                    // Font fallback can synthesize bold during replay. Its
                    // one-device-pixel stroke floor depends on the target scale.
                    PaintOp::TextRun {
                        paint_transform: None,
                        run,
                        ..
                    } => run.rotation == 0.0 && run.style.outline_type == 0 && !run.style.bold,
                    _ => false,
                }) => {}
            _ => return false,
        }
    }
    true
}

impl SkiaPagePicture {
    pub(crate) fn accepts_other_scales(&self) -> bool {
        self.logical
    }

    pub(crate) fn set_playback_scale(&mut self, scale: f32) {
        if self.logical {
            self.playback_scale = scale;
        }
    }
    pub(crate) fn estimated_bytes(&self) -> usize {
        self.bytes
    }

    pub(crate) fn rasterize(&self, bounds: SkiaTileBounds) -> LayerRenderResult<PreparedSkiaTile> {
        bounds.paint(self.clear, |canvas| {
            if self.playback_scale != 1.0 {
                canvas.scale((self.playback_scale, self.playback_scale));
            }
            self.picture.playback(canvas);
            Ok(())
        })
    }
}

impl SkiaTileReplay<'_> {
    /// Record in scaled page pixels unless every operation can be replayed
    /// in page units. Preserve the full page bounds for the spatial index.
    pub(crate) fn record(
        &self,
        plan: SkiaTilePlan,
        resource_limit: usize,
    ) -> LayerRenderResult<Option<SkiaPagePicture>> {
        let scale = self.options.scale as f32;
        let resources = super::cache::picture_resource_bytes(self.tree, scale);
        // Preserve viewport culling on large embedded images. Recording those
        // would eagerly decode even resources outside the requested tiles.
        if resources > resource_limit {
            return Ok(None);
        }
        let logical = logical_recording(self.tree);
        let bounds = if logical {
            Rect::from_wh(
                self.tree.page_width.ceil() as f32,
                self.tree.page_height.ceil() as f32,
            )
        } else {
            Rect::from_wh(
                plan.region.page_width() as f32,
                plan.region.page_height() as f32,
            )
        };
        let record_scale = if logical { 1.0 } else { scale };
        let mut recorder = PictureRecorder::new();
        let canvas = recorder.begin_recording(bounds, true);
        if record_scale != 1.0 {
            canvas.scale((record_scale, record_scale));
        }
        self.renderer.render_prepared_raster(
            canvas,
            self.tree,
            record_scale,
            Some(&self.preparation),
        )?;
        let picture = recorder
            .finish_recording_as_picture(None)
            .ok_or_else(|| HwpError::RenderError("Skia page picture recording failed".into()))?;
        Ok(Some(SkiaPagePicture {
            logical,
            playback_scale: if logical { scale } else { 1.0 },
            bytes: picture
                .approximate_bytes_used()
                .saturating_add(resources)
                .saturating_add(std::mem::size_of::<SkiaPagePicture>()),
            picture,
            clear: clear_color(self.options),
        }))
    }

    pub(crate) fn rasterize(&self, bounds: SkiaTileBounds) -> LayerRenderResult<PreparedSkiaTile> {
        self.renderer
            .prepare_tile(self.tree, bounds, self.options, &self.preparation)
    }
}
