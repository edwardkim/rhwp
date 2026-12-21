//! 관계형 — #10269 쪽·출력 변형의 메모리 예산, LRU 순서와 부분 무효화를 확인한다.
//! 주석 갱신 2026-12-13 19:21 KST
//! 합성 입력 비용을 사용하는 캐시 자료구조 검사로 시각 출력은 생성하지 않는다.

mod cache {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/document_core/page_cache.rs"
    ));

    pub fn page_cost<T>(bytes: usize) -> usize {
        PageCache::<T>::SLOT_BYTES + bytes
    }

    pub fn output_cost<T: Clone>(bytes: usize) -> usize {
        OutputCache::<T>::SLOT_BYTES + OutputCache::<T>::STORAGE + bytes
    }

    pub fn retained<T>(cache: &PageCache<T>) -> usize {
        cache.retained
    }
}

use cache::{output_cost, page_cost, retained, OutputCache, PageCache};
use std::cell::RefCell;
use std::sync::Arc;

#[test]
fn sparse_hits_promote_through_shared_borrows_and_release_lru_entries() {
    let unit = page_cost::<usize>(16);
    let pages = RefCell::new(PageCache::new(3 * unit));
    for page in [1, usize::MAX, 5] {
        pages.borrow_mut().insert(page, page, 16);
    }
    {
        let first = pages.borrow();
        assert_eq!(first.get(1), Some(&1));
        assert_eq!(pages.borrow().get(usize::MAX), Some(&usize::MAX));
        assert_eq!(first.get(0), None);
    }
    let mut pages = pages.into_inner();
    // 5, 1, MAX 순서에서 두 칸을 회수한다.
    pages.insert(7, 7, unit + 16);
    assert_eq!(pages.get(1), None);
    assert_eq!(pages.get(5), None);
    assert_eq!(pages.get(usize::MAX), Some(&usize::MAX));
    assert_eq!(retained(&pages), 3 * unit);
    pages.remove_from(8);
    assert_eq!(pages.iter().collect::<Vec<_>>(), vec![(7, &7)]);
    assert_eq!(retained(&pages), 2 * unit);
    pages.insert(7, 8, 16);
    assert_eq!(pages.get(7), Some(&8));
    assert_eq!(retained(&pages), unit);
    pages.insert(7, 9, usize::MAX);
    assert_eq!(pages.get(7), None);
    assert_eq!(retained(&pages), 0);
}

#[test]
fn page_count_limit_reduces_retention_without_removing_the_byte_budget() {
    let unit = page_cost::<usize>(16);
    let mut pages = PageCache::new(3 * unit);
    for page in 0..3 {
        pages.insert(page, page, 16);
    }
    assert_eq!(pages.get(0), Some(&0));
    pages.set_max_pages(2);
    assert!(pages.get(1).is_none());
    pages.insert(3, 3, 16);
    assert!(pages.get(2).is_none());
    assert_eq!(retained(&pages), 2 * unit);
    pages.clear();
    for page in 4..7 {
        pages.insert(page, page, 16);
    }
    assert!(pages.get(4).is_none());
    pages.set_max_pages(0);
    pages.insert(7, 7, 16);
    assert_eq!(retained(&pages), 3 * unit);
    pages.insert(8, 8, 16);
    assert!(pages.get(5).is_none());
    assert_eq!(retained(&pages), 3 * unit);
}

#[test]
fn cell_patch_recharges_changed_children_without_mutating_a_borrowed_tree() {
    let unit = page_cost::<Arc<String>>(3);
    let mut pages = PageCache::new(2 * unit);
    let borrowed = Arc::new("abc".to_owned());
    pages.insert(0, Arc::clone(&borrowed), 3);
    pages.insert(1, Arc::new("def".to_owned()), 3);
    let result = pages.edit(0, |entry| {
        let old = entry.len();
        Arc::make_mut(entry).push('!');
        Some((entry.len(), old, entry.len()))
    });
    assert_eq!(result, Some(4));
    assert_eq!(borrowed.as_str(), "abc");
    assert_eq!(pages.get(0).unwrap().as_str(), "abc!");
    assert_eq!(pages.get(1), None);
    assert_eq!(retained(&pages), unit + 1);
    assert_eq!(pages.edit(0, |_| Some((true, 4, usize::MAX))), Some(true));
    assert!(pages.get(0).is_none());
    assert_eq!(retained(&pages), 0);
}

#[test]
fn output_fingerprints_keep_four_variants_and_refund_only_removed_payloads() {
    let unit = output_cost::<String>(4);
    let mut pages = OutputCache::new(3 * unit);
    for page in 0..3 {
        for key in 0..5 {
            pages.insert_variant(page, key, &key.to_string(), 1);
        }
        assert_eq!(pages.get_variant(page, 0), None);
    }
    assert_eq!(retained(&pages), 3 * unit);
    pages.remove(1);
    pages.retain_from(2, |key| key != 2);
    assert_eq!(pages.get_variant(0, 2).as_deref(), Some("2"));
    assert_eq!(pages.get_variant(2, 2), None);
    assert_eq!(pages.get_variant(2, 4).as_deref(), Some("4"));
    assert_eq!(retained(&pages), 2 * unit - 1);
    pages.retain_from(2, |_| false);
    assert_eq!(retained(&pages), unit);
    pages.clear();
    assert_eq!(retained(&pages), 0);
    pages.insert_variant(9, 4, &"new".to_owned(), 3);
    assert_eq!(pages.get_variant(9, 4).as_deref(), Some("new"));
}

#[test]
fn oversized_replacement_drops_only_the_stale_key_and_does_not_clone() {
    #[derive(Debug, PartialEq)]
    struct Payload(u8);

    impl Clone for Payload {
        fn clone(&self) -> Self {
            assert_ne!(self.0, 99, "oversized values must not be cloned");
            Self(self.0)
        }
    }

    let mut pages = OutputCache::new(output_cost::<Payload>(10));
    pages.insert_variant(1, 1, &Payload(1), 4);
    pages.insert_variant(1, 2, &Payload(2), 6);
    pages.insert_variant(1, 1, &Payload(99), 11);
    assert_eq!(pages.get_variant(1, 1), None);
    assert_eq!(pages.get_variant(1, 2), Some(Payload(2)));
    assert_eq!(retained(&pages), output_cost::<Payload>(6));
    pages.insert_variant(1, 3, &Payload(3), 5);
    assert_eq!(pages.get_variant(1, 2), None);
    assert_eq!(pages.get_variant(1, 3), Some(Payload(3)));
    pages.insert_variant(1, 3, &Payload(99), usize::MAX);
    assert_eq!(retained(&pages), 0);
    pages.insert_variant(1, 3, &Payload(4), 10);
    assert_eq!(pages.get_variant(1, 3), Some(Payload(4)));
    let mut disabled = OutputCache::new(0);
    disabled.insert_variant(usize::MAX, 0, &Payload(99), 1);
    assert_eq!(retained(&disabled), 0);
}
