//! Renderer-local, bounded replay resources. Keys never outlive this process.

use crate::diagnostics::perf_counters;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::fmt::{self, Debug, Write};
use std::io::BufWriter;
use std::rc::Rc;
use std::sync::{Arc, Weak};

use super::culling::CullingIndex;
use super::diagnostics::ReplayDiagnostics;
use super::font_lookup::TextCandidateCache;
use super::glyph_replay::gradient_stop_byte_cost;
use super::replay_policy::ReplayPolicy;
use crate::paint::replay_order::ReplayPlanes;
use crate::paint::{
    validate_text_variant_scope, ColorPaintGraphNodeKind, ColorPaintGraphPayload, LayerNode,
    LayerNodeKind, PageLayerTree, PaintOp, ResolvedImagePayload, ResourceArena,
    TextVariantScopeError, LAYER_TREE_SCHEMA,
};
use crate::renderer::render_tree::{PageBackgroundImage, PageBackgroundNode};

mod bounded;
pub use bounded::NativeSkiaCacheUsage;
pub(super) use bounded::{BoundedCache, CacheKey};

const MAX_KEY_BYTES: usize = 8 * 1024 * 1024;
const MAX_RESOURCE_HASH_BYTES: usize = 256 * 1024 * 1024;
pub(super) const DEFAULT_CACHE_ENTRIES: usize = 64;
pub(super) const DEFAULT_CACHE_BYTES: usize = 32 * 1024 * 1024;

/// Native cache diagnostics are observational and do not change replay policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSkiaCacheStats {
    pub pictures: NativeSkiaCacheUsage,
    pub glyphs: NativeSkiaCacheUsage,
    pub images: NativeSkiaCacheUsage,
}

/// Debug 글을 통째로 만들지 않고 고정 버퍼에 모아 BLAKE3에 넣는다. 파생 Debug는
/// 비공개 필드와 새 필드까지 적고, 출력 JSON과 달리 좌표를 반올림하지 않는다.
/// 저장하거나 다른 버전과 비교하는 형식은 아니다.
struct KeyWriter {
    hasher: BufWriter<blake3::Hasher>,
    remaining: usize,
}

impl Write for KeyWriter {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.remaining = self.remaining.checked_sub(value.len()).ok_or(fmt::Error)?;
        std::io::Write::write_all(&mut self.hasher, value.as_bytes()).map_err(|_| fmt::Error)
    }
}

pub(super) fn debug_key(value: &impl Debug) -> Option<CacheKey> {
    bounded_debug(value).map(|(key, _)| key)
}

pub(super) fn debug_size(value: &impl Debug) -> Option<usize> {
    bounded_debug(value).map(|(_, bytes)| bytes)
}

fn bounded_debug(value: &impl Debug) -> Option<(CacheKey, usize)> {
    let mut writer = KeyWriter {
        hasher: BufWriter::new(blake3::Hasher::new()),
        remaining: MAX_KEY_BYTES,
    };
    let written = write!(&mut writer, "{value:?}");
    let bytes = MAX_KEY_BYTES - writer.remaining;
    perf_counters::record_skia_key_text(bytes);
    written.ok()?;
    let hasher = writer.hasher.into_inner().ok()?;
    Some((*hasher.finalize().as_bytes(), bytes))
}

/// 노드의 Debug 글에서 그림 바이트만 빈 목록으로 적고 따로 모은다. 나머지는 파생 Debug와
/// 같은 글이다. 새 필드는 그 글에 저절로 들어가고, 여기서 풀어 쓴 구조에 생기면 컴파일
/// 오류가 난다. 적을 때마다 바이트를 모으므로 한 노드는 한 번만 적는다.
#[derive(Default)]
struct NodePictures<'a>(RefCell<Vec<&'a [u8]>>);

impl<'a> NodePictures<'a> {
    fn collect(&self, bytes: &'a [u8]) -> Vec<u8> {
        self.0.borrow_mut().push(bytes);
        Vec::new()
    }

    fn write_node(&self, node: &'a LayerNode, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let LayerNode {
            bounds,
            source_node_id,
            layer,
            kind,
        } = node;
        f.debug_struct("LayerNode")
            .field("bounds", bounds)
            .field("source_node_id", source_node_id)
            .field("layer", layer)
            .field("kind", &fmt::from_fn(|f| self.write_kind(kind, f)))
            .finish()
    }

    fn write_kind(&self, kind: &'a LayerNodeKind, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let node = |node: &'a LayerNode| fmt::from_fn(move |f| self.write_node(node, f));
        match kind {
            LayerNodeKind::ClipPath { paths, child } => f
                .debug_struct("ClipPath")
                .field("paths", paths)
                .field("child", &node(child))
                .finish(),
            LayerNodeKind::Group {
                children,
                cache_hint,
                group_kind,
            } => {
                let children =
                    fmt::from_fn(|f| f.debug_list().entries(children.iter().map(node)).finish());
                f.debug_struct("Group")
                    .field("children", &children)
                    .field("cache_hint", cache_hint)
                    .field("group_kind", group_kind)
                    .finish()
            }
            LayerNodeKind::ClipRect {
                clip,
                child,
                clip_kind,
            } => f
                .debug_struct("ClipRect")
                .field("clip", clip)
                .field("child", &node(child))
                .field("clip_kind", clip_kind)
                .finish(),
            LayerNodeKind::Leaf { ops } => {
                let op = |op: &'a PaintOp| fmt::from_fn(move |f| self.write_op(op, f));
                let ops = fmt::from_fn(|f| f.debug_list().entries(ops.iter().map(op)).finish());
                f.debug_struct("Leaf").field("ops", &ops).finish()
            }
        }
    }

    fn write_op(&self, op: &'a PaintOp, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match op {
            PaintOp::Image {
                bbox,
                image,
                resolved,
            } => {
                let data = image.data.as_deref().map(|data| self.collect(data));
                let resolved = resolved.as_ref().map(|resolved| ResolvedImagePayload {
                    data: self.collect(&resolved.data),
                    ..**resolved
                });
                f.debug_struct("Image")
                    .field("bbox", bbox)
                    .field("image", &image.with_data(data))
                    .field("resolved", &resolved)
                    .finish()
            }
            PaintOp::PageBackground { bbox, background } => {
                let image = background.image.as_ref().map(|image| PageBackgroundImage {
                    data: self.collect(&image.data),
                    ..*image
                });
                let background = PageBackgroundNode {
                    gradient: background.gradient.clone(),
                    image,
                    ..**background
                };
                f.debug_struct("PageBackground")
                    .field("bbox", bbox)
                    .field("background", &background)
                    .finish()
            }
            op => Debug::fmt(op, f),
        }
    }
}

/// 빈 목록 `[]`에 바이트를 `[137, 80]`처럼 모두 적을 때 늘어나는 글자 수.
fn listed_bytes(bytes: &[u8]) -> usize {
    let digits = |byte: &u8| 1 + usize::from(*byte >= 10) + usize::from(*byte >= 100);
    bytes.iter().map(digits).sum::<usize>() + ", ".len() * bytes.len().saturating_sub(1)
}

#[derive(Clone, Copy)]
struct ContentIdentity {
    digest: CacheKey,
    debug_bytes: usize,
}

impl ContentIdentity {
    fn new(value: &impl Debug) -> Option<Self> {
        perf_counters::record_skia_content_digest();
        bounded_debug(value).map(|(digest, debug_bytes)| Self {
            digest,
            debug_bytes,
        })
    }

    /// 그림은 원본 바이트를 그대로 섞는다. 글 길이 상한은 바이트를 모두 적은 길이로 잰다.
    fn of_node(node: &LayerNode) -> Option<Self> {
        let pictures = NodePictures::default();
        let mut text = Self::new(&fmt::from_fn(|f| pictures.write_node(node, f)))?;
        let pictures = pictures.0.into_inner();
        // 바이트마다 한 글자 이상 적으므로 바이트 수만으로 상한을 넘으면 글자를 세지 않는다.
        if pictures.iter().map(|bytes| bytes.len()).sum::<usize>() > MAX_KEY_BYTES {
            return None;
        }
        text.debug_bytes += pictures.iter().copied().map(listed_bytes).sum::<usize>();
        if text.debug_bytes > MAX_KEY_BYTES {
            return None;
        }
        let mut hasher = blake3::Hasher::new();
        hasher.update(&text.digest);
        for bytes in pictures {
            hasher.update(&(bytes.len() as u64).to_le_bytes());
            hasher.update(bytes);
        }
        text.digest = *hasher.finalize().as_bytes();
        Some(text)
    }

    fn with_properties(self, properties: &impl Debug, punctuation: usize) -> Option<CacheKey> {
        let (properties_digest, properties_bytes) = bounded_debug(properties)?;
        // Preserve the former Debug tuple's exact admission limit.
        if self.debug_bytes + properties_bytes + punctuation > MAX_KEY_BYTES {
            return None;
        }
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.digest);
        hasher.update(&properties_digest);
        Some(*hasher.finalize().as_bytes())
    }
}

// These pointers identify nodes *inside* one immutable tree. They are never
// dereferenced or used as keys for retained pictures or prepared glyphs.
type Identities<T> = RefCell<HashMap<*const T, Option<ContentIdentity>>>;

#[derive(Default)]
pub(super) struct ReplayKeys {
    groups: Identities<LayerNode>,
    glyphs: Identities<PaintOp>,
}

impl ReplayKeys {
    fn identity<T>(
        map: &Identities<T>,
        value: &T,
        read: impl FnOnce(&T) -> Option<ContentIdentity>,
    ) -> Option<ContentIdentity> {
        const MAX_IDENTITIES: usize = 4096;
        let mut map = map.borrow_mut();
        if let Some(identity) = map.get(&(value as *const T)) {
            return *identity;
        }
        let result = read(value);
        if map.len() < MAX_IDENTITIES {
            map.insert(value, result);
        }
        result
    }

    pub(super) fn key(&self, node: &LayerNode, properties: &impl Debug) -> Option<CacheKey> {
        // The properties tuple already includes both parentheses.
        Self::identity(&self.groups, node, ContentIdentity::of_node)?
            .with_properties(properties, ", ".len())
    }

    pub(super) fn glyph(&self, op: &PaintOp, seed: CacheKey) -> Option<CacheKey> {
        Self::identity(&self.glyphs, op, ContentIdentity::new)?.with_properties(&seed, "(, )".len())
    }
}

pub(super) fn byte_key(kind: &[u8], bytes: &[u8], parameters: &impl Debug) -> Option<CacheKey> {
    if bytes.len() > MAX_RESOURCE_HASH_BYTES {
        return None;
    }
    let parameters = debug_key(parameters)?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(&(kind.len() as u64).to_le_bytes());
    hasher.update(kind);
    hasher.update(&parameters);
    hasher.update(bytes);
    Some(*hasher.finalize().as_bytes())
}

pub(super) fn inline_resource_estimate(node: &LayerNode, scale: f32) -> usize {
    let mut pending = vec![node];
    let mut bytes = 0usize;
    while let Some(node) = pending.pop() {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => pending.extend(children),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                pending.push(child)
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    let payload = match op {
                        PaintOp::GlyphOutline { bbox, outline, .. } => {
                            if let Some(graph) = outline
                                .color_layers
                                .as_ref()
                                .and_then(|payload| payload.paint_graph.as_ref())
                            {
                                let Some(total) = gradient_graph_byte_cost(graph)
                                    .and_then(|cost| bytes.checked_add(cost))
                                else {
                                    return usize::MAX;
                                };
                                bytes = total;
                            }
                            if let Some(svg) = &outline.svg_glyph {
                                let viewport = svg.font_em_box.unwrap_or(*bbox);
                                let width = (viewport.width * f64::from(scale)).ceil();
                                let height = (viewport.height * f64::from(scale)).ceil();
                                let raster = (width * height * 4.0) as usize;
                                // A font em-box can exceed the page. A Picture
                                // retains its prepared raster even if the glyph
                                // cache rejects that same oversized object.
                                bytes = bytes.saturating_add(raster);
                            }
                            None
                        }
                        PaintOp::Image {
                            bbox,
                            image,
                            resolved,
                        } => resolved
                            .as_ref()
                            .map(|resolved| resolved.data.as_slice())
                            .or(image.data.as_deref())
                            .map(|data| (*bbox, data)),
                        PaintOp::PageBackground { bbox, background } => background
                            .image
                            .as_ref()
                            .map(|image| (*bbox, image.data.as_slice())),
                        PaintOp::RawSvg { bbox, raw } => Some((*bbox, raw.svg.as_bytes())),
                        _ => None,
                    };
                    if let Some((bbox, data)) = payload {
                        let raster = (bbox.width * bbox.height * f64::from(scale).powi(2) * 4.0)
                            .abs() as usize;
                        bytes = bytes.saturating_add(if matches!(op, PaintOp::RawSvg { .. }) {
                            data.len().saturating_add(raster)
                        } else {
                            decoded_resource_cost(data, raster)
                        });
                    }
                }
            }
        }
    }
    bytes
}

// A Picture retains every shader constructed by expanded replay. Shared DAG
// nodes therefore cost once per visit, not once per stored graph node.
fn gradient_graph_byte_cost(graph: &ColorPaintGraphPayload) -> Option<usize> {
    if !graph.has_colrv1_supported_graph_contract() {
        return None;
    }
    let mut pending = vec![graph.root_node_id];
    let mut visits = 0usize;
    let mut bytes = 0usize;
    while let Some(id) = pending.pop() {
        visits += 1;
        if visits > 4096 {
            return None;
        }
        let node = graph.nodes.iter().find(|node| node.node_id == id)?;
        let stop_count = match node.kind {
            ColorPaintGraphNodeKind::Transform => {
                pending.push(node.transform.as_ref()?.child_node_id);
                continue;
            }
            ColorPaintGraphNodeKind::Clip => {
                pending.push(node.clip.as_ref()?.child_node_id);
                continue;
            }
            ColorPaintGraphNodeKind::Composite => {
                let composite = node.composite.as_ref()?;
                pending.push(composite.source_node_id);
                pending.push(composite.backdrop_node_id);
                continue;
            }
            ColorPaintGraphNodeKind::SolidPath => continue,
            ColorPaintGraphNodeKind::LinearGradientPath => {
                node.linear_gradient_path.as_ref()?.gradient.stops.len()
            }
            ColorPaintGraphNodeKind::RadialGradientPath => {
                node.radial_gradient_path.as_ref()?.gradient.stops.len()
            }
            ColorPaintGraphNodeKind::SweepGradientPath => {
                node.sweep_gradient_path.as_ref()?.gradient.stops.len()
            }
        };
        bytes = bytes.checked_add(gradient_stop_byte_cost(stop_count)?)?;
    }
    Some(bytes)
}

fn decoded_resource_cost(bytes: &[u8], svg_estimate: usize) -> usize {
    let raster_bytes = if crate::renderer::svg_fragment::is_svg_prefix(bytes) {
        svg_estimate
    } else {
        skia_safe::Image::from_encoded(skia_safe::Data::new_copy(bytes)).map_or(0, |image| {
            (image.width().max(0) as usize)
                .saturating_mul(image.height().max(0) as usize)
                .saturating_mul(4)
        })
    };
    bytes.len().saturating_add(raster_bytes)
}

pub(super) type CheckedReplayPreparation = Result<ReplayPreparation, TextVariantScopeError>;

struct ReplayIndex {
    planes: ReplayPlanes,
    culling: CullingIndex,
    replay_keys: ReplayKeys,
    viewport: bool,
    screen_tiles: bool,
}

/// At most the last shared page. A Weak prevents Arc::get_mut and is
/// disconnected by Arc::make_mut. It keeps neither nodes nor resources alive.
#[derive(Default)]
pub(super) struct SharedReplayIndex {
    owner: Weak<PageLayerTree>,
    index: Option<Rc<ReplayIndex>>,
}

impl SharedReplayIndex {
    pub(super) fn select(&mut self, page: &Arc<PageLayerTree>) {
        if !std::ptr::eq(self.owner.as_ptr(), Arc::as_ptr(page)) {
            self.owner = Arc::downgrade(page);
            self.index = None;
        }
    }

    fn prepare(
        &mut self,
        tree: &PageLayerTree,
        viewport: bool,
        screen_tiles: bool,
    ) -> Result<Rc<ReplayIndex>, TextVariantScopeError> {
        // Borrowed callers may supply a mutable tree or a temporary clone.
        // Require both a live owner and the exact allocation selected above.
        let shared = self
            .owner
            .upgrade()
            .is_some_and(|p| std::ptr::eq(p.as_ref(), tree));
        if shared {
            if let Some(index) = &self.index {
                // 그림 증명은 타일 표면에서만 쓰이므로 타일 색인은 일반 재생에도 같은 판정을 낸다.
                if index.viewport == viewport && (index.screen_tiles || !screen_tiles) {
                    return Ok(Rc::clone(index));
                }
            }
        }
        validate_text_variant_scope(tree)?;
        perf_counters::record_skia_replay_index();
        let index = Rc::new(ReplayIndex {
            planes: ReplayPlanes::for_tree(&tree.root),
            culling: CullingIndex::new(&tree.root, viewport, screen_tiles),
            replay_keys: ReplayKeys::default(),
            viewport,
            screen_tiles,
        });
        if shared {
            self.index = Some(Rc::clone(&index));
        }
        Ok(index)
    }
}

/// Per-request state shared only by the tile misses of this replay.
pub(super) struct ReplayPreparation {
    index: Rc<ReplayIndex>,
    text_candidates: TextCandidateCache,
    resources: Option<(CacheKey, usize)>,
    hft_outlines: super::legacy_font_outline::HftPageOutlines,
    decoded_image_cost: OnceCell<usize>,
}

impl ReplayPreparation {
    pub(super) fn planes(&self) -> ReplayPlanes {
        self.index.planes
    }

    pub(super) fn new(
        tree: &PageLayerTree,
        viewport_culling: bool,
        screen_tile_culling: bool,
        shared: &RefCell<SharedReplayIndex>,
    ) -> Result<Self, TextVariantScopeError> {
        Ok(Self {
            index: shared
                .borrow_mut()
                .prepare(tree, viewport_culling, screen_tile_culling)?,
            text_candidates: TextCandidateCache::default(),
            resources: resource_identity(&tree.resources),
            hft_outlines: Default::default(),
            decoded_image_cost: OnceCell::new(),
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct ReplayCacheContext<'a> {
    pub culling: &'a CullingIndex,
    pub text_candidates: &'a TextCandidateCache,
    pub replay_keys: &'a ReplayKeys,
    pub seed: Option<CacheKey>,
    pub page_bounds: skia_safe::Rect,
    pub page_extent: (f64, f64),
    encoded_resource_cost: usize,
    pub policy: ReplayPolicy,
    pub raster_target: bool,
    pub geometric_text: bool,
    pub device_clip: bool,
    pub screen_tile_culling: bool,
    pub bitmap_paper_grid: Option<crate::renderer::bitmap_raster::PrintPaperGrid>,
    pub diagnostics: &'a RefCell<ReplayDiagnostics>,
    pub pdf_headings: Option<&'a crate::renderer::pdf::PdfHeadingTags>,
    pub hft_outlines: &'a super::legacy_font_outline::HftPageOutlines,
    decoded_image_cost: &'a OnceCell<usize>,
}

impl<'a> ReplayCacheContext<'a> {
    pub fn new(
        tree: &PageLayerTree,
        scale: f32,
        strict: bool,
        raster_target: bool,
        diagnostics: &'a RefCell<ReplayDiagnostics>,
        preparation: &'a ReplayPreparation,
    ) -> Self {
        // Native Print는 인쇄 세대와 무관하게 원본 glyph의 소수 원점·윤곽을
        // 재생한다. 이전 세대의 draw_str 장치 격자는 같은 Print 좌표에서도
        // 획을 옮긴다(#9075). 공유 layer의 세대별 Canvas 정책은 그대로 두고,
        // Screen·벡터 출력에는 이 Native raster 정책을 적용하지 않는다.
        let geometric_text = raster_target && tree.profile == crate::paint::RenderProfile::Print;
        let resources = preparation.resources;
        let seed = resources.as_ref().and_then(|(digest, _)| {
            debug_key(&(
                "native-skia-replay-v2",
                LAYER_TREE_SCHEMA,
                tree.profile,
                &tree.output_options,
                tree.page_width,
                tree.page_height,
                scale,
                strict,
                (raster_target, geometric_text),
                tree.preserves_raster_text_geometry(),
                tree.uses_raster_clip_coverage(),
                digest,
            ))
        });
        Self {
            culling: &preparation.index.culling,
            text_candidates: &preparation.text_candidates,
            replay_keys: &preparation.index.replay_keys,
            seed,
            page_bounds: skia_safe::Rect::from_wh(tree.page_width as f32, tree.page_height as f32),
            page_extent: (tree.page_width, tree.page_height),
            encoded_resource_cost: resources
                .map_or(usize::MAX, |(_, bytes)| bytes)
                .saturating_add(svg_resource_cost(tree, scale)),
            policy: ReplayPolicy::new(tree.profile),
            raster_target,
            geometric_text,
            device_clip: tree.uses_raster_clip_coverage(),
            screen_tile_culling: false,
            bitmap_paper_grid: None,
            diagnostics,
            pdf_headings: None,
            hft_outlines: &preparation.hft_outlines,
            decoded_image_cost: &preparation.decoded_image_cost,
        }
    }

    pub fn with_hint(mut self, hint: crate::paint::CacheHint) -> Self {
        self.policy = self.policy.with_hint(hint);
        self
    }

    pub fn retained_resource_estimate(&self, resources: &ResourceArena) -> usize {
        // Inspect encoded images once, when a recorded picture can be retained.
        let decoded_bytes = self
            .decoded_image_cost
            .get_or_init(|| decoded_image_bytes(resources));
        self.encoded_resource_cost.saturating_add(*decoded_bytes)
    }
}

fn decoded_image_bytes(resources: &ResourceArena) -> usize {
    resources
        .image_resources()
        .map(|(_, bytes)| decoded_resource_cost(bytes, 0).saturating_sub(bytes.len()))
        .fold(0, usize::saturating_add)
}

fn svg_resource_cost(tree: &PageLayerTree, scale: f32) -> usize {
    let pixels = tree.page_width * tree.page_height * f64::from(scale).powi(2);
    // Include a decoded viewport per SVG resource as well as its source bytes.
    (pixels * 4.0 * tree.resources.svg_count() as f64) as usize
}

/// Picture::approximate_bytes_used does not charge referenced images.
pub(super) fn picture_resource_bytes(tree: &PageLayerTree, scale: f32) -> usize {
    // SVG images rasterize at least at page scale, even when zoomed out.
    let scale = scale.max(1.0);
    let Some((_, encoded)) = resource_identity(&tree.resources) else {
        return usize::MAX;
    };
    encoded
        .saturating_add(svg_resource_cost(tree, scale))
        .saturating_add(decoded_image_bytes(&tree.resources))
        .saturating_add(inline_resource_estimate(&tree.root, scale))
}

fn resource_identity(resources: &ResourceArena) -> Option<(CacheKey, usize)> {
    resources.native_skia_identity_or_init(compute_resource_identity)
}

fn compute_resource_identity(resources: &ResourceArena) -> Option<(CacheKey, usize)> {
    let metadata = debug_key(&(resources.source_image_epoch(), resources.font_resources()))?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(&metadata);
    let mut hashed_bytes = 0usize;
    let mut retained_bytes = 0usize;
    let mut mix = |kind: u8, id: usize, bytes: &[u8]| -> Option<()> {
        hashed_bytes = hashed_bytes.checked_add(bytes.len())?;
        if hashed_bytes > MAX_RESOURCE_HASH_BYTES {
            return None;
        }
        hasher.update(&[kind]);
        hasher.update(&(id as u64).to_le_bytes());
        hasher.update(&(bytes.len() as u64).to_le_bytes());
        hasher.update(bytes);
        Some(())
    };
    for (id, bytes) in resources.image_resources() {
        mix(0, id.0, bytes)?;
        retained_bytes = retained_bytes.saturating_add(bytes.len());
    }
    for (id, fragment) in resources.svg_resources() {
        mix(1, id.0, fragment.as_bytes())?;
        retained_bytes = retained_bytes.saturating_add(fragment.len());
    }
    for (id, bytes) in resources.font_blob_resources() {
        mix(2, id.0, bytes)?;
        retained_bytes = retained_bytes.saturating_add(bytes.len());
    }
    Some((*hasher.finalize().as_bytes(), retained_bytes))
}
