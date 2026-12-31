use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

use crate::model::image::ImageEffect;
use crate::model::shape::TextWrap;
use crate::model::style::ImageFillMode;
use crate::paint::{
    paint_op_replay_plane_with_layer, CacheHint, ClipKind, LayerNode, LayerNodeKind, PageLayerTree,
    PaintOp, PaintReplayPlane, RenderProfile, ResolvedImageKind, ResolvedImagePayload,
    TextDecorationKind, TextVariantKind,
};
use crate::renderer::composer::expand_pua_render_text_in_style;
use crate::renderer::equation::{
    layout::{LayoutBox, LayoutKind},
    symbols::{DecoKind, FontStyleKind},
};
use crate::renderer::image_header::canvaskit_encoded_image_header;
use crate::renderer::layer_renderer::{
    analyze_text_variant_selection, TextVariantSelectionOptions, VariantSelectedReason,
    VariantSelectionBackend,
};
use crate::renderer::render_tree::{
    EllipseNode, ImageNode, LineNode, PageBackgroundNode, PageRenderTree, PathNode, RectangleNode,
    RenderLayerInfo, RenderNodeType, TextRunNode,
};

const OLD_HANGUL_FONT_FAMILY: &str = "RHWP Old Hangul";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CanvasKitReplayMode {
    Default,
    Compat,
}

impl CanvasKitReplayMode {
    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "default" => Some(Self::Default),
            "compat" | "compatibility" => Some(Self::Compat),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Compat => "compat",
        }
    }

    fn policy(self) -> CanvasKitReplayPolicy {
        match self {
            // P17 intentionally keeps both public modes on the same direct replay
            // contract. `compat` is still accepted for API/URL compatibility and
            // future conservative direct-replay tuning, but it must not mean a
            // hidden Canvas2D paint overlay.
            Self::Default | Self::Compat => CanvasKitReplayPolicy::DIRECT_ONLY,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CanvasKitReplayPolicy {
    hidden_canvas2d_overlay_allowed: bool,
    direct_replay_required: bool,
}

impl CanvasKitReplayPolicy {
    const DIRECT_ONLY: Self = Self {
        hidden_canvas2d_overlay_allowed: false,
        direct_replay_required: true,
    };
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitReplayPlan {
    pub mode: CanvasKitReplayMode,
    pub hidden_canvas2d_overlay_allowed: bool,
    pub direct_replay_required: bool,
    pub summary: CanvasKitReplaySummary,
    pub items: Vec<CanvasKitReplayItem>,
    pub text_variants: Vec<CanvasKitTextVariantReport>,
    pub required_font_families: Vec<String>,
    pub required_font_families_complete: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitReplaySummary {
    pub total_items: u32,
    pub direct_items: u32,
    pub direct_required_items: u32,
    pub compat_overlay_items: u32,
    pub text_fallback_items: u32,
    pub unsupported_items: u32,
    pub hidden_overlay_violations: u32,
}

pub const CANVASKIT_DOCUMENT_PREFLIGHT_SCHEMA_VERSION: u32 = 1;
pub const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_PAGES: u32 = 4_000;
pub const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_WORK_UNITS: u32 = 800_000;
pub const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_BLOCKERS: u32 = 32;
pub const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_REQUIRED_FONT_FAMILIES: u32 = 256;

const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_DETAIL_BYTES: usize = 256;
const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_FONT_FAMILY_BYTES: usize = 256;
const CANVASKIT_DOCUMENT_PREFLIGHT_WORK_UNIT_BYTES: usize = 4 * 1024;
const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_TREE_DEPTH: usize = 256;
const CANVASKIT_DOCUMENT_PREFLIGHT_PRELOWER_UNIT_BYTES: usize = 1024;
const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_RENDER_TREE_DEPTH: usize = 128;
const CANVASKIT_DOCUMENT_PREFLIGHT_MAX_TEXT_BYTES: usize = 1024 * 1024;
const CANVASKIT_MAX_ENCODED_IMAGE_BASE64_BYTES: usize = 24 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitDocumentPreflightLimits {
    pub max_pages: u32,
    pub max_work_units: u32,
    pub max_blockers: u32,
    pub max_required_font_families: u32,
}

impl CanvasKitDocumentPreflightLimits {
    pub const FIXED: Self = Self {
        max_pages: CANVASKIT_DOCUMENT_PREFLIGHT_MAX_PAGES,
        max_work_units: CANVASKIT_DOCUMENT_PREFLIGHT_MAX_WORK_UNITS,
        max_blockers: CANVASKIT_DOCUMENT_PREFLIGHT_MAX_BLOCKERS,
        max_required_font_families: CANVASKIT_DOCUMENT_PREFLIGHT_MAX_REQUIRED_FONT_FAMILIES,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CanvasKitDocumentPreflightStatus {
    Eligible,
    Ineligible,
    Incomplete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CanvasKitDocumentPreflightBlockerCode {
    PageLimitExceeded,
    WorkLimitExceeded,
    PageBuildFailed,
    HiddenCanvas2dOverlayRequired,
    Unsupported,
    TextFallback,
    CompatOverlay,
}

impl CanvasKitDocumentPreflightBlockerCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::PageLimitExceeded => "pageLimitExceeded",
            Self::WorkLimitExceeded => "workLimitExceeded",
            Self::PageBuildFailed => "pageBuildFailed",
            Self::HiddenCanvas2dOverlayRequired => "hiddenCanvas2dOverlayRequired",
            Self::Unsupported => "unsupported",
            Self::TextFallback => "textFallback",
            Self::CompatOverlay => "compatOverlay",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitDocumentPreflightBlocker {
    pub page_index: u32,
    pub code: CanvasKitDocumentPreflightBlockerCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_type: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitDocumentPreflight {
    pub schema_version: u32,
    pub mode: CanvasKitReplayMode,
    pub profile: &'static str,
    pub status: CanvasKitDocumentPreflightStatus,
    pub eligible: bool,
    pub complete: bool,
    pub page_count: u32,
    pub scanned_pages: u32,
    pub scanned_work_units: u32,
    pub limits: CanvasKitDocumentPreflightLimits,
    pub summary: CanvasKitReplaySummary,
    pub blockers: Vec<CanvasKitDocumentPreflightBlocker>,
    pub required_font_families: Vec<String>,
    pub capability_digest: String,
}

#[derive(Debug, Clone)]
pub enum CanvasKitPreflightPageBuild {
    Complete {
        tree: Box<PageLayerTree>,
        prelower_work_units: u32,
    },
    WorkLimitExceeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasKitBoundedWorkCount {
    Complete(u32),
    Exceeded,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitReplayItem {
    pub path: String,
    pub op_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay_plane: Option<PaintReplayPlane>,
    pub feature: CanvasKitReplayFeature,
    pub status: CanvasKitReplayStatus,
    pub reason: CanvasKitReplayReason,
    pub compat_overlay_allowed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CanvasKitReplayFeature {
    PageBackground,
    VectorShape,
    RasterImage,
    Equation,
    FormObject,
    RawSvgFragment,
    Placeholder,
    TextRun,
    TextSpecialVisual,
    TextVariant,
    Clip,
    CacheHint,
}

impl CanvasKitReplayFeature {
    fn as_str(self) -> &'static str {
        match self {
            Self::PageBackground => "pageBackground",
            Self::VectorShape => "vectorShape",
            Self::RasterImage => "rasterImage",
            Self::Equation => "equation",
            Self::FormObject => "formObject",
            Self::RawSvgFragment => "rawSvgFragment",
            Self::Placeholder => "placeholder",
            Self::TextRun => "textRun",
            Self::TextSpecialVisual => "textSpecialVisual",
            Self::TextVariant => "textVariant",
            Self::Clip => "clip",
            Self::CacheHint => "cacheHint",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CanvasKitReplayStatus {
    Direct,
    DirectRequired,
    CompatOverlay,
    TextFallback,
    Unsupported,
}

impl CanvasKitReplayStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::DirectRequired => "directRequired",
            Self::CompatOverlay => "compatOverlay",
            Self::TextFallback => "textFallback",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CanvasKitReplayReason {
    DirectReplaySupported,
    DirectReplayRequired,
    CompatOverlayAllowed,
    HiddenOverlayForbidden,
    ExplicitTextRunFallback,
    UnsupportedFeature,
}

impl CanvasKitReplayReason {
    fn as_str(self) -> &'static str {
        match self {
            Self::DirectReplaySupported => "directReplaySupported",
            Self::DirectReplayRequired => "directReplayRequired",
            Self::CompatOverlayAllowed => "compatOverlayAllowed",
            Self::HiddenOverlayForbidden => "hiddenOverlayForbidden",
            Self::ExplicitTextRunFallback => "explicitTextRunFallback",
            Self::UnsupportedFeature => "unsupportedFeature",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitTextVariantReport {
    pub equivalence_group: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_variant_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_variant_kind: Option<&'static str>,
    pub selected_reason: &'static str,
    pub fallback_required: bool,
    pub rejected_variants: Vec<CanvasKitRejectedTextVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasKitRejectedTextVariant {
    pub variant_id: String,
    pub variant_kind: &'static str,
    pub reasons: Vec<&'static str>,
}

pub fn analyze_canvaskit_document_preflight<F, E>(
    page_count: u32,
    mode: CanvasKitReplayMode,
    profile: RenderProfile,
    build_page: F,
) -> CanvasKitDocumentPreflight
where
    F: FnMut(u32, u32) -> Result<CanvasKitPreflightPageBuild, E>,
    E: fmt::Display,
{
    analyze_canvaskit_document_preflight_with_limits(
        page_count,
        mode,
        profile,
        CanvasKitDocumentPreflightLimits::FIXED,
        build_page,
    )
}

fn analyze_canvaskit_document_preflight_with_limits<F, E>(
    page_count: u32,
    mode: CanvasKitReplayMode,
    profile: RenderProfile,
    limits: CanvasKitDocumentPreflightLimits,
    mut build_page: F,
) -> CanvasKitDocumentPreflight
where
    F: FnMut(u32, u32) -> Result<CanvasKitPreflightPageBuild, E>,
    E: fmt::Display,
{
    analyze_canvaskit_document_pages(page_count, mode, profile, limits, |page, remaining| {
        build_page(page, remaining).map(|result| match result {
            CanvasKitPreflightPageBuild::Complete {
                tree,
                prelower_work_units,
            } => Some((tree, prelower_work_units)),
            CanvasKitPreflightPageBuild::WorkLimitExceeded => None,
        })
    })
}

// 외부 Box 콜백과 문서 캐시의 Arc가 작업 상한과 중단 사유를 공유한다.
pub(crate) fn analyze_canvaskit_document_pages<F, E, T>(
    page_count: u32,
    mode: CanvasKitReplayMode,
    profile: RenderProfile,
    limits: CanvasKitDocumentPreflightLimits,
    mut build_page: F,
) -> CanvasKitDocumentPreflight
where
    T: std::ops::Deref<Target = PageLayerTree>,
    F: FnMut(u32, u32) -> Result<Option<(T, u32)>, E>,
    E: fmt::Display,
{
    let mut preflight = CanvasKitDocumentPreflightAccumulator::new(
        page_count,
        mode,
        render_profile_name(profile),
        limits,
    );

    if page_count > limits.max_pages {
        preflight.mark_incomplete(
            limits.max_pages,
            CanvasKitDocumentPreflightBlockerCode::PageLimitExceeded,
            Some(format!(
                "pageCount={page_count};maxPages={}",
                limits.max_pages
            )),
        );
        return preflight.finish();
    }

    for page_index in 0..page_count {
        let remaining_work_units = limits
            .max_work_units
            .saturating_sub(preflight.scanned_work_units);
        if remaining_work_units == 0 {
            preflight.mark_incomplete(
                page_index,
                CanvasKitDocumentPreflightBlockerCode::WorkLimitExceeded,
                Some(format!("maxWorkUnits={}", limits.max_work_units)),
            );
            break;
        }

        let (tree, prelower_work_units) = match build_page(page_index, remaining_work_units) {
            Ok(Some(page)) => page,
            Ok(None) => {
                preflight.scanned_work_units = limits.max_work_units;
                preflight.mark_incomplete(
                    page_index,
                    CanvasKitDocumentPreflightBlockerCode::WorkLimitExceeded,
                    Some(format!(
                        "stage=preLowering;maxWorkUnits={};remainingWorkUnits={remaining_work_units}",
                        limits.max_work_units
                    )),
                );
                break;
            }
            Err(error) => {
                preflight.mark_incomplete(
                    page_index,
                    CanvasKitDocumentPreflightBlockerCode::PageBuildFailed,
                    Some(error.to_string()),
                );
                break;
            }
        };
        let layer_work_units = match count_layer_tree_work_units(&tree, remaining_work_units) {
            CanvasKitBoundedWorkCount::Complete(work_units) => work_units,
            CanvasKitBoundedWorkCount::Exceeded => {
                preflight.scanned_work_units = limits.max_work_units;
                preflight.mark_incomplete(
                    page_index,
                    CanvasKitDocumentPreflightBlockerCode::WorkLimitExceeded,
                    Some(format!(
                        "maxWorkUnits={};remainingWorkUnits={remaining_work_units}",
                        limits.max_work_units
                    )),
                );
                break;
            }
        };
        let page_work_units = prelower_work_units.max(layer_work_units);
        if page_work_units > remaining_work_units {
            preflight.scanned_work_units = limits.max_work_units;
            preflight.mark_incomplete(
                page_index,
                CanvasKitDocumentPreflightBlockerCode::WorkLimitExceeded,
                Some(format!(
                    "stage=combined;maxWorkUnits={};remainingWorkUnits={remaining_work_units}",
                    limits.max_work_units
                )),
            );
            break;
        }

        let plan = analyze_canvaskit_replay_plan(&tree, mode);
        if !preflight.record_page(page_index, page_work_units, plan) {
            break;
        }
    }

    preflight.finish()
}

/// Estimates lowering cost while the cached PageRenderTree is still borrowed.
/// This gate runs before embedded-font parsing and PageLayerTree allocation.
pub fn estimate_canvaskit_page_lowering_work(
    tree: &PageRenderTree,
    max_work_units: u32,
) -> CanvasKitBoundedWorkCount {
    let max_work_units = max_work_units as usize;
    let mut work_units = 0usize;
    let mut pending = vec![(&tree.root, 0usize)];

    while let Some((node, depth)) = pending.pop() {
        if !node.visible {
            continue;
        }
        if depth > CANVASKIT_DOCUMENT_PREFLIGHT_MAX_RENDER_TREE_DEPTH {
            return CanvasKitBoundedWorkCount::Exceeded;
        }
        let Some(node_work_units) = render_node_prelower_work_units(&node.node_type) else {
            return CanvasKitBoundedWorkCount::Exceeded;
        };
        let Some(next_work_units) = work_units.checked_add(node_work_units) else {
            return CanvasKitBoundedWorkCount::Exceeded;
        };
        work_units = next_work_units;
        if minimum_work_exceeds_limit(
            work_units,
            pending.len(),
            node.children.len(),
            max_work_units,
        ) {
            return CanvasKitBoundedWorkCount::Exceeded;
        }
        pending.extend(node.children.iter().rev().map(|child| (child, depth + 1)));
    }

    CanvasKitBoundedWorkCount::Complete(work_units as u32)
}

fn render_node_prelower_work_units(node_type: &RenderNodeType) -> Option<usize> {
    let (base_units, payload_bytes, text_like) = match node_type {
        // A TextRun may lower to the fallback plus special-visual and strict
        // text sidecars, so reserve the largest currently supported expansion.
        RenderNodeType::TextRun(run) => (
            10usize,
            text_run_payload_bytes(run)?
                .checked_add(run.style.font_family.len())?
                .checked_add(
                    run.style
                        .tab_stops
                        .len()
                        .checked_mul(std::mem::size_of::<crate::renderer::TabStop>())?,
                )?,
            true,
        ),
        RenderNodeType::Path(path) => (2usize.checked_add(path.commands.len())?, 0, false),
        RenderNodeType::Image(image) => (2, image.data.as_ref().map_or(0, |d| d.len()), false),
        RenderNodeType::PageBackground(background) => (
            2,
            background
                .image
                .as_ref()
                .map_or(0, |image| image.data.len()),
            false,
        ),
        RenderNodeType::Equation(equation) => (2, equation.svg_content.len(), true),
        RenderNodeType::RawSvg(raw) => (2, raw.svg.len(), true),
        RenderNodeType::FormObject(form) => (
            2,
            form.caption
                .len()
                .checked_add(form.text.len())?
                .checked_add(form.display_text.as_ref().map_or(0, String::len))?
                .checked_add(form.name.len())?,
            true,
        ),
        RenderNodeType::Placeholder(placeholder) => (2, placeholder.label.len(), true),
        RenderNodeType::FootnoteMarker(marker) => (
            2,
            marker.text.len().checked_add(marker.font_family.len())?,
            true,
        ),
        RenderNodeType::Line(_) | RenderNodeType::Rectangle(_) | RenderNodeType::Ellipse(_) => {
            (2, 0, false)
        }
        RenderNodeType::Page(_)
        | RenderNodeType::MasterPage
        | RenderNodeType::Header
        | RenderNodeType::Footer
        | RenderNodeType::Body { .. }
        | RenderNodeType::Column(_)
        | RenderNodeType::FootnoteArea
        | RenderNodeType::TextLine(_)
        | RenderNodeType::Table(_)
        | RenderNodeType::TableCell(_)
        | RenderNodeType::Group(_)
        | RenderNodeType::TextBox => (1, 0, false),
    };
    if text_like && payload_bytes > CANVASKIT_DOCUMENT_PREFLIGHT_MAX_TEXT_BYTES {
        return None;
    }
    base_units.checked_add(payload_bytes.div_ceil(CANVASKIT_DOCUMENT_PREFLIGHT_PRELOWER_UNIT_BYTES))
}

fn text_run_payload_bytes(run: &TextRunNode) -> Option<usize> {
    let positions_bytes = run.layout_positions.as_ref().map_or(Some(0), |positions| {
        positions.len().checked_mul(std::mem::size_of::<f64>())
    })?;
    run.text
        .len()
        .checked_add(run.display_text.as_ref().map_or(0, String::len))
        .and_then(|bytes| bytes.checked_add(positions_bytes))
}

fn count_layer_tree_work_units(
    tree: &PageLayerTree,
    max_work_units: u32,
) -> CanvasKitBoundedWorkCount {
    let max_work_units = max_work_units as usize;
    let resource_bytes = tree
        .resources
        .image_resources()
        .map(|(_, bytes)| bytes.len())
        .chain(
            tree.resources
                .svg_resources()
                .map(|(_, fragment)| fragment.len()),
        )
        .chain(
            tree.resources
                .font_blob_resources()
                .map(|(_, bytes)| bytes.len()),
        )
        .try_fold(0usize, |total, bytes| total.checked_add(bytes));
    let Some(resource_bytes) = resource_bytes else {
        return CanvasKitBoundedWorkCount::Exceeded;
    };
    let mut work_units = payload_work_units(resource_bytes);
    if work_units > max_work_units {
        return CanvasKitBoundedWorkCount::Exceeded;
    }
    let mut pending = vec![(&tree.root, 0usize)];

    while let Some((node, depth)) = pending.pop() {
        if depth > CANVASKIT_DOCUMENT_PREFLIGHT_MAX_TREE_DEPTH {
            return CanvasKitBoundedWorkCount::Exceeded;
        }
        let Some(next_work_units) = work_units.checked_add(1) else {
            return CanvasKitBoundedWorkCount::Exceeded;
        };
        work_units = next_work_units;
        if work_units > max_work_units {
            return CanvasKitBoundedWorkCount::Exceeded;
        }

        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                if minimum_work_exceeds_limit(
                    work_units,
                    pending.len(),
                    children.len(),
                    max_work_units,
                ) {
                    return CanvasKitBoundedWorkCount::Exceeded;
                }
                pending.extend(children.iter().rev().map(|child| (child, depth + 1)));
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                if minimum_work_exceeds_limit(work_units, pending.len(), 1, max_work_units) {
                    return CanvasKitBoundedWorkCount::Exceeded;
                }
                pending.push((child, depth + 1));
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    let Some(next_work_units) = work_units.checked_add(paint_op_work_units(op))
                    else {
                        return CanvasKitBoundedWorkCount::Exceeded;
                    };
                    work_units = next_work_units;
                    if work_units > max_work_units {
                        return CanvasKitBoundedWorkCount::Exceeded;
                    }
                }
                if minimum_work_exceeds_limit(work_units, pending.len(), 0, max_work_units) {
                    return CanvasKitBoundedWorkCount::Exceeded;
                }
            }
        }
    }

    CanvasKitBoundedWorkCount::Complete(work_units as u32)
}

fn payload_work_units(bytes: usize) -> usize {
    bytes.div_ceil(CANVASKIT_DOCUMENT_PREFLIGHT_WORK_UNIT_BYTES)
}

fn additional_payload_work_units(bytes: usize) -> usize {
    bytes
        .saturating_sub(1)
        .checked_div(CANVASKIT_DOCUMENT_PREFLIGHT_WORK_UNIT_BYTES)
        .unwrap_or_default()
}

fn paint_op_work_units(op: &PaintOp) -> usize {
    let repeated_visual_units = match op {
        PaintOp::TextRun { run, .. } => {
            expand_pua_render_text_in_style(run.display_or_text(), &run.style)
                .chars()
                .count()
        }
        PaintOp::CharOverlap { run, .. } => run.text.chars().count(),
        PaintOp::TextControlMark { run, .. } => bounded_text_char_count(&run.text),
        PaintOp::TabLeader { run, .. } => {
            display_visual_position_count(run).saturating_add(run.style.tab_leaders.len())
        }
        PaintOp::TextDecoration { run, .. } => display_visual_position_count(run),
        PaintOp::ControlLabel { label, .. } => label.chars().count(),
        _ => 0,
    };
    let payload_bytes = match op {
        PaintOp::PageBackground { background, .. } => background
            .image
            .as_ref()
            .map_or(0, |image| image.data.len()),
        PaintOp::TextRun { run, .. }
        | PaintOp::CharOverlap { run, .. }
        | PaintOp::TextControlMark { run, .. }
        | PaintOp::TabLeader { run, .. }
        | PaintOp::TextDecoration { run, .. } => text_run_payload_bytes(run)
            .unwrap_or(usize::MAX)
            .saturating_add(run.style.font_family.len())
            .saturating_add(
                run.style
                    .tab_stops
                    .len()
                    .saturating_mul(std::mem::size_of::<crate::renderer::TabStop>()),
            ),
        PaintOp::GlyphRun { run, .. } => run
            .glyph_ids
            .len()
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(
                run.positions
                    .len()
                    .saturating_mul(std::mem::size_of::<crate::paint::LayerPoint>()),
            )
            .saturating_add(
                run.clusters
                    .len()
                    .saturating_mul(std::mem::size_of::<crate::paint::GlyphCluster>()),
            ),
        PaintOp::GlyphOutline { outline, .. } => {
            outline.paths.iter().fold(0usize, |total, path| {
                total.saturating_add(
                    path.commands
                        .len()
                        .saturating_mul(std::mem::size_of::<crate::renderer::PathCommand>()),
                )
            })
        }
        PaintOp::Path { path, .. } => path
            .commands
            .len()
            .saturating_mul(std::mem::size_of::<crate::renderer::PathCommand>()),
        PaintOp::Image {
            image, resolved, ..
        } => resolved
            .as_deref()
            .map(|payload| payload.data.len())
            .or_else(|| image.data.as_ref().map(|d| d.len()))
            .unwrap_or_default(),
        PaintOp::Equation { equation, .. } => equation.svg_content.len(),
        PaintOp::FormObject { form, .. } => form
            .caption
            .len()
            .saturating_add(form.text.len())
            .saturating_add(form.display_text.as_ref().map_or(0, String::len))
            .saturating_add(form.appearance.font_family.len())
            .saturating_add(form.name.len()),
        PaintOp::RawSvg { raw, .. } => raw.svg.len(),
        PaintOp::FootnoteMarker { marker, .. } => marker
            .text
            .len()
            .saturating_add(marker.font_family.len())
            .saturating_add(
                marker
                    .source_run
                    .as_ref()
                    .and_then(|run| run.layout_positions.as_ref())
                    .map_or(0, |positions| {
                        positions.len().saturating_mul(std::mem::size_of::<f64>())
                    }),
            ),
        PaintOp::ControlLabel { label, .. } => label.len(),
        PaintOp::Line { .. }
        | PaintOp::Rectangle { .. }
        | PaintOp::Ellipse { .. }
        | PaintOp::Placeholder { .. } => 0,
    };
    1usize
        .saturating_add(additional_payload_work_units(payload_bytes))
        .saturating_add(repeated_visual_units)
}

fn positioned_control_mark_count(run: &TextRunNode) -> usize {
    let inline_marks = if matches!(
        run.field_marker,
        crate::renderer::render_tree::FieldMarkerType::None
    ) {
        run.text
            .chars()
            .filter(|ch| matches!(ch, ' ' | '\t'))
            .count()
    } else {
        0
    };
    inline_marks.saturating_add((run.is_para_end || run.is_line_break_end) as usize)
}

fn bounded_text_char_count(text: &str) -> usize {
    text.chars()
        .take(crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN + 1)
        .count()
}

fn bounded_display_text_for_visual(run: &TextRunNode) -> (String, bool) {
    let limit = crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN;
    let mut source_chars = run.display_or_text().chars();
    let source: String = source_chars.by_ref().take(limit).collect();
    let source_complete = source_chars.next().is_none();
    let expanded = expand_pua_render_text_in_style(&source, &run.style);
    let mut display_chars = expanded.chars();
    let display: String = display_chars.by_ref().take(limit).collect();
    (display, source_complete && display_chars.next().is_none())
}

fn display_visual_position_count(run: &TextRunNode) -> usize {
    let (display, complete) = bounded_display_text_for_visual(run);
    if complete {
        display.chars().count()
    } else {
        crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN + 1
    }
}

fn text_visual_geometry_is_valid(
    bbox: &crate::renderer::render_tree::BoundingBox,
    run: &TextRunNode,
    replay_text: &str,
) -> bool {
    if ![
        bbox.x,
        bbox.y,
        bbox.width,
        bbox.height,
        run.baseline,
        run.rotation,
        run.style.font_size,
        run.style.ratio,
        run.style.shadow_offset_x,
        run.style.shadow_offset_y,
    ]
    .iter()
    .all(|value| value.is_finite())
        || bbox.width < 0.0
        || bbox.height < 0.0
        || run.style.font_size < 0.0
        || run.style.ratio < 0.0
    {
        return false;
    }
    let positive_scale = run.style.font_size > 0.0 && run.style.ratio > 0.0;
    // 크기가 있는 장평 0 또는 손상된 기하를 글꼴 질의 전에 계속 거절한다.
    if !positive_scale && !(run.style.font_size == 0.0 && bbox.width == 0.0) {
        return false;
    }
    let positions = run.replay_positions_for(
        &replay_text
            .chars()
            .take(crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN)
            .collect::<String>(),
    );
    // 논리 원문·caret 상자는 보존하되 크기와 모든 전진이 0인 run에는 잉크가 없다.
    let zero_size_no_ink = run.style.font_size == 0.0
        && positions.len() == replay_text.chars().count() + 1
        && positions.iter().all(|position| *position == 0.0);
    (positive_scale || zero_size_no_ink) && positions.iter().all(|position| position.is_finite())
}

// Validate the same producer-owned drawing serialized to the browser. Raw form
// properties do not describe the final primitives or the selected display label.
fn form_drawing_replay_rejection(
    bbox: &crate::renderer::render_tree::BoundingBox,
    form: &crate::renderer::render_tree::FormObjectNode,
) -> Option<&'static str> {
    use crate::paint::paint_op::portable_glyph_scalar as scalar;
    use crate::renderer::form_appearance::{form_drawing, FormPrimitive};

    let valid_rect = |bbox: &crate::renderer::render_tree::BoundingBox| {
        bbox.width >= 0.0
            && bbox.height >= 0.0
            && [
                bbox.x,
                bbox.y,
                bbox.width,
                bbox.height,
                bbox.x + bbox.width,
                bbox.y + bbox.height,
            ]
            .into_iter()
            .all(scalar)
    };
    if bbox.width <= 0.0 || bbox.height <= 0.0 || !valid_rect(bbox) {
        return Some("invalidGeometry");
    }
    let drawing = form_drawing(form, *bbox);
    if drawing.primitives.len() > 512 {
        return Some("formPrimitiveBudgetExceeded");
    }
    let mut point_count = 0usize;
    for primitive in &drawing.primitives {
        let (geometry_valid, color) = match primitive {
            FormPrimitive::Rect { bbox, color } => (valid_rect(bbox), color),
            FormPrimitive::Circle {
                x,
                y,
                radius,
                color,
            } => (
                *radius >= 0.0
                    && [
                        *x,
                        *y,
                        *radius,
                        x - radius,
                        x + radius,
                        y - radius,
                        y + radius,
                    ]
                    .into_iter()
                    .all(scalar),
                color,
            ),
            FormPrimitive::Polyline {
                points,
                color,
                width,
                ..
            } => {
                point_count = point_count.saturating_add(points.len());
                if point_count > 4096 {
                    return Some("formPrimitiveBudgetExceeded");
                }
                (
                    *width >= 0.0 && scalar(*width) && points.iter().flatten().copied().all(scalar),
                    color,
                )
            }
        };
        if !geometry_valid {
            return Some("invalidGeometry");
        }
        if color.encode_utf16().take(129).count() > 128 {
            return Some("formColorBudgetExceeded");
        }
    }
    if let Some(label) = &drawing.label {
        if [&label.text, &label.font_family]
            .into_iter()
            .any(|text| text.encode_utf16().take(4097).count() > 4096)
        {
            return Some("formTextBudgetExceeded");
        }
        if label.color.encode_utf16().take(129).count() > 128 {
            return Some("formColorBudgetExceeded");
        }
        if label.font_size <= 0.0
            || label.font_size > 4096.0
            || ![
                label.x,
                label.baseline,
                label.font_size,
                label.baseline - label.font_size,
            ]
            .into_iter()
            .all(scalar)
        {
            return Some("invalidGeometry");
        }
    }
    // Font availability is an actual browser preparation result, not something
    // the Rust structural preflight can claim from a font-family string.
    None
}

fn minimum_work_exceeds_limit(
    work_units: usize,
    pending_nodes: usize,
    added_nodes: usize,
    max_work_units: usize,
) -> bool {
    work_units
        .checked_add(pending_nodes)
        .and_then(|value| value.checked_add(added_nodes))
        .is_none_or(|minimum| minimum > max_work_units)
}

struct CanvasKitDocumentPreflightAccumulator {
    mode: CanvasKitReplayMode,
    profile: &'static str,
    page_count: u32,
    limits: CanvasKitDocumentPreflightLimits,
    complete: bool,
    scanned_pages: u32,
    scanned_work_units: u32,
    summary: CanvasKitReplaySummary,
    blockers: Vec<CanvasKitDocumentPreflightBlocker>,
    required_font_families: BTreeSet<String>,
    digest: CanvasKitCapabilityDigest,
}

impl CanvasKitDocumentPreflightAccumulator {
    fn new(
        page_count: u32,
        mode: CanvasKitReplayMode,
        profile: &'static str,
        limits: CanvasKitDocumentPreflightLimits,
    ) -> Self {
        Self {
            mode,
            profile,
            page_count,
            limits,
            complete: true,
            scanned_pages: 0,
            scanned_work_units: 0,
            summary: CanvasKitReplaySummary::default(),
            blockers: Vec::new(),
            required_font_families: BTreeSet::new(),
            digest: CanvasKitCapabilityDigest::new(mode, profile, page_count, limits),
        }
    }

    fn record_page(&mut self, page_index: u32, work_units: u32, plan: CanvasKitReplayPlan) -> bool {
        self.scanned_pages = self.scanned_pages.saturating_add(1);
        self.scanned_work_units = self.scanned_work_units.saturating_add(work_units);
        self.summary.merge(&plan.summary);
        self.digest.record_page(page_index, work_units);

        let mut required_font_families_complete = plan.required_font_families_complete;
        for font_family in plan.required_font_families {
            self.digest
                .record_required_font_family(page_index, &font_family);
            if self.required_font_families.contains(&font_family) {
                continue;
            }
            if self.required_font_families.len() >= self.limits.max_required_font_families as usize
            {
                required_font_families_complete = false;
                continue;
            }
            self.required_font_families.insert(font_family);
        }

        for item in plan.items {
            self.digest.record_item(page_index, &item);
            let Some(code) = blocker_code_for_item(&item) else {
                continue;
            };
            self.push_capability_blocker(CanvasKitDocumentPreflightBlocker {
                page_index,
                code,
                op_type: Some(item.op_type),
                detail: item.detail.map(bounded_blocker_detail),
            });
        }
        if !required_font_families_complete {
            self.mark_incomplete(
                page_index,
                CanvasKitDocumentPreflightBlockerCode::WorkLimitExceeded,
                Some(format!(
                    "stage=requiredFontFamilies;maxRequiredFontFamilies={}",
                    self.limits.max_required_font_families
                )),
            );
            return false;
        }
        true
    }

    fn push_capability_blocker(&mut self, blocker: CanvasKitDocumentPreflightBlocker) {
        if self.blockers.len() < self.limits.max_blockers as usize {
            self.blockers.push(blocker);
        }
    }

    fn mark_incomplete(
        &mut self,
        page_index: u32,
        code: CanvasKitDocumentPreflightBlockerCode,
        detail: Option<String>,
    ) {
        self.complete = false;
        let detail = detail.map(bounded_blocker_detail);
        self.digest
            .record_incomplete(page_index, code, detail.as_deref());
        let blocker = CanvasKitDocumentPreflightBlocker {
            page_index,
            code,
            op_type: None,
            detail,
        };
        let max_blockers = self.limits.max_blockers as usize;
        if self.blockers.len() < max_blockers {
            self.blockers.push(blocker);
        } else if max_blockers > 0 {
            self.blockers[max_blockers - 1] = blocker;
        }
    }

    fn finish(self) -> CanvasKitDocumentPreflight {
        let eligible = self.complete
            && self.summary.hidden_overlay_violations == 0
            && self.summary.unsupported_items == 0
            && self.summary.text_fallback_items == 0
            && self.summary.compat_overlay_items == 0;
        let status = if !self.complete {
            CanvasKitDocumentPreflightStatus::Incomplete
        } else if eligible {
            CanvasKitDocumentPreflightStatus::Eligible
        } else {
            CanvasKitDocumentPreflightStatus::Ineligible
        };
        let capability_digest = self.digest.finish(
            status,
            self.complete,
            self.scanned_pages,
            self.scanned_work_units,
            &self.summary,
        );

        CanvasKitDocumentPreflight {
            schema_version: CANVASKIT_DOCUMENT_PREFLIGHT_SCHEMA_VERSION,
            mode: self.mode,
            profile: self.profile,
            status,
            eligible,
            complete: self.complete,
            page_count: self.page_count,
            scanned_pages: self.scanned_pages,
            scanned_work_units: self.scanned_work_units,
            limits: self.limits,
            summary: self.summary,
            blockers: self.blockers,
            required_font_families: self.required_font_families.into_iter().collect(),
            capability_digest,
        }
    }
}

impl CanvasKitReplaySummary {
    fn merge(&mut self, other: &Self) {
        self.total_items = self.total_items.saturating_add(other.total_items);
        self.direct_items = self.direct_items.saturating_add(other.direct_items);
        self.direct_required_items = self
            .direct_required_items
            .saturating_add(other.direct_required_items);
        self.compat_overlay_items = self
            .compat_overlay_items
            .saturating_add(other.compat_overlay_items);
        self.text_fallback_items = self
            .text_fallback_items
            .saturating_add(other.text_fallback_items);
        self.unsupported_items = self
            .unsupported_items
            .saturating_add(other.unsupported_items);
        self.hidden_overlay_violations = self
            .hidden_overlay_violations
            .saturating_add(other.hidden_overlay_violations);
    }
}

fn blocker_code_for_item(
    item: &CanvasKitReplayItem,
) -> Option<CanvasKitDocumentPreflightBlockerCode> {
    if matches!(item.reason, CanvasKitReplayReason::HiddenOverlayForbidden) {
        return Some(CanvasKitDocumentPreflightBlockerCode::HiddenCanvas2dOverlayRequired);
    }
    match item.status {
        CanvasKitReplayStatus::CompatOverlay => {
            Some(CanvasKitDocumentPreflightBlockerCode::CompatOverlay)
        }
        CanvasKitReplayStatus::TextFallback => {
            Some(CanvasKitDocumentPreflightBlockerCode::TextFallback)
        }
        CanvasKitReplayStatus::Unsupported => {
            Some(CanvasKitDocumentPreflightBlockerCode::Unsupported)
        }
        CanvasKitReplayStatus::Direct | CanvasKitReplayStatus::DirectRequired => None,
    }
}

fn bounded_blocker_detail(mut detail: String) -> String {
    if detail.len() <= CANVASKIT_DOCUMENT_PREFLIGHT_MAX_DETAIL_BYTES {
        return detail;
    }
    let mut truncate_at = CANVASKIT_DOCUMENT_PREFLIGHT_MAX_DETAIL_BYTES.saturating_sub(3);
    while !detail.is_char_boundary(truncate_at) {
        truncate_at = truncate_at.saturating_sub(1);
    }
    detail.truncate(truncate_at);
    detail.push_str("...");
    detail
}

fn render_profile_name(profile: RenderProfile) -> &'static str {
    match profile {
        RenderProfile::FastPreview => "fastPreview",
        RenderProfile::Screen => "screen",
        RenderProfile::Print => "print",
        RenderProfile::HighQuality => "highQuality",
    }
}

struct CanvasKitCapabilityDigest(blake3::Hasher);

impl CanvasKitCapabilityDigest {
    fn new(
        mode: CanvasKitReplayMode,
        profile: &str,
        page_count: u32,
        limits: CanvasKitDocumentPreflightLimits,
    ) -> Self {
        let mut digest = Self(blake3::Hasher::new());
        digest.0.update(b"rhwp.canvaskit.document-preflight.v1\0");
        digest.record_str(mode.as_str());
        digest.record_str(profile);
        digest.record_u32(page_count);
        digest.record_u32(limits.max_pages);
        digest.record_u32(limits.max_work_units);
        digest.record_u32(limits.max_blockers);
        digest.record_u32(limits.max_required_font_families);
        digest
    }

    fn record_page(&mut self, page_index: u32, work_units: u32) {
        self.0.update(b"page\0");
        self.record_u32(page_index);
        self.record_u32(work_units);
    }

    fn record_item(&mut self, page_index: u32, item: &CanvasKitReplayItem) {
        self.0.update(b"item\0");
        self.record_u32(page_index);
        self.record_str(item.op_type);
        self.record_str(item.feature.as_str());
        self.record_str(item.status.as_str());
        self.record_str(item.reason.as_str());
        self.record_optional_str(item.detail.as_deref());
    }

    fn record_required_font_family(&mut self, page_index: u32, font_family: &str) {
        self.0.update(b"required-font-family\0");
        self.record_u32(page_index);
        self.record_str(font_family);
    }

    fn record_incomplete(
        &mut self,
        page_index: u32,
        code: CanvasKitDocumentPreflightBlockerCode,
        detail: Option<&str>,
    ) {
        self.0.update(b"incomplete\0");
        self.record_u32(page_index);
        self.record_str(code.as_str());
        self.record_optional_str(detail);
    }

    fn finish(
        mut self,
        status: CanvasKitDocumentPreflightStatus,
        complete: bool,
        scanned_pages: u32,
        scanned_work_units: u32,
        summary: &CanvasKitReplaySummary,
    ) -> String {
        self.0.update(b"result\0");
        self.record_str(match status {
            CanvasKitDocumentPreflightStatus::Eligible => "eligible",
            CanvasKitDocumentPreflightStatus::Ineligible => "ineligible",
            CanvasKitDocumentPreflightStatus::Incomplete => "incomplete",
        });
        self.0.update(&[u8::from(complete)]);
        self.record_u32(scanned_pages);
        self.record_u32(scanned_work_units);
        self.record_u32(summary.total_items);
        self.record_u32(summary.direct_items);
        self.record_u32(summary.direct_required_items);
        self.record_u32(summary.compat_overlay_items);
        self.record_u32(summary.text_fallback_items);
        self.record_u32(summary.unsupported_items);
        self.record_u32(summary.hidden_overlay_violations);
        format!("blake3:{}", self.0.finalize().to_hex())
    }

    fn record_u32(&mut self, value: u32) {
        self.0.update(&value.to_le_bytes());
    }

    fn record_str(&mut self, value: &str) {
        self.0.update(&(value.len() as u64).to_le_bytes());
        self.0.update(value.as_bytes());
    }

    fn record_optional_str(&mut self, value: Option<&str>) {
        self.0.update(&[u8::from(value.is_some())]);
        if let Some(value) = value {
            self.record_str(value);
        }
    }
}

pub fn analyze_canvaskit_replay_plan(
    tree: &PageLayerTree,
    mode: CanvasKitReplayMode,
) -> CanvasKitReplayPlan {
    let (variant_reports, selected_variants) = canvaskit_selected_text_variants(tree);
    let mut builder = CanvasKitReplayPlanBuilder::new(mode, tree.profile, selected_variants);
    builder.visit_node(&tree.root, "root", None);
    let text_variants = variant_reports
        .into_iter()
        .map(|report| CanvasKitTextVariantReport {
            equivalence_group: report.equivalence_group,
            selected_variant_id: report.selected_variant_id,
            selected_variant_kind: report.selected_variant_kind.map(TextVariantKind::as_str),
            selected_reason: selected_reason_as_str(report.selected_reason),
            fallback_required: report.fallback_required,
            rejected_variants: report
                .rejected_variants
                .into_iter()
                .map(|rejected| CanvasKitRejectedTextVariant {
                    variant_id: rejected.variant_id,
                    variant_kind: rejected.variant_kind.as_str(),
                    reasons: rejected
                        .reasons
                        .into_iter()
                        .map(|reason| reason.as_str())
                        .collect(),
                })
                .collect(),
        })
        .collect();
    builder.finish(text_variants)
}

fn canvaskit_selected_text_variants(
    tree: &PageLayerTree,
) -> (
    Vec<crate::renderer::layer_renderer::TextVariantSelectionReport>,
    BTreeMap<String, SelectedTextVariant>,
) {
    let variant_reports = analyze_text_variant_selection(
        tree,
        TextVariantSelectionOptions {
            backend: VariantSelectionBackend::CanvasKitBrowser,
            prefer_strict_outline: true,
            allow_colrv0_color_layers: true,
            allow_colrv1_stage1_color_graph: true,
            allow_bitmap_glyph: true,
            allow_svg_glyph: true,
            ..TextVariantSelectionOptions::canvaskit()
        },
    );
    let selected_variants = variant_reports
        .iter()
        .filter_map(|report| {
            let variant_id = report.selected_variant_id.as_ref()?;
            let variant_kind = report.selected_variant_kind?;
            Some((
                report.equivalence_group.clone(),
                SelectedTextVariant {
                    variant_id: variant_id.clone(),
                    variant_kind,
                    fallback_required: report.fallback_required,
                },
            ))
        })
        .collect::<BTreeMap<_, _>>();
    (variant_reports, selected_variants)
}

/// Font programs consumed by the selected paint operations on one screen page.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PageFontFamilies {
    required_font_families: BTreeSet<String>,
    required_font_families_complete: bool,
}

impl PageFontFamilies {
    fn new() -> Self {
        Self {
            required_font_families: BTreeSet::new(),
            required_font_families_complete: true,
        }
    }

    fn collect_leaf_required_font_families(
        &mut self,
        ops: &[PaintOp],
        selected_variants: &BTreeMap<String, SelectedTextVariant>,
    ) {
        let variant_groups = ops
            .iter()
            .filter_map(|op| match op {
                PaintOp::GlyphRun { run, .. } => Some(run.variant.equivalence_group.as_str()),
                PaintOp::GlyphOutline { outline, .. } => {
                    Some(outline.variant.equivalence_group.as_str())
                }
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        let text_run_selected = variant_groups.is_empty()
            || variant_groups.iter().any(|group| {
                selected_variants.get(*group).is_none_or(|selected| {
                    selected.fallback_required
                        || matches!(selected.variant_kind, TextVariantKind::TextRun)
                })
            });

        for op in ops {
            match op {
                PaintOp::CharOverlap { bbox, run, .. } => {
                    if let Some(plan) = crate::renderer::char_overlap::project(run, *bbox) {
                        for glyph in plan.border.iter().chain(&plan.interior) {
                            self.record_required_font_family(&glyph.run.style.font_family);
                        }
                    }
                }
                PaintOp::TextRun { run, .. } if text_run_selected => {
                    // Studio도 겹침 글자 처리 뒤 표시 문자열이 비면 글꼴을 찾지 않는다.
                    // 공백은 폭을 가지므로 trim하지 않는다.
                    if run.char_overlap.is_none() && run.display_or_text().is_empty() {
                        continue;
                    }
                    self.record_required_font_family(&run.style.font_family);
                    let display_text =
                        expand_pua_render_text_in_style(run.display_or_text(), &run.style);
                    if !run.is_vertical && run.char_overlap.is_none() {
                        for (_, family) in crate::renderer::measured_glyph_supplier::layer_families(
                            &run.style,
                            &display_text,
                        ) {
                            self.record_required_font_family(family);
                        }
                    }
                    if crate::renderer::contains_old_hangul_jamo(&display_text) {
                        self.record_required_font_family(OLD_HANGUL_FONT_FAMILY);
                    }
                }
                PaintOp::FootnoteMarker { marker, .. } => {
                    self.record_required_font_family(&marker.font_family);
                }
                PaintOp::Equation { equation, .. }
                    if crate::renderer::equation::hancom_glyphs::is_used(&equation.layout_box) =>
                {
                    for family in crate::renderer::equation::hancom_glyphs::used_font_families(
                        &equation.layout_box,
                    ) {
                        self.record_required_font_family(family);
                    }
                }
                _ => {}
            }
        }
    }

    fn record_required_font_family(&mut self, font_family: &str) {
        let font_family = crate::renderer::style_resolver::primary_font_name(font_family);
        if font_family.is_empty() || self.required_font_families.contains(font_family) {
            return;
        }
        if font_family.len() > CANVASKIT_DOCUMENT_PREFLIGHT_MAX_FONT_FAMILY_BYTES
            || self.required_font_families.len()
                >= CANVASKIT_DOCUMENT_PREFLIGHT_MAX_REQUIRED_FONT_FAMILIES as usize
        {
            self.required_font_families_complete = false;
            return;
        }
        self.required_font_families.insert(font_family.to_string());
    }
}

pub(crate) fn collect_page_font_families(tree: &PageLayerTree) -> PageFontFamilies {
    let (_, selected_variants) = canvaskit_selected_text_variants(tree);
    let mut fonts = PageFontFamilies::new();
    let mut pending = vec![&tree.root];
    while let Some(node) = pending.pop() {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => pending.extend(children.iter().rev()),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                pending.push(child)
            }
            LayerNodeKind::Leaf { ops } => {
                fonts.collect_leaf_required_font_families(ops, &selected_variants)
            }
        }
    }
    fonts
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SelectedTextVariant {
    variant_id: String,
    variant_kind: TextVariantKind,
    fallback_required: bool,
}

struct CanvasKitReplayPlanBuilder {
    mode: CanvasKitReplayMode,
    policy: CanvasKitReplayPolicy,
    profile: RenderProfile,
    selected_variants: BTreeMap<String, SelectedTextVariant>,
    summary: CanvasKitReplaySummary,
    items: Vec<CanvasKitReplayItem>,
    fonts: PageFontFamilies,
}

impl CanvasKitReplayPlanBuilder {
    fn new(
        mode: CanvasKitReplayMode,
        profile: RenderProfile,
        selected_variants: BTreeMap<String, SelectedTextVariant>,
    ) -> Self {
        Self {
            mode,
            policy: mode.policy(),
            profile,
            selected_variants,
            summary: CanvasKitReplaySummary::default(),
            items: Vec::new(),
            fonts: PageFontFamilies::new(),
        }
    }

    fn finish(self, text_variants: Vec<CanvasKitTextVariantReport>) -> CanvasKitReplayPlan {
        CanvasKitReplayPlan {
            mode: self.mode,
            hidden_canvas2d_overlay_allowed: self.policy.hidden_canvas2d_overlay_allowed,
            direct_replay_required: self.policy.direct_replay_required,
            summary: self.summary,
            items: self.items,
            text_variants,
            required_font_families: self.fonts.required_font_families.into_iter().collect(),
            required_font_families_complete: self.fonts.required_font_families_complete,
        }
    }

    fn visit_node(
        &mut self,
        root: &LayerNode,
        root_path: &str,
        inherited_layer: Option<RenderLayerInfo>,
    ) {
        let mut pending = vec![(root, root_path.to_string(), inherited_layer)];
        while let Some((node, path, inherited_layer)) = pending.pop() {
            let active_layer = node.layer.or(inherited_layer);
            match &node.kind {
                LayerNodeKind::Group {
                    children,
                    cache_hint,
                    ..
                } => {
                    if !matches!(cache_hint, CacheHint::None) {
                        self.push_cache_hint_item(&path, *cache_hint);
                    }
                    for (index, child) in children.iter().enumerate().rev() {
                        pending.push((child, format!("{path}/group/{index}"), active_layer));
                    }
                }
                LayerNodeKind::ClipPath { child, .. } => {
                    self.push(CanvasKitReplayItem {
                        path: format!("{path}/clip"),
                        op_type: "clipPath",
                        replay_plane: None,
                        feature: CanvasKitReplayFeature::Clip,
                        status: CanvasKitReplayStatus::Direct,
                        reason: CanvasKitReplayReason::DirectReplaySupported,
                        compat_overlay_allowed: false,
                        detail: Some("source text path intersection".into()),
                    });
                    pending.push((child, format!("{path}/clip/child"), active_layer));
                }
                LayerNodeKind::ClipRect {
                    child, clip_kind, ..
                } => {
                    self.push(CanvasKitReplayItem {
                        path: format!("{path}/clip"),
                        op_type: "clipRect",
                        replay_plane: None,
                        feature: CanvasKitReplayFeature::Clip,
                        status: CanvasKitReplayStatus::Direct,
                        reason: CanvasKitReplayReason::DirectReplaySupported,
                        compat_overlay_allowed: false,
                        detail: Some(clip_kind_detail(*clip_kind).to_string()),
                    });
                    pending.push((child, format!("{path}/clip/child"), active_layer));
                }
                LayerNodeKind::Leaf { ops } => {
                    self.fonts
                        .collect_leaf_required_font_families(ops, &self.selected_variants);
                    for (index, op) in ops.iter().enumerate() {
                        self.push(self.item_for_op(
                            op,
                            format!("{path}/leaf/{index}"),
                            active_layer,
                        ));
                    }
                }
            }
        }
    }

    fn push_cache_hint_item(&mut self, path: &str, cache_hint: CacheHint) {
        self.push(CanvasKitReplayItem {
            path: format!("{path}/cacheHint"),
            op_type: "cacheHint",
            replay_plane: None,
            feature: CanvasKitReplayFeature::CacheHint,
            status: CanvasKitReplayStatus::Direct,
            reason: CanvasKitReplayReason::DirectReplaySupported,
            compat_overlay_allowed: false,
            detail: Some(format!("ignored:{cache_hint:?}")),
        });
    }

    fn item_for_op(
        &self,
        op: &PaintOp,
        path: String,
        layer: Option<RenderLayerInfo>,
    ) -> CanvasKitReplayItem {
        let mut item = match op {
            PaintOp::PageBackground { background, .. } => {
                self.page_background_item(path, background)
            }
            PaintOp::Line { line, .. } => {
                self.vector_shape_item(path, "line", line_transition_detail(line))
            }
            PaintOp::Rectangle { rect, .. } => {
                self.vector_shape_item(path, "rectangle", rectangle_transition_detail(rect))
            }
            PaintOp::Ellipse { ellipse, .. } => {
                self.vector_shape_item(path, "ellipse", ellipse_transition_detail(ellipse))
            }
            PaintOp::Path { path: shape, .. } => {
                self.vector_shape_item(path, "path", path_transition_detail(shape))
            }
            PaintOp::FootnoteMarker { .. } => {
                let mut item = direct_item(
                    path,
                    paint_op_type(op),
                    CanvasKitReplayFeature::TextSpecialVisual,
                );
                item.detail = Some("footnoteMarker".to_string());
                item
            }
            PaintOp::ControlLabel { .. } => {
                let mut item = direct_item(
                    path,
                    "controlLabel",
                    CanvasKitReplayFeature::TextSpecialVisual,
                );
                item.detail = Some("objectControlLabel".to_string());
                item
            }
            PaintOp::Image {
                image, resolved, ..
            } => self.image_item(path, image, resolved.as_deref()),
            PaintOp::Equation { equation, .. }
                if canvaskit_equation_layout_is_supported(&equation.layout_box) =>
            {
                let mut item = direct_item(path, "equation", CanvasKitReplayFeature::Equation);
                item.detail = Some("boundedSemanticLayout".to_string());
                item
            }
            PaintOp::Equation { .. } => {
                let mut item = self.transition_overlay_item(
                    path,
                    "equation",
                    CanvasKitReplayFeature::Equation,
                );
                item.detail = Some("unsupportedSemanticLayout".to_string());
                item
            }
            PaintOp::FormObject { bbox, form } => {
                let reason = form_drawing_replay_rejection(bbox, form);
                let mut item = if reason.is_some() {
                    self.transition_overlay_item(
                        path,
                        "formObject",
                        CanvasKitReplayFeature::FormObject,
                    )
                } else {
                    direct_item(path, "formObject", CanvasKitReplayFeature::FormObject)
                };
                item.detail = Some(reason.unwrap_or("basicStaticReplay").to_string());
                item
            }
            PaintOp::RawSvg { bbox, raw }
                if replayable_ole_chart(&raw.svg)
                    || replayable_legacy_line_chart(bbox, &raw.svg) =>
            {
                let mut item = direct_item(path, "rawSvg", CanvasKitReplayFeature::RawSvgFragment);
                item.detail = Some("singleStaticSvgImage".to_string());
                item
            }
            PaintOp::RawSvg { .. } => {
                let mut item = self.transition_overlay_item(
                    path,
                    "rawSvg",
                    CanvasKitReplayFeature::RawSvgFragment,
                );
                item.detail = Some("unsupportedDirectReplay".to_string());
                item
            }
            PaintOp::Placeholder { placeholder, .. } => {
                let mut item =
                    direct_item(path, "placeholder", CanvasKitReplayFeature::Placeholder);
                item.detail = Some(match placeholder.kind {
                    crate::renderer::render_tree::PlaceholderKind::Ole => {
                        "basicStaticReplay".to_string()
                    }
                    crate::renderer::render_tree::PlaceholderKind::MissingPicture
                        if matches!(
                            self.profile,
                            RenderProfile::Print | RenderProfile::HighQuality
                        ) =>
                    {
                        "missingPictureSuppressedPrintEquivalent".to_string()
                    }
                    crate::renderer::render_tree::PlaceholderKind::MissingPicture => {
                        "missingPictureEditorVisual".to_string()
                    }
                });
                item
            }
            PaintOp::TextRun { bbox, run, .. } => self.text_run_item(path, bbox, run),
            PaintOp::CharOverlap { bbox, run, .. } => {
                let detail = if bounded_text_char_count(&run.text)
                    > crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN
                {
                    Some("visualItemLimitExceeded")
                } else if !text_visual_geometry_is_valid(bbox, run, &run.text) {
                    Some("invalidGeometry")
                } else if run.is_vertical {
                    Some("verticalText")
                } else if run
                    .char_overlap
                    .as_ref()
                    .is_none_or(|overlap| overlap.border_type > 13)
                {
                    Some("invalidCharOverlap")
                } else {
                    None
                };
                if let Some(detail) = detail {
                    let mut item = self.transition_overlay_item(
                        path,
                        "charOverlap",
                        CanvasKitReplayFeature::TextSpecialVisual,
                    );
                    item.detail = Some(detail.to_string());
                    item
                } else {
                    direct_item(
                        path,
                        "charOverlap",
                        CanvasKitReplayFeature::TextSpecialVisual,
                    )
                }
            }
            PaintOp::TextControlMark { bbox, run, .. } => {
                let detail = if bounded_text_char_count(&run.text)
                    > crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN
                    || positioned_control_mark_count(run)
                        > crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN
                {
                    Some("visualItemLimitExceeded")
                } else if !text_visual_geometry_is_valid(bbox, run, &run.text) {
                    Some("invalidGeometry")
                } else if run.is_vertical {
                    Some("verticalText")
                } else {
                    None
                };
                if let Some(detail) = detail {
                    let mut item = self.transition_overlay_item(
                        path,
                        "textControlMark",
                        CanvasKitReplayFeature::TextSpecialVisual,
                    );
                    item.detail = Some(detail.to_string());
                    item
                } else {
                    direct_item(
                        path,
                        "textControlMark",
                        CanvasKitReplayFeature::TextSpecialVisual,
                    )
                }
            }
            PaintOp::TabLeader { bbox, run, .. } => {
                let (display_text, display_complete) = bounded_display_text_for_visual(run);
                let detail = if !display_complete
                    || run.style.tab_leaders.len()
                        > crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN
                {
                    Some("visualItemLimitExceeded")
                } else if !text_visual_geometry_is_valid(bbox, run, &display_text) {
                    Some("invalidGeometry")
                } else if run.style.tab_leaders.iter().any(|leader| {
                    !leader.start_x.is_finite()
                        || !leader.end_x.is_finite()
                        || leader.end_x <= leader.start_x
                }) {
                    Some("invalidTabLeader")
                } else {
                    None
                };
                if let Some(detail) = detail {
                    let mut item = self.transition_overlay_item(
                        path,
                        "tabLeader",
                        CanvasKitReplayFeature::TextSpecialVisual,
                    );
                    item.detail = Some(detail.to_string());
                    item
                } else {
                    direct_item(path, "tabLeader", CanvasKitReplayFeature::TextSpecialVisual)
                }
            }
            PaintOp::TextDecoration {
                bbox,
                run,
                kind,
                paint_geometry,
                ..
            } => {
                let invalid_placement = paint_geometry.is_some_and(|geometry| {
                    ![
                        geometry.bbox.x,
                        geometry.bbox.y,
                        geometry.bbox.width,
                        geometry.bbox.height,
                        geometry.inline_scale,
                    ]
                    .iter()
                    .all(|value| value.is_finite())
                        || geometry.inline_scale <= 0.0
                        || geometry.bbox.width < 0.0
                        || geometry.bbox.height < 0.0
                });
                let (display_text, display_complete) = bounded_display_text_for_visual(run);
                let detail = if !display_complete {
                    Some("visualItemLimitExceeded")
                } else if invalid_placement
                    || !text_visual_geometry_is_valid(bbox, run, &display_text)
                {
                    Some("invalidGeometry")
                } else {
                    let (paint_bbox, paint_run) =
                        op.decoration_replay().expect("decoration replay");
                    (!text_visual_geometry_is_valid(&paint_bbox, &paint_run, &display_text))
                        .then_some("invalidGeometry")
                };
                if let Some(detail) = detail {
                    let mut item = self.transition_overlay_item(
                        path,
                        paint_op_type(op),
                        CanvasKitReplayFeature::TextSpecialVisual,
                    );
                    item.detail = Some(detail.to_string());
                    item
                } else {
                    direct_item(
                        path,
                        paint_op_type(op),
                        CanvasKitReplayFeature::TextSpecialVisual,
                    )
                }
            }
            PaintOp::GlyphRun { run, .. } => self.text_variant_item(
                path,
                "glyphRun",
                &run.variant.equivalence_group,
                &run.variant.variant_id,
                TextVariantKind::GlyphRun,
            ),
            PaintOp::GlyphOutline { outline, .. } => self.text_variant_item(
                path,
                "glyphOutline",
                &outline.variant.equivalence_group,
                &outline.variant.variant_id,
                TextVariantKind::GlyphOutline,
            ),
        };
        if !op.glyph_paint_transform_is_valid() {
            item.status = CanvasKitReplayStatus::Unsupported;
            item.reason = CanvasKitReplayReason::UnsupportedFeature;
            item.compat_overlay_allowed = false;
            item.detail = Some("invalidGlyphPaintTransform".to_string());
        }
        item.replay_plane = Some(paint_op_replay_plane_with_layer(op, layer));
        item
    }

    fn page_background_item(
        &self,
        path: String,
        background: &PageBackgroundNode,
    ) -> CanvasKitReplayItem {
        if let Some(image) = &background.image {
            let (brightness, contrast) = image.display_brightness_contrast();
            let supported = canvaskit_encoded_image_is_replayable(&image.data)
                && (-100..=100).contains(&brightness)
                && (-100..=100).contains(&contrast);
            let mut item = if supported {
                direct_item(path, "pageBackground", CanvasKitReplayFeature::RasterImage)
            } else {
                self.transition_overlay_item(
                    path,
                    "pageBackground",
                    CanvasKitReplayFeature::RasterImage,
                )
            };
            item.detail = Some("imageFill".to_string());
            item
        } else if let Some(gradient) = &background.gradient {
            let supported = (1..=4).contains(&gradient.gradient_type)
                && (2..=4096).contains(&gradient.colors.len())
                && gradient.positions.len() <= 4096
                && gradient
                    .positions
                    .iter()
                    .all(|position| position.is_finite());
            let mut item = if supported {
                direct_item(
                    path,
                    "pageBackground",
                    CanvasKitReplayFeature::PageBackground,
                )
            } else {
                self.transition_overlay_item(
                    path,
                    "pageBackground",
                    CanvasKitReplayFeature::PageBackground,
                )
            };
            item.detail = Some("gradientFill".to_string());
            item
        } else {
            direct_item(
                path,
                "pageBackground",
                CanvasKitReplayFeature::PageBackground,
            )
        }
    }

    fn vector_shape_item(
        &self,
        path: String,
        op_type: &'static str,
        transition_detail: Option<&'static str>,
    ) -> CanvasKitReplayItem {
        if let Some(detail) = transition_detail {
            let mut item =
                self.transition_overlay_item(path, op_type, CanvasKitReplayFeature::VectorShape);
            item.detail = Some(detail.to_string());
            item
        } else {
            direct_item(path, op_type, CanvasKitReplayFeature::VectorShape)
        }
    }

    fn text_run_item(
        &self,
        path: String,
        bbox: &crate::renderer::render_tree::BoundingBox,
        run: &TextRunNode,
    ) -> CanvasKitReplayItem {
        if let Some(detail) = text_run_transition_detail(bbox, run) {
            let mut item =
                self.transition_overlay_item(path, "textRun", CanvasKitReplayFeature::TextRun);
            item.detail = Some(detail.to_string());
            item
        } else {
            direct_item(path, "textRun", CanvasKitReplayFeature::TextRun)
        }
    }

    fn image_item(
        &self,
        path: String,
        image: &ImageNode,
        resolved: Option<&ResolvedImagePayload>,
    ) -> CanvasKitReplayItem {
        let detail = image_transition_detail(image, resolved);
        if image_can_replay_directly(image, resolved) {
            let mut item = direct_item(path, "image", CanvasKitReplayFeature::RasterImage);
            item.detail = detail;
            item
        } else {
            let mut item =
                self.transition_overlay_item(path, "image", CanvasKitReplayFeature::RasterImage);
            item.detail = detail;
            item
        }
    }

    fn text_variant_item(
        &self,
        path: String,
        op_type: &'static str,
        equivalence_group: &str,
        variant_id: &str,
        variant_kind: TextVariantKind,
    ) -> CanvasKitReplayItem {
        let selected = self.selected_variants.get(equivalence_group);
        if selected.is_some_and(|selected| {
            !selected.fallback_required
                && selected.variant_id == variant_id
                && selected.variant_kind == variant_kind
        }) {
            return CanvasKitReplayItem {
                path,
                op_type,
                replay_plane: None,
                feature: CanvasKitReplayFeature::TextVariant,
                status: CanvasKitReplayStatus::DirectRequired,
                reason: CanvasKitReplayReason::DirectReplayRequired,
                compat_overlay_allowed: false,
                detail: Some(format!("selectedVariant={variant_id}")),
            };
        }
        if selected.is_some_and(|selected| !selected.fallback_required) {
            return CanvasKitReplayItem {
                path,
                op_type,
                replay_plane: None,
                feature: CanvasKitReplayFeature::TextVariant,
                status: CanvasKitReplayStatus::Direct,
                reason: CanvasKitReplayReason::DirectReplaySupported,
                compat_overlay_allowed: false,
                detail: Some(format!("unselectedVariant={variant_id}")),
            };
        }
        CanvasKitReplayItem {
            path,
            op_type,
            replay_plane: None,
            feature: CanvasKitReplayFeature::TextVariant,
            status: CanvasKitReplayStatus::TextFallback,
            reason: CanvasKitReplayReason::ExplicitTextRunFallback,
            compat_overlay_allowed: false,
            detail: Some(format!("fallbackVariantGroup={equivalence_group}")),
        }
    }

    fn transition_overlay_item(
        &self,
        path: String,
        op_type: &'static str,
        feature: CanvasKitReplayFeature,
    ) -> CanvasKitReplayItem {
        if self.policy.hidden_canvas2d_overlay_allowed {
            CanvasKitReplayItem {
                path,
                op_type,
                replay_plane: None,
                feature,
                status: CanvasKitReplayStatus::CompatOverlay,
                reason: CanvasKitReplayReason::CompatOverlayAllowed,
                compat_overlay_allowed: true,
                detail: None,
            }
        } else {
            CanvasKitReplayItem {
                path,
                op_type,
                replay_plane: None,
                feature,
                status: CanvasKitReplayStatus::DirectRequired,
                reason: CanvasKitReplayReason::HiddenOverlayForbidden,
                compat_overlay_allowed: false,
                detail: None,
            }
        }
    }

    fn push(&mut self, item: CanvasKitReplayItem) {
        self.summary.total_items += 1;
        match item.status {
            CanvasKitReplayStatus::Direct => self.summary.direct_items += 1,
            CanvasKitReplayStatus::DirectRequired => self.summary.direct_required_items += 1,
            CanvasKitReplayStatus::CompatOverlay => self.summary.compat_overlay_items += 1,
            CanvasKitReplayStatus::TextFallback => self.summary.text_fallback_items += 1,
            CanvasKitReplayStatus::Unsupported => self.summary.unsupported_items += 1,
        }
        if matches!(item.reason, CanvasKitReplayReason::HiddenOverlayForbidden) {
            self.summary.hidden_overlay_violations += 1;
        }
        self.items.push(item);
    }
}

fn direct_item(
    path: String,
    op_type: &'static str,
    feature: CanvasKitReplayFeature,
) -> CanvasKitReplayItem {
    CanvasKitReplayItem {
        path,
        op_type,
        replay_plane: None,
        feature,
        status: CanvasKitReplayStatus::Direct,
        reason: CanvasKitReplayReason::DirectReplaySupported,
        compat_overlay_allowed: false,
        detail: None,
    }
}

fn canvaskit_equation_layout_is_supported(layout: &LayoutBox) -> bool {
    const MAX_DEPTH: usize = 64;
    const MAX_NODES: usize = 4096;
    const MAX_TEXT_UTF16_UNITS: usize = 4096;

    fn visit(
        layout: &LayoutBox,
        depth: usize,
        remaining_nodes: &mut usize,
        max_text_utf16_units: usize,
    ) -> bool {
        if depth > MAX_DEPTH
            || *remaining_nodes == 0
            || ![
                layout.x,
                layout.y,
                layout.width,
                layout.height,
                layout.baseline,
            ]
            .into_iter()
            .all(f64::is_finite)
            || layout.width < 0.0
            || layout.height < 0.0
        {
            return false;
        }
        *remaining_nodes -= 1;

        let text_supported =
            |text: &str| !text.is_empty() && text.encode_utf16().count() <= max_text_utf16_units;
        let child = |child: &LayoutBox, remaining_nodes: &mut usize| {
            visit(child, depth + 1, remaining_nodes, max_text_utf16_units)
        };
        match &layout.kind {
            LayoutKind::HancomGlyphs(run) => {
                text_supported(&run.glyphs)
                    && run.baseline_shift.is_finite()
                    && run.glyphs.chars().count() == run.positions.len()
                    && run.positions.iter().all(|x| x.is_finite())
            }
            LayoutKind::Row(children) => children.iter().all(|item| child(item, remaining_nodes)),
            LayoutKind::Text(text)
            | LayoutKind::Number(text)
            | LayoutKind::Symbol(text)
            | LayoutKind::MathSymbol(text)
            | LayoutKind::Function(text) => text_supported(text),
            // CanvasKit은 해당 시스템 face의 SFNT 조달을 아직 입증하지 않았다.
            // 다른 수학 글꼴로 조용히 대체하지 않고 기존 SVG fallback을 사용한다.
            LayoutKind::FontGlyph { outline, .. } => outline.is_some(),
            LayoutKind::Fraction { numer, denom, .. } => {
                child(numer, remaining_nodes) && child(denom, remaining_nodes)
            }
            LayoutKind::Atop { top, bottom } => {
                child(top, remaining_nodes) && child(bottom, remaining_nodes)
            }
            LayoutKind::Sqrt { index, body } => {
                index
                    .as_deref()
                    .is_none_or(|item| child(item, remaining_nodes))
                    && child(body, remaining_nodes)
            }
            LayoutKind::Superscript { base, sup } => {
                child(base, remaining_nodes) && child(sup, remaining_nodes)
            }
            LayoutKind::Subscript { base, sub } => {
                child(base, remaining_nodes) && child(sub, remaining_nodes)
            }
            LayoutKind::SubSup { base, sub, sup } => {
                child(base, remaining_nodes)
                    && child(sub, remaining_nodes)
                    && child(sup, remaining_nodes)
            }
            LayoutKind::BigOp {
                symbol,
                source_glyph,
                sub,
                sup,
                ..
            } => {
                text_supported(symbol)
                    && source_glyph
                        .as_deref()
                        .is_none_or(|item| child(item, remaining_nodes))
                    && sub
                        .as_deref()
                        .is_none_or(|item| child(item, remaining_nodes))
                    && sup
                        .as_deref()
                        .is_none_or(|item| child(item, remaining_nodes))
            }
            LayoutKind::Limit { name, sub, .. } => {
                name.as_deref()
                    .is_none_or(|item| child(item, remaining_nodes))
                    && sub
                        .as_deref()
                        .is_none_or(|item| child(item, remaining_nodes))
            }
            LayoutKind::Matrix { cells, .. } => cells
                .iter()
                .flatten()
                .all(|item| child(item, remaining_nodes)),
            LayoutKind::Rel { arrow, over, under } => {
                child(over, remaining_nodes)
                    && child(arrow, remaining_nodes)
                    && under
                        .as_deref()
                        .is_none_or(|item| child(item, remaining_nodes))
            }
            LayoutKind::EqAlign { rows } => rows
                .iter()
                .all(|(left, right)| child(left, remaining_nodes) && child(right, remaining_nodes)),
            LayoutKind::Paren {
                left,
                right,
                body,
                left_width,
                right_width,
                ..
            } => {
                left_width.is_finite()
                    && right_width.is_finite()
                    && *left_width >= 0.0
                    && *right_width >= 0.0
                    && (left.is_empty() || text_supported(left))
                    && (right.is_empty() || text_supported(right))
                    && child(body, remaining_nodes)
            }
            LayoutKind::Decoration { kind, body, .. } => {
                matches!(
                    kind,
                    DecoKind::Box
                        | DecoKind::Hat
                        | DecoKind::Dot
                        | DecoKind::DDot
                        | DecoKind::Bar
                        | DecoKind::Vec
                        | DecoKind::Dyad
                        | DecoKind::Under
                        | DecoKind::Underline
                        | DecoKind::Overline
                        | DecoKind::StrikeThrough
                ) && child(body, remaining_nodes)
            }
            LayoutKind::Color { body, .. } => child(body, remaining_nodes),
            LayoutKind::FontStyle { style, body } => {
                matches!(
                    style,
                    FontStyleKind::Roman | FontStyleKind::Italic | FontStyleKind::Bold
                ) && child(body, remaining_nodes)
            }
            LayoutKind::Space(width) => width.is_finite(),
            LayoutKind::Newline | LayoutKind::Empty => true,
        }
    }

    let mut remaining_nodes = MAX_NODES;
    visit(layout, 0, &mut remaining_nodes, MAX_TEXT_UTF16_UNITS)
}

fn paint_op_type(op: &PaintOp) -> &'static str {
    match op {
        PaintOp::PageBackground { .. } => "pageBackground",
        PaintOp::TextRun { .. } => "textRun",
        PaintOp::GlyphRun { .. } => "glyphRun",
        PaintOp::GlyphOutline { .. } => "glyphOutline",
        PaintOp::CharOverlap { .. } => "charOverlap",
        PaintOp::TextControlMark { .. } => "textControlMark",
        PaintOp::TabLeader { .. } => "tabLeader",
        PaintOp::TextDecoration {
            kind: TextDecorationKind::Underline,
            ..
        } => "underline",
        PaintOp::TextDecoration {
            kind: TextDecorationKind::Strikethrough,
            ..
        } => "strikethrough",
        PaintOp::TextDecoration {
            kind: TextDecorationKind::EmphasisDot,
            ..
        } => "emphasisDot",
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

fn line_transition_detail(line: &LineNode) -> Option<&'static str> {
    if line.transform.has_transform() {
        return Some("lineTransform");
    }
    None
}

fn rectangle_transition_detail(rect: &RectangleNode) -> Option<&'static str> {
    if rect.transform.has_transform() {
        return Some("shapeTransform");
    }
    None
}

fn ellipse_transition_detail(ellipse: &EllipseNode) -> Option<&'static str> {
    if ellipse.transform.has_transform() {
        return Some("shapeTransform");
    }
    None
}

fn path_transition_detail(_path: &PathNode) -> Option<&'static str> {
    None
}

fn clip_kind_detail(clip_kind: ClipKind) -> &'static str {
    match clip_kind {
        ClipKind::Body => "body",
        ClipKind::TableCell => "tableCell",
        ClipKind::TextBox => "textBox",
        ClipKind::Generic => "generic",
        ClipKind::PrintBitmapFill => "printBitmapFill",
    }
}

fn text_run_transition_detail(
    bbox: &crate::renderer::render_tree::BoundingBox,
    run: &TextRunNode,
) -> Option<&'static str> {
    let (display_text, display_complete) = bounded_display_text_for_visual(run);
    if !display_complete {
        return Some("visualItemLimitExceeded");
    }
    if !text_visual_geometry_is_valid(bbox, run, &display_text) {
        return Some("invalidGeometry");
    }
    // 위 질의가 증명한 잉크 없는 원문에는 glyph·shaping 자원이 필요하지 않다.
    if run.style.font_size == 0.0 {
        return None;
    }
    let has_paint_effects = run.style.text_paint.is_some()
        || run.style.outline_type != 0
        || run.style.shadow_type != 0
        || run.style.emboss
        || run.style.engrave
        || crate::model::color::char_shade(run.style.shade_color).is_some()
        || (run.style.ratio - 1.0).abs() > f64::EPSILON;
    let has_old_hangul = display_text.chars().any(|ch| {
        matches!(
            ch as u32,
            0x1100..=0x11ff | 0xa960..=0xa97f | 0xd7b0..=0xd7ff
        )
    });
    // Enclosed PUA + 장평/effects already replay as a vector frame; old Hangul does not.
    if text_requires_complex_shaping(&display_text) || (has_paint_effects && has_old_hangul) {
        return Some("scriptTextRequiresShaping");
    }
    None
}

fn text_requires_complex_shaping(text: &str) -> bool {
    text.chars().any(|ch| {
        let code_point = ch as u32;
        let is_old_hangul = matches!(
            code_point,
            0x1100..=0x11ff | 0xa960..=0xa97f | 0xd7b0..=0xd7ff
        );
        // 합성 PUA 기호는 글리프가 아니라 테두리와 안쪽 글자로 replay 한다.
        // Studio nominal replay 와 같은 판정이다(네모 0 U+F02B0 포함).
        if is_old_hangul || super::enclosed_pua(ch).is_some() {
            return false;
        }

        let nominal_glyph_replay_is_safe = matches!(
            code_point,
            0x0000..=0x02ff
                | 0x0370..=0x058f
                | 0x1e00..=0x1fff
                | 0x2000..=0x2fff
                | 0x2e80..=0xd7af
                | 0xe000..=0xf8ff
                | 0xf900..=0xfb06
                | 0xfe10..=0xfe1f
                | 0xfe30..=0xfe6f
                | 0xff00..=0xffef
                // Counting rods and tally marks are independent numeric glyphs.
                | 0x1d360..=0x1d378
                | 0x1d400..=0x1d7ff
                // 독립 SFNT 글리프로 재생하는 두 그림자 원형 기호. M/Cf는 아래에서 보류한다.
                | 0x1f53e..=0x1f53f
                // Wingdings bdash2의 일대일 표시 투영. 결합 문자 가드는 그대로 적용한다.
                | 0x1f8ad
                | 0x20000..=0x323af
        );
        let category_requires_shaping = matches!(
            ch.general_category(),
            GeneralCategory::NonspacingMark
                | GeneralCategory::SpacingMark
                | GeneralCategory::EnclosingMark
                | GeneralCategory::Format
        );
        !nominal_glyph_replay_is_safe || category_requires_shaping
    })
}

fn image_transition_detail(
    image: &ImageNode,
    resolved: Option<&ResolvedImagePayload>,
) -> Option<String> {
    let mut detail = Vec::new();
    let has_replayable_payload = image_has_replayable_payload(image, resolved);
    if let Some(payload) = resolved {
        detail.push(format!(
            "resolved={}",
            resolved_image_kind_detail(payload.kind)
        ));
    }
    if image.external_path.is_some() {
        detail.push("externalImage".to_string());
        if has_replayable_payload {
            detail.push("injectedImageData".to_string());
        } else {
            detail.push("missingImageData".to_string());
        }
    } else if !has_replayable_payload {
        detail.push("missingImageData".to_string());
    }
    if image_payload_bytes(image, resolved)
        .is_some_and(|bytes| !canvaskit_encoded_image_is_replayable(bytes))
    {
        detail.push("unsupportedEncodedImage".to_string());
    }
    if let Some(fill_mode) = image.fill_mode {
        detail.push(format!("fillMode={}", image_fill_mode_detail(fill_mode)));
    }
    if image.crop.is_some() {
        detail.push("crop".to_string());
    }
    let effects_are_baked = resolved.is_some_and(|payload| payload.suppress_effects);
    if !effects_are_baked && !matches!(image.effect, ImageEffect::RealPic) {
        detail.push(format!("effect={}", image_effect_detail(image.effect)));
    }
    if !effects_are_baked && (image.brightness != 0 || image.contrast != 0) {
        detail.push(format!(
            "adjustment=brightness:{},contrast:{}",
            image.brightness, image.contrast
        ));
    }
    if let Some(wrap) = image.text_wrap {
        detail.push(format!("wrap={}", text_wrap_detail(wrap)));
    }
    if image.transform.has_transform() {
        detail.push("transform".to_string());
    }
    if image.header_footer_ref.is_some() {
        detail.push("headerFooterImage".to_string());
    }
    if detail.is_empty() {
        None
    } else {
        Some(detail.join(";"))
    }
}

fn image_can_replay_directly(image: &ImageNode, resolved: Option<&ResolvedImagePayload>) -> bool {
    let has_replayable_payload = image_has_replayable_payload(image, resolved);
    let payload_is_supported =
        image_payload_bytes(image, resolved).is_some_and(canvaskit_encoded_image_is_replayable);
    let effects_are_supported = resolved.is_some_and(|payload| payload.suppress_effects)
        || ((-100..=100).contains(&image.brightness) && (-100..=100).contains(&image.contrast));
    has_replayable_payload && payload_is_supported && effects_are_supported
}

fn image_payload_bytes<'a>(
    image: &'a ImageNode,
    resolved: Option<&'a ResolvedImagePayload>,
) -> Option<&'a [u8]> {
    resolved
        .map(|payload| &payload.data[..])
        .or(image.data.as_deref())
}

// legacy_line_renderer가 만든 정적 꺾은선 차트만 Canvas2D와 같은 영역에 재생한다.
// Studio의 ole-chart.ts와 동일하게 일반 그룹과 외부 자원은 허용하지 않는다.
fn replayable_legacy_line_chart(
    bbox: &crate::renderer::render_tree::BoundingBox,
    fragment: &str,
) -> bool {
    const PREFIX: &str = concat!(
        r#"<g class="hwp-ole-chart hwp-ole-chart-rust-svg" data-rhwp-ole-chart-renderer="rust-svg" "#,
        r#"data-rhwp-ole-chart-schema="rhwp.oleChartIr" data-rhwp-ole-chart-version="1" data-rhwp-bin-data-id=""#,
    );
    if fragment.len() > 4 * 1024 * 1024
        || bbox.width <= 0.0
        || bbox.height <= 0.0
        || ![bbox.x, bbox.y, bbox.width, bbox.height]
            .into_iter()
            .all(f64::is_finite)
    {
        return false;
    }
    let Some((id, rest)) = fragment
        .strip_prefix(PREFIX)
        .and_then(|s| s.split_once(r#"" transform="translate("#))
    else {
        return false;
    };
    let Some((offset, body)) = rest
        .strip_suffix("</g></g>")
        .and_then(|s| s.split_once(r#")"><g data-ole-chart-presentation="legacy-line">"#))
    else {
        return false;
    };
    let decimal = |s: &str| {
        s.strip_prefix('-')
            .unwrap_or(s)
            .split_once('.')
            .is_some_and(|(n, f)| {
                (1..=24).contains(&n.len())
                    && f.len() == 2
                    && n.bytes().chain(f.bytes()).all(|b| b.is_ascii_digit())
            })
    };
    if id.parse::<u32>().is_err()
        || !id.bytes().all(|b| b.is_ascii_digit())
        || !offset
            .split_once(' ')
            .is_some_and(|(x, y)| decimal(x) && decimal(y))
        || !body.contains("<path ")
        || !body.split('<').skip(1).all(|tag| {
            ["rect ", "path ", "text ", "text>", "/text>"]
                .iter()
                .any(|p| tag.starts_with(p))
        })
    {
        return false;
    }
    let svg = crate::renderer::svg_fragment::wrap_svg_fragment(
        fragment,
        bbox.x,
        bbox.y,
        bbox.width,
        bbox.height,
    );
    canvaskit_encoded_image_is_replayable(svg.as_bytes())
}

// shape_layout의 단일 OLE 그림만 web_canvas::render_raw_svg처럼 bbox에 그린다.
// 임의 조각, 서로 다른 href, 변환과 외부 참조는 전환 대상으로 유지한다.
fn replayable_ole_chart(fragment: &str) -> bool {
    use crate::renderer::svg_fragment::decode_base64_data_url;
    if fragment.len() > 12 * 1024 * 1024 {
        return false;
    }
    let Some((geometry, links)) =
        fragment.split_once(r#"" preserveAspectRatio="none" xlink:href=""#)
    else {
        return false;
    };
    let mut parts = geometry.split('"');
    for key in ["<image x=", " y=", " width=", " height="] {
        if parts.next() != Some(key)
            || !parts.next().is_some_and(|value| {
                !value.is_empty()
                    && value.len() <= 32
                    && value
                        .bytes()
                        .all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'-'))
                    && value.parse::<f64>().is_ok()
            })
        {
            return false;
        }
    }
    let Some((url, duplicate)) = links
        .strip_suffix("\"/>")
        .and_then(|s| s.split_once("\" href=\""))
    else {
        return false;
    };
    parts.next().is_none()
        && url == duplicate
        && url.starts_with("data:image/svg+xml;base64,")
        && decode_base64_data_url(url).is_some_and(|(_, bytes)| {
            canvaskit_encoded_image_header(&bytes).is_some_and(|header| {
                header.format == crate::renderer::image_header::CanvasKitEncodedImageFormat::Svg
                    && header.is_within_decode_limits()
            })
        })
}

fn canvaskit_encoded_image_is_replayable(bytes: &[u8]) -> bool {
    if bytes.is_empty()
        || bytes.len().div_ceil(3).saturating_mul(4) > CANVASKIT_MAX_ENCODED_IMAGE_BASE64_BYTES
    {
        return false;
    }
    canvaskit_encoded_image_header(bytes).is_some_and(|header| header.is_within_decode_limits())
}

fn image_has_replayable_payload(
    image: &ImageNode,
    resolved: Option<&ResolvedImagePayload>,
) -> bool {
    resolved.is_some() || image.data.as_ref().is_some_and(|data| !data.is_empty())
}

fn resolved_image_kind_detail(value: ResolvedImageKind) -> &'static str {
    match value {
        ResolvedImageKind::FormatConverted => "formatConverted",
        ResolvedImageKind::SourceWindow => "sourceWindow",
        ResolvedImageKind::OutputDevice => "outputDevice",
        ResolvedImageKind::OutputDeviceWindow => "outputDeviceWindow",
        ResolvedImageKind::BakedWatermark => "bakedWatermark",
    }
}

fn image_effect_detail(value: ImageEffect) -> &'static str {
    match value {
        ImageEffect::RealPic => "realPic",
        ImageEffect::GrayScale => "grayScale",
        ImageEffect::BlackWhite => "blackWhite",
        ImageEffect::Pattern8x8 => "pattern8x8",
    }
}

fn image_fill_mode_detail(value: ImageFillMode) -> &'static str {
    match value {
        ImageFillMode::TileAll => "tileAll",
        ImageFillMode::TileHorzTop => "tileHorzTop",
        ImageFillMode::TileHorzBottom => "tileHorzBottom",
        ImageFillMode::TileVertLeft => "tileVertLeft",
        ImageFillMode::TileVertRight => "tileVertRight",
        ImageFillMode::FitToSize => "fitToSize",
        ImageFillMode::Zoom => "zoom",
        ImageFillMode::Total => "total",
        ImageFillMode::Center => "center",
        ImageFillMode::CenterTop => "centerTop",
        ImageFillMode::CenterBottom => "centerBottom",
        ImageFillMode::LeftCenter => "leftCenter",
        ImageFillMode::LeftTop => "leftTop",
        ImageFillMode::LeftBottom => "leftBottom",
        ImageFillMode::RightCenter => "rightCenter",
        ImageFillMode::RightTop => "rightTop",
        ImageFillMode::RightBottom => "rightBottom",
        ImageFillMode::None => "none",
    }
}

fn text_wrap_detail(value: TextWrap) -> &'static str {
    match value {
        TextWrap::Square => "square",
        TextWrap::Tight => "tight",
        TextWrap::Through => "through",
        TextWrap::TopAndBottom => "topAndBottom",
        TextWrap::BehindText => "behindText",
        TextWrap::InFrontOfText => "inFrontOfText",
    }
}

fn selected_reason_as_str(reason: VariantSelectedReason) -> &'static str {
    reason.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::control::FormType;
    use crate::model::style::ImageFillMode;
    use crate::paint::{GroupKind, LayerNode, ResolvedImageKind, ResolvedImagePayload};
    use crate::renderer::composer::CharOverlapInfo;
    use crate::renderer::composer::{expand_pua_display_text, expand_pua_render_text};
    use crate::renderer::equation::layout::{LayoutBox, LayoutKind};
    use crate::renderer::render_tree::{
        BoundingBox, EllipseNode, EquationNode, FieldMarkerType, FootnoteMarkerNode,
        FormObjectNode, ImageNode, LineNode, PageBackgroundImage, PathNode, PlaceholderNode,
        RawSvgNode, RectangleNode, RenderLayerInfo,
    };
    use crate::renderer::{
        ArrowStyle, GradientFillInfo, LineRenderType, LineStyle, PathCommand, ShapeStyle,
        StrokeDash, TextStyle,
    };
    use image::ImageFormat;
    use std::io::Cursor;

    fn bbox() -> BoundingBox {
        BoundingBox::new(0.0, 0.0, 20.0, 20.0)
    }

    fn tree_with_ops(ops: Vec<PaintOp>) -> PageLayerTree {
        PageLayerTree::new(100.0, 100.0, LayerNode::leaf(bbox(), None, ops))
    }

    fn preflight_page(tree: PageLayerTree) -> CanvasKitPreflightPageBuild {
        CanvasKitPreflightPageBuild::Complete {
            tree: Box::new(tree),
            prelower_work_units: 0,
        }
    }

    fn text_run(text: &str) -> TextRunNode {
        TextRunNode {
            text: text.to_string(),
            style: TextStyle {
                font_family: "Test".to_string(),
                font_size: 12.0,
                shade_color: 0x00FF_FFFF,
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline: 12.0,
            field_marker: FieldMarkerType::None,
            layout_positions: None,
            display_text: None,
        }
    }

    fn fixture_png() -> Vec<u8> {
        include_bytes!("../../assets/logo/logo-32.png").to_vec()
    }

    fn image_node(bin_data_id: u16) -> ImageNode {
        ImageNode::new(bin_data_id, Some(fixture_png()))
    }

    fn page_background(
        image: Option<PageBackgroundImage>,
        gradient: Option<Box<GradientFillInfo>>,
    ) -> PageBackgroundNode {
        PageBackgroundNode {
            background_color: None,
            border_color: None,
            border_width: 0.0,
            gradient,
            image,
        }
    }

    fn equation_node() -> EquationNode {
        EquationNode {
            svg_content: "<text>x</text>".into(),
            layout_box: std::sync::Arc::new(LayoutBox {
                font_size: 12.0,
                x: 0.0,
                y: 0.0,
                width: 8.0,
                height: 12.0,
                baseline: 10.0,
                kind: LayoutKind::Text("x".to_string()),
            }),
            color_str: "#000000".to_string(),
            color: 0x00000000,
            font_size: 12.0,
            script: String::new(),
            section_index: None,
            para_index: None,
            control_index: None,
            cell_index: None,
            cell_para_index: None,
            note_ref: None,
        }
    }

    #[test]
    fn default_mode_reports_simple_image_as_direct() {
        let tree = tree_with_ops(vec![PaintOp::image(bbox(), image_node(1), None)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.summary.direct_items, 1);
        assert_eq!(plan.summary.direct_required_items, 0);
        assert_eq!(plan.summary.compat_overlay_items, 0);
        assert_eq!(plan.summary.hidden_overlay_violations, 0);
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            plan.items[0].reason,
            CanvasKitReplayReason::DirectReplaySupported
        );
        assert!(!plan.items[0].compat_overlay_allowed);
    }

    #[test]
    fn compat_mode_reports_simple_image_as_direct() {
        let tree = tree_with_ops(vec![PaintOp::image(bbox(), image_node(1), None)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Compat);

        assert!(!plan.hidden_canvas2d_overlay_allowed);
        assert!(plan.direct_replay_required);
        assert_eq!(plan.summary.direct_items, 1);
        assert_eq!(plan.summary.direct_required_items, 0);
        assert_eq!(plan.summary.compat_overlay_items, 0);
        assert_eq!(plan.summary.hidden_overlay_violations, 0);
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            plan.items[0].reason,
            CanvasKitReplayReason::DirectReplaySupported
        );
        assert!(!plan.items[0].compat_overlay_allowed);
    }

    #[test]
    fn cache_hints_are_non_visual_and_do_not_block_direct_replay() {
        let tree = PageLayerTree::new(
            100.0,
            100.0,
            LayerNode::group(
                bbox(),
                None,
                vec![LayerNode::leaf(
                    bbox(),
                    None,
                    vec![PaintOp::text_run(bbox(), text_run("A"))],
                )],
                CacheHint::StaticSubtree,
                GroupKind::Generic,
            ),
        );

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.summary.direct_items, 2);
        assert_eq!(plan.summary.hidden_overlay_violations, 0);
        assert_eq!(plan.items[0].op_type, "cacheHint");
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("ignored:StaticSubtree")
        );
    }

    #[test]
    fn stroke_dash_vectors_pass_browser_preflight() {
        let mut rect_style = ShapeStyle::default();
        rect_style.stroke_color = Some(0x0000_0000);
        rect_style.stroke_width = 1.0;
        rect_style.stroke_dash = StrokeDash::Dash;
        let rect = RectangleNode::new(0.0, rect_style, None);

        let mut line_style = crate::renderer::LineStyle::default();
        line_style.dash = StrokeDash::DashDotDot;
        let line = LineNode::new(0.0, 0.0, 20.0, 20.0, line_style);
        let mut path = PathNode::new(
            vec![
                PathCommand::MoveTo(0.0, 0.0),
                PathCommand::LineTo(20.0, 20.0),
            ],
            ShapeStyle::default(),
            None,
        );
        let mut path_line_style = crate::renderer::LineStyle::default();
        path_line_style.dash = StrokeDash::DashDot;
        path.line_style = Some(path_line_style);
        let tree = tree_with_ops(vec![
            PaintOp::rectangle(bbox(), rect),
            PaintOp::line(bbox(), line),
            PaintOp::path(bbox(), path),
        ]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.summary.direct_items, 3);
        assert_eq!(plan.summary.direct_required_items, 0);
        assert_eq!(plan.summary.hidden_overlay_violations, 0);
    }

    #[test]
    fn vector_style_arrows_shadows_patterns_and_compound_lines_are_direct() {
        let rect_style = ShapeStyle {
            pattern: Some(crate::renderer::PatternFillInfo {
                pattern_type: 4,
                tile_size: 7.68,
                pattern_color: 0x0000_00ff,
                background_color: 0x00ff_ffff,
            }),
            shadow: Some(crate::renderer::ShadowStyle {
                shadow_type: 1,
                color: 0x0000_0000,
                offset_x: 1.0,
                offset_y: 1.0,
                alpha: 80,
            }),
            ..Default::default()
        };
        let rect = RectangleNode::new(0.0, rect_style, None);

        let mut line_style = crate::renderer::LineStyle::default();
        line_style.end_arrow = ArrowStyle::Arrow;
        line_style.line_type = LineRenderType::ThinThickThinTriple;
        line_style.shadow = Some(crate::renderer::ShadowStyle {
            shadow_type: 2,
            color: 0x0000_0000,
            offset_x: 2.0,
            offset_y: 2.0,
            alpha: 40,
        });
        let line = LineNode::new(0.0, 0.0, 20.0, 20.0, line_style);
        let tree = tree_with_ops(vec![
            PaintOp::rectangle(bbox(), rect),
            PaintOp::line(bbox(), line),
        ]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.summary.direct_items, 2);
        assert_eq!(plan.summary.direct_required_items, 0);
        assert_eq!(plan.summary.hidden_overlay_violations, 0);
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.items[1].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.items[0].detail, None);
        assert_eq!(plan.items[1].detail, None);
    }

    #[test]
    fn unselected_text_sidecars_do_not_make_a_direct_outline_ineligible() {
        let mut selected = BTreeMap::new();
        selected.insert(
            "text-0".to_string(),
            SelectedTextVariant {
                variant_id: "outline".to_string(),
                variant_kind: TextVariantKind::GlyphOutline,
                fallback_required: false,
            },
        );
        let builder = CanvasKitReplayPlanBuilder::new(
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            selected,
        );

        let outline = builder.text_variant_item(
            "outline".to_string(),
            "glyphOutline",
            "text-0",
            "outline",
            TextVariantKind::GlyphOutline,
        );
        let glyph_run = builder.text_variant_item(
            "run".to_string(),
            "glyphRun",
            "text-0",
            "run",
            TextVariantKind::GlyphRun,
        );

        assert_eq!(outline.status, CanvasKitReplayStatus::DirectRequired);
        assert_eq!(glyph_run.status, CanvasKitReplayStatus::Direct);
        assert_eq!(glyph_run.detail.as_deref(), Some("unselectedVariant=run"));
    }

    #[test]
    fn image_replay_plan_reports_direct_geometry_payload() {
        let mut image = image_node(1);
        image.fill_mode = Some(ImageFillMode::Center);
        image.crop = Some((10, 20, 90, 80));
        image.transform.rotation = 15.0;

        let tree = tree_with_ops(vec![PaintOp::image(bbox(), image, None)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("fillMode=center;crop;transform")
        );
    }

    #[test]
    fn image_replay_plan_reports_direct_image_effects() {
        let mut image = image_node(1);
        image.effect = ImageEffect::GrayScale;
        image.brightness = 10;
        image.contrast = -20;

        let tree = tree_with_ops(vec![PaintOp::image(bbox(), image, None)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("effect=grayScale;adjustment=brightness:10,contrast:-20")
        );
    }

    #[test]
    fn image_replay_plan_treats_baked_watermark_payload_as_direct() {
        let mut image = image_node(1);
        image.effect = ImageEffect::GrayScale;
        image.brightness = 70;
        image.contrast = -50;

        let tree = tree_with_ops(vec![PaintOp::image(
            bbox(),
            image,
            Some(ResolvedImagePayload {
                data: fixture_png(),
                mime: "image/png",
                kind: ResolvedImageKind::BakedWatermark,
                suppress_effects: true,
            }),
        )]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("resolved=bakedWatermark")
        );
    }

    #[test]
    fn replay_plan_items_expose_paint_replay_planes() {
        let mut behind = image_node(1);
        behind.text_wrap = Some(TextWrap::BehindText);
        let mut front = image_node(2);
        front.text_wrap = Some(TextWrap::InFrontOfText);

        let tree = tree_with_ops(vec![
            PaintOp::page_background(bbox(), page_background(None, None)),
            PaintOp::image(bbox(), behind, None),
            PaintOp::text_run(bbox(), text_run("A")),
            PaintOp::image(bbox(), front, None),
        ]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(
            plan.items
                .iter()
                .map(|item| item.replay_plane)
                .collect::<Vec<_>>(),
            vec![
                Some(PaintReplayPlane::Background),
                Some(PaintReplayPlane::BehindText),
                Some(PaintReplayPlane::Flow),
                Some(PaintReplayPlane::InFrontOfText),
            ]
        );
    }

    #[test]
    fn replay_plan_uses_layer_metadata_for_non_image_ops() {
        let layered_rect = LayerNode::leaf(
            bbox(),
            None,
            vec![PaintOp::rectangle(
                bbox(),
                RectangleNode::new(0.0, ShapeStyle::default(), None),
            )],
        )
        .with_layer(Some(RenderLayerInfo::new(Some(TextWrap::BehindText), 1, 1)));
        let flow_text =
            LayerNode::leaf(bbox(), None, vec![PaintOp::text_run(bbox(), text_run("A"))]);
        let tree = PageLayerTree::new(
            100.0,
            100.0,
            LayerNode::group(
                bbox(),
                None,
                vec![flow_text, layered_rect],
                CacheHint::None,
                GroupKind::Generic,
            ),
        );

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(
            plan.items
                .iter()
                .map(|item| item.replay_plane)
                .collect::<Vec<_>>(),
            vec![
                Some(PaintReplayPlane::Flow),
                Some(PaintReplayPlane::BehindText)
            ]
        );
    }

    #[test]
    fn image_replay_plan_reports_external_path_with_embedded_data() {
        let mut image = image_node(1);
        image.external_path = Some("linked-image.png".to_string());

        let tree = tree_with_ops(vec![PaintOp::image(bbox(), image, None)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("externalImage;injectedImageData")
        );
    }

    #[test]
    fn image_preflight_rejects_payloads_the_browser_decoder_will_reject() {
        let mut tiff = Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(1, 1)
            .write_to(&mut tiff, ImageFormat::Tiff)
            .expect("encode TIFF fixture");

        for bytes in [vec![1, 2, 3], tiff.into_inner()] {
            let tree = tree_with_ops(vec![PaintOp::image(
                bbox(),
                ImageNode::new(1, Some(bytes)),
                None,
            )]);

            let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

            assert_eq!(plan.items[0].status, CanvasKitReplayStatus::DirectRequired);
            assert_eq!(
                plan.items[0].detail.as_deref(),
                Some("unsupportedEncodedImage")
            );

            let preflight = analyze_canvaskit_document_preflight_with_limits(
                1,
                CanvasKitReplayMode::Default,
                RenderProfile::Screen,
                CanvasKitDocumentPreflightLimits {
                    max_pages: 1,
                    max_work_units: 16,
                    max_blockers: 4,
                    max_required_font_families: 1,
                },
                move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
            );

            assert_eq!(
                preflight.status,
                CanvasKitDocumentPreflightStatus::Ineligible
            );
            assert!(!preflight.eligible);
            assert!(preflight.complete);
            assert_eq!(preflight.summary.direct_required_items, 1);
            assert_eq!(
                preflight.blockers[0].code,
                CanvasKitDocumentPreflightBlockerCode::HiddenCanvas2dOverlayRequired
            );
            assert_eq!(preflight.blockers[0].op_type, Some("image"));
        }
    }

    #[test]
    fn image_replay_plan_reports_external_path_without_payload_as_missing() {
        let mut image = ImageNode::new(1, None);
        image.external_path = Some("linked-image.png".to_string());

        let tree = tree_with_ops(vec![PaintOp::image(bbox(), image, None)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::DirectRequired);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("externalImage;missingImageData")
        );
    }

    #[test]
    fn page_background_image_and_gradient_are_policy_visible() {
        let image_background = page_background(
            Some(PageBackgroundImage {
                data: vec![1, 2, 3],
                fill_mode: ImageFillMode::FitToSize,
                brightness: 0,
                contrast: 0,
                effect: crate::model::image::ImageEffect::RealPic,
            }),
            None,
        );
        let gradient_background = page_background(
            None,
            Some(Box::new(GradientFillInfo {
                gradient_type: 1,
                angle: 0,
                center_x: 50,
                center_y: 50,
                colors: vec![0x0000_0000, 0x00FF_FFFF],
                positions: vec![0.0, 1.0],
            })),
        );
        let tree = tree_with_ops(vec![
            PaintOp::page_background(bbox(), image_background),
            PaintOp::page_background(bbox(), gradient_background),
        ]);

        let default_plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(default_plan.summary.direct_required_items, 1);
        assert_eq!(
            default_plan.items[0].feature,
            CanvasKitReplayFeature::RasterImage
        );
        assert_eq!(default_plan.items[0].detail.as_deref(), Some("imageFill"));
        assert_eq!(
            default_plan.items[1].feature,
            CanvasKitReplayFeature::PageBackground
        );
        assert_eq!(
            default_plan.items[1].detail.as_deref(),
            Some("gradientFill")
        );

        let compat_plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Compat);
        assert!(!compat_plan.hidden_canvas2d_overlay_allowed);
        assert!(compat_plan.direct_replay_required);
        assert_eq!(compat_plan.summary.direct_required_items, 1);
        assert_eq!(compat_plan.summary.compat_overlay_items, 0);
    }

    #[test]
    fn equation_layout_is_direct_while_raw_svg_remains_a_replay_gap() {
        let tree = tree_with_ops(vec![
            PaintOp::equation(bbox(), equation_node()),
            PaintOp::raw_svg(
                bbox(),
                RawSvgNode::new("<g><path d=\"M0 0H1\"/></g>".to_string()),
            ),
        ]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.summary.direct_items, 1);
        assert_eq!(plan.summary.direct_required_items, 1);
        assert_eq!(plan.items[0].op_type, "equation");
        assert_eq!(plan.items[0].feature, CanvasKitReplayFeature::Equation);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("boundedSemanticLayout")
        );
        assert_eq!(plan.items[1].op_type, "rawSvg");
        assert_eq!(
            plan.items[1].feature,
            CanvasKitReplayFeature::RawSvgFragment
        );
        assert_eq!(
            plan.items[1].detail.as_deref(),
            Some("unsupportedDirectReplay")
        );
    }

    #[test]
    fn unsupported_equation_styles_are_not_reported_as_direct() {
        let mut equation = equation_node();
        std::sync::Arc::make_mut(&mut equation.layout_box).kind = LayoutKind::FontStyle {
            style: FontStyleKind::Blackboard,
            body: Box::new(LayoutBox {
                font_size: 12.0,
                x: 0.0,
                y: 0.0,
                width: 8.0,
                height: 12.0,
                baseline: 10.0,
                kind: LayoutKind::Text("x".to_string()),
            }),
        };
        let tree = tree_with_ops(vec![PaintOp::equation(bbox(), equation)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.summary.direct_items, 0);
        assert_eq!(plan.summary.direct_required_items, 1);
        assert_eq!(plan.summary.hidden_overlay_violations, 1);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("unsupportedSemanticLayout")
        );
    }

    #[test]
    fn root_text_rotation_vertical_layout_and_script_metrics_are_direct() {
        let mut rotated = text_run("A");
        rotated.rotation = 15.0;
        let mut vertical = text_run("A");
        vertical.is_vertical = true;
        let mut superscript = text_run("A");
        superscript.style.superscript = true;
        let mut subscript = text_run("A");
        subscript.style.subscript = true;
        let tree = tree_with_ops(vec![
            PaintOp::text_run(bbox(), text_run("A")),
            PaintOp::text_run(bbox(), rotated),
            PaintOp::text_run(bbox(), vertical),
            PaintOp::text_run(bbox(), superscript),
            PaintOp::text_run(bbox(), subscript),
        ]);

        let default_plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(default_plan.summary.direct_items, 5);
        assert_eq!(default_plan.summary.direct_required_items, 0);
        assert!(default_plan
            .items
            .iter()
            .all(|item| item.status == CanvasKitReplayStatus::Direct));

        let compat_plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Compat);
        assert_eq!(compat_plan.summary.direct_items, 5);
        assert_eq!(compat_plan.summary.direct_required_items, 0);
        assert_eq!(compat_plan.summary.compat_overlay_items, 0);
        assert!(compat_plan
            .items
            .iter()
            .all(|item| item.status == CanvasKitReplayStatus::Direct));
    }

    #[test]
    fn nonvisual_control_metadata_and_opaque_white_shade_keep_text_direct() {
        let mut run = text_run("A");
        run.is_para_end = true;
        run.is_line_break_end = true;
        run.field_marker = FieldMarkerType::FieldBegin;
        run.style.shade_color = 0xFFFF_FFFF;
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), run.clone())]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.summary.hidden_overlay_violations, 0);

        let mark_tree = tree_with_ops(vec![PaintOp::text_control_mark(bbox(), run)]);
        let mark_plan = analyze_canvaskit_replay_plan(&mark_tree, CanvasKitReplayMode::Default);
        assert_eq!(mark_plan.items[0].op_type, "textControlMark");
        assert_eq!(mark_plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(mark_plan.summary.hidden_overlay_violations, 0);

        // [표]/[그림] 조판부호는 일반 TextRun 이므로 showControlCodes 만으로 폴백하지 않는다.
        for (index, text) in ["[표]", "[그림]"].into_iter().enumerate() {
            let mut marker = text_run(text);
            marker.field_marker = FieldMarkerType::ShapeMarker(index);
            marker.style.color = 0x0000FF;
            let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), marker)]);
            let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
            assert_eq!(
                plan.items[0].status,
                CanvasKitReplayStatus::Direct,
                "text={text}"
            );
            assert_eq!(plan.items[0].detail, None, "text={text}");
        }
    }

    #[test]
    fn external_text_special_visuals_are_direct_replay_items() {
        let mut superscript = text_run("AB");
        superscript.style.superscript = true;
        superscript.char_overlap = Some(CharOverlapInfo {
            border_type: 1,
            inner_char_size: 100,
            composition: None,
            empty_ink: false,
        });
        superscript
            .style
            .tab_leaders
            .push(crate::renderer::TabLeaderInfo {
                start_x: 4.0,
                end_x: 20.0,
                fill_type: 3,
            });
        superscript.style.underline = crate::model::style::UnderlineType::Bottom;
        let tree = tree_with_ops(vec![
            PaintOp::text_run(bbox(), superscript.clone()),
            PaintOp::char_overlap(bbox(), superscript.clone()),
            PaintOp::tab_leader(bbox(), superscript.clone()),
            PaintOp::text_decoration(bbox(), superscript, TextDecorationKind::Underline),
        ]);

        for mode in [CanvasKitReplayMode::Default, CanvasKitReplayMode::Compat] {
            let plan = analyze_canvaskit_replay_plan(&tree, mode);
            assert_eq!(plan.summary.direct_items, 4);
            assert_eq!(plan.summary.direct_required_items, 0);
            assert!(plan
                .items
                .iter()
                .all(|item| item.status == CanvasKitReplayStatus::Direct));
        }

        // 세로 tab-leader/decoration 은 이미 위치 기반 벡터이므로 verticalText 로 폴백하지 않는다.
        let mut vertical = text_run("AB");
        vertical.is_vertical = true;
        vertical
            .style
            .tab_leaders
            .push(crate::renderer::TabLeaderInfo {
                start_x: 4.0,
                end_x: 20.0,
                fill_type: 3,
            });
        vertical.style.underline = crate::model::style::UnderlineType::Bottom;
        let vertical_tree = tree_with_ops(vec![
            PaintOp::tab_leader(bbox(), vertical.clone()),
            PaintOp::text_decoration(bbox(), vertical, TextDecorationKind::Underline),
        ]);
        let vertical_plan =
            analyze_canvaskit_replay_plan(&vertical_tree, CanvasKitReplayMode::Default);
        assert_eq!(vertical_plan.summary.direct_items, 2);
        assert_eq!(vertical_plan.summary.direct_required_items, 0);
        assert!(vertical_plan
            .items
            .iter()
            .all(|item| item.status == CanvasKitReplayStatus::Direct && item.detail.is_none()));

        // 회전 char-overlap 마커는 이미 위치 기반 벡터이므로 rotatedText 로 폴백하지 않는다.
        let mut rotated = text_run("AB");
        rotated.rotation = 15.0;
        rotated.char_overlap = Some(CharOverlapInfo {
            border_type: 1,
            inner_char_size: 100,
            composition: None,
            empty_ink: false,
        });
        let rotated_tree = tree_with_ops(vec![PaintOp::char_overlap(bbox(), rotated)]);
        let rotated_plan =
            analyze_canvaskit_replay_plan(&rotated_tree, CanvasKitReplayMode::Default);
        assert_eq!(rotated_plan.summary.direct_items, 1);
        assert_eq!(rotated_plan.summary.direct_required_items, 0);
        assert!(rotated_plan
            .items
            .iter()
            .all(|item| { item.status == CanvasKitReplayStatus::Direct && item.detail.is_none() }));
    }

    #[test]
    fn malformed_and_vertical_special_visuals_fail_closed_while_rotation_is_direct() {
        let mut invalid_overlap = text_run("A");
        invalid_overlap.char_overlap = Some(CharOverlapInfo {
            border_type: 14,
            inner_char_size: 100,
            composition: None,
            empty_ink: false,
        });
        let mut invalid_leader = text_run("A");
        invalid_leader
            .style
            .tab_leaders
            .push(crate::renderer::TabLeaderInfo {
                start_x: 20.0,
                end_x: 4.0,
                fill_type: 12,
            });
        let mut vertical_mark = text_run("A");
        vertical_mark.is_vertical = true;
        let mut rotated = text_run("A");
        rotated.rotation = 15.0;
        rotated
            .style
            .tab_leaders
            .push(crate::renderer::TabLeaderInfo {
                start_x: 1.0,
                end_x: 8.0,
                fill_type: 1,
            });
        let tree = tree_with_ops(vec![
            PaintOp::char_overlap(bbox(), invalid_overlap),
            PaintOp::tab_leader(bbox(), invalid_leader),
            PaintOp::text_control_mark(bbox(), vertical_mark),
            PaintOp::text_control_mark(bbox(), rotated.clone()),
            PaintOp::tab_leader(bbox(), rotated.clone()),
            PaintOp::text_decoration(bbox(), rotated, TextDecorationKind::Underline),
        ]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.summary.direct_required_items, 3);
        assert_eq!(plan.items[0].detail.as_deref(), Some("invalidCharOverlap"));
        assert_eq!(plan.items[1].detail.as_deref(), Some("invalidTabLeader"));
        assert_eq!(plan.items[2].detail.as_deref(), Some("verticalText"));
        for item in &plan.items[3..] {
            assert_eq!(item.status, CanvasKitReplayStatus::Direct);
            assert_eq!(item.detail, None);
        }
    }

    #[test]
    fn text_special_visual_work_and_item_counts_are_bounded() {
        let mut marks =
            text_run(&" ".repeat(crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN + 1));
        marks.display_text = Some("A".to_string());
        let tree = tree_with_ops(vec![PaintOp::text_control_mark(bbox(), marks)]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.summary.direct_required_items, 1);
        assert_eq!(
            plan.items[0].detail.as_deref(),
            Some("visualItemLimitExceeded")
        );
        assert_eq!(
            count_layer_tree_work_units(&tree, 100),
            CanvasKitBoundedWorkCount::Exceeded
        );

        let mut decoration = text_run("\u{0017}");
        decoration.display_text =
            Some("A".repeat(crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN + 1));
        let decoration_tree = tree_with_ops(vec![PaintOp::text_decoration(
            bbox(),
            decoration,
            TextDecorationKind::Underline,
        )]);
        let decoration_plan =
            analyze_canvaskit_replay_plan(&decoration_tree, CanvasKitReplayMode::Default);
        assert_eq!(decoration_plan.summary.direct_required_items, 1);
        assert_eq!(
            decoration_plan.items[0].detail.as_deref(),
            Some("visualItemLimitExceeded")
        );
        assert_eq!(
            count_layer_tree_work_units(&decoration_tree, 100),
            CanvasKitBoundedWorkCount::Exceeded
        );

        // Hanyang PUA 옛한글 한 글자는 자모 셋으로 펼쳐진다(1→3 표시 투영).
        let pua_source =
            "\u{E0BC}".repeat(crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN / 3 + 1);
        assert!(pua_source.chars().count() <= crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN);
        assert!(
            expand_pua_render_text(&pua_source).chars().count()
                > crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN
        );
        let mut leader = text_run(&pua_source);
        leader
            .style
            .tab_leaders
            .push(crate::renderer::TabLeaderInfo {
                start_x: 1.0,
                end_x: 8.0,
                fill_type: 1,
            });
        let leader_tree = tree_with_ops(vec![PaintOp::tab_leader(bbox(), leader)]);
        let leader_plan = analyze_canvaskit_replay_plan(&leader_tree, CanvasKitReplayMode::Default);
        assert_eq!(
            leader_plan.items[0].detail.as_deref(),
            Some("visualItemLimitExceeded")
        );
        assert_eq!(
            count_layer_tree_work_units(
                &leader_tree,
                crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN as u32
            ),
            CanvasKitBoundedWorkCount::Exceeded
        );

        let mut malformed = text_run("A");
        malformed.baseline = f64::NAN;
        let malformed_tree = tree_with_ops(vec![PaintOp::text_control_mark(bbox(), malformed)]);
        let malformed_plan =
            analyze_canvaskit_replay_plan(&malformed_tree, CanvasKitReplayMode::Default);
        assert_eq!(
            malformed_plan.items[0].detail.as_deref(),
            Some("invalidGeometry")
        );

        let text_tree = tree_with_ops(vec![PaintOp::text_run(bbox(), text_run(&"A".repeat(101)))]);
        assert_eq!(
            count_layer_tree_work_units(&text_tree, 100),
            CanvasKitBoundedWorkCount::Exceeded
        );

        let projected_text =
            "\u{E0BC}".repeat(CANVASKIT_DOCUMENT_PREFLIGHT_MAX_WORK_UNITS as usize / 3 + 1);
        assert!(
            projected_text.chars().count() < CANVASKIT_DOCUMENT_PREFLIGHT_MAX_WORK_UNITS as usize
        );
        assert!(
            expand_pua_render_text(&projected_text).chars().count()
                > CANVASKIT_DOCUMENT_PREFLIGHT_MAX_WORK_UNITS as usize
        );
        let projected_tree =
            tree_with_ops(vec![PaintOp::text_run(bbox(), text_run(&projected_text))]);
        assert_eq!(
            count_layer_tree_work_units(
                &projected_tree,
                CANVASKIT_DOCUMENT_PREFLIGHT_MAX_WORK_UNITS
            ),
            CanvasKitBoundedWorkCount::Exceeded
        );
    }

    #[test]
    fn shaped_script_text_fails_closed_without_positioned_cluster_authority() {
        for text in ["가", "\u{F012B}", "\u{1f53e}", "\u{1f53f}"] {
            let mut superscript = text_run(text);
            superscript.style.superscript = true;
            let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), superscript)]);

            for mode in [CanvasKitReplayMode::Default, CanvasKitReplayMode::Compat] {
                let plan = analyze_canvaskit_replay_plan(&tree, mode);
                assert_eq!(plan.summary.direct_required_items, 0, "text={text:?}");
                assert_eq!(
                    plan.items[0].status,
                    CanvasKitReplayStatus::Direct,
                    "text={text:?}"
                );
                assert_eq!(plan.items[0].detail, None, "text={text:?}");
            }
        }

        let mut substituted = text_run("\u{0017}");
        substituted.display_text = Some("가".to_string());
        substituted.style.superscript = true;
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), substituted)]);
        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.items[0].detail, None);

        for text in [
            "e\u{0301}",
            "\u{1f53e}\u{fe0f}",
            "\u{1f53e}\u{200d}\u{1f53f}",
            "к\u{0483}",
            "漢\u{302a}",
            "か\u{3099}",
            "a\u{200f}b",
            "a\u{2067}b",
            "\u{00ad}",
            "سلام",
            "ສະບາຍດີ",
            "བོད",
            "မြန်မာ",
        ] {
            let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), text_run(text))]);
            let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
            assert_eq!(plan.items[0].status, CanvasKitReplayStatus::DirectRequired);
            assert_eq!(
                plan.items[0].detail.as_deref(),
                Some("scriptTextRequiresShaping"),
                "text={text:?}"
            );
        }

        {
            let text = "\u{1112}\u{119e}\u{11ab}";
            let mut effected = text_run(text);
            effected.style.shadow_type = 1;
            let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), effected)]);
            let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
            assert_eq!(plan.items[0].status, CanvasKitReplayStatus::DirectRequired);
            assert_eq!(
                plan.items[0].detail.as_deref(),
                Some("scriptTextRequiresShaping"),
                "text={text:?}"
            );
        }

        let mut boxed_pua_ratio = text_run("\u{f02b1}");
        boxed_pua_ratio.style.shadow_type = 1;
        boxed_pua_ratio.style.ratio = 0.8;
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), boxed_pua_ratio)]);
        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.items[0].detail, None);

        let mut positioned_effect = text_run("가");
        positioned_effect.style.superscript = true;
        positioned_effect.style.shadow_type = 1;
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), positioned_effect)]);
        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.items[0].detail, None);

        let mut no_shade_sentinel = text_run("\u{1112}\u{119e}\u{11ab}");
        no_shade_sentinel.style.shade_color = 0;
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), no_shade_sentinel)]);
        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.items[0].detail, None);
    }

    #[test]
    fn horizontal_text_effects_and_ratio_are_direct() {
        let mut effect = text_run("한글");
        effect.style.ratio = 0.8;
        effect.style.outline_type = 1;
        effect.style.shadow_type = 1;
        effect.style.shadow_offset_x = 1.5;
        effect.style.shadow_offset_y = 2.0;
        effect.style.shade_color = 0xffeedd;
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), effect)]);
        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(plan.items[0].detail, None);

        let mut malformed = text_run("A");
        malformed.style.ratio = 0.0;
        let malformed_tree = tree_with_ops(vec![PaintOp::text_run(bbox(), malformed)]);
        let malformed_plan =
            analyze_canvaskit_replay_plan(&malformed_tree, CanvasKitReplayMode::Default);
        assert_eq!(
            malformed_plan.items[0].detail.as_deref(),
            Some("invalidGeometry")
        );
    }

    #[test]
    fn text_run_op_type_matches_layer_tree_schema_name() {
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), text_run("A"))]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(plan.items[0].op_type, "textRun");
    }

    #[test]
    fn static_canvaskit_runtime_ops_are_reported_as_direct() {
        let tree = tree_with_ops(vec![PaintOp::footnote_marker(
            bbox(),
            FootnoteMarkerNode {
                source_run: None,
                number: 1,
                text: "1)".to_string(),
                base_font_size: 12.0,
                baseline: 7.0,
                font_family: "Test".to_string(),
                color: 0x0000_0000,
                section_index: 0,
                para_index: 0,
                control_index: 0,
            },
        )]);

        let default_plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        assert_eq!(
            default_plan.items[0].feature,
            CanvasKitReplayFeature::TextSpecialVisual
        );
        assert_eq!(default_plan.items[0].status, CanvasKitReplayStatus::Direct);
        assert_eq!(
            default_plan.items[0].detail.as_deref(),
            Some("footnoteMarker")
        );

        let compat_plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Compat);
        assert_eq!(compat_plan.items[0].status, CanvasKitReplayStatus::Direct);
    }

    #[test]
    fn form_and_placeholder_match_studio_direct_runtime_branches() {
        let form = FormObjectNode {
            form_type: FormType::CheckBox,
            caption: "Agree".to_string(),
            text: String::new(),
            display_text: None,
            appearance: Default::default(),
            fore_color: "#111111".to_string(),
            back_color: "#ffffff".to_string(),
            value: 1,
            enabled: true,
            section_index: 0,
            para_index: 0,
            control_index: 0,
            name: "check1".to_string(),
            cell_location: None,
        };
        let placeholder = PlaceholderNode::new(0x00FF_FFFF, 0x0000_0000, "OLE".to_string());
        let tree = tree_with_ops(vec![
            PaintOp::form_object(bbox(), form),
            PaintOp::placeholder(bbox(), placeholder),
        ]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);

        assert_eq!(
            plan.items
                .iter()
                .map(|item| item.status)
                .collect::<Vec<_>>(),
            vec![CanvasKitReplayStatus::Direct, CanvasKitReplayStatus::Direct]
        );
        assert_eq!(
            plan.items
                .iter()
                .map(|item| item.detail.as_deref())
                .collect::<Vec<_>>(),
            vec![Some("basicStaticReplay"), Some("basicStaticReplay")]
        );
    }

    #[test]
    fn missing_picture_policy_tracks_editor_and_print_equivalent_profiles() {
        let op = PaintOp::placeholder(
            bbox(),
            PlaceholderNode::missing_picture(None, None, None, None),
        );
        let screen = analyze_canvaskit_replay_plan(
            &tree_with_ops(vec![op.clone()]),
            CanvasKitReplayMode::Default,
        );
        let print_tree = PageLayerTree::with_profile(
            100.0,
            100.0,
            LayerNode::leaf(bbox(), None, vec![op]),
            RenderProfile::Print,
        );
        let print = analyze_canvaskit_replay_plan(&print_tree, CanvasKitReplayMode::Default);

        assert_eq!(
            screen.items[0].detail.as_deref(),
            Some("missingPictureEditorVisual")
        );
        assert_eq!(
            print.items[0].detail.as_deref(),
            Some("missingPictureSuppressedPrintEquivalent")
        );
    }

    #[test]
    fn document_preflight_marks_direct_only_tree_eligible() {
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), text_run("A"))]);
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 16,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(preflight.status, CanvasKitDocumentPreflightStatus::Eligible);
        assert!(preflight.eligible);
        assert!(preflight.complete);
        assert_eq!(preflight.scanned_pages, 1);
        assert_eq!(preflight.scanned_work_units, 3);
        assert_eq!(preflight.summary.direct_items, 1);
        assert!(preflight.blockers.is_empty());
        assert_eq!(preflight.required_font_families, ["Test"]);
        assert!(preflight.capability_digest.starts_with("blake3:"));
    }

    #[test]
    fn document_preflight_uses_primary_face_when_style_carries_document_substitute() {
        let mut run = text_run("A");
        run.style.font_family = "정부상징 부처명_16040911,한컴바탕".to_string();
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), run)]);
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 16,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(
            preflight.required_font_families,
            ["정부상징 부처명_16040911"]
        );
    }

    #[test]
    fn document_preflight_requires_old_hangul_shaping_font_for_pua_projection() {
        let mut run = text_run("\u{0017}");
        run.display_text = Some("\u{F53A}".to_string());
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), run)]);
        let fonts = collect_page_font_families(&tree);
        assert!(fonts.required_font_families_complete);
        assert_eq!(
            fonts
                .required_font_families
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            [OLD_HANGUL_FONT_FAMILY, "Test"]
        );
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 16,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(preflight.status, CanvasKitDocumentPreflightStatus::Eligible);
        assert_eq!(
            preflight.required_font_families,
            [OLD_HANGUL_FONT_FAMILY, "Test"]
        );
    }

    #[test]
    fn prelower_estimate_bounds_text_expansion_before_layer_allocation() {
        let mut tree = PageRenderTree::new(0, 100.0, 100.0);
        tree.root
            .children
            .push(crate::renderer::render_tree::RenderNode::new(
                1,
                RenderNodeType::TextRun(text_run("A")),
                bbox(),
            ));

        assert_eq!(
            estimate_canvaskit_page_lowering_work(&tree, 12),
            CanvasKitBoundedWorkCount::Complete(12)
        );
        assert_eq!(
            estimate_canvaskit_page_lowering_work(&tree, 11),
            CanvasKitBoundedWorkCount::Exceeded
        );
    }

    #[test]
    fn prelower_estimate_counts_display_text_alongside_the_source_marker() {
        let mut run = text_run("\u{0017}");
        run.display_text =
            Some("A".repeat(CANVASKIT_DOCUMENT_PREFLIGHT_WORK_UNIT_BYTES.saturating_add(1)));
        let mut tree = PageRenderTree::new(0, 100.0, 100.0);
        tree.root
            .children
            .push(crate::renderer::render_tree::RenderNode::new(
                1,
                RenderNodeType::TextRun(run),
                bbox(),
            ));

        assert_eq!(
            estimate_canvaskit_page_lowering_work(&tree, 12),
            CanvasKitBoundedWorkCount::Exceeded
        );
    }

    #[test]
    fn prelower_estimate_rejects_oversized_text_like_payloads() {
        let mut tree = PageRenderTree::new(0, 100.0, 100.0);
        tree.root
            .children
            .push(crate::renderer::render_tree::RenderNode::new(
                1,
                RenderNodeType::RawSvg(RawSvgNode::new(
                    "x".repeat(CANVASKIT_DOCUMENT_PREFLIGHT_MAX_TEXT_BYTES + 1),
                )),
                bbox(),
            ));

        assert_eq!(
            estimate_canvaskit_page_lowering_work(&tree, 50_000),
            CanvasKitBoundedWorkCount::Exceeded
        );
    }

    #[test]
    fn document_preflight_marks_raw_svg_transition_ineligible() {
        let tree = tree_with_ops(vec![PaintOp::raw_svg(
            bbox(),
            RawSvgNode::new("<path d=\"M0 0H1\"/>".to_string()),
        )]);
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 16,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(
            preflight.status,
            CanvasKitDocumentPreflightStatus::Ineligible
        );
        assert!(!preflight.eligible);
        assert!(preflight.complete);
        assert_eq!(preflight.summary.hidden_overlay_violations, 1);
        assert_eq!(preflight.blockers.len(), 1);
        assert_eq!(
            preflight.blockers[0].code,
            CanvasKitDocumentPreflightBlockerCode::HiddenCanvas2dOverlayRequired
        );
        assert_eq!(preflight.blockers[0].op_type, Some("rawSvg"));
        let json = serde_json::to_value(&preflight).expect("serialize document preflight");
        assert_eq!(
            json["blockers"][0]["code"].as_str(),
            Some("hiddenCanvas2dOverlayRequired")
        );
    }

    #[test]
    fn document_preflight_stops_before_replay_analysis_at_work_limit() {
        let tree = tree_with_ops(vec![
            PaintOp::text_run(bbox(), text_run("A")),
            PaintOp::raw_svg(bbox(), RawSvgNode::new("<path d=\"M0 0H1\"/>".to_string())),
        ]);
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 2,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(
            preflight.status,
            CanvasKitDocumentPreflightStatus::Incomplete
        );
        assert!(!preflight.eligible);
        assert!(!preflight.complete);
        assert_eq!(preflight.scanned_pages, 0);
        assert_eq!(preflight.scanned_work_units, 2);
        assert_eq!(preflight.summary.total_items, 0);
        assert_eq!(preflight.blockers.len(), 1);
        assert_eq!(
            preflight.blockers[0].code,
            CanvasKitDocumentPreflightBlockerCode::WorkLimitExceeded
        );
    }

    #[test]
    fn document_preflight_counts_large_leaf_payloads_against_the_work_limit() {
        let tree = tree_with_ops(vec![PaintOp::raw_svg(
            bbox(),
            RawSvgNode::new("x".repeat(12 * 1024)),
        )]);
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 3,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(
            preflight.status,
            CanvasKitDocumentPreflightStatus::Incomplete
        );
        assert_eq!(
            preflight.blockers[0].code,
            CanvasKitDocumentPreflightBlockerCode::WorkLimitExceeded
        );
    }

    #[test]
    fn document_preflight_rejects_pathological_layer_depth_before_plan_building() {
        let mut root =
            LayerNode::leaf(bbox(), None, vec![PaintOp::text_run(bbox(), text_run("A"))]);
        for _ in 0..=CANVASKIT_DOCUMENT_PREFLIGHT_MAX_TREE_DEPTH {
            root = LayerNode::group(
                bbox(),
                None,
                vec![root],
                CacheHint::None,
                GroupKind::Generic,
            );
        }
        let tree = PageLayerTree::new(100.0, 100.0, root);
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 1_000,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(
            preflight.status,
            CanvasKitDocumentPreflightStatus::Incomplete
        );
        assert_eq!(preflight.scanned_pages, 0);
    }

    #[test]
    fn document_preflight_converts_page_build_error_to_incomplete() {
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 16,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            |_, _| Err::<CanvasKitPreflightPageBuild, _>("layout failed"),
        );

        assert_eq!(
            preflight.status,
            CanvasKitDocumentPreflightStatus::Incomplete
        );
        assert_eq!(preflight.scanned_pages, 0);
        assert_eq!(preflight.scanned_work_units, 0);
        assert_eq!(
            preflight.blockers[0].code,
            CanvasKitDocumentPreflightBlockerCode::PageBuildFailed
        );
        assert_eq!(
            preflight.blockers[0].detail.as_deref(),
            Some("layout failed")
        );
    }

    #[test]
    fn document_preflight_stops_before_page_build_at_page_limit() {
        let tree = tree_with_ops(Vec::new());
        let mut build_calls = 0;
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            2,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 1,
                max_work_units: 16,
                max_blockers: 4,
                max_required_font_families: 8,
            },
            |_, _| {
                build_calls += 1;
                Ok::<_, &'static str>(preflight_page(tree.clone()))
            },
        );

        assert_eq!(build_calls, 0);
        assert_eq!(
            preflight.status,
            CanvasKitDocumentPreflightStatus::Incomplete
        );
        assert_eq!(preflight.scanned_pages, 0);
        assert_eq!(preflight.scanned_work_units, 0);
        assert_eq!(preflight.blockers[0].page_index, 1);
        assert_eq!(
            preflight.blockers[0].code,
            CanvasKitDocumentPreflightBlockerCode::PageLimitExceeded
        );
    }

    #[test]
    fn document_preflight_bounds_blockers_without_losing_summary() {
        let tree = tree_with_ops(
            (0..3)
                .map(|_| {
                    PaintOp::raw_svg(bbox(), RawSvgNode::new("<path d=\"M0 0H1\"/>".to_string()))
                })
                .collect(),
        );
        let preflight = analyze_canvaskit_document_preflight_with_limits(
            1,
            CanvasKitReplayMode::Default,
            RenderProfile::Screen,
            CanvasKitDocumentPreflightLimits {
                max_pages: 4,
                max_work_units: 16,
                max_blockers: 2,
                max_required_font_families: 8,
            },
            move |_, _| Ok::<_, &'static str>(preflight_page(tree.clone())),
        );

        assert_eq!(
            preflight.status,
            CanvasKitDocumentPreflightStatus::Ineligible
        );
        assert_eq!(preflight.summary.hidden_overlay_violations, 3);
        assert_eq!(preflight.blockers.len(), 2);
    }

    #[test]
    fn mode_parser_defaults_empty_string() {
        assert_eq!(
            CanvasKitReplayMode::from_str(""),
            Some(CanvasKitReplayMode::Default)
        );
        assert_eq!(
            CanvasKitReplayMode::from_str("compatibility"),
            Some(CanvasKitReplayMode::Compat)
        );
        assert_eq!(CanvasKitReplayMode::from_str("canvas2d"), None);
    }

    #[test]
    fn replay_plan_serializes_mode_and_summary() {
        let tree = tree_with_ops(vec![PaintOp::text_run(bbox(), text_run("A"))]);

        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        let json = serde_json::to_string(&plan).expect("serialize CanvasKit replay plan");

        assert!(json.contains("\"mode\":\"default\""));
        assert!(json.contains("\"directItems\":1"));
        assert!(json.contains("\"hiddenCanvas2dOverlayAllowed\":false"));
        assert!(json.contains("\"replayPlane\":\"flow\""));
    }

    include!("canvaskit_m07_pack_contract.rs");
}
