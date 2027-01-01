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

/// 처음 보존 한도. 호스트가 `set_region_cache_limit`을 부르기 전에는 타일 요청이
/// 보는 창에 맞춰 이 값을 늘린다.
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
/// 한 화면에 함께 보이는 쪽들의 타일이 번갈아 요청되어도 쪽마다 한 번만 기록할 만큼 둔다.
/// 4K 창에 A4를 100%로 펴면 미리 그리는 쪽까지 열네 쪽 안팎이다. 더 줄이면 가까운 쪽부터
/// 차례로 요청되므로 몇 쪽만 다시 기록한다. 메모리는 바이트 한도가 정한다.
pub const MAX_PAGE_PICTURES: usize = 16;

/// Counters accumulate for the session lifetime, including across cache clears.
/// `replays` counts successful exact rasterizations for region requests.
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
    /// N32 working pixels for exact replays. Excludes output and tile pixels.
    pub exact_replay_pixels: u64,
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
    // 쪽마다 하나씩, 가장 오래 쓰지 않은 기록이 앞에 온다.
    pictures: VecDeque<(RegionKey, SkiaPagePicture)>,
    max_bytes: usize,
    // 호스트가 한도를 정하기 전에만 참이다. 정한 값은 기본값과 같더라도 바꾸지 않는다.
    follows_viewport: bool,
    stats: NativeRegionCacheStats,
}

impl Default for NativeRegionCache {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            pictures: VecDeque::new(),
            max_bytes: DEFAULT_REGION_CACHE_BYTES,
            follows_viewport: true,
            stats: NativeRegionCacheStats::default(),
        }
    }
}

impl NativeRegionCache {
    /// 늘리기만 한다. 두 쪽에 걸친 창은 쪽마다 작은 요청으로 나뉘어 오므로, 작은
    /// 요청에 맞춰 줄이면 서로 밀어낸다. `invalidate`에서 처음 값으로 돌아간다.
    fn fit_viewport(&mut self, plan: SkiaTilePlan) {
        if self.follows_viewport {
            let window = plan
                .scroll_retention_bytes()
                .min(MAX_REGION_CACHE_BYTES as u64) as usize;
            self.max_bytes = self.max_bytes.max(window);
        }
    }

    /// 녹화한 쪽은 큰 JPEG을 원본으로, 직접 재생은 축소 미리보기로 그릴 수 있다.
    /// 창 크기에 따라 그 선택이 바뀌지 않도록 자동 한도에서는 기본값을 쓴다.
    fn recording_limit(&self) -> usize {
        if self.follows_viewport {
            DEFAULT_REGION_CACHE_BYTES
        } else {
            self.max_bytes.max(DEFAULT_REGION_CACHE_BYTES)
        }
    }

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
        self.pictures.clear();
        while !self.entries.is_empty() {
            self.evict_oldest(EvictionCause::Clear);
        }
    }

    fn picture_bytes(&self) -> usize {
        self.pictures.iter().map(|(_, p)| p.estimated_bytes()).sum()
    }

    /// 타일과 쪽 화면이 `pixel_bytes`일 때 기록에 쓸 수 있는 바이트다. 한도를 다 채워도 그 절반을
    /// 따로 더 두고, 한도에 남는 자리가 더 크면 남는 만큼 쓴다. 기록 때문에 타일을 지우지는 않는다.
    fn picture_allowance(&self, pixel_bytes: usize) -> usize {
        (self.max_bytes / 2).max(self.max_bytes.saturating_sub(pixel_bytes))
    }

    /// 가장 오래 쓰지 않은 기록부터 지워 기록의 합을 `bytes` 안으로 줄인다.
    fn trim_pictures(&mut self, bytes: usize) {
        while self.picture_bytes() > bytes && self.pictures.pop_front().is_some() {}
    }

    fn take_picture(&mut self, key: RegionKey) -> Option<SkiaPagePicture> {
        let index = self.pictures.iter().position(|(stored, picture)| {
            *stored == key || (stored.same_page(key) && picture.accepts_other_scales())
        })?;
        self.pictures.remove(index).map(|(_, picture)| picture)
    }

    fn keep_picture(&mut self, key: RegionKey, picture: SkiaPagePicture) {
        let bytes = picture.estimated_bytes();
        let allowance = self.picture_allowance(self.retained_bytes());
        // 들어가지 못할 기록 때문에 쓸모 있는 기록을 지우지 않는다.
        if bytes > allowance {
            return;
        }
        // 이전 내용의 기록은 다시 쓰이지 않는다. 다른 배율의 기록은 쪽마다 하나만 두려고 지운다.
        self.pictures.retain(|(stored, _)| stored.page != key.page);
        while self.pictures.len() >= MAX_PAGE_PICTURES {
            self.pictures.pop_front();
        }
        self.trim_pictures(allowance - bytes);
        self.pictures.push_back((key, picture));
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
            self.trim_pictures(self.picture_allowance(self.retained_bytes() + bytes));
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
        if self.follows_viewport {
            self.max_bytes = DEFAULT_REGION_CACHE_BYTES;
        }
        self.stats.invalidations = self.stats.invalidations.saturating_add(1);
    }

    /// Keep recency order and the original key of each unaffected raster.
    pub(super) fn discard_changed_pages(&mut self, core: &crate::DocumentCore) {
        self.stats.invalidations = self.stats.invalidations.saturating_add(1);
        if self.entries.is_empty() && self.pictures.is_empty() {
            return;
        }
        let page_count = core.page_count();
        self.pictures.retain(|(key, _)| {
            key.page < page_count && key.page_generation == core.page_generation(key.page)
        });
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
    /// Configure combined retention for budget-dependent full-page snapshots
    /// (one per 2 MiB, up to 16) and 64
    /// fixed-grid tiles, from zero (disabled) to 64 MiB. Up to 16 estimated page
    /// pictures use the room left under this limit, or half of the limit on top
    /// when that is more. Changing the limit evicts all entries before returning.
    /// Rejected values leave the existing limit, snapshots and counters intact.
    ///
    /// 처음 호출 전에는 타일 요청이 보는 창에 맞춰 기본 한도를 늘린다. 받아들인
    /// 값은 0이나 기본값과 같더라도 세션이 끝날 때까지 그대로 지킨다.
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
        cache.follows_viewport = false;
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
        let result = self
            .renderer()
            .for_shared_page(&tree)
            .prepare_region_with_optional_readback(
                &tree,
                plan,
                options,
                plan.working_bytes() <= cache.max_bytes as u64,
                &mut should_continue,
            )?;
        cache.stats.replays = cache.stats.replays.saturating_add(1);
        cache.stats.exact_replay_pixels = cache
            .stats
            .exact_replay_pixels
            .saturating_add(result.working_pixels);
        if let Some(prepared) = result.snapshot {
            debug_assert_eq!(prepared.retained_bytes() as u64, plan.working_bytes());
            cache.entries.push_back(RegionEntry {
                key,
                raster: RegionRaster::Page(prepared),
            });
        } else {
            cache.stats.bypassed_oversized = cache.stats.bypassed_oversized.saturating_add(1);
        }
        Ok(result
            .output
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
        cache.fit_viewport(plan);
        cache.evict_for_allocation(plan.peak_bitmap_bytes());
        let key = RegionKey::new(self, page, scale);
        // Temporarily borrow the matching picture for the active request, even
        // if its newly produced tiles leave no room to retain it afterwards.
        let mut picture = cache.take_picture(key).map(|mut p| {
            p.set_playback_scale(scale as f32);
            p
        });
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
                                picture = replay.record(plan, cache.recording_limit())?;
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
            cache.keep_picture(key, picture);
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
