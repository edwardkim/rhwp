// 실제로 보관한 쪽만 색인에 넣고 LRU는 그 쪽의 앞뒤 번호로 연결한다.
// 캐럿 질의가 같은 캐시의 읽기 대여 중에 재진입할 수 있어 순서만 Cell로 바꾼다.
// 비용은 쪽 입력과 슬롯의 추정 바이트다. 축출 뒤에도 호출자가 보유하는 Arc,
// 할당기와 BTreeMap의 내부 노드 등은 포함하지 않는다.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::mem::size_of;

struct Slot<T> {
    value: T,
    bytes: usize,
    older: Cell<Option<usize>>,
    newer: Cell<Option<usize>>,
}

pub(crate) struct PageCache<T> {
    slots: BTreeMap<usize, Slot<T>>,
    oldest: Cell<Option<usize>>,
    newest: Cell<Option<usize>>,
    retained: usize,
    limit: usize,
    max_pages: usize,
}

impl<T> PageCache<T> {
    const SLOT_BYTES: usize = size_of::<(usize, Slot<T>)>();

    pub(crate) fn new(limit: usize) -> Self {
        Self {
            slots: BTreeMap::new(),
            oldest: Cell::new(None),
            newest: Cell::new(None),
            retained: 0,
            limit,
            max_pages: 0,
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (usize, &T)> {
        self.slots.iter().map(|(&page, slot)| (page, &slot.value))
    }

    fn unlink(&self, slot: &Slot<T>) {
        let older = slot.older.take();
        let newer = slot.newer.take();
        if let Some(i) = older {
            self.slots[&i].newer.set(newer);
        } else {
            self.oldest.set(newer);
        }
        if let Some(i) = newer {
            self.slots[&i].older.set(older);
        } else {
            self.newest.set(older);
        }
    }

    fn append(&self, page: usize, slot: &Slot<T>) {
        let older = self.newest.replace(Some(page));
        slot.older.set(older);
        if let Some(i) = older {
            self.slots[&i].newer.set(Some(page));
        } else {
            self.oldest.set(Some(page));
        }
    }

    fn touch(&self, page: usize, slot: &Slot<T>) {
        if self.newest.get() != Some(page) {
            self.unlink(slot);
            self.append(page, slot);
        }
    }

    pub(crate) fn get(&self, page: usize) -> Option<&T> {
        let slot = self.slots.get(&page)?;
        self.touch(page, slot);
        Some(&slot.value)
    }

    pub(crate) fn remove(&mut self, page: usize) -> Option<T> {
        let slot = self.slots.remove(&page)?;
        self.retained -= slot.bytes;
        self.unlink(&slot);
        Some(slot.value)
    }

    /// Return the estimated charge removed from this cache, not process RSS.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn evict_bytes(&mut self, page: usize) -> usize {
        let before = self.retained;
        self.remove(page);
        before - self.retained
    }

    pub(crate) fn remove_from(&mut self, from: usize) {
        while let Some((&page, _)) = self.slots.last_key_value() {
            if page < from {
                break;
            }
            self.remove(page);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.slots.clear();
        self.oldest.set(None);
        self.newest.set(None);
        self.retained = 0;
    }

    pub(crate) fn set_max_pages(&mut self, max_pages: usize) {
        self.max_pages = max_pages;
        if max_pages != 0 {
            while self.slots.len() > max_pages {
                self.remove(self.oldest.get().expect("cached page has an owner"));
            }
        }
    }

    pub(crate) fn insert(&mut self, page: usize, value: T, payload: usize) {
        self.remove(page);
        let Some(bytes) = payload
            .checked_add(Self::SLOT_BYTES)
            .filter(|&n| n <= self.limit)
        else {
            return;
        };
        while self.retained > self.limit - bytes
            || (self.max_pages != 0 && self.slots.len() >= self.max_pages)
        {
            self.remove(self.oldest.get().expect("retained bytes have an owner"));
        }
        let slot = Slot {
            value,
            bytes,
            older: Cell::new(None),
            newer: Cell::new(None),
        };
        self.append(page, &slot);
        self.slots.insert(page, slot);
        self.retained += bytes;
    }

    // #3137 셀 꼬리 편집은 한 글줄의 자식만 바꾼다. 나머지 쪽은 재순회하지 않는다.
    pub(crate) fn edit<R>(
        &mut self,
        page: usize,
        edit: impl FnOnce(&mut T) -> Option<(R, usize, usize)>,
    ) -> Option<R> {
        let slot = self.slots.get_mut(&page)?;
        let (result, before, after) = edit(&mut slot.value)?;
        let bytes = (slot.bytes - Self::SLOT_BYTES)
            .checked_sub(before)
            .and_then(|n| n.checked_add(after))
            .unwrap_or(usize::MAX);
        let value = self.remove(page)?;
        self.insert(page, value, bytes);
        Some(result)
    }
}

pub(crate) struct Variant<T> {
    #[cfg(feature = "wasm-api")]
    serial: u64,
    key: u16,
    value: T,
    bytes: usize,
}

pub(crate) type OutputCache<T> = PageCache<Vec<Variant<T>>>;

impl<T: Clone> OutputCache<T> {
    const VARIANTS: usize = 4;
    const STORAGE: usize = Self::VARIANTS * size_of::<Variant<T>>();

    pub(crate) fn get_variant(&self, page: usize, key: u16) -> Option<T> {
        let slot = self.slots.get(&page)?;
        let found = slot.value.iter().find(|v| v.key == key)?;
        self.touch(page, slot);
        Some(found.value.clone())
    }

    // Only certify a parsed JS object while the exact JSON is still present.
    // Options, re-insertion, font changes and eviction must all retire a match.
    #[cfg(feature = "wasm-api")]
    pub(crate) fn variant_serial(&self, page: usize, key: u16, max_bytes: usize) -> Option<u64> {
        let slot = self.slots.get(&page)?;
        let found = slot
            .value
            .iter()
            .find(|v| v.key == key && v.bytes <= max_bytes)?;
        self.touch(page, slot);
        Some(found.serial)
    }

    // 변형은 기존과 같이 쪽당 최근 4개까지, 전체 축출 단위는 한 쪽이다.
    // 캐시에 담을 수 없는 대형 JSON 문자열은 복제하지 않는다.
    pub(crate) fn insert_variant(&mut self, page: usize, key: u16, value: &T, bytes: usize) {
        let Some(limit) = self.limit.checked_sub(Self::SLOT_BYTES + Self::STORAGE) else {
            return;
        };
        if bytes > limit {
            self.retain_variants(page, |old| old != key);
            return;
        }
        let mut variants = self
            .remove(page)
            .unwrap_or_else(|| Vec::with_capacity(Self::VARIANTS));
        variants.retain(|v| v.key != key);
        let mut retained = variants.iter().map(|v| v.bytes).sum::<usize>();
        while variants.len() >= Self::VARIANTS || retained > limit - bytes {
            retained -= variants.remove(0).bytes;
        }
        variants.push(Variant {
            #[cfg(feature = "wasm-api")]
            serial: {
                use std::sync::atomic::{AtomicU64, Ordering};
                static NEXT: AtomicU64 = AtomicU64::new(1);
                NEXT.fetch_add(1, Ordering::Relaxed)
            },
            key,
            value: value.clone(),
            bytes,
        });
        self.insert(page, variants, Self::STORAGE + retained + bytes);
    }

    fn retain_variants(&mut self, page: usize, keep: impl Fn(u16) -> bool) {
        let Some(slot) = self.slots.get_mut(&page) else {
            return;
        };
        slot.value.retain(|v| keep(v.key));
        if slot.value.is_empty() {
            self.remove(page);
        } else {
            let remaining = Self::SLOT_BYTES
                + Self::STORAGE
                + slot.value.iter().map(|v| v.bytes).sum::<usize>();
            self.retained -= slot.bytes - remaining;
            slot.bytes = remaining;
        }
    }

    pub(crate) fn retain_from(&mut self, from: usize, keep: impl Fn(u16) -> bool) {
        let mut next = from;
        while let Some((&page, _)) = self.slots.range(next..).next() {
            self.retain_variants(page, &keep);
            let Some(after) = page.checked_add(1) else {
                break;
            };
            next = after;
        }
    }
}
