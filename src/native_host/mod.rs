//! 브라우저 없이 문서와 렌더러의 수명을 유지하는 opt-in host 계층.
//!
//! 문서 엔진의 편집 정책은 바꾸지 않는다. 세션은 생성한 스레드에서 사용하며
//! 페이지 좌표는 기존 layer tree의 96-DPI 논리 좌표를 그대로 사용한다.

pub mod accessibility;
pub mod clipboard;
pub mod commands;
pub mod document_query;
pub mod editable_object;
pub mod editor;
pub mod fonts;
pub mod form_control;
#[cfg(all(feature = "native-skia-d3d", target_os = "windows"))]
pub mod gpu_d3d;
#[cfg(all(
    feature = "native-skia-gl",
    any(target_os = "linux", target_os = "android")
))]
pub mod gpu_gl;
#[cfg(all(
    feature = "native-skia-metal",
    any(target_os = "macos", target_os = "ios")
))]
pub mod gpu_metal;
#[cfg(any(
    all(
        feature = "native-skia-gl",
        any(target_os = "linux", target_os = "android")
    ),
    all(
        feature = "native-skia-metal",
        any(target_os = "macos", target_os = "ios")
    ),
    all(feature = "native-skia-d3d", target_os = "windows"),
))]
pub(crate) mod gpu_tiles;
pub mod header_footer;
#[cfg(feature = "native-skia")]
mod live_pdf;
pub mod memo_edit;
pub mod object_arrange;
mod object_deletion;
pub mod page_border_fill;
pub mod page_setup;
pub mod paragraph_style;
pub mod picture_object;
pub mod presentation;
pub mod reference_edit;
#[cfg(feature = "native-skia")]
pub mod region_cache;
pub mod render_snapshot;
pub mod runtime;
pub mod save;
pub mod search;
pub mod section_edit;
pub mod story_edit;
pub mod style_edit;
pub mod table_cell_selection;
pub mod table_grid;
pub mod table_object;
pub mod table_tools;
pub mod typing_edit;
pub mod view;
mod viewport;
pub mod watermark_edit;

use std::marker::PhantomData;
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::{DocumentCore, HwpError};

pub const MAX_DOCUMENT_BYTES: usize = 128 * 1024 * 1024;
/// Bound a pageSizes completion to 4 KiB of unscaled screen geometry.
pub const MAX_PAGE_SIZES: u32 = 256;
pub const MAX_FRAME_PIXELS: u64 = 16 * 1024 * 1024;
pub const MAX_PATCH_PIXELS: u64 = 1024 * 1024;
pub const MAX_PATCH_DIMENSION: i32 = 4096;
pub const MAX_RENDER_CACHE_ENTRIES: usize = 64;
pub const MAX_RENDER_CACHE_BYTES: usize = 8 * 1024 * 1024;

/// Placement of recognized PDF body text, requested explicitly by a host.
/// Omitting it keeps the format auto-detection and the importer's default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativePdfImportLayout {
    /// Positioned text boxes that keep the source page geometry.
    Fidelity,
    /// Recognized body paragraphs become the section's editable text flow.
    Editable,
}

/// The `pdfLayout` spellings this build accepts; empty without `pdf-import`.
pub fn pdf_import_layouts() -> &'static [&'static str] {
    if cfg!(feature = "pdf-import") {
        &["fidelity", "editable"]
    } else {
        &[]
    }
}

#[derive(Debug)]
pub enum NativeHostError {
    InvalidArgument(String),
    LimitExceeded(String),
    Unsupported(String),
    FeatureDisabled,
    StaleRevision {
        expected: u64,
        actual: u64,
    },
    Core(HwpError),
    #[cfg(feature = "native-skia")]
    DirectPdf(crate::renderer::pdf::DirectPdfFailure),
}

impl From<crate::document_core::native_interaction::NativeInteractionError> for NativeHostError {
    fn from(error: crate::document_core::native_interaction::NativeInteractionError) -> Self {
        use crate::document_core::native_interaction::NativeInteractionError;
        match error {
            NativeInteractionError::InvalidInput(message) => Self::InvalidArgument(message.into()),
            NativeInteractionError::InvalidPosition(message) => Self::InvalidArgument(message),
            NativeInteractionError::Unsupported(message) => Self::Unsupported(message.into()),
            NativeInteractionError::InvalidCoreResult(message) => {
                Self::Core(HwpError::RenderError(message))
            }
            NativeInteractionError::Core(error) => Self::Core(error),
        }
    }
}

impl From<HwpError> for NativeHostError {
    fn from(error: HwpError) -> Self {
        match error {
            HwpError::ResourceLimit(message) => Self::LimitExceeded(message),
            other => Self::Core(other),
        }
    }
}

impl std::fmt::Display for NativeHostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidArgument(message)
            | Self::LimitExceeded(message)
            | Self::Unsupported(message) => f.write_str(message),
            Self::FeatureDisabled => f.write_str("native-skia feature is required"),
            Self::StaleRevision { expected, actual } => {
                write!(f, "expected revision {expected}, current revision {actual}")
            }
            Self::Core(error) => error.fmt(f),
            #[cfg(feature = "native-skia")]
            Self::DirectPdf(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for NativeHostError {}

impl NativeHostError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidArgument(_) => "invalidArgument",
            Self::LimitExceeded(_) => "limitExceeded",
            Self::Unsupported(_) => "unsupported",
            Self::FeatureDisabled => "featureDisabled",
            Self::StaleRevision { .. } => "staleRevision",
            Self::Core(_) => "documentError",
            #[cfg(feature = "native-skia")]
            Self::DirectPdf(_) => "documentError",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePageSize {
    pub width: f64,
    pub height: f64,
}

impl NativePageSize {
    fn from_page(page: &crate::renderer::pagination::PageContent) -> Self {
        Self {
            width: page.layout.page_width,
            height: page.layout.page_height,
        }
    }
}

fn page_sizes_end(first_page: u32, page_count: u32) -> Option<u32> {
    if !(1..=MAX_PAGE_SIZES).contains(&page_count) {
        return None;
    }
    first_page.checked_add(page_count)
}

/// RGBA8 premultiplied, sRGB, 위에서 아래로 저장한 프레임.
/// `pixels.stride`를 사용하며 픽셀은 세션보다 오래 소유할 수 있다.
pub struct NativeFrame {
    pub pixels: crate::renderer::raster_pixels::RasterPixels,
    pub revision: u64,
    pub font_generation: u64,
    /// 확대된 전체 페이지 픽셀 격자에서 이 버퍼의 왼쪽 위 원점.
    pub origin_x: i32,
    pub origin_y: i32,
}

pub struct NativeDocumentSession {
    pub(super) core: DocumentCore,
    revision: u64,
    font_generation: u64,
    layout_generation: u64,
    fonts: fonts::NativeFontState,
    // Explicit immutable inputs, independent of the renderer's native copies.
    // Snapshots share these bytes without reopening the caller's font paths.
    font_data: std::sync::Arc<[Vec<u8>]>,
    saved_revision: Option<u64>,
    pending_save: Option<save::PendingSaveCheckpoint>,
    search_index: std::cell::RefCell<Option<search::SearchIndex>>,
    search_index_builds: std::cell::Cell<u64>,
    #[cfg(feature = "native-skia")]
    renderer: std::cell::OnceCell<crate::renderer::skia::SkiaLayerRenderer>,
    #[cfg(feature = "native-skia")]
    region_cache: std::cell::RefCell<region_cache::NativeRegionCache>,
    // feature가 꺼진 빌드도 같은 스레드 소유권 계약을 지킨다.
    _thread_affinity: PhantomData<Rc<()>>,
}

impl NativeDocumentSession {
    pub fn from_core(core: DocumentCore) -> Self {
        let fonts = fonts::NativeFontState::from_environment(core.font_environment().cloned());
        #[cfg(feature = "native-skia")]
        let (core, renderer) = {
            let mut core = core;
            let renderer = crate::renderer::skia::SkiaLayerRenderer::new()
                .with_cache_limits(MAX_RENDER_CACHE_ENTRIES, MAX_RENDER_CACHE_BYTES);
            // 공급을 확인하지 못하면 원본 HFT 메트릭을 유지한다.
            let _ = runtime::NativeOpenTimings::measure(
                |t| &mut t.font_preparation,
                || renderer.prepare_native_otf_fonts(&mut core),
            );
            (core, std::cell::OnceCell::from(renderer))
        };
        Self {
            core,
            revision: 0,
            font_generation: 0,
            layout_generation: 0,
            fonts,
            font_data: std::sync::Arc::from(Vec::<Vec<u8>>::new()),
            saved_revision: None,
            pending_save: None,
            search_index: std::cell::RefCell::new(None),
            search_index_builds: std::cell::Cell::new(0),
            #[cfg(feature = "native-skia")]
            renderer,
            #[cfg(feature = "native-skia")]
            region_cache: std::cell::RefCell::new(region_cache::NativeRegionCache::default()),
            _thread_affinity: PhantomData,
        }
    }

    pub fn new_blank() -> Result<Self, NativeHostError> {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native()?;
        Ok(Self::from_core(core))
    }

    fn validate_open_input(bytes: &[u8], password: Option<&[u8]>) -> Result<(), NativeHostError> {
        if bytes.is_empty() {
            return Err(NativeHostError::InvalidArgument("empty document".into()));
        }
        if bytes.len() > MAX_DOCUMENT_BYTES || password.is_some_and(|p| p.len() > 4096) {
            return Err(NativeHostError::LimitExceeded(
                "document or password exceeds limit".into(),
            ));
        }
        Ok(())
    }

    pub fn open_bytes(bytes: &[u8], password: Option<&[u8]>) -> Result<Self, NativeHostError> {
        Self::validate_open_input(bytes, password)?;
        let mut core = DocumentCore::new_empty();
        core.load_bytes(bytes, password)?;
        let mut session = Self::from_core(core);
        session.saved_revision = Some(0);
        Ok(session)
    }

    /// Import a PDF with an explicit body layout. The input must carry the PDF
    /// signature: a host that names a layout never falls back to another format.
    /// The source PDF is not a save target, so the host chooses a new path.
    pub fn open_pdf_bytes(
        bytes: &[u8],
        password: Option<&[u8]>,
        layout: NativePdfImportLayout,
    ) -> Result<Self, NativeHostError> {
        if bytes.is_empty() {
            return Err(NativeHostError::InvalidArgument("empty document".into()));
        }
        if bytes.len() > MAX_DOCUMENT_BYTES || password.is_some_and(|p| p.len() > 4096) {
            return Err(NativeHostError::LimitExceeded(
                "document or password exceeds limit".into(),
            ));
        }
        if crate::parser::detect_format(bytes) != crate::parser::FileFormat::Pdf {
            return Err(NativeHostError::InvalidArgument(
                "pdfLayout requires a PDF document".into(),
            ));
        }
        #[cfg(feature = "pdf-import")]
        {
            let password = password
                .map(|bytes| {
                    std::str::from_utf8(bytes).map(str::to_owned).map_err(|_| {
                        NativeHostError::InvalidArgument("PDF password must be UTF-8".into())
                    })
                })
                .transpose()?;
            let options = crate::parser::pdf::PdfImportOptions {
                password,
                layout: match layout {
                    NativePdfImportLayout::Fidelity => {
                        crate::parser::pdf::PdfImportLayout::Fidelity
                    }
                    NativePdfImportLayout::Editable => {
                        crate::parser::pdf::PdfImportLayout::Editable
                    }
                },
                ..Default::default()
            };
            let core = DocumentCore::from_pdf_bytes(bytes, &options)?;
            let mut session = Self::from_core(core);
            session.saved_revision = Some(0);
            Ok(session)
        }
        #[cfg(not(feature = "pdf-import"))]
        {
            let _ = layout;
            Err(NativeHostError::Unsupported(
                "PDF import is not included in this build".into(),
            ))
        }
    }

    /// Open an explicitly chosen recovery payload as an unsaved document.
    /// The recovery artifact is not a user save checkpoint or a source path.
    pub fn open_recovery_bytes(bytes: &[u8]) -> Result<Self, NativeHostError> {
        let mut session = Self::open_bytes(bytes, None)?;
        session.saved_revision = None;
        Ok(session)
    }

    pub fn document(&self) -> &DocumentCore {
        &self.core
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn font_generation(&self) -> u64 {
        self.font_generation
    }

    pub fn is_frame_current(&self, revision: u64, font_generation: u64) -> bool {
        self.revision == revision && self.font_generation == font_generation
    }

    /// Relieve memory pressure without changing the document, its revision
    /// or frame validity. Live snapshots keep their own references.
    pub fn clear_caches(&self) {
        *self.search_index.borrow_mut() = None;
        self.core.clear_render_caches();
        #[cfg(feature = "native-skia")]
        self.region_cache.borrow_mut().invalidate();
        #[cfg(feature = "native-skia")]
        if let Some(renderer) = self.renderer.get() {
            renderer.clear_caches();
        }
    }

    #[cfg(feature = "native-skia")]
    pub fn cache_stats(&self) -> crate::renderer::skia::NativeSkiaCacheStats {
        self.renderer
            .get()
            .map(|renderer| renderer.cache_stats())
            .unwrap_or_default()
    }

    pub(super) fn did_mutate(&mut self) -> Result<u64, NativeHostError> {
        self.did_mutate_with_affected_page(None)
    }

    fn did_mutate_with_affected_page(
        &mut self,
        affected_page: Option<u32>,
    ) -> Result<u64, NativeHostError> {
        self.revision = self
            .revision
            .checked_add(1)
            .ok_or_else(|| NativeHostError::LimitExceeded("document revision exhausted".into()))?;
        *self.search_index.get_mut() = None;
        #[cfg(feature = "native-skia")]
        {
            // Page generations cover both local edits and broader layout changes.
            // Frame publication still checks the document revision.
            self.region_cache
                .get_mut()
                .discard_changed_pages(&self.core);
            if affected_page.is_none() {
                if let Some(renderer) = self.renderer.get() {
                    renderer.clear_caches();
                }
            }
        }
        #[cfg(not(feature = "native-skia"))]
        let _ = affected_page;
        Ok(self.revision)
    }

    pub fn check_revision(&self, expected: u64) -> Result<(), NativeHostError> {
        if expected != self.revision {
            return Err(NativeHostError::StaleRevision {
                expected,
                actual: self.revision,
            });
        }
        Ok(())
    }

    fn check_page_geometry(&self, page: u32) -> Result<(), NativeHostError> {
        self.check_page(page)?;
        self.core.require_portable_metrics()?;
        if let Some(error) = &self.core.body_page_field_error {
            return Err(crate::HwpError::RenderError(error.clone()).into());
        }
        Ok(())
    }

    pub fn page_size(&self, page: u32) -> Result<NativePageSize, NativeHostError> {
        self.check_page_geometry(page)?;
        let (page, _, _) = self.core.find_page(page)?;
        Ok(NativePageSize::from_page(page))
    }

    /// Read a complete range in physical page order, in the same 96-DPI
    /// screen coordinates as `page_size`. Skip whole sections before the range.
    pub fn page_sizes(
        &self,
        first_page: u32,
        page_count: u32,
    ) -> Result<Box<[NativePageSize]>, NativeHostError> {
        let end = page_sizes_end(first_page, page_count)
            .ok_or_else(|| NativeHostError::InvalidArgument("invalid page size range".into()))?;
        self.check_page_geometry(end - 1)?;
        let mut skip = first_page as usize;
        let count = page_count as usize;
        let mut sizes = Vec::with_capacity(count);
        for section in &self.core.pagination {
            if skip >= section.pages.len() {
                skip -= section.pages.len();
                continue;
            }
            let pages = &section.pages[skip..];
            let take = pages.len().min(count - sizes.len());
            sizes.extend(pages[..take].iter().map(NativePageSize::from_page));
            if sizes.len() == count {
                return Ok(sizes.into_boxed_slice());
            }
            skip = 0;
        }
        // An empty core reports at least one logical page before pagination.
        Err(HwpError::PageOutOfRange(first_page + sizes.len() as u32).into())
    }

    fn check_page(&self, page: u32) -> Result<(), NativeHostError> {
        if page >= self.core.page_count() {
            return Err(NativeHostError::InvalidArgument(
                "page index out of range".into(),
            ));
        }
        Ok(())
    }

    pub fn render_page(&self, page: u32, scale: f64) -> Result<NativeFrame, NativeHostError> {
        self.check_page(page)?;
        Self::check_scale(scale)?;
        #[cfg(feature = "native-skia")]
        {
            use crate::renderer::layer_renderer::RasterRenderOptions;
            let tree = self.core.build_page_layer_tree_shared_with_profile(
                page,
                crate::paint::RenderProfile::Screen,
            )?;
            let pixels = self
                .renderer()
                .for_shared_page(&tree)
                .render_pixels_with_options(
                    &tree,
                    RasterRenderOptions {
                        scale,
                        max_pixels: MAX_FRAME_PIXELS,
                        transparent: false,
                        ..Default::default()
                    },
                )?;
            Ok(NativeFrame {
                pixels,
                revision: self.revision,
                font_generation: self.font_generation,
                origin_x: 0,
                origin_y: 0,
            })
        }
        #[cfg(not(feature = "native-skia"))]
        Err(NativeHostError::FeatureDisabled)
    }

    pub fn render_region(
        &self,
        page: u32,
        region: crate::renderer::raster_pixels::RasterRegion,
        scale: f64,
    ) -> Result<NativeFrame, NativeHostError> {
        self.check_page(page)?;
        Self::check_scale(scale)?;
        #[cfg(feature = "native-skia")]
        {
            self.render_region_cached(page, region, scale)
        }
        #[cfg(not(feature = "native-skia"))]
        {
            let _ = region;
            Err(NativeHostError::FeatureDisabled)
        }
    }

    /// Render a small transient patch for interactive editing. The origin is
    /// on the same device-pixel grid as full detail. Its guarded translation
    /// can affect antialiasing; subsequent detail uses the caller's usual path.
    pub fn render_patch(
        &self,
        page: u32,
        region: crate::renderer::raster_pixels::RasterRegion,
        scale: f64,
    ) -> Result<NativeFrame, NativeHostError> {
        self.check_page(page)?;
        Self::check_scale(scale)?;
        region.pixel_window(scale, MAX_PATCH_DIMENSION, MAX_PATCH_PIXELS)?;
        #[cfg(feature = "native-skia")]
        {
            self.render_patch_region(page, region, scale)
        }
        #[cfg(not(feature = "native-skia"))]
        Err(NativeHostError::FeatureDisabled)
    }

    /// Opt-in fixed-grid rendering for large pages and high scales.
    /// The full-page exact-crop API remains available through `render_region`.
    pub fn render_tiled_region(
        &self,
        page: u32,
        region: crate::renderer::raster_pixels::RasterRegion,
        scale: f64,
    ) -> Result<NativeFrame, NativeHostError> {
        self.check_page(page)?;
        Self::check_scale(scale)?;
        #[cfg(feature = "native-skia")]
        {
            self.render_tiled_region_cached(page, region, scale)
        }
        #[cfg(not(feature = "native-skia"))]
        {
            let _ = region;
            Err(NativeHostError::FeatureDisabled)
        }
    }

    #[cfg(feature = "native-skia")]
    fn renderer(&self) -> &crate::renderer::skia::SkiaLayerRenderer {
        self.renderer.get_or_init(|| {
            crate::renderer::skia::SkiaLayerRenderer::new()
                .with_cache_limits(MAX_RENDER_CACHE_ENTRIES, MAX_RENDER_CACHE_BYTES)
        })
    }

    fn check_scale(scale: f64) -> Result<(), NativeHostError> {
        if !scale.is_finite() || scale <= 0.0 || scale > 64.0 {
            return Err(NativeHostError::InvalidArgument(
                "scale must be finite and in (0, 64]".into(),
            ));
        }
        Ok(())
    }
}
