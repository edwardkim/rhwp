//! 쪽별 렌더 입력의 논리적 크기. Native 스냅샷 제한과 캐시 비용을 같은 단위로 센다.
//! 공유한 원본은 참조마다 센다. 할당기 오버헤드, 캐시 밖 원본, 보조 조판 데이터와
//! 디코드 결과를 포함하는 프로세스 메모리 상한은 아니다.

use serde::{Deserialize, Serialize};
use std::mem::{size_of, size_of_val};

use super::{LayerNode, LayerNodeKind, PageLayerTree, PaintOp};
use crate::renderer::render_tree::{PageRenderTree, RenderNode, RenderNodeType, TextRunNode};

pub const MAX_SNAPSHOT_NODES: usize = 65_536;
pub const MAX_SNAPSHOT_OPERATIONS: usize = 262_144;
pub const MAX_SNAPSHOT_RESOURCES: usize = 8_192;
pub const MAX_SNAPSHOT_PAYLOAD_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_SNAPSHOT_DEPTH: usize = 256;

/// Admission limits for one page. Callers may lower, but cannot raise, the
/// public hard ceilings. A zero limit rejects any input in that category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeRenderSnapshotLimits {
    pub max_nodes: usize,
    pub max_operations: usize,
    pub max_resources: usize,
    pub max_payload_bytes: usize,
    pub max_depth: usize,
}

impl Default for NativeRenderSnapshotLimits {
    fn default() -> Self {
        Self {
            max_nodes: MAX_SNAPSHOT_NODES,
            max_operations: MAX_SNAPSHOT_OPERATIONS,
            max_resources: MAX_SNAPSHOT_RESOURCES,
            max_payload_bytes: MAX_SNAPSHOT_PAYLOAD_BYTES,
            max_depth: MAX_SNAPSHOT_DEPTH,
        }
    }
}

/// Logical input accounting, not process memory or VRAM. Shared payloads are
/// conservatively charged at each retained reference. Allocator capacity,
/// auxiliary layout/style metadata, decoded resources and renderer caches are
/// outside this estimate and require separate host budgets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeRenderSnapshotUsage {
    pub nodes: usize,
    pub operations: usize,
    pub resources: usize,
    pub explicit_font_bytes: usize,
    pub resource_payload_bytes: usize,
    pub text_bytes: usize,
    pub geometry_bytes: usize,
    pub structural_bytes: usize,
    pub estimated_bytes: usize,
}

struct Accounting {
    limits: NativeRenderSnapshotLimits,
    usage: NativeRenderSnapshotUsage,
}

impl Accounting {
    fn pending(&self, current: usize, additional: usize) -> Result<(), &'static str> {
        self.usage
            .nodes
            .checked_add(current)
            .and_then(|value| value.checked_add(additional))
            .filter(|value| *value <= self.limits.max_nodes)
            .ok_or("render snapshot pending layer count exceeds its limit")?;
        Ok(())
    }

    fn add(&mut self, bytes: usize) -> Result<(), &'static str> {
        self.usage.estimated_bytes = self
            .usage
            .estimated_bytes
            .checked_add(bytes)
            .filter(|value| *value <= self.limits.max_payload_bytes)
            .ok_or("render snapshot input payload exceeds its byte limit")?;
        Ok(())
    }

    fn resource(&mut self, bytes: usize) -> Result<(), &'static str> {
        self.usage.resources = self
            .usage
            .resources
            .checked_add(1)
            .filter(|value| *value <= self.limits.max_resources)
            .ok_or("render snapshot resource count exceeds its limit")?;
        self.add(bytes)?;
        self.usage.resource_payload_bytes += bytes;
        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<(), &'static str> {
        self.add(text.len())?;
        self.usage.text_bytes += text.len();
        Ok(())
    }

    fn array<T>(&mut self, values: &[T]) -> Result<(), &'static str> {
        let bytes = values
            .len()
            .checked_mul(size_of::<T>())
            .ok_or("render snapshot array byte count overflow")?;
        self.add(bytes)?;
        self.usage.geometry_bytes += bytes;
        Ok(())
    }

    fn text_run(&mut self, run: &TextRunNode) -> Result<(), &'static str> {
        self.text(&run.text)?;
        self.text(&run.style.font_family)?;
        if let Some(display) = &run.display_text {
            self.text(display)?;
        }
        if let Some(positions) = &run.layout_positions {
            self.array(positions)?;
        }
        self.array(&run.style.tab_stops)?;
        self.array(&run.style.tab_leaders)?;
        self.array(&run.style.inline_tabs)
    }

    fn operation(&mut self, operation: &PaintOp) -> Result<(), &'static str> {
        match operation {
            PaintOp::Image {
                image, resolved, ..
            } => {
                if let Some(bytes) = &image.data {
                    self.resource(bytes.len())?;
                }
                if let Some(resolved) = resolved {
                    self.resource(resolved.data.len())?;
                }
            }
            PaintOp::RawSvg { raw, .. } => {
                self.resource(raw.svg.len())?;
                if let Some(source) = &raw.emf_source {
                    self.resource(source.data.len())?;
                }
            }
            PaintOp::PageBackground { background, .. } => {
                if let Some(image) = &background.image {
                    self.resource(image.data.len())?;
                }
                if let Some(gradient) = &background.gradient {
                    self.array(&gradient.colors)?;
                    self.array(&gradient.positions)?;
                }
            }
            PaintOp::TextRun { run, .. }
            | PaintOp::CharOverlap { run, .. }
            | PaintOp::TextControlMark { run, .. }
            | PaintOp::TabLeader { run, .. }
            | PaintOp::TextDecoration { run, .. } => self.text_run(run)?,
            PaintOp::GlyphRun { run, .. } => {
                self.array(&run.glyph_ids)?;
                self.array(&run.positions)?;
                self.array(&run.clusters)?;
                if let Some(advances) = &run.advances {
                    self.array(advances)?;
                }
                if let Some(transforms) = &run.glyph_transforms {
                    self.array(transforms)?;
                }
            }
            PaintOp::GlyphOutline { outline, .. } => {
                self.array(&outline.paths)?;
                for path in &outline.paths {
                    self.array(&path.commands)?;
                }
                if let Some(color) = &outline.color_layers {
                    self.array(&color.layers)?;
                    for layer in &color.layers {
                        if let Some(commands) = &layer.commands {
                            self.array(commands)?;
                        }
                    }
                    if let Some(graph) = &color.paint_graph {
                        self.array(&graph.nodes)?;
                        for node in &graph.nodes {
                            if let Some(path) = &node.solid_path {
                                self.array(&path.commands)?;
                            }
                            if let Some(path) = &node.linear_gradient_path {
                                self.array(&path.commands)?;
                                self.array(&path.gradient.stops)?;
                            }
                            if let Some(path) = &node.radial_gradient_path {
                                self.array(&path.commands)?;
                                self.array(&path.gradient.stops)?;
                            }
                            if let Some(path) = &node.sweep_gradient_path {
                                self.array(&path.commands)?;
                                self.array(&path.gradient.stops)?;
                            }
                            if let Some(clip) = &node.clip {
                                self.array(&clip.clip_commands)?;
                            }
                        }
                    }
                }
            }
            PaintOp::Path { path, .. } => {
                self.array(&path.commands)?;
                if let Some(gradient) = &path.gradient {
                    self.array(&gradient.colors)?;
                    self.array(&gradient.positions)?;
                }
            }
            PaintOp::Rectangle { rect, .. } => {
                if let Some(gradient) = &rect.gradient {
                    self.array(&gradient.colors)?;
                    self.array(&gradient.positions)?;
                }
            }
            PaintOp::Ellipse { ellipse, .. } => {
                if let Some(gradient) = &ellipse.gradient {
                    self.array(&gradient.colors)?;
                    self.array(&gradient.positions)?;
                }
            }
            PaintOp::Equation { equation, .. } => {
                self.resource(equation.svg_content.len())?;
                self.text(&equation.script)?;
            }
            PaintOp::ControlLabel { label, .. } => self.text(label)?,
            PaintOp::FootnoteMarker { marker, .. } => {
                self.text(&marker.text)?;
                self.text(&marker.font_family)?;
            }
            PaintOp::FormObject { form, .. } => {
                self.text(&form.caption)?;
                self.text(&form.text)?;
                if let Some(display) = &form.display_text {
                    self.text(display)?;
                }
            }
            PaintOp::Placeholder { placeholder, .. } => self.text(&placeholder.label)?,
            PaintOp::Line { .. } => {}
        }
        Ok(())
    }
}

// 스냅샷은 외부에 공개한 논리 입력 단위를 유지한다. 캐시만 Box 본체와
// 노드·명령 벡터의 여유분을 추가로 세며 둘 다 한 번만 순회한다.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn account_inputs(
    tree: &PageLayerTree,
    fonts: &[Vec<u8>],
    limits: NativeRenderSnapshotLimits,
) -> Result<NativeRenderSnapshotUsage, &'static str> {
    account_layer(tree, fonts, limits, false)
}

fn account_layer(
    tree: &PageLayerTree,
    fonts: &[Vec<u8>],
    limits: NativeRenderSnapshotLimits,
    retained: bool,
) -> Result<NativeRenderSnapshotUsage, &'static str> {
    let mut account = Accounting {
        limits,
        usage: NativeRenderSnapshotUsage::default(),
    };
    for bytes in fonts {
        account.resource(bytes.len())?;
        account.usage.explicit_font_bytes += bytes.len();
    }
    for (_, bytes) in tree.resources.image_resources() {
        account.resource(bytes.len())?;
    }
    for (_, svg) in tree.resources.svg_resources() {
        account.resource(svg.len())?;
    }
    for (_, bytes) in tree.resources.font_blob_resources() {
        account.resource(bytes.len())?;
    }
    account.array(&tree.text_sources.entries)?;
    for source in &tree.text_sources.entries {
        account.text(&source.text)?;
        if let Some(key) = &source.stable_source_key {
            account.text(key)?;
        }
        account.array(&source.annotations)?;
    }

    // The pending stack is bounded before children are pushed. No recursion or
    // host callback is used, and the shared IR itself is never cloned here.
    let mut pending = vec![(&tree.root, 1usize)];
    while let Some((node, depth)) = pending.pop() {
        if depth > limits.max_depth {
            return Err("render snapshot layer depth exceeds its limit");
        }
        account.usage.nodes = account
            .usage
            .nodes
            .checked_add(1)
            .filter(|value| *value <= limits.max_nodes)
            .ok_or("render snapshot layer count exceeds its limit")?;
        account.add(size_of::<LayerNode>())?;
        account.usage.structural_bytes += size_of::<LayerNode>();
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                account.pending(pending.len(), children.len())?;
                if retained {
                    account.add((children.capacity() - children.len()) * size_of::<LayerNode>())?;
                }
                pending.extend(children.iter().rev().map(|child| (child, depth + 1)));
            }
            LayerNodeKind::ClipRect { child, .. } => {
                account.pending(pending.len(), 1)?;
                pending.push((child, depth + 1));
            }
            LayerNodeKind::ClipPath { paths, child } => {
                account.array(paths)?;
                for path in paths {
                    account.array(&path.commands)?;
                }
                account.pending(pending.len(), 1)?;
                pending.push((child, depth + 1));
            }
            LayerNodeKind::Leaf { ops } => {
                account.usage.operations = account
                    .usage
                    .operations
                    .checked_add(ops.len())
                    .filter(|value| *value <= limits.max_operations)
                    .ok_or("render snapshot operation count exceeds its limit")?;
                let bytes = ops
                    .len()
                    .checked_mul(size_of::<PaintOp>())
                    .ok_or("render snapshot operation byte count overflow")?;
                account.add(bytes)?;
                account.usage.structural_bytes += bytes;
                if retained {
                    account.add((ops.capacity() - ops.len()) * size_of::<PaintOp>())?;
                }
                for operation in ops {
                    if retained {
                        account.add(boxed_bytes(operation))?;
                    }
                    account.operation(operation)?;
                }
            }
        }
    }
    Ok(account.usage)
}

fn boxed_bytes(operation: &PaintOp) -> usize {
    match operation {
        PaintOp::PageBackground { background, .. } => size_of_val(background.as_ref()),
        PaintOp::TextRun { run, source, .. }
        | PaintOp::CharOverlap { run, source, .. }
        | PaintOp::TextControlMark { run, source, .. }
        | PaintOp::TabLeader { run, source, .. }
        | PaintOp::TextDecoration { run, source, .. } => size_of_val(run.as_ref())
            .saturating_add(
                source
                    .as_ref()
                    .and_then(|s| s.stable_source_key.as_ref())
                    .map_or(0, String::len),
            )
            .saturating_add(
                run.cell_context
                    .as_ref()
                    .map_or(0, |cell| size_of_val(cell.path.as_slice())),
            ),
        PaintOp::GlyphRun { run, .. } => size_of_val(run.as_ref()),
        PaintOp::GlyphOutline { outline, .. } => size_of_val(outline.as_ref()),
        PaintOp::FootnoteMarker { marker, .. } => size_of_val(marker.as_ref()),
        PaintOp::Line { line, .. } => size_of_val(line.as_ref()),
        PaintOp::Rectangle { rect, .. } => size_of_val(rect.as_ref()),
        PaintOp::Ellipse { ellipse, .. } => size_of_val(ellipse.as_ref()),
        PaintOp::Path { path, .. } => size_of_val(path.as_ref()),
        PaintOp::Image {
            image, resolved, ..
        } => size_of_val(image.as_ref()).saturating_add(resolved.as_deref().map_or(0, size_of_val)),
        PaintOp::Equation { equation, .. } => size_of_val(equation.as_ref()),
        PaintOp::FormObject { form, .. } => size_of_val(form.as_ref()),
        PaintOp::Placeholder { placeholder, .. } => size_of_val(placeholder.as_ref()),
        PaintOp::RawSvg { raw, .. } => size_of_val(raw.as_ref()).saturating_add(
            raw.print_emf_source
                .as_ref()
                .map_or(0, |source| source.data.len()),
        ),
        PaintOp::ControlLabel { .. } => 0,
    }
}

/// 초과 또는 계수 실패는 캐시 등록만 막는다. 호출자에게는 완성한 트리를 그대로 준다.
pub(crate) fn layer_bytes(tree: &PageLayerTree) -> usize {
    account_layer(tree, &[], NativeRenderSnapshotLimits::default(), true)
        .map(|usage| {
            usage
                .estimated_bytes
                .saturating_add(size_of::<PageLayerTree>() - size_of::<LayerNode>())
        })
        .unwrap_or(usize::MAX)
}

pub(crate) fn page_bytes(tree: &PageRenderTree) -> usize {
    descendants_bytes(&tree.root).saturating_add(size_of::<PageRenderTree>())
}

/// root 자체의 고정 크기는 부모의 children에서 이미 셌다. 본문 전체와 #3137 한 줄
/// 교체가 같은 계산을 쓰도록 root가 소유한 가변 데이터와 모든 자식만 더한다.
pub(crate) fn descendants_bytes(root: &RenderNode) -> usize {
    let mut account = Accounting {
        limits: NativeRenderSnapshotLimits::default(),
        usage: NativeRenderSnapshotUsage::default(),
    };
    let mut pending = vec![std::slice::from_ref(root)];
    while let Some(nodes) = pending.pop() {
        for node in nodes {
            if account.render_node(node).is_err() {
                return usize::MAX;
            }
            if !node.children.is_empty() {
                pending.push(&node.children);
            }
        }
    }
    account.usage.estimated_bytes
}

impl Accounting {
    fn render_node(&mut self, node: &RenderNode) -> Result<(), &'static str> {
        use RenderNodeType::*;

        self.add(node.children.capacity() * size_of::<RenderNode>())?;
        if let Some(paths) = &node.paint_clip {
            self.array(paths)?;
            for path in paths {
                self.array(&path.commands)?;
            }
        }
        let gradient = match &node.node_type {
            PageBackground(background) => {
                if let Some(image) = &background.image {
                    self.add(image.data.capacity())?;
                }
                background.gradient.as_deref()
            }
            Rectangle(rect) => rect.gradient.as_deref(),
            Ellipse(ellipse) => ellipse.gradient.as_deref(),
            Path(path) => {
                self.array(&path.commands)?;
                path.gradient.as_deref()
            }
            TextRun(run) => {
                if let Some(cell) = &run.cell_context {
                    self.array(&cell.path)?;
                }
                return self.text_run(run);
            }
            Image(image) => {
                if let Some(data) = &image.data {
                    self.add(data.capacity())?;
                }
                if let Some(path) = &image.external_path {
                    self.text(path)?;
                }
                None
            }
            RawSvg(raw) => {
                self.add(raw.svg.capacity())?;
                for source in [&raw.emf_source, &raw.print_emf_source]
                    .into_iter()
                    .flatten()
                {
                    self.add(source.data.len())?;
                }
                None
            }
            Equation(equation) => {
                self.text(&equation.script)?;
                self.text(&equation.svg_content)?;
                None
            }
            FootnoteMarker(marker) => {
                self.text(&marker.text)?;
                self.text(&marker.font_family)?;
                if let Some(run) = &marker.source_run {
                    self.add(size_of::<TextRunNode>())?;
                    self.text_run(run)?;
                }
                None
            }
            FormObject(form) => {
                self.text(&form.text)?;
                self.text(&form.caption)?;
                self.text(&form.name)?;
                if let Some(display) = &form.display_text {
                    self.text(display)?;
                }
                None
            }
            Placeholder(placeholder) => return self.text(&placeholder.label),
            Page(_)
            | MasterPage
            | Header
            | Footer
            | Body { .. }
            | Column(_)
            | FootnoteArea
            | TextLine(_)
            | Table(_)
            | TableCell(_)
            | Line(_)
            | Group(_)
            | TextBox => None,
        };
        if let Some(gradient) = gradient {
            self.add(size_of_val(gradient))?;
            self.array(&gradient.colors)?;
            self.array(&gradient.positions)?;
        }
        Ok(())
    }
}
