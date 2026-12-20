// Renderer-local LRU. A hit looks up the slot once and relinks only its neighbours.

use std::collections::HashMap;
use std::hash::Hash;

pub(crate) type CacheKey = [u8; 32];

/// Cumulative lookups and current retained estimates for one native cache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSkiaCacheUsage {
    pub entries: usize,
    pub approximate_bytes: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub skipped_oversized: u64,
}

struct Entry<K, V> {
    key: K,
    value: V,
    bytes: usize,
    older: Option<usize>,
    newer: Option<usize>,
}

pub(crate) struct BoundedCache<V, K = CacheKey> {
    indices: HashMap<K, usize>,
    entries: Vec<Entry<K, V>>,
    oldest: Option<usize>,
    newest: Option<usize>,
    max_entries: usize,
    max_bytes: usize,
    usage: NativeSkiaCacheUsage,
}

impl<V: Clone, K: Copy + Eq + Hash> BoundedCache<V, K> {
    pub fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            indices: HashMap::new(),
            entries: Vec::new(),
            oldest: None,
            newest: None,
            max_entries,
            max_bytes,
            usage: NativeSkiaCacheUsage::default(),
        }
    }

    // None denotes the end of the list on the corresponding side.
    fn connect(&mut self, older: Option<usize>, newer: Option<usize>) {
        if let Some(i) = older {
            self.entries[i].newer = newer;
        } else {
            self.oldest = newer;
        }
        if let Some(i) = newer {
            self.entries[i].older = older;
        } else {
            self.newest = older;
        }
    }

    fn unlink(&mut self, index: usize) {
        let entry = &self.entries[index];
        self.connect(entry.older, entry.newer);
    }

    fn append(&mut self, index: usize) {
        self.connect(self.newest, Some(index));
        self.connect(Some(index), None);
    }

    fn remove(&mut self, index: usize) -> Entry<K, V> {
        self.unlink(index);
        let removed = self.entries.swap_remove(index);
        self.indices.remove(&removed.key);
        self.usage.approximate_bytes -= removed.bytes;
        // The final slot may have moved. Its own links are still correct, but
        // its neighbours and the key index must point at the new slot.
        if let Some(moved) = self.entries.get(index) {
            self.indices.insert(moved.key, index);
            let (older, newer) = (moved.older, moved.newer);
            self.connect(older, Some(index));
            self.connect(Some(index), newer);
        }
        removed
    }

    pub fn get(&mut self, key: K) -> Option<V> {
        let Some(&index) = self.indices.get(&key) else {
            self.usage.misses = self.usage.misses.saturating_add(1);
            return None;
        };
        let value = self.entries[index].value.clone();
        if self.newest != Some(index) {
            self.unlink(index);
            self.append(index);
        }
        self.usage.hits = self.usage.hits.saturating_add(1);
        Some(value)
    }

    pub fn insert(&mut self, key: K, value: V, bytes: usize) {
        self.insert_observed(key, value, bytes, |_, _| {});
    }

    pub fn insert_observed(
        &mut self,
        key: K,
        value: V,
        bytes: usize,
        mut on_eviction: impl FnMut(&V, usize),
    ) -> bool {
        // Preserve the existing payload + key/value/size estimate. As before,
        // index and recency bookkeeping aren't part of the retained byte gauge.
        let Some(bytes) = bytes.checked_add(std::mem::size_of::<(K, V, usize)>()) else {
            self.usage.skipped_oversized = self.usage.skipped_oversized.saturating_add(1);
            return false;
        };
        if self.max_entries == 0 || bytes > self.max_bytes {
            self.usage.skipped_oversized = self.usage.skipped_oversized.saturating_add(1);
            return false;
        }
        if let Some(&index) = self.indices.get(&key) {
            self.remove(index);
        }
        while self.entries.len() >= self.max_entries
            || self.usage.approximate_bytes > self.max_bytes - bytes
        {
            let oldest = self.oldest.expect("an empty cache fits an admitted entry");
            let old = self.remove(oldest);
            on_eviction(&old.value, old.bytes);
            self.usage.evictions = self.usage.evictions.saturating_add(1);
        }
        let index = self.entries.len();
        self.entries.push(Entry {
            key,
            value,
            bytes,
            older: None,
            newer: None,
        });
        self.indices.insert(key, index);
        self.append(index);
        self.usage.approximate_bytes += bytes;
        self.usage.entries = self.entries.len();
        true
    }

    pub fn matching_usage(&self, predicate: impl Fn(&V) -> bool) -> (usize, usize) {
        self.entries
            .iter()
            .filter(|entry| predicate(&entry.value))
            .fold((0usize, 0usize), |(entries, bytes), entry| {
                (entries.saturating_add(1), bytes.saturating_add(entry.bytes))
            })
    }

    pub fn usage(&self) -> NativeSkiaCacheUsage {
        self.usage
    }

    pub fn enabled(&self) -> bool {
        self.max_entries != 0 && self.max_bytes != 0
    }

    pub fn clear(&mut self) {
        self.indices.clear();
        self.entries.clear();
        self.oldest = None;
        self.newest = None;
        self.usage = NativeSkiaCacheUsage::default();
    }
}
