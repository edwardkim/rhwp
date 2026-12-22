//! Native Skia layer renderer.
//!
//! This module is available only with the `native-skia` feature.

mod anisotropic_image;
mod cache;
mod culling;
mod diagnostics;
mod equation_conv;
mod equation_glyph;
mod fill;
mod fill_shader;
mod font_catalog;
mod font_lookup;
mod font_observation;
mod font_program;
mod glyph_replay;
mod hatch_shader;
mod image_cache;
mod image_conv;
mod image_coverage;
mod image_effect;
mod image_normalize;
mod jpeg_preview;
mod legacy_font_outline;
mod line_replay;
mod metafile_print;
mod pdf_fonts;
pub(crate) mod pdf_image;
mod placeholder_replay;
mod prepared_page;
mod print_image_sampling;
mod raster_encode;
mod rectangle_fill;
mod region_plan;
mod renderer;
mod replay_policy;
mod surface;
mod svg_bitmap_mask;
mod svg_vector;
mod synthetic_typeface;
mod text_replay;
mod text_shaping;
mod tiled_region;

pub use cache::{NativeSkiaCacheStats, NativeSkiaCacheUsage};
pub use font_observation::{NativeFontFallbackRecord, NativeFontFallbackReport};
#[doc(hidden)]
pub use font_program::with_copied_font_programs;
pub use prepared_page::PreparedSkiaPage;
pub use region_plan::SkiaRegionPlan;
pub use renderer::{
    native_skia_glyph_run_replay_proof, NativeGlyphPreparationFailure,
    NativeGlyphReplayRejectReport, NativeGlyphRunReplayProof, NativeGlyphRunReplayProofReason,
    SkiaLayerRenderer,
};

pub use surface::SkiaSurfaceRenderOptions;
pub use tiled_region::SkiaTilePlan;
pub(crate) use tiled_region::{PreparedSkiaTile, SkiaPagePicture, SkiaTileBounds};
