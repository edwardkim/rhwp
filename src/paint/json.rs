use std::{collections::HashMap, fmt::Write as _};

#[path = "equation_paren_json.rs"]
mod equation_paren_json;

use crate::document_core::helpers::{
    color_ref_to_css, json_escape as raw_json_escape, write_json_base64,
};
use crate::model::control::FormType;
use crate::model::image::ImageEffect;
use crate::model::style::{ImageFillMode, UnderlineType};
use crate::paint::paint_bounds::{
    bounded_display_text_for_run, bounded_text_prefix, effective_text_font_size_and_baseline,
};
use crate::paint::ResourceArena;
use crate::paint::{
    BitmapGlyphPayload, CacheHint, ClipKind, ColorLayerNode, ColorLayersPayload,
    ColorPaintGraphNode, ColorPaintGraphPayload, FontColorGlyphRef, FontResourceTable,
    GlyphCluster, GlyphOutlinePayloadKind, GlyphOutlineStrokeStyle, GlyphRunDiagnostics,
    GlyphTransform, GroupKind, LayerAffineTransform, LayerGlyphOutlinePath, LayerNode,
    LayerNodeKind, LayerPoint, LayerVector, PageLayerTree, PaintOp, PaintTextStyle,
    PaintVariantMeta, PaletteRef, RenderProfile, ResolvedColor, ResolvedImageKind, ShapeKey,
    SvgGlyphPayload, TextDecorationKind, TextSourceAnnotation, TextSourceEntry, TextSourceId,
    TextSourceRange, TextSourceSpan, TextSourceTable, TextV2Diagnostics, LAYER_TREE_SCHEMA,
};
use crate::renderer::composer::expand_pua_render_text_in_style;
use crate::renderer::equation::ast::MatrixStyle;
use crate::renderer::equation::layout::{LayoutBox, LayoutKind};
use crate::renderer::equation::symbols::{DecoKind, FontStyleKind};
use crate::renderer::layout::compute_char_positions;
use crate::renderer::render_tree::{
    BoundingBox, FieldMarkerType, RenderLayerInfo, ShapeTransform, TextRunNode,
};
use crate::renderer::{
    clamp_tab_leader_end_x, ArrowStyle, GradientFillInfo, LineRenderType, LineStyle, PathCommand,
    PatternFillInfo, ShadowStyle, ShapeStyle, StrokeDash, TabLeaderInfo, TextStyle,
};

const KNOWN_TEXT_FEATURES: &[&str] = &[
    "fontResources",
    "fontResources.blobFaceSplit",
    "text.variantGroups",
    "text.shapeDiagnostics",
    "text.v2.diagnostics",
    "text.v2.slotDiagnostics",
    "text.v2.validationIssues",
    "text.lineBreakRiskTelemetry",
    "text.fallbackFreeStrictProfile",
    "text.glyphRun",
    "text.outlineGlyph",
    "text.glyphOutline",
    "text.glyphOutline.strictSidecar",
    "text.glyphOutline.monochromeFill",
    "text.glyphOutline.monochromeFillStroke",
    "text.glyphOutline.colorLayers",
    "text.glyphOutline.colorLayers.colrV0",
    "text.glyphOutline.colorLayers.colrV1",
    "text.glyphOutline.colorLayers.colrV1.sourceOver",
    "text.glyphOutline.colorLayers.colrV1.clip",
    "text.glyphOutline.bitmapGlyph",
    "text.glyphOutline.svgGlyph",
    "text.glyphOutline.svgGlyph.vectorResourceId",
    "text.glyphOutline.svgGlyph.fontEmBox",
    "text.glyphOutline.payloadResourceKey",
    "text.glyphOutline.payloadResourceDigestKey",
    "text.specialVisualOps",
    "text.charOverlapOp",
    "text.charOverlapOp.bounded",
    "text.controlMarkOp",
    "text.controlMarkOp.positioned",
    "text.controlMarkOp.bounded",
    "text.tabLeaderOp",
    "text.tabLeaderOp.bounded",
    "text.decorationOp",
    "text.decorationOp.bounded",
    "text.visualSourceBinding",
    "text.decorationOp.producerExtent",
    "paint.controlLabel",
    "paint.pageBackground.imageEffects",
    "text.displayText",
    "text.vertical.mixedPerGlyph",
    "layer.visualBounds",
    "paint.textClipPath",
];

/// 레이어 트리 JSON 직렬화 옵션 (Task #3315).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayerJsonOptions {
    /// 그림 바이트를 base64 로 싣지 않는다.
    ///
    /// `sourceImageKey` 를 낼 수 있는 op 만 대상이다 — 키가 없으면 소비자가 바이트를 되찾을
    /// 길이 없으므로 그 op 은 종전대로 base64 를 싣는다.
    ///
    /// 그래서 **한 문서 안에 생략된 op 과 인라인 op 이 섞일 수 있다.** 최상위 `imageBytes` 는
    /// "이렇게 요청했다"는 **모드**이고, op 마다 실제로 생략됐는지는 `imageBytesOmitted` 가
    /// 말한다 — 소비자는 후자를 봐야 한다. `imageBytes:"byKey"` 를 "모든 op 에 base64 가
    /// 없다"로 읽으면 키 없는 합성 그림에서 어긋난다.
    ///
    /// 기본값은 `false` 이고, 그때 그림 op 의 payload(`mime`·`base64`)는 종전과 같다. 다만
    /// **JSON 전체가 종전과 같지는 않다** — 이 기능이 최상위 `imageBytes` 를 더하고 schema
    /// minor 를 21 로 올렸다. 계약은 "기존 그림 payload 유지 + schema minor 상승과 새 메타데이터"
    /// 이지 바이트 동일이나 모든 기존 필드 불변이 아니다.
    pub omit_image_bytes: bool,
    /// Portable font blob bytes를 `resources.fontBlobs`에 inline하지 않는다.
    ///
    /// `fontResources.blobs[].dataRef.id`와 `resources.fontBlobKeys`는 그대로 남아 소비자가
    /// exact key로 bytes를 다시 받을 수 있다. 기본값은 `false`이며 이때 기존 JSON bytes를
    /// 바꾸지 않는다.
    pub omit_font_bytes: bool,
}

/// 직렬화 도중 트리 아래로 흘려야 하는 값. 그림 op 하나를 쓰려면 문서 세대(키 발급)와
/// 생략 여부가 함께 필요해 한 덩이로 옮겼다.
#[derive(Debug, Clone, Copy)]
struct JsonWriteContext<'a> {
    bin_data_epoch: u32,
    options: LayerJsonOptions,
    visual_bounds: &'a HashMap<*const LayerNode, BoundingBox>,
    profile: RenderProfile,
}

impl PageLayerTree {
    pub fn to_json(&self) -> String {
        self.to_json_with_options(LayerJsonOptions::default())
    }

    /// [Task #3315/#4969] 그림·font base64 생략을 각각 켤 수 있는 직렬화.
    /// `to_json()`은 두 payload를 모두 inline하는 기본 옵션 위임이다.
    pub fn to_json_with_options(&self, options: LayerJsonOptions) -> String {
        let visual_bounds = self.visual_bounds_index();
        let mut buf = String::with_capacity(32_768);
        buf.push('{');
        let _ = write!(
            buf,
            "\"schemaVersion\":{},\"schemaMinorVersion\":{},\"schema\":{{\"major\":{},\"minor\":{}}},\"resourceTableVersion\":{},\"resourceTableMinorVersion\":{},\"resourceTable\":{{\"major\":{},\"minor\":{}}},\"unit\":{},\"coordinateSystem\":{},\"profile\":{},\"rasterTextGeometry\":{},\"rasterClipCoverage\":{},\"imageBytes\":{},\"buildOptions\":{{\"showTransparentBorders\":{},\"clipEnabled\":{}}},\"debugOptions\":{{\"debugOverlay\":{}}},\"outputOptions\":{{\"showParagraphMarks\":{},\"showControlCodes\":{},\"showTransparentBorders\":{},\"clipEnabled\":{},\"debugOverlay\":{}}},\"pageWidth\":{:.3},\"pageHeight\":{:.3},\"root\":",
            LAYER_TREE_SCHEMA.schema_version,
            LAYER_TREE_SCHEMA.schema_minor_version,
            LAYER_TREE_SCHEMA.schema_version,
            LAYER_TREE_SCHEMA.schema_minor_version,
            LAYER_TREE_SCHEMA.resource_table_version,
            LAYER_TREE_SCHEMA.resource_table_minor_version,
            LAYER_TREE_SCHEMA.resource_table_version,
            LAYER_TREE_SCHEMA.resource_table_minor_version,
            json_escape(LAYER_TREE_SCHEMA.unit),
            json_escape(LAYER_TREE_SCHEMA.coordinate_system),
            json_escape(render_profile_str(self.profile)),
            self.preserves_raster_text_geometry(),
            self.uses_raster_clip_coverage(),
            // [#3315] 이 문서를 어떤 **모드**로 요청했는지 — `inline` 이면 바이트가 op 안에,
            // `byKey` 면 키로 따로 받는다.
            //
            // op 단위의 사실은 `imageBytesOmitted` 다. 키를 낼 수 없는 합성 그림은 `byKey`
            // 모드에서도 base64 를 싣기 때문에, 이 값만 보고 "base64 가 하나도 없다"고 단정할
            // 수 없다. 모드와 op 단위 사실을 한 필드에 겹쳐 담지 않는다.
            json_escape(if options.omit_image_bytes {
                "byKey"
            } else {
                "inline"
            }),
            self.output_options.show_transparent_borders,
            self.output_options.clip_enabled,
            self.output_options.debug_overlay,
            self.output_options.show_paragraph_marks,
            self.output_options.show_control_codes,
            self.output_options.show_transparent_borders,
            self.output_options.clip_enabled,
            self.output_options.debug_overlay,
            self.page_width,
            self.page_height
        );
        let mut text_source_state = TextSourceExportState::default();
        self.root.write_json(
            &mut buf,
            &mut text_source_state,
            &self.resources,
            JsonWriteContext {
                bin_data_epoch: self.resources.source_image_epoch(),
                options,
                visual_bounds: &visual_bounds,
                profile: self.profile,
            },
        );
        buf.push_str(",\"textSources\":");
        write_text_source_entries(&mut buf, &self.text_sources);
        buf.push_str(",\"fontResources\":");
        write_font_resources(&mut buf, self.resources.font_resources());
        buf.push_str(",\"resources\":");
        write_visual_resources(&mut buf, &self.resources, options);
        write_text_export_metadata(&mut buf, &self.root, &self.resources);
        buf.push_str(",\"textV2\":");
        TextV2Diagnostics::from_layer_tree(self).write_json(&mut buf);
        buf.push('}');
        buf
    }
}

fn write_text_export_metadata(buf: &mut String, root: &LayerNode, resources: &ResourceArena) {
    let externalized_visuals = externalized_text_visuals(root);
    let has_producer_decoration_extent = layer_tree_has_op(root, |op| {
        matches!(
            op,
            PaintOp::TextDecoration {
                trim_trailing_spaces,
                ..
            } if *trim_trailing_spaces > 0
        )
    });
    let has_control_labels =
        layer_tree_has_op(root, |op| matches!(op, PaintOp::ControlLabel { .. }));
    let has_background_images = layer_tree_has_op(root, |op| {
        matches!(op,
        PaintOp::PageBackground { background, .. } if background.image.is_some())
    });
    let text_variant_features = collect_text_variant_features(root, resources);
    let has_variant_groups = text_variant_features.has_variant_groups();
    let has_glyph_runs = text_variant_features.has_glyph_runs;
    let has_glyph_outlines = text_variant_features.has_glyph_outlines;
    let has_glyph_outline_color_layers = text_variant_features.has_glyph_outline_color_layers;
    let has_glyph_outline_bitmap = text_variant_features.has_glyph_outline_bitmap;
    let has_glyph_outline_svg = text_variant_features.has_glyph_outline_svg;
    let has_glyph_outline_payload_resource_keys =
        text_variant_features.has_glyph_outline_payload_resource_keys;
    let has_glyph_outline_payload_resource_digest_keys =
        text_variant_features.has_glyph_outline_payload_resource_digest_keys;
    let has_display_text = text_variant_features.has_display_text;
    buf.push_str(",\"usedFeatures\":[\"text.paintStyle\",\"text.sourceTable\",\"text.sourceSpan\",\"text.v2.placement\",\"text.v2.clusters\",\"text.v2.diagnostics\",\"text.projectionKind\",\"text.legacyVisuals\",\"layer.optionMetadata\",\"layer.visualBounds\"");
    if text_variant_features.has_text_clip {
        buf.push_str(",\"paint.textClipPath\"");
    }
    if layer_tree_has_op(root, |op| op.glyph_paint_transform().is_some()) {
        buf.push_str(",\"text.paintTransform\"");
    }
    if has_display_text {
        buf.push_str(",\"text.displayText\"");
    }
    if has_glyph_runs || has_glyph_outlines {
        buf.push_str(",\"fontResources\"");
    }
    if has_glyph_runs {
        buf.push_str(",\"text.glyphRun\"");
    }
    if has_glyph_outlines {
        buf.push_str(",\"text.glyphOutline\",\"text.glyphOutline.strictSidecar\"");
    }
    if has_glyph_outline_color_layers {
        buf.push_str(",\"text.glyphOutline.colorLayers\"");
    }
    if text_variant_features.has_colrv1_source_over {
        buf.push_str(",\"text.glyphOutline.colorLayers.colrV1.sourceOver\"");
    }
    if text_variant_features.has_colrv1_clip {
        buf.push_str(",\"text.glyphOutline.colorLayers.colrV1.clip\"");
    }
    if has_glyph_outline_bitmap {
        buf.push_str(",\"text.glyphOutline.bitmapGlyph\"");
    }
    if has_glyph_outline_svg {
        buf.push_str(",\"text.glyphOutline.svgGlyph\"");
        buf.push_str(",\"text.glyphOutline.svgGlyph.vectorResourceId\"");
    }
    if text_variant_features.has_svg_font_em_box {
        buf.push_str(",\"text.glyphOutline.svgGlyph.fontEmBox\"");
    }
    if has_glyph_outline_payload_resource_keys {
        buf.push_str(",\"text.glyphOutline.payloadResourceKey\"");
    }
    if has_glyph_outline_payload_resource_digest_keys {
        buf.push_str(",\"text.glyphOutline.payloadResourceDigestKey\"");
    }
    if has_variant_groups {
        buf.push_str(",\"text.variantGroups\"");
    }
    if externalized_visuals.contains(&"charOverlap") {
        buf.push_str(",\"text.charOverlapOp\",\"text.charOverlapOp.bounded\"");
    }
    if externalized_visuals.contains(&"controlMarks") {
        buf.push_str(",\"text.controlMarkOp\",\"text.controlMarkOp.positioned\",\"text.controlMarkOp.bounded\"");
    }
    if externalized_visuals.contains(&"tabLeaders") {
        buf.push_str(",\"text.tabLeaderOp\",\"text.tabLeaderOp.bounded\"");
    }
    if externalized_visuals.contains(&"decorations") {
        buf.push_str(",\"text.decorationOp\",\"text.decorationOp.bounded\"");
    }
    if externalized_visuals.iter().any(|visual| {
        matches!(
            *visual,
            "charOverlap" | "controlMarks" | "tabLeaders" | "decorations"
        )
    }) {
        buf.push_str(",\"text.visualSourceBinding\"");
    }
    if has_producer_decoration_extent {
        buf.push_str(",\"text.decorationOp.producerExtent\"");
    }
    if has_control_labels {
        buf.push_str(",\"paint.controlLabel\"");
    }
    if has_background_images {
        buf.push_str(",\"paint.pageBackground.imageEffects\"");
    }
    let mut optional_features = Vec::new();
    if has_background_images {
        optional_features.push("paint.pageBackground.imageEffects");
    }
    if has_glyph_runs || has_glyph_outlines {
        optional_features.push("fontResources");
    }
    if has_glyph_runs {
        optional_features.push("text.glyphRun");
    }
    if has_glyph_outlines {
        optional_features.push("text.glyphOutline");
        optional_features.push("text.glyphOutline.strictSidecar");
    }
    if has_glyph_outline_color_layers {
        optional_features.push("text.glyphOutline.colorLayers");
    }
    if text_variant_features.has_colrv1_source_over {
        optional_features.push("text.glyphOutline.colorLayers.colrV1.sourceOver");
    }
    if text_variant_features.has_colrv1_clip {
        optional_features.push("text.glyphOutline.colorLayers.colrV1.clip");
    }
    if has_glyph_outline_bitmap {
        optional_features.push("text.glyphOutline.bitmapGlyph");
    }
    if has_glyph_outline_svg {
        optional_features.push("text.glyphOutline.svgGlyph");
        optional_features.push("text.glyphOutline.svgGlyph.vectorResourceId");
    }
    if text_variant_features.has_svg_font_em_box {
        optional_features.push("text.glyphOutline.svgGlyph.fontEmBox");
    }
    if has_glyph_outline_payload_resource_keys {
        optional_features.push("text.glyphOutline.payloadResourceKey");
    }
    if has_glyph_outline_payload_resource_digest_keys {
        optional_features.push("text.glyphOutline.payloadResourceDigestKey");
    }
    buf.push_str("],\"optionalFeatures\":[");
    for (idx, feature) in optional_features.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        buf.push_str(&json_escape(feature));
    }
    buf.push_str("],\"knownFeatures\":[");
    for (idx, feature) in KNOWN_TEXT_FEATURES.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        buf.push_str(&json_escape(feature));
    }
    buf.push_str("],\"requiredFeatures\":[");
    if text_variant_features.has_text_clip {
        buf.push_str("\"paint.textClipPath\"");
    }
    buf.push_str("],\"text\":{\"defaultVariant\":\"textRun\",\"variants\":[\"textRun\"");
    if has_glyph_runs {
        buf.push_str(",\"glyphRun\"");
    }
    if has_glyph_outlines {
        buf.push_str(",\"glyphOutline\"");
    }
    buf.push_str("],\"variantSelection\":\"exclusiveVariantSet\",\"sourceTextPreserved\":true,\"clusterEncoding\":[\"utf8\",\"utf16\"],\"fallbackRequired\":true,\"placementAuthority\":\"compatibilityProjection\",\"externalizedVisuals\":[");
    for (idx, visual) in externalized_visuals.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        buf.push_str(&json_escape(visual));
    }
    buf.push_str("]}");
}

#[derive(Debug, Clone, Copy, Default)]
struct TextVariantFeatureFlags {
    has_glyph_runs: bool,
    has_glyph_outlines: bool,
    has_glyph_outline_color_layers: bool,
    has_colrv1_source_over: bool,
    has_colrv1_clip: bool,
    has_glyph_outline_bitmap: bool,
    has_glyph_outline_svg: bool,
    has_svg_font_em_box: bool,
    has_glyph_outline_payload_resource_keys: bool,
    has_glyph_outline_payload_resource_digest_keys: bool,
    has_display_text: bool,
    has_text_clip: bool,
}

impl TextVariantFeatureFlags {
    fn has_variant_groups(self) -> bool {
        self.has_glyph_runs || self.has_glyph_outlines
    }
}

fn collect_text_variant_features(
    root: &LayerNode,
    resources: &ResourceArena,
) -> TextVariantFeatureFlags {
    let mut features = TextVariantFeatureFlags::default();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                for child in children {
                    stack.push(child);
                }
            }
            LayerNodeKind::ClipPath { child, .. } => {
                features.has_text_clip = true;
                stack.push(child);
            }
            LayerNodeKind::ClipRect { child, .. } => stack.push(child),
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    match op {
                        PaintOp::TextRun { run, .. } => {
                            features.has_display_text |= display_text_for_text_run(run).is_some()
                        }
                        PaintOp::GlyphRun { .. } => features.has_glyph_runs = true,
                        PaintOp::GlyphOutline { outline, .. } => {
                            features.has_svg_font_em_box |= outline
                                .svg_glyph
                                .as_ref()
                                .is_some_and(|payload| payload.font_em_box.is_some());
                            if let Some(graph) = outline
                                .color_layers
                                .as_ref()
                                .and_then(|payload| payload.paint_graph.as_ref())
                            {
                                for node in &graph.nodes {
                                    features.has_colrv1_source_over |= matches!(
                                        node.kind,
                                        crate::paint::ColorPaintGraphNodeKind::Composite
                                    );
                                    features.has_colrv1_clip |= matches!(
                                        node.kind,
                                        crate::paint::ColorPaintGraphNodeKind::Clip
                                    );
                                }
                            }
                            features.has_glyph_outlines = true;
                            features.has_glyph_outline_color_layers |= matches!(
                                outline.payload_kind,
                                GlyphOutlinePayloadKind::ColorLayers
                            );
                            features.has_glyph_outline_bitmap |= matches!(
                                outline.payload_kind,
                                GlyphOutlinePayloadKind::BitmapGlyph
                            );
                            features.has_glyph_outline_svg |=
                                matches!(outline.payload_kind, GlyphOutlinePayloadKind::SvgGlyph);
                            features.has_glyph_outline_payload_resource_keys |=
                                outline.has_payload_resource_key();
                            features.has_glyph_outline_payload_resource_digest_keys |=
                                has_payload_resource_digest_key(outline, resources);
                        }
                        _ => {}
                    }
                }
            }
        }
        if features.has_glyph_runs
            && features.has_glyph_outlines
            && features.has_glyph_outline_color_layers
            && features.has_glyph_outline_bitmap
            && features.has_glyph_outline_svg
            && features.has_glyph_outline_payload_resource_keys
            && features.has_glyph_outline_payload_resource_digest_keys
            && features.has_display_text
        {
            return features;
        }
    }
    features
}

fn has_payload_resource_digest_key(
    outline: &crate::paint::LayerGlyphOutlinePaint,
    resources: &ResourceArena,
) -> bool {
    if !outline.has_payload_resource_key() {
        return false;
    }
    match outline.payload_kind {
        GlyphOutlinePayloadKind::BitmapGlyph => outline
            .bitmap_glyph
            .as_ref()
            .is_some_and(|payload| resources.image_bytes(payload.image_ref).is_some()),
        GlyphOutlinePayloadKind::SvgGlyph => outline
            .svg_glyph
            .as_ref()
            .is_some_and(|payload| resources.svg_fragment(payload.svg_ref).is_some()),
        GlyphOutlinePayloadKind::ColorLayers
        | GlyphOutlinePayloadKind::MonochromeFill
        | GlyphOutlinePayloadKind::MonochromeFillStroke => false,
    }
}

fn externalized_text_visuals(root: &LayerNode) -> Vec<&'static str> {
    let mut has_char_overlap = false;
    let mut has_control_marks = false;
    let mut has_tab_leaders = false;
    let mut has_decorations = false;
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                for child in children {
                    stack.push(child);
                }
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                stack.push(child)
            }
            LayerNodeKind::Leaf { ops } => {
                has_char_overlap |= ops
                    .iter()
                    .any(|op| matches!(op, PaintOp::CharOverlap { .. }));
                has_control_marks |= ops
                    .iter()
                    .any(|op| matches!(op, PaintOp::TextControlMark { .. }));
                has_tab_leaders |= ops.iter().any(|op| matches!(op, PaintOp::TabLeader { .. }));
                has_decorations |= ops
                    .iter()
                    .any(|op| matches!(op, PaintOp::TextDecoration { .. }));
            }
        }
    }
    let mut visuals = Vec::new();
    if has_char_overlap {
        visuals.push("charOverlap");
    }
    if has_control_marks {
        visuals.push("controlMarks");
    }
    if has_tab_leaders {
        visuals.push("tabLeaders");
    }
    if has_decorations {
        visuals.push("decorations");
    }
    visuals
}

fn layer_tree_has_op(root: &LayerNode, predicate: impl Fn(&PaintOp) -> bool) -> bool {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => stack.extend(children),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                stack.push(child)
            }
            LayerNodeKind::Leaf { ops } if ops.iter().any(&predicate) => return true,
            LayerNodeKind::Leaf { .. } => {}
        }
    }
    false
}

impl LayerNode {
    fn write_json(
        &self,
        buf: &mut String,
        text_sources: &mut TextSourceExportState,
        resources: &ResourceArena,
        ctx: JsonWriteContext<'_>,
    ) {
        buf.push('{');
        buf.push_str("\"bounds\":");
        write_bbox(buf, self.bounds);
        if let Some(bounds) = ctx.visual_bounds.get(&(self as *const LayerNode)) {
            buf.push_str(",\"visualBounds\":");
            write_bbox(buf, *bounds);
        }
        if let Some(source_node_id) = self.source_node_id {
            let _ = write!(buf, ",\"sourceNodeId\":{}", source_node_id);
        }
        if let Some(layer) = self.layer {
            buf.push_str(",\"layer\":");
            write_render_layer_info(buf, layer);
        }

        match &self.kind {
            LayerNodeKind::Group {
                children,
                cache_hint,
                group_kind,
            } => {
                buf.push_str(",\"kind\":\"group\",\"groupKind\":");
                write_group_kind(buf, group_kind);
                let _ = write!(
                    buf,
                    ",\"cacheHint\":{},\"children\":[",
                    json_escape(cache_hint_str(*cache_hint))
                );
                for (idx, child) in children.iter().enumerate() {
                    if idx > 0 {
                        buf.push(',');
                    }
                    child.write_json(buf, text_sources, resources, ctx);
                }
                buf.push(']');
            }
            LayerNodeKind::ClipPath { paths, child } => {
                buf.push_str(",\"kind\":\"clipPath\",\"paths\":");
                buf.push_str(&serde_json::to_string(paths).expect("validated clip geometry"));
                buf.push_str(",\"child\":");
                child.write_json(buf, text_sources, resources, ctx);
            }
            LayerNodeKind::ClipRect {
                clip,
                child,
                clip_kind,
            } => {
                buf.push_str(",\"kind\":\"clipRect\",\"clip\":");
                write_bbox(buf, *clip);
                let _ = write!(
                    buf,
                    ",\"clipKind\":{}",
                    json_escape(clip_kind_str(*clip_kind))
                );
                buf.push_str(",\"child\":");
                child.write_json(buf, text_sources, resources, ctx);
            }
            LayerNodeKind::Leaf { ops } => {
                buf.push_str(",\"kind\":\"leaf\",\"ops\":[");
                let leaf_visuals = LeafTextVisualOps::from_ops(ops);
                for (idx, op) in ops.iter().enumerate() {
                    if idx > 0 {
                        buf.push(',');
                    }
                    op.write_json(buf, text_sources, &leaf_visuals, resources, ctx);
                }
                buf.push(']');
            }
        }
        buf.push('}');
    }
}

impl PaintOp {
    fn write_json(
        &self,
        buf: &mut String,
        text_sources: &mut TextSourceExportState,
        leaf_visuals: &LeafTextVisualOps,
        resources: &ResourceArena,
        ctx: JsonWriteContext<'_>,
    ) {
        match self {
            PaintOp::PageBackground { bbox, background } => {
                buf.push('{');
                buf.push_str("\"type\":\"pageBackground\",\"bbox\":");
                write_bbox(buf, *bbox);
                if let Some(color) = background.background_color {
                    let _ = write!(
                        buf,
                        ",\"backgroundColor\":{}",
                        json_escape(&color_ref_to_css(color))
                    );
                }
                if let Some(color) = background.border_color {
                    let _ = write!(
                        buf,
                        ",\"borderColor\":{}",
                        json_escape(&color_ref_to_css(color))
                    );
                }
                let _ = write!(buf, ",\"borderWidth\":{:.3}", background.border_width);
                if let Some(gradient) = &background.gradient {
                    buf.push_str(",\"gradient\":");
                    write_gradient(buf, gradient, *bbox);
                }
                if let Some(image) = &background.image {
                    let preserve_color_watermark = image.is_real_picture_watermark_tone_preset();
                    let watermark = preserve_color_watermark
                        || (!matches!(image.effect, ImageEffect::RealPic) && image.is_watermark());
                    let (brightness, contrast) = if preserve_color_watermark {
                        (0, 0)
                    } else {
                        image.display_brightness_contrast()
                    };
                    let opacity = if preserve_color_watermark {
                        crate::renderer::render_tree::REAL_PICTURE_WATERMARK_PAGE_OPACITY
                    } else if watermark && image.is_watermark_preset() {
                        crate::renderer::render_tree::LEGACY_IMAGE_WATERMARK_OPACITY
                    } else {
                        1.0
                    };
                    let _ = write!(
                        buf,
                        ",\"image\":{{\"fillMode\":{},\"brightness\":{},\"contrast\":{},\"effect\":{},\"opacity\":{},\"watermark\":{},\"base64\":",
                        json_escape(image_fill_mode_str(image.fill_mode)),
                        brightness,
                        contrast,
                        json_escape(image_effect_str(image.effect)),
                        opacity,
                        watermark,
                    );
                    write_json_base64(buf, &image.data[..]);
                    buf.push('}');
                }
                buf.push('}');
            }
            PaintOp::TextRun {
                bbox, run, source, ..
            } => {
                buf.push('{');
                buf.push_str("\"type\":\"textRun\",\"bbox\":");
                write_bbox(buf, *bbox);
                if let Some(transform) = self.glyph_paint_transform() {
                    buf.push_str(",\"paintTransform\":");
                    write_affine_transform(buf, transform);
                }
                let source = text_sources.next_text_run_span(run, source.as_ref());
                let display_text = display_text_for_text_run(run);
                let _ = write!(
                    buf,
                    ",\"text\":{},\"baseline\":{:.3},\"rotation\":{:.3},\"isVertical\":{},\"orientation\":{},\"projectionKind\":{},\"clusterBasis\":\"legacyPosition\"",
                    json_escape(&run.text),
                    run.baseline,
                    run.rotation,
                    run.is_vertical,
                    json_escape(text_orientation_str(run)),
                    json_escape(text_projection_kind_str(run)),
                );
                if let Some(display_text) = &display_text {
                    let _ = write!(buf, ",\"displayText\":{}", json_escape(display_text));
                }
                if !run.is_vertical && run.char_overlap.is_none() {
                    write_symbol_ink(buf, run, display_text.as_deref().unwrap_or(&run.text));
                }
                let (pua_candidates, complete) = crate::renderer::pua_glyph::candidates(
                    display_text.as_deref().unwrap_or(&run.text),
                );
                if !complete {
                    buf.push_str(",\"puaGlyphCandidatesComplete\":false");
                }
                if !pua_candidates.is_empty() {
                    let _ = write!(
                        buf,
                        ",\"puaGlyphCandidates\":{}",
                        serde_json::to_string(&pua_candidates).unwrap()
                    );
                }
                if !run.is_vertical && run.char_overlap.is_none() && pua_candidates.is_empty() {
                    let families: Vec<_> =
                        crate::renderer::measured_glyph_supplier::layer_families(
                            &run.style,
                            display_text.as_deref().unwrap_or(&run.text),
                        )
                        .collect();
                    if !families.is_empty() {
                        let _ = write!(
                            buf,
                            ",\"glyphPaintFamilies\":{}",
                            serde_json::to_string(&families).unwrap()
                        );
                    }
                }
                buf.push_str(",\"placement\":");
                write_text_run_placement(buf, *bbox, run);
                buf.push_str(",\"clusters\":");
                write_text_clusters(buf, run);
                buf.push_str(",\"source\":");
                write_text_source_span(buf, &source);
                if let Some(equivalence_group) = leaf_visuals.variant_group_for_source(source.id) {
                    buf.push_str(",\"variant\":");
                    write_paint_variant_meta(
                        buf,
                        &PaintVariantMeta::text_run_default(equivalence_group),
                    );
                }
                buf.push_str(",\"style\":");
                write_text_style(buf, &run.style);
                buf.push_str(",\"paintStyle\":");
                write_text_paint_style(buf, &run.style);
                write_text_legacy_visuals(buf, run, leaf_visuals);
                if leaf_visuals.control_marks {
                    buf.push_str(",\"controlMarks\":");
                    let complete = write_text_control_marks(buf, *bbox, run);
                    let _ = write!(buf, ",\"controlMarksComplete\":{complete}");
                }
                buf.push_str(",\"positions\":");
                write_text_positions(buf, run);
                if let Some(display_text) = &display_text {
                    buf.push_str(",\"displayPositions\":");
                    if display_text.is_empty() {
                        buf.push_str("[]");
                    } else {
                        write_text_positions_for_text(buf, run, display_text);
                    }
                }
                if !run.style.tab_leaders.is_empty() {
                    buf.push_str(",\"tabLeaders\":");
                    write_tab_leaders(buf, &run.style.tab_leaders);
                }
                let _ = write!(
                    buf,
                    ",\"isParaEnd\":{},\"isLineBreakEnd\":{},\"fieldMarker\":",
                    run.is_para_end, run.is_line_break_end,
                );
                write_field_marker(buf, run.field_marker);
                buf.push_str(",\"charOverlap\":");
                write_char_overlap(buf, run.char_overlap.as_ref());
                buf.push('}');
            }
            PaintOp::GlyphRun { bbox, run, .. } => {
                buf.push('{');
                buf.push_str("\"type\":\"glyphRun\",\"bbox\":");
                write_bbox(buf, *bbox);
                if let Some(transform) = self.glyph_paint_transform() {
                    buf.push_str(",\"paintTransform\":");
                    write_affine_transform(buf, transform);
                }
                buf.push_str(",\"source\":");
                write_text_source_span(buf, &run.source);
                buf.push_str(",\"variant\":");
                write_paint_variant_meta(buf, &run.variant);
                buf.push_str(",\"paintStyle\":");
                write_paint_text_style(buf, &run.paint_style);
                buf.push_str(",\"shapeKey\":");
                write_shape_key(buf, &run.shape_key);
                buf.push_str(",\"placement\":");
                write_text_run_placement_value(buf, run.placement);
                buf.push_str(",\"glyphIds\":[");
                for (idx, glyph_id) in run.glyph_ids.iter().enumerate() {
                    if idx > 0 {
                        buf.push(',');
                    }
                    let _ = write!(buf, "{}", glyph_id);
                }
                buf.push_str("],\"positions\":");
                write_points(buf, &run.positions);
                if let Some(advances) = &run.advances {
                    buf.push_str(",\"advances\":");
                    write_vectors(buf, advances);
                }
                buf.push_str(",\"clusters\":");
                write_glyph_clusters(buf, &run.clusters);
                let _ = write!(
                    buf,
                    ",\"direction\":{},\"writingMode\":{},\"orientation\":{}",
                    json_escape(run.direction.as_str()),
                    json_escape(run.writing_mode.as_str()),
                    json_escape(run.orientation.as_str()),
                );
                if let Some(bidi_level) = run.bidi_level {
                    let _ = write!(buf, ",\"bidiLevel\":{}", bidi_level);
                }
                if let Some(transforms) = &run.glyph_transforms {
                    buf.push_str(",\"glyphTransforms\":");
                    write_glyph_transforms(buf, transforms);
                }
                buf.push_str(",\"diagnostics\":");
                write_glyph_run_diagnostics(buf, &run.diagnostics);
                buf.push('}');
            }
            PaintOp::GlyphOutline { bbox, outline, .. } => {
                buf.push('{');
                buf.push_str("\"type\":\"glyphOutline\",\"bbox\":");
                write_bbox(buf, *bbox);
                if let Some(transform) = self.glyph_paint_transform() {
                    buf.push_str(",\"paintTransform\":");
                    write_affine_transform(buf, transform);
                }
                buf.push_str(",\"source\":");
                write_text_source_span(buf, &outline.source);
                buf.push_str(",\"variant\":");
                write_paint_variant_meta(buf, &outline.variant);
                let _ = write!(
                    buf,
                    ",\"payloadKind\":{}",
                    json_escape(outline.payload_kind.as_str())
                );
                if let Some(payload_resource_key) =
                    outline.payload_resource_key_with_resources(Some(resources))
                {
                    let _ = write!(
                        buf,
                        ",\"payloadResourceKey\":{}",
                        json_escape(&payload_resource_key)
                    );
                }
                buf.push_str(",\"paintStyle\":");
                write_paint_text_style(buf, &outline.paint_style);
                buf.push_str(",\"placement\":");
                write_text_run_placement_value(buf, outline.placement);
                buf.push_str(",\"paths\":");
                write_glyph_outline_paths(buf, &outline.paths);
                if let Some(stroke) = &outline.stroke {
                    buf.push_str(",\"stroke\":");
                    write_glyph_outline_stroke(buf, stroke);
                }
                if let Some(color_layers) = &outline.color_layers {
                    buf.push_str(",\"colorLayers\":");
                    write_color_layers_payload(buf, color_layers);
                }
                if let Some(bitmap_glyph) = &outline.bitmap_glyph {
                    buf.push_str(",\"bitmapGlyph\":");
                    write_bitmap_glyph_payload(buf, bitmap_glyph);
                }
                if let Some(svg_glyph) = &outline.svg_glyph {
                    buf.push_str(",\"svgGlyph\":");
                    write_svg_glyph_payload(buf, svg_glyph);
                }
                buf.push_str(",\"diagnostics\":");
                write_glyph_run_diagnostics(buf, &outline.diagnostics);
                buf.push('}');
            }
            PaintOp::CharOverlap {
                bbox, run, source, ..
            } => {
                buf.push('{');
                buf.push_str("\"type\":\"charOverlap\",\"bbox\":");
                write_bbox(buf, *bbox);
                if let Some(transform) = self.glyph_paint_transform() {
                    buf.push_str(",\"paintTransform\":");
                    write_affine_transform(buf, transform);
                }
                if let Some(source) = source {
                    buf.push_str(",\"source\":");
                    write_text_source_span(buf, source);
                }
                let _ = write!(
                    buf,
                    ",\"text\":{},\"baseline\":{:.3},\"rotation\":{:.3},\"isVertical\":{},\"orientation\":{}",
                    json_escape(&run.text),
                    run.baseline,
                    run.rotation,
                    run.is_vertical,
                    json_escape(text_orientation_str(run)),
                );
                if let Some(display) = &run.display_text {
                    let _ = write!(buf, ",\"displayText\":{}", json_escape(display));
                }
                buf.push_str(",\"style\":");
                write_text_style(buf, &run.style);
                buf.push_str(",\"paintStyle\":");
                write_text_paint_style(buf, &run.style);
                buf.push_str(",\"positions\":");
                let complete = write_bounded_text_positions(buf, &run.text, &run.style);
                let _ = write!(buf, ",\"positionsComplete\":{complete}");
                buf.push_str(",\"charOverlap\":");
                write_char_overlap(buf, run.char_overlap.as_ref());
                if let Some(plan) = crate::renderer::char_overlap::project(run, *bbox) {
                    buf.push_str(",\"composition\":");
                    write_overlap_composition(buf, &plan);
                }
                buf.push('}');
            }
            PaintOp::TextControlMark { bbox, run, source } => {
                buf.push('{');
                buf.push_str("\"type\":\"textControlMark\",\"bbox\":");
                write_bbox(buf, *bbox);
                if let Some(source) = source {
                    buf.push_str(",\"source\":");
                    write_text_source_span(buf, source);
                }
                let _ = write!(
                    buf,
                    ",\"fieldMarker\":{},\"isParaEnd\":{},\"isLineBreakEnd\":{},\"baseline\":{:.3},\"rotation\":{:.3},\"isVertical\":{},\"marks\":",
                    json_escape(field_marker_str(run.field_marker)),
                    run.is_para_end,
                    run.is_line_break_end,
                    run.baseline,
                    run.rotation,
                    run.is_vertical,
                );
                let complete = write_text_control_marks(buf, *bbox, run);
                let _ = write!(buf, ",\"marksComplete\":{complete}");
                if let FieldMarkerType::ShapeMarker(index) = run.field_marker {
                    let _ = write!(buf, ",\"shapeMarkerIndex\":{}", index);
                }
                buf.push('}');
            }
            PaintOp::TabLeader { bbox, run, source } => {
                buf.push('{');
                buf.push_str("\"type\":\"tabLeader\",\"bbox\":");
                write_bbox(buf, *bbox);
                if let Some(source) = source {
                    buf.push_str(",\"source\":");
                    write_text_source_span(buf, source);
                }
                buf.push_str(",\"leaders\":");
                let complete = write_clamped_tab_leaders(buf, run);
                let (font_size, baseline) = effective_text_font_size_and_baseline(run);
                let _ = write!(
                    buf,
                    ",\"leadersComplete\":{},\"color\":{},\"fontSize\":{:.3},\"baseline\":{:.3},\"rotation\":{:.3},\"isVertical\":{}}}",
                    complete,
                    json_escape(&color_ref_to_css(run.style.color)),
                    font_size,
                    baseline,
                    run.rotation,
                    run.is_vertical,
                );
            }
            PaintOp::TextDecoration {
                bbox,
                run,
                kind,
                trim_trailing_spaces,
                source,
                ..
            } => {
                let (bbox, run) = self.decoration_replay().expect("decoration replay");
                buf.push('{');
                buf.push_str("\"type\":\"textDecoration\",\"bbox\":");
                write_bbox(buf, bbox);
                if let Some(source) = source {
                    buf.push_str(",\"source\":");
                    write_text_source_span(buf, source);
                }
                buf.push_str(",\"decoration\":");
                write_text_decoration(buf, *kind, &run, *trim_trailing_spaces);
                buf.push('}');
            }
            PaintOp::ControlLabel { bbox, label } => {
                buf.push('{');
                buf.push_str("\"type\":\"controlLabel\",\"bbox\":");
                write_bbox(buf, *bbox);
                let _ = write!(
                    buf,
                    ",\"label\":{},\"fontSize\":10,\"color\":\"#cc3333\"}}",
                    json_escape(label)
                );
            }
            PaintOp::FootnoteMarker { bbox, marker } => {
                buf.push('{');
                buf.push_str("\"type\":\"footnoteMarker\",\"bbox\":");
                write_bbox(buf, *bbox);
                let _ = write!(
                    buf,
                    ",\"text\":{},\"fontFamily\":{},\"fontSize\":{:.3},\"color\":{},\"baseline\":{:.3}",
                    json_escape(&marker.text),
                    json_escape(&marker.font_family),
                    crate::renderer::render_tree::FootnoteMarkerNode::font_size(marker.base_font_size),
                    json_escape(&color_ref_to_css(marker.color)),
                    marker.baseline,
                );
                if let Some(run) = marker.source_run.as_deref() {
                    buf.push_str(",\"style\":");
                    write_text_style(buf, &run.style);
                    buf.push_str(",\"positions\":");
                    write_text_positions(buf, run);
                }
                buf.push('}');
            }
            PaintOp::Line { bbox, line } => {
                buf.push('{');
                buf.push_str("\"type\":\"line\",\"bbox\":");
                write_bbox(buf, *bbox);
                let _ = write!(
                    buf,
                    ",\"x1\":{:.3},\"y1\":{:.3},\"x2\":{:.3},\"y2\":{:.3},\"style\":",
                    line.x1, line.y1, line.x2, line.y2
                );
                write_line_style(buf, &line.style);
                buf.push_str(",\"transform\":");
                write_transform(buf, line.transform);
                write_arrow_heads(
                    buf,
                    &crate::renderer::arrow::line_heads(
                        (line.x1, line.y1, line.x2, line.y2),
                        &line.style,
                    ),
                );
                buf.push('}');
            }
            PaintOp::Rectangle { bbox, rect } => {
                buf.push('{');
                buf.push_str("\"type\":\"rectangle\",\"bbox\":");
                let device_fill = ctx.profile == RenderProfile::Print
                    && crate::paint::device_fill::eligible(rect);
                if device_fill || rect.print_picture_pen.is_some() {
                    // 장치 픽셀 선택 전에 원본 끝점을 세 자리로 절삭하지 않는다.
                    let _ = write!(
                        buf,
                        "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}",
                        bbox.x, bbox.y, bbox.width, bbox.height
                    );
                } else {
                    write_bbox(buf, *bbox);
                }
                if device_fill {
                    buf.push_str(",\"printFillCoverage\":\"device\"");
                }
                let _ = write!(
                    buf,
                    ",\"cornerRadius\":{:.3},\"style\":",
                    rect.corner_radius
                );
                write_shape_style(buf, &rect.style);
                if let Some([band, outline]) = rect.print_picture_pen {
                    let _ = write!(buf, ",\"printPicturePen\":[{band},{outline}]");
                }
                if rect.round_stroke_join {
                    buf.push_str(",\"strokeJoin\":\"round\"");
                }
                if let Some(gradient) = &rect.gradient {
                    buf.push_str(",\"gradient\":");
                    write_gradient(buf, gradient, *bbox);
                }
                buf.push_str(",\"transform\":");
                write_transform(buf, rect.transform);
                buf.push('}');
            }
            PaintOp::Ellipse { bbox, ellipse } => {
                buf.push('{');
                buf.push_str("\"type\":\"ellipse\",\"bbox\":");
                write_bbox(buf, *bbox);
                buf.push_str(",\"style\":");
                write_shape_style(buf, &ellipse.style);
                if let Some(gradient) = &ellipse.gradient {
                    buf.push_str(",\"gradient\":");
                    write_gradient(buf, gradient, *bbox);
                }
                buf.push_str(",\"transform\":");
                write_transform(buf, ellipse.transform);
                buf.push('}');
            }
            PaintOp::Path { bbox, path } => {
                buf.push('{');
                buf.push_str("\"type\":\"path\",\"bbox\":");
                write_bbox(buf, *bbox);
                buf.push_str(",\"commands\":");
                write_path_commands(buf, &path.commands);
                buf.push_str(",\"style\":");
                write_shape_style(buf, &path.style);
                if let Some(gradient) = &path.gradient {
                    buf.push_str(",\"gradient\":");
                    write_gradient(buf, gradient, *bbox);
                }
                if let Some((x1, y1, x2, y2)) = path.connector_endpoints {
                    let _ = write!(
                        buf,
                        ",\"connectorEndpoints\":{{\"x1\":{:.3},\"y1\":{:.3},\"x2\":{:.3},\"y2\":{:.3}}}",
                        x1, y1, x2, y2
                    );
                }
                if let Some(line_style) = &path.line_style {
                    buf.push_str(",\"lineStyle\":");
                    write_line_style(buf, line_style);
                }
                buf.push_str(",\"transform\":");
                write_transform(buf, path.transform);
                write_arrow_heads(buf, &crate::renderer::arrow::connector_heads(path));
                buf.push('}');
            }
            PaintOp::Image {
                bbox,
                image,
                resolved,
            } => {
                buf.push('{');
                buf.push_str("\"type\":\"image\",\"bbox\":");
                let fallback = resolved
                    .is_none()
                    .then(|| crate::renderer::image_resolver::resolve_image_payload(image))
                    .flatten();
                let resolved = resolved.as_deref().or(fallback.as_ref());
                let prepared =
                    crate::renderer::image_resolver::image_for_resolved_window(image, resolved);
                let image = prepared.as_ref();
                // [#7193] 소비자가 그리는 자리 — 틀에서 그림 안쪽 여백을 뺀 사각형.
                let image_bbox = image.paint_bbox(bbox);
                if ctx.profile == RenderProfile::Print
                    && crate::paint::device_image::eligible(image)
                {
                    let _ = write!(
                        buf,
                        "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}",
                        image_bbox.x, image_bbox.y, image_bbox.width, image_bbox.height
                    );
                    buf.push_str(",\"printImageCoverage\":\"device\"");
                } else {
                    write_bbox(buf, image_bbox);
                }
                buf.push_str(",\"imagePaintBBox\":");
                write_bbox(buf, image.transformed_paint_bbox(bbox));
                if image.pre_rotation_ratio.is_some() || image.source_rect.is_some() {
                    // bbox는 기존 외접 프레임 계약을 유지한다. 실제 그릴 크기는 별도로 전달한다.
                    buf.push_str(",\"paintBbox\":");
                    write_bbox(buf, image.transformed_paint_bbox(bbox));
                }
                if let Some(frame) = resolved.and_then(|payload| {
                    crate::renderer::print_raster::PrintRasterFrame::read(&payload.data)
                }) {
                    buf.push_str(",\"imagePrintFrame\":[");
                    for (index, value) in frame.values().iter().enumerate() {
                        if index > 0 {
                            buf.push(',');
                        }
                        let _ = write!(buf, "{}", value);
                    }
                    buf.push(']');
                }
                if resolved.is_some_and(|payload| {
                    crate::renderer::image_resolver::png_sampling::print_jpeg_transfer(
                        &payload.data,
                    )
                }) {
                    buf.push_str(",\"imageAnisotropicReduction\":true");
                }
                if let Some(clip) = image.source_clip_bbox(bbox) {
                    buf.push_str(",\"paintClip\":");
                    write_bbox(buf, clip);
                    buf.push_str(",\"paintClipPath\":");
                    buf.push_str(
                        &serde_json::to_string(&image.source_clip_path(bbox).unwrap()).unwrap(),
                    );
                }
                if crate::renderer::image_resolver::print_area_sampling(image, resolved) {
                    if resolved.is_some_and(|payload| {
                        crate::renderer::image_resolver::png_sampling::print_separate_alpha(
                            &payload.data,
                        )
                    }) {
                        buf.push_str(",\"imageReconstruction\":\"printMaskedArea\"");
                    } else {
                        buf.push_str(",\"imageReconstruction\":\"printArea\"");
                    }
                } else if resolved
                    .map(|payload| payload.data.as_slice())
                    .or(image.data.as_deref())
                    .is_some_and(
                        crate::renderer::image_resolver::png_sampling::print_bitmap_reconstruction,
                    )
                {
                    buf.push_str(",\"imageReconstruction\":\"catmullRom\"");
                }
                if let Some(interpolate) = image
                    .data
                    .as_deref()
                    .and_then(crate::renderer::image_resolver::png_sampling::interpolation)
                {
                    let _ = write!(
                        buf,
                        ",\"imageInterpolation\":\"{}\"",
                        if interpolate { "linear" } else { "nearest" }
                    );
                }
                // [#3315] 키가 있는 op 만 base64 를 생략할 수 있다 — 소비자가 그 키로
                // `getSourceImageBytes` 를 불러 같은 바이트를 받는다. 키를 낼 수 없는 합성
                // 그림(`bin_data_id == 0`)은 되찾을 길이 없으므로 종전대로 싣는다.
                // 배치·장치에 맞춘 바이트는 원본 bin 키로 다시 얻을 수 없다.
                // 이 op은 실제 출력 바이트를 싣고 내용 기반 이미지 캐시가 이를 구분한다.
                let source_image_key = crate::paint::resources::source_image_key_for_payload(
                    ctx.bin_data_epoch,
                    image,
                    resolved,
                );
                let omit_bytes = ctx.options.omit_image_bytes && source_image_key.is_some();
                if let Some(payload) = resolved {
                    if omit_bytes {
                        let _ = write!(
                            buf,
                            ",\"mime\":\"{}\",\"imageBytesOmitted\":true",
                            payload.mime
                        );
                    } else {
                        let _ = write!(buf, ",\"mime\":\"{}\",\"base64\":", payload.mime);
                        write_json_base64(buf, &payload.data[..]);
                    }
                    if matches!(payload.kind, ResolvedImageKind::BakedWatermark) {
                        buf.push_str(",\"bakedWatermark\":true");
                    }
                } else if let Some(data) = &image.data {
                    // Task #516 Stage 5.2: overlay layer 의 <img> data URL 생성용 mime 노출.
                    // PCX 등 비표준은 PNG 변환 후 emit (CLI SVG 와 동일 정책 적용).
                    // [#3315] 변환 사슬의 단일 권위는 `emitted_image_bytes` 다 — 키로 바이트를
                    // 되돌려주는 경로가 같은 함수를 써야 두 결과가 갈라지지 않는다.
                    let (final_mime, final_data) =
                        crate::renderer::image_resolver::emitted_image_node_bytes(image, data);
                    if omit_bytes {
                        let _ = write!(
                            buf,
                            ",\"mime\":\"{}\",\"imageBytesOmitted\":true",
                            final_mime
                        );
                    } else {
                        let _ = write!(buf, ",\"mime\":\"{}\",\"base64\":", final_mime);
                        write_json_base64(buf, &final_data);
                    }
                }
                if let Some(key) = source_image_key {
                    let _ = write!(buf, ",\"sourceImageKey\":{}", json_escape(&key));
                }
                if let Some(fill_mode) = image.fill_mode {
                    let _ = write!(
                        buf,
                        ",\"fillMode\":{}",
                        json_escape(image_fill_mode_str(fill_mode))
                    );
                }
                if let Some((width, height)) = image.original_size {
                    let _ = write!(
                        buf,
                        ",\"originalSize\":{{\"width\":{:.3},\"height\":{:.3}}}",
                        width, height
                    );
                }
                if let Some((left, top, right, bottom)) = image.crop {
                    let _ = write!(
                        buf,
                        ",\"crop\":{{\"left\":{},\"top\":{},\"right\":{},\"bottom\":{}}}",
                        left, top, right, bottom
                    );
                }
                if let Some((width, height)) =
                    crate::renderer::image_resolver::resolved_image_crop_reference_size(image)
                {
                    let _ = write!(buf, ",\"originalSizeHu\":[{},{}]", width, height);
                }
                let (effect, brightness, contrast) =
                    crate::renderer::image_resolver::resolved_image_effects(image, resolved);
                let _ = write!(
                    buf,
                    ",\"effect\":{},\"brightness\":{},\"contrast\":{}",
                    json_escape(image_effect_str(effect)),
                    brightness,
                    contrast
                );
                let opacity = image.opacity.clamp(0.0, 1.0);
                if opacity < 1.0 {
                    let _ = write!(buf, ",\"opacity\":{:.6}", opacity);
                }
                // 워터마크 메타정보 (Task #516, AI 활용)
                let attr = crate::model::image::ImageAttr {
                    brightness: image.brightness,
                    contrast: image.contrast,
                    effect: image.effect,
                    bin_data_id: image.bin_data_id,
                    transparency: 0,
                    external_path: None,
                };
                if let Some(preset) = attr.watermark_preset() {
                    let _ = write!(buf, ",\"watermark\":{{\"preset\":\"{}\"}}", preset);
                }
                // 텍스트 흐름 wrap 모드 (Task #516, 다층 레이어 분리용).
                // BehindText / InFrontOfText 인 경우 web 측이 별도 overlay layer 로 분리.
                if let Some(wrap) = image.text_wrap {
                    let _ = write!(buf, ",\"wrap\":{}", json_escape(text_wrap_str(wrap)));
                }
                buf.push_str(",\"transform\":");
                write_transform(buf, image.transform);
                buf.push('}');
            }
            PaintOp::Equation { bbox, equation } => {
                buf.push('{');
                buf.push_str("\"type\":\"equation\",\"bbox\":");
                write_bbox(buf, *bbox);
                let _ = write!(
                    buf,
                    ",\"svgContent\":{},\"color\":{},\"fontSize\":{:.3},\"layoutBox\":",
                    json_escape(&equation.svg_content),
                    json_escape(&equation.color_str),
                    equation.font_size
                );
                write_equation_layout_box(buf, &equation.layout_box);
                let _ = write!(
                    buf,
                    ",\"scaleX\":{}",
                    crate::renderer::equation::stored_horizontal_scale(
                        bbox.width,
                        &equation.layout_box
                    )
                );
                buf.push('}');
            }
            PaintOp::FormObject { bbox, form } => {
                buf.push('{');
                buf.push_str("\"type\":\"formObject\",\"bbox\":");
                write_bbox(buf, *bbox);
                let _ = write!(
                    buf,
                    ",\"formType\":{},\"caption\":{},\"text\":{},\"foreColor\":{},\"backColor\":{},\"value\":{},\"enabled\":{}",
                    json_escape(form_type_str(form.form_type)),
                    json_escape(&form.caption),
                    json_escape(form.display_or_text()),
                    json_escape(&form.fore_color),
                    json_escape(&form.back_color),
                    form.value,
                    form.enabled,
                );
                // CanvasKit는 backend 자체에서 크기/여백을 다시 추측하지 않는다.
                let drawing = crate::renderer::form_appearance::form_drawing(form, *bbox);
                let _ = write!(
                    buf,
                    ",\"drawing\":{}",
                    serde_json::to_string(&drawing).expect("finite form drawing")
                );
                buf.push('}');
            }
            PaintOp::Placeholder { bbox, placeholder } => {
                buf.push('{');
                buf.push_str("\"type\":\"placeholder\",\"bbox\":");
                write_bbox(buf, *bbox);
                let kind = match placeholder.kind {
                    crate::renderer::render_tree::PlaceholderKind::Ole => "ole",
                    crate::renderer::render_tree::PlaceholderKind::MissingPicture => {
                        "missingPicture"
                    }
                };
                let _ = write!(
                    buf,
                    ",\"kind\":\"{}\",\"fillColor\":{},\"strokeColor\":{},\"label\":{}",
                    kind,
                    json_escape(&color_ref_to_css(placeholder.fill_color)),
                    json_escape(&color_ref_to_css(placeholder.stroke_color)),
                    json_escape(&placeholder.label),
                );
                buf.push('}');
            }
            PaintOp::RawSvg { bbox, raw } => {
                buf.push('{');
                buf.push_str("\"type\":\"rawSvg\",\"bbox\":");
                write_bbox(buf, *bbox);
                let _ = write!(buf, ",\"svg\":{}", json_escape(&raw.svg));
                buf.push('}');
            }
        }
    }
}

fn write_bbox(buf: &mut String, bbox: BoundingBox) {
    let _ = write!(
        buf,
        "{{\"x\":{:.3},\"y\":{:.3},\"width\":{:.3},\"height\":{:.3}}}",
        bbox.x, bbox.y, bbox.width, bbox.height
    );
}

#[derive(Default)]
struct TextSourceExportState {
    next_id: u32,
    last_source: Option<TextSourceSpan>,
}

impl TextSourceExportState {
    fn next_text_run_span(
        &mut self,
        run: &TextRunNode,
        source: Option<&TextSourceSpan>,
    ) -> TextSourceSpan {
        let span = source
            .cloned()
            .unwrap_or_else(|| TextSourceSpan::for_text_run(self.next_id, run));
        self.next_id = self.next_id.max(span.id.0.saturating_add(1));
        self.last_source = Some(span.clone());
        span
    }
}

#[derive(Debug, Clone, Default)]
struct LeafTextVisualOps {
    char_overlap: bool,
    control_marks: bool,
    tab_leaders: bool,
    decorations: bool,
    glyph_variant_groups: Vec<(u32, String)>,
}

impl LeafTextVisualOps {
    fn from_ops(ops: &[PaintOp]) -> Self {
        let mut visuals = Self::default();
        for op in ops {
            match op {
                PaintOp::CharOverlap { .. } => visuals.char_overlap = true,
                PaintOp::TextControlMark { .. } => visuals.control_marks = true,
                PaintOp::TabLeader { .. } => visuals.tab_leaders = true,
                PaintOp::TextDecoration { .. } => visuals.decorations = true,
                PaintOp::GlyphRun { run, .. } => visuals
                    .glyph_variant_groups
                    .push((run.source.id.0, run.variant.equivalence_group.clone())),
                PaintOp::GlyphOutline { outline, .. } => visuals.glyph_variant_groups.push((
                    outline.source.id.0,
                    outline.variant.equivalence_group.clone(),
                )),
                _ => {}
            }
        }
        visuals
    }

    fn variant_group_for_source(&self, source: TextSourceId) -> Option<String> {
        self.glyph_variant_groups
            .iter()
            .find_map(|(id, group)| (*id == source.0).then(|| group.clone()))
    }
}

fn stable_text_source_key(run: &TextRunNode) -> Option<String> {
    let section = run.section_index?;
    let para = run.para_index?;
    let char_start = run.char_start.unwrap_or(0);
    let mut key = format!("section:{section}/para:{para}/char:{char_start}");
    if let Some(cell) = &run.cell_context {
        let path = cell
            .path
            .iter()
            .map(|entry| {
                format!(
                    "{}:{}:{}:{}",
                    entry.control_index,
                    entry.cell_index,
                    entry.cell_para_index,
                    entry.text_direction
                )
            })
            .collect::<Vec<_>>()
            .join(".");
        key.push_str("/cell:");
        key.push_str(&cell.parent_para_index.to_string());
        key.push(':');
        key.push_str(&path);
    }
    Some(key)
}

fn write_text_source_entries(buf: &mut String, table: &TextSourceTable) {
    buf.push('[');
    for (idx, entry) in table.entries.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        write_text_source_entry(buf, entry);
    }
    buf.push(']');
}

fn write_font_resources(buf: &mut String, table: &FontResourceTable) {
    buf.push_str("{\"blobs\":[");
    for (idx, blob) in table.blobs.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "{{\"id\":{},\"source\":{},\"portability\":{}",
            json_escape(&blob.id.0),
            json_escape(blob.source.as_str()),
            json_escape(blob.portability.kind().as_str()),
        );
        if let Some(digest) = &blob.digest {
            let _ = write!(
                buf,
                ",\"digest\":{{\"algorithm\":{},\"value\":{}}}",
                json_escape(&digest.algorithm),
                json_escape(&digest.value),
            );
        }
        if let Some(data_ref) = &blob.data_ref {
            let _ = write!(
                buf,
                ",\"dataRef\":{{\"kind\":{},\"id\":{}}}",
                json_escape(data_ref.kind.as_str()),
                json_escape(&data_ref.id),
            );
        }
        buf.push('}');
    }
    buf.push_str("],\"faces\":[");
    for (idx, face) in table.faces.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "{{\"id\":{},\"blobKey\":{},\"faceIndex\":{}",
            json_escape(&face.id.0),
            json_escape(&face.blob_key.0),
            face.face_index,
        );
        if let Some(postscript_name) = &face.postscript_name {
            let _ = write!(buf, ",\"postscriptName\":{}", json_escape(postscript_name));
        }
        buf.push_str(",\"familyNames\":");
        write_localized_names(buf, &face.family_names);
        buf.push_str(",\"styleNames\":");
        write_localized_names(buf, &face.style_names);
        if let Some(weight_class) = face.weight_class {
            let _ = write!(buf, ",\"weightClass\":{}", weight_class);
        }
        if let Some(width_class) = face.width_class {
            let _ = write!(buf, ",\"widthClass\":{}", width_class);
        }
        if let Some(italic) = face.italic {
            let _ = write!(buf, ",\"italic\":{}", italic);
        }
        buf.push('}');
    }
    buf.push_str("]}");
}

fn write_visual_resources(buf: &mut String, resources: &ResourceArena, options: LayerJsonOptions) {
    let _ = write!(
        buf,
        "{{\"tableId\":{},\"images\":[",
        LAYER_TREE_SCHEMA.resource_table_version
    );
    for (index, (_, bytes)) in resources.image_resources().enumerate() {
        if index > 0 {
            buf.push(',');
        }
        write_json_base64(buf, bytes);
    }
    buf.push_str("],\"imageKeys\":[");
    for index in 0..resources.image_count() {
        if index > 0 {
            buf.push(',');
        }
        let key = resources
            .image_resource_key(crate::paint::ImageResourceId(index))
            .unwrap_or("");
        buf.push_str(&json_escape(key));
    }
    buf.push_str("],\"svgFragments\":[");
    for (index, (_, fragment)) in resources.svg_resources().enumerate() {
        if index > 0 {
            buf.push(',');
        }
        buf.push_str(&json_escape(fragment));
    }
    buf.push_str("],\"svgKeys\":[");
    for index in 0..resources.svg_count() {
        if index > 0 {
            buf.push(',');
        }
        let key = resources
            .svg_resource_key(crate::paint::SvgResourceId(index))
            .unwrap_or("");
        buf.push_str(&json_escape(key));
    }
    buf.push_str("],\"fontBlobs\":[");
    if !options.omit_font_bytes {
        for (index, (_, bytes)) in resources.font_blob_resources().enumerate() {
            if index > 0 {
                buf.push(',');
            }
            write_json_base64(buf, bytes);
        }
    }
    buf.push_str("],\"fontBlobKeys\":[");
    for index in 0..resources.font_blob_count() {
        if index > 0 {
            buf.push(',');
        }
        let key = resources
            .font_blob_resource_key(crate::paint::FontBlobResourceId(index))
            .unwrap_or("");
        buf.push_str(&json_escape(key));
    }
    buf.push_str("]}");
}

fn write_localized_names(buf: &mut String, names: &[crate::paint::LocalizedName]) {
    buf.push('[');
    for (idx, name) in names.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{{\"value\":{}", json_escape(&name.value));
        if let Some(locale) = &name.locale {
            let _ = write!(buf, ",\"locale\":{}", json_escape(locale));
        }
        buf.push('}');
    }
    buf.push(']');
}

fn write_text_source_entry(buf: &mut String, entry: &TextSourceEntry) {
    let _ = write!(
        buf,
        "{{\"id\":{},\"text\":{},\"utf8Range\":",
        entry.id.0,
        json_escape(&entry.text),
    );
    write_text_source_range(buf, entry.utf8_range);
    buf.push_str(",\"utf16Range\":");
    write_text_source_range(buf, entry.utf16_range);
    if let Some(stable_source_key) = &entry.stable_source_key {
        let _ = write!(
            buf,
            ",\"stableSourceKey\":{}",
            json_escape(stable_source_key)
        );
    }
    buf.push_str(",\"annotations\":");
    write_text_source_annotations(buf, &entry.annotations);
    buf.push('}');
}

pub(crate) fn write_text_source_span(buf: &mut String, span: &TextSourceSpan) {
    let _ = write!(buf, "{{\"id\":{},\"utf8Range\":", span.id.0);
    write_text_source_range(buf, span.utf8_range);
    buf.push_str(",\"utf16Range\":");
    write_text_source_range(buf, span.utf16_range);
    if let Some(stable_source_key) = &span.stable_source_key {
        let _ = write!(
            buf,
            ",\"stableSourceKey\":{}",
            json_escape(stable_source_key)
        );
    }
    buf.push('}');
}

fn write_text_source_range(buf: &mut String, range: TextSourceRange) {
    let _ = write!(buf, "{{\"start\":{},\"end\":{}}}", range.start, range.end);
}

fn write_text_source_annotations(buf: &mut String, annotations: &[TextSourceAnnotation]) {
    buf.push('[');
    for (idx, annotation) in annotations.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        match annotation {
            TextSourceAnnotation::FieldMarker {
                marker,
                range_utf8,
                range_utf16,
            } => {
                let _ = write!(
                    buf,
                    "{{\"kind\":\"fieldMarker\",\"marker\":{},\"rangeUtf8\":",
                    json_escape(field_marker_str(*marker))
                );
                write_text_source_range(buf, *range_utf8);
                buf.push_str(",\"rangeUtf16\":");
                write_text_source_range(buf, *range_utf16);
                if let FieldMarkerType::ShapeMarker(index) = marker {
                    let _ = write!(buf, ",\"shapeMarkerIndex\":{}", index);
                }
                buf.push('}');
            }
            TextSourceAnnotation::ParagraphEnd {
                offset_utf8,
                offset_utf16,
            } => {
                let _ = write!(
                    buf,
                    "{{\"kind\":\"paragraphEnd\",\"offsetUtf8\":{},\"offsetUtf16\":{}}}",
                    offset_utf8, offset_utf16
                );
            }
            TextSourceAnnotation::LineBreakEnd {
                offset_utf8,
                offset_utf16,
            } => {
                let _ = write!(
                    buf,
                    "{{\"kind\":\"lineBreakEnd\",\"offsetUtf8\":{},\"offsetUtf16\":{}}}",
                    offset_utf8, offset_utf16
                );
            }
        }
    }
    buf.push(']');
}

fn write_paint_variant_meta(buf: &mut String, variant: &PaintVariantMeta) {
    let _ = write!(
        buf,
        "{{\"equivalenceGroup\":{},\"variantId\":{},\"variantKind\":{},\"partIndex\":{},\"partCount\":{},\"isDefaultFallback\":{}",
        json_escape(&variant.equivalence_group),
        json_escape(&variant.variant_id),
        json_escape(variant.variant_kind.as_str()),
        variant.part_index,
        variant.part_count,
        variant.is_default_fallback,
    );
    if !variant.requires.is_empty() {
        buf.push_str(",\"requires\":[");
        for (idx, feature) in variant.requires.iter().enumerate() {
            if idx > 0 {
                buf.push(',');
            }
            let _ = write!(buf, "{}", json_escape(feature));
        }
        buf.push(']');
    }
    if let Some(quality) = variant.quality {
        let _ = write!(buf, ",\"quality\":{}", json_escape(quality.as_str()));
    }
    if let Some(anchor_op_id) = &variant.anchor_op_id {
        let _ = write!(buf, ",\"anchorOpId\":{}", json_escape(anchor_op_id));
    }
    if let Some(local_paint_order) = variant.local_paint_order {
        let _ = write!(buf, ",\"localPaintOrder\":{}", local_paint_order);
    }
    buf.push('}');
}

fn write_group_kind(buf: &mut String, group_kind: &GroupKind) {
    match group_kind {
        GroupKind::Generic => buf.push_str("{\"kind\":\"generic\"}"),
        GroupKind::MasterPage => buf.push_str("{\"kind\":\"masterPage\"}"),
        GroupKind::Header => buf.push_str("{\"kind\":\"header\"}"),
        GroupKind::Footer => buf.push_str("{\"kind\":\"footer\"}"),
        GroupKind::Body => buf.push_str("{\"kind\":\"body\"}"),
        GroupKind::Column(index) => {
            let _ = write!(buf, "{{\"kind\":\"column\",\"index\":{}}}", index);
        }
        GroupKind::FootnoteArea => buf.push_str("{\"kind\":\"footnoteArea\"}"),
        GroupKind::TextLine(line) => {
            let _ = write!(
                buf,
                "{{\"kind\":\"textLine\",\"lineHeight\":{:.3},\"baseline\":{:.3}}}",
                line.line_height, line.baseline
            );
        }
        GroupKind::Table(table) => {
            let _ = write!(
                buf,
                "{{\"kind\":\"table\",\"rowCount\":{},\"colCount\":{},\"borderFillId\":{}}}",
                table.row_count, table.col_count, table.border_fill_id
            );
        }
        GroupKind::TableCell(cell) => {
            let _ = write!(
                buf,
                "{{\"kind\":\"tableCell\",\"row\":{},\"col\":{},\"rowSpan\":{},\"colSpan\":{},\"borderFillId\":{},\"textDirection\":{},\"clip\":{}",
                cell.row,
                cell.col,
                cell.row_span,
                cell.col_span,
                cell.border_fill_id,
                cell.text_direction,
                cell.clip
            );
            if let Some(index) = cell.model_cell_index {
                let _ = write!(buf, ",\"modelCellIndex\":{}", index);
            }
            if let Some((start, end)) = cell.model_para_range {
                let _ = write!(buf, ",\"modelParaRange\":[{start},{end}]");
            }
            buf.push('}');
        }
        GroupKind::TextBox => buf.push_str("{\"kind\":\"textBox\"}"),
        GroupKind::Group(group) => {
            buf.push_str("{\"kind\":\"group\"");
            if let Some([a, b, c, d, e, f]) = group.paint_transform {
                let _ = write!(buf, ",\"paintTransform\":[{a},{b},{c},{d},{e},{f}]");
            }
            if let Some(section_index) = group.section_index {
                let _ = write!(buf, ",\"sectionIndex\":{}", section_index);
            }
            if let Some(para_index) = group.para_index {
                let _ = write!(buf, ",\"paraIndex\":{}", para_index);
            }
            if let Some(control_index) = group.control_index {
                let _ = write!(buf, ",\"controlIndex\":{}", control_index);
            }
            buf.push('}');
        }
    }
}

fn cache_hint_str(value: CacheHint) -> &'static str {
    match value {
        CacheHint::None => "none",
        CacheHint::StaticSubtree => "staticSubtree",
        CacheHint::PreferRaster => "preferRaster",
        CacheHint::PreferVectorRecording => "preferVectorRecording",
    }
}

fn clip_kind_str(value: ClipKind) -> &'static str {
    match value {
        ClipKind::Body => "body",
        ClipKind::TableCell => "tableCell",
        ClipKind::TextBox => "textBox",
        ClipKind::Generic => "generic",
        ClipKind::PrintBitmapFill => "printBitmapFill",
    }
}

// 원문 스타일은 보존하고 표시 크기만 paintStyle에 전달한다.
fn write_text_paint_style(buf: &mut String, style: &TextStyle) {
    if style.print_ink_font_size.is_some() {
        let mut paint = style.clone();
        paint.font_size = style.effective_font_size();
        write_text_style(buf, &paint);
    } else {
        write_text_style(buf, style);
    }
}

fn write_text_style(buf: &mut String, style: &TextStyle) {
    buf.push('{');
    let _ = write!(
        buf,
        "\"fontFamily\":{},\"fontSize\":{:.3},\"color\":{},\"bold\":{},\"italic\":{},\"ratio\":{:.6},\"underline\":{},\"underlineShape\":{},\"strikethrough\":{},\"strikeShape\":{},\"outlineType\":{},\"shadowType\":{},\"shadowColor\":{},\"shadowOffsetX\":{:.3},\"shadowOffsetY\":{:.3},\"emboss\":{},\"engrave\":{},\"superscript\":{},\"subscript\":{},\"underlineColor\":{},\"strikeColor\":{},\"shadeColor\":{},\"emphasisDot\":{}",
        json_escape(&style.font_family),
        style.font_size,
        json_escape(&color_ref_to_css(style.color)),
        style.bold,
        style.italic,
        style.ratio,
        json_escape(underline_type_str(style.underline)),
        style.underline_shape,
        style.strikethrough,
        style.strike_shape,
        style.outline_type,
        style.shadow_type,
        json_escape(&color_ref_to_css(style.shadow_color)),
        style.shadow_offset_x,
        style.shadow_offset_y,
        style.emboss,
        style.engrave,
        style.superscript,
        style.subscript,
        json_escape(&color_ref_to_css(style.underline_color)),
        json_escape(&color_ref_to_css(style.strike_color)),
        json_escape(&color_ref_to_css(style.shade_color)),
        style.emphasis_dot,
    );
    if style.kerning {
        buf.push_str(",\"kerning\":true");
    }
    if let Some(paint) = style.text_paint {
        buf.push_str(",\"textPaint\":");
        buf.push_str(&serde_json::to_string(&paint).expect("finite resolved text paint"));
    } else {
        write_char_outline_stroke(buf, style.outline_type);
    }
    write_synthetic_italic_skew(buf, style.italic);
    if let Some(layout) = &style.bidi_layout {
        buf.push_str(",\"bidiLayout\":");
        buf.push_str(&serde_json::to_string(layout).expect("방향 결과의 유한 좌표"));
    }
    style.script_metrics.write_json(
        buf,
        style.font_size,
        style.superscript,
        style.subscript,
        style.font_position,
    );
    super::text_shadow::write_offsets_json(
        buf,
        style.shadow_type,
        style.continuous_shadow.as_ref(),
    );
    super::text_relief::write_json(
        buf,
        style.emboss,
        style.engrave,
        style
            .script_metrics
            .font_size(style.font_size, style.superscript, style.subscript),
    );
    buf.push('}');
}

fn write_paint_text_style(buf: &mut String, style: &PaintTextStyle) {
    buf.push('{');
    let _ = write!(
        buf,
        "\"fontFamily\":{},\"fontSize\":{:.3},\"color\":{},\"bold\":{},\"italic\":{},\"ratio\":{:.6},\"underline\":{},\"underlineShape\":{},\"strikethrough\":{},\"strikeShape\":{},\"outlineType\":{},\"shadowType\":{},\"shadowColor\":{},\"shadowOffsetX\":{:.3},\"shadowOffsetY\":{:.3},\"emboss\":{},\"engrave\":{},\"superscript\":{},\"subscript\":{},\"underlineColor\":{},\"strikeColor\":{},\"shadeColor\":{},\"emphasisDot\":{}",
        json_escape(&style.font_family),
        style.font_size,
        json_escape(&color_ref_to_css(style.color)),
        style.bold,
        style.italic,
        style.ratio,
        json_escape(underline_type_str(style.underline)),
        style.underline_shape,
        style.strikethrough,
        style.strike_shape,
        style.outline_type,
        style.shadow_type,
        json_escape(&color_ref_to_css(style.shadow_color)),
        style.shadow_offset_x,
        style.shadow_offset_y,
        style.emboss,
        style.engrave,
        style.superscript,
        style.subscript,
        json_escape(&color_ref_to_css(style.underline_color)),
        json_escape(&color_ref_to_css(style.strike_color)),
        json_escape(&color_ref_to_css(style.shade_color)),
        style.emphasis_dot,
    );
    if let Some(paint) = style.text_paint {
        buf.push_str(",\"textPaint\":");
        buf.push_str(&serde_json::to_string(&paint).expect("finite resolved text paint"));
    } else {
        write_char_outline_stroke(buf, style.outline_type);
    }
    write_synthetic_italic_skew(buf, style.italic);
    style.script_metrics.write_json(
        buf,
        style.font_size,
        style.superscript,
        style.subscript,
        style.font_position,
    );
    super::text_shadow::write_offsets_json(
        buf,
        style.shadow_type,
        style.continuous_shadow.as_ref(),
    );
    super::text_relief::write_json(
        buf,
        style.emboss,
        style.engrave,
        style
            .script_metrics
            .font_size(style.font_size, style.superscript, style.subscript),
    );
    buf.push('}');
}

// Native·SVG·Canvas2D가 쓰는 같은 pen 결과를 CanvasKit에도 전달한다.
// 소비자가 종류 번호에서 다시 굵기·반복 구간을 추측하지 않는다.
fn write_char_outline_stroke(buf: &mut String, outline_type: u8) {
    let Some((width, intervals)) = crate::renderer::char_outline_stroke(outline_type) else {
        return;
    };
    let _ = write!(
        buf,
        ",\"outlineStroke\":{{\"width\":{width},\"intervals\":["
    );
    for (index, value) in intervals.iter().enumerate() {
        if index > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{value}");
    }
    buf.push_str("]}");
}

fn write_synthetic_italic_skew(buf: &mut String, italic: bool) {
    if italic {
        let _ = write!(
            buf,
            ",\"syntheticItalicSkew\":{:.6}",
            crate::renderer::text_transform::SYNTHETIC_ITALIC_SKEW,
        );
    }
}

fn write_text_positions(buf: &mut String, run: &TextRunNode) {
    write_text_positions_for_text(buf, run, &run.text);
}

fn write_text_positions_for_text(buf: &mut String, run: &TextRunNode, text: &str) {
    let positions = run.replay_positions_for(text);
    write_position_values(buf, &positions);
}

fn write_position_values(buf: &mut String, positions: &[f64]) {
    buf.push('[');
    for (idx, position) in positions.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{:.3}", position);
    }
    buf.push(']');
}

fn write_bounded_text_positions(buf: &mut String, text: &str, style: &TextStyle) -> bool {
    let (prefix, complete) = bounded_text_prefix(text);
    let positions = compute_char_positions(&prefix, style);
    write_position_values(buf, &positions);
    complete
}

/// CanvasKit도 Native와 같은 기호의 기준선 상대 좌표를 쓴다. 표시 문자(예: ·)로
/// 기호를 재판정하거나 글꼴마다 다른 대체 글리프를 사용하지 않는다.
fn write_symbol_ink(buf: &mut String, run: &TextRunNode, display: &str) {
    use crate::renderer::implicit_symbol::{advance_em, ink, InkShape};
    if !run.text.chars().any(|ch| advance_em(ch).is_some()) {
        return;
    }
    let source = run.metric_or_display_text();
    let Some(sources) = crate::renderer::implicit_symbol::sources(source, display, &run.style)
    else {
        return;
    };
    let mut first = true;
    for (index, &ch) in sources.iter().enumerate() {
        if advance_em(ch).is_none() {
            continue;
        }
        let Some((shape, cx, cy, rx, ry)) = ink(Some(&sources), index, &run.style) else {
            continue;
        };
        let (kind, detail) = match shape {
            InkShape::Ellipse => ("ellipse", 0.),
            InkShape::Rectangle => ("rectangle", 0.),
            InkShape::Ring { inner } => ("ring", inner),
            InkShape::Frame { inner, .. } => ("frame", inner),
            InkShape::ShadowedFrame { shadow_above } => {
                ("shadowedFrame", f64::from(u8::from(shadow_above)))
            }
            InkShape::CircledRightArrow => ("circledRightArrow", 0.),
            InkShape::Diamond => {
                let [_, _, right, _] =
                    crate::renderer::implicit_symbol::diamond_vertices(cx, cy, rx, ry);
                ("diamond", right.0 - cx)
            }
        };
        if first {
            buf.push_str(",\"symbolInk\":[");
            first = false;
        } else {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "[{index},\"{kind}\",{cx:.6},{cy:.6},{rx:.6},{ry:.6},{detail:.6}]"
        );
    }
    if !first {
        buf.push(']');
    }
}

fn display_text_for_text_run(run: &TextRunNode) -> Option<String> {
    let display_text = expand_pua_render_text_in_style(run.display_or_text(), &run.style);
    (display_text != run.text.as_str()).then_some(display_text)
}

fn write_tab_leaders(buf: &mut String, leaders: &[TabLeaderInfo]) {
    buf.push('[');
    for (idx, leader) in leaders.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "{{\"startX\":{:.3},\"endX\":{:.3},\"fillType\":{}}}",
            leader.start_x, leader.end_x, leader.fill_type
        );
    }
    buf.push(']');
}

fn write_clamped_tab_leaders(buf: &mut String, run: &TextRunNode) -> bool {
    let (display_text, text_complete) = bounded_display_text_for_run(run);
    let positions = run.replay_positions_prefix_for(run.display_or_text(), &display_text);
    let (font_size, _) = effective_text_font_size_and_baseline(run);
    let leaders_complete =
        run.style.tab_leaders.len() <= crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN;
    buf.push('[');
    for (idx, leader) in run
        .style
        .tab_leaders
        .iter()
        .take(crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN)
        .enumerate()
    {
        if idx > 0 {
            buf.push(',');
        }
        let end_x = clamp_tab_leader_end_x(&display_text, &positions, leader, font_size);
        let _ = write!(
            buf,
            "{{\"startX\":{:.3},\"endX\":{:.3},\"fillType\":{}",
            leader.start_x, end_x, leader.fill_type
        );
        if leader.fill_type == 3 {
            if let Some(dots) = crate::renderer::tab_leader::dot_geometry(
                &run.style.font_family,
                font_size,
                leader.start_x,
                end_x,
            ) {
                let _ = write!(buf, ",\"dotRadius\":{:.6},\"dotCenters\":[", dots.radius);
                for (index, center) in dots.centers.iter().enumerate() {
                    if index != 0 {
                        buf.push(',');
                    }
                    let _ = write!(buf, "{:.6}", center);
                }
                buf.push(']');
            }
        }
        buf.push('}');
    }
    buf.push(']');
    text_complete && leaders_complete
}

fn write_text_control_marks(buf: &mut String, bbox: BoundingBox, run: &TextRunNode) -> bool {
    let (bounded_text, mut complete) = bounded_text_prefix(&run.text);
    let positions = run.replay_positions_prefix_for(&run.text, &bounded_text);
    let font_size = run.style.effective_font_size();
    let mark_font_size = (font_size * 0.5).max(1.0);
    let has_end_mark = run.is_para_end || run.is_line_break_end;
    let inline_limit =
        crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN.saturating_sub(has_end_mark as usize);
    let mut inline_count = 0usize;
    let mut wrote = false;
    buf.push('[');

    if run.field_marker == FieldMarkerType::None {
        for (index, ch) in bounded_text.chars().enumerate() {
            let (kind, glyph, x, size) = match ch {
                ' ' => {
                    let current_x = positions
                        .get(index)
                        .copied()
                        .unwrap_or_else(|| positions.last().copied().unwrap_or(0.0));
                    let next_x = positions.get(index + 1).copied().unwrap_or(bbox.width);
                    (
                        "space",
                        "\u{2228}",
                        (current_x + next_x) / 2.0 - mark_font_size * 0.25,
                        mark_font_size,
                    )
                }
                '\t' => (
                    "tab",
                    "\u{2192}",
                    positions
                        .get(index)
                        .copied()
                        .unwrap_or_else(|| positions.last().copied().unwrap_or(0.0)),
                    mark_font_size,
                ),
                _ => continue,
            };
            if inline_count >= inline_limit {
                complete = false;
                continue;
            }
            if wrote {
                buf.push(',');
            }
            let _ = write!(
                buf,
                "{{\"kind\":{},\"text\":{},\"x\":{:.3},\"y\":0.000,\"fontSize\":{:.3}}}",
                json_escape(kind),
                json_escape(glyph),
                x,
                size,
            );
            wrote = true;
            inline_count += 1;
        }
    }

    if run.is_para_end || run.is_line_break_end {
        if wrote {
            buf.push(',');
        }
        let (kind, glyph) = if run.is_line_break_end {
            ("lineBreakEnd", "\u{2193}")
        } else {
            ("paragraphEnd", "\u{21B5}")
        };
        let x = if run.text.is_empty() { 0.0 } else { bbox.width };
        let _ = write!(
            buf,
            "{{\"kind\":{},\"text\":{},\"x\":{:.3},\"y\":0.000,\"fontSize\":{:.3}}}",
            json_escape(kind),
            json_escape(glyph),
            x,
            font_size,
        );
    }
    buf.push(']');
    complete
}

fn write_field_marker(buf: &mut String, marker: FieldMarkerType) {
    match marker {
        FieldMarkerType::None => buf.push_str("{\"kind\":\"none\"}"),
        FieldMarkerType::FieldBegin => buf.push_str("{\"kind\":\"fieldBegin\"}"),
        FieldMarkerType::FieldEnd => buf.push_str("{\"kind\":\"fieldEnd\"}"),
        FieldMarkerType::FieldBeginEnd => buf.push_str("{\"kind\":\"fieldBeginEnd\"}"),
        FieldMarkerType::ShapeMarker(index) => {
            let _ = write!(
                buf,
                "{{\"kind\":\"shapeMarker\",\"controlIndex\":{}}}",
                index
            );
        }
    }
}

fn field_marker_str(value: FieldMarkerType) -> &'static str {
    match value {
        FieldMarkerType::None => "none",
        FieldMarkerType::FieldBegin => "fieldBegin",
        FieldMarkerType::FieldEnd => "fieldEnd",
        FieldMarkerType::FieldBeginEnd => "fieldBeginEnd",
        FieldMarkerType::ShapeMarker(_) => "shapeMarker",
    }
}

fn write_overlap_glyph(buf: &mut String, glyph: &crate::renderer::char_overlap::Glyph) {
    buf.push_str("{\"type\":\"textRun\",\"bbox\":");
    write_bbox(buf, glyph.bbox);
    let _ = write!(buf, ",\"text\":{},\"baseline\":{:.3},\"rotation\":0,\"isVertical\":false,\"positions\":[0,{:.3}],\"style\":",
        json_escape(&glyph.run.text),glyph.run.baseline,glyph.bbox.width);
    write_text_style(buf, &glyph.run.style);
    buf.push('}');
}

fn write_overlap_composition(buf: &mut String, plan: &crate::renderer::char_overlap::Projection) {
    let _ = write!(buf, "{{\"reversed\":{},\"border\":", plan.reversed);
    if let Some(border) = &plan.border {
        write_overlap_glyph(buf, border);
    } else {
        buf.push_str("null");
    }
    buf.push_str(",\"interior\":[");
    for (i, glyph) in plan.interior.iter().enumerate() {
        if i > 0 {
            buf.push(',');
        }
        write_overlap_glyph(buf, glyph);
    }
    buf.push_str("]}");
}

fn write_char_overlap(
    buf: &mut String,
    overlap: Option<&crate::renderer::composer::CharOverlapInfo>,
) {
    if let Some(overlap) = overlap {
        let _ = write!(
            buf,
            "{{\"borderType\":{},\"innerCharSize\":{}}}",
            overlap.border_type, overlap.inner_char_size
        );
    } else {
        buf.push_str("null");
    }
}

fn text_orientation_str(run: &TextRunNode) -> &'static str {
    if !run.is_vertical {
        "horizontal"
    } else if run.rotation.abs() > f64::EPSILON {
        "vertical-sideways"
    } else {
        "vertical-upright"
    }
}

fn text_projection_kind_str(run: &TextRunNode) -> &'static str {
    if run.char_overlap.is_some() {
        "syntheticVisual"
    } else if run.field_marker != FieldMarkerType::None {
        "fieldProjection"
    } else if run.text.is_empty() && (run.is_para_end || run.is_line_break_end) {
        "controlProjection"
    } else {
        "verbatim"
    }
}

fn write_text_legacy_visuals(
    buf: &mut String,
    run: &TextRunNode,
    leaf_visuals: &LeafTextVisualOps,
) {
    let has_decorations = run.style.underline != UnderlineType::None
        || run.style.strikethrough
        || run.style.emphasis_dot > 0;
    if run.char_overlap.is_none()
        && !leaf_visuals.control_marks
        && run.style.tab_leaders.is_empty()
        && !has_decorations
    {
        return;
    }

    buf.push_str(",\"legacyVisuals\":{");
    let mut wrote = false;
    if run.char_overlap.is_some() {
        let state = if leaf_visuals.char_overlap {
            "mirror"
        } else {
            "canonical"
        };
        let _ = write!(buf, "\"charOverlap\":{}", json_escape(state));
        wrote = true;
    }
    if leaf_visuals.control_marks {
        if wrote {
            buf.push(',');
        }
        buf.push_str("\"controlMarks\":\"mirror\"");
        wrote = true;
    }
    if !run.style.tab_leaders.is_empty() {
        if wrote {
            buf.push(',');
        }
        let state = if leaf_visuals.tab_leaders {
            "mirror"
        } else {
            "canonical"
        };
        let _ = write!(buf, "\"tabLeaders\":{}", json_escape(state));
        wrote = true;
    }
    if has_decorations {
        if wrote {
            buf.push(',');
        }
        let state = if leaf_visuals.decorations {
            "mirror"
        } else {
            "canonical"
        };
        let _ = write!(buf, "\"decorations\":{}", json_escape(state));
    }
    buf.push('}');
}

fn write_text_run_placement(buf: &mut String, bbox: BoundingBox, run: &TextRunNode) {
    let radians = run.rotation.to_radians();
    let (sin, cos) = radians.sin_cos();
    let local_origin_x = -bbox.width / 2.0;
    let local_origin_y = -bbox.height / 2.0 + run.baseline;
    let center_x = bbox.x + bbox.width / 2.0;
    let center_y = bbox.y + bbox.height / 2.0;
    let _ = write!(
        buf,
        "{{\"runToPage\":{{\"a\":{:.6},\"b\":{:.6},\"c\":{:.6},\"d\":{:.6},\"e\":{:.6},\"f\":{:.6}}},\"baselineY\":0.000000}}",
        cos,
        sin,
        -sin,
        cos,
        center_x + cos * local_origin_x - sin * local_origin_y,
        center_y + sin * local_origin_x + cos * local_origin_y,
    );
}

fn write_text_run_placement_value(buf: &mut String, placement: crate::paint::TextRunPlacement) {
    buf.push_str("{\"runToPage\":");
    write_affine_transform(buf, placement.run_to_page);
    let _ = write!(buf, ",\"baselineY\":{:.6}}}", placement.baseline_y);
}

fn write_affine_transform(buf: &mut String, transform: LayerAffineTransform) {
    let _ = write!(
        buf,
        "{{\"a\":{:.6},\"b\":{:.6},\"c\":{:.6},\"d\":{:.6},\"e\":{:.6},\"f\":{:.6}}}",
        transform.a, transform.b, transform.c, transform.d, transform.e, transform.f,
    );
}

fn write_text_clusters(buf: &mut String, run: &TextRunNode) {
    let positions = run.replay_positions_for(&run.text);
    let mut utf16_start = 0_u32;
    let chars = run
        .text
        .char_indices()
        .map(|(offset, ch)| (offset as u32, ch))
        .collect::<Vec<_>>();

    buf.push('[');
    for (idx, (utf8_start, ch)) in chars.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let utf8_end = chars
            .get(idx + 1)
            .map_or(run.text.len() as u32, |(next, _)| *next);
        let utf16_end = utf16_start + ch.len_utf16() as u32;
        let origin_x = positions.get(idx).copied().unwrap_or_default();
        let projection = text_projection_kind_str(run);
        buf.push_str("{\"sourceRangeUtf8\":");
        write_text_source_range(buf, TextSourceRange::new(*utf8_start, utf8_end));
        buf.push_str(",\"textRangeUtf8\":");
        write_text_source_range(buf, TextSourceRange::new(*utf8_start, utf8_end));
        buf.push_str(",\"textRangeUtf16\":");
        write_text_source_range(buf, TextSourceRange::new(utf16_start, utf16_end));
        let _ = write!(
            buf,
            ",\"projection\":{},\"origin\":{{\"x\":{:.6},\"y\":0.000000}}",
            json_escape(projection),
            origin_x
        );
        if let Some(next_x) = positions.get(idx + 1) {
            let _ = write!(
                buf,
                ",\"advance\":{{\"dx\":{:.6},\"dy\":0.000000}}",
                next_x - origin_x
            );
        }
        if run.char_overlap.is_some() {
            buf.push_str(",\"flags\":[\"specialVisual\",\"notShapingCandidate\"]");
        }
        buf.push('}');
        utf16_start = utf16_end;
    }
    buf.push(']');
}

fn write_shape_key(buf: &mut String, shape_key: &ShapeKey) {
    buf.push_str("{\"fontInstance\":{");
    let instance = &shape_key.font_instance;
    let _ = write!(
        buf,
        "\"faceKey\":{},\"sizePx\":{:.6},\"syntheticBold\":{},\"syntheticItalic\":{}",
        json_escape(&instance.face_key.0),
        instance.size_px,
        instance.synthetic_bold,
        instance.synthetic_italic,
    );
    buf.push_str(",\"variations\":[");
    for (idx, axis) in instance.variations.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "{{\"tag\":{},\"value\":{:.6}}}",
            json_escape(&axis.tag),
            axis.value
        );
    }
    buf.push_str("]}");
    let _ = write!(
        buf,
        ",\"direction\":{},\"writingMode\":{},\"shapingEngine\":{},\"fallbackPolicy\":{}",
        json_escape(shape_key.direction.as_str()),
        json_escape(shape_key.writing_mode.as_str()),
        json_escape(&shape_key.shaping_engine.0),
        json_escape(&shape_key.fallback_policy.0),
    );
    if let Some(script) = &shape_key.script {
        let _ = write!(buf, ",\"script\":{}", json_escape(&script.0));
    }
    if let Some(language) = &shape_key.language {
        let _ = write!(buf, ",\"language\":{}", json_escape(&language.0));
    }
    buf.push_str(",\"features\":[");
    for (idx, feature) in shape_key.features.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "{{\"tag\":{},\"enabled\":{}",
            json_escape(&feature.tag),
            feature.enabled
        );
        if let Some(value) = feature.value {
            let _ = write!(buf, ",\"value\":{}", value);
        }
        buf.push('}');
    }
    buf.push_str("]}");
}

fn write_points(buf: &mut String, points: &[LayerPoint]) {
    buf.push('[');
    for (idx, point) in points.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{{\"x\":{:.6},\"y\":{:.6}}}", point.x, point.y);
    }
    buf.push(']');
}

fn write_vectors(buf: &mut String, vectors: &[LayerVector]) {
    buf.push('[');
    for (idx, vector) in vectors.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{{\"dx\":{:.6},\"dy\":{:.6}}}", vector.dx, vector.dy);
    }
    buf.push(']');
}

fn write_glyph_clusters(buf: &mut String, clusters: &[GlyphCluster]) {
    buf.push('[');
    for (idx, cluster) in clusters.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        buf.push('{');
        buf.push_str("\"sourceRangeUtf8\":");
        write_text_source_range(buf, cluster.source_range_utf8);
        if let Some(range) = cluster.source_range_utf16 {
            buf.push_str(",\"sourceRangeUtf16\":");
            write_text_source_range(buf, range);
        }
        if let Some(range) = cluster.text_range_utf8 {
            buf.push_str(",\"textRangeUtf8\":");
            write_text_source_range(buf, range);
        }
        let _ = write!(
            buf,
            ",\"glyphRange\":{{\"start\":{},\"end\":{}}}",
            cluster.glyph_range.start, cluster.glyph_range.end
        );
        if !cluster.flags.is_empty() {
            buf.push_str(",\"flags\":[");
            for (flag_idx, flag) in cluster.flags.iter().enumerate() {
                if flag_idx > 0 {
                    buf.push(',');
                }
                let _ = write!(buf, "{}", json_escape(flag.as_str()));
            }
            buf.push(']');
        }
        buf.push('}');
    }
    buf.push(']');
}

fn write_glyph_outline_paths(buf: &mut String, paths: &[LayerGlyphOutlinePath]) {
    buf.push('[');
    for (idx, path) in paths.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{{\"glyphId\":{},\"sourceRangeUtf8\":", path.glyph_id);
        write_text_source_range(buf, path.source_range_utf8);
        let _ = write!(
            buf,
            ",\"glyphRange\":{{\"start\":{},\"end\":{}}},\"fillRule\":{}",
            path.glyph_range.start,
            path.glyph_range.end,
            json_escape(path.fill_rule.as_str())
        );
        buf.push_str(",\"commands\":");
        write_path_commands(buf, &path.commands);
        buf.push('}');
    }
    buf.push(']');
}

fn write_glyph_outline_stroke(buf: &mut String, stroke: &GlyphOutlineStrokeStyle) {
    let _ = write!(
        buf,
        "{{\"color\":{},\"width\":{:.6},\"join\":{},\"cap\":{},\"miterLimit\":{:.6},\"paintOrder\":{},\"strictSubset\":{}}}",
        json_escape(&color_ref_to_css(stroke.color)),
        stroke.width,
        json_escape(stroke.join.as_str()),
        json_escape(stroke.cap.as_str()),
        stroke.miter_limit,
        json_escape(stroke.paint_order.as_str()),
        stroke.is_strict_subset()
    );
}

fn write_color_layers_payload(buf: &mut String, payload: &ColorLayersPayload) {
    let _ = write!(
        buf,
        "{{\"colorFormat\":{}",
        json_escape(payload.color_format.as_str())
    );
    if let Some(source_font_ref) = &payload.source_font_ref {
        buf.push_str(",\"sourceFontRef\":");
        write_font_color_glyph_ref(buf, source_font_ref);
    }
    if let Some(palette_ref) = &payload.palette_ref {
        buf.push_str(",\"paletteRef\":");
        write_palette_ref(buf, palette_ref);
    }
    buf.push_str(",\"layers\":");
    write_color_layer_nodes(buf, &payload.layers);
    if let Some(graph) = &payload.paint_graph {
        buf.push_str(",\"paintGraph\":");
        write_color_paint_graph(buf, graph);
    }
    if let Some(range) = payload.source_range_utf8 {
        buf.push_str(",\"sourceRangeUtf8\":");
        write_text_source_range(buf, range);
    }
    if let Some(range) = payload.glyph_range {
        let _ = write!(
            buf,
            ",\"glyphRange\":{{\"start\":{},\"end\":{}}}",
            range.start, range.end
        );
    }
    let _ = write!(
        buf,
        ",\"colrv0ResolvedLayerContract\":{},\"colrv1Stage1GraphContract\":{},\"colrv1SupportedGraphContract\":{}",
        payload.has_colrv0_resolved_layer_contract(),
        payload.has_colrv1_supported_graph_contract(),
        payload.has_colrv1_supported_graph_contract()
    );
    buf.push('}');
}

fn write_color_layer_nodes(buf: &mut String, layers: &[ColorLayerNode]) {
    buf.push('[');
    for (idx, layer) in layers.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        buf.push('{');
        if let Some(layer_index) = layer.layer_index {
            let _ = write!(buf, "\"layerIndex\":{}", layer_index);
        } else {
            buf.push_str("\"layerIndex\":null");
        }
        if let Some(glyph_id) = layer.glyph_id {
            let _ = write!(buf, ",\"glyphId\":{}", glyph_id);
        }
        if let Some(range) = layer.glyph_range {
            let _ = write!(
                buf,
                ",\"glyphRange\":{{\"start\":{},\"end\":{}}}",
                range.start, range.end
            );
        }
        if let Some(range) = layer.source_range_utf8 {
            buf.push_str(",\"sourceRangeUtf8\":");
            write_text_source_range(buf, range);
        }
        if let Some(source_font_ref) = &layer.source_font_ref {
            buf.push_str(",\"sourceFontRef\":");
            write_font_color_glyph_ref(buf, source_font_ref);
        }
        if let Some(commands) = &layer.commands {
            buf.push_str(",\"commands\":");
            write_path_commands(buf, commands);
        }
        if let Some(fill) = &layer.fill {
            buf.push_str(",\"fill\":");
            write_resolved_color(buf, fill);
        }
        if let Some(fill_rule) = layer.fill_rule {
            let _ = write!(buf, ",\"fillRule\":{}", json_escape(fill_rule.as_str()));
        }
        if let Some(palette_index) = layer.palette_index {
            let _ = write!(buf, ",\"paletteIndex\":{}", palette_index);
        }
        if let Some(color) = layer.color {
            let _ = write!(buf, ",\"color\":{}", json_escape(&color_ref_to_css(color)));
        }
        if let Some(opacity) = layer.opacity {
            let _ = write!(buf, ",\"opacity\":{:.6}", opacity);
        }
        if let Some(transform) = layer.transform_to_run {
            buf.push_str(",\"transformToRun\":");
            write_affine_transform(buf, transform);
        }
        buf.push('}');
    }
    buf.push(']');
}

fn write_color_paint_graph(buf: &mut String, graph: &ColorPaintGraphPayload) {
    let _ = write!(buf, "{{\"rootNodeId\":{},\"nodes\":[", graph.root_node_id);
    for (idx, node) in graph.nodes.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        write_color_paint_graph_node(buf, node);
    }
    buf.push_str("]}");
}

fn write_color_paint_graph_node(buf: &mut String, node: &ColorPaintGraphNode) {
    let _ = write!(
        buf,
        "{{\"nodeId\":{},\"kind\":{}",
        node.node_id,
        json_escape(node.kind.as_str())
    );
    if let Some(solid) = &node.solid_path {
        buf.push_str(",\"solidPath\":");
        write_color_paint_solid_path_node(buf, solid);
    }
    if let Some(gradient_path) = &node.linear_gradient_path {
        buf.push_str(",\"linearGradientPath\":");
        write_color_paint_linear_gradient_path_node(buf, gradient_path);
    }
    if let Some(gradient_path) = &node.radial_gradient_path {
        buf.push_str(",\"radialGradientPath\":");
        write_color_paint_radial_gradient_path_node(buf, gradient_path);
    }
    if let Some(gradient_path) = &node.sweep_gradient_path {
        buf.push_str(",\"sweepGradientPath\":");
        write_color_paint_sweep_gradient_path_node(buf, gradient_path);
    }
    if let Some(transform) = &node.transform {
        buf.push_str(",\"transform\":");
        write_color_paint_transform_node(buf, transform);
    }
    if let Some(composite) = &node.composite {
        let _ = write!(
            buf,
            ",\"composite\":{{\"sourceNodeId\":{},\"backdropNodeId\":{},\"mode\":{}}}",
            composite.source_node_id,
            composite.backdrop_node_id,
            json_escape(composite.mode.as_str())
        );
    }
    if let Some(clip) = &node.clip {
        let _ = write!(
            buf,
            ",\"clip\":{{\"childNodeId\":{},\"clipCommands\":",
            clip.child_node_id
        );
        write_path_commands(buf, &clip.clip_commands);
        let _ = write!(
            buf,
            ",\"fillRule\":{}}}",
            json_escape(clip.fill_rule.as_str())
        );
    }
    if let Some(range) = node.source_range_utf8 {
        buf.push_str(",\"sourceRangeUtf8\":");
        write_text_source_range(buf, range);
    }
    if let Some(range) = node.glyph_range {
        let _ = write!(
            buf,
            ",\"glyphRange\":{{\"start\":{},\"end\":{}}}",
            range.start, range.end
        );
    }
    if let Some(source_font_ref) = &node.source_font_ref {
        buf.push_str(",\"sourceFontRef\":");
        write_font_color_glyph_ref(buf, source_font_ref);
    }
    buf.push('}');
}

fn write_color_paint_solid_path_node(
    buf: &mut String,
    solid: &crate::paint::ColorPaintSolidPathNode,
) {
    buf.push_str("{\"commands\":");
    write_path_commands(buf, &solid.commands);
    buf.push_str(",\"fill\":");
    write_resolved_color(buf, &solid.fill);
    let _ = write!(
        buf,
        ",\"fillRule\":{}",
        json_escape(solid.fill_rule.as_str())
    );
    if let Some(source_glyph_id) = solid.source_glyph_id {
        let _ = write!(buf, ",\"sourceGlyphId\":{}", source_glyph_id);
    }
    if let Some(palette_index) = solid.palette_index {
        let _ = write!(buf, ",\"paletteIndex\":{}", palette_index);
    }
    buf.push('}');
}

fn write_color_gradient_stops(buf: &mut String, stops: &[crate::paint::ColorGradientStop]) {
    buf.push('[');
    for (idx, stop) in stops.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{{\"offset\":{:.6}", stop.offset);
        buf.push_str(",\"color\":");
        write_resolved_color(buf, &stop.color);
        buf.push('}');
    }
    buf.push(']');
}

fn write_color_paint_linear_gradient_path_node(
    buf: &mut String,
    gradient_path: &crate::paint::ColorPaintLinearGradientPathNode,
) {
    buf.push_str("{\"commands\":");
    write_path_commands(buf, &gradient_path.commands);
    let _ = write!(
        buf,
        ",\"gradient\":{{\"x0\":{:.6},\"y0\":{:.6},\"x1\":{:.6},\"y1\":{:.6},\"stops\":",
        gradient_path.gradient.x0,
        gradient_path.gradient.y0,
        gradient_path.gradient.x1,
        gradient_path.gradient.y1
    );
    write_color_gradient_stops(buf, &gradient_path.gradient.stops);
    let _ = write!(
        buf,
        "}},\"fillRule\":{}",
        json_escape(gradient_path.fill_rule.as_str())
    );
    if let Some(source_glyph_id) = gradient_path.source_glyph_id {
        let _ = write!(buf, ",\"sourceGlyphId\":{}", source_glyph_id);
    }
    if let Some(palette_index) = gradient_path.palette_index {
        let _ = write!(buf, ",\"paletteIndex\":{}", palette_index);
    }
    buf.push('}');
}

fn write_color_paint_radial_gradient_path_node(
    buf: &mut String,
    gradient_path: &crate::paint::ColorPaintRadialGradientPathNode,
) {
    buf.push_str("{\"commands\":");
    write_path_commands(buf, &gradient_path.commands);
    let _ = write!(
        buf,
        ",\"gradient\":{{\"cx\":{:.6},\"cy\":{:.6},\"radius\":{:.6},\"stops\":",
        gradient_path.gradient.cx, gradient_path.gradient.cy, gradient_path.gradient.radius
    );
    write_color_gradient_stops(buf, &gradient_path.gradient.stops);
    let _ = write!(
        buf,
        "}},\"fillRule\":{}",
        json_escape(gradient_path.fill_rule.as_str())
    );
    if let Some(source_glyph_id) = gradient_path.source_glyph_id {
        let _ = write!(buf, ",\"sourceGlyphId\":{}", source_glyph_id);
    }
    if let Some(palette_index) = gradient_path.palette_index {
        let _ = write!(buf, ",\"paletteIndex\":{}", palette_index);
    }
    buf.push('}');
}

fn write_color_paint_sweep_gradient_path_node(
    buf: &mut String,
    gradient_path: &crate::paint::ColorPaintSweepGradientPathNode,
) {
    buf.push_str("{\"commands\":");
    write_path_commands(buf, &gradient_path.commands);
    let _ = write!(
        buf,
        ",\"gradient\":{{\"cx\":{:.6},\"cy\":{:.6},\"startAngleDegrees\":{:.6},\"endAngleDegrees\":{:.6},\"stops\":",
        gradient_path.gradient.cx,
        gradient_path.gradient.cy,
        gradient_path.gradient.start_angle_degrees,
        gradient_path.gradient.end_angle_degrees
    );
    write_color_gradient_stops(buf, &gradient_path.gradient.stops);
    let _ = write!(
        buf,
        "}},\"fillRule\":{}",
        json_escape(gradient_path.fill_rule.as_str())
    );
    if let Some(source_glyph_id) = gradient_path.source_glyph_id {
        let _ = write!(buf, ",\"sourceGlyphId\":{}", source_glyph_id);
    }
    if let Some(palette_index) = gradient_path.palette_index {
        let _ = write!(buf, ",\"paletteIndex\":{}", palette_index);
    }
    buf.push('}');
}

fn write_color_paint_transform_node(
    buf: &mut String,
    transform: &crate::paint::ColorPaintTransformNode,
) {
    let _ = write!(buf, "{{\"childNodeId\":{}", transform.child_node_id);
    buf.push_str(",\"transform\":");
    write_affine_transform(buf, transform.transform);
    buf.push('}');
}

fn write_bitmap_glyph_payload(buf: &mut String, payload: &BitmapGlyphPayload) {
    let _ = write!(
        buf,
        "{{\"imageRef\":{},\"sourceRangeUtf8\":",
        payload.image_ref.0
    );
    write_text_source_range(buf, payload.source_range_utf8);
    let _ = write!(
        buf,
        ",\"glyphRange\":{{\"start\":{},\"end\":{}}},\"placement\":",
        payload.glyph_range.start, payload.glyph_range.end
    );
    write_bbox(buf, payload.placement);
    let _ = write!(
        buf,
        ",\"alphaPremultiplied\":{},\"scalingPolicy\":{},\"filtering\":{},\"strictVisualContract\":{}",
        payload.alpha_premultiplied,
        json_escape(payload.scaling_policy.as_str()),
        json_escape(payload.filtering.as_str()),
        payload.has_strict_visual_contract()
    );
    if let Some(transform) = payload.transform_to_run {
        buf.push_str(",\"transformToRun\":");
        write_affine_transform(buf, transform);
    }
    buf.push('}');
}

fn write_svg_glyph_payload(buf: &mut String, payload: &SvgGlyphPayload) {
    let _ = write!(
        buf,
        "{{\"svgRef\":{},\"vectorResourceId\":{},\"sourceRangeUtf8\":",
        payload.svg_ref.0, payload.svg_ref.0
    );
    write_text_source_range(buf, payload.source_range_utf8);
    let _ = write!(
        buf,
        ",\"glyphRange\":{{\"start\":{},\"end\":{}}},\"viewBox\":",
        payload.glyph_range.start, payload.glyph_range.end
    );
    write_bbox(buf, payload.view_box);
    if let Some(em_box) = payload.font_em_box {
        buf.push_str(",\"fontEmBox\":");
        write_bbox(buf, em_box);
    }
    if let Some(size) = payload.intrinsic_size {
        let _ = write!(
            buf,
            ",\"intrinsicSize\":{{\"width\":{:.6},\"height\":{:.6}}}",
            size.dx, size.dy
        );
    }
    let _ = write!(
        buf,
        ",\"staticSanitized\":{},\"scriptAllowed\":{},\"animationAllowed\":{},\"externalResourcesAllowed\":{},\"interactivityAllowed\":{},\"staticSanitizedContract\":{}",
        payload.static_sanitized,
        payload.script_allowed,
        payload.animation_allowed,
        payload.external_resources_allowed,
        payload.interactivity_allowed,
        payload.has_static_sanitized_contract()
    );
    if let Some(transform) = payload.transform_to_run {
        buf.push_str(",\"transformToRun\":");
        write_affine_transform(buf, transform);
    }
    buf.push('}');
}

fn write_font_color_glyph_ref(buf: &mut String, value: &FontColorGlyphRef) {
    buf.push('{');
    let mut wrote = false;
    if let Some(face_key) = &value.face_key {
        let _ = write!(buf, "\"faceKey\":{}", json_escape(face_key));
        wrote = true;
    }
    if let Some(glyph_id) = value.glyph_id {
        if wrote {
            buf.push(',');
        }
        let _ = write!(buf, "\"glyphId\":{}", glyph_id);
        wrote = true;
    }
    if let Some(palette_index) = value.palette_index {
        if wrote {
            buf.push(',');
        }
        let _ = write!(buf, "\"paletteIndex\":{}", palette_index);
        wrote = true;
    }
    if let Some(color_format) = value.color_format {
        if wrote {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "\"colorFormat\":{}",
            json_escape(color_format.as_str())
        );
    }
    buf.push('}');
}

fn write_palette_ref(buf: &mut String, value: &PaletteRef) {
    buf.push('{');
    let mut wrote = false;
    if let Some(id) = &value.id {
        let _ = write!(buf, "\"id\":{}", json_escape(id));
        wrote = true;
    }
    if let Some(index) = value.index {
        if wrote {
            buf.push(',');
        }
        let _ = write!(buf, "\"index\":{}", index);
        wrote = true;
    }
    if let Some(cpal_digest) = &value.cpal_digest {
        if wrote {
            buf.push(',');
        }
        let _ = write!(buf, "\"cpalDigest\":{}", json_escape(cpal_digest));
    }
    buf.push('}');
}

fn write_resolved_color(buf: &mut String, color: &ResolvedColor) {
    buf.push('{');
    if let Some(color_space) = &color.color_space {
        let _ = write!(buf, "\"colorSpace\":{},", json_escape(color_space));
    }
    let _ = write!(
        buf,
        "\"rgba\":[{:.6},{:.6},{:.6},{:.6}]}}",
        color.rgba[0], color.rgba[1], color.rgba[2], color.rgba[3]
    );
}

fn write_glyph_transforms(buf: &mut String, transforms: &[GlyphTransform]) {
    buf.push('[');
    for (idx, transform) in transforms.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(
            buf,
            "{{\"xx\":{:.6},\"xy\":{:.6},\"yx\":{:.6},\"yy\":{:.6},\"tx\":{:.6},\"ty\":{:.6}}}",
            transform.xx, transform.xy, transform.yx, transform.yy, transform.tx, transform.ty
        );
    }
    buf.push(']');
}

fn write_glyph_run_diagnostics(buf: &mut String, diagnostics: &GlyphRunDiagnostics) {
    let _ = write!(
        buf,
        "{{\"quality\":{},\"replayEligibility\":{},\"strictVisualEligible\":{},\"maxOriginDeltaPx\":{:.6},\"maxAdvanceDeltaPx\":{:.6},\"maxResidualAfterAdjustmentPx\":{:.6},\"clusterMismatchCount\":{},\"missingGlyphCount\":{},\"usedFallbackFontCount\":{}",
        json_escape(diagnostics.quality.as_str()),
        json_escape(diagnostics.replay_eligibility.as_str()),
        diagnostics.strict_visual_eligible,
        diagnostics.max_origin_delta_px,
        diagnostics.max_advance_delta_px,
        diagnostics.max_residual_after_adjustment_px,
        diagnostics.cluster_mismatch_count,
        diagnostics.missing_glyph_count,
        diagnostics.used_fallback_font_count,
    );
    if let Some(reason) = &diagnostics.reason {
        let _ = write!(buf, ",\"reason\":{}", json_escape(reason));
    }
    buf.push('}');
}

fn write_text_decoration(
    buf: &mut String,
    kind: TextDecorationKind,
    run: &TextRunNode,
    trim_trailing_spaces: usize,
) {
    let (color, shape, underline, emphasis_dot) = match kind {
        TextDecorationKind::Underline => (
            // COLORREF 0 은 미지정이 아니라 검정 — svg.rs 와 같은 계약.
            run.style.underline_color,
            run.style.underline_shape,
            run.style.underline,
            0,
        ),
        TextDecorationKind::Strikethrough => (
            run.style.strike_color,
            run.style.strike_shape,
            UnderlineType::None,
            0,
        ),
        TextDecorationKind::EmphasisDot => (
            run.style.color,
            0,
            UnderlineType::None,
            run.style.emphasis_dot,
        ),
    };
    let (font_size, baseline) = effective_text_font_size_and_baseline(run);
    let (bounded_text, complete) = bounded_display_text_for_run(run);
    let positions = run.replay_positions_prefix_for(run.display_or_text(), &bounded_text);
    let trailing = bounded_text
        .chars()
        .rev()
        .take_while(|ch| *ch == ' ')
        .count();
    let trim = trim_trailing_spaces.min(trailing);
    let position_count = positions.len().saturating_sub(trim);
    let _ = write!(
        buf,
        "{{\"kind\":{},\"baseline\":{:.3},\"rotation\":{:.3},\"isVertical\":{},\"fontSize\":{:.3},\"ratio\":{:.6},\"color\":{},\"shape\":{},\"underline\":{},\"emphasisDot\":{},\"positions\":[",
        json_escape(kind.as_str()),
        baseline,
        run.rotation,
        run.is_vertical,
        font_size,
        run.style.ratio,
        json_escape(&color_ref_to_css(color)),
        shape,
        json_escape(underline_type_str(underline)),
        emphasis_dot,
    );
    for (idx, position) in positions.iter().take(position_count).enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{:.3}", position);
    }
    let _ = write!(buf, "],\"positionsComplete\":{complete}");
    if kind == TextDecorationKind::Underline {
        if let Some(top) =
            crate::renderer::text_decoration::underline_geometry(&run.style, font_size)
        {
            let _ = write!(
                buf,
                ",\"topUnderline\":{}",
                serde_json::to_string(&top).unwrap()
            );
        }
    }
    if kind == TextDecorationKind::EmphasisDot {
        if let Some(geometry) =
            crate::renderer::emphasis::geometry(&bounded_text, &positions, &run.style, font_size)
        {
            let _ = write!(
                buf,
                ",\"emphasis\":{}",
                serde_json::to_string(&geometry).unwrap()
            );
        }
    }
    buf.push('}');
}

fn write_shape_style(buf: &mut String, style: &ShapeStyle) {
    buf.push('{');
    if let Some(color) = style.fill_color {
        let _ = write!(
            buf,
            "\"fillColor\":{}",
            json_escape(&color_ref_to_css(color))
        );
    } else {
        buf.push_str("\"fillColor\":null");
    }
    if let Some(pattern) = &style.pattern {
        buf.push_str(",\"pattern\":");
        write_pattern_fill(buf, pattern);
    }
    if let Some(color) = style.stroke_color {
        let _ = write!(
            buf,
            ",\"strokeColor\":{}",
            json_escape(&color_ref_to_css(color))
        );
    } else {
        buf.push_str(",\"strokeColor\":null");
    }
    let _ = write!(
        buf,
        ",\"strokeWidth\":{:.3},\"strokeDash\":{},\"opacity\":{:.3}",
        style.stroke_width,
        stroke_dash_json(style.stroke_dash),
        style.opacity,
    );
    if style.stroke_color.is_some() && (style.stroke_alpha != 0 || style.opacity < 1.0) {
        let _ = write!(
            buf,
            ",\"strokeOpacity\":{:.6}",
            crate::renderer::alpha_to_opacity(style.stroke_alpha)
        );
    }
    if let Some(shadow) = &style.shadow {
        buf.push_str(",\"shadow\":");
        write_shadow_style(buf, shadow);
    }
    buf.push('}');
}

fn write_pattern_fill(buf: &mut String, pattern: &PatternFillInfo) {
    let _ = write!(
        buf,
        "{{\"patternType\":{},\"patternColor\":{},\"backgroundColor\":{},\"tileSize\":{:.4}}}",
        pattern.pattern_type,
        json_escape(&color_ref_to_css(pattern.pattern_color)),
        json_escape(&color_ref_to_css(pattern.background_color)),
        pattern.tile_size,
    );
}

fn write_shadow_style(buf: &mut String, shadow: &ShadowStyle) {
    let _ = write!(
        buf,
        "{{\"shadowType\":{},\"color\":{},\"offsetX\":{:.3},\"offsetY\":{:.3},\"alpha\":{}}}",
        shadow.shadow_type,
        json_escape(&color_ref_to_css(shadow.color)),
        shadow.offset_x,
        shadow.offset_y,
        shadow.alpha,
    );
}

fn write_gradient(buf: &mut String, gradient: &GradientFillInfo, bbox: BoundingBox) {
    buf.push('{');
    let _ = write!(
        buf,
        "\"gradientType\":{},\"angle\":{},\"centerX\":{},\"centerY\":{},\"colors\":[",
        gradient.gradient_type, gradient.angle, gradient.center_x, gradient.center_y,
    );
    for (idx, color) in gradient.colors.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let css = color_ref_to_css(*color);
        buf.push_str(&json_escape(&css));
    }
    buf.push_str("],\"positions\":[");
    for (idx, position) in gradient.positions.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{:.3}", position);
    }
    buf.push(']');
    // 원본 스톱은 보존하고 CanvasKit에는 Native·Canvas와 같은 물리 축과 중심 기준
    // 색을 전달한다. 두 방향의 불연속 스톱은 병합하거나 순서를 바꾸면 안 된다.
    if gradient.gradient_type == 1
        && gradient.colors.len() >= 2
        && bbox.width > 0.0
        && bbox.height > 0.0
    {
        let (x0, y0, x1, y1) = crate::renderer::linear_gradient_axis_for_fill(
            gradient,
            bbox.x,
            bbox.y,
            bbox.width,
            bbox.height,
        );
        let (colors, positions) = crate::renderer::linear_gradient_color_stops(
            gradient,
            bbox.x,
            bbox.y,
            bbox.width,
            bbox.height,
        );
        let _ = write!(
            buf,
            r#","linearRamp":{{"axis":[{x0:.6},{y0:.6},{x1:.6},{y1:.6}],"colors":["#
        );
        for (idx, color) in colors.iter().enumerate() {
            if idx > 0 {
                buf.push(',');
            }
            buf.push_str(&json_escape(&color_ref_to_css(*color)));
        }
        buf.push_str(r#"],"positions":["#);
        for (idx, position) in positions.iter().enumerate() {
            if idx > 0 {
                buf.push(',');
            }
            let _ = write!(buf, "{position:.9}");
        }
        buf.push_str("]}");
    }
    if let Some((cx, cy)) = crate::renderer::gradient_geometry::conical_center(
        gradient,
        (bbox.x, bbox.y, bbox.width, bbox.height),
    ) {
        let _ = write!(buf, ",\"conicalCenter\":[{cx:.6},{cy:.6}]");
    }
    // Native·Canvas와 같은 물리 원을 전달해 소비자가 반경을 다시 계산하지 않게 한다.
    if gradient.gradient_type == 2 {
        if let Some((cx, cy, radius)) = crate::renderer::gradient_geometry::radial_circle(
            (bbox.x, bbox.y, bbox.width, bbox.height),
            gradient.center_x,
            gradient.center_y,
        ) {
            let _ = write!(buf, ",\"radialCircle\":[{cx:.6},{cy:.6},{radius:.6}]");
        }
    }
    buf.push('}');
}

fn write_line_style(buf: &mut String, style: &LineStyle) {
    let _ = write!(
        buf,
        "{{\"color\":{},\"width\":{:.3},\"dash\":{},\"lineType\":{},\"startArrow\":{},\"endArrow\":{},\"startArrowSize\":{},\"endArrowSize\":{}",
        json_escape(&color_ref_to_css(style.color)),
        style.width,
        stroke_dash_json(style.dash),
        json_escape(line_render_type_str(style.line_type)),
        json_escape(arrow_style_str(style.start_arrow)),
        json_escape(arrow_style_str(style.end_arrow)),
        style.start_arrow_size,
        style.end_arrow_size,
    );
    if style.alpha != 0 {
        let _ = write!(
            buf,
            ",\"strokeOpacity\":{:.6}",
            crate::renderer::alpha_to_opacity(style.alpha)
        );
    }
    if let Some(intervals) = &style.dash_pattern {
        buf.push_str(",\"dashPattern\":[");
        for (index, value) in intervals.iter().enumerate() {
            if index > 0 {
                buf.push(',');
            }
            let _ = write!(buf, "{value:.6}");
        }
        buf.push(']');
    }
    if style.compound_component {
        buf.push_str(",\"compoundComponent\":true");
    }
    if style.preserve_fractional_position {
        buf.push_str(",\"preserveFractionalPosition\":true");
    }
    if let Some(shadow) = &style.shadow {
        buf.push_str(",\"shadow\":");
        write_shadow_style(buf, shadow);
    }
    buf.push('}');
}

fn write_transform(buf: &mut String, transform: ShapeTransform) {
    let _ = write!(
        buf,
        "{{\"rotation\":{:.3},\"horzFlip\":{},\"vertFlip\":{}}}",
        transform.rotation, transform.horz_flip, transform.vert_flip
    );
}

fn write_path_commands(buf: &mut String, commands: &[PathCommand]) {
    buf.push('[');
    for (idx, command) in commands.iter().enumerate() {
        if idx > 0 {
            buf.push(',');
        }
        match command {
            PathCommand::MoveTo(x, y) => {
                let _ = write!(buf, "{{\"type\":\"moveTo\",\"x\":{:.3},\"y\":{:.3}}}", x, y);
            }
            PathCommand::LineTo(x, y) => {
                let _ = write!(buf, "{{\"type\":\"lineTo\",\"x\":{:.3},\"y\":{:.3}}}", x, y);
            }
            PathCommand::CurveTo(x1, y1, x2, y2, x3, y3) => {
                let _ = write!(
                    buf,
                    "{{\"type\":\"curveTo\",\"x1\":{:.3},\"y1\":{:.3},\"x2\":{:.3},\"y2\":{:.3},\"x3\":{:.3},\"y3\":{:.3}}}",
                    x1, y1, x2, y2, x3, y3
                );
            }
            PathCommand::ArcTo(rx, ry, rotation, large_arc, sweep, x, y) => {
                let _ = write!(
                    buf,
                    "{{\"type\":\"arcTo\",\"rx\":{:.3},\"ry\":{:.3},\"rotation\":{:.3},\"largeArc\":{},\"sweep\":{},\"x\":{:.3},\"y\":{:.3}}}",
                    rx, ry, rotation, large_arc, sweep, x, y
                );
            }
            PathCommand::ClosePath => buf.push_str("{\"type\":\"closePath\"}"),
        }
    }
    buf.push(']');
}

fn write_equation_layout_box(buf: &mut String, layout: &LayoutBox) {
    let _ = write!(
        buf,
        "{{\"x\":{:.6},\"y\":{:.6},\"width\":{:.6},\"height\":{:.6},\"baseline\":{:.6},\"fontSize\":{:.6},\"kind\":",
        layout.x, layout.y, layout.width, layout.height, layout.baseline, layout.font_size,
    );
    write_equation_layout_kind(buf, layout);
    buf.push('}');
}

fn write_integral_geometry(buf: &mut String, fs: f64) {
    let path = crate::renderer::equation::svg_render::integral_path_data(0.0, 0.0, fs);
    let _ = write!(
        buf,
        ",\"integralGeometry\":{{\"pathData\":{},\"strokeWidth\":{}}}",
        json_escape(&path),
        0.0
    );
}

fn write_equation_layout_kind(buf: &mut String, layout: &LayoutBox) {
    let kind = &layout.kind;
    let font_size = layout.font_size;
    if equation_paren_json::write_kind(buf, layout) {
        return;
    }
    match kind {
        LayoutKind::HancomGlyphs(run) => {
            let _ = write!(
                buf,
                "{{\"type\":\"hancomGlyphs\",\"fontFamily\":{},\"glyphs\":{},\"positions\":[",
                json_escape(run.font_family),
                json_escape(&run.glyphs)
            );
            for (index, offset) in run.positions.iter().enumerate() {
                if index > 0 {
                    buf.push(',');
                }
                let _ = write!(buf, "{offset}");
            }
            buf.push_str("],\"shears\":[");
            for (index, shear) in run.shears.iter().enumerate() {
                if index > 0 {
                    buf.push(',');
                }
                let _ = write!(buf, "{shear}");
            }
            let _ = write!(buf, "],\"baselineShift\":{}}}", run.baseline_shift);
        }
        LayoutKind::Row(children) => {
            buf.push_str("{\"type\":\"row\",\"children\":[");
            for (index, child) in children.iter().enumerate() {
                if index > 0 {
                    buf.push(',');
                }
                write_equation_layout_box(buf, child);
            }
            buf.push_str("]}");
        }
        LayoutKind::Text(text) => write_equation_text_kind(buf, "text", text),
        LayoutKind::Number(text) => write_equation_text_kind(buf, "number", text),
        LayoutKind::Symbol(text) => write_equation_text_kind(buf, "symbol", text),
        LayoutKind::FontGlyph {
            text,
            font_family,
            outline,
            paint,
        } => {
            let _ = write!(
                buf,
                "{{\"type\":\"fontGlyph\",\"text\":{},\"fontFamily\":{}",
                json_escape(text),
                json_escape(font_family),
            );
            if let Some(commands) = outline {
                let path = crate::renderer::equation::multiplication_outline::path_data(commands);
                let stroke_width = paint.map_or(0.0, |p| p.stroke_width);
                let scale_x = paint.map_or(1.0, |p| p.scale_x);
                let _ = write!(
                    buf,
                    ",\"outlineGeometry\":{{\"pathData\":{},\"strokeWidth\":{stroke_width:.6},\"scaleX\":{scale_x:.8},\"fillAndStroke\":true}}",
                    json_escape(&path),
                );
            }
            if outline.is_none() {
                if let Some(paint) = paint {
                    let _ = write!(buf, ",\"glyphScaleX\":{:.8}", paint.scale_x);
                }
            }
            buf.push('}');
        }
        LayoutKind::MathSymbol(text) => {
            if crate::renderer::equation::layout::is_integral_symbol(text) {
                let _ = write!(
                    buf,
                    "{{\"type\":\"mathSymbol\",\"text\":{}",
                    json_escape(text)
                );
                write_integral_geometry(buf, font_size);
                buf.push('}');
            } else {
                write_equation_text_kind(buf, "mathSymbol", text);
            }
        }
        LayoutKind::Function(name) => {
            let _ = write!(
                buf,
                "{{\"type\":\"function\",\"name\":{}}}",
                json_escape(name)
            );
        }
        LayoutKind::Fraction {
            numer,
            denom,
            axis_height,
            rule_thickness,
            rule_start,
            rule_end,
        } => {
            buf.push_str("{\"type\":\"fraction\",\"numer\":");
            write_equation_layout_box(buf, numer);
            buf.push_str(",\"denom\":");
            write_equation_layout_box(buf, denom);
            let _ = write!(buf, ",\"axisHeight\":{axis_height}");
            let _ = write!(buf, ",\"ruleThickness\":{rule_thickness}");
            let _ = write!(buf, ",\"ruleStart\":{rule_start},\"ruleEnd\":{rule_end}");
            buf.push('}');
        }
        LayoutKind::Atop { top, bottom } => {
            buf.push_str("{\"type\":\"atop\",\"top\":");
            write_equation_layout_box(buf, top);
            buf.push_str(",\"bottom\":");
            write_equation_layout_box(buf, bottom);
            buf.push('}');
        }
        LayoutKind::Sqrt { index, body } => {
            buf.push_str("{\"type\":\"sqrt\"");
            if let Some(index) = index {
                buf.push_str(",\"index\":");
                write_equation_layout_box(buf, index);
            }
            buf.push_str(",\"body\":");
            write_equation_layout_box(buf, body);
            buf.push('}');
        }
        LayoutKind::Superscript { base, sup } => {
            write_equation_binary_kind(buf, "superscript", "base", base, "sup", sup);
        }
        LayoutKind::Subscript { base, sub } => {
            write_equation_binary_kind(buf, "subscript", "base", base, "sub", sub);
        }
        LayoutKind::SubSup { base, sub, sup } => {
            buf.push_str("{\"type\":\"subSup\",\"base\":");
            write_equation_layout_box(buf, base);
            buf.push_str(",\"sub\":");
            write_equation_layout_box(buf, sub);
            buf.push_str(",\"sup\":");
            write_equation_layout_box(buf, sup);
            buf.push('}');
        }
        LayoutKind::BigOp {
            symbol,
            sub,
            sup,
            op_font_size,
            op_width,
            op_x,
            op_y,
            op_baseline,
            source_glyph,
        } => {
            let _ = write!(
                buf,
                "{{\"type\":\"bigOp\",\"symbol\":{},\"opFontSize\":{},\"opWidth\":{},\"opX\":{},\"opY\":{},\"opBaseline\":{}",
                json_escape(symbol), op_font_size, op_width, op_x, op_y, op_baseline
            );
            if crate::renderer::equation::layout::is_integral_symbol(symbol) {
                write_integral_geometry(buf, font_size);
            }
            write_optional_equation_box(buf, "sourceGlyph", source_glyph.as_deref());
            write_optional_equation_box(buf, "sub", sub.as_deref());
            write_optional_equation_box(buf, "sup", sup.as_deref());
            buf.push('}');
        }
        LayoutKind::Limit {
            is_upper,
            name,
            name_font_size,
            sub_font_size,
            sub,
        } => {
            let _ = write!(
                buf,
                "{{\"type\":\"limit\",\"isUpper\":{},\"nameFontSize\":{},\"subFontSize\":{}",
                is_upper, name_font_size, sub_font_size
            );
            write_optional_equation_box(buf, "name", name.as_deref());
            write_optional_equation_box(buf, "sub", sub.as_deref());
            buf.push('}');
        }
        LayoutKind::Matrix { cells, style } => {
            let _ = write!(
                buf,
                "{{\"type\":\"matrix\",\"style\":{},\"cells\":[",
                json_escape(equation_matrix_style(*style))
            );
            for (row_index, row) in cells.iter().enumerate() {
                if row_index > 0 {
                    buf.push(',');
                }
                buf.push('[');
                for (cell_index, cell) in row.iter().enumerate() {
                    if cell_index > 0 {
                        buf.push(',');
                    }
                    write_equation_layout_box(buf, cell);
                }
                buf.push(']');
            }
            buf.push_str("]}");
        }
        LayoutKind::Rel { arrow, over, under } => {
            buf.push_str("{\"type\":\"rel\",\"arrow\":");
            write_equation_layout_box(buf, arrow);
            buf.push_str(",\"over\":");
            write_equation_layout_box(buf, over);
            write_optional_equation_box(buf, "under", under.as_deref());
            buf.push('}');
        }
        LayoutKind::EqAlign { rows } => {
            buf.push_str("{\"type\":\"eqAlign\",\"rows\":[");
            for (index, (left, right)) in rows.iter().enumerate() {
                if index > 0 {
                    buf.push(',');
                }
                buf.push_str("{\"left\":");
                write_equation_layout_box(buf, left);
                buf.push_str(",\"right\":");
                write_equation_layout_box(buf, right);
                buf.push('}');
            }
            buf.push_str("]}");
        }
        LayoutKind::Paren {
            left,
            right,
            left_width,
            right_width,
            delimiter_height,
            glyph_delimiters,
            body,
            ..
        } => {
            let _ = write!(
                buf,
                "{{\"type\":\"paren\",\"left\":{},\"right\":{},\"leftWidth\":{:.3},\"rightWidth\":{:.3},\"delimiterHeight\":{:.3},\"glyphDelimiters\":{},\"body\":",
                json_escape(left),
                json_escape(right),
                left_width,
                right_width,
                delimiter_height,
                glyph_delimiters,
            );
            write_equation_layout_box(buf, body);
            buf.push('}');
        }
        LayoutKind::Decoration {
            kind,
            body,
            negation,
            outline,
        } => {
            let _ = write!(
                buf,
                "{{\"type\":\"decoration\",\"decoration\":{},\"body\":",
                json_escape(equation_decoration(*kind))
            );
            write_equation_layout_box(buf, body);
            if let Some(commands) = outline {
                let path = crate::renderer::equation::multiplication_outline::path_data(commands);
                let _ = write!(buf,
                    ",\"outlineGeometry\":{{\"pathData\":{},\"strokeWidth\":0,\"scaleX\":1,\"fillAndStroke\":false}}",
                    json_escape(&path));
            }
            if let Some(g) = negation {
                let _ = write!(buf,
                    ",\"negationGeometry\":{{\"start\":[{:.6},{:.6}],\"end\":[{:.6},{:.6}],\"thickness\":{:.6}}}",
                    g.start.0, g.start.1, g.end.0, g.end.1, g.thickness);
            }
            buf.push('}');
        }
        LayoutKind::Color { rgb, body } => {
            let _ = write!(
                buf,
                "{{\"type\":\"color\",\"color\":\"#{:02x}{:02x}{:02x}\",\"body\":",
                rgb[0], rgb[1], rgb[2]
            );
            write_equation_layout_box(buf, body);
            buf.push('}');
        }
        LayoutKind::FontStyle { style, body } => {
            let _ = write!(
                buf,
                "{{\"type\":\"fontStyle\",\"fontStyle\":{},\"body\":",
                json_escape(equation_font_style(*style))
            );
            write_equation_layout_box(buf, body);
            buf.push('}');
        }
        LayoutKind::Space(width) => {
            let _ = write!(buf, "{{\"type\":\"space\",\"width\":{width:.6}}}");
        }
        LayoutKind::Newline => buf.push_str("{\"type\":\"newline\"}"),
        LayoutKind::Empty => buf.push_str("{\"type\":\"empty\"}"),
    }
}

fn write_equation_text_kind(buf: &mut String, kind: &str, text: &str) {
    let _ = write!(
        buf,
        "{{\"type\":{},\"text\":{}}}",
        json_escape(kind),
        json_escape(text)
    );
}

fn write_equation_binary_kind(
    buf: &mut String,
    kind: &str,
    left_name: &str,
    left: &LayoutBox,
    right_name: &str,
    right: &LayoutBox,
) {
    let _ = write!(
        buf,
        "{{\"type\":{},{}:",
        json_escape(kind),
        json_escape(left_name)
    );
    write_equation_layout_box(buf, left);
    let _ = write!(buf, ",{}:", json_escape(right_name));
    write_equation_layout_box(buf, right);
    buf.push('}');
}

fn write_optional_equation_box(buf: &mut String, name: &str, layout: Option<&LayoutBox>) {
    if let Some(layout) = layout {
        let _ = write!(buf, ",{}:", json_escape(name));
        write_equation_layout_box(buf, layout);
    }
}

fn equation_matrix_style(style: MatrixStyle) -> &'static str {
    match style {
        MatrixStyle::Plain => "plain",
        MatrixStyle::Paren => "paren",
        MatrixStyle::Bracket => "bracket",
        MatrixStyle::Vert => "vert",
        MatrixStyle::Ladder => "ladder",
        MatrixStyle::ShortLadder => "short_ladder",
    }
}

fn equation_decoration(kind: DecoKind) -> &'static str {
    match kind {
        DecoKind::Box => "box",
        DecoKind::Hat => "hat",
        DecoKind::Check => "check",
        DecoKind::Tilde => "tilde",
        DecoKind::Acute => "acute",
        DecoKind::Grave => "grave",
        DecoKind::Dot => "dot",
        DecoKind::DDot => "dDot",
        DecoKind::Bar => "bar",
        DecoKind::Vec => "vec",
        DecoKind::Dyad => "dyad",
        DecoKind::Under => "under",
        DecoKind::Arch => "arch",
        DecoKind::Underline => "underline",
        DecoKind::Overline => "overline",
        DecoKind::StrikeThrough => "strikeThrough",
    }
}

fn equation_font_style(style: FontStyleKind) -> &'static str {
    match style {
        FontStyleKind::Roman => "roman",
        FontStyleKind::Italic => "italic",
        FontStyleKind::Bold => "bold",
        FontStyleKind::Blackboard => "blackboard",
        FontStyleKind::Calligraphy => "calligraphy",
        FontStyleKind::Fraktur => "fraktur",
        FontStyleKind::SansSerif => "sansSerif",
        FontStyleKind::Monospace => "monospace",
    }
}

fn underline_type_str(value: UnderlineType) -> &'static str {
    match value {
        UnderlineType::None => "none",
        UnderlineType::Bottom => "bottom",
        UnderlineType::Top => "top",
        UnderlineType::Center => "center",
    }
}

fn stroke_dash_json(value: StrokeDash) -> String {
    let name = match value {
        StrokeDash::Explicit(_) => {
            return serde_json::to_string(&value.intervals(0.0))
                .expect("확정한 선 반복 구간은 유한한 양수다");
        }
        StrokeDash::Solid => "solid",
        StrokeDash::Dash => "dash",
        StrokeDash::Dot => "dot",
        StrokeDash::DashDot => "dashDot",
        StrokeDash::DashDotDot => "dashDotDot",
        StrokeDash::HwpDash => "hwpDash",
        StrokeDash::HwpDot => "hwpDot",
        StrokeDash::HwpDashDot => "hwpDashDot",
        StrokeDash::HwpDashDotDot => "hwpDashDotDot",
        StrokeDash::HwpLongDash => "hwpLongDash",
        StrokeDash::HwpCircle => "hwpCircle",
    };
    json_escape(name)
}

fn line_render_type_str(value: LineRenderType) -> &'static str {
    match value {
        LineRenderType::Single => "single",
        LineRenderType::Double => "double",
        LineRenderType::ThinThickDouble => "thinThickDouble",
        LineRenderType::ThickThinDouble => "thickThinDouble",
        LineRenderType::ThinThickThinTriple => "thinThickThinTriple",
    }
}

fn arrow_style_str(value: ArrowStyle) -> &'static str {
    match value {
        ArrowStyle::None => "none",
        ArrowStyle::Arrow => "arrow",
        ArrowStyle::ConcaveArrow => "concaveArrow",
        ArrowStyle::OpenDiamond => "openDiamond",
        ArrowStyle::OpenCircle => "openCircle",
        ArrowStyle::OpenSquare => "openSquare",
        ArrowStyle::Diamond => "diamond",
        ArrowStyle::Circle => "circle",
        ArrowStyle::Square => "square",
        ArrowStyle::OpenArrow => "openArrow",
    }
}

fn image_fill_mode_str(value: ImageFillMode) -> &'static str {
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

fn image_effect_str(value: ImageEffect) -> &'static str {
    match value {
        ImageEffect::RealPic => "realPic",
        ImageEffect::GrayScale => "grayScale",
        ImageEffect::BlackWhite => "blackWhite",
        ImageEffect::Pattern8x8 => "pattern8x8",
    }
}

fn text_wrap_str(value: crate::model::shape::TextWrap) -> &'static str {
    use crate::model::shape::TextWrap;
    match value {
        TextWrap::Square => "square",
        TextWrap::Tight => "tight",
        TextWrap::Through => "through",
        TextWrap::TopAndBottom => "topAndBottom",
        TextWrap::BehindText => "behindText",
        TextWrap::InFrontOfText => "inFrontOfText",
    }
}

fn write_render_layer_info(buf: &mut String, layer: RenderLayerInfo) {
    buf.push('{');
    if let Some(text_wrap) = layer.text_wrap {
        let _ = write!(
            buf,
            "\"textWrap\":{}",
            json_escape(text_wrap_str(text_wrap))
        );
    } else {
        buf.push_str("\"textWrap\":null");
    }
    let _ = write!(
        buf,
        ",\"zOrder\":{},\"stableIndex\":{}",
        layer.z_order, layer.stable_index
    );
    if layer.master_page {
        buf.push_str(",\"masterPage\":true");
    }
    buf.push('}');
}

fn render_profile_str(value: RenderProfile) -> &'static str {
    match value {
        RenderProfile::FastPreview => "fastPreview",
        RenderProfile::Screen => "screen",
        RenderProfile::Print => "print",
        RenderProfile::HighQuality => "highQuality",
    }
}

fn form_type_str(value: FormType) -> &'static str {
    match value {
        FormType::PushButton => "pushButton",
        FormType::CheckBox => "checkBox",
        FormType::RadioButton => "radioButton",
        FormType::ComboBox => "comboBox",
        FormType::Edit => "edit",
    }
}

fn json_escape(value: &str) -> String {
    format!("\"{}\"", raw_json_escape(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::shape::TextWrap;
    use crate::paint::{
        font_blob_resource_key, resource_digest_hex, BinaryResourceKind, BinaryResourceRef,
        BitmapGlyphFiltering, BitmapGlyphPayload, BitmapGlyphScalingPolicy, CacheHint, ClipKind,
        ColorGlyphFormat, ColorLayersPayload, ColorPaintGraphNode, ColorPaintGraphNodeKind,
        ColorPaintGraphPayload, ColorPaintSolidPathNode, FontBlobKey, FontBlobResource,
        FontColorGlyphRef, FontDigest, FontFaceKey, FontFaceResource, FontFallbackPolicyId,
        FontInstanceKey, FontPortability, FontResourceSource, GlyphCluster, GlyphOutlineFillRule,
        GlyphOutlinePayloadKind, GlyphOutlineStrokeCap, GlyphOutlineStrokeJoin,
        GlyphOutlineStrokeStyle, GlyphRange, GlyphRunDiagnostics, GlyphRunOrientation,
        GlyphRunReplayEligibility, GroupKind, ImageResourceId, LayerAffineTransform,
        LayerGlyphOutlinePaint, LayerGlyphOutlinePath, LayerGlyphRunPaint, LayerNode, LayerPoint,
        LayerVector, PageLayerTree, PaintTextStyle, PaintVariantMeta, ResolvedColor, ScriptTag,
        ShapeKey, ShapingEngineId, SvgGlyphPayload, SvgResourceId, TextDecorationKind,
        TextDirection, TextSourceId, TextSourceRange, TextSourceSpan, TextVariantKind,
        TextVariantQuality, WritingMode, RESOURCE_KEY_ALGORITHM,
    };
    use crate::renderer::composer::CharOverlapInfo;
    use crate::renderer::equation::layout::{LayoutBox, LayoutKind};
    use crate::renderer::render_tree::{
        EquationNode, FieldMarkerType, ImageNode, PageBackgroundImage, PageBackgroundNode,
        PathNode, PlaceholderNode, RawSvgNode, RenderLayerInfo, TextRunNode,
    };
    use serde_json::Value;

    const FIXTURE_TTC: &[u8] = include_bytes!("../../tests/fixtures/fonts/RHWPExactFaceSmoke.ttc");

    #[test]
    fn serializes_text_and_shape_ops_for_browser_replay() {
        let text = PaintOp::text_run(
            BoundingBox::new(10.0, 20.0, 80.0, 18.0),
            TextRunNode {
                text: "가A".to_string(),
                style: TextStyle {
                    font_family: "Noto Sans KR".to_string(),
                    font_size: 16.0,
                    color: 0x00010203,
                    bold: true,
                    italic: true,
                    underline: UnderlineType::Bottom,
                    shade_color: 0x0000FFFF,
                    emphasis_dot: 2,
                    ..Default::default()
                },
                char_shape_id: None,
                para_shape_id: None,
                section_index: None,
                para_index: None,
                char_start: None,
                cell_context: None,
                is_para_end: true,
                is_line_break_end: true,
                rotation: 0.0,
                is_vertical: false,
                char_overlap: Some(CharOverlapInfo {
                    border_type: 1,
                    inner_char_size: 90,
                    composition: None,
                    empty_ink: false,
                }),
                border_fill_id: 0,
                baseline: 13.0,
                field_marker: FieldMarkerType::FieldBegin,
                layout_positions: None,
                display_text: None,
            },
        );
        let rect = PaintOp::rectangle(
            BoundingBox::new(8.0, 18.0, 84.0, 22.0),
            crate::renderer::render_tree::RectangleNode::new(
                4.0,
                ShapeStyle {
                    fill_color: Some(0x00F0F1F2),
                    stroke_color: Some(0x00030405),
                    stroke_width: 1.5,
                    ..Default::default()
                },
                None,
            ),
        );

        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![text, rect],
            ),
        );

        let json = tree.to_json();
        let positions = compute_char_positions(
            "가A",
            &TextStyle {
                font_family: "Noto Sans KR".to_string(),
                font_size: 16.0,
                color: 0x00010203,
                bold: true,
                italic: true,
                underline: UnderlineType::Bottom,
                shade_color: 0x0000FFFF,
                emphasis_dot: 2,
                ..Default::default()
            },
        );
        let positions_json = format!(
            "\"positions\":[{:.3},{:.3},{:.3}]",
            positions[0], positions[1], positions[2]
        );

        assert!(json.contains("\"kind\":\"leaf\""));
        assert!(json.contains(&format!(
            "\"schemaVersion\":{}",
            LAYER_TREE_SCHEMA.schema_version
        )));
        assert!(json.contains(&format!(
            "\"schemaMinorVersion\":{}",
            LAYER_TREE_SCHEMA.schema_minor_version
        )));
        assert!(json.contains(&format!(
            "\"schema\":{{\"major\":{},\"minor\":{}}}",
            LAYER_TREE_SCHEMA.schema_version, LAYER_TREE_SCHEMA.schema_minor_version
        )));
        assert!(json.contains(&format!(
            "\"resourceTableVersion\":{}",
            LAYER_TREE_SCHEMA.resource_table_version
        )));
        assert!(json.contains(&format!(
            "\"resourceTableMinorVersion\":{}",
            LAYER_TREE_SCHEMA.resource_table_minor_version
        )));
        assert!(json.contains(&format!(
            "\"resourceTable\":{{\"major\":{},\"minor\":{}}}",
            LAYER_TREE_SCHEMA.resource_table_version,
            LAYER_TREE_SCHEMA.resource_table_minor_version
        )));
        assert!(json.contains("\"unit\":\"px\""));
        assert!(json.contains("\"coordinateSystem\":\"page-top-left-y-down\""));
        assert!(json.contains("\"profile\":\"screen\""));
        assert!(json.contains("\"buildOptions\":{"));
        assert!(json.contains("\"debugOptions\":{"));
        assert!(json.contains("\"outputOptions\":{"));
        assert!(json.contains("\"clipEnabled\":true"));
        assert!(json.contains("\"type\":\"textRun\""));
        assert!(json.contains("\"textSources\":[{\"id\":0,\"text\":\"가A\""));
        assert!(json.contains("\"source\":{\"id\":0"));
        assert!(json.contains("\"paintStyle\":{"));
        assert!(json.contains("\"placement\":{\"runToPage\":"));
        assert!(json.contains("\"clusterBasis\":\"legacyPosition\""));
        assert!(json.contains("\"clusters\":[{\"sourceRangeUtf8\""));
        assert!(json.contains("\"legacyVisuals\":{"));
        assert!(json.contains("\"layer.optionMetadata\""));
        assert!(json.contains(&positions_json));
        assert!(!json.contains("\"displayText\""));
        assert!(!json.contains("\"displayPositions\""));
        assert!(json.contains("\"isParaEnd\":true"));
        assert!(json.contains("\"isLineBreakEnd\":true"));
        assert!(json.contains("\"fieldMarker\":{\"kind\":\"fieldBegin\"}"));
        assert!(json.contains("\"charOverlap\":{\"borderType\":1,\"innerCharSize\":90}"));
        assert!(json.contains("\"usedFeatures\":[\"text.paintStyle\""));
        assert!(json.contains("\"text.v2.diagnostics\""));
        assert!(json.contains("\"knownFeatures\":[\"fontResources\""));
        assert!(json.contains("\"fontResources\":{\"blobs\":[],\"faces\":[]}"));
        assert!(json.contains("\"textV2\":{\"compatibilityProfile\":\"v1Compat\""));
        assert!(json.contains("\"downgradePath\":\"schemaV1FlattenedTextRunAndGlyphRun\""));
        assert!(json.contains("\"text\":{\"defaultVariant\":\"textRun\""));
        assert!(json.contains("\"fontFamily\":\"Noto Sans KR\""));
        assert!(json.contains("\"italic\":true"));
        assert!(json.contains("\"shadeColor\":\"#ffff00\""));
        assert!(json.contains("\"emphasisDot\":2"));
        assert!(json.contains("\"type\":\"rectangle\""));
        assert!(json.contains("\"cornerRadius\":4.000"));
    }

    #[test]
    fn serializes_display_text_for_pua_text_run() {
        let style = TextStyle {
            font_family: "Noto Sans KR".to_string(),
            font_size: 16.0,
            ..Default::default()
        };
        // Hanyang PUA 옛한글 한 글자가 자모 셋으로 펼쳐지는 1→N 표시 투영이다.
        let text = "\u{E0BC}(Signature)";
        let display_text = "\u{115F}\u{1161}\u{11AE}(Signature)";
        let source_positions = compute_char_positions(text, &style);
        let display_positions = compute_char_positions(display_text, &style);
        let text_run = PaintOp::text_run(
            BoundingBox::new(10.0, 20.0, 80.0, 18.0),
            TextRunNode {
                text: text.to_string(),
                style: style.clone(),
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
                baseline: 13.0,
                field_marker: FieldMarkerType::None,
                layout_positions: None,
                display_text: None,
            },
        );
        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![text_run],
            ),
        );

        let json = tree.to_json();
        let source_positions_json = format!(
            "\"positions\":[{}]",
            source_positions
                .iter()
                .map(|position| format!("{:.3}", position))
                .collect::<Vec<_>>()
                .join(",")
        );
        let display_positions_json = format!(
            "\"displayPositions\":[{}]",
            display_positions
                .iter()
                .map(|position| format!("{:.3}", position))
                .collect::<Vec<_>>()
                .join(",")
        );

        assert!(json.contains(&format!("\"text\":\"{}\"", text)));
        assert!(json.contains(&format!("\"displayText\":\"{}\"", display_text)));
        assert!(json.contains(&source_positions_json));
        assert!(json.contains(&display_positions_json));
        assert!(json.contains("\"text.displayText\""));
    }

    #[test]
    fn serializes_hidden_pua_override_and_default_paint_without_erasing_source() {
        let text_run = PaintOp::text_run(
            BoundingBox::new(10.0, 20.0, 80.0, 18.0),
            TextRunNode {
                text: "\u{F081C}".to_string(),
                style: TextStyle {
                    font_family: "Noto Sans KR".to_string(),
                    font_size: 16.0,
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
                baseline: 13.0,
                field_marker: FieldMarkerType::None,
                layout_positions: None,
                // 명시적으로 숨긴 표시와 기본 PUA paint를 구분한다.
                display_text: Some(String::new()),
            },
        );
        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![text_run],
            ),
        );

        let json = tree.to_json();

        assert!(json.contains("\"displayText\":\"\""));
        assert!(json.contains("\"displayPositions\":[]"));
        // 기본 PUA paint는 빈 표시 override와 별개이며 source scalar를 보존한다.
        let text_run = PaintOp::text_run(
            BoundingBox::new(10.0, 20.0, 80.0, 18.0),
            TextRunNode {
                text: "\u{F081C}".to_string(),
                style: TextStyle {
                    font_family: "Noto Sans KR".to_string(),
                    font_size: 16.0,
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
                baseline: 13.0,
                field_marker: FieldMarkerType::None,
                layout_positions: None,
                display_text: None,
            },
        );
        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![text_run],
            ),
        );

        let json = tree.to_json();

        let value: Value = serde_json::from_str(&json).expect("valid layer JSON");
        let run = &value["root"]["ops"][0];
        assert_eq!(run["text"], "\u{F081C}", "source scalar 보존");
        assert_eq!(
            run["displayText"], "┈",
            "흐름 채움도 실제 paint는 점선을 표시"
        );
        assert_eq!(
            run["positions"]
                .as_array()
                .expect("source caret positions")
                .len(),
            2
        );
        let display = run["displayPositions"]
            .as_array()
            .expect("display caret positions");
        assert_eq!(display.len(), 2, "한 표시 글자 양끝의 caret 위치");
        assert_eq!(display[0], 0.0);
        assert!(display[1].as_f64().expect("끝 전진") > 0.0);
    }

    #[test]
    fn serializes_external_text_visual_ops_as_additive_features() {
        let run = TextRunNode {
            text: "A\tB".to_string(),
            style: TextStyle {
                font_family: "Noto Sans".to_string(),
                font_size: 14.0,
                color: 0x00000000,
                underline: UnderlineType::Bottom,
                strikethrough: true,
                emphasis_dot: 1,
                tab_leaders: vec![TabLeaderInfo {
                    start_x: 10.0,
                    end_x: 40.0,
                    fill_type: 3,
                }],
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: Some(1),
            para_index: Some(2),
            char_start: Some(3),
            cell_context: None,
            is_para_end: true,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: Some(CharOverlapInfo {
                border_type: 2,
                inner_char_size: 80,
                composition: None,
                empty_ink: false,
            }),
            border_fill_id: 0,
            baseline: 11.0,
            field_marker: FieldMarkerType::FieldEnd,
            layout_positions: None,
            display_text: None,
        };
        let bbox = BoundingBox::new(10.0, 20.0, 40.0, 16.0);
        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![
                    PaintOp::text_run(bbox, run.clone()),
                    PaintOp::char_overlap(bbox, run.clone()),
                    PaintOp::text_control_mark(bbox, run.clone()),
                    PaintOp::tab_leader(bbox, run.clone()),
                    PaintOp::text_decoration(bbox, run.clone(), TextDecorationKind::Underline),
                    PaintOp::text_decoration(bbox, run.clone(), TextDecorationKind::EmphasisDot),
                ],
            ),
        );

        let json = tree.to_json();

        assert!(json.contains("\"type\":\"charOverlap\""));
        assert!(json.contains("\"type\":\"textControlMark\""));
        assert!(json.contains("\"type\":\"tabLeader\""));
        assert!(json.contains("\"type\":\"textDecoration\""));
        assert!(json.contains("\"kind\":\"underline\""));
        assert!(json.contains("\"kind\":\"emphasisDot\""));
        assert!(json.contains("\"textSources\":[{\"id\":0,\"text\":\"A\\tB\""));
        assert!(json.contains("\"stableSourceKey\":\"section:1/para:2/char:3\""));
        assert!(json.contains("\"marker\":\"fieldEnd\""));
        assert!(json.contains("\"text.charOverlapOp\""));
        assert!(json.contains("\"text.charOverlapOp.bounded\""));
        assert!(json.contains("\"text.controlMarkOp\""));
        assert!(json.contains("\"text.controlMarkOp.positioned\""));
        assert!(json.contains("\"text.tabLeaderOp\""));
        assert!(json.contains("\"text.tabLeaderOp.bounded\""));
        assert!(json.contains("\"text.decorationOp\""));
        assert!(json.contains("\"text.decorationOp.bounded\""));
        assert!(json.contains("\"externalizedVisuals\":[\"charOverlap\",\"controlMarks\",\"tabLeaders\",\"decorations\"]"));
        assert!(json.contains("\"legacyVisuals\":{\"charOverlap\":\"mirror\""));
        assert!(json.contains("\"controlMarks\":[{\"kind\":\"paragraphEnd\",\"text\":\"↵\",\"x\":40.000,\"y\":0.000,\"fontSize\":14.000}]"));
        assert!(json.contains("\"baseline\":11.000,\"rotation\":0.000,\"isVertical\":false,\"marks\":[{\"kind\":\"paragraphEnd\""));

        let value: Value = serde_json::from_str(&json).expect("valid layer JSON");
        let ops = value["root"]["ops"].as_array().expect("leaf ops");
        let display_text = crate::renderer::composer::expand_pua_render_text(&run.text);
        let positions = compute_char_positions(&display_text, &run.style);
        let expected_end = clamp_tab_leader_end_x(
            &display_text,
            &positions,
            &run.style.tab_leaders[0],
            run.style.font_size,
        );
        let expected_end = (expected_end * 1_000.0).round() / 1_000.0;
        assert_eq!(ops[0]["tabLeaders"][0]["endX"], 40.0);
        assert_eq!(ops[1]["positionsComplete"], true);
        assert_eq!(ops[3]["leaders"][0]["endX"], expected_end);
        assert_eq!(ops[3]["leadersComplete"], true);
        assert_eq!(ops[4]["decoration"]["positionsComplete"], true);
        assert_eq!(ops[5]["decoration"]["positionsComplete"], true);
    }

    #[test]
    fn decoration_uses_display_positions_and_script_metrics() {
        let run = TextRunNode {
            text: "\u{E0BC}".to_string(),
            style: TextStyle {
                font_family: "Noto Sans".to_string(),
                font_size: 20.0,
                superscript: true,
                underline: UnderlineType::Bottom,
                tab_leaders: vec![TabLeaderInfo {
                    start_x: 1.0,
                    end_x: 20.0,
                    fill_type: 1,
                }],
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
            baseline: 20.0,
            field_marker: FieldMarkerType::None,
            layout_positions: None,
            display_text: None,
        };
        let bbox = BoundingBox::new(0.0, 0.0, 80.0, 24.0);
        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                bbox,
                None,
                vec![
                    PaintOp::text_run(bbox, run.clone()),
                    PaintOp::tab_leader(bbox, run.clone()),
                    PaintOp::text_decoration(bbox, run, TextDecorationKind::Underline),
                ],
            ),
        );

        let value: Value = serde_json::from_str(&tree.to_json()).expect("valid layer JSON");
        let ops = value["root"]["ops"].as_array().expect("leaf ops");
        assert_eq!(ops[1]["fontSize"], 14.0);
        assert_eq!(ops[1]["baseline"], 14.0);
        assert_eq!(ops[1]["leadersComplete"], true);
        let decoration = &ops[2]["decoration"];
        assert_eq!(decoration["fontSize"], 14.0);
        assert_eq!(decoration["baseline"], 14.0);
        assert_eq!(decoration["positions"], ops[0]["displayPositions"]);
        assert_eq!(decoration["positionsComplete"], true);
    }

    #[test]
    fn serializes_positioned_space_tab_and_line_break_control_marks() {
        let bbox = BoundingBox::new(10.0, 20.0, 80.0, 18.0);
        let run = TextRunNode {
            text: "A \t".to_string(),
            style: TextStyle {
                font_family: "Noto Sans".to_string(),
                font_size: 16.0,
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: true,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline: 13.0,
            field_marker: FieldMarkerType::None,
            layout_positions: None,
            display_text: None,
        };
        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![
                    PaintOp::text_run(bbox, run.clone()),
                    PaintOp::text_control_mark(bbox, run),
                ],
            ),
        );

        let value: Value = serde_json::from_str(&tree.to_json()).expect("valid layer JSON");
        let ops = value["root"]["ops"].as_array().expect("leaf ops");
        let marks = ops[1]["marks"].as_array().expect("positioned marks");
        assert_eq!(
            marks
                .iter()
                .map(|mark| mark["kind"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["space", "tab", "lineBreakEnd"]
        );
        assert_eq!(marks[0]["text"], "∨");
        assert_eq!(marks[1]["text"], "→");
        assert_eq!(marks[2]["text"], "↓");
        assert_eq!(ops[0]["controlMarks"], ops[1]["marks"]);
    }

    #[test]
    fn bounds_positioned_control_mark_export_and_reports_truncation() {
        let run = TextRunNode {
            text: " ".repeat(crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN + 1),
            style: TextStyle {
                font_family: "Noto Sans".to_string(),
                font_size: 12.0,
                tab_leaders: vec![TabLeaderInfo {
                    start_x: 1.0,
                    end_x: 20.0,
                    fill_type: 1,
                }],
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
            char_overlap: Some(CharOverlapInfo {
                border_type: 1,
                inner_char_size: 100,
                composition: None,
                empty_ink: false,
            }),
            border_fill_id: 0,
            baseline: 10.0,
            field_marker: FieldMarkerType::None,
            layout_positions: None,
            display_text: None,
        };
        let bbox = BoundingBox::new(0.0, 0.0, 100.0, 14.0);
        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                bbox,
                None,
                vec![
                    PaintOp::text_run(bbox, run.clone()),
                    PaintOp::text_control_mark(bbox, run.clone()),
                    PaintOp::text_decoration(bbox, run.clone(), TextDecorationKind::Underline),
                    PaintOp::char_overlap(bbox, run.clone()),
                    PaintOp::tab_leader(bbox, run),
                ],
            ),
        );

        let value: Value = serde_json::from_str(&tree.to_json()).expect("valid layer JSON");
        let ops = value["root"]["ops"].as_array().expect("leaf ops");
        assert_eq!(
            ops[1]["marks"].as_array().expect("bounded marks").len(),
            crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN
        );
        assert_eq!(ops[0]["controlMarksComplete"], false);
        assert_eq!(ops[1]["marksComplete"], false);
        assert_eq!(
            ops[2]["decoration"]["positions"]
                .as_array()
                .expect("bounded decoration positions")
                .len(),
            crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN + 1
        );
        assert_eq!(ops[2]["decoration"]["positionsComplete"], false);
        assert_eq!(ops[3]["positionsComplete"], false);
        assert_eq!(
            ops[3]["positions"]
                .as_array()
                .expect("bounded overlap positions")
                .len(),
            crate::paint::MAX_POSITIONED_CONTROL_MARKS_PER_RUN + 1
        );
        assert_eq!(ops[4]["leadersComplete"], false);
        assert!(value["usedFeatures"]
            .as_array()
            .expect("used features")
            .iter()
            .any(|feature| feature == "text.controlMarkOp.bounded"));
        assert!(value["usedFeatures"]
            .as_array()
            .expect("used features")
            .iter()
            .any(|feature| feature == "text.decorationOp.bounded"));
        assert!(value["usedFeatures"]
            .as_array()
            .expect("used features")
            .iter()
            .any(|feature| feature == "text.charOverlapOp.bounded"));
        assert!(value["usedFeatures"]
            .as_array()
            .expect("used features")
            .iter()
            .any(|feature| feature == "text.tabLeaderOp.bounded"));
    }

    fn optional_glyph_run_variant_tree() -> PageLayerTree {
        let source = TextSourceSpan {
            id: TextSourceId(0),
            utf8_range: TextSourceRange::new(0, 1),
            utf16_range: TextSourceRange::new(0, 1),
            stable_source_key: None,
        };
        let shape_key = ShapeKey {
            font_instance: FontInstanceKey {
                face_key: FontFaceKey("face-0".to_string()),
                size_px: 12.0,
                variations: Vec::new(),
                synthetic_bold: false,
                synthetic_italic: false,
            },
            direction: TextDirection::Ltr,
            writing_mode: WritingMode::HorizontalTb,
            script: Some(ScriptTag("DFLT".to_string())),
            language: None,
            features: Vec::new(),
            shaping_engine: ShapingEngineId("test".to_string()),
            fallback_policy: FontFallbackPolicyId("none".to_string()),
        };
        let text_run = PaintOp::text_run(
            BoundingBox::new(0.0, 0.0, 20.0, 20.0),
            TextRunNode {
                text: "A".to_string(),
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
            },
        );
        let glyph_run = PaintOp::GlyphRun {
            paint_transform: None,
            bbox: BoundingBox::new(0.0, 0.0, 20.0, 20.0),
            run: Box::new(LayerGlyphRunPaint {
                source,
                variant: PaintVariantMeta {
                    equivalence_group: "text-0".to_string(),
                    variant_id: "glyphRun".to_string(),
                    variant_kind: TextVariantKind::GlyphRun,
                    part_index: 0,
                    part_count: 1,
                    is_default_fallback: false,
                    requires: vec!["fontResources".to_string(), "text.glyphRun".to_string()],
                    quality: Some(TextVariantQuality::Exact),
                    anchor_op_id: None,
                    local_paint_order: None,
                },
                paint_style: PaintTextStyle::from(&TextStyle {
                    font_family: "Test".to_string(),
                    font_size: 12.0,
                    shade_color: 0x00FF_FFFF,
                    ..Default::default()
                }),
                shape_key,
                placement: crate::paint::TextRunPlacement {
                    run_to_page: LayerAffineTransform {
                        a: 1.0,
                        b: 0.0,
                        c: 0.0,
                        d: 1.0,
                        e: 0.0,
                        f: 12.0,
                    },
                    baseline_y: 0.0,
                },
                // Both fixture TTC faces have maxp.numGlyphs = 2; exactFace is glyph 1.
                glyph_ids: vec![1],
                positions: vec![LayerPoint { x: 0.0, y: 0.0 }],
                advances: Some(vec![LayerVector { dx: 12.0, dy: 0.0 }]),
                clusters: vec![GlyphCluster {
                    source_range_utf8: TextSourceRange::new(0, 1),
                    source_range_utf16: Some(TextSourceRange::new(0, 1)),
                    text_range_utf8: Some(TextSourceRange::new(0, 1)),
                    glyph_range: GlyphRange::new(0, 1),
                    flags: Vec::new(),
                }],
                direction: TextDirection::Ltr,
                bidi_level: Some(0),
                writing_mode: WritingMode::HorizontalTb,
                orientation: GlyphRunOrientation::Horizontal,
                glyph_transforms: None,
                diagnostics: GlyphRunDiagnostics {
                    quality: TextVariantQuality::Exact,
                    replay_eligibility: GlyphRunReplayEligibility::Portable,
                    strict_visual_eligible: true,
                    max_origin_delta_px: 0.0,
                    max_advance_delta_px: 0.0,
                    max_residual_after_adjustment_px: 0.0,
                    cluster_mismatch_count: 0,
                    missing_glyph_count: 0,
                    used_fallback_font_count: 0,
                    reason: None,
                },
            }),
        };

        PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![text_run, glyph_run],
            ),
        )
    }

    fn add_portable_font_resources(resources: &mut ResourceArena) {
        let font_bytes = FIXTURE_TTC;
        resources.intern_font_blob_bytes(font_bytes);
        let blob_key = FontBlobKey("blob-0".to_string());
        let face_key = FontFaceKey("face-0".to_string());
        let digest_value = resource_digest_hex(font_bytes);
        let digest = FontDigest {
            algorithm: RESOURCE_KEY_ALGORITHM.to_string(),
            value: digest_value.clone(),
        };
        let data_ref = BinaryResourceRef {
            kind: BinaryResourceKind::FontBlob,
            id: font_blob_resource_key(font_bytes.len(), &digest_value),
        };
        resources.font_resources_mut().blobs.push(FontBlobResource {
            id: blob_key.clone(),
            digest: Some(digest.clone()),
            source: FontResourceSource::Embedded,
            data_ref: Some(data_ref.clone()),
            portability: FontPortability::PortableBlob { digest, data_ref },
        });
        resources.font_resources_mut().faces.push(FontFaceResource {
            id: face_key,
            blob_key,
            face_index: 0,
            postscript_name: None,
            family_names: Vec::new(),
            style_names: Vec::new(),
            weight_class: None,
            width_class: None,
            italic: None,
        });
    }

    #[test]
    fn serializes_optional_glyph_run_variant_with_text_run_fallback() {
        let tree = optional_glyph_run_variant_tree();
        let json = tree.to_json();

        assert!(json.contains("\"type\":\"glyphRun\""));
        assert!(json.contains("\"fontResources\":{\"blobs\":[],\"faces\":[]}"));
        assert!(json.contains("\"optionalFeatures\":[\"fontResources\",\"text.glyphRun\"]"));
        assert!(json.contains("\"variants\":[\"textRun\",\"glyphRun\"]"));
        assert!(
            json.contains("\"variant\":{\"equivalenceGroup\":\"text-0\",\"variantId\":\"textRun\"")
        );
        assert!(json.contains("\"variantId\":\"glyphRun\""));
        assert!(json.contains("\"glyphIds\":[1]"));
        assert!(json.contains("\"replayEligibility\":\"portable\""));
        assert!(json.contains("\"strictVisualEligible\":true"));
        assert!(json.contains("\"slotDiagnostics\":[{\"paintOrderSlotId\":\"text-0\""));
        assert!(json.contains("\"strictVariantAvailable\":false"));
        assert!(json.contains("\"fallbackReason\":\"fontFaceMissing\""));
    }

    #[test]
    fn serializes_strict_glyph_run_variant_when_font_resources_are_proven() {
        let mut tree = optional_glyph_run_variant_tree();
        add_portable_font_resources(&mut tree.resources);
        let json = tree.to_json();

        assert!(json.contains("\"type\":\"glyphRun\""));
        assert!(json.contains("\"fontResources\":{\"blobs\":["));
        assert!(json.contains("\"portability\":\"portableBlob\""));
        assert!(json.contains("\"faces\":["));
        assert!(json.contains("\"fontBlobs\":[\"dHRjZg"));
        assert!(json.contains("\"fontBlobKeys\":[\"font:blake3:1752:"));
        assert!(json.contains("\"optionalFeatures\":[\"fontResources\",\"text.glyphRun\"]"));
        assert!(json.contains("\"variants\":[\"textRun\",\"glyphRun\"]"));
        assert!(json.contains("\"strictVariantAvailable\":true"));
    }

    #[test]
    fn serializes_glyph_outline_variant_with_strict_sidecar_contract() {
        let source = TextSourceSpan {
            id: TextSourceId(0),
            utf8_range: TextSourceRange::new(0, 1),
            utf16_range: TextSourceRange::new(0, 1),
            stable_source_key: None,
        };
        let text_run = PaintOp::text_run(
            BoundingBox::new(0.0, 0.0, 20.0, 20.0),
            TextRunNode {
                text: "A".to_string(),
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
            },
        );
        let outline = PaintOp::GlyphOutline {
            paint_transform: None,
            bbox: BoundingBox::new(0.0, 0.0, 20.0, 20.0),
            outline: Box::new(LayerGlyphOutlinePaint {
                source,
                variant: PaintVariantMeta {
                    equivalence_group: "text-0".to_string(),
                    variant_id: "glyphOutline".to_string(),
                    variant_kind: TextVariantKind::GlyphOutline,
                    part_index: 0,
                    part_count: 1,
                    is_default_fallback: false,
                    requires: vec![
                        "text.glyphOutline".to_string(),
                        "text.glyphOutline.strictSidecar".to_string(),
                    ],
                    quality: Some(TextVariantQuality::Exact),
                    anchor_op_id: Some("text-0".to_string()),
                    local_paint_order: Some(0),
                },
                payload_kind: GlyphOutlinePayloadKind::MonochromeFillStroke,
                color_layers: None,
                bitmap_glyph: None,
                svg_glyph: None,
                paint_style: PaintTextStyle::from(&TextStyle {
                    font_family: "Test".to_string(),
                    font_size: 12.0,
                    shade_color: 0x00FF_FFFF,
                    ..Default::default()
                }),
                placement: crate::paint::TextRunPlacement {
                    run_to_page: LayerAffineTransform {
                        a: 1.0,
                        b: 0.0,
                        c: 0.0,
                        d: 1.0,
                        e: 0.0,
                        f: 12.0,
                    },
                    baseline_y: 0.0,
                },
                paths: vec![LayerGlyphOutlinePath {
                    glyph_id: 42,
                    source_range_utf8: TextSourceRange::new(0, 1),
                    glyph_range: GlyphRange::new(0, 1),
                    commands: vec![
                        PathCommand::MoveTo(0.0, 0.0),
                        PathCommand::LineTo(10.0, 0.0),
                        PathCommand::ClosePath,
                    ],
                    fill_rule: GlyphOutlineFillRule::NonZero,
                }],
                stroke: Some(GlyphOutlineStrokeStyle {
                    color: 0x00000000,
                    width: 1.0,
                    join: GlyphOutlineStrokeJoin::Miter,
                    cap: GlyphOutlineStrokeCap::Butt,
                    miter_limit: 2.0,
                    paint_order: crate::paint::GlyphOutlinePaintOrder::FillThenStroke,
                }),
                diagnostics: GlyphRunDiagnostics {
                    quality: TextVariantQuality::Exact,
                    replay_eligibility: GlyphRunReplayEligibility::Portable,
                    strict_visual_eligible: true,
                    max_origin_delta_px: 0.0,
                    max_advance_delta_px: 0.0,
                    max_residual_after_adjustment_px: 0.0,
                    cluster_mismatch_count: 0,
                    missing_glyph_count: 0,
                    used_fallback_font_count: 0,
                    reason: None,
                },
            }),
        };

        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![text_run, outline],
            ),
        );
        let json = tree.to_json();

        assert!(json.contains("\"type\":\"glyphOutline\""));
        assert!(json.contains("\"payloadKind\":\"monochromeFillStroke\""));
        assert!(json.contains("\"anchorOpId\":\"text-0\""));
        assert!(json.contains("\"paths\":[{\"glyphId\":42"));
        assert!(json.contains("\"fillRule\":\"nonzero\""));
        assert!(json.contains("\"stroke\":{\"color\":\"#000000\""));
        assert!(json.contains("\"strictSubset\":true"));
        assert!(json.contains("\"text.glyphOutline\""));
        assert!(json.contains("\"text.glyphOutline.strictSidecar\""));
        assert!(json.contains("\"variants\":[\"textRun\",\"glyphOutline\"]"));
        assert!(json.contains("\"variantKind\":\"glyphOutline\""));
    }

    #[test]
    fn serializes_advanced_glyph_outline_payload_gate_metadata() {
        let outline = PaintOp::GlyphOutline {
            paint_transform: None,
            bbox: BoundingBox::new(0.0, 0.0, 20.0, 20.0),
            outline: Box::new(LayerGlyphOutlinePaint {
                source: TextSourceSpan {
                    id: TextSourceId(0),
                    utf8_range: TextSourceRange::new(0, 1),
                    utf16_range: TextSourceRange::new(0, 1),
                    stable_source_key: None,
                },
                variant: PaintVariantMeta {
                    equivalence_group: "text-0".to_string(),
                    variant_id: "glyphOutlineColor".to_string(),
                    variant_kind: TextVariantKind::GlyphOutline,
                    part_index: 0,
                    part_count: 1,
                    is_default_fallback: false,
                    requires: vec![
                        "text.glyphOutline".to_string(),
                        "text.glyphOutline.colorLayers".to_string(),
                        "text.glyphOutline.colorLayers.colrV1".to_string(),
                    ],
                    quality: Some(TextVariantQuality::Exact),
                    anchor_op_id: Some("text-0".to_string()),
                    local_paint_order: Some(0),
                },
                payload_kind: GlyphOutlinePayloadKind::ColorLayers,
                color_layers: Some(ColorLayersPayload {
                    color_format: ColorGlyphFormat::ColrV1,
                    source_font_ref: Some(FontColorGlyphRef {
                        face_key: Some("fixture:resource:face".to_string()),
                        glyph_id: Some(42),
                        palette_index: Some(0),
                        color_format: Some(ColorGlyphFormat::ColrV1),
                    }),
                    palette_ref: None,
                    layers: Vec::new(),
                    paint_graph: Some(ColorPaintGraphPayload {
                        root_node_id: 0,
                        nodes: vec![ColorPaintGraphNode {
                            node_id: 0,
                            kind: ColorPaintGraphNodeKind::SolidPath,
                            solid_path: Some(ColorPaintSolidPathNode {
                                commands: vec![
                                    PathCommand::MoveTo(0.0, 0.0),
                                    PathCommand::LineTo(10.0, 0.0),
                                    PathCommand::ClosePath,
                                ],
                                fill: ResolvedColor {
                                    color_space: Some("sRGB".to_string()),
                                    rgba: [0.0, 0.0, 0.0, 1.0],
                                },
                                fill_rule: GlyphOutlineFillRule::NonZero,
                                source_glyph_id: Some(42),
                                palette_index: Some(0),
                            }),
                            linear_gradient_path: None,
                            radial_gradient_path: None,
                            sweep_gradient_path: None,
                            transform: None,
                            composite: None,
                            clip: None,
                            source_range_utf8: Some(TextSourceRange::new(0, 1)),
                            glyph_range: Some(GlyphRange::new(0, 1)),
                            source_font_ref: Some(FontColorGlyphRef {
                                face_key: Some("fixture:resource:face".to_string()),
                                glyph_id: Some(42),
                                palette_index: Some(0),
                                color_format: Some(ColorGlyphFormat::ColrV1),
                            }),
                        }],
                    }),
                    source_range_utf8: Some(TextSourceRange::new(0, 1)),
                    glyph_range: Some(GlyphRange::new(0, 1)),
                }),
                bitmap_glyph: None,
                svg_glyph: None,
                paint_style: PaintTextStyle::from(&TextStyle {
                    font_family: "Test".to_string(),
                    font_size: 12.0,
                    shade_color: 0x00FF_FFFF,
                    ..Default::default()
                }),
                placement: crate::paint::TextRunPlacement {
                    run_to_page: LayerAffineTransform {
                        a: 1.0,
                        b: 0.0,
                        c: 0.0,
                        d: 1.0,
                        e: 0.0,
                        f: 12.0,
                    },
                    baseline_y: 0.0,
                },
                paths: Vec::new(),
                stroke: None,
                diagnostics: GlyphRunDiagnostics {
                    quality: TextVariantQuality::Exact,
                    replay_eligibility: GlyphRunReplayEligibility::Portable,
                    strict_visual_eligible: true,
                    max_origin_delta_px: 0.0,
                    max_advance_delta_px: 0.0,
                    max_residual_after_adjustment_px: 0.0,
                    cluster_mismatch_count: 0,
                    missing_glyph_count: 0,
                    used_fallback_font_count: 0,
                    reason: None,
                },
            }),
        };

        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(BoundingBox::new(0.0, 0.0, 120.0, 80.0), None, vec![outline]),
        );
        let json = tree.to_json();

        assert!(json.contains("\"payloadKind\":\"colorLayers\""));
        assert!(json.contains("\"payloadResourceKey\":\"glyphPayload:colorLayers"));
        assert!(json.contains("\"colorLayers\":{\"colorFormat\":\"colrV1\""));
        assert!(json.contains("\"kind\":\"solidPath\""));
        assert!(json.contains("\"colrv1Stage1GraphContract\":true"));
        assert!(json.contains("\"text.glyphOutline.colorLayers\""));
        assert!(json.contains("\"text.glyphOutline.colorLayers.colrV1\""));
        assert!(json.contains("\"text.glyphOutline.payloadResourceKey\""));
        assert_eq!(
            json.matches("\"text.glyphOutline.payloadResourceDigestKey\"")
                .count(),
            1,
            "color-layer metadata containing ':resource:' must not advertise a resource digest payload feature"
        );
    }

    #[test]
    fn serializes_bitmap_and_svg_glyph_payload_resource_keys() {
        let source = TextSourceSpan {
            id: TextSourceId(0),
            utf8_range: TextSourceRange::new(0, 1),
            utf16_range: TextSourceRange::new(0, 1),
            stable_source_key: None,
        };
        let diagnostics = GlyphRunDiagnostics {
            quality: TextVariantQuality::Exact,
            replay_eligibility: GlyphRunReplayEligibility::Portable,
            strict_visual_eligible: true,
            max_origin_delta_px: 0.0,
            max_advance_delta_px: 0.0,
            max_residual_after_adjustment_px: 0.0,
            cluster_mismatch_count: 0,
            missing_glyph_count: 0,
            used_fallback_font_count: 0,
            reason: None,
        };
        let placement = crate::paint::TextRunPlacement {
            run_to_page: LayerAffineTransform {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                e: 0.0,
                f: 12.0,
            },
            baseline_y: 0.0,
        };
        let text_style = PaintTextStyle::from(&TextStyle {
            font_family: "Test".to_string(),
            font_size: 12.0,
            shade_color: 0x00FF_FFFF,
            ..Default::default()
        });
        let incomplete_bitmap_outline = LayerGlyphOutlinePaint {
            source: source.clone(),
            variant: PaintVariantMeta {
                equivalence_group: "text-invalid".to_string(),
                variant_id: "bitmapGlyphInvalid".to_string(),
                variant_kind: TextVariantKind::GlyphOutline,
                part_index: 0,
                part_count: 1,
                is_default_fallback: false,
                requires: vec!["text.glyphOutline.bitmapGlyph".to_string()],
                quality: Some(TextVariantQuality::Exact),
                anchor_op_id: Some("text-invalid".to_string()),
                local_paint_order: Some(0),
            },
            payload_kind: GlyphOutlinePayloadKind::BitmapGlyph,
            color_layers: None,
            bitmap_glyph: Some(BitmapGlyphPayload {
                image_ref: ImageResourceId(7),
                source_range_utf8: TextSourceRange::new(0, 1),
                glyph_range: GlyphRange::new(0, 1),
                placement: BoundingBox::new(0.0, 0.0, 10.0, 10.0),
                alpha_premultiplied: true,
                scaling_policy: BitmapGlyphScalingPolicy::BackendDefault,
                filtering: BitmapGlyphFiltering::Linear,
                transform_to_run: None,
            }),
            svg_glyph: None,
            paint_style: text_style.clone(),
            placement,
            paths: Vec::new(),
            stroke: None,
            diagnostics: diagnostics.clone(),
        };
        assert!(!incomplete_bitmap_outline.has_payload_resource_key());
        assert!(incomplete_bitmap_outline.payload_resource_key().is_none());
        let mut resources = ResourceArena::default();
        let invalid_image_id = resources.intern_image_bytes(&[1, 2, 3, 4]);
        let mut invalid_bitmap_with_resource = incomplete_bitmap_outline.clone();
        invalid_bitmap_with_resource
            .bitmap_glyph
            .as_mut()
            .unwrap()
            .image_ref = invalid_image_id;
        assert!(!has_payload_resource_digest_key(
            &invalid_bitmap_with_resource,
            &resources
        ));
        let bitmap_outline = PaintOp::GlyphOutline {
            paint_transform: None,
            bbox: BoundingBox::new(0.0, 0.0, 20.0, 20.0),
            outline: Box::new(LayerGlyphOutlinePaint {
                source: source.clone(),
                variant: PaintVariantMeta {
                    equivalence_group: "text-0".to_string(),
                    variant_id: "bitmapGlyph".to_string(),
                    variant_kind: TextVariantKind::GlyphOutline,
                    part_index: 0,
                    part_count: 1,
                    is_default_fallback: false,
                    requires: vec!["text.glyphOutline.bitmapGlyph".to_string()],
                    quality: Some(TextVariantQuality::Exact),
                    anchor_op_id: Some("text-0".to_string()),
                    local_paint_order: Some(0),
                },
                payload_kind: GlyphOutlinePayloadKind::BitmapGlyph,
                color_layers: None,
                bitmap_glyph: Some(BitmapGlyphPayload {
                    image_ref: ImageResourceId(0),
                    source_range_utf8: TextSourceRange::new(0, 1),
                    glyph_range: GlyphRange::new(0, 1),
                    placement: BoundingBox::new(0.1234, 0.5678, 10.9876, 10.5432),
                    alpha_premultiplied: true,
                    scaling_policy: BitmapGlyphScalingPolicy::SourceExact,
                    filtering: BitmapGlyphFiltering::Linear,
                    transform_to_run: None,
                }),
                svg_glyph: None,
                paint_style: text_style.clone(),
                placement,
                paths: Vec::new(),
                stroke: None,
                diagnostics: diagnostics.clone(),
            }),
        };
        let svg_outline = PaintOp::GlyphOutline {
            paint_transform: None,
            bbox: BoundingBox::new(20.0, 0.0, 20.0, 20.0),
            outline: Box::new(LayerGlyphOutlinePaint {
                source,
                variant: PaintVariantMeta {
                    equivalence_group: "text-1".to_string(),
                    variant_id: "svgGlyph".to_string(),
                    variant_kind: TextVariantKind::GlyphOutline,
                    part_index: 0,
                    part_count: 1,
                    is_default_fallback: false,
                    requires: vec!["text.glyphOutline.svgGlyph".to_string()],
                    quality: Some(TextVariantQuality::Exact),
                    anchor_op_id: Some("text-1".to_string()),
                    local_paint_order: Some(0),
                },
                payload_kind: GlyphOutlinePayloadKind::SvgGlyph,
                color_layers: None,
                bitmap_glyph: None,
                svg_glyph: Some(SvgGlyphPayload {
                    svg_ref: SvgResourceId(0),
                    source_range_utf8: TextSourceRange::new(0, 1),
                    glyph_range: GlyphRange::new(0, 1),
                    view_box: BoundingBox::new(0.1234, 0.5678, 10.9876, 10.5432),
                    intrinsic_size: Some(LayerVector { dx: 10.0, dy: 10.0 }),
                    font_em_box: None,
                    static_sanitized: true,
                    script_allowed: false,
                    animation_allowed: false,
                    external_resources_allowed: false,
                    interactivity_allowed: false,
                    transform_to_run: None,
                }),
                paint_style: text_style,
                placement,
                paths: Vec::new(),
                stroke: None,
                diagnostics,
            }),
        };
        let mut tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![bitmap_outline, svg_outline],
            ),
        );
        let image_bytes = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let svg_fragment = "<path d=\"M0 0H10V10Z\"/>";
        let image_id = tree.resources.intern_image_bytes(&image_bytes);
        let svg_id = tree.resources.intern_svg_fragment(svg_fragment);
        assert_eq!(image_id, ImageResourceId(0));
        assert_eq!(svg_id, SvgResourceId(0));
        let image_resource_key = tree
            .resources
            .image_resource_key(image_id)
            .unwrap()
            .to_string();
        let svg_resource_key = tree.resources.svg_resource_key(svg_id).unwrap().to_string();

        let json = tree.to_json();

        // 상수에서 끌어온다 — 숫자를 박아 두면 schema minor 를 올릴 때마다 무관한 테스트가 깨진다.
        assert!(json.contains(&format!(
            "\"schemaMinorVersion\":{}",
            LAYER_TREE_SCHEMA.schema_minor_version
        )));
        assert!(json.contains("\"payloadResourceKey\":\"glyphPayload:bitmapGlyph:imageRef:0"));
        assert!(json.contains("placement:0.123,0.568,10.988,10.543"));
        assert!(json.contains(&format!(":resource:{image_resource_key}\"")));
        assert!(json.contains("\"payloadResourceKey\":\"glyphPayload:svgGlyph:svgRef:0"));
        assert!(json.contains("viewBox:0.123,0.568,10.988,10.543"));
        assert!(json.contains(&format!(":resource:{svg_resource_key}\"")));
        assert!(json.contains("\"vectorResourceId\":0"));
        assert!(json.contains("\"strictVisualContract\":true"));
        assert!(json.contains("\"staticSanitizedContract\":true"));
        assert!(json.contains("\"text.glyphOutline.payloadResourceKey\""));
        assert!(json.contains("\"text.glyphOutline.payloadResourceDigestKey\""));
        assert!(json.contains("\"text.glyphOutline.svgGlyph.vectorResourceId\""));
        assert!(json.contains("\"usedFeatures\":[\"text.paintStyle\""));
        assert!(json.contains("\"fontResources\""));
        assert!(json.contains("\"optionalFeatures\":[\"fontResources\""));
        assert!(json.contains("\"resources\":{\"tableId\":1,\"images\":[\"iVBORw0KGgo=\"]"));
        assert!(json.contains(&format!("\"imageKeys\":[\"{image_resource_key}\"]")));
        assert!(json.contains(&format!("\"svgKeys\":[\"{svg_resource_key}\"]")));
        assert!(json.contains("\"svgFragments\":[\"<path d=\\\"M0 0H10V10Z\\\"/>\"]"));
    }

    /// 그림 바이트는 base64 로 나가므로 이스케이프 대상이 없다 — 그 전제로 이스케이프
    /// 스캔을 없앴으니, 제어문자·따옴표·역슬래시를 포함한 바이트도 JSON 파서를 통과해
    /// 원본으로 되돌아오는지 왕복으로 고정한다 (Task #3315).
    #[test]
    fn image_bytes_survive_json_round_trip_for_every_byte_value() {
        use base64::Engine;

        let image_bytes: Vec<u8> = (0..=255u8).collect();
        let background = PageBackgroundNode {
            background_color: None,
            border_color: None,
            border_width: 0.0,
            gradient: None,
            image: Some(PageBackgroundImage {
                data: image_bytes.clone(),
                fill_mode: ImageFillMode::FitToSize,
                brightness: 0,
                contrast: 0,
                effect: ImageEffect::RealPic,
            }),
        };

        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![
                    PaintOp::page_background(BoundingBox::new(0.0, 0.0, 120.0, 80.0), background),
                    PaintOp::image(
                        BoundingBox::new(3.0, 4.0, 30.0, 20.0),
                        ImageNode::new(7, Some(image_bytes.clone())),
                        None,
                    ),
                ],
            ),
        );

        let value: Value = serde_json::from_str(&tree.to_json()).expect("valid layer JSON");
        let ops = value["root"]["ops"].as_array().expect("ops");

        let decode = |op: &Value, pointer: &str| {
            let encoded = op.pointer(pointer).and_then(Value::as_str).expect(pointer);
            base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .expect("base64 왕복")
        };

        assert_eq!(decode(&ops[0], "/image/base64"), image_bytes);
        assert_eq!(decode(&ops[1], "/base64"), image_bytes);
    }

    #[test]
    fn known_text_features_are_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for feature in KNOWN_TEXT_FEATURES {
            assert!(seen.insert(*feature), "duplicate known feature: {feature}");
        }
    }

    #[test]
    fn serializes_backend_replay_payload_fields() {
        let mut path = PathNode::new(
            vec![
                PathCommand::MoveTo(0.0, 0.0),
                PathCommand::LineTo(10.0, 10.0),
            ],
            ShapeStyle::default(),
            None,
        );
        path.connector_endpoints = Some((1.0, 2.0, 3.0, 4.0));
        path.line_style = Some(LineStyle {
            color: 0x0056_3412,
            width: 2.0,
            dash: StrokeDash::DashDot,
            ..Default::default()
        });

        let mut image = ImageNode::new(7, Some(vec![1, 2, 3]));
        image.effect = ImageEffect::BlackWhite;
        image.brightness = -50;
        image.contrast = 70;
        image.crop = Some((0, 0, 144000, 81000));
        image.original_size_hu = Some((144000, 81000));

        let tree = PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![
                    PaintOp::path(BoundingBox::new(1.0, 2.0, 30.0, 20.0), path),
                    PaintOp::image(BoundingBox::new(3.0, 4.0, 30.0, 20.0), image, None),
                    PaintOp::equation(
                        BoundingBox::new(5.0, 6.0, 30.0, 20.0),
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
                        },
                    ),
                    PaintOp::placeholder(
                        BoundingBox::new(7.0, 8.0, 30.0, 20.0),
                        PlaceholderNode::new(0x00F0F0F0, 0x00000000, "OLE".to_string()),
                    ),
                    PaintOp::raw_svg(
                        BoundingBox::new(9.0, 10.0, 30.0, 20.0),
                        RawSvgNode::new("<g><path d=\"M0 0L1 1\"/></g>".to_string()),
                    ),
                ],
            ),
        );

        let json = tree.to_json();
        let value: Value = serde_json::from_str(&json).expect("valid layer JSON");
        let path_op = &value["root"]["ops"][0];

        assert!(json.contains("\"connectorEndpoints\":{\"x1\":1.000"));
        assert!(json.contains("\"lineStyle\":"));
        assert_eq!(path_op["lineStyle"]["color"], "#123456");
        assert_eq!(path_op["lineStyle"]["width"], 2.0);
        assert_eq!(path_op["lineStyle"]["dash"], "dashDot");
        assert!(json.contains("\"effect\":\"blackWhite\""));
        assert!(json.contains("\"brightness\":-50"));
        assert!(json.contains("\"contrast\":70"));
        assert!(json.contains("\"originalSizeHu\":[144000,81000]"));
        assert!(json.contains("\"svgContent\":\"<text>x</text>\""));
        assert!(json.contains("\"layoutBox\":{\"x\":0.000000"));
        assert!(json.contains("\"kind\":{\"type\":\"text\",\"text\":\"x\"}"));
        assert!(json.contains("\"type\":\"placeholder\""));
        assert!(json.contains("\"label\":\"OLE\""));
        assert!(json.contains("\"type\":\"rawSvg\""));
        assert!(json.contains("\"svg\":\"<g><path d=\\\"M0 0L1 1\\\"/></g>\""));
    }

    #[test]
    fn serializes_layer_node_metadata() {
        let leaf = LayerNode::leaf(BoundingBox::new(0.0, 0.0, 10.0, 10.0), None, Vec::new());
        let clip = LayerNode::clip_rect(
            BoundingBox::new(0.0, 0.0, 10.0, 10.0),
            None,
            BoundingBox::new(1.0, 1.0, 8.0, 8.0),
            leaf,
            ClipKind::Body,
        );
        let root = LayerNode::group(
            BoundingBox::new(0.0, 0.0, 10.0, 10.0),
            None,
            vec![clip],
            CacheHint::StaticSubtree,
            GroupKind::Column(2),
        )
        .with_layer(Some(RenderLayerInfo::new(
            Some(TextWrap::BehindText),
            7,
            42,
        )));

        let json = PageLayerTree::new(10.0, 10.0, root).to_json();

        assert!(json.contains("\"groupKind\":{\"kind\":\"column\",\"index\":2}"));
        assert!(json.contains("\"cacheHint\":\"staticSubtree\""));
        assert!(json.contains("\"clipKind\":\"body\""));
        assert!(json
            .contains("\"layer\":{\"textWrap\":\"behindText\",\"zOrder\":7,\"stableIndex\":42}"));
    }

    #[test]
    fn serializes_textbox_clip_kind() {
        let leaf = LayerNode::leaf(BoundingBox::new(0.0, 0.0, 10.0, 10.0), None, Vec::new());
        let root = LayerNode::clip_rect(
            BoundingBox::new(0.0, 0.0, 10.0, 10.0),
            None,
            BoundingBox::new(1.0, 1.0, 8.0, 8.0),
            leaf,
            ClipKind::TextBox,
        );

        let json = PageLayerTree::new(10.0, 10.0, root).to_json();

        assert!(json.contains("\"clipKind\":\"textBox\""));
    }

    #[test]
    fn serializes_layer_option_metadata() {
        let root = LayerNode::leaf(BoundingBox::new(0.0, 0.0, 10.0, 10.0), None, Vec::new());
        let json = PageLayerTree::new(10.0, 10.0, root)
            .with_output_options(crate::paint::LayerOutputOptions {
                show_paragraph_marks: true,
                show_control_codes: true,
                show_transparent_borders: true,
                clip_enabled: false,
                debug_overlay: true,
            })
            .to_json();

        let parsed: Value = serde_json::from_str(&json).expect("PageLayerTree JSON");

        assert_eq!(
            parsed["buildOptions"]["showTransparentBorders"].as_bool(),
            Some(true)
        );
        assert_eq!(parsed["buildOptions"]["clipEnabled"].as_bool(), Some(false));
        assert_eq!(parsed["debugOptions"]["debugOverlay"].as_bool(), Some(true));
        assert_eq!(
            parsed["outputOptions"]["showParagraphMarks"].as_bool(),
            Some(true)
        );
        assert_eq!(
            parsed["outputOptions"]["showControlCodes"].as_bool(),
            Some(true)
        );
        assert_eq!(
            parsed["outputOptions"]["showTransparentBorders"].as_bool(),
            Some(true)
        );
        assert_eq!(
            parsed["outputOptions"]["clipEnabled"].as_bool(),
            Some(false)
        );
        assert_eq!(
            parsed["outputOptions"]["debugOverlay"].as_bool(),
            Some(true)
        );
    }
}

#[cfg(test)]
mod image_bytes_mode_tests {
    //! Task #3315: `imageBytes` 최상위 값과 op 단위 `imageBytesOmitted` 의 관계를 못박는다.
    //!
    //! 생략은 신원 키를 낼 수 있는 op 만 대상이므로 **한 문서 안에 두 종류가 섞일 수 있다.**
    //! 그 상태에서 최상위 값이 무엇을 뜻하는지가 열려 있었다 — 요청 모드인가, 모든 op 의 실제
    //! 저장 방식인가. 여기서 **요청 모드**로 확정하고, 그러므로 소비자는 op 단위 표식을 봐야
    //! 한다는 것을 고정한다.
    //!
    //! samples 전수에 키 없는 그림이 섞인 문서가 없어(전 표본 `cacheable:true`) 문서 단위
    //! 테스트로는 이 상태를 만들 수 없다. 그래서 트리를 직접 조립한다.

    use super::LayerJsonOptions;
    use crate::paint::{LayerNode, PageLayerTree, PaintOp};
    use crate::renderer::render_tree::{BoundingBox, ImageNode};
    use serde_json::Value;

    /// 키를 낼 수 있는 그림(`bin_data_id != 0`)과 낼 수 없는 합성 그림(`0`)을 함께 담은 트리.
    fn mixed_tree() -> PageLayerTree {
        let png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        PageLayerTree::new(
            120.0,
            80.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 120.0, 80.0),
                None,
                vec![
                    PaintOp::image(
                        BoundingBox::new(0.0, 0.0, 10.0, 10.0),
                        ImageNode::new(7, Some(png.clone())),
                        None,
                    ),
                    PaintOp::image(
                        BoundingBox::new(20.0, 0.0, 10.0, 10.0),
                        ImageNode::new(0, Some(png)),
                        None,
                    ),
                ],
            ),
        )
    }

    fn image_ops(json: &str) -> Vec<Value> {
        let value: Value = serde_json::from_str(json).expect("valid layer JSON");
        value["root"]["ops"]
            .as_array()
            .expect("ops")
            .iter()
            .filter(|op| op.get("type").and_then(Value::as_str) == Some("image"))
            .cloned()
            .collect()
    }

    #[test]
    fn issue_3315_top_level_image_bytes_is_the_requested_mode_not_a_per_op_guarantee() {
        let json = mixed_tree().to_json_with_options(LayerJsonOptions {
            omit_image_bytes: true,
            ..LayerJsonOptions::default()
        });
        let ops = image_ops(&json);
        assert_eq!(ops.len(), 2);

        assert!(
            json.contains("\"imageBytes\":\"byKey\""),
            "요청한 모드를 최상위에 싣는다"
        );

        // 키가 있는 op — 생략됐고 키로 받아야 한다.
        assert!(ops[0].get("base64").is_none(), "키 있는 op 은 생략된다");
        assert_eq!(ops[0]["imageBytesOmitted"].as_bool(), Some(true));
        assert!(ops[0].get("sourceImageKey").is_some());

        // 키가 없는 합성 op — 되찾을 길이 없으므로 base64 를 유지한다.
        assert!(
            ops[1].get("base64").is_some(),
            "키 없는 op 의 바이트를 빼면 소비자가 그 그림을 되찾을 방법이 없다"
        );
        assert!(
            ops[1].get("imageBytesOmitted").is_none(),
            "생략하지 않은 op 에 생략 표식을 달면 소비자가 헛되게 키를 찾는다"
        );
        assert!(ops[1].get("sourceImageKey").is_none());
    }

    #[test]
    fn issue_3315_inline_mode_marks_no_op_as_omitted() {
        let json = mixed_tree().to_json();
        assert!(json.contains("\"imageBytes\":\"inline\""));
        assert!(!json.contains("\"imageBytesOmitted\""));
        for op in image_ops(&json) {
            assert!(op.get("base64").is_some());
        }
    }
}

fn write_arrow_heads(buf: &mut String, heads: &[crate::renderer::arrow::ArrowHead]) {
    if heads.is_empty() {
        return;
    }
    buf.push_str(",\"arrowHeads\":[");
    for (index, head) in heads.iter().enumerate() {
        if index > 0 {
            buf.push(',');
        }
        let _ = write!(buf, "{{\"filled\":{},\"commands\":", head.filled);
        write_path_commands(buf, &head.commands);
        buf.push('}');
    }
    buf.push(']');
}
