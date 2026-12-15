//! Canvas2D source identity and bounded retention. The browser owns the
//! underlying storage. Pixel charges estimate one RGBA8 surface.

use std::cell::OnceCell;
use std::collections::HashMap;

pub(super) type Key = [u8; 32];

/// Reuse a digest only while the same bytes are immutably borrowed. A tile
/// loop can share this, even for a generated image with no document bin ID.
pub(super) struct Source<'a> {
    bytes: &'a [u8],
    key: OnceCell<Key>,
}

impl<'a> Source<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            key: OnceCell::new(),
        }
    }

    pub(super) fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub(super) fn key(&self) -> Key {
        *self
            .key
            .get_or_init(|| *blake3::hash(self.bytes).as_bytes())
    }
}

pub(super) fn browser_bytes(
    url_length: usize,
    dimensions: Option<(u32, u32)>,
    pending: bool,
    limit: usize,
) -> usize {
    // Data URLs are ASCII but may use two bytes per code unit in the browser.
    let url = url_length.saturating_mul(2);
    let charge = match dimensions {
        Some((width, height)) => {
            url.saturating_add(rgba_bytes(width, height).unwrap_or(usize::MAX))
        }
        // No decoded pixel buffer for a pending source or a vector.
        None => url,
    };
    // A pending handle has to survive until the next replay. Reserve the
    // whole pool for a single oversized decode, subject to the URL bound.
    // On completion the caller can draw once but cannot retain it over budget.
    if pending && url <= limit {
        charge.min(limit)
    } else {
        charge
    }
}

pub(super) fn rgba_bytes(width: u32, height: u32) -> Option<usize> {
    if width == 0 || height == 0 {
        return None;
    }
    (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)
}

struct Entry<T> {
    value: T,
    bytes: usize,
    last_used: u64,
    pending: bool,
}

pub(super) struct ImageCache<T> {
    entries: HashMap<Key, Entry<T>>,
    retained: usize,
    tick: u64,
    max_entries: usize,
    max_bytes: usize,
}

impl<T: Clone> ImageCache<T> {
    pub(super) fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            retained: 0,
            tick: 0,
            max_entries,
            max_bytes,
        }
    }

    // Return an owned handle. Eviction during another draw must never reset
    // a canvas or image still being used by the current draw.
    pub(super) fn get(&mut self, key: Key) -> Option<T> {
        let entry = self.entries.get_mut(&key)?;
        self.tick = self.tick.wrapping_add(1);
        entry.last_used = self.tick;
        Some(entry.value.clone())
    }

    pub(super) fn remove(&mut self, key: Key) {
        if let Some(entry) = self.entries.remove(&key) {
            self.retained -= entry.bytes;
        }
    }

    pub(super) fn insert(&mut self, key: Key, value: T, bytes: usize) {
        self.admit(key, value, bytes, false);
    }

    pub(super) fn insert_pending(&mut self, key: Key, value: T, bytes: usize) {
        self.admit(key, value, bytes, true);
    }

    fn admit(&mut self, key: Key, value: T, bytes: usize, pending: bool) {
        // A pending image may already occupy this key with a smaller charge.
        self.remove(key);
        if self.max_entries == 0 || bytes > self.max_bytes {
            return;
        }
        while self.entries.len() >= self.max_entries || self.retained > self.max_bytes - bytes {
            // Search only on eviction. Hits and ordinary inserts are O(1).
            let Some((&oldest, _)) = self
                .entries
                .iter()
                // A completed draw may evict ready images, but must not
                // strand another handle before it has ever been drawn.
                .filter(|(_, entry)| pending || !entry.pending)
                .max_by_key(|(_, entry)| (!entry.pending, self.tick.wrapping_sub(entry.last_used)))
            else {
                return;
            };
            self.remove(oldest);
        }
        self.tick = self.tick.wrapping_add(1);
        self.retained += bytes;
        self.entries.insert(
            key,
            Entry {
                value,
                bytes,
                last_used: self.tick,
                pending,
            },
        );
    }
}
