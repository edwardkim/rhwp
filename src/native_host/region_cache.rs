//! Bounded LRU CPU page snapshots per native session. This cache is optional;
//! misses and rejected retention never change the region pixel contract.

use serde::Serialize;
use std::collections::VecDeque;

use super::{NativeDocumentSession, NativeFrame, NativeHostError, MAX_FRAME_PIXELS};
use crate::renderer::layer_renderer::{LayerRenderResult, RasterRenderOptions};
use crate::renderer::raster_pixels::{RasterRegion, RasterRegionPixels};
use crate::renderer::skia::{
    PreparedSkiaPage, PreparedSkiaTile, SkiaPagePicture, SkiaRegionPlan, SkiaTileBounds,
    SkiaTilePlan,
};

pub const DEFAULT_REGION_CACHE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_REGION_CACHE_BYTES: usize = 64 * 1024 * 1024;
/// Bound metadata as well as pixel storage, including very small page rasters.
/// This is the full-page entry cap at the default byte budget; a raised budget
/// scales the cap proportionally up to [`MAX_REGION_CACHE_PAGE_ENTRIES`]
/// (#11205 — a fixed cap of 4 kept five-page revisits at zero hits even when
/// the byte budget held all five pages).
pub const MAX_REGION_CACHE_ENTRIES: usize = 4;
/// Ceiling of the budget-derived full-page entry cap. Keeps metadata bounded
/// for very small rasters while letting larger budgets retain more pages.
pub const MAX_REGION_CACHE_PAGE_ENTRIES: usize = 16;
pub const MAX_TILE_CACHE_ENTRIES: usize = 64;

/// Counters accumulate for the session lifetime, including across cache clears.
/// `replays` counts successful full-page rasterizations for region requests.
/// Hits count successful requests served by the matching retained snapshot;
/// `off_page_requests` counts successful clear-only requests on a cold key.
/// `entries` counts full-page snapshots; tile counters count individual tiles,
/// including successful tiles from a request that later fails. Tile hits and
/// misses count lookups. `retained_bytes` includes both kinds of N32 images.
/// Gauges exclude output buffers, renderer
/// resources, layout data and Skia intermediates. This is not an RSS estimate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeRegionCacheStats {
    pub entries: usize,
    pub retained_bytes: usize,
    pub hits: u64,
    pub misses: u64,
    pub replays: u64,
    pub evictions: u64,
    pub invalidations: u64,
    pub bypassed_oversized: u64,
    pub off_page_requests: u64,
    pub tile_entries: usize,
    pub tile_retained_bytes: usize,
    pub tile_hits: u64,
    pub tile_misses: u64,
    pub tile_replays: u64,
    /// Tree visits for tile misses. A picture can supply several completed tiles.
    pub tile_tree_replays: u64,
    /// Estimated storage in addition to the retained bitmap bytes.
    pub picture_retained_bytes: usize,
    pub picture_hits: u64,
    /// Includes speculative work discarded after cancellation. Only tiles
    /// accepted in request order increment tile_replays and enter the LRU.
    pub parallel_tile_pairs: u64,
    pub tile_evictions: u64,
    pub tile_bypassed_oversized: u64,
    /// Cause split of `evictions`/`tile_evictions` for the LRU paths that
    /// compare against a limit. Clears and invalidations stay in the totals only.
    pub evictions_entry_cap: u64,
    pub evictions_budget: u64,
    pub evictions_allocation_guard: u64,
    pub tile_evictions_entry_cap: u64,
    pub tile_evictions_budget: u64,
    pub tile_evictions_allocation_guard: u64,
}

/// Why an LRU entry left the cache. `Clear` covers whole-cache drops
/// (oversized bypass, invalidation, limit change) and page-generation discard.
#[derive(Clone, Copy)]
enum EvictionCause {
    EntryCap,
    Budget,
    AllocationGuard,
    Clear,
}

impl NativeRegionCacheStats {
    fn record_eviction(&mut self, entry: &RegionEntry, cause: EvictionCause) {
        let is_page = entry.page().is_some();
        let counter = if is_page {
            &mut self.evictions
        } else {
            &mut self.tile_evictions
        };
        *counter = counter.saturating_add(1);
        let cause_counter = match (is_page, cause) {
            (true, EvictionCause::EntryCap) => &mut self.evictions_entry_cap,
            (true, EvictionCause::Budget) => &mut self.evictions_budget,
            (true, EvictionCause::AllocationGuard) => &mut self.evictions_allocation_guard,
            (false, EvictionCause::EntryCap) => &mut self.tile_evictions_entry_cap,
            (false, EvictionCause::Budget) => &mut self.tile_evictions_budget,
            (false, EvictionCause::AllocationGuard) => &mut self.tile_evictions_allocation_guard,
            (_, EvictionCause::Clear) => return,
        };
        *cause_counter = cause_counter.saturating_add(1);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct RegionKey {
    page_generation: u64,
    font_generation: u64,
    page: u32,
    scale: u64,
}

impl RegionKey {
    fn same_page(self, other: Self) -> bool {
        Self {
            scale: other.scale,
            ..self
        } == other
    }

    fn new(session: &NativeDocumentSession, page: u32, scale: f64) -> Self {
        Self {
            page_generation: session.core.page_generation(page),
            font_generation: session.font_generation,
            page,
            scale: scale.to_bits(),
        }
    }
}

struct RegionEntry {
    key: RegionKey,
    raster: RegionRaster,
}

enum RegionRaster {
    Page(PreparedSkiaPage),
    Tile {
        origin: (i32, i32),
        tile: PreparedSkiaTile,
    },
}

impl RegionEntry {
    fn page(&self) -> Option<&PreparedSkiaPage> {
        match &self.raster {
            RegionRaster::Page(page) => Some(page),
            RegionRaster::Tile { .. } => None,
        }
    }

    fn retained_bytes(&self) -> usize {
        match &self.raster {
            RegionRaster::Page(page) => page.retained_bytes(),
            RegionRaster::Tile { tile, .. } => tile.retained_bytes(),
        }
    }
}

pub(super) struct NativeRegionCache {
    // Least recently used first. A successful read moves its entry to the back.
    entries: VecDeque<RegionEntry>,
    // At most the most recent screen picture. The pixel LRU has priority.
    picture: Option<(RegionKey, SkiaPagePicture)>,
    max_bytes: usize,
    stats: NativeRegionCacheStats,
}

impl Default for NativeRegionCache {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            picture: None,
            max_bytes: DEFAULT_REGION_CACHE_BYTES,
            stats: NativeRegionCacheStats::default(),
        }
    }
}

impl NativeRegionCache {
    fn read_page(
        &mut self,
        key: RegionKey,
        region: RasterRegion,
    ) -> Result<Option<RasterRegionPixels>, NativeHostError> {
        let find_page = |entry: &RegionEntry| entry.key == key && entry.page().is_some();
        if let Some(index) = self.entries.iter().position(find_page) {
            let plan = self.entries[index]
                .page()
                .expect("matching page")
                .plan_region(region)?;
            self.evict_for_allocation(plan.output_bytes() as u64);
            if let Some(index) = self.entries.iter().position(find_page) {
                let output = self.entries[index]
                    .page()
                    .expect("matching page")
                    .render_region(region)?;
                let entry = self.entries.remove(index).expect("matching cache entry");
                self.entries.push_back(entry);
                self.stats.hits = self.stats.hits.saturating_add(1);
                return Ok(Some(output));
            }
            // If the matching image was evicted, preserve the direct API's
            // clear-only allowance without retaining it alongside the output.
        }

        Ok(None)
    }

    fn evict(&mut self, index: usize, cause: EvictionCause) {
        if let Some(entry) = self.entries.remove(index) {
            self.stats.record_eviction(&entry, cause);
        }
    }

    fn evict_oldest(&mut self, cause: EvictionCause) {
        self.evict(0, cause);
    }

    fn evict_all(&mut self) {
        self.picture = None;
        while !self.entries.is_empty() {
            self.evict_oldest(EvictionCause::Clear);
        }
    }

    fn picture_bytes(&self) -> usize {
        self.picture
            .as_ref()
            .map_or(0, |(_, p)| p.estimated_bytes())
    }

    fn retained_bytes(&self) -> usize {
        self.entries.iter().map(RegionEntry::retained_bytes).sum()
    }

    /// Full-page entry cap derived from the byte budget: the default budget
    /// keeps the historical cap of [`MAX_REGION_CACHE_ENTRIES`], and larger
    /// budgets scale it by the same bytes-per-slot ratio, clamped to
    /// [`MAX_REGION_CACHE_PAGE_ENTRIES`]. `set_region_cache_limit` evicts all
    /// entries on change, so the cap never shrinks below the live count.
    fn page_entry_cap(&self) -> usize {
        const BYTES_PER_SLOT: usize = DEFAULT_REGION_CACHE_BYTES / MAX_REGION_CACHE_ENTRIES;
        (self.max_bytes / BYTES_PER_SLOT)
            .clamp(MAX_REGION_CACHE_ENTRIES, MAX_REGION_CACHE_PAGE_ENTRIES)
    }

    fn page_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.page().is_some())
            .count()
    }

    fn reserve(&mut self, bytes: usize, for_tile: bool, allocation_bytes: u64) {
        if self.retained_bytes() + bytes + self.picture_bytes() > self.max_bytes {
            self.picture = None;
        }
        if bytes > self.max_bytes {
            // Preserve oversized full-page bypass and use the same policy for
            // tiles. No old raster remains alive during the new allocation.
            self.evict_all();
        } else {
            let count = if for_tile {
                self.entries.len() - self.page_count()
            } else {
                self.page_count()
            };
            let cap = if for_tile {
                MAX_TILE_CACHE_ENTRIES
            } else {
                self.page_entry_cap()
            };
            if count >= cap {
                let index = self
                    .entries
                    .iter()
                    .position(|entry| entry.page().is_none() == for_tile)
                    .expect("entry at kind limit");
                self.evict(index, EvictionCause::EntryCap);
            }
            while self.retained_bytes() + bytes > self.max_bytes {
                self.evict_oldest(EvictionCause::Budget);
            }
        }
        self.evict_for_allocation(allocation_bytes);
    }

    fn evict_for_allocation(&mut self, allocation_bytes: u64) {
        // The region planner bounds each allocation to 128 MiB, and retained
        // images total at most 64 MiB. Include every image before allocating.
        while !self.entries.is_empty()
            && self.retained_bytes() as u64 + allocation_bytes > SkiaRegionPlan::MAX_BITMAP_BYTES
        {
            self.evict_oldest(EvictionCause::AllocationGuard);
        }
    }

    pub(super) fn invalidate(&mut self) {
        self.evict_all();
        self.stats.invalidations = self.stats.invalidations.saturating_add(1);
    }

    /// Keep recency order and the original key of each unaffected raster.
    pub(super) fn discard_changed_pages(&mut self, core: &crate::DocumentCore) {
        self.stats.invalidations = self.stats.invalidations.saturating_add(1);
        if self.entries.is_empty() && self.picture.is_none() {
            return;
        }
        let page_count = core.page_count();
        if self.picture.as_ref().is_some_and(|(key, _)| {
            key.page >= page_count || key.page_generation != core.page_generation(key.page)
        }) {
            self.picture = None;
        }
        self.entries.retain(|entry| {
            let key = entry.key;
            if key.page < page_count && key.page_generation == core.page_generation(key.page) {
                true
            } else {
                self.stats.record_eviction(entry, EvictionCause::Clear);
                false
            }
        });
    }

    fn stats(&self) -> NativeRegionCacheStats {
        let mut stats = self.stats;
        stats.entries = self.page_count();
        stats.retained_bytes = self.retained_bytes();
        stats.picture_retained_bytes = self.picture_bytes();
        stats.tile_entries = self.entries.len() - stats.entries;
        stats.tile_retained_bytes = self
            .entries
            .iter()
            .filter(|entry| entry.page().is_none())
            .map(RegionEntry::retained_bytes)
            .sum();
        stats
    }

    fn tile_index(&self, key: RegionKey, origin: (i32, i32)) -> Option<usize> {
        self.entries.iter().position(|entry| {
            entry.key == key && matches!(entry.raster, RegionRaster::Tile { origin: cached, .. } if cached == origin)
        })
    }

    fn rasterize_picture(
        &mut self,
        key: RegionKey,
        plan: SkiaTilePlan,
        picture: &SkiaPagePicture,
        bounds: SkiaTileBounds,
        pending: &mut Option<LayerRenderResult<PreparedSkiaTile>>,
    ) -> LayerRenderResult<PreparedSkiaTile> {
        if let Some(tile) = pending.take() {
            return tile;
        }
        let Some(next) = plan.following_tile(bounds.origin) else {
            return picture.rasterize(bounds);
        };
        let peak =
            self.retained_bytes() as u64 + plan.peak_bitmap_bytes() + next.retained_bytes() as u64;
        if peak > SkiaRegionPlan::MAX_BITMAP_BYTES || self.tile_index(key, next.origin).is_some() {
            return picture.rasterize(bounds);
        }
        // At most one helper. A spawn failure keeps sequential replay usable.
        // Never move the session, its renderer or the caller's cancellation
        // callback off the owning thread. Join before advancing the LRU.
        std::thread::scope(|scope| {
            let Ok(worker) =
                std::thread::Builder::new().spawn_scoped(scope, || picture.rasterize(next))
            else {
                return picture.rasterize(bounds);
            };
            self.stats.parallel_tile_pairs = self.stats.parallel_tile_pairs.saturating_add(1);
            let current = picture.rasterize(bounds);
            *pending = Some(worker.join().unwrap_or_else(|_| {
                Err(crate::HwpError::RenderError(
                    "Skia tile helper failed".into(),
                ))
            }));
            current
        })
    }

    fn read_tile(&mut self, key: RegionKey, origin: (i32, i32)) -> Option<PreparedSkiaTile> {
        let index = self.tile_index(key, origin)?;
        let entry = self.entries.remove(index).expect("matching tile");
        let RegionRaster::Tile { tile, .. } = &entry.raster else {
            unreachable!("matching tile kind")
        };
        let tile = tile.clone();
        self.entries.push_back(entry);
        self.stats.tile_hits = self.stats.tile_hits.saturating_add(1);
        Some(tile)
    }

    fn tile(
        &mut self,
        key: RegionKey,
        bounds: SkiaTileBounds,
        output_bytes: usize,
        render: impl FnOnce(&mut Self) -> LayerRenderResult<PreparedSkiaTile>,
    ) -> LayerRenderResult<PreparedSkiaTile> {
        if let Some(tile) = self.read_tile(key, bounds.origin) {
            return Ok(tile);
        }
        self.stats.tile_misses = self.stats.tile_misses.saturating_add(1);
        let bytes = bounds.retained_bytes();
        self.reserve(bytes, true, bytes as u64 + output_bytes as u64);
        let tile = render(self)?;
        self.stats.tile_replays = self.stats.tile_replays.saturating_add(1);
        if tile.retained_bytes() <= self.max_bytes {
            self.entries.push_back(RegionEntry {
                key,
                raster: RegionRaster::Tile {
                    origin: bounds.origin,
                    tile: tile.clone(),
                },
            });
        } else {
            self.stats.tile_bypassed_oversized =
                self.stats.tile_bypassed_oversized.saturating_add(1);
        }
        Ok(tile)
    }
}

impl NativeDocumentSession {
    /// Configure combined retention for full-page snapshots (budget-derived
    /// cap of 4 at the 8 MiB default, 2 MiB per slot, at most 16), one
    /// estimated page picture and 64 fixed-grid tiles, from zero (disabled) to 64 MiB. Changing the limit evicts all
    /// entries before returning. Rejected values leave the existing limit,
    /// snapshots and counters intact.
    /// The per-request 128 MiB bitmap peak remains independent of this limit.
    pub fn set_region_cache_limit(&self, max_bytes: usize) -> Result<(), NativeHostError> {
        if max_bytes > MAX_REGION_CACHE_BYTES {
            return Err(NativeHostError::LimitExceeded(
                "native region cache limit exceeds 64 MiB".into(),
            ));
        }
        let mut cache = self.region_cache.borrow_mut();
        if cache.max_bytes != max_bytes {
            cache.invalidate();
            cache.max_bytes = max_bytes;
        }
        Ok(())
    }

    pub fn region_cache_stats(&self) -> NativeRegionCacheStats {
        self.region_cache.borrow().stats()
    }

    pub(super) fn render_region_cached(
        &self,
        page: u32,
        region: RasterRegion,
        scale: f64,
    ) -> Result<NativeFrame, NativeHostError> {
        self.render_region_cancellable(page, region, scale, || true)?
            .ok_or_else(|| {
                NativeHostError::Core(crate::HwpError::RenderError(
                    "uninterrupted region render stopped".into(),
                ))
            })
    }

    /// Exact full-page crop with cooperative cancellation before work, after
    /// tree preparation, between rasterization and readback, and before return.
    /// Completed page rasters remain eligible for the bounded cache even when
    /// the output is discarded. The callback must not reenter this session.
    pub fn render_region_cancellable(
        &self,
        page: u32,
        region: RasterRegion,
        scale: f64,
        mut should_continue: impl FnMut() -> bool,
    ) -> Result<Option<NativeFrame>, NativeHostError> {
        self.check_page(page)?;
        Self::check_scale(scale)?;
        if !should_continue() {
            return Ok(None);
        }
        let options = RasterRenderOptions {
            scale,
            max_pixels: MAX_FRAME_PIXELS,
            transparent: false,
            ..Default::default()
        };
        let key = RegionKey::new(self, page, scale);
        let mut cache = self.region_cache.borrow_mut();
        if let Some(output) = cache.read_page(key, region)? {
            return Ok(should_continue().then(|| self.region_frame(output)));
        }

        let tree = self
            .core
            .build_page_layer_tree_shared_with_profile(page, crate::paint::RenderProfile::Screen)?;
        let plan = SkiaRegionPlan::new(tree.page_width, tree.page_height, region, options)?;
        if !should_continue() {
            return Ok(None);
        }
        cache.stats.misses = cache.stats.misses.saturating_add(1);
        if plan.intersection().is_none() {
            cache.evict_for_allocation(plan.output_bytes() as u64);
            let (output, prepared) = self
                .renderer()
                .for_shared_page(&tree)
                .prepare_page_for_region(&tree, region, options)?;
            debug_assert!(prepared.is_none());
            cache.stats.off_page_requests = cache.stats.off_page_requests.saturating_add(1);
            return Ok(should_continue().then(|| self.region_frame(output)));
        }

        // Reserve room before creating the new surface. Its immutable snapshot
        // shares that allocation, so working_bytes is also its retention cost.
        // Preserve the existing oversized-page bypass: release all old images.
        cache.reserve(
            plan.working_bytes() as usize,
            false,
            plan.peak_bitmap_bytes(),
        );
        let (output, prepared) = self
            .renderer()
            .for_shared_page(&tree)
            .prepare_page_with_optional_readback(&tree, region, options, &mut should_continue)?;
        cache.stats.replays = cache.stats.replays.saturating_add(1);
        if let Some(prepared) = prepared {
            debug_assert_eq!(prepared.retained_bytes() as u64, plan.working_bytes());
            if prepared.retained_bytes() <= cache.max_bytes {
                cache.entries.push_back(RegionEntry {
                    key,
                    raster: RegionRaster::Page(prepared),
                });
            } else {
                cache.stats.bypassed_oversized = cache.stats.bypassed_oversized.saturating_add(1);
            }
        }
        Ok(output
            .filter(|_| should_continue())
            .map(|output| self.region_frame(output)))
    }

    pub(super) fn render_patch_region(
        &self,
        page: u32,
        region: RasterRegion,
        scale: f64,
    ) -> Result<NativeFrame, NativeHostError> {
        self.render_patch_cancellable(page, region, scale, || true)?
            .ok_or_else(|| {
                NativeHostError::Core(crate::HwpError::RenderError(
                    "uninterrupted patch render stopped".into(),
                ))
            })
    }

    /// Stop before the cache lookup, before a guarded patch replay, or after
    /// a completed read. The callback must not reenter this session.
    pub fn render_patch_cancellable(
        &self,
        page: u32,
        region: RasterRegion,
        scale: f64,
        mut should_continue: impl FnMut() -> bool,
    ) -> Result<Option<NativeFrame>, NativeHostError> {
        self.check_page(page)?;
        Self::check_scale(scale)?;
        region.pixel_window(scale, super::MAX_PATCH_DIMENSION, super::MAX_PATCH_PIXELS)?;
        if !should_continue() {
            return Ok(None);
        }
        let key = RegionKey::new(self, page, scale);
        if let Some(output) = self.region_cache.borrow_mut().read_page(key, region)? {
            return Ok(should_continue().then(|| self.region_frame(output)));
        }
        let options = RasterRenderOptions {
            scale,
            max_dimension: super::MAX_PATCH_DIMENSION,
            max_pixels: super::MAX_PATCH_PIXELS,
            transparent: false,
            ..Default::default()
        };
        let tree = self
            .core
            .build_page_layer_tree_shared_with_profile(page, crate::paint::RenderProfile::Screen)?;
        if !should_continue() {
            return Ok(None);
        }
        // Even with two-pixel guards, a bounded patch plus its output is
        // under 9 MiB and coexists with the 64 MiB retained raster cap.
        let output = self
            .renderer()
            .for_shared_page(&tree)
            .render_patch_pixels(&tree, region, options)?;
        Ok(should_continue().then(|| self.region_frame(output)))
    }

    /// Read the highest cached scale strictly below the requested scale.
    /// Returns the actual scale and its pixel grid. Partial coverage never
    /// triggers layout, new tile rasterization, or a mixed-scale frame.
    pub fn cached_tiled_preview(
        &self,
        page: u32,
        region: RasterRegion,
        requested_scale: f64,
    ) -> Result<Option<(f64, NativeFrame)>, NativeHostError> {
        let size = self.page_size(page)?;
        Self::check_scale(requested_scale)?;
        let requested = RegionKey::new(self, page, requested_scale);
        let mut cache = self.region_cache.borrow_mut();
        let scales = cache
            .entries
            .iter()
            .filter(|entry| {
                entry.page().is_none()
                    && entry.key.same_page(requested)
                    && entry.key.scale < requested.scale
            })
            .map(|entry| entry.key.scale)
            .collect::<std::collections::BTreeSet<_>>();
        // Positive finite floats have the same order as their unsigned bits.
        for bits in scales.into_iter().rev() {
            let scale = f64::from_bits(bits);
            let key = RegionKey {
                scale: bits,
                ..requested
            };
            let options = RasterRenderOptions {
                scale,
                max_pixels: MAX_FRAME_PIXELS,
                transparent: false,
                ..Default::default()
            };
            let Ok(plan) = SkiaTilePlan::new(size.width, size.height, region, options) else {
                continue;
            };
            if !plan.covered_by(|origin| cache.tile_index(key, origin).is_some()) {
                continue;
            }
            let output = plan.read_tiles(
                options,
                |bounds| {
                    cache.read_tile(key, bounds.origin).ok_or_else(|| {
                        crate::HwpError::RenderError("missing cached preview tile".into())
                    })
                },
                || true,
            )?;
            return Ok(output.map(|pixels| (scale, self.region_frame(pixels))));
        }
        Ok(None)
    }

    pub(super) fn render_tiled_region_cached(
        &self,
        page: u32,
        region: RasterRegion,
        scale: f64,
    ) -> Result<NativeFrame, NativeHostError> {
        self.render_tiled_region_cancellable(page, region, scale, || true)?
            .ok_or_else(|| {
                NativeHostError::Core(crate::HwpError::RenderError(
                    "uninterrupted tiled render stopped".into(),
                ))
            })
    }

    /// Cooperatively stop between complete tile operations. `None` never
    /// contains a partial frame. Successful tiles can remain in the bounded LRU.
    /// The callback must not reenter this session or mutate its renderer/cache.
    pub fn render_tiled_region_cancellable(
        &self,
        page: u32,
        region: RasterRegion,
        scale: f64,
        should_continue: impl FnMut() -> bool,
    ) -> Result<Option<NativeFrame>, NativeHostError> {
        self.check_page(page)?;
        Self::check_scale(scale)?;
        let options = RasterRenderOptions {
            scale,
            max_pixels: MAX_FRAME_PIXELS,
            transparent: false,
            ..Default::default()
        };
        let tree = self
            .core
            .build_page_layer_tree_shared_with_profile(page, crate::paint::RenderProfile::Screen)?;
        let plan = SkiaTilePlan::new(tree.page_width, tree.page_height, region, options)?;
        // Reserve before the output, then before each new tile. Tile snapshots
        // share the same byte budget and LRU as exact full-page snapshots.
        let mut cache = self.region_cache.borrow_mut();
        cache.evict_for_allocation(plan.peak_bitmap_bytes());
        let key = RegionKey::new(self, page, scale);
        // Temporarily borrow the matching picture for the active request, even
        // if its newly produced tiles leave no room to retain it afterwards.
        let mut picture = if cache.picture.as_ref().is_some_and(|(stored, p)| {
            *stored == key || (stored.same_page(key) && p.accepts_other_scales())
        }) {
            cache.picture.take().map(|(_, mut p)| {
                p.set_playback_scale(scale as f32);
                p
            })
        } else {
            None
        };
        let mut first_miss = true;
        let mut pending = None;
        let output = self
            .renderer()
            .for_shared_page(&tree)
            .render_tiled_region_with_provider_cancellable(
                &tree,
                region,
                options,
                |bounds, replay| {
                    cache.tile(key, bounds, plan.output_bytes(), |cache| {
                        if first_miss {
                            first_miss = false;
                            if picture.is_some() {
                                cache.stats.picture_hits =
                                    cache.stats.picture_hits.saturating_add(1);
                            } else if plan.tile_count() > 1
                                || cache.max_bytes > bounds.retained_bytes()
                            {
                                picture = replay.record(
                                    plan,
                                    cache.max_bytes.max(DEFAULT_REGION_CACHE_BYTES),
                                )?;
                                if picture.is_some() {
                                    cache.stats.tile_tree_replays =
                                        cache.stats.tile_tree_replays.saturating_add(1);
                                }
                            }
                        }
                        match picture.as_ref() {
                            Some(p) => cache.rasterize_picture(key, plan, p, bounds, &mut pending),
                            None => {
                                cache.stats.tile_tree_replays =
                                    cache.stats.tile_tree_replays.saturating_add(1);
                                replay.rasterize(bounds)
                            }
                        }
                    })
                },
                should_continue,
            )?;
        if let Some(picture) = picture {
            if picture.estimated_bytes() <= cache.max_bytes.saturating_sub(cache.retained_bytes()) {
                cache.picture = Some((key, picture));
            }
        }
        Ok(output.map(|output| self.region_frame(output)))
    }

    fn region_frame(&self, output: RasterRegionPixels) -> NativeFrame {
        NativeFrame {
            pixels: output.pixels,
            revision: self.revision,
            font_generation: self.font_generation,
            origin_x: output.origin_x,
            origin_y: output.origin_y,
        }
    }
}
