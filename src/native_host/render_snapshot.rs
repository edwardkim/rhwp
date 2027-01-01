//! Immutable page inputs that can outlive their native document session.
//!
//! This is an owned input contract, not a renderer, GPU context, or native handle.
//! The shared layer tree owns its image/SVG/embedded-font resources. Explicit
//! host font files are retained as immutable bytes, never reopened by replay.

use std::sync::Arc;

use super::fonts::NativeFontState;
use super::{NativeDocumentSession, NativeHostError};
use crate::paint::input_cost::account_inputs;
pub use crate::paint::input_cost::{
    NativeRenderSnapshotLimits, NativeRenderSnapshotUsage, MAX_SNAPSHOT_DEPTH, MAX_SNAPSHOT_NODES,
    MAX_SNAPSHOT_OPERATIONS, MAX_SNAPSHOT_PAYLOAD_BYTES, MAX_SNAPSHOT_RESOURCES,
};
use crate::paint::{PageLayerTree, RenderProfile};

pub(crate) fn profile_name(profile: RenderProfile) -> &'static str {
    match profile {
        RenderProfile::FastPreview => "fastPreview",
        RenderProfile::Screen => "screen",
        RenderProfile::Print => "print",
        RenderProfile::HighQuality => "highQuality",
    }
}

impl NativeRenderSnapshotLimits {
    pub(crate) fn validate(self) -> Result<(), NativeHostError> {
        if self.max_nodes > MAX_SNAPSHOT_NODES
            || self.max_operations > MAX_SNAPSHOT_OPERATIONS
            || self.max_resources > MAX_SNAPSHOT_RESOURCES
            || self.max_payload_bytes > MAX_SNAPSHOT_PAYLOAD_BYTES
            || self.max_depth > MAX_SNAPSHOT_DEPTH
        {
            return Err(NativeHostError::InvalidArgument(
                "render snapshot limits exceed the public ceilings".into(),
            ));
        }
        Ok(())
    }
}

/// A frozen, shared page tree plus the explicit font supply used by its session.
///
/// System fallback is intentionally not frozen or certified by this value.
/// Creating a renderer on another host may choose different system fonts for
/// characters not covered by the supplied programs. Document ID, view/device
/// generation and global retention quotas belong to the consuming host.
#[derive(Debug, Clone)]
pub struct NativeRenderSnapshot {
    tree: Arc<PageLayerTree>,
    revision: u64,
    page_generation: u64,
    font_generation: u64,
    page: u32,
    font_state: NativeFontState,
    font_data: Arc<[Vec<u8>]>,
    usage: NativeRenderSnapshotUsage,
}

// A renderer/context stays on its owner thread. Only these immutable inputs
// cross threads; this assertion fails if a future layer payload violates that.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<NativeRenderSnapshot>();
};

impl NativeRenderSnapshot {
    pub fn tree(&self) -> &Arc<PageLayerTree> {
        &self.tree
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Frozen screen content generation, scoped to a single document and page.
    /// Print can also depend on earlier pages. Publication and print reuse
    /// must continue to check the document revision.
    pub fn page_generation(&self) -> u64 {
        self.page_generation
    }

    pub fn font_generation(&self) -> u64 {
        self.font_generation
    }

    pub fn page(&self) -> u32 {
        self.page
    }

    pub fn profile(&self) -> RenderProfile {
        self.tree.profile
    }

    pub fn font_state(&self) -> &NativeFontState {
        &self.font_state
    }

    pub fn usage(&self) -> NativeRenderSnapshotUsage {
        self.usage
    }

    /// Construct on the render owner's thread. The existing byte-based loader
    /// borrows frozen inputs; no caller font path or RHWP_FONT_PATH is read.
    /// System FontMgr fallback remains available, as in NativeDocumentSession.
    #[cfg(feature = "native-skia")]
    pub fn create_renderer(
        &self,
    ) -> Result<crate::renderer::skia::SkiaLayerRenderer, NativeHostError> {
        Ok(crate::renderer::skia::SkiaLayerRenderer::new()
            .with_cache_limits(
                super::MAX_RENDER_CACHE_ENTRIES,
                super::MAX_RENDER_CACHE_BYTES,
            )
            .try_with_font_data(&self.font_data)?)
    }

    /// Number of retained explicit font files, also available without native-skia.
    pub fn explicit_font_count(&self) -> usize {
        self.font_data.len()
    }
}

impl NativeDocumentSession {
    pub fn render_snapshot(
        &self,
        page: u32,
        profile: RenderProfile,
    ) -> Result<NativeRenderSnapshot, NativeHostError> {
        self.render_snapshot_with_limits(page, profile, NativeRenderSnapshotLimits::default())
    }

    pub fn render_snapshot_with_limits(
        &self,
        page: u32,
        profile: RenderProfile,
        limits: NativeRenderSnapshotLimits,
    ) -> Result<NativeRenderSnapshot, NativeHostError> {
        self.snapshot_layer_tree(page, limits, |core| {
            core.build_page_layer_tree_shared_with_profile(page, profile)
        })
    }

    pub(super) fn snapshot_layer_tree(
        &self,
        page: u32,
        limits: NativeRenderSnapshotLimits,
        build: impl FnOnce(&crate::DocumentCore) -> Result<Arc<PageLayerTree>, crate::HwpError>,
    ) -> Result<NativeRenderSnapshot, NativeHostError> {
        limits.validate()?;
        self.check_page(page)?;
        let tree = build(&self.core)?;
        let usage = account_inputs(&tree, &self.font_data, limits)
            .map_err(|message| NativeHostError::LimitExceeded(message.into()))?;
        Ok(NativeRenderSnapshot {
            tree,
            revision: self.revision,
            page_generation: self.core.page_generation(page),
            font_generation: self.font_generation,
            page,
            font_state: self.fonts.clone(),
            font_data: Arc::clone(&self.font_data),
            usage,
        })
    }
}
