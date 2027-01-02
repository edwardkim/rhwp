//! PDF renderers.
//!
//! The compatibility backend converts SVG output with svg2pdf/pdf-writer. The
//! opt-in direct backend records PageLayerTree replay into a Skia PDF canvas.
//! Both backends support single and multiple pages and are native-only.

// 같은 판정 소스를 각 usvg 버전이 실제 선택한 face에 적용한다.
use usvg as style_usvg;

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) use super::pdf_outline::PdfHeadingTags;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use super::pdf_outline::PdfOutlineEntry;

#[cfg(not(target_arch = "wasm32"))]
#[path = "pdf_synthetic_bold.rs"]
mod synthetic_bold;
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub use synthetic_bold::{prepare_svg_with_synthetic_bold, PdfBoldReport};

#[cfg(not(target_arch = "wasm32"))]
#[path = "pdf_synthetic_italic.rs"]
mod synthetic_italic;
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub use synthetic_italic::{parse_svg_with_synthetic_italic, PdfItalicReport};

/// Native PDF implementation selected by callers such as `export-pdf`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PdfBackend {
    /// Existing PageRenderTree/layered SVG -> svg2pdf compatibility path.
    #[default]
    CompatibilitySvg,
    /// PageLayerTree -> Skia PDF recording path. Requires `native-skia`.
    DirectLayer,
}

#[cfg(not(target_arch = "wasm32"))]
impl PdfBackend {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "svg" | "compat" | "compat-svg" | "compatibility" => Some(Self::CompatibilitySvg),
            "direct" | "direct-layer" | "layer" | "layer-skia" | "skia" => Some(Self::DirectLayer),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::CompatibilitySvg => "svg",
            Self::DirectLayer => "direct",
        }
    }
}

/// Options specific to direct PageLayerTree PDF recording.
#[cfg(not(target_arch = "wasm32"))]
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub struct DirectPdfExportOptions {
    /// Font directories loaded into the native Skia font manager.
    pub font_paths: Vec<std::path::PathBuf>,
    /// Raster resolution for effects that the PDF canvas cannot record as vectors.
    /// Placed pictures keep their original samples and are not resampled to it.
    pub raster_dpi: f32,
    /// Try vector paths for the checked static SVG subset. Fallbacks retain
    /// strict resource checks and use raster_dpi for fragments or the
    /// canvas transform and existing image sampling limits for placed SVGs.
    pub vector_svg: bool,
    /// Export the reading order as structure tags: headings, paragraphs,
    /// lists, tables with merged and nested cells, notes, text boxes, captions,
    /// form controls, links, and described pictures and equations. Running
    /// headers, footers and decoration become artifacts. Undescribed pictures
    /// stay unmarked. Raw layer trees without a document yield only supported
    /// paragraphs and rectangular tables, or headings when they have an outline.
    /// The document title, XMP metadata and link descriptions accompany them.
    /// This is not a claim of PDF/UA conformance; see `pdf_ua`.
    pub tagged_content: bool,
    /// Tag the content and identify the file as PDF/UA-1. The export fails and
    /// lists every reason when a title, a language, a description or a place in
    /// the reading order is missing. Whether the order and the descriptions
    /// make sense still needs a person. Cannot be combined with `pdf_a_metadata`.
    pub pdf_ua: bool,
    /// BCP 47 language of the text. When omitted, a tagged document that
    /// contains Hangul is `ko-KR`, and any other document has no language.
    pub language: Option<String>,
    /// Optional document metadata. Tagged output falls back to the title in the
    /// document properties, then to the first heading.
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    /// Explicit UTC creation time, years 0001..=9999, whole seconds only.
    /// Omitted by default. The exporter never fills this from the local clock.
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Explicit UTC last modification time with the same limits as `created_at`.
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Request Skia's PDF/A-2b metadata (XMP, UUID and sRGB output intent).
    /// The generated UUID makes output non-reproducible even with fixed dates.
    /// Off by default. This does not check or guarantee PDF/A conformance.
    pub pdf_a_metadata: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for DirectPdfExportOptions {
    fn default() -> Self {
        Self {
            font_paths: Vec::new(),
            raster_dpi: 144.0,
            vector_svg: false,
            tagged_content: false,
            pdf_ua: false,
            language: None,
            title: None,
            author: None,
            subject: None,
            keywords: None,
            created_at: None,
            modified_at: None,
            pdf_a_metadata: false,
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
impl DirectPdfExportOptions {
    pub(crate) fn wants_tags(&self) -> bool {
        self.tagged_content || self.pdf_ua
    }
}

/// Limits for static direct-PDF inspection. Values are clamped to the documented
/// hard bounds, including zero (which becomes one).
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectPdfPreflightLimits {
    /// Stored issues: 1..=4096, default 256.
    pub max_issues: usize,
    /// Visited pages, layer nodes, and paint operations combined:
    /// 1..=1_000_000, default 100_000.
    pub max_work_items: usize,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
impl Default for DirectPdfPreflightLimits {
    fn default() -> Self {
        Self {
            max_issues: 256,
            max_work_items: 100_000,
        }
    }
}

/// Stable static rejection codes. Callers must not classify human messages.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DirectPdfPreflightReason {
    EmptyDocument,
    InvalidRasterDpi,
    InvalidPageWidth,
    InvalidPageHeight,
    PageWidthTooLarge,
    PageHeightTooLarge,
    InvalidLayerBounds,
    InvalidClipBounds,
    InvalidPaintBounds,
    InvalidTextClipPath,
    UnsupportedLineStyle,
    InvalidStrokeWidth,
    InvalidArrowSize,
    InvalidArrowGeometry,
    InvalidConnectorShaft,
    UnsupportedArrowTangent,
    InvalidRotation,
    UnsupportedGradientType,
    GradientColorCountOutOfRange,
    InvalidGradientStops,
    InvalidGradientBounds,
    InvalidExpandedGradientStops,
    InvalidGradientAxis,
    InvalidRadialGradientCenter,
    InvalidRadialGradientCircle,
    InvalidConicalGradientCenter,
    UnsupportedPatternFill,
    UnsupportedShapeShadow,
    InvalidOpacity,
    UnsupportedImageFormat,
    InvalidImagePayload,
    InvalidBackgroundBorderWidth,
    UnsupportedBlackWhiteAdjustment,
    UnsupportedImageWatermark,
    UnsupportedPattern8x8,
    InvalidLineGeometry,
    InvalidCornerRadius,
    InvalidPathGeometry,
    InvalidConnectorEndpoints,
    InvalidTextGeometry,
    InvalidFootnoteFontSize,
    InvalidEquationGeometry,
    InvalidCreationDate,
    InvalidModificationDate,
}

/// Zero-based location in the supplied page selection. Node indices count a
/// depth-first pre-order traversal; operation indices count all ops on a page.
/// Document/option issues have no page, page issues no node, and layer/clip
/// issues no operation. `operation` names the PaintOp rather than message text.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DirectPdfPreflightLocation {
    pub page_index: Option<usize>,
    pub node_index: Option<usize>,
    pub op_index: Option<usize>,
    pub operation: Option<&'static str>,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPdfPreflightIssue {
    pub location: DirectPdfPreflightLocation,
    pub reason: DirectPdfPreflightReason,
    /// The existing export diagnostic, retained for display and compatibility.
    pub message: String,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectPdfPreflightLimit {
    Issues,
    WorkItems,
}

/// A bounded static inspection, not a font/resource or successful-replay proof.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPdfPreflightReport {
    pub issues: Vec<DirectPdfPreflightIssue>,
    /// True only when inspection stopped before completing the input. Reaching
    /// exactly the issue limit without another issue does not truncate a report.
    pub truncated: bool,
    pub limit_reached: Option<DirectPdfPreflightLimit>,
    pub work_items_checked: usize,
    /// Effective limits after applying the hard bounds.
    pub limits: DirectPdfPreflightLimits,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
impl DirectPdfPreflightReport {
    /// True means all static checks completed without rejection. It does not
    /// promise image decoding, exact fonts, text-alternative preparation, or PDF
    /// recording. Export continues to fail closed on those runtime failures.
    pub fn is_admitted(&self) -> bool {
        self.issues.is_empty() && !self.truncated
    }
}

/// Inspect the static direct-PDF subset without creating fonts or a PDF canvas.
///
/// Pages follow selection order, nodes depth-first pre-order, ops source order,
/// and checks the same order as export. Each reason occurs at most once at one
/// location; equal reasons at distinct locations are retained. Independent
/// invalid fields on one op are all reported. Derived geometry is checked only
/// after its prerequisite fields pass. Image formats are inspected, but encoded
/// images are decoded only by export. A bounded report cannot guarantee that
/// font/resource preparation or actual strict replay will succeed.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn preflight_direct_pdf(
    layer_trees: &[crate::paint::PageLayerTree],
    options: &DirectPdfExportOptions,
    limits: DirectPdfPreflightLimits,
) -> DirectPdfPreflightReport {
    match preflight_direct_pdf_pages(layer_trees.len(), options, limits, |index| {
        Ok::<_, std::convert::Infallible>(&layer_trees[index])
    }) {
        Ok(report) => report,
        Err(never) => match never {},
    }
}

/// Inspect source pages on demand, in selection order. The loader is called
/// only after the next page fits the shared work budget.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn preflight_direct_pdf_pages<T: std::borrow::Borrow<crate::paint::PageLayerTree>, E>(
    page_count: usize,
    options: &DirectPdfExportOptions,
    limits: DirectPdfPreflightLimits,
    load_page: impl FnMut(usize) -> Result<T, E>,
) -> Result<DirectPdfPreflightReport, E> {
    direct_pdf_validation::preflight(page_count, options, limits, load_page)
}

/// The phase that stopped a direct PDF export.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DirectPdfFailureStage {
    Input,
    LayerTree,
    Preflight,
    Decode,
    Replay,
    Output,
}

/// Direct PDF failure. `source_page` and `selection_index` are both zero-based.
/// A suggested backend is an explicit retry option, never an attempted fallback.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectPdfFailure {
    pub backend: &'static str,
    pub stage: DirectPdfFailureStage,
    pub source_page: Option<u32>,
    pub selection_index: Option<usize>,
    pub reason: Option<DirectPdfPreflightReason>,
    pub suggested_backend: Option<&'static str>,
    pub message: String,
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
impl DirectPdfFailure {
    pub(crate) fn new(stage: DirectPdfFailureStage, message: impl Into<String>) -> Self {
        Self {
            backend: PdfBackend::DirectLayer.as_str(),
            stage,
            source_page: None,
            selection_index: None,
            reason: None,
            suggested_backend: None,
            message: message.into(),
        }
    }

    pub(crate) fn with_page(mut self, selection_index: usize, source_page: Option<u32>) -> Self {
        self.selection_index = Some(selection_index);
        self.source_page = source_page;
        self
    }

    fn rejected(reason: DirectPdfPreflightReason, message: String) -> Self {
        let stage = if reason == DirectPdfPreflightReason::InvalidImagePayload {
            DirectPdfFailureStage::Decode
        } else {
            DirectPdfFailureStage::Preflight
        };
        let mut failure = Self::new(stage, message);
        failure.reason = Some(reason);
        if matches!(
            reason,
            DirectPdfPreflightReason::UnsupportedImageFormat
                | DirectPdfPreflightReason::UnsupportedLineStyle
                | DirectPdfPreflightReason::UnsupportedImageWatermark
                | DirectPdfPreflightReason::UnsupportedBlackWhiteAdjustment
                | DirectPdfPreflightReason::UnsupportedPattern8x8
        ) {
            failure.suggested_backend = Some(PdfBackend::CompatibilitySvg.as_str());
        }
        failure
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
impl std::fmt::Display for DirectPdfFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(source_page) = self.source_page {
            write!(f, "direct PDF 원본 {}쪽: ", u64::from(source_page) + 1)?;
        }
        f.write_str(&self.message)
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
impl std::error::Error for DirectPdfFailure {}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
fn validate_direct_pdf_tree(
    tree: &crate::paint::PageLayerTree,
    page_index: usize,
) -> Result<(), DirectPdfPreflightIssue> {
    let mut inspection = direct_pdf_validation::Inspection::first_error();
    direct_pdf_validation::validate_tree(tree, page_index, &mut inspection);
    match inspection.report.issues.into_iter().next() {
        Some(issue) => Err(issue),
        None => Ok(()),
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
mod direct_pdf_validation {
    use super::{
        DirectPdfExportOptions, DirectPdfPreflightIssue, DirectPdfPreflightLimit,
        DirectPdfPreflightLimits, DirectPdfPreflightLocation, DirectPdfPreflightReason as Reason,
        DirectPdfPreflightReport,
    };
    use crate::model::image::ImageEffect;
    use crate::paint::{LayerNodeKind, PageLayerTree, PaintOp};
    use crate::renderer::render_tree::{BoundingBox, PathNode, ShapeTransform};
    use crate::renderer::skia::pdf_image::{can_bake_binary, is_realpic_fill};
    use crate::renderer::{
        ArrowStyle, GradientFillInfo, LineRenderType, LineStyle, PathCommand, ShapeStyle,
        StrokeDash,
    };

    pub(super) const CSS_PX_TO_PDF_POINT: f64 = 72.0 / 96.0;
    const MAX_PDF_PAGE_DIMENSION_POINTS: f64 = 14_400.0;
    // Skia는 축이나 반지름이 이 길이 이하인 그라디언트를 마지막 색 하나로 바꾼다
    // (SkGradientBaseShader::kDegenerateThreshold). 그보다 긴 축은 셰이딩으로 기록된다.
    const SKIA_DEGENERATE_GRADIENT: f32 = 1.0 / 32_768.0;

    pub(super) struct Failure {
        pub(super) reason: Reason,
        pub(super) message: String,
    }

    fn failure(reason: Reason, message: String) -> Failure {
        Failure { reason, message }
    }

    pub(super) struct Inspection {
        pub(super) report: DirectPdfPreflightReport,
        location: DirectPdfPreflightLocation,
        location_start: usize,
        first_error: bool,
        stopped: bool,
    }

    impl Inspection {
        fn new(limits: DirectPdfPreflightLimits) -> Self {
            Self {
                report: DirectPdfPreflightReport {
                    issues: Vec::new(),
                    truncated: false,
                    limit_reached: None,
                    work_items_checked: 0,
                    limits: DirectPdfPreflightLimits {
                        max_issues: limits.max_issues.clamp(1, 4096),
                        max_work_items: limits.max_work_items.clamp(1, 1_000_000),
                    },
                },
                location: DirectPdfPreflightLocation::default(),
                location_start: 0,
                first_error: false,
                stopped: false,
            }
        }

        pub(super) fn first_error() -> Self {
            let mut result = Self::new(DirectPdfPreflightLimits::default());
            result.first_error = true;
            result
        }

        // Keep option errors in the same order for bounded inspection and
        // fail-fast export. Convert the dates before creating a PDF canvas.
        pub(super) fn check_document(
            &mut self,
            page_count: usize,
            options: &DirectPdfExportOptions,
        ) -> (
            Option<skia_safe::pdf::DateTime>,
            Option<skia_safe::pdf::DateTime>,
        ) {
            if page_count == 0 {
                self.reject(failure(
                    Reason::EmptyDocument,
                    "direct PDF export requires at least one page".into(),
                ));
            }
            if !options.raster_dpi.is_finite() || options.raster_dpi <= 0.0 {
                self.reject(failure(
                    Reason::InvalidRasterDpi,
                    format!("invalid direct PDF raster dpi: {}", options.raster_dpi),
                ));
            }
            (
                self.date(options.created_at, Reason::InvalidCreationDate, "creation"),
                self.date(
                    options.modified_at,
                    Reason::InvalidModificationDate,
                    "modification",
                ),
            )
        }

        fn date(
            &mut self,
            value: Option<chrono::DateTime<chrono::Utc>>,
            reason: Reason,
            field: &str,
        ) -> Option<skia_safe::pdf::DateTime> {
            use chrono::{Datelike, Timelike};
            let value = value?;
            // Chrono also represents leap seconds in the nanosecond field.
            if !(1..=9999).contains(&value.year()) || value.nanosecond() != 0 {
                self.reject(failure(reason, format!(
                    "invalid direct PDF {field} date: expected UTC years 0001..9999 and whole seconds"
                )));
                return None;
            }
            Some(skia_safe::pdf::DateTime {
                time_zone_minutes: 0,
                year: value.year() as u16,
                month: value.month() as u8,
                day_of_week: value.weekday().num_days_from_sunday() as u8,
                day: value.day() as u8,
                hour: value.hour() as u8,
                minute: value.minute() as u8,
                second: value.second() as u8,
            })
        }

        fn locate(&mut self, location: DirectPdfPreflightLocation) {
            self.location = location;
            self.location_start = self.report.issues.len();
        }

        fn begin_item(&mut self) -> bool {
            if self.stopped {
                return false;
            }
            if !self.first_error
                && self.report.work_items_checked == self.report.limits.max_work_items
            {
                self.truncate(DirectPdfPreflightLimit::WorkItems);
                return false;
            }
            self.report.work_items_checked = self.report.work_items_checked.saturating_add(1);
            true
        }

        fn truncate(&mut self, limit: DirectPdfPreflightLimit) {
            self.report.truncated = true;
            self.report.limit_reached = Some(limit);
            self.stopped = true;
        }

        fn reject(&mut self, failure: Failure) {
            if self.stopped
                || self.report.issues[self.location_start..]
                    .iter()
                    .any(|issue| issue.reason == failure.reason)
            {
                return;
            }
            if self.report.issues.len() == self.report.limits.max_issues {
                self.truncate(DirectPdfPreflightLimit::Issues);
                return;
            }
            self.report.issues.push(DirectPdfPreflightIssue {
                location: self.location,
                reason: failure.reason,
                message: failure.message,
            });
            if self.first_error {
                self.stopped = true;
            }
        }

        fn check(&mut self, result: Result<(), Failure>) -> bool {
            match result {
                Ok(()) => true,
                Err(error) => {
                    self.reject(error);
                    false
                }
            }
        }
    }

    fn is_valid_skia_scalar(value: f64) -> bool {
        value.is_finite() && value.abs() <= f32::MAX as f64
    }

    fn same_skia_point(left: (f64, f64), right: (f64, f64)) -> bool {
        (left.0 as f32, left.1 as f32) == (right.0 as f32, right.1 as f32)
    }

    fn valid_path_commands(commands: &[PathCommand]) -> bool {
        commands.iter().all(|command| match *command {
            PathCommand::MoveTo(x, y) | PathCommand::LineTo(x, y) => {
                is_valid_skia_scalar(x) && is_valid_skia_scalar(y)
            }
            PathCommand::CurveTo(x1, y1, x2, y2, x, y) => [x1, y1, x2, y2, x, y]
                .iter()
                .all(|value| is_valid_skia_scalar(*value)),
            PathCommand::ArcTo(rx, ry, rotation, _, _, x, y) => [rx, ry, rotation, x, y]
                .iter()
                .all(|value| is_valid_skia_scalar(*value)),
            PathCommand::ClosePath => true,
        })
    }

    fn validate_bbox(
        bbox: BoundingBox,
        page_index: usize,
        context: &str,
        reason: Reason,
    ) -> Result<(), Failure> {
        if [bbox.x, bbox.y, bbox.width, bbox.height]
            .iter()
            .any(|value| !is_valid_skia_scalar(*value))
            || bbox.width < 0.0
            || bbox.height < 0.0
        {
            return Err(failure(
                reason,
                format!(
                    "direct PDF page {} has invalid {context} bounds",
                    page_index + 1
                ),
            ));
        }
        Ok(())
    }

    /// 재생은 묶음의 상자를 읽지 않고, 보이는 글자가 없는 런은 상자에 잉크를 남기지 않는다.
    /// 여백이 용지보다 큰 구역의 빈 머리말·꼬리말처럼 이런 상자의 변은 음수일 수 있다. 방향만
    /// 없애고 크기는 남겨, 유한하지 않거나 f32를 넘는 값은 그대로 거부한다.
    fn unsigned_if(bbox: BoundingBox, unpainted: impl FnOnce() -> bool) -> BoundingBox {
        if (bbox.width < 0.0 || bbox.height < 0.0) && unpainted() {
            BoundingBox::new(bbox.x, bbox.y, bbox.width.abs(), bbox.height.abs())
        } else {
            bbox
        }
    }

    fn is_blank_text(op: &PaintOp) -> bool {
        matches!(op, PaintOp::TextRun { run, .. } if run.display_or_text().trim().is_empty())
    }

    fn unsupported(page_index: usize, op: &str, reason: Reason, detail: &str) -> Failure {
        failure(reason, format!(
            "direct PDF page {} cannot replay {op} without visual loss: {detail}; use the svg backend",
            page_index + 1
        ))
    }

    fn validate_line_style(
        style: &LineStyle,
        can_replay_parallel_lines: bool,
        page_index: usize,
        op: &str,
        inspection: &mut Inspection,
    ) -> bool {
        let mut valid = true;
        // Skia replays straight parallel strokes as vectors. Connector paths,
        // dashed shafts and shadows have separate replay contracts. Straight
        // arrow heads are replayed at the original endpoints after the shaft.
        let solid_parallel_line = can_replay_parallel_lines
            && style.width > 0.0
            && style.dash == StrokeDash::Solid
            && style.dash_pattern.is_none();
        if style.shadow.is_some()
            || (style.line_type != LineRenderType::Single && !solid_parallel_line)
        {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::UnsupportedLineStyle,
                "multi-line or shadow style",
            ));
            valid = false;
        }
        if !is_valid_skia_scalar(style.width) || style.width < 0.0 {
            inspection.reject(failure(
                Reason::InvalidStrokeWidth,
                format!(
                    "direct PDF page {} has invalid {op} stroke width: {}",
                    page_index + 1,
                    style.width
                ),
            ));
            valid = false;
        }
        if [
            (style.start_arrow, style.start_arrow_size),
            (style.end_arrow, style.end_arrow_size),
        ]
        .into_iter()
        .any(|(arrow, size)| arrow != ArrowStyle::None && size > 8)
        {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::InvalidArrowSize,
                "invalid arrow size",
            ));
            valid = false;
        }
        valid
    }

    fn has_skia_outline_area(commands: &[PathCommand]) -> bool {
        // Test the actual f32 outline, including translations that expose a
        // collapsed arrowhead. Compute the determinant in f64 to avoid overflow.
        let point = |x: f64, y: f64| (f64::from(x as f32), f64::from(y as f32));
        let mut points = Vec::new();
        for command in commands {
            match *command {
                PathCommand::MoveTo(x, y) | PathCommand::LineTo(x, y) => points.push(point(x, y)),
                PathCommand::CurveTo(a, b, c, d, e, f) => {
                    points.extend([point(a, b), point(c, d), point(e, f)]);
                }
                PathCommand::ClosePath => {}
                PathCommand::ArcTo(..) => return false,
            }
        }
        let Some(&(x0, y0)) = points.first() else {
            return false;
        };
        let Some(&(x1, y1)) = points.iter().find(|&&p| p != (x0, y0)) else {
            return false;
        };
        points
            .iter()
            .any(|&(x, y)| (x1 - x0) * (y - y0) != (y1 - y0) * (x - x0))
    }

    fn validate_arrow_heads(
        heads: &[crate::renderer::arrow::ArrowHead],
        style: &LineStyle,
        page_index: usize,
        op: &str,
    ) -> Result<(), Failure> {
        let requested = usize::from(style.start_arrow != ArrowStyle::None)
            + usize::from(style.end_arrow != ArrowStyle::None);
        if heads.len() != requested
            || heads.iter().any(|head| {
                !valid_path_commands(&head.commands) || !has_skia_outline_area(&head.commands)
            })
        {
            return Err(unsupported(
                page_index,
                op,
                Reason::InvalidArrowGeometry,
                "invalid arrow geometry",
            ));
        }
        Ok(())
    }

    fn validate_connector_shaft(
        path: &PathNode,
        style: &LineStyle,
        page_index: usize,
    ) -> Result<(), Failure> {
        let invalid = || {
            unsupported(
                page_index,
                "connector",
                Reason::InvalidConnectorShaft,
                "invalid connector shaft",
            )
        };
        let Some((PathCommand::MoveTo(x1, y1), segments)) = path.commands.split_first() else {
            return Err(invalid());
        };
        if segments.is_empty()
            || segments.iter().any(|command| {
                !matches!(command, PathCommand::LineTo(..) | PathCommand::CurveTo(..))
            })
        {
            return Err(invalid());
        }
        let endpoint = |command: &PathCommand| match *command {
            PathCommand::LineTo(x, y) | PathCommand::CurveTo(_, _, _, _, x, y) => (x, y),
            _ => unreachable!("validated open connector segment"),
        };
        let (x2, y2) = endpoint(segments.last().expect("nonempty connector"));
        if path.connector_endpoints != Some((*x1, *y1, x2, y2)) {
            return Err(invalid());
        }
        // The shared producer uses first/last controls, rather than deriving a
        // higher-order Bezier tangent for an endpoint-coincident control.
        let start_control = match segments[0] {
            PathCommand::LineTo(x, y) | PathCommand::CurveTo(x, y, ..) => (x, y),
            _ => unreachable!("validated open connector segment"),
        };
        let end_control = match *segments.last().expect("nonempty connector") {
            PathCommand::CurveTo(_, _, x, y, _, _) => (x, y),
            PathCommand::LineTo(..) => {
                if segments.len() == 1 {
                    (*x1, *y1)
                } else {
                    endpoint(&segments[segments.len() - 2])
                }
            }
            _ => unreachable!("validated open connector segment"),
        };
        if (style.start_arrow != ArrowStyle::None && same_skia_point(start_control, (*x1, *y1)))
            || (style.end_arrow != ArrowStyle::None && same_skia_point(end_control, (x2, y2)))
        {
            return Err(unsupported(
                page_index,
                "connector",
                Reason::UnsupportedArrowTangent,
                "unsupported arrow tangent",
            ));
        }
        Ok(())
    }

    fn validate_transform(
        transform: ShapeTransform,
        page_index: usize,
        op: &str,
    ) -> Result<(), Failure> {
        if !is_valid_skia_scalar(transform.rotation) {
            return Err(failure(
                Reason::InvalidRotation,
                format!(
                    "direct PDF page {} has invalid {op} rotation",
                    page_index + 1
                ),
            ));
        }
        Ok(())
    }

    fn validate_gradient(
        gradient: &GradientFillInfo,
        bbox: BoundingBox,
        page_index: usize,
        op: &str,
        inspection: &mut Inspection,
    ) {
        if inspection.stopped {
            return;
        }
        let conical = crate::renderer::gradient_geometry::conical_center(
            gradient,
            (bbox.x, bbox.y, bbox.width, bbox.height),
        );
        let supported_type = matches!(gradient.gradient_type, 1 | 2) || conical.is_some();
        if !supported_type {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::UnsupportedGradientType,
                "non-linear gradient fill",
            ));
        }
        let valid_center = gradient.gradient_type != 2
            || ((0..=100).contains(&gradient.center_x) && (0..=100).contains(&gradient.center_y));
        if !valid_center {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::InvalidRadialGradientCenter,
                "radial gradient center outside 0..=100 percent",
            ));
        }
        let valid_count = (2..=4096).contains(&gradient.colors.len());
        if !valid_count {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::GradientColorCountOutOfRange,
                "gradient color count outside 2..=4096",
            ));
        }
        let valid_stops = gradient.positions.is_empty()
            || (gradient.positions.len() == gradient.colors.len()
                && gradient
                    .positions
                    .iter()
                    .all(|position| position.is_finite() && (0.0..=1.0).contains(position))
                && gradient.positions.windows(2).all(|pair| pair[0] <= pair[1]));
        if !valid_stops {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::InvalidGradientStops,
                "invalid gradient stop positions",
            ));
        }
        let bounds = skia_safe::Rect::from_xywh(
            bbox.x as f32,
            bbox.y as f32,
            bbox.width as f32,
            bbox.height as f32,
        );
        let valid_bounds = bounds.is_finite()
            && !bounds.is_empty()
            && bounds.width().is_finite()
            && bounds.height().is_finite();
        if !valid_bounds {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::InvalidGradientBounds,
                "invalid gradient replay bounds",
            ));
        }
        // Derived checks require a valid, bounded source. Independent source
        // failures above are still all reported, without normalizing bad stops.
        if inspection.stopped
            || !supported_type
            || !valid_center
            || !valid_count
            || !valid_stops
            || !valid_bounds
        {
            return;
        }
        if let Some((cx, cy)) = conical {
            let (cx, cy) = (cx as f32, cy as f32);
            // Skia's PDF sweep gradient maps a unit segment starting at the
            // center. Collapsing that segment leaves a singular shader matrix.
            if !cx.is_finite() || !cy.is_finite() || cx + 1.0 <= cx {
                inspection.reject(unsupported(
                    page_index,
                    op,
                    Reason::InvalidConicalGradientCenter,
                    "invalid conical gradient center for the PDF sweep shader",
                ));
            }
            return;
        }
        let (colors, positions) = crate::renderer::linear_gradient_color_stops(
            gradient,
            bbox.x,
            bbox.y,
            bbox.width,
            bbox.height,
        );
        if colors.len() < 2
            || colors.len() > 8192
            || colors.len() != positions.len()
            || positions
                .iter()
                .any(|position| !position.is_finite() || !(0.0..=1.0).contains(position))
            || positions.windows(2).any(|pair| pair[0] > pair[1])
        {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::InvalidExpandedGradientStops,
                "invalid expanded gradient stop positions",
            ));
        }
        if gradient.gradient_type == 2 {
            // Distinct source stops must remain distinct in the f32 shader.
            // Deliberate equal-position hard stops are preserved unchanged.
            if positions
                .windows(2)
                .any(|pair| pair[0] < pair[1] && pair[0] as f32 == pair[1] as f32)
            {
                inspection.reject(unsupported(
                    page_index,
                    op,
                    Reason::InvalidExpandedGradientStops,
                    "collapsed radial gradient stop positions",
                ));
            }
            inspection.check(validate_radial_circle(gradient, bbox, page_index, op));
            return;
        }
        let (x1, y1, x2, y2) = crate::renderer::linear_gradient_axis(
            gradient.angle,
            bbox.x,
            bbox.y,
            bbox.width,
            bbox.height,
        );
        let dx = x2 as f32 - x1 as f32;
        let dy = y2 as f32 - y1 as f32;
        let length_squared = dx * dx + dy * dy;
        if [x1, y1, x2, y2]
            .into_iter()
            .any(|value| !is_valid_skia_scalar(value))
            || !length_squared.is_finite()
            || length_squared <= SKIA_DEGENERATE_GRADIENT * SKIA_DEGENERATE_GRADIENT
        {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::InvalidGradientAxis,
                "invalid gradient axis",
            ));
        }
    }

    fn validate_radial_circle(
        gradient: &GradientFillInfo,
        bbox: BoundingBox,
        page_index: usize,
        op: &str,
    ) -> Result<(), Failure> {
        let invalid = || {
            unsupported(
                page_index,
                op,
                Reason::InvalidRadialGradientCircle,
                "invalid radial gradient circle",
            )
        };
        // Native and direct PDF replay consume this same physical circle:
        // source center to the farthest corner, without per-axis normalization.
        let (cx, cy, radius) = crate::renderer::gradient_geometry::radial_circle(
            (bbox.x, bbox.y, bbox.width, bbox.height),
            gradient.center_x,
            gradient.center_y,
        )
        .ok_or_else(invalid)?;
        if [cx, cy, radius]
            .into_iter()
            .any(|value| !is_valid_skia_scalar(value))
        {
            return Err(invalid());
        }
        let (cx, cy, radius) = (cx as f32, cy as f32, radius as f32);
        let squared_radius = radius * radius;
        // Keep the numerical subset explicit. Degenerate/huge radii and
        // circles collapsed against a large center must fail before Skia can
        // substitute a solid fill or a degenerate shader.
        if !squared_radius.is_finite()
            || radius <= SKIA_DEGENERATE_GRADIENT
            || ![cx - radius, cx + radius, cy - radius, cy + radius]
                .into_iter()
                .all(f32::is_finite)
            || cx - radius >= cx
            || cx + radius <= cx
            || cy - radius >= cy
            || cy + radius <= cy
        {
            return Err(invalid());
        }
        Ok(())
    }

    fn validate_shape_style(
        style: &ShapeStyle,
        gradient: Option<&GradientFillInfo>,
        bbox: BoundingBox,
        page_index: usize,
        op: &str,
        inspection: &mut Inspection,
    ) {
        if let Some(gradient) = gradient {
            let square_fill = style.opacity == 1.0
                && matches!(op, "rectangle" | "ellipse")
                && crate::renderer::gradient_geometry::square_gradient_bands(gradient, bbox)
                    .is_some();
            if !square_fill {
                validate_gradient(gradient, bbox, page_index, op, inspection);
            }
        }
        if let Some(pattern) = &style.pattern {
            // Native replays one 8-dot tile. A malformed or singular shader
            // matrix would otherwise silently print the background color.
            let scale = (pattern.tile_size / 8.0) as f32;
            if gradient.is_some()
                || crate::model::style::HatchStyle::from_pattern_type(pattern.pattern_type)
                    .is_none()
                || !(scale > 0.0 && scale.is_finite() && scale.recip().is_finite())
            {
                inspection.reject(unsupported(
                    page_index,
                    op,
                    Reason::UnsupportedPatternFill,
                    "pattern fill",
                ));
            }
        }
        if style.shadow.is_some() {
            inspection.reject(unsupported(
                page_index,
                op,
                Reason::UnsupportedShapeShadow,
                "shape shadow",
            ));
        }
        if !is_valid_skia_scalar(style.opacity) || !(0.0..=1.0).contains(&style.opacity) {
            inspection.reject(failure(
                Reason::InvalidOpacity,
                format!(
                    "direct PDF page {} has invalid {op} opacity: {}",
                    page_index + 1,
                    style.opacity
                ),
            ));
        }
        if !is_valid_skia_scalar(style.stroke_width) || style.stroke_width < 0.0 {
            inspection.reject(failure(
                Reason::InvalidStrokeWidth,
                format!(
                    "direct PDF page {} has invalid {op} stroke width: {}",
                    page_index + 1,
                    style.stroke_width
                ),
            ));
        }
    }

    #[derive(Clone, Copy)]
    enum ImageContext {
        Placed,
        PageBackground,
    }

    fn validate_image_payload(
        data: &[u8],
        page_index: usize,
        image_context: ImageContext,
        decode: bool,
    ) -> Result<(), Failure> {
        let context = match image_context {
            ImageContext::Placed => "image",
            ImageContext::PageBackground => "page background image",
        };
        let format = match crate::renderer::image_resolver::detect_image_mime_type(data) {
            "image/png" => image::ImageFormat::Png,
            "image/jpeg" => image::ImageFormat::Jpeg,
            "image/gif" => image::ImageFormat::Gif,
            "image/bmp" => image::ImageFormat::Bmp,
            "image/tiff" => image::ImageFormat::Tiff,
            // A placed SVG is decoded by strict Skia replay using the existing
            // bounded resvg rasterizer. The raster image decoder cannot validate it.
            "image/svg+xml" if matches!(image_context, ImageContext::Placed) => return Ok(()),
            format => {
                return Err(failure(Reason::UnsupportedImageFormat, format!(
                    "direct PDF page {} does not support {context} payload format {format}; use the svg backend",
                    page_index + 1
                )));
            }
        };
        if !decode {
            return Ok(());
        }
        image::load_from_memory_with_format(data, format)
            .map(|_| ())
            .map_err(|error| {
                failure(
                    Reason::InvalidImagePayload,
                    format!(
                        "direct PDF page {} cannot decode {context} payload: {error}",
                        page_index + 1
                    ),
                )
            })
    }

    fn op_name(op: &PaintOp) -> &'static str {
        match op {
            PaintOp::PageBackground { .. } => "pageBackground",
            PaintOp::TextRun { .. } => "textRun",
            PaintOp::GlyphRun { .. } => "glyphRun",
            PaintOp::GlyphOutline { .. } => "glyphOutline",
            PaintOp::CharOverlap { .. } => "charOverlap",
            PaintOp::TextControlMark { .. } => "textControlMark",
            PaintOp::TabLeader { .. } => "tabLeader",
            PaintOp::TextDecoration { .. } => "textDecoration",
            PaintOp::ControlLabel { .. } => "controlLabel",
            PaintOp::FootnoteMarker { .. } => "footnoteMarker",
            PaintOp::Line { .. } => "line",
            PaintOp::Rectangle { .. } => "rectangle",
            PaintOp::Ellipse { .. } => "ellipse",
            PaintOp::Path { .. } => "path",
            PaintOp::Image { .. } => "image",
            PaintOp::Equation { .. } => "equation",
            PaintOp::FormObject { .. } => "formObject",
            PaintOp::Placeholder { .. } => "placeholder",
            PaintOp::RawSvg { .. } => "rawSvg",
        }
    }

    fn validate_op(op: &PaintOp, page_index: usize, inspection: &mut Inspection) {
        inspection.check(validate_bbox(
            unsigned_if(op.bounds(), || is_blank_text(op)),
            page_index,
            "paint operation",
            Reason::InvalidPaintBounds,
        ));
        match op {
            PaintOp::PageBackground { bbox, background } => {
                if let Some(gradient) = background.gradient.as_deref() {
                    validate_gradient(gradient, *bbox, page_index, "page background", inspection);
                }
                if !is_valid_skia_scalar(background.border_width) || background.border_width < 0.0 {
                    inspection.reject(failure(
                        Reason::InvalidBackgroundBorderWidth,
                        format!(
                            "direct PDF page {} has invalid page background border width",
                            page_index + 1
                        ),
                    ));
                }
                if inspection.stopped {
                    return;
                }
                if let Some(image) = &background.image {
                    if crate::renderer::skia::pdf_image::is_pcx_background(image) {
                        // Inspection is static. Perform the bounded PCX conversion only
                        // for export, before opening the PDF stream.
                        if inspection.first_error
                            && crate::renderer::image_resolver::pcx_bytes_to_png_bytes(&image.data)
                                .is_none()
                        {
                            inspection.reject(failure(
                                Reason::InvalidImagePayload,
                                format!(
                                    "direct PDF page {} cannot decode page background PCX",
                                    page_index + 1
                                ),
                            ));
                        }
                    } else {
                        inspection.check(validate_image_payload(
                            &image.data,
                            page_index,
                            ImageContext::PageBackground,
                            inspection.first_error,
                        ));
                    }
                    let binary = can_bake_binary(
                        &image.data,
                        image.effect,
                        image.brightness,
                        image.contrast,
                    );
                    if image.effect == ImageEffect::BlackWhite
                        && (image.brightness != 0 || image.contrast != 0)
                        && !binary
                    {
                        inspection.reject(unsupported(
                            page_index,
                            "page background image",
                            Reason::UnsupportedBlackWhiteAdjustment,
                            "unbaked BlackWhite brightness or contrast",
                        ));
                    }
                    if image.is_real_picture_watermark_tone_preset() {
                        inspection.reject(unsupported(
                            page_index,
                            "page background image",
                            Reason::UnsupportedImageWatermark,
                            "unbaked RealPic watermark tone",
                        ));
                    }
                    if image.effect == ImageEffect::Pattern8x8 && !binary {
                        inspection.reject(unsupported(
                            page_index,
                            "page background image",
                            Reason::UnsupportedPattern8x8,
                            "Pattern8x8 effect",
                        ));
                    }
                }
            }
            PaintOp::Line { line, .. } => {
                inspection.check(validate_transform(line.transform, page_index, "line"));
                let valid_style =
                    validate_line_style(&line.style, true, page_index, "line", inspection);
                let valid_geometry = [line.x1, line.y1, line.x2, line.y2]
                    .iter()
                    .all(|value| is_valid_skia_scalar(*value))
                    && !((line.style.start_arrow != ArrowStyle::None
                        || line.style.end_arrow != ArrowStyle::None
                        || line.style.line_type != LineRenderType::Single)
                        && same_skia_point((line.x1, line.y1), (line.x2, line.y2)));
                if !valid_geometry {
                    inspection.reject(failure(
                        Reason::InvalidLineGeometry,
                        format!(
                            "direct PDF page {} has invalid line geometry",
                            page_index + 1
                        ),
                    ));
                }
                if valid_style && valid_geometry && !inspection.stopped {
                    inspection.check(validate_arrow_heads(
                        &crate::renderer::arrow::line_heads(
                            (line.x1, line.y1, line.x2, line.y2),
                            &line.style,
                        ),
                        &line.style,
                        page_index,
                        "line",
                    ));
                }
            }
            PaintOp::Rectangle { bbox, rect } => {
                inspection.check(validate_transform(rect.transform, page_index, "rectangle"));
                if !is_valid_skia_scalar(rect.corner_radius) || rect.corner_radius < 0.0 {
                    inspection.reject(failure(
                        Reason::InvalidCornerRadius,
                        format!(
                            "direct PDF page {} has invalid rectangle corner radius",
                            page_index + 1
                        ),
                    ));
                }
                validate_shape_style(
                    &rect.style,
                    rect.gradient.as_deref(),
                    *bbox,
                    page_index,
                    "rectangle",
                    inspection,
                );
            }
            PaintOp::Ellipse { bbox, ellipse } => {
                inspection.check(validate_transform(ellipse.transform, page_index, "ellipse"));
                validate_shape_style(
                    &ellipse.style,
                    ellipse.gradient.as_deref(),
                    *bbox,
                    page_index,
                    "ellipse",
                    inspection,
                );
            }
            PaintOp::Path { bbox, path } => {
                inspection.check(validate_transform(path.transform, page_index, "path"));
                validate_shape_style(
                    &path.style,
                    path.gradient.as_deref(),
                    *bbox,
                    page_index,
                    "path",
                    inspection,
                );
                let valid_geometry = valid_path_commands(&path.commands);
                if !valid_geometry {
                    inspection.reject(failure(
                        Reason::InvalidPathGeometry,
                        format!(
                            "direct PDF page {} has invalid path geometry",
                            page_index + 1
                        ),
                    ));
                }
                let valid_endpoints = path.connector_endpoints.is_none_or(|(x1, y1, x2, y2)| {
                    [x1, y1, x2, y2].into_iter().all(is_valid_skia_scalar)
                });
                if !valid_endpoints {
                    inspection.reject(failure(
                        Reason::InvalidConnectorEndpoints,
                        format!(
                            "direct PDF page {} has invalid connector endpoints",
                            page_index + 1
                        ),
                    ));
                }
                if let Some(style) = &path.line_style {
                    let valid_style =
                        validate_line_style(style, false, page_index, "connector", inspection);
                    let has_arrows = style.start_arrow != ArrowStyle::None
                        || style.end_arrow != ArrowStyle::None;
                    let valid_tangent = !has_arrows
                        || !path.commands.iter().any(|command| {
                            matches!(command, PathCommand::ArcTo(..) | PathCommand::ClosePath)
                        });
                    if !valid_tangent {
                        inspection.reject(unsupported(
                            page_index,
                            "connector",
                            Reason::UnsupportedArrowTangent,
                            "unsupported arrow tangent",
                        ));
                    }
                    if valid_style
                        && valid_geometry
                        && valid_endpoints
                        && valid_tangent
                        && !inspection.stopped
                    {
                        let valid_shaft = !has_arrows
                            || inspection.check(validate_connector_shaft(path, style, page_index));
                        if valid_shaft && !inspection.stopped {
                            inspection.check(validate_arrow_heads(
                                &crate::renderer::arrow::connector_heads(path),
                                style,
                                page_index,
                                "connector",
                            ));
                        }
                    }
                }
            }
            PaintOp::Image {
                image, resolved, ..
            } => {
                inspection.check(validate_transform(image.transform, page_index, "image"));
                if inspection.stopped {
                    return;
                }
                let data = resolved
                    .as_deref()
                    .map(|payload| &payload.data[..])
                    .or(image.data.as_deref());
                if let Some(data) = data {
                    inspection.check(validate_image_payload(
                        data,
                        page_index,
                        ImageContext::Placed,
                        inspection.first_error,
                    ));
                }
                let baked = resolved
                    .as_deref()
                    .is_some_and(|payload| payload.suppress_effects);
                let binary = data.is_some_and(|bytes| {
                    can_bake_binary(bytes, image.effect, image.brightness, image.contrast)
                });
                if !baked
                    && !binary
                    && image.effect == ImageEffect::BlackWhite
                    && (image.brightness != 0 || image.contrast != 0)
                {
                    inspection.reject(unsupported(
                        page_index,
                        "image",
                        Reason::UnsupportedBlackWhiteAdjustment,
                        "unbaked BlackWhite brightness or contrast",
                    ));
                }
                if !baked && image.is_watermark() && (resolved.is_some() || !is_realpic_fill(image))
                {
                    inspection.reject(unsupported(
                        page_index,
                        "image",
                        Reason::UnsupportedImageWatermark,
                        "unbaked image watermark tone or opacity",
                    ));
                }
                if !baked && !binary && image.effect == ImageEffect::Pattern8x8 {
                    inspection.reject(unsupported(
                        page_index,
                        "image",
                        Reason::UnsupportedPattern8x8,
                        "Pattern8x8 effect",
                    ));
                }
                if !is_valid_skia_scalar(image.opacity) || !(0.0..=1.0).contains(&image.opacity) {
                    inspection.reject(failure(
                        Reason::InvalidOpacity,
                        format!(
                            "direct PDF page {} has invalid image opacity: {}",
                            page_index + 1,
                            image.opacity
                        ),
                    ));
                }
            }
            PaintOp::TextRun { run, .. } => {
                if [
                    run.baseline,
                    run.rotation,
                    run.style.font_size,
                    run.style.letter_spacing,
                    run.style.ratio,
                ]
                .iter()
                .any(|value| !is_valid_skia_scalar(*value))
                {
                    inspection.reject(failure(
                        Reason::InvalidTextGeometry,
                        format!(
                            "direct PDF page {} has invalid text geometry",
                            page_index + 1
                        ),
                    ));
                }
            }
            PaintOp::FootnoteMarker { marker, .. } => {
                let style = marker.paint_style();
                if !is_valid_skia_scalar(marker.base_font_size)
                    || !is_valid_skia_scalar(style.font_size)
                {
                    inspection.reject(failure(
                        Reason::InvalidFootnoteFontSize,
                        format!(
                            "direct PDF page {} has invalid footnote marker font size",
                            page_index + 1
                        ),
                    ));
                }
                if let Some(run) = marker.source_run.as_deref() {
                    if [run.style.ratio, run.style.letter_spacing, run.baseline]
                        .into_iter()
                        .any(|value| !is_valid_skia_scalar(value))
                        || run.validated_layout_positions_for(&marker.text).is_none()
                    {
                        inspection.reject(failure(
                            Reason::InvalidTextGeometry,
                            format!(
                                "direct PDF page {} has invalid footnote source geometry",
                                page_index + 1
                            ),
                        ));
                    }
                }
            }
            PaintOp::Equation { equation, .. } => {
                if !is_valid_skia_scalar(equation.font_size)
                    || !is_valid_skia_scalar(equation.layout_box.width)
                    || !is_valid_skia_scalar(equation.layout_box.height)
                {
                    inspection.reject(failure(
                        Reason::InvalidEquationGeometry,
                        format!(
                            "direct PDF page {} has invalid equation geometry",
                            page_index + 1
                        ),
                    ));
                }
            }
            PaintOp::GlyphRun { .. }
            | PaintOp::GlyphOutline { .. }
            | PaintOp::CharOverlap { .. }
            | PaintOp::TextControlMark { .. }
            | PaintOp::TabLeader { .. }
            | PaintOp::TextDecoration { .. }
            | PaintOp::ControlLabel { .. }
            | PaintOp::FormObject { .. }
            | PaintOp::Placeholder { .. }
            | PaintOp::RawSvg { .. } => {}
        }
    }

    pub(super) fn validate_tree(
        tree: &PageLayerTree,
        page_index: usize,
        inspection: &mut Inspection,
    ) {
        // A stack of iterators bounds traversal storage by visited depth rather
        // than allocating a copy of every sibling. No recursive validator stack.
        let mut pending = vec![std::slice::from_ref(&tree.root).iter()];
        let mut node_index = 0;
        let mut op_index = 0;
        while let Some(siblings) = pending.last_mut() {
            let Some(node) = siblings.next() else {
                pending.pop();
                continue;
            };
            if !inspection.begin_item() {
                break;
            }
            let location = DirectPdfPreflightLocation {
                page_index: Some(page_index),
                node_index: Some(node_index),
                ..Default::default()
            };
            node_index += 1;
            inspection.locate(location);
            inspection.check(validate_bbox(
                unsigned_if(node.bounds, || match &node.kind {
                    LayerNodeKind::Group { .. } => true,
                    LayerNodeKind::Leaf { ops } => ops.iter().all(is_blank_text),
                    LayerNodeKind::ClipRect { .. } | LayerNodeKind::ClipPath { .. } => false,
                }),
                page_index,
                "layer",
                Reason::InvalidLayerBounds,
            ));
            if inspection.stopped {
                break;
            }
            match &node.kind {
                LayerNodeKind::Group { children, .. } => pending.push(children.iter()),
                LayerNodeKind::ClipPath { paths, child } => {
                    if !crate::model::text_clip::valid(paths) {
                        inspection.reject(failure(
                            Reason::InvalidTextClipPath,
                            "invalid text clip path".into(),
                        ));
                    }
                    if !inspection.stopped {
                        pending.push(std::slice::from_ref(child.as_ref()).iter());
                    }
                }
                LayerNodeKind::ClipRect { clip, child, .. } => {
                    inspection.check(validate_bbox(
                        *clip,
                        page_index,
                        "clip",
                        Reason::InvalidClipBounds,
                    ));
                    if !inspection.stopped {
                        pending.push(std::slice::from_ref(child.as_ref()).iter());
                    }
                }
                LayerNodeKind::Leaf { ops } => {
                    for op in ops {
                        if !inspection.begin_item() {
                            break;
                        }
                        inspection.locate(DirectPdfPreflightLocation {
                            op_index: Some(op_index),
                            operation: Some(op_name(op)),
                            ..location
                        });
                        op_index += 1;
                        validate_op(op, page_index, inspection);
                    }
                }
            }
        }
    }

    pub(super) fn page_dimension(value: f64, width: bool) -> Result<f32, Failure> {
        let label = if width { "width" } else { "height" };
        let points = value * CSS_PX_TO_PDF_POINT;
        let skia_points = points as f32;
        // A positive f64 page extent can underflow to zero in Skia's scalar
        // type. Reject before begin_page, whose native canvas must be non-null.
        if !points.is_finite() || points <= 0.0 || skia_points <= 0.0 {
            return Err(failure(
                if width {
                    Reason::InvalidPageWidth
                } else {
                    Reason::InvalidPageHeight
                },
                format!("invalid direct PDF page {label}: {value}"),
            ));
        }
        if points > MAX_PDF_PAGE_DIMENSION_POINTS {
            return Err(failure(if width { Reason::PageWidthTooLarge } else { Reason::PageHeightTooLarge },
                format!("direct PDF page {label} exceeds {MAX_PDF_PAGE_DIMENSION_POINTS} points: {points}")));
        }
        Ok(skia_points)
    }

    pub(super) fn preflight<T: std::borrow::Borrow<PageLayerTree>, E>(
        page_count: usize,
        options: &DirectPdfExportOptions,
        limits: DirectPdfPreflightLimits,
        mut load_page: impl FnMut(usize) -> Result<T, E>,
    ) -> Result<DirectPdfPreflightReport, E> {
        let mut inspection = Inspection::new(limits);
        inspection.check_document(page_count, options);
        for page_index in 0..page_count {
            if !inspection.begin_item() {
                break;
            }
            let page = load_page(page_index)?;
            let tree = page.borrow();
            validate_tree(tree, page_index, &mut inspection);
            if inspection.stopped {
                break;
            }
            inspection.locate(DirectPdfPreflightLocation {
                page_index: Some(page_index),
                ..Default::default()
            });
            inspection.check(page_dimension(tree.page_width, true).map(|_| ()));
            inspection.check(page_dimension(tree.page_height, false).map(|_| ()));
        }
        Ok(inspection.report)
    }
}

/// PDF 내보내기 폰트 설정.
///
/// `export-pdf`는 SVG를 usvg/svg2pdf로 변환하므로 generic font family와 수식 SVG
/// font-family를 PDF 변환 직전에 조정한다.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfExportOptions {
    /// serif generic fallback family.
    pub fallback_serif: String,
    /// sans-serif generic fallback family.
    pub fallback_sans: String,
    /// monospace generic fallback family.
    pub fallback_mono: String,
    /// 사용자 지정 수식 우선 폰트. None이면 기존 수식 font-family 체인을 유지한다.
    pub equation_font: Option<String>,
    /// 사용자 지정 폰트 탐색 디렉토리. 기본 탐색 경로보다 먼저 로드한다.
    pub font_paths: Vec<std::path::PathBuf>,
    /// 텍스트를 PDF 폰트로 임베드할지 여부. `false` 면 글리프를 path 로 변환한다.
    ///
    /// [Task #2264] 임베드 경로(폰트 서브셋)가 PDF 변환 메모리의 지배항이다.
    /// 실측(텍스트 1639개·이미지 2개인 1페이지 기준): `svg2pdf::to_chunk` 최대 RSS 가
    /// 164 MB → 69 MB 로 떨어진다. 대신 **PDF 의 텍스트 선택·검색 기능을 잃는다**
    /// (시각적 출력은 동일). 기본값은 종전 동작인 `true` 다.
    pub embed_text: bool,
}

/// Caller-owned font inventory for repeated SVG-compatible PDF exports.
/// Create a new context after changes to fonts or export options. Each export
/// still creates its own PDF object graph and page conversion state.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct PdfExportContext {
    options: PdfExportOptions,
    fontdb: std::sync::Arc<usvg::fontdb::Database>,
}

#[cfg(not(target_arch = "wasm32"))]
impl PdfExportContext {
    pub fn new(options: PdfExportOptions) -> Self {
        let fontdb = std::sync::Arc::new(create_fontdb(&options));
        Self { options, fontdb }
    }

    pub fn options(&self) -> &PdfExportOptions {
        &self.options
    }

    pub(crate) fn fontdb(&self) -> &std::sync::Arc<usvg::fontdb::Database> {
        &self.fontdb
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for PdfExportOptions {
    fn default() -> Self {
        Self {
            fallback_serif: default_serif_family().to_string(),
            fallback_sans: default_sans_family().to_string(),
            fallback_mono: default_mono_family().to_string(),
            equation_font: None,
            font_paths: Vec::new(),
            embed_text: true,
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn default_serif_family() -> &'static str {
    "바탕"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn default_sans_family() -> &'static str {
    "맑은 고딕"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn default_mono_family() -> &'static str {
    "D2Coding"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
fn default_serif_family() -> &'static str {
    "Noto Serif CJK KR"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
fn default_sans_family() -> &'static str {
    "Noto Sans CJK KR"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
fn default_mono_family() -> &'static str {
    "Noto Sans Mono CJK KR"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn default_serif_family() -> &'static str {
    "AppleMyungjo"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn default_sans_family() -> &'static str {
    "Apple SD Gothic Neo"
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn default_mono_family() -> &'static str {
    "Menlo"
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "windows", target_os = "linux", target_os = "macos"))
))]
fn default_serif_family() -> &'static str {
    "Noto Serif CJK KR"
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "windows", target_os = "linux", target_os = "macos"))
))]
fn default_sans_family() -> &'static str {
    "Noto Sans CJK KR"
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "windows", target_os = "linux", target_os = "macos"))
))]
fn default_mono_family() -> &'static str {
    "Noto Sans Mono CJK KR"
}

/// 폰트 데이터베이스를 초기화 (시스템 폰트 + 프로젝트 폰트 로드)
#[cfg(not(target_arch = "wasm32"))]
fn create_fontdb(options: &PdfExportOptions) -> usvg::fontdb::Database {
    let mut fontdb = usvg::fontdb::Database::new();
    fontdb.load_system_fonts();
    // [#2864] 조달 순서는 renderer::font_paths 가 단일 정의한다.
    // 종전의 ttfs/hwp·ttfs/windows(로컬 전용)와 /mnt/c/Windows/Fonts(WSL2 전용)는
    // 제거했다 — 서버·컨테이너에서 무의미하고 /mnt/c 는 #2268 간헐 행의 원인이었다.
    crate::renderer::font_paths::load_into_fontdb(&mut fontdb, &options.font_paths);
    if !options.font_paths.is_empty() {
        fontdb = snapshot_pdf_fonts(
            &fontdb,
            &options.font_paths,
            crate::renderer::font_paths::MAX_NATIVE_CUSTOM_FONT_BYTES,
        );
    }
    fontdb.set_serif_family(options.fallback_serif.as_str());
    fontdb.set_sans_serif_family(options.fallback_sans.as_str());
    fontdb.set_monospace_family(options.fallback_mono.as_str());
    warn_missing_family(
        &fontdb,
        "serif",
        &options.fallback_serif,
        "--fallback-serif",
    );
    warn_missing_family(
        &fontdb,
        "sans-serif",
        &options.fallback_sans,
        "--fallback-sans",
    );
    warn_missing_family(
        &fontdb,
        "monospace",
        &options.fallback_mono,
        "--fallback-mono",
    );
    if let Some(equation_font) = options.equation_font.as_deref() {
        let family = first_font_family(equation_font);
        if !family.is_empty() {
            warn_missing_family(&fontdb, "equation", &family, "--equation-font");
        }
    }
    fontdb
}

/// PDF가 쓸 글꼴에 구형 수식의 원 face가 있으면 그 글리프 포함 정보를 등록한다. SVG를 만들기 전에 알아야 그 face가
/// 가진 빼기 기호('-')를 다른 글꼴의 U+2212로 바꾸지 않는다. 현대 face의 사설 코드는 종전처럼 공급 여부와 관계없이
/// 공개 문자로 적는다.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn register_legacy_equation_face(
    fontdb: &usvg::fontdb::Database,
    coverage: &mut super::pua_glyph::FontCoverage,
) {
    let family = super::equation::hancom_glyphs::LEGACY_FAMILY;
    let face = fontdb.query(&usvg::fontdb::Query {
        families: &[usvg::fontdb::Family::Name(family)],
        ..Default::default()
    });
    if let Some(face) = face {
        fontdb.with_face_data(face, |data, index| {
            let _ = coverage.register(family, data, index);
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PDF_FONT_SNAPSHOT_BYTES: usize = 16 * 1024 * 1024;

/// Copy selected file programs once per export. The font database
/// otherwise opens and maps a `Source::File` at each glyph lookup. Keep face
/// order, TTC indices and generic family choices. A bounded owned buffer avoids
/// an unsafe long-lived mapping of a file that another process could replace.
#[cfg(not(target_arch = "wasm32"))]
fn snapshot_pdf_fonts(
    original: &usvg::fontdb::Database,
    paths: &[std::path::PathBuf],
    mut remaining: u64,
) -> usvg::fontdb::Database {
    use crate::renderer::font_paths::MAX_NATIVE_CUSTOM_FONT_FILE_BYTES;
    use std::io::Read;
    use usvg::fontdb::{Family, Source};

    let roots: Vec<_> = paths
        .iter()
        .filter_map(|path| path.canonicalize().ok())
        .collect();
    let mut sources = std::collections::HashMap::new();
    let mut database = usvg::fontdb::Database::new();
    database.set_serif_family(original.family_name(&Family::Serif));
    database.set_sans_serif_family(original.family_name(&Family::SansSerif));
    database.set_monospace_family(original.family_name(&Family::Monospace));
    database.set_cursive_family(original.family_name(&Family::Cursive));
    database.set_fantasy_family(original.family_name(&Family::Fantasy));

    for original_face in original.faces() {
        let mut face = original_face.clone();
        if let Source::File(path) = &face.source {
            if let Some(source) = sources.entry(path.clone()).or_insert_with(|| {
                let canonical = path.canonicalize().ok()?;
                if !roots.iter().any(|root| canonical.starts_with(root)) {
                    return None;
                }
                let file = std::fs::File::open(&canonical).ok()?;
                let size = file.metadata().ok()?.len();
                let limit = remaining.min(MAX_NATIVE_CUSTOM_FONT_FILE_BYTES);
                if size == 0 || size > limit {
                    return None;
                }
                let mut data = Vec::with_capacity(size as usize + 1);
                file.take(size + 1).read_to_end(&mut data).ok()?;
                if data.len() as u64 != size {
                    return None;
                }
                remaining -= size;
                Some(Source::Binary(std::sync::Arc::new(data)))
            }) {
                face.source = source.clone();
            }
        }
        database.push_face_info(face);
    }
    database
}

// Match svg2pdf's fill_fonts traversal, including fonts selected inside
// subroots (e.g. masks) and fallback glyphs within a single text run.
#[cfg(not(target_arch = "wasm32"))]
fn find_text_font(
    group: &usvg::Group,
    matches: &mut impl FnMut(usvg::fontdb::ID) -> bool,
) -> Option<usvg::fontdb::ID> {
    group.children().iter().find_map(|node| {
        let mut found = match node {
            usvg::Node::Group(group) => find_text_font(group, matches),
            usvg::Node::Text(text) => text
                .layouted()
                .iter()
                .flat_map(|span| &span.positioned_glyphs)
                .map(|glyph| glyph.font)
                .find(|&id| matches(id)),
            _ => None,
        };
        node.subroots(|subroot| {
            if found.is_none() {
                found = find_text_font(subroot, matches);
            }
        });
        found
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn needs_font_copy(tree: &usvg::Tree) -> bool {
    let mut previous = None;
    find_text_font(tree.root(), &mut |id| {
        if previous == Some(id) {
            return false;
        }
        previous = Some(id);
        !matches!(
            tree.fontdb().face(id).map(|face| &face.source),
            Some(usvg::fontdb::Source::Binary(_))
        )
    })
    .is_some()
}

#[cfg(not(target_arch = "wasm32"))]
fn compatibility_pdf_font_resolver(
    fontdb: &usvg::fontdb::Database,
    fallback_serif: &str,
) -> usvg::FontResolver<'static> {
    const BUNDLED_CJK_FAMILY: &str = "Noto Sans KR";
    let mut resolver = usvg::FontResolver {
        select_fallback: super::svg_font_fallback::own_glyph_first(
            pdf_font_fallback_selector_with_limits(
                PDF_FONT_FALLBACK_INDEX_MAX_CHARS,
                PDF_FONT_FALLBACK_INDEX_MAX_FACE_SLOTS,
            ),
        ),
        ..Default::default()
    };
    if fallback_serif == default_serif_family()
        && !font_family_exists(fontdb, fallback_serif)
        && font_family_exists(fontdb, BUNDLED_CJK_FAMILY)
    {
        let select_font = resolver.select_font;
        // usvg needs a face for the text run before it can try per-character fallbacks.
        resolver.select_font = Box::new(move |font, fontdb| {
            select_font(font, fontdb).or_else(|| {
                fontdb.query(&usvg::fontdb::Query {
                    families: &[usvg::fontdb::Family::Name(BUNDLED_CJK_FAMILY)],
                    weight: usvg::fontdb::Weight(font.weight()),
                    stretch: font.stretch().into(),
                    style: font.style().into(),
                })
            })
        });
    }
    resolver
}

// A document with more distinct fallback characters than this is unusual enough
// that keeping the stock resolver is safer than retaining an unbounded index.
#[cfg(not(target_arch = "wasm32"))]
const PDF_FONT_FALLBACK_INDEX_MAX_CHARS: usize = 4_096;

// Coverage is stored as one Option<bool> slot per visited face position. Cap the
// total logical slot length as well as the number of characters so Vec capacity
// and HashMap metadata cannot grow with an unbounded system font inventory.
#[cfg(not(target_arch = "wasm32"))]
const PDF_FONT_FALLBACK_INDEX_MAX_FACE_SLOTS: usize = 262_144;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
struct PdfFontFallbackIndex {
    database: Option<(std::sync::Weak<usvg::fontdb::Database>, usize)>,
    coverage_by_char: std::collections::HashMap<char, Vec<Option<bool>>>,
    face_slot_count: usize,
    disabled: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl PdfFontFallbackIndex {
    fn new() -> Self {
        Self {
            database: None,
            coverage_by_char: std::collections::HashMap::new(),
            face_slot_count: 0,
            disabled: false,
        }
    }

    fn disable(&mut self) {
        self.coverage_by_char.clear();
        self.face_slot_count = 0;
        self.disabled = true;
    }

    fn select(
        &mut self,
        c: char,
        used_fonts: &[usvg::fontdb::ID],
        fontdb: &std::sync::Arc<usvg::fontdb::Database>,
        max_chars: usize,
        max_face_slots: usize,
    ) -> PdfFontFallbackLookup {
        if self.disabled {
            return PdfFontFallbackLookup::Default;
        }

        // A custom select_font callback may add faces through Arc::make_mut. Cached
        // IDs and ordering only describe the exact database observed on first use;
        // fall back globally if that identity or face inventory changes.
        let database = std::sync::Arc::downgrade(fontdb);
        let face_count = fontdb.len();
        match self.database.as_ref() {
            None => self.database = Some((database, face_count)),
            Some((cached, cached_face_count))
                if *cached_face_count != face_count
                    || !std::sync::Weak::ptr_eq(cached, &database) =>
            {
                self.disable();
                return PdfFontFallbackLookup::Default;
            }
            Some(_) => {}
        }

        if !self.coverage_by_char.contains_key(&c) {
            if self.coverage_by_char.len() >= max_chars {
                self.disable();
                return PdfFontFallbackLookup::Default;
            }
            self.coverage_by_char.insert(c, Vec::new());
        }

        // Preserve usvg 0.45's exact short-circuit order: exclusion and face
        // compatibility are checked before the potentially expensive cmap probe,
        // and the first supporting face returns immediately. The index only
        // replaces has_char calls that stock usvg would otherwise repeat.
        let base_face = fontdb.face(used_fonts[0]);
        for (face_index, face) in fontdb.faces().enumerate() {
            if used_fonts.contains(&face.id) {
                continue;
            }
            let Some(base_face) = base_face else {
                return PdfFontFallbackLookup::Cached(None);
            };
            if base_face.style != face.style
                && base_face.weight != face.weight
                && base_face.stretch != face.stretch
            {
                continue;
            }

            let cached = self
                .coverage_by_char
                .get(&c)
                .and_then(|coverage| coverage.get(face_index))
                .copied()
                .flatten();
            let supports_char = match cached {
                Some(supports_char) => supports_char,
                None => {
                    let Some(required_len) = face_index.checked_add(1) else {
                        self.disable();
                        return PdfFontFallbackLookup::Default;
                    };
                    let current_len = self
                        .coverage_by_char
                        .get(&c)
                        .map_or(0, |coverage| coverage.len());
                    let additional_slots = required_len.saturating_sub(current_len);
                    let Some(next_face_slot_count) =
                        self.face_slot_count.checked_add(additional_slots)
                    else {
                        self.disable();
                        return PdfFontFallbackLookup::Default;
                    };
                    if next_face_slot_count > max_face_slots {
                        self.disable();
                        return PdfFontFallbackLookup::Default;
                    }

                    let supports_char = pdf_font_face_has_char(fontdb, face.id, c);
                    let coverage = self
                        .coverage_by_char
                        .get_mut(&c)
                        .expect("fallback coverage was inserted above");
                    if coverage.len() < required_len {
                        coverage.resize(required_len, None);
                        self.face_slot_count = next_face_slot_count;
                    }
                    coverage[face_index] = Some(supports_char);
                    supports_char
                }
            };
            if supports_char {
                return PdfFontFallbackLookup::Cached(Some(face.id));
            }
        }

        PdfFontFallbackLookup::Cached(None)
    }
}

#[cfg(not(target_arch = "wasm32"))]
enum PdfFontFallbackLookup {
    Cached(Option<usvg::fontdb::ID>),
    Default,
}

#[cfg(not(target_arch = "wasm32"))]
fn pdf_font_face_has_char(fontdb: &usvg::fontdb::Database, id: usvg::fontdb::ID, c: char) -> bool {
    fontdb
        .with_face_data(id, |font_data, face_index| {
            ttf_parser::Face::parse(font_data, face_index)
                .ok()
                .and_then(|face| face.glyph_index(c))
                .is_some()
        })
        .unwrap_or(false)
}

/// Builds the bounded fallback selector used by compatibility PDF conversion.
///
/// The limits are arguments so integration tests can exercise overflow without
/// manufacturing a production-sized font database. Callers should normally use
/// [`svgs_to_pdf_with_options`] instead.
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub fn pdf_font_fallback_selector_with_limits(
    max_chars: usize,
    max_face_slots: usize,
) -> usvg::FallbackSelectionFn<'static> {
    let index = std::sync::Mutex::new(PdfFontFallbackIndex::new());
    let default_selector = usvg::FontResolver::default_fallback_selector();

    Box::new(move |c, used_fonts, fontdb| {
        let lookup = match index.lock() {
            Ok(mut index) => index.select(c, used_fonts, fontdb, max_chars, max_face_slots),
            Err(_) => PdfFontFallbackLookup::Default,
        };
        match lookup {
            PdfFontFallbackLookup::Cached(id) => id,
            PdfFontFallbackLookup::Default => default_selector(c, used_fonts, fontdb),
        }
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn warn_missing_family(
    fontdb: &usvg::fontdb::Database,
    kind: &str,
    family: &str,
    option_name: &str,
) {
    if !font_family_exists(fontdb, family) {
        eprintln!(
            "WARN: fallback {kind} font '{family}' not found.\n      한글 또는 수식이 빈칸으로 렌더링될 수 있습니다.\n      {option_name} \"<family>\" 로 설치된 폰트를 지정하세요."
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn font_family_exists(fontdb: &usvg::fontdb::Database, family: &str) -> bool {
    fontdb.faces().any(|face| {
        face.families
            .iter()
            .any(|(name, _)| name == family || name.eq_ignore_ascii_case(family))
    })
}

/// SVG에서 없는 한글 폰트명에 fallback 추가
#[cfg(not(target_arch = "wasm32"))]
fn add_font_fallbacks(svg: &str, options: &PdfExportOptions) -> String {
    let serif = css_family_for_attr(&options.fallback_serif);
    let sans = css_family_for_attr(&options.fallback_sans);
    svg.replace(
        "font-family=\"휴먼명조\"",
        &format!("font-family=\"휴먼명조, {serif}, serif\""),
    )
    .replace(
        "font-family=\"HCI Poppy\"",
        &format!("font-family=\"HCI Poppy, {sans}, sans-serif\""),
    )
}

/// #3772: bold `<text>`/`<tspan>` 에서만 ExtraLight 를 뺀다.
///
/// SVG 생성기가 이미 뺀 경우 no-op. 외부 SVG 나 옛 골든을 svg2pdf 에 넣을 때도
/// ExtraLight(200) 이 bold 로 남지 않게 하는 PDF 직전 안전망이다.
#[cfg(not(target_arch = "wasm32"))]
fn drop_extralight_from_bold_svg_runs(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(rel) = rest.find('<') {
        out.push_str(&rest[..rel]);
        rest = &rest[rel..];
        let end = rest.find('>').map(|i| i + 1).unwrap_or(rest.len());
        let tag = &rest[..end];
        rest = &rest[end..];
        if svg_tag_is_text_run(tag) && svg_tag_is_bold_weight(tag) {
            out.push_str(&crate::renderer::drop_noto_sans_kr_extralight(tag));
        } else {
            out.push_str(tag);
        }
    }
    out.push_str(rest);
    out
}

#[cfg(not(target_arch = "wasm32"))]
fn svg_tag_is_text_run(tag: &str) -> bool {
    let Some(rest) = tag.strip_prefix('<') else {
        return false;
    };
    let name = rest
        .split(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
        .next()
        .unwrap_or("");
    name.eq_ignore_ascii_case("text") || name.eq_ignore_ascii_case("tspan")
}

#[cfg(not(target_arch = "wasm32"))]
fn svg_tag_is_bold_weight(tag: &str) -> bool {
    let lower = tag.to_ascii_lowercase();
    if lower.contains("font-weight=\"bold\"") || lower.contains("font-weight='bold'") {
        return true;
    }
    for weight in ["600", "700", "800", "900"] {
        if lower.contains(&format!("font-weight=\"{weight}\""))
            || lower.contains(&format!("font-weight='{weight}'"))
        {
            return true;
        }
    }
    false
}

/// SVG→PDF 직전에 generic 폴백·수식 폰트·bold ExtraLight 제거를 적용한다.
#[cfg(not(target_arch = "wasm32"))]
pub fn apply_pdf_font_options(svg: &str, options: &PdfExportOptions) -> String {
    let svg = add_font_fallbacks(svg, options);
    let svg = drop_extralight_from_bold_svg_runs(&svg);
    if let Some(equation_font) = options.equation_font.as_deref() {
        let attr = format!(
            "font-family=\"{}\"",
            escape_xml_attr(&equation_font_chain(equation_font))
        );
        svg.replace(
            crate::renderer::equation::svg_render::DEFAULT_EQUATION_FONT_FAMILY_ATTR,
            &attr,
        )
    } else {
        svg
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn equation_font_chain(equation_font: &str) -> String {
    if equation_font.contains(',') {
        return equation_font.trim().to_string();
    }
    let first = css_family_for_attr(equation_font);
    let default = crate::renderer::equation::equation_font_family!();
    if first == "'Latin Modern Math'" {
        default.to_string()
    } else {
        format!("{first}, {default}")
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn first_font_family(value: &str) -> String {
    value
        .split(',')
        .next()
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string()
}

#[cfg(not(target_arch = "wasm32"))]
fn css_family_for_attr(family: &str) -> String {
    let family = family.trim();
    if family.eq_ignore_ascii_case("serif")
        || family.eq_ignore_ascii_case("sans-serif")
        || family.eq_ignore_ascii_case("monospace")
    {
        return family.to_string();
    }
    let escaped = escape_xml_attr(family);
    format!("'{escaped}'")
}

#[cfg(not(target_arch = "wasm32"))]
fn escape_xml_attr(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            // XML 1.0 허용 문자: #x9 | #xA | #xD | [#x20-#xD7FF] | [#xE000-#xFFFD] | [#x10000-#x10FFFF]
            // 그 외(제어문자 등)는 제거 — PDF 에 심는 XMP 메타데이터가 불법 XML 이 되지 않도록 (#3382 계열)
            '\u{09}' | '\u{0A}' | '\u{0D}' => escaped.push(ch),
            '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}' => {
                escaped.push(ch)
            }
            _ => {} // XML 무효 문자 제거
        }
    }
    escaped
}

/// [#3824] PDF 텍스트 표면(`ToUnicode`)의 한컴 PUA 를 표준 코드포인트로 바꾼다.
///
/// #3385 가 `export-text` 표면을 고쳤지만, 사용자가 실제로 검색하는 **PDF 표면**은
/// 그대로 PUA 를 내보내고 있었다. "①" 을 검색하면 안 걸리고 스크린리더는 사설 영역
/// 문자를 읽는다.
///
/// **렌더 결정은 건드리지 않는다.** 글리프 선택은 PUA 로 두어야 fallback 이 맞는다
/// (`map_pua_bullet_char` 주석 참조). 바꿀 곳은 글리프 → 유니코드 대응표뿐이다.
///
/// 매핑은 새로 짓지 않고 텍스트 표면이 쓰는 표(`pua_to_text_surface`)를 그대로
/// 재사용한다 — 두 표면이 갈리지 않게 하는 것이 이 수정의 요지다.
///
/// ## 왜 바이트 수준인가
///
/// `ToUnicode` CMap 은 svg2pdf 가 만든다. 그런데 한컴 PUA 의 뜻은 **rhwp 도메인
/// 지식**이라 범용 SVG 변환기가 알 이유가 없다. 그래서 rhwp 가 자기 출력에서
/// 대응표만 고친다.
///
/// 안전 근거 — 실측으로 확인한 세 성질에 기댄다.
///   1. CMap 스트림은 **비압축**이다(`/Type /CMap`, `/Filter` 없음).
///   2. svg2pdf 는 `beginbfchar` 만 쓴다(`beginbfrange` 0개).
///   3. 대체 문자열이 원본보다 짧으므로 **공백으로 채워 길이를 보존**한다 →
///      `/Length` 와 xref 오프셋을 건드리지 않는다. 채움 공백은 꺾쇠 **안**에
///      들어가는데(`<2460    >`), PDF 명세상 16진 문자열 안의 공백은 무시되므로
///      `<2460>` 과 같은 값이다.
///
/// 길이가 늘어나는 경우(다중 문자 대체)는 **건너뛴다** — 길이 보존이 깨지기 때문이다.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn remap_pua_in_tounicode(pdf: &mut [u8]) {
    const BEGIN: &[u8] = b"beginbfchar";
    const END: &[u8] = b"endbfchar";
    let mut cursor = 0usize;
    while let Some(rel) = find_bytes(&pdf[cursor..], BEGIN) {
        let start = cursor + rel + BEGIN.len();
        let Some(rel_end) = find_bytes(&pdf[start..], END) else {
            break;
        };
        let end = start + rel_end;
        remap_bfchar_block(&mut pdf[start..end]);
        cursor = end + END.len();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn find_bytes(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

/// `<src> <dst>` 쌍이 늘어선 블록에서 dst 만 고친다.
#[cfg(not(target_arch = "wasm32"))]
fn remap_bfchar_block(block: &mut [u8]) {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < block.len() {
        if block[i] == b'<' {
            match block[i + 1..].iter().position(|&b| b == b'>') {
                Some(rel) => {
                    spans.push((i + 1, i + 1 + rel));
                    i += rel + 2;
                }
                None => break,
            }
            continue;
        }
        i += 1;
    }
    // 짝수 번째가 src, 홀수 번째가 dst 다.
    for pair in spans.chunks(2) {
        let dst = match pair {
            [_src, dst] => *dst,
            _ => continue,
        };
        let (s, e) = dst;
        let text = match utf16be_hex_to_string(&block[s..e]) {
            Some(t) => t,
            None => continue,
        };
        let mapped = crate::renderer::composer::body_text_surface(&text);
        if mapped.as_ref() == text.as_str() {
            continue;
        }
        let hex = string_to_utf16be_hex(mapped.as_ref());
        if hex.len() > e - s {
            continue; // 길이 보존이 깨진다 — 손대지 않는다
        }
        block[s..s + hex.len()].copy_from_slice(hex.as_bytes());
        for b in &mut block[s + hex.len()..e] {
            *b = b' ';
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn utf16be_hex_to_string(hex: &[u8]) -> Option<String> {
    if hex.is_empty() || !hex.len().is_multiple_of(4) {
        return None;
    }
    let mut units = Vec::with_capacity(hex.len() / 4);
    for quad in hex.chunks(4) {
        let mut v: u16 = 0;
        for &b in quad {
            let d = (b as char).to_digit(16)? as u16;
            v = v.checked_mul(16)?.checked_add(d)?;
        }
        units.push(v);
    }
    String::from_utf16(&units).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn string_to_utf16be_hex(s: &str) -> String {
    let mut out = String::new();
    for unit in s.encode_utf16() {
        out.push_str(&format!("{unit:04X}"));
    }
    out
}

/// 단일 SVG를 PDF로 변환
#[cfg(not(target_arch = "wasm32"))]
pub fn svg_to_pdf(svg_content: &str) -> Result<Vec<u8>, String> {
    svgs_to_pdf(&[svg_content.to_string()])
}

/// 단일 SVG를 옵션 기반 PDF로 변환
#[cfg(not(target_arch = "wasm32"))]
pub fn svg_to_pdf_with_options(
    svg_content: &str,
    options: &PdfExportOptions,
) -> Result<Vec<u8>, String> {
    svgs_to_pdf_with_options(&[svg_content.to_string()], options)
}

/// #3773: 한 페이지의 svg2pdf `SubsetError` 를 문서 전체 실패로 올리지 않는다.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Svg2pdfPageIsolation {
    /// 서브셋과 무관한 변환 오류. 문서 전체를 실패시킨다.
    Fatal,
    /// `embed_text=true` 첫 실패. 글리프 path 변환으로 한 번 재시도한다.
    RetryWithoutEmbedText,
    /// 재시도 뒤에도 `SubsetError`. 해당 페이지만 건너뛴다.
    SkipPage,
}

/// svg2pdf 페이지 변환 오류를 격리 정책으로 분류한다.
#[cfg(not(target_arch = "wasm32"))]
pub fn classify_svg2pdf_page_error(
    err: &svg2pdf::ConversionError,
    embed_text: bool,
    already_retried: bool,
) -> Svg2pdfPageIsolation {
    if !matches!(err, svg2pdf::ConversionError::SubsetError(_)) {
        return Svg2pdfPageIsolation::Fatal;
    }
    if embed_text && !already_retried {
        Svg2pdfPageIsolation::RetryWithoutEmbedText
    } else {
        Svg2pdfPageIsolation::SkipPage
    }
}

/// 시험용 dummy `SubsetError`. 실제 폰트 ID 가 없어도 격리 분기를 탈 수 있다.
#[cfg(not(target_arch = "wasm32"))]
pub fn svg2pdf_subset_error_stub() -> svg2pdf::ConversionError {
    svg2pdf::ConversionError::SubsetError(usvg::fontdb::ID::dummy())
}

/// 시험용 비-Subset 변환 오류. 문서 전체 실패 분기를 고정한다.
#[cfg(not(target_arch = "wasm32"))]
pub fn svg2pdf_invalid_image_error() -> svg2pdf::ConversionError {
    svg2pdf::ConversionError::InvalidImage
}

/// svg2pdf `to_chunk` 래퍼. 시험이 성공 경로를 재사용할 때 쓴다.
#[cfg(not(target_arch = "wasm32"))]
pub fn svg2pdf_to_chunk(
    tree: &usvg::Tree,
    embed_text: bool,
) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError> {
    let mut conversion = svg2pdf::ConversionOptions::default();
    conversion.embed_text = embed_text;
    svg2pdf::to_chunk(tree, conversion)
}

/// The outcome of a requested page in the SVG compatibility backend.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SvgPdfPageStatus {
    EmbeddingEnabled,
    PathsRequested,
    PathsFallback,
    SkippedSubsetError,
}

/// Page numbers in this report are zero based. `request_index` refers to the
/// input slice, so callers can map selections, duplicates and reordered pages.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SvgPdfPageReport {
    pub request_index: usize,
    pub output_index: Option<usize>,
    pub status: SvgPdfPageStatus,
}

#[cfg(not(target_arch = "wasm32"))]
pub struct SvgPdfExport {
    pub bytes: Vec<u8>,
    pub pages: Vec<SvgPdfPageReport>,
}

#[cfg(not(target_arch = "wasm32"))]
struct ConvertedSvgPage {
    chunk: pdf_writer::Chunk,
    svg_ref: pdf_writer::Ref,
    status: SvgPdfPageStatus,
}

#[cfg(not(target_arch = "wasm32"))]
fn convert_page_chunk<F>(
    tree: &usvg::Tree,
    embed_text: bool,
    page_index: usize,
    to_chunk: &mut F,
) -> Result<Option<ConvertedSvgPage>, String>
where
    F: FnMut(
        &usvg::Tree,
        bool,
    ) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError>,
{
    match to_chunk(tree, embed_text) {
        Ok((chunk, svg_ref)) => Ok(Some(ConvertedSvgPage {
            chunk,
            svg_ref,
            status: if embed_text {
                SvgPdfPageStatus::EmbeddingEnabled
            } else {
                SvgPdfPageStatus::PathsRequested
            },
        })),
        Err(err) => match classify_svg2pdf_page_error(&err, embed_text, false) {
            Svg2pdfPageIsolation::Fatal => Err(format!("SVG→chunk 변환 실패: {:?}", err)),
            Svg2pdfPageIsolation::RetryWithoutEmbedText => {
                eprintln!(
                    "WARN: 페이지 {} svg2pdf SubsetError({err:?}) — embed_text=false 로 재시도합니다.",
                    page_index + 1
                );
                match to_chunk(tree, false) {
                    Ok((chunk, svg_ref)) => Ok(Some(ConvertedSvgPage {
                        chunk,
                        svg_ref,
                        status: SvgPdfPageStatus::PathsFallback,
                    })),
                    Err(err2) => match classify_svg2pdf_page_error(&err2, false, true) {
                        Svg2pdfPageIsolation::SkipPage => {
                            eprintln!(
                                "WARN: 페이지 {} svg2pdf SubsetError({err2:?}) — 이 페이지만 건너뛰고 PDF 를 계속합니다.",
                                page_index + 1
                            );
                            Ok(None)
                        }
                        Svg2pdfPageIsolation::Fatal
                        | Svg2pdfPageIsolation::RetryWithoutEmbedText => {
                            Err(format!("SVG→chunk 변환 실패: {:?}", err2))
                        }
                    },
                }
            }
            Svg2pdfPageIsolation::SkipPage => {
                eprintln!(
                    "WARN: 페이지 {} svg2pdf SubsetError({err:?}) — 이 페이지만 건너뛰고 PDF 를 계속합니다.",
                    page_index + 1
                );
                Ok(None)
            }
        },
    }
}

/// 여러 SVG 페이지를 단일 다중 페이지 PDF로 생성
#[cfg(not(target_arch = "wasm32"))]
pub fn svgs_to_pdf(svg_pages: &[String]) -> Result<Vec<u8>, String> {
    svgs_to_pdf_with_options(svg_pages, &PdfExportOptions::default())
}

/// 여러 SVG 페이지를 옵션 기반 단일 다중 페이지 PDF로 생성
#[cfg(not(target_arch = "wasm32"))]
pub fn svgs_to_pdf_with_options(
    svg_pages: &[String],
    export_options: &PdfExportOptions,
) -> Result<Vec<u8>, String> {
    svgs_to_pdf_with_to_chunk(svg_pages, export_options, svg2pdf_to_chunk)
}

/// [#6612] 페이지 SVG 안의 `data:image/svg+xml` 그림을 이미지째 읽는 usvg 리졸버.
///
/// rhwp 는 WMF·EMF·AI 그림을 SVG 로 바꿔 `<image href="data:image/svg+xml;base64,…">` 로
/// 심는다. usvg 의 기본 데이터 리졸버는 이런 하위 SVG 를 `load_sub_svg` 로 읽는데, 그 함수는
/// SVG 규격("`<image>` 가 참조한 SVG 는 자기 안에 `<image>` 를 둘 수 없다")대로 하위 SVG 의
/// `<image>` 를 전부 버린다. 비트맵을 품은 WMF(`<svg viewBox><image href="data:image/png"/></svg>`)
/// 는 그래서 PDF 에서 빈칸이 됐다(hwp3-sample14 그림 13장 전부). 페이지 SVG 와 하위 SVG 를
/// 모두 rhwp 가 만들므로 하위 SVG 를 같은 옵션으로 파싱해 이미지를 유지한다. 다른 mime 은
/// usvg 기본 리졸버가 처리한다.
#[cfg(not(target_arch = "wasm32"))]
fn pdf_image_href_resolver() -> usvg::ImageHrefResolver<'static> {
    let default_data = usvg::ImageHrefResolver::default_data_resolver();
    usvg::ImageHrefResolver {
        resolve_data: Box::new(move |mime, data, opts| match mime {
            "image/svg+xml" => match usvg::Tree::from_data(&data, opts) {
                Ok(tree) => Some(usvg::ImageKind::SVG(tree)),
                Err(e) => {
                    eprintln!("경고: PDF 변환 중 하위 SVG 그림을 파싱하지 못해 건너뜁니다: {e}");
                    None
                }
            },
            _ => default_data(mime, data, opts),
        }),
        resolve_string: usvg::ImageHrefResolver::default_string_resolver(),
    }
}

/// 페이지별 `to_chunk` 를 주입할 수 있는 PDF 변환.
///
/// #3773: `SubsetError` 는 경고로 강등하고 나머지 페이지를 계속한다.
#[cfg(not(target_arch = "wasm32"))]
pub fn svgs_to_pdf_with_to_chunk<F>(
    svg_pages: &[String],
    export_options: &PdfExportOptions,
    to_chunk: F,
) -> Result<Vec<u8>, String>
where
    F: FnMut(
        &usvg::Tree,
        bool,
    ) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError>,
{
    svgs_to_pdf_with_report_and_to_chunk(svg_pages, export_options, to_chunk)
        .map(|export| export.bytes)
}

/// Injection point to verify the report for svg2pdf conversion failures.
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub fn svgs_to_pdf_with_report_and_to_chunk<F>(
    svg_pages: &[String],
    export_options: &PdfExportOptions,
    to_chunk: F,
) -> Result<SvgPdfExport, String>
where
    F: FnMut(
        &usvg::Tree,
        bool,
    ) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError>,
{
    svgs_to_pdf_annotations_impl(
        svg_pages,
        &vec![Vec::new(); svg_pages.len()],
        export_options,
        to_chunk,
        &[],
        &[],
        None,
        None,
    )
}

/// 페이지와 같은 순서의 링크 사각형을 PDF annotation으로 저장한다.
#[cfg(not(target_arch = "wasm32"))]
pub fn svgs_to_pdf_with_links(
    svg_pages: &[String],
    links: &[Vec<super::hyperlinks::PdfLink>],
    options: &PdfExportOptions,
) -> Result<Vec<u8>, String> {
    svgs_to_pdf_with_links_and_to_chunk(svg_pages, links, options, svg2pdf_to_chunk)
}

/// 페이지 변환 실패 시 링크 귀속도 검증하는 주입점.
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub fn svgs_to_pdf_with_links_and_to_chunk<F>(
    svg_pages: &[String],
    links: &[Vec<super::hyperlinks::PdfLink>],
    export_options: &PdfExportOptions,
    to_chunk: F,
) -> Result<Vec<u8>, String>
where
    F: FnMut(
        &usvg::Tree,
        bool,
    ) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError>,
{
    svgs_to_pdf_annotations_impl(
        svg_pages,
        links,
        export_options,
        to_chunk,
        &[],
        &[],
        None,
        None,
    )
    .map(|export| export.bytes)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn svgs_to_pdf_with_annotations(
    svg_pages: &[String],
    links: &[Vec<super::hyperlinks::PdfLink>],
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    options: &PdfExportOptions,
) -> Result<Vec<u8>, String> {
    svgs_to_pdf_with_annotations_report(svg_pages, links, destinations, options)
        .map(|export| export.bytes)
}

/// Export the PDF and report which requested pages and text modes made it into the file.
#[cfg(not(target_arch = "wasm32"))]
pub fn svgs_to_pdf_with_annotations_report(
    svg_pages: &[String],
    links: &[Vec<super::hyperlinks::PdfLink>],
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    options: &PdfExportOptions,
) -> Result<SvgPdfExport, String> {
    svgs_to_pdf_with_document_navigation(svg_pages, links, destinations, &[], options, None)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn svgs_to_pdf_with_document_navigation(
    svg_pages: &[String],
    links: &[Vec<super::hyperlinks::PdfLink>],
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    outline: &[PdfOutlineEntry],
    options: &PdfExportOptions,
    reusable_fontdb: Option<&std::sync::Arc<usvg::fontdb::Database>>,
) -> Result<SvgPdfExport, String> {
    svgs_to_pdf_annotations_impl(
        svg_pages,
        links,
        options,
        svg2pdf_to_chunk,
        destinations,
        outline,
        reusable_fontdb,
        None,
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn compatibility_options(
    export_options: &PdfExportOptions,
    reusable_fontdb: Option<&std::sync::Arc<usvg::fontdb::Database>>,
) -> usvg::Options<'static> {
    let fontdb = reusable_fontdb
        .cloned()
        .unwrap_or_else(|| std::sync::Arc::new(create_fontdb(export_options)));
    usvg::Options {
        font_resolver: compatibility_pdf_font_resolver(&fontdb, &export_options.fallback_serif),
        fontdb,
        image_href_resolver: pdf_image_href_resolver(),
        ..Default::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn compatibility_tree(
    svg: &str,
    export_options: &PdfExportOptions,
    options: &usvg::Options<'_>,
    page_index: usize,
    observing: bool,
) -> Result<usvg::Tree, String> {
    let svg_with_fallback = apply_pdf_font_options(svg, export_options);
    let (svg_with_bold, bold_report) =
        prepare_svg_with_synthetic_bold(&svg_with_fallback, options)?;
    if observing && bold_report.unsupported_texts > 0 {
        return Err("합성 굵기 적용을 확인할 수 없습니다.".into());
    }
    if bold_report.unsupported_texts > 0 {
        eprintln!(
            "경고: PDF {}페이지의 굵게 text {}개는 혼합 글꼴/복잡한 paint로 합성하지 못했습니다.",
            page_index + 1,
            bold_report.unsupported_texts
        );
    }
    let (tree, italic_report) = parse_svg_with_synthetic_italic(&svg_with_bold, options)
        .map_err(|e| format!("SVG 파싱 실패: {}", e))?;
    if observing && italic_report.unsupported_texts > 0 {
        return Err("합성 기울임 적용을 확인할 수 없습니다.".into());
    }
    if italic_report.unsupported_texts > 0 {
        eprintln!(
            "경고: PDF {}페이지의 기울임 text {}개는 혼합 글꼴/복잡한 배치로 합성하지 못했습니다.",
            page_index + 1,
            italic_report.unsupported_texts,
        );
    }

    Ok(tree)
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "pdf_font_observation.rs"]
pub(crate) mod font_observation;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn svgs_to_pdf_annotations_impl<F>(
    svg_pages: &[String],
    links: &[Vec<super::hyperlinks::PdfLink>],
    export_options: &PdfExportOptions,
    mut to_chunk: F,
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    outline: &[PdfOutlineEntry],
    reusable_fontdb: Option<&std::sync::Arc<usvg::fontdb::Database>>,
    mut observer: Option<&mut font_observation::Observer>,
) -> Result<SvgPdfExport, String>
where
    F: FnMut(
        &usvg::Tree,
        bool,
    ) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError>,
{
    if links.len() != svg_pages.len() {
        return Err("PDF 페이지와 링크 목록의 길이가 다릅니다".into());
    }
    if svg_pages.is_empty() {
        return Err("페이지가 없습니다".to_string());
    }
    let mut pages = SvgPdfPages::new(svg_pages.len(), export_options, reusable_fontdb);
    for svg in svg_pages {
        pages.push(svg, &mut to_chunk, observer.as_deref_mut(), false)?;
    }
    pages.finish(links, destinations, outline)
}

#[cfg(not(target_arch = "wasm32"))]
struct PageData {
    chunk: pdf_writer::Chunk,
    svg_ref: pdf_writer::Ref,
    width: f32,
    height: f32,
    source_index: usize,
}

#[cfg(not(target_arch = "wasm32"))]
struct PdfPageResult {
    page: PageData,
    status: SvgPdfPageStatus,
    font: Option<std::path::PathBuf>,
}

/// Retain PDF chunks and metadata, plus at most one small text SVG per worker.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct SvgPdfPages<'a> {
    options: usvg::Options<'static>,
    export_options: &'a PdfExportOptions,
    pages: Vec<PageData>,
    reports: Vec<SvgPdfPageReport>,
    image_cache: Option<std::sync::Arc<svg2pdf::RasterImageCache>>,
    start_on_text: bool,
    pool: Option<rayon::ThreadPool>,
    pending: Vec<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<'a> SvgPdfPages<'a> {
    pub(crate) fn new(
        page_count: usize,
        export_options: &'a PdfExportOptions,
        reusable_fontdb: Option<&std::sync::Arc<usvg::fontdb::Database>>,
    ) -> Self {
        Self {
            options: compatibility_options(export_options, reusable_fontdb),
            export_options,
            pages: Vec::with_capacity(page_count),
            reports: Vec::with_capacity(page_count),
            image_cache: (page_count > 1)
                .then(|| std::sync::Arc::new(svg2pdf::RasterImageCache::new(2 * 1024 * 1024))),
            start_on_text: false,
            pool: None,
            pending: Vec::new(),
        }
    }

    pub(crate) fn fontdb(&self) -> &usvg::fontdb::Database {
        &self.options.fontdb
    }

    pub(crate) fn enable_text_workers(&mut self) {
        // A supplied path or an attempted snapshot is not proof that a file
        // fitted in the budget. Avoid starting a pool with nothing to share.
        self.start_on_text = self
            .options
            .fontdb
            .faces()
            .any(|face| matches!(face.source, usvg::fontdb::Source::Binary(_)));
    }

    fn start_text_workers(&mut self) {
        self.start_on_text = false;
        let limit = std::env::var("RHWP_PDF_WORKERS")
            .ok()
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(4)
            .clamp(1, 4);
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(limit));
        if workers > 1 {
            self.pool = rayon::ThreadPoolBuilder::new()
                .num_threads(workers)
                .build()
                .ok();
        }
    }

    pub(crate) fn queue_document_page(
        &mut self,
        svg: String,
        snapshot: bool,
    ) -> Result<(), String> {
        // A font inventory change is a barrier. Images and filters can expand
        // far beyond their input size, so keep them on the caller thread.
        // Bound the combined SVG input as well as the task count. If a page
        // would consume more than half a batch, convert it on its own.
        const BATCH_BYTES: usize = 512 * 1024;
        if (self.start_on_text || self.pool.is_some())
            && !snapshot
            && svg.len() <= BATCH_BYTES / 2
            && !["<image", ":image", "<filter", ":filter", "data:"]
                .iter()
                .any(|marker| svg.contains(marker))
        {
            if self.start_on_text {
                self.start_text_workers();
            }
            if let Some(workers) = self.pool.as_ref().map(|pool| pool.current_num_threads()) {
                let queued: usize = self.pending.iter().map(String::len).sum();
                if queued + svg.len() > BATCH_BYTES {
                    self.flush()?;
                }
                self.pending.push(svg);
                if self.pending.len() == workers {
                    self.flush()?;
                }
                return Ok(());
            }
        }
        self.flush()?;
        // Image pages never enter the text worker pool. Keep the cache local to
        // this export and preserve the same path for text and single-page jobs.
        if let Some(cache) = self
            .image_cache
            .as_ref()
            .filter(|_| svg.contains("<image") || svg.contains(":image"))
            .cloned()
        {
            return self.push(
                &svg,
                &mut |tree, embed_text| {
                    let mut options = svg2pdf::ConversionOptions::default();
                    options.embed_text = embed_text;
                    svg2pdf::to_chunk_with_image_cache(tree, options, cache.clone())
                },
                None,
                snapshot,
            );
        }
        self.push(&svg, &mut svg2pdf_to_chunk, None, snapshot)
    }

    fn flush(&mut self) -> Result<(), String> {
        use rayon::prelude::*;
        let Some(pool) = self.pool.as_ref().filter(|_| !self.pending.is_empty()) else {
            return Ok(());
        };
        // A fallback may select a file outside the snapshot. Defer its entire
        // embedding to the caller so only one page owns copied fonts at a time.
        // Keep the shaped tree to avoid parsing the same input twice.
        enum Page {
            Ready(Option<PdfPageResult>),
            Deferred(Box<usvg::Tree>),
        }
        let first = self.reports.len();
        let results: Vec<_> = pool.install(|| {
            self.pending
                .par_iter()
                .enumerate()
                .map(|(i, svg)| {
                    let index = first + i;
                    let tree =
                        compatibility_tree(svg, self.export_options, &self.options, index, false)?;
                    if self.export_options.embed_text && needs_font_copy(&tree) {
                        return Ok(Page::Deferred(Box::new(tree)));
                    }
                    self.convert(index, tree, &mut svg2pdf_to_chunk, None, false)
                        .map(Page::Ready)
                })
                .collect()
        });
        self.pending.clear();
        // Consume both kinds in input order, including skipped pages and errors.
        for result in results {
            let page = match result? {
                Page::Ready(page) => page,
                Page::Deferred(tree) => self.convert(
                    self.reports.len(),
                    *tree,
                    &mut svg2pdf_to_chunk,
                    None,
                    false,
                )?,
            };
            self.append(page);
        }
        Ok(())
    }

    fn push<F>(
        &mut self,
        svg: &str,
        to_chunk: &mut F,
        observer: Option<&mut font_observation::Observer>,
        snapshot_first_font: bool,
    ) -> Result<(), String>
    where
        F: FnMut(
            &usvg::Tree,
            bool,
        ) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError>,
    {
        let tree = compatibility_tree(
            svg,
            self.export_options,
            &self.options,
            self.reports.len(),
            observer.is_some(),
        )?;
        let result = self.convert(
            self.reports.len(),
            tree,
            to_chunk,
            observer,
            snapshot_first_font,
        )?;
        self.append(result);
        Ok(())
    }

    fn convert<F>(
        &self,
        page_index: usize,
        tree: usvg::Tree,
        to_chunk: &mut F,
        observer: Option<&mut font_observation::Observer>,
        snapshot_first_font: bool,
    ) -> Result<Option<PdfPageResult>, String>
    where
        F: FnMut(
            &usvg::Tree,
            bool,
        ) -> Result<(pdf_writer::Chunk, pdf_writer::Ref), svg2pdf::ConversionError>,
    {
        let observing = observer.is_some();
        if let Some(observer) = observer {
            observer.record(page_index, &tree)?;
        }

        // [Task #2264] 텍스트 임베드(폰트 서브셋)가 PDF 변환 메모리의 지배항이다.
        // `embed_text=false` 면 글리프를 path 로 변환해 서브셋 경로를 통째로 건너뛴다.
        // [#3773] SubsetError 는 페이지 단위로 격리한다.
        let Some(ConvertedSvgPage {
            chunk,
            svg_ref,
            status,
        }) = convert_page_chunk(&tree, self.export_options.embed_text, page_index, to_chunk)?
        else {
            if observing {
                return Err("글꼴 관측 중 페이지가 누락됐습니다.".into());
            }
            return Ok(None);
        };
        let dpi_ratio = 72.0 / 96.0; // 96 DPI → 72 pt
        let w = tree.size().width() * dpi_ratio;
        let h = tree.size().height() * dpi_ratio;

        if observing && status != SvgPdfPageStatus::EmbeddingEnabled {
            return Err("글꼴 관측 중 PDF 글꼴 임베딩이 변경됐습니다.".into());
        }
        let font = if snapshot_first_font && !observing && self.export_options.font_paths.is_empty()
        {
            match find_text_font(tree.root(), &mut |_| true)
                .and_then(|id| tree.fontdb().face_source(id))
            {
                Some((usvg::fontdb::Source::File(path), _)) => Some(path),
                _ => None,
            }
        } else {
            None
        };
        Ok(Some(PdfPageResult {
            page: PageData {
                chunk,
                svg_ref,
                width: w,
                height: h,
                source_index: page_index,
            },
            status,
            font,
        }))
    }

    fn append(&mut self, result: Option<PdfPageResult>) {
        let (output_index, status) = if let Some(result) = result {
            self.pages.push(result.page);
            if let Some(path) = result.font {
                let database = std::sync::Arc::new(snapshot_pdf_fonts(
                    &self.options.fontdb,
                    &[path],
                    PDF_FONT_SNAPSHOT_BYTES as u64,
                ));
                self.options = compatibility_options(self.export_options, Some(&database));
                self.enable_text_workers();
            }
            (Some(self.pages.len() - 1), result.status)
        } else {
            (None, SvgPdfPageStatus::SkippedSubsetError)
        };
        self.reports.push(SvgPdfPageReport {
            request_index: self.reports.len(),
            output_index,
            status,
        });
    }

    pub(crate) fn finish(
        mut self,
        links: &[Vec<super::hyperlinks::PdfLink>],
        destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
        outline: &[PdfOutlineEntry],
    ) -> Result<SvgPdfExport, String> {
        self.flush()?;
        drop(self.pool);
        drop(self.image_cache);
        // The PDF chunks own their subsets. Release the original fonts before assembly.
        drop(self.options);
        if links.len() != self.reports.len() {
            return Err("PDF 페이지와 링크 목록의 길이가 다릅니다".into());
        }
        write_svg_pdf(self.pages, self.reports, links, destinations, outline)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_svg_pdf(
    mut page_datas: Vec<PageData>,
    page_reports: Vec<SvgPdfPageReport>,
    links: &[Vec<super::hyperlinks::PdfLink>],
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    outline: &[PdfOutlineEntry],
) -> Result<SvgPdfExport, String> {
    use pdf_writer::{Finish, Pdf, Ref};
    use std::collections::HashMap;

    let mut alloc = Ref::new(1);
    let catalog_ref = alloc.bump();
    let page_tree_ref = alloc.bump();

    if page_datas.is_empty() {
        return Err("모든 페이지의 SVG→PDF 변환이 SubsetError 로 건너뛰어졌습니다".to_string());
    }

    // 각 chunk를 재번호화하고 페이지 참조 수집
    let mut page_refs: Vec<Ref> = Vec::new();
    for pd in &mut page_datas {
        let page_ref = alloc.bump();
        let content_ref = alloc.bump();
        page_refs.push(page_ref);

        // chunk 재번호화
        let mut map = HashMap::new();
        pd.chunk = pd
            .chunk
            .renumber(|old| *map.entry(old).or_insert_with(|| alloc.bump()));
        pd.svg_ref = map.get(&pd.svg_ref).copied().unwrap_or(pd.svg_ref);
    }

    let (page_destinations, destination_names) = super::hyperlinks::exported_destinations(
        destinations,
        page_datas.iter().map(|page| page.source_index),
    );
    // PDF 생성
    let mut pdf = Pdf::new();
    let destinations_ref = alloc.bump();
    let outline_ref = super::pdf_outline::write_svg_outline(
        &mut pdf,
        &mut alloc,
        outline,
        page_datas
            .iter()
            .map(|page| page.source_index)
            .zip(page_refs.iter().copied()),
    );
    let mut catalog = pdf.catalog(catalog_ref);
    catalog.pages(page_tree_ref).destinations(destinations_ref);
    if let Some(outline_ref) = outline_ref {
        catalog.outlines(outline_ref);
    }
    catalog.finish();
    {
        let mut named = pdf.destinations(destinations_ref);
        for (index, page) in page_datas.iter().enumerate() {
            for destination in &page_destinations[index] {
                named
                    .insert(pdf_writer::Name(
                        super::hyperlinks::pdf_destination_key(&destination.name).as_bytes(),
                    ))
                    .page(page_refs[index])
                    .xyz(
                        (destination.x * 0.75) as f32,
                        page.height - (destination.y * 0.75) as f32,
                        None,
                    );
            }
        }
        named.finish();
    }
    pdf.pages(page_tree_ref)
        .count(page_refs.len() as i32)
        .kids(page_refs.iter().copied());

    // 각 페이지 생성
    let svg_name = pdf_writer::Name(b"S1");

    for (i, pd) in page_datas.iter().enumerate() {
        let page_ref = page_refs[i];
        let content_ref = alloc.bump();
        let svg_ref = pd.svg_ref;

        let page_links = super::hyperlinks::page_links(
            &links[pd.source_index],
            f64::from(pd.width) / 0.75,
            f64::from(pd.height) / 0.75,
            &destination_names,
            pd.source_index,
        );
        let annotation_refs: Vec<_> = page_links.iter().map(|_| alloc.bump()).collect();
        let mut page = pdf.page(page_ref);
        page.media_box(pdf_writer::Rect::new(0.0, 0.0, pd.width, pd.height));
        page.parent(page_tree_ref);
        page.contents(content_ref);
        if !annotation_refs.is_empty() {
            page.annotations(annotation_refs.iter().copied());
        }

        let mut resources = page.resources();
        resources.x_objects().pair(svg_name, svg_ref);
        resources.finish();
        page.finish();
        for ((_, link), annotation_ref) in page_links.iter().zip(annotation_refs) {
            let r = link.rect;
            let mut annotation = pdf.annotation(annotation_ref);
            annotation
                .subtype(pdf_writer::types::AnnotationType::Link)
                .rect(pdf_writer::Rect::new(
                    (r.x * 0.75) as f32,
                    pd.height - ((r.y + r.height) * 0.75) as f32,
                    ((r.x + r.width) * 0.75) as f32,
                    pd.height - (r.y * 0.75) as f32,
                ))
                .page(page_ref)
                .border(0.0, 0.0, 0.0, None);
            use crate::model::hyperlink::{classify_destination, LinkDestinationKind};
            let mut action = annotation.action();
            match classify_destination(&link.uri) {
                Some(LinkDestinationKind::DocumentAnchor) => {
                    action
                        .action_type(pdf_writer::types::ActionType::GoTo)
                        .destination_named(pdf_writer::Name(
                            super::hyperlinks::pdf_destination_key(&link.uri[1..]).as_bytes(),
                        ));
                }
                Some(LinkDestinationKind::RelativeFile | LinkDestinationKind::LocalFile)
                    if !link.uri.to_ascii_lowercase().starts_with("file:") =>
                {
                    action.action_type(pdf_writer::types::ActionType::Launch);
                    action
                        .file_spec()
                        .path(pdf_writer::Str(link.uri.as_bytes()))
                        .unic_file(pdf_writer::TextStr(&link.uri));
                }
                Some(_) => {
                    let uri = super::hyperlinks::export_uri(&link.uri)
                        .ok_or("invalid PDF link destination")?;
                    action
                        .action_type(pdf_writer::types::ActionType::Uri)
                        .uri(pdf_writer::Str(uri.as_bytes()));
                }
                None => return Err("invalid PDF link destination".into()),
            }
            action.finish();
            annotation.finish();
        }

        // 컨텐츠 스트림: SVG XObject를 페이지 크기에 맞게 배치
        let mut content = pdf_writer::Content::new();
        content.transform([pd.width, 0.0, 0.0, pd.height, 0.0, 0.0]);
        content.x_object(svg_name);

        pdf.stream(content_ref, &content.finish());
    }

    // 모든 chunk를 PDF에 추가
    for page in page_datas {
        pdf.extend(&page.chunk);
    }

    // 문서 정보
    let info_ref = alloc.bump();
    pdf.document_info(info_ref)
        .producer(pdf_writer::TextStr("rhwp"));

    // [#3824] 텍스트 표면만 표준 코드포인트로 맞춘다 — 렌더 결정은 불변.
    let mut bytes = pdf.finish();
    remap_pua_in_tounicode(&mut bytes);
    Ok(SvgPdfExport {
        bytes,
        pages: page_reports,
    })
}

/// Record PageLayerTree pages directly into a native Skia PDF document.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn layer_trees_to_pdf(layer_trees: &[crate::paint::PageLayerTree]) -> Result<Vec<u8>, String> {
    layer_trees_to_pdf_with_options(layer_trees, &DirectPdfExportOptions::default())
}

/// Record PageLayerTree pages directly into a native Skia PDF document.
///
/// PageLayerTree coordinates are CSS pixels at 96 DPI. PDF page coordinates
/// are points at 72 DPI, so the page and canvas are scaled by 72/96. Skia keeps
/// text, paths, and supported effects as vector commands and uses `raster_dpi`
/// for effects without a native PDF representation.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn layer_trees_to_pdf_with_options(
    layer_trees: &[crate::paint::PageLayerTree],
    options: &DirectPdfExportOptions,
) -> Result<Vec<u8>, String> {
    layer_trees_to_pdf_with_links(layer_trees, &vec![Vec::new(); layer_trees.len()], options)
}

/// Skia PDF에도 같은 CSS px 링크 영역을 적용한다.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn layer_trees_to_pdf_with_links(
    layer_trees: &[crate::paint::PageLayerTree],
    links: &[Vec<super::hyperlinks::PdfLink>],
    options: &DirectPdfExportOptions,
) -> Result<Vec<u8>, String> {
    layer_trees_to_pdf_with_annotations(
        layer_trees,
        links,
        &vec![Vec::new(); layer_trees.len()],
        options,
    )
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn layer_trees_to_pdf_with_annotations(
    layer_trees: &[crate::paint::PageLayerTree],
    links: &[Vec<super::hyperlinks::PdfLink>],
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    options: &DirectPdfExportOptions,
) -> Result<Vec<u8>, String> {
    layer_trees_to_pdf_with_source_pages(layer_trees, links, destinations, &[], options)
        .map_err(|failure| failure.to_string())
}

/// Direct recording with source page numbers in selection order.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn layer_trees_to_pdf_with_source_pages(
    layer_trees: &[crate::paint::PageLayerTree],
    links: &[Vec<super::hyperlinks::PdfLink>],
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    source_pages: &[u32],
    options: &DirectPdfExportOptions,
) -> Result<Vec<u8>, DirectPdfFailure> {
    layer_trees_to_pdf_with_document_navigation(
        layer_trees,
        links,
        DirectPdfNavigation {
            destinations,
            outline: &[],
            source_pages,
            structure: None,
        },
        options,
    )
}

/// Exercise the actual Skia recording path, including font preparation and
/// image decode, without keeping a PDF buffer. This costs a full replay.
/// Use the bounded static preflight for inexpensive inspection. Unlike a
/// normal export, this check rejects links or destinations that the writer
/// would omit, including unresolved anchors in a selected subset of pages.
/// It does not verify the resulting PDF file or enforce an exact font match.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn preflight_direct_pdf_resources(
    layer_trees: &[crate::paint::PageLayerTree],
    links: &[Vec<super::hyperlinks::PdfLink>],
    destinations: &[Vec<super::hyperlinks::PdfNamedDestination>],
    options: &DirectPdfExportOptions,
) -> Result<(), DirectPdfFailure> {
    let input_error = |message| DirectPdfFailure::new(DirectPdfFailureStage::Input, message);
    let count = layer_trees.len();
    if links.len() != count || (!destinations.is_empty() && destinations.len() != count) {
        return Err(input_error("PDF 쪽과 주석 목록의 길이가 다릅니다"));
    }
    let (admitted, names) = super::hyperlinks::exported_destinations(destinations, 0..count);
    for (index, tree) in layer_trees.iter().enumerate() {
        if destinations
            .get(index)
            .is_some_and(|items| items.len() != admitted[index].len())
        {
            return Err(
                input_error("PDF 대상 이름이 중복되거나 좌표가 잘못됐습니다")
                    .with_page(index, None),
            );
        }
        let page = &links[index];
        if super::hyperlinks::page_links(page, tree.page_width, tree.page_height, &names, index)
            .len()
            != page.len()
        {
            return Err(input_error("PDF에 포함할 수 없는 링크가 있습니다").with_page(index, None));
        }
    }
    write_layer_trees_pdf_with_annotations(
        layer_trees,
        links,
        DirectPdfNavigation {
            destinations,
            outline: &[],
            source_pages: &[],
            structure: None,
        },
        options,
        &mut std::io::sink(),
        || crate::renderer::skia::SkiaLayerRenderer::new().with_font_paths(&options.font_paths),
    )
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) struct DirectPdfNavigation<'a> {
    /// 문서 모델에서 만든 태그. `outline`의 제목도 이미 들어 있다.
    pub(crate) structure: Option<&'a super::pdf_outline::structure::PdfStructure>,
    pub(crate) destinations: &'a [Vec<super::hyperlinks::PdfNamedDestination>],
    pub(crate) outline: &'a [PdfOutlineEntry],
    pub(crate) source_pages: &'a [u32],
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn layer_trees_to_pdf_with_document_navigation(
    layer_trees: &[impl std::borrow::Borrow<crate::paint::PageLayerTree>],
    links: &[Vec<super::hyperlinks::PdfLink>],
    navigation: DirectPdfNavigation<'_>,
    options: &DirectPdfExportOptions,
) -> Result<Vec<u8>, DirectPdfFailure> {
    let mut output = Vec::new();
    write_layer_trees_pdf_with_annotations(
        layer_trees,
        links,
        navigation,
        options,
        &mut output,
        || {
            crate::renderer::skia::SkiaLayerRenderer::new()
                .with_font_paths(options.font_paths.as_slice())
        },
    )?;
    check_complete_pdf(&output)
        .map_err(|error| DirectPdfFailure::new(DirectPdfFailureStage::Output, error))?;
    Ok(output)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn write_layer_trees_pdf_with_annotations(
    layer_trees: &[impl std::borrow::Borrow<crate::paint::PageLayerTree>],
    links: &[Vec<super::hyperlinks::PdfLink>],
    navigation: DirectPdfNavigation<'_>,
    options: &DirectPdfExportOptions,
    output: &mut impl std::io::Write,
    create_renderer: impl FnOnce() -> crate::renderer::skia::SkiaLayerRenderer,
) -> Result<(), DirectPdfFailure> {
    write_layer_trees_pdf_with_progress(
        layer_trees,
        links,
        navigation,
        options,
        output,
        create_renderer,
        |_| true,
    )?
    .ok_or_else(|| DirectPdfFailure::new(DirectPdfFailureStage::Output, "PDF export cancelled"))
}

/// Check for cancellation during preflight (zero pages) and after each replay.
/// A cancelled stream may contain a valid PDF prefix. Only `Some(())` permits
/// the caller to validate and publish its bytes.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn write_layer_trees_pdf_with_progress(
    layer_trees: &[impl std::borrow::Borrow<crate::paint::PageLayerTree>],
    links: &[Vec<super::hyperlinks::PdfLink>],
    navigation: DirectPdfNavigation<'_>,
    options: &DirectPdfExportOptions,
    output: &mut impl std::io::Write,
    create_renderer: impl FnOnce() -> crate::renderer::skia::SkiaLayerRenderer,
    mut keep_going: impl FnMut(usize) -> bool,
) -> Result<Option<()>, DirectPdfFailure> {
    let DirectPdfNavigation {
        destinations,
        outline,
        source_pages,
        structure,
    } = navigation;
    if links.len() != layer_trees.len() {
        return Err(DirectPdfFailure::new(
            DirectPdfFailureStage::Input,
            "PDF 페이지와 링크 목록의 길이가 다릅니다",
        ));
    }
    if !source_pages.is_empty() && source_pages.len() != layer_trees.len() {
        return Err(DirectPdfFailure::new(
            DirectPdfFailureStage::Input,
            "PDF 페이지와 원본 쪽 번호 목록의 길이가 다릅니다",
        ));
    }
    use direct_pdf_validation::CSS_PX_TO_PDF_POINT;

    let mut inspection = direct_pdf_validation::Inspection::first_error();
    let (creation, modified) = inspection.check_document(layer_trees.len(), options);
    if let Some(issue) = inspection.report.issues.into_iter().next() {
        return Err(DirectPdfFailure::rejected(issue.reason, issue.message));
    }
    let with_page = |error: DirectPdfFailure, page_index| {
        error.with_page(page_index, source_pages.get(page_index).copied())
    };

    let mut page_sizes = Vec::with_capacity(layer_trees.len());
    for (page_index, tree) in layer_trees.iter().enumerate() {
        if !keep_going(0) {
            return Ok(None);
        }
        let tree = tree.borrow();
        validate_direct_pdf_tree(tree, page_index).map_err(|issue| {
            with_page(
                DirectPdfFailure::rejected(issue.reason, issue.message),
                page_index,
            )
        })?;
        let dimensions = |value, width| {
            direct_pdf_validation::page_dimension(value, width).map_err(|issue| {
                with_page(
                    DirectPdfFailure::rejected(issue.reason, issue.message),
                    page_index,
                )
            })
        };
        page_sizes.push((
            dimensions(tree.page_width, true)?,
            dimensions(tree.page_height, false)?,
        ));
    }

    if structure.is_some_and(|structure| structure.pages.len() != layer_trees.len()) {
        return Err(DirectPdfFailure::new(
            DirectPdfFailureStage::Input,
            "PDF 페이지와 구조 태그 목록의 길이가 다릅니다",
        ));
    }
    let (outline_root, outline_tags, headings) = match structure {
        Some(structure) => (Some(structure.root()), structure.tags(), structure.headings),
        None => {
            let (root, tags) =
                super::pdf_outline::skia_outline(outline, layer_trees, options.wants_tags());
            let headings = root.is_some() && !outline.is_empty();
            (root, tags, headings)
        }
    };
    if options.pdf_ua {
        let obstacles = super::pdf_accessibility::obstacles(
            options,
            structure,
            &outline_tags,
            layer_trees,
            source_pages,
        );
        if !obstacles.is_empty() {
            return Err(DirectPdfFailure::new(
                DirectPdfFailureStage::Preflight,
                super::pdf_accessibility::refused(&obstacles),
            ));
        }
    }
    let title = super::pdf_accessibility::title(options, structure);
    const CREATOR: &str = "rhwp";
    const PRODUCER: &str = "rhwp PageLayerTree direct PDF (Skia)";
    let outline_mode = if headings {
        skia_safe::pdf::Outline::StructureElementHeaders
    } else {
        skia_safe::pdf::Outline::None
    };
    let metadata = skia_safe::pdf::Metadata {
        outline: outline_mode,
        structure_element_tree_root: outline_root,
        title: title.unwrap_or_default().to_owned(),
        author: options.author.clone().unwrap_or_default(),
        subject: options.subject.clone().unwrap_or_default(),
        keywords: options.keywords.clone().unwrap_or_default(),
        creation,
        modified,
        pdf_a: options.pdf_a_metadata,
        creator: CREATOR.to_string(),
        producer: PRODUCER.to_string(),
        raster_dpi: Some(options.raster_dpi),
        lang: super::pdf_accessibility::language(options, structure)
            .unwrap_or_default()
            .to_owned(),
        ..Default::default()
    };
    let (page_destinations, destination_names) =
        super::hyperlinks::exported_destinations(destinations, 0..layer_trees.len());
    let renderer = create_renderer()
        .for_pdf()
        .with_pdf_vector_svg(options.vector_svg);
    let mut output =
        super::pdf_accessibility::AccessiblePdf::new(output, structure.is_some(), options.pdf_ua);
    let mut link_texts = Vec::new();
    {
        if !keep_going(0) {
            return Ok(None);
        }
        let mut document = skia_safe::pdf::new_document(&mut output, Some(&metadata));
        for (page_index, ((tree, &(width, height)), links)) in layer_trees
            .iter()
            .zip(page_sizes.iter())
            .zip(links)
            .enumerate()
        {
            let tree = tree.borrow();
            let mut page = document.begin_page((width, height), None);
            let canvas = page.canvas();
            let page_tags = structure.map(|structure| &structure.pages[page_index]);
            if let Some(tags) = outline_tags.get(page_index) {
                skia_safe::pdf::set_node_id(canvas, tags.background_id());
            }
            canvas.clear(skia_safe::Color::WHITE);
            canvas.scale((CSS_PX_TO_PDF_POINT as f32, CSS_PX_TO_PDF_POINT as f32));
            renderer
                .render_pdf_page_to_canvas(
                    canvas,
                    tree,
                    options.raster_dpi / 96.0,
                    outline_tags.get(page_index).filter(|tags| !tags.is_empty()),
                )
                .map_err(|error| {
                    with_page(
                        DirectPdfFailure::new(
                            DirectPdfFailureStage::Replay,
                            format!("direct PDF page replay failed: {error}"),
                        ),
                        page_index,
                    )
                })?;
            for &(id, x, y) in page_tags.iter().flat_map(|tags| &tags.blanks) {
                // 길이가 0인 선은 끝 모양이 없으면 아무것도 칠하지 않는다.
                let mut paint = skia_safe::Paint::default();
                paint
                    .set_style(skia_safe::PaintStyle::Stroke)
                    .set_stroke_width(0.01)
                    .set_color(skia_safe::Color::WHITE);
                skia_safe::pdf::set_node_id(canvas, id);
                canvas.draw_line((x, y), (x, y), &paint);
            }
            skia_safe::pdf::set_node_id(canvas, 0);
            for destination in &page_destinations[page_index] {
                let mut name =
                    super::hyperlinks::pdf_destination_key(&destination.name).into_bytes();
                name.push(0);
                canvas.annotate_named_destination(
                    (destination.x as f32, destination.y as f32),
                    &skia_safe::Data::new_copy(&name),
                );
            }
            for (at, link) in super::hyperlinks::page_links(
                links,
                tree.page_width,
                tree.page_height,
                &destination_names,
                page_index,
            ) {
                let element = page_tags.and_then(|tags| *tags.links.get(at)?);
                if let Some(id) = element {
                    skia_safe::pdf::set_node_id(canvas, id);
                }
                link_texts.push(element.and_then(|id| structure?.contents(id)));
                let r = link.rect;
                let rect = skia_safe::Rect::from_xywh(
                    r.x as f32,
                    r.y as f32,
                    r.width as f32,
                    r.height as f32,
                );
                if let Some(anchor) = link.uri.strip_prefix('#') {
                    let mut name = super::hyperlinks::pdf_destination_key(anchor).into_bytes();
                    name.push(0);
                    canvas.annotate_link_to_destination(rect, &skia_safe::Data::new_copy(&name));
                } else {
                    let mut uri = super::hyperlinks::export_uri(&link.uri)
                        .ok_or_else(|| {
                            with_page(
                                DirectPdfFailure::new(
                                    DirectPdfFailureStage::Replay,
                                    "invalid PDF link destination",
                                ),
                                page_index,
                            )
                        })?
                        .into_bytes();
                    uri.push(0); // Skia URL annotation payload는 NUL 종료 문자열이다.
                    canvas.annotate_rect_with_url(rect, &skia_safe::Data::new_copy(&uri));
                }
                skia_safe::pdf::set_node_id(canvas, 0);
            }
            document = page.end_page();
            if !keep_going(page_index + 1) {
                return Ok(None);
            }
        }
        document.close();
    }
    output
        .finish(&link_texts, source_pages, || {
            super::pdf_accessibility::metadata(options, title, CREATOR, PRODUCER)
        })
        .map_err(|error| DirectPdfFailure::new(DirectPdfFailureStage::Output, error))?;
    Ok(Some(()))
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn check_complete_pdf(output: &[u8]) -> Result<(), String> {
    if !output.starts_with(b"%PDF-") || !output.windows(5).any(|window| window == b"%%EOF") {
        return Err("Skia direct PDF writer returned an incomplete document".to_string());
    }
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn repeated_raster_images_preserve_pdf_bytes() {
        use base64::Engine;

        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            2,
            2,
            image::Rgba([32, 64, 128, 160]),
        ))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
        let encoded = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
        let svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' xmlns:xlink='http://www.w3.org/1999/xlink' width='20' height='20'><image width='20' height='20' xlink:href='data:image/png;base64,{encoded}'/></svg>"
        );
        let options = PdfExportOptions::default();
        let svgs = vec![svg; 3];
        let reference =
            svgs_to_pdf_with_report_and_to_chunk(&svgs, &options, svg2pdf_to_chunk).unwrap();
        let mut cached = SvgPdfPages::new(svgs.len(), &options, None);
        cached.enable_text_workers();
        for page in &svgs {
            cached.queue_document_page(page.clone(), false).unwrap();
        }
        let actual = cached.finish(&[vec![], vec![], vec![]], &[], &[]).unwrap();
        assert_eq!(actual.pages, reference.pages);
        assert!(actual.bytes == reference.bytes);
        assert!(actual
            .bytes
            .windows(15)
            .any(|part| part == b"/Subtype /Image"));
    }

    /// [#3824] ToUnicode 의 한컴 PUA 를 표준 코드포인트로 바꾸되 **길이를 보존**한다.
    ///
    /// 길이가 보존돼야 `/Length` 와 xref 오프셋을 건드리지 않는다 — 이 수정이
    /// 바이트 수준에서 안전한 근거가 그것뿐이다.
    #[test]
    fn tounicode_pua_is_remapped_without_changing_length() {
        // U+F02B1(사각 안 1)은 평면 15 라 UTF-16BE 서로게이트 쌍 DB80 DEB1 이다.
        let src = b"beginbfchar
<0001> <DB80DEB1>
<0002> <DB80DEB2>
endbfchar";
        let mut buf = src.to_vec();
        let before = buf.len();
        remap_pua_in_tounicode(&mut buf);

        assert_eq!(buf.len(), before, "길이가 바뀌면 /Length 와 xref 가 깨진다");
        let out = String::from_utf8(buf).expect("utf-8");
        assert!(
            out.contains("<2460") && out.contains("<2461"),
            "표준 원문자로 안 바뀌었다: {out}"
        );
        assert!(!out.contains("DB80"), "PUA 서로게이트가 남아 있다: {out}");
    }

    /// 뜻을 모르는 코드포인트는 손대지 않는다 — 매핑을 지어내지 않는다는 계약.
    #[test]
    fn tounicode_leaves_unmapped_codepoints_alone() {
        let src = b"beginbfchar
<0001> <AC00>
<0002> <0041>
endbfchar";
        let mut buf = src.to_vec();
        remap_pua_in_tounicode(&mut buf);
        assert_eq!(buf, src.to_vec(), "매핑 없는 문자를 건드렸다");
    }

    /// `beginbfchar` 블록 **밖**은 건드리지 않는다 — 콘텐츠 스트림 오손 방지.
    #[test]
    fn tounicode_does_not_touch_bytes_outside_the_block() {
        let src = b"<DB80DEB1> beginbfchar
<0001> <DB80DEB1>
endbfchar <DB80DEB1>";
        let mut buf = src.to_vec();
        remap_pua_in_tounicode(&mut buf);
        let out = String::from_utf8(buf).expect("utf-8");
        assert_eq!(
            out.matches("DB80DEB1").count(),
            2,
            "블록 밖 바이트까지 고쳤다: {out}"
        );
        assert!(out.contains("<2460"), "블록 안은 고쳐야 한다: {out}");
    }

    #[test]
    fn pdf_backend_aliases_are_explicit() {
        assert_eq!(PdfBackend::default(), PdfBackend::CompatibilitySvg);
        assert_eq!(PdfBackend::parse("svg"), Some(PdfBackend::CompatibilitySvg));
        assert_eq!(
            PdfBackend::parse("compat"),
            Some(PdfBackend::CompatibilitySvg)
        );
        assert_eq!(PdfBackend::parse("direct"), Some(PdfBackend::DirectLayer));
        assert_eq!(PdfBackend::parse("skia"), Some(PdfBackend::DirectLayer));
        assert_eq!(PdfBackend::parse("unknown"), None);
        assert_eq!(PdfBackend::CompatibilitySvg.as_str(), "svg");
        assert_eq!(PdfBackend::DirectLayer.as_str(), "direct");
    }

    #[test]
    fn default_pdf_font_options_are_os_specific_and_non_empty() {
        let options = PdfExportOptions::default();
        assert!(!options.fallback_serif.is_empty());
        assert!(!options.fallback_sans.is_empty());
        assert!(!options.fallback_mono.is_empty());
        assert!(options.equation_font.is_none());
    }

    #[test]
    fn compatibility_pdf_shapes_missing_font_with_bundled_cjk() {
        let font_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(crate::renderer::font_paths::BUNDLED_OPENSOURCE_DIR);
        let mut fontdb = usvg::fontdb::Database::new();
        fontdb
            .load_font_file(font_dir.join("NotoSansKR-Regular.ttf"))
            .unwrap();
        fontdb
            .load_font_file(font_dir.join("RHWPPublicBatang-Regular.ttf"))
            .unwrap();
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="100">
            <text id="heading" x="10" y="25" font-family="한컴 윤체 B" font-style="italic">KTX 소요시간</text>
            <text id="named" x="10" y="65" font-family="'RHWP Public Batang', serif">한글</text>
        </svg>"#;
        let find_glyphs = |fontdb: &usvg::fontdb::Database, serif: &str| {
            let mut fontdb = fontdb.clone();
            fontdb.set_serif_family(serif);
            let options = usvg::Options {
                font_resolver: compatibility_pdf_font_resolver(&fontdb, serif),
                fontdb: std::sync::Arc::new(fontdb),
                ..Default::default()
            };
            usvg::Tree::from_str(svg, &options).unwrap()
        };
        let assert_run = |tree: &usvg::Tree, id: &str, expected: &str, family: &str| {
            let Some(usvg::Node::Text(text)) = tree.node_by_id(id) else {
                panic!("missing text run {id}");
            };
            let glyphs: Vec<_> = text
                .layouted()
                .iter()
                .flat_map(|span| &span.positioned_glyphs)
                .collect();
            let shaped: String = glyphs.iter().map(|glyph| glyph.text.as_str()).collect();
            assert_eq!(shaped, expected);
            for glyph in glyphs {
                assert_ne!(glyph.id.0, 0, "missing outline for {}", glyph.text);
                assert!(tree
                    .fontdb()
                    .face(glyph.font)
                    .unwrap()
                    .families
                    .iter()
                    .any(|(name, _)| name == family));
            }
        };
        let tree = find_glyphs(&fontdb, default_serif_family());
        assert_run(&tree, "heading", "KTX 소요시간", "Noto Sans KR");
        assert_run(&tree, "named", "한글", "RHWP Public Batang");
        assert!(svg2pdf_to_chunk(&tree, true).is_ok());

        // #10848: the first run is shared, but the second run still requires
        // a file copy. Only after both files are cached may workers embed it.
        let path = font_dir.join("NotoSansKR-Regular.ttf");
        let partial = snapshot_pdf_fonts(&fontdb, &[path], PDF_FONT_SNAPSHOT_BYTES as u64);
        let mixed = find_glyphs(&partial, default_serif_family());
        assert!(needs_font_copy(&mixed));
        let complete = snapshot_pdf_fonts(&fontdb, &[font_dir], PDF_FONT_SNAPSHOT_BYTES as u64);
        let shared = find_glyphs(&complete, default_serif_family());
        assert!(!needs_font_copy(&shared));

        // A worker may finish a later page first. Mix file-backed text
        // between two distinct shared pages, including a partial last batch.
        let fonts = std::sync::Arc::new(partial);
        let heading = svg.replace("RHWP Public Batang", "Noto Sans KR");
        let last = heading.replace("KTX", "SRT");
        let export = |parallel: bool| {
            let options = PdfExportOptions::default();
            let mut pages = SvgPdfPages::new(3, &options, Some(&fonts));
            if parallel {
                pages.pool = Some(
                    rayon::ThreadPoolBuilder::new()
                        .num_threads(2)
                        .build()
                        .unwrap(),
                );
            }
            for input in [heading.as_str(), svg, last.as_str()] {
                pages.queue_document_page(input.to_owned(), false).unwrap();
            }
            pages
                .finish(&[vec![], vec![], vec![]], &[vec![], vec![], vec![]], &[])
                .unwrap()
        };
        let sequential = export(false);
        let parallel = export(true);
        assert_eq!(parallel.pages, sequential.pages);
        assert!(parallel.bytes == sequential.bytes);

        let explicit = find_glyphs(&fontdb, "RHWP Public Batang");
        assert_run(&explicit, "heading", "KTX 소요시간", "RHWP Public Batang");
    }

    #[test]
    fn pdf_font_options_replace_generic_fallbacks_and_equation_font() {
        let options = PdfExportOptions {
            fallback_serif: "Noto Serif CJK KR".to_string(),
            fallback_sans: "Noto Sans CJK KR".to_string(),
            fallback_mono: "Noto Sans Mono CJK KR".to_string(),
            equation_font: Some("STIX Two Math".to_string()),
            font_paths: Vec::new(),
            embed_text: true,
        };
        let svg = format!(
            r#"<svg><text font-family="휴먼명조">가</text><text font-family="HCI Poppy">A</text><text {}>x</text></svg>"#,
            crate::renderer::equation::svg_render::DEFAULT_EQUATION_FONT_FAMILY_ATTR
        );

        let out = apply_pdf_font_options(&svg, &options);

        assert!(out.contains(r#"font-family="휴먼명조, 'Noto Serif CJK KR', serif""#));
        assert!(out.contains(r#"font-family="HCI Poppy, 'Noto Sans CJK KR', sans-serif""#));
        assert!(out
            .contains(r#"font-family="&apos;STIX Two Math&apos;, &apos;Latin Modern Math&apos;"#));
    }

    #[test]
    fn equation_font_accepts_full_family_chain() {
        let chain = equation_font_chain("'Custom Math', 'Fallback Math', serif");
        assert_eq!(chain, "'Custom Math', 'Fallback Math', serif");
    }

    #[cfg(feature = "native-skia")]
    fn direct_pdf_test_tree(
        width: f64,
        height: f64,
        fill_color: crate::model::ColorRef,
    ) -> crate::paint::PageLayerTree {
        use crate::paint::{LayerNode, PaintOp, RenderProfile};
        use crate::renderer::render_tree::{BoundingBox, RectangleNode};
        use crate::renderer::ShapeStyle;

        let page_bounds = BoundingBox::new(0.0, 0.0, width, height);
        let rectangle = RectangleNode::new(
            0.0,
            ShapeStyle {
                fill_color: Some(fill_color),
                ..Default::default()
            },
            None,
        );
        crate::paint::PageLayerTree::with_profile(
            width,
            height,
            LayerNode::leaf(
                page_bounds,
                None,
                vec![PaintOp::rectangle(
                    BoundingBox::new(8.0, 8.0, width - 16.0, height - 16.0),
                    rectangle,
                )],
            ),
            RenderProfile::Print,
        )
    }

    #[cfg(feature = "native-skia")]
    #[test]
    fn skia_direct_pdf_records_multiple_layer_pages() {
        let pages = [
            direct_pdf_test_tree(96.0, 144.0, 0x000000ff),
            direct_pdf_test_tree(192.0, 96.0, 0x0000ff00),
        ];
        let options = DirectPdfExportOptions {
            title: Some("P37 direct PDF test".to_string()),
            ..Default::default()
        };

        let pdf = layer_trees_to_pdf_with_options(&pages, &options).unwrap();

        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.windows(5).any(|window| window == b"%%EOF"));
        assert!(pdf
            .windows(b"P37 direct PDF test".len())
            .any(|window| window == b"P37 direct PDF test"));
        assert!(pdf
            .windows(b"/Count 2".len())
            .any(|window| window == b"/Count 2"));
        assert!(pdf
            .windows(b"/MediaBox [0 0 72 108]".len())
            .any(|window| window == b"/MediaBox [0 0 72 108]"));
        assert!(pdf
            .windows(b"/MediaBox [0 0 144 72]".len())
            .any(|window| window == b"/MediaBox [0 0 144 72]"));
        assert!(!pdf
            .windows(b"/Subtype /Image".len())
            .any(|window| window == b"/Subtype /Image"));
    }

    #[cfg(feature = "native-skia")]
    #[test]
    fn skia_direct_pdf_rejects_invalid_export_inputs() {
        assert_eq!(
            layer_trees_to_pdf(&[]).unwrap_err(),
            "direct PDF export requires at least one page"
        );

        let valid = direct_pdf_test_tree(96.0, 96.0, 0x000000ff);
        for raster_dpi in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            let options = DirectPdfExportOptions {
                raster_dpi,
                ..Default::default()
            };
            assert!(
                layer_trees_to_pdf_with_options(std::slice::from_ref(&valid), &options)
                    .unwrap_err()
                    .contains("invalid direct PDF raster dpi")
            );
        }

        for invalid in [
            direct_pdf_test_tree(0.0, 96.0, 0x000000ff),
            direct_pdf_test_tree(f64::NAN, 96.0, 0x000000ff),
            direct_pdf_test_tree(20_000.0, 96.0, 0x000000ff),
        ] {
            assert!(layer_trees_to_pdf(std::slice::from_ref(&invalid)).is_err());
        }

        let mut oversized_layer = direct_pdf_test_tree(96.0, 96.0, 0x000000ff);
        oversized_layer.root.bounds.x = f32::MAX as f64 * 2.0;
        assert!(layer_trees_to_pdf(&[oversized_layer])
            .unwrap_err()
            .contains("invalid layer bounds"));
    }

    #[cfg(feature = "native-skia")]
    #[test]
    fn skia_direct_pdf_rejects_corrupt_and_unvalidated_images() {
        use crate::paint::{LayerNode, PaintOp, RenderProfile};
        use crate::renderer::render_tree::{BoundingBox, ImageNode};
        use image::{ImageFormat, Rgb, RgbImage};
        use std::io::Cursor;

        let image = RgbImage::from_fn(64, 64, |x, y| {
            Rgb([
                (x.wrapping_mul(17) ^ y.wrapping_mul(31)) as u8,
                (x.wrapping_mul(47).wrapping_add(y.wrapping_mul(13))) as u8,
                (x.wrapping_mul(7) ^ y.wrapping_mul(53)) as u8,
            ])
        });
        let mut cursor = Cursor::new(Vec::new());
        image
            .write_to(&mut cursor, ImageFormat::Png)
            .expect("encode test PNG");
        let mut corrupt_png = cursor.into_inner();
        let idat_type_offset = corrupt_png
            .windows(4)
            .position(|window| window == b"IDAT")
            .expect("encoded PNG must contain IDAT");
        corrupt_png[idat_type_offset + 4] ^= 0xff;
        assert!(
            skia_safe::Image::from_encoded(skia_safe::Data::new_copy(&corrupt_png)).is_some(),
            "fixture must pass Skia's encoded-header check"
        );
        assert!(
            image::load_from_memory_with_format(&corrupt_png, ImageFormat::Png).is_err(),
            "fixture must fail strict PNG decoding"
        );

        let page_bounds = BoundingBox::new(0.0, 0.0, 96.0, 96.0);
        let tree = crate::paint::PageLayerTree::with_profile(
            96.0,
            96.0,
            LayerNode::leaf(
                page_bounds,
                None,
                vec![PaintOp::image(
                    BoundingBox::new(8.0, 8.0, 32.0, 32.0),
                    ImageNode::new(1, Some(corrupt_png)),
                    None,
                )],
            ),
            RenderProfile::Print,
        );

        let error = layer_trees_to_pdf(&[tree]).unwrap_err();
        assert!(
            error.contains("cannot decode image payload"),
            "unexpected error: {error}"
        );

        let malformed_gif = crate::paint::PageLayerTree::with_profile(
            96.0,
            96.0,
            LayerNode::leaf(
                page_bounds,
                None,
                vec![PaintOp::image(
                    BoundingBox::new(8.0, 8.0, 32.0, 32.0),
                    ImageNode::new(2, Some(b"GIF89a\x01\x00\x01\x00\x80\x00\x00".to_vec())),
                    None,
                )],
            ),
            RenderProfile::Print,
        );
        let error = layer_trees_to_pdf(&[malformed_gif]).unwrap_err();
        assert!(
            error.contains("cannot decode image payload"),
            "unexpected error: {error}"
        );

        let unsupported = crate::paint::PageLayerTree::with_profile(
            96.0,
            96.0,
            LayerNode::leaf(
                page_bounds,
                None,
                vec![PaintOp::image(
                    BoundingBox::new(8.0, 8.0, 32.0, 32.0),
                    ImageNode::new(3, Some(b"unrecognized image payload".to_vec())),
                    None,
                )],
            ),
            RenderProfile::Print,
        );
        let error = layer_trees_to_pdf(&[unsupported]).unwrap_err();
        assert!(
            error.contains("does not support image payload format application/octet-stream"),
            "unexpected error: {error}"
        );
    }

    #[cfg(feature = "native-skia")]
    #[test]
    fn skia_direct_pdf_rejects_known_lossy_shape_replay() {
        use crate::paint::{LayerNode, PaintOp, RenderProfile};
        use crate::renderer::render_tree::{BoundingBox, RectangleNode};
        use crate::renderer::{GradientFillInfo, ShapeStyle};

        // Type 2 now has bounded exact radial admission. The approximate
        // cone and SkSL square gradients remain unsupported by Direct PDF.
        for gradient_type in [3, 4] {
            let bbox = BoundingBox::new(0.0, 0.0, 96.0, 96.0);
            let gradient = GradientFillInfo {
                gradient_type,
                angle: 0,
                center_x: 50,
                center_y: 50,
                colors: vec![0x000000ff, 0x00ff0000],
                positions: vec![0.0, 1.0],
            };
            let tree = crate::paint::PageLayerTree::with_profile(
                96.0,
                96.0,
                LayerNode::leaf(
                    bbox,
                    None,
                    vec![PaintOp::rectangle(
                        bbox,
                        RectangleNode::new(0.0, ShapeStyle::default(), Some(Box::new(gradient))),
                    )],
                ),
                RenderProfile::Print,
            );

            let error = layer_trees_to_pdf(&[tree]).unwrap_err();
            assert!(error.contains("gradient fill"), "unexpected error: {error}");
            assert!(error.contains("use the svg backend"));
        }
    }

    #[cfg(feature = "native-skia")]
    #[test]
    fn skia_direct_pdf_raw_svg_fallback_is_strict_and_uses_requested_dpi() {
        use crate::paint::{LayerNode, PaintOp, RenderProfile};
        use crate::renderer::render_tree::{BoundingBox, RawSvgNode};

        let page_bounds = BoundingBox::new(0.0, 0.0, 96.0, 96.0);
        let svg_bounds = BoundingBox::new(8.0, 8.0, 32.0, 16.0);
        let tree_with_svg = |svg: &str| {
            crate::paint::PageLayerTree::with_profile(
                96.0,
                96.0,
                LayerNode::leaf(
                    page_bounds,
                    None,
                    vec![PaintOp::raw_svg(
                        svg_bounds,
                        RawSvgNode::new(svg.to_string()),
                    )],
                ),
                RenderProfile::Print,
            )
        };

        let invalid = layer_trees_to_pdf(&[tree_with_svg("<path")]).unwrap_err();
        assert!(invalid.contains("raw SVG raster fallback failed"));

        let options = DirectPdfExportOptions {
            raster_dpi: 192.0,
            ..Default::default()
        };
        let pdf = layer_trees_to_pdf_with_options(
            &[tree_with_svg(
                r##"<rect x="8" y="8" width="32" height="16" fill="#f00"/>"##,
            )],
            &options,
        )
        .unwrap();
        assert!(pdf.windows(9).any(|window| window == b"/Width 64"));
        assert!(pdf.windows(10).any(|window| window == b"/Height 32"));
    }
}
