//! Binary-effect observations are distinct from ordinary image/SVG/filter cache hits.

use std::cell::{Cell, RefCell};
use std::sync::{Arc, Weak};

use skia_safe::{ColorFilter, Data, Image};

use super::cache::{BoundedCache, CacheKey, NativeSkiaCacheUsage};

#[derive(Clone)]
pub(super) enum CachedImageResource {
    Decoded {
        image: Image,
        encoded: Data,
        binary_requested: bool,
        binary_preprocessed: bool,
    },
    Prepared {
        image: Image,
        source: Weak<Vec<u8>>,
    },
    SvgPng(Arc<Vec<u8>>),
    // None records a full raster fallback, never a partial drawing.
    VectorSvg(Option<(skia_safe::Picture, f32, f32)>),
    Effect(Option<ColorFilter>),
}

impl CachedImageResource {
    fn is_binary_effect(&self) -> bool {
        matches!(
            self,
            Self::Decoded {
                binary_requested: true,
                ..
            }
        )
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct ImageReplayCounters {
    pub binary_cache: NativeSkiaCacheUsage,
    pub preprocessing_failures: usize,
    pub fallback_to_filter: usize,
    pub preprocessed_bytes: usize,
    pub tile_cap_hits: usize,
    pub svg_vector_replays: usize,
    pub svg_raster_fallbacks: usize,
}

pub(super) struct ImageResourceCache {
    cache: RefCell<BoundedCache<CachedImageResource>>,
    // Fixed inline metadata, so classifying an SVG cannot evict a decoded image
    // even with a one-entry resource budget. Compare the entire content digest.
    svg_kinds: [Cell<Option<(CacheKey, bool)>>; 16],
    observations: Cell<ImageReplayCounters>,
    binary_usage_dirty: Cell<bool>,
}

impl ImageResourceCache {
    pub fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            cache: RefCell::new(BoundedCache::new(max_entries, max_bytes)),
            svg_kinds: Default::default(),
            observations: Cell::new(ImageReplayCounters::default()),
            binary_usage_dirty: Cell::new(false),
        }
    }

    pub fn clear(&self) {
        self.cache.borrow_mut().clear();
        for slot in &self.svg_kinds {
            slot.set(None);
        }
        self.binary_usage_dirty.set(false);
        self.observations.set(ImageReplayCounters::default());
    }

    pub fn usage(&self) -> NativeSkiaCacheUsage {
        self.cache.borrow().usage()
    }

    pub fn observations(&self) -> ImageReplayCounters {
        let mut counters = self.observations.get();
        if self.binary_usage_dirty.replace(false) {
            let (entries, bytes) = self
                .cache
                .borrow()
                .matching_usage(CachedImageResource::is_binary_effect);
            counters.binary_cache.entries = entries;
            counters.binary_cache.approximate_bytes = bytes;
            self.observations.set(counters);
        }
        counters
    }

    pub fn get(&self, key: Option<CacheKey>, binary: bool) -> Option<CachedImageResource> {
        let cached = key.and_then(|key| self.cache.borrow_mut().get(key));
        if binary {
            let mut counters = self.observations.get();
            if cached.is_some() {
                counters.binary_cache.hits = counters.binary_cache.hits.saturating_add(1);
            } else {
                counters.binary_cache.misses = counters.binary_cache.misses.saturating_add(1);
                if key.is_none() {
                    counters.binary_cache.skipped_oversized =
                        counters.binary_cache.skipped_oversized.saturating_add(1);
                }
            }
            self.observations.set(counters);
        }
        cached
    }

    pub fn insert(&self, key: CacheKey, value: CachedImageResource, bytes: usize) {
        let binary = value.is_binary_effect();
        let mut counters = self.observations.get();
        let mut cache = self.cache.borrow_mut();
        let inserted = cache.insert_observed(key, value, bytes, |evicted, _| {
            if evicted.is_binary_effect() {
                counters.binary_cache.evictions = counters.binary_cache.evictions.saturating_add(1);
            }
        });
        if binary && !inserted {
            counters.binary_cache.skipped_oversized =
                counters.binary_cache.skipped_oversized.saturating_add(1);
        }
        if inserted {
            self.binary_usage_dirty.set(true);
        }
        self.observations.set(counters);
    }

    pub fn raster_only_svg(
        &self,
        identity: Option<CacheKey>,
        classify: impl FnOnce() -> bool,
    ) -> bool {
        let Some(key) = identity.filter(|_| self.cache.borrow().enabled()) else {
            return classify();
        };
        let slot = &self.svg_kinds[usize::from(key[0]) % self.svg_kinds.len()];
        if let Some((_, value)) = slot.get().filter(|(cached_key, _)| *cached_key == key) {
            return value;
        }
        let value = classify();
        slot.set(Some((key, value)));
        value
    }

    pub fn prepared_image(&self, png: &Arc<Vec<u8>>) -> Option<Image> {
        // The bitmap raster cache shares each immutable PNG allocation across draws.
        // Keeping a Weak in the native entry prevents address reuse after that cache evicts it.
        let identity = Arc::as_ptr(png);
        let key = *blake3::Hasher::new()
            .update(b"prepared-png")
            .update(&identity.addr().to_ne_bytes())
            .finalize()
            .as_bytes();
        if let Some(CachedImageResource::Prepared { image, source }) = self.get(Some(key), false) {
            if source.as_ptr() == identity {
                return Some(image);
            }
        }
        let image = Image::from_encoded(Data::new_copy(png.as_slice()))?;
        let bytes = (image.width() as usize)
            .saturating_mul(image.height() as usize)
            .saturating_mul(4)
            .saturating_add(png.len());
        self.insert(
            key,
            CachedImageResource::Prepared {
                image: image.clone(),
                source: Arc::downgrade(png),
            },
            bytes,
        );
        Some(image)
    }

    pub fn record_preprocessing(&self, bytes: Option<usize>) {
        let mut counters = self.observations.get();
        if let Some(bytes) = bytes {
            counters.preprocessed_bytes = counters.preprocessed_bytes.saturating_add(bytes);
        } else {
            counters.preprocessing_failures = counters.preprocessing_failures.saturating_add(1);
        }
        self.observations.set(counters);
    }

    pub fn record_filter_fallback(&self) {
        let mut counters = self.observations.get();
        counters.fallback_to_filter = counters.fallback_to_filter.saturating_add(1);
        self.observations.set(counters);
    }

    pub fn record_vector_svg(&self, replayed: bool) {
        let mut counters = self.observations.get();
        if replayed {
            counters.svg_vector_replays = counters.svg_vector_replays.saturating_add(1);
        } else {
            counters.svg_raster_fallbacks = counters.svg_raster_fallbacks.saturating_add(1);
        }
        self.observations.set(counters);
    }

    pub fn record_tile_cap(&self) {
        let mut counters = self.observations.get();
        counters.tile_cap_hits = counters.tile_cap_hits.saturating_add(1);
        self.observations.set(counters);
    }
}
