//! Borrowed host targets, including GPU-backed Skia surfaces.

use skia_safe::{AutoCanvasRestore, Canvas, Matrix, PictureRecorder, Rect, Surface};

use super::renderer::colorref_to_skia;
use super::SkiaLayerRenderer;
use crate::error::HwpError;
use crate::model::ColorRef;
use crate::paint::PageLayerTree;
use crate::renderer::layer_renderer::LayerRenderResult;

/// Placement of a page on a host-owned Skia canvas.
///
/// Placement composes with the canvas's existing affine transform and clip.
/// `origin_x`/`origin_y` are in its current local units, before `scale` maps
/// page CSS pixels to those units. The page rectangle is always clipped even
/// when the tree disables its internal body/cell clips.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkiaSurfaceRenderOptions {
    pub scale: f64,
    pub origin_x: f64,
    pub origin_y: f64,
    /// Optional opaque COLORREF page background. `None` preserves the target.
    pub background_color: Option<ColorRef>,
}

impl Default for SkiaSurfaceRenderOptions {
    fn default() -> Self {
        Self {
            scale: 1.0,
            origin_x: 0.0,
            origin_y: 0.0,
            background_color: None,
        }
    }
}

impl SkiaLayerRenderer {
    /// Replay directly into a host-owned surface, with strict resource errors.
    ///
    /// This delegates to [`Self::render_to_canvas_strict`]. It neither allocates
    /// a destination surface nor reads back its pixels, flushes a GPU context,
    /// submits work, or presents a frame. The host owns those operations and
    /// must keep the surface's context alive and usable on the calling thread.
    pub fn render_to_surface_strict(
        &self,
        surface: &mut Surface,
        tree: &PageLayerTree,
        options: SkiaSurfaceRenderOptions,
    ) -> LayerRenderResult<()> {
        self.render_to_canvas_strict(surface.canvas(), tree, options)
    }

    /// Replay a page into a borrowed canvas without a final CPU RGBA readback.
    ///
    /// The existing affine transform and clip are respected. Matrix, clip, and
    /// save count are restored on success and error. Geometry, transform, and
    /// text-contract errors are rejected before any target pixels are changed.
    /// Perspective, singular, non-finite, and unrepresentable transforms fail.
    /// The largest device scale controls resolution-dependent SVG fallbacks.
    ///
    /// This uses the same ordered paint replay as CPU raster/PDF, with the PDF
    /// path's strict resource policy: missing/undecodable images and failed SVG
    /// raster fallbacks return an error instead of the CPU raster placeholder.
    /// Replay is **not atomic**: a late resource error can leave earlier paint
    /// and the requested background in the target. Hosts requiring atomic
    /// frames can use [`Self::render_to_canvas_atomic`] or publish their own scratch surface.
    ///
    /// GPU-backed surfaces can consume this directly when the host enables a
    /// compatible skia-safe backend. Some individual resources still use CPU
    /// raster fallbacks; this is not a promise that every paint operation runs
    /// on a GPU. Context creation, synchronization, and presentation stay with
    /// the host. No backend feature is enabled implicitly.
    pub fn render_to_canvas_strict(
        &self,
        canvas: &Canvas,
        tree: &PageLayerTree,
        options: SkiaSurfaceRenderOptions,
    ) -> LayerRenderResult<()> {
        self.render_to_canvas_strict_counted(canvas, tree, options, None)
            .map(|_| ())
    }

    /// Record a strict page and draw it only if recording succeeds.
    ///
    /// See [`Self::render_to_canvas_atomic`] for the memory and error guarantees.
    pub fn render_to_surface_atomic(
        &self,
        surface: &mut Surface,
        tree: &PageLayerTree,
        options: SkiaSurfaceRenderOptions,
    ) -> LayerRenderResult<()> {
        self.render_to_canvas_atomic(surface.canvas(), tree, options)
    }

    /// Keep the prior frame, including its background, on any returned error.
    ///
    /// This uses the same strict resource and device scale policy as
    /// [`Self::render_to_canvas_strict`]. It holds one page of drawing commands
    /// and their resources until replay. The host still owns GPU submission,
    /// device loss handling and presentation. No GPU work is synchronized here.
    pub fn render_to_canvas_atomic(
        &self,
        canvas: &Canvas,
        tree: &PageLayerTree,
        options: SkiaSurfaceRenderOptions,
    ) -> LayerRenderResult<()> {
        let host = HostPage::new(canvas, tree, options)?;
        let mut recorder = PictureRecorder::new();
        let recording = recorder.begin_recording(host.device_bounds, false);
        // Keep resolution-dependent paints in the same device coordinates as
        // direct replay. The host clip remains on the destination canvas.
        recording.concat(&canvas.local_to_device_as_3x3());
        self.render_page_to_canvas_strict(canvas, tree, host.raster_scale, false, || {
            host.prepare(recording, None)
        })?;
        let picture = recorder
            .finish_recording_as_picture(None)
            .ok_or_else(|| HwpError::RenderError("Skia host page recording failed".into()))?;

        let _restore = AutoCanvasRestore::guard(canvas, true);
        canvas.reset_matrix();
        canvas.draw_picture(&picture, None, None);
        Ok(())
    }

    // Only the GL tile presenter supplies a clip in canonical device pixels.
    // Record the entire page per plane, then apply that clip at playback.
    pub(crate) fn render_to_canvas_strict_counted(
        &self,
        canvas: &Canvas,
        tree: &PageLayerTree,
        options: SkiaSurfaceRenderOptions,
        tile_clip: Option<Rect>,
    ) -> LayerRenderResult<usize> {
        let host = HostPage::new(canvas, tree, options)?;
        let _restore = AutoCanvasRestore::guard(canvas, true);
        // Shared replay validates first, before the host transform, clip or clear.
        self.render_page_to_canvas_strict(
            canvas,
            tree,
            host.raster_scale,
            tile_clip.is_some(),
            || host.prepare(canvas, tile_clip),
        )
    }
}

struct HostPage {
    page: Rect,
    placement: Matrix,
    device_bounds: Rect,
    raster_scale: f32,
    background_color: Option<ColorRef>,
}

impl HostPage {
    fn new(
        canvas: &Canvas,
        tree: &PageLayerTree,
        options: SkiaSurfaceRenderOptions,
    ) -> LayerRenderResult<Self> {
        let invalid = || HwpError::RenderError("invalid Skia host surface geometry".into());
        let scale = options.scale as f32;
        let origin_x = options.origin_x as f32;
        let origin_y = options.origin_y as f32;
        let width = tree.page_width as f32;
        let height = tree.page_height as f32;
        if [
            options.scale,
            options.origin_x,
            options.origin_y,
            tree.page_width,
            tree.page_height,
        ]
        .into_iter()
        .any(|value| !value.is_finite())
            || [scale, origin_x, origin_y, width, height]
                .into_iter()
                .any(|value| !value.is_finite())
            || scale <= 0.0
            || width <= 0.0
            || height <= 0.0
        {
            return Err(invalid());
        }
        let page = Rect::from_wh(width, height);
        let placement = Matrix::scale_translate((scale, scale), (origin_x, origin_y));
        let device = Matrix::concat(&canvas.local_to_device_as_3x3(), &placement);
        let fallback_raster_scale = device.max_scale();
        let (device_page, _) = device.map_rect(page);
        if !device.is_finite()
            || device.has_perspective()
            || !device.min_scale().is_finite()
            || device.min_scale() <= 0.0
            || !fallback_raster_scale.is_finite()
            || fallback_raster_scale <= 0.0
            || !device_page.is_finite()
            || device_page.is_empty()
        {
            return Err(invalid());
        }
        Ok(Self {
            page,
            placement,
            device_bounds: device_page,
            raster_scale: fallback_raster_scale,
            background_color: options.background_color,
        })
    }

    fn prepare<'a>(&self, canvas: &'a Canvas, tile_clip: Option<Rect>) -> &'a Canvas {
        if let Some(clip) = tile_clip {
            canvas.clip_rect(clip, None, false);
        }
        canvas.concat(&self.placement);
        canvas.clip_rect(self.page, None, false);
        if let Some(color) = self.background_color {
            canvas.clear(colorref_to_skia(color, 1.0));
        }
        canvas
    }
}
