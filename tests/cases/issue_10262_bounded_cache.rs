//! 관계형 — #10262 Skia LRU 적중·축출·바이트 예산을 합성 키로 검사한다.
//! 주석 갱신 2026-12-13 12:37 KST
//! 픽셀을 생성하지 않는 자료구조 검사로 시각 측정은 해당하지 않는다.

mod bounded {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/renderer/skia/cache/bounded.rs"
    ));
}

use bounded::{BoundedCache, NativeSkiaCacheUsage};
use std::cell::Cell;
use std::hash::{Hash, Hasher};
use std::mem::size_of;

// 해시 충돌로 일치하는 키를 찾기 전에 수행하는 비교는 실행마다 다를 수 있다.
// 적중이 확인된 다음 순서를 조정하면서 발생하는 추가 비교만 센다.
thread_local! {
    static AFTER_MATCH: Cell<Option<usize>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct Key(usize);

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        let same = self.0 == other.0;
        AFTER_MATCH.with(|count| match count.get() {
            Some(n) => count.set(Some(n + 1)),
            None if same => count.set(Some(0)),
            None => {}
        });
        same
    }
}
impl Eq for Key {}

#[test]
fn hits_do_not_compare_keys_again_to_update_recency() {
    for capacity in [1, 8, 64] {
        let mut cache = BoundedCache::new(capacity, 8 << 20);
        for i in 0..capacity {
            cache.insert(Key(i), i, 128);
        }
        for i in 0..4096 {
            AFTER_MATCH.set(None);
            let index = i % capacity;
            assert_eq!(cache.get(Key(index)), Some(index));
            assert_eq!(AFTER_MATCH.get(), Some(0));
        }
        assert_eq!(cache.usage().hits, 4096);
    }
}

#[test]
fn promotions_replacements_and_multi_eviction_keep_lru_order_and_costs() {
    let unit = size_of::<(u32, u32, usize)>() + 8;
    let mut cache = BoundedCache::<u32, u32>::new(3, 3 * unit);
    let mut evicted = Vec::new();
    for key in 1..=3 {
        cache.insert(key, key, 8);
    }
    assert!(cache.enabled());
    assert_eq!(cache.get(1), Some(1)); // 2, 3, 1
    assert!(cache.insert_observed(4, 4, 8, |v, n| evicted.push((*v, n))));
    assert_eq!(evicted, [(2, unit)]);
    assert_eq!(cache.get(2), None);
    assert_eq!(cache.get(3), Some(3)); // 1, 4, 3
    assert_eq!(cache.matching_usage(|v| *v % 2 == 1), (2, 2 * unit));

    // 교체 대상 4를 먼저 빼고 1, 3을 축출한다. 교체는 축출로 보고하지 않는다.
    let bytes = 2 * unit + 1;
    assert!(cache.insert_observed(4, 44, 9 + unit, |v, n| evicted.push((*v, n))));
    assert_eq!(evicted, [(2, unit), (1, unit), (3, unit)]);
    assert!(!cache.insert_observed(4, 45, usize::MAX, |_, _| panic!()));
    assert!(!cache.insert_observed(4, 46, 3 * unit, |_, _| panic!()));
    assert_eq!(cache.get(4), Some(44));
    assert_eq!(
        cache.usage(),
        NativeSkiaCacheUsage {
            entries: 1,
            approximate_bytes: bytes,
            hits: 3,
            misses: 1,
            evictions: 3,
            skipped_oversized: 2,
        }
    );
    cache.clear();
    assert_eq!(cache.usage(), NativeSkiaCacheUsage::default());
    assert_eq!(cache.get(4), None);
    cache.insert(4, 47, 8);
    assert_eq!(cache.get(4), Some(47));
}

#[test]
fn disabled_cache_and_byte_counter_overflow_never_exceed_the_budget() {
    for (slots, bytes) in [(0, 1024), (4, 0)] {
        let mut cache = BoundedCache::<u8, u8>::new(slots, bytes);
        assert!(!cache.enabled());
        assert!(!cache.insert_observed(1, 1, 0, |_, _| panic!()));
        assert_eq!(cache.get(1), None);
        assert_eq!(cache.usage().skipped_oversized, 1);
    }
    let mut cache = BoundedCache::<u8, u8>::new(2, usize::MAX);
    let overhead = size_of::<(u8, u8, usize)>();
    cache.insert(1, 1, usize::MAX - overhead);
    assert_eq!(cache.usage().approximate_bytes, usize::MAX);
    cache.insert(2, 2, 0);
    assert_eq!(cache.usage().evictions, 1);
    assert_eq!(cache.usage().approximate_bytes, overhead);
    assert_eq!(cache.get(1), None);
    assert_eq!(cache.get(2), Some(2));
}
