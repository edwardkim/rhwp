//! 관계형. DOM 없이 Canvas2D의 그림 키, 용량 계산, LRU와 대기 수명을 검증한다.
//! 시각 측정 비해당. 실제 픽셀과 비동기 로딩은 별도 브라우저 검사 대상이다.
//! 근거 mydocs/working/task_m100_10360_stage3.md. 주석 갱신 2026-12-16T19:07:33+09:00.
//! 직전 파일 커밋 2026-12-16T11:01:40+09:00 (`bff0c5e2481`).

use std::rc::Rc;

mod image_cache {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/renderer/web_canvas/image_cache.rs"
    ));
}

use image_cache::{browser_bytes, rgba_bytes, ImageCache, Source};

#[test]
fn a_source_digest_is_bound_to_all_the_borrowed_bytes() {
    let mut bytes = vec![1; 8192];
    let key = {
        let source = Source::new(&bytes);
        assert_eq!(source.key(), *blake3::hash(source.bytes()).as_bytes());
        assert_eq!(source.key(), Source::new(&bytes.clone()).key());
        source.key()
    };
    bytes[234] = 2;
    assert_ne!(Source::new(&bytes).key(), key);
}

#[test]
fn reaching_two_hundred_entries_only_evicts_the_least_recently_used() {
    let mut cache = ImageCache::new(200, 200);
    for id in 0u8..200 {
        cache.insert([id; 32], id, 1);
    }
    assert_eq!(cache.get([0; 32]), Some(0));
    cache.insert([200; 32], 200, 1);
    assert_eq!(cache.get([1; 32]), None);
    assert_eq!(cache.get([0; 32]), Some(0));
    for id in 2..=200 {
        assert_eq!(cache.get([id; 32]), Some(id));
    }
}

#[test]
fn decoded_budget_evicts_only_as_needed_and_preserves_live_handles() {
    let mut cache = ImageCache::new(10, 24);
    for id in 0u8..3 {
        cache.insert([id; 32], Rc::new(id), rgba_bytes(2, 1).unwrap());
    }
    let live = cache.get([0; 32]).unwrap();
    cache.insert([3; 32], Rc::new(3), rgba_bytes(2, 2).unwrap());
    assert!(cache.get([1; 32]).is_none());
    assert!(cache.get([2; 32]).is_none());
    assert!(Rc::ptr_eq(&live, &cache.get([0; 32]).unwrap()));
    cache.insert([4; 32], Rc::new(4), usize::MAX);
    assert!(cache.get([4; 32]).is_none());
    assert!(cache.get([3; 32]).is_some());
    cache.remove([0; 32]);
    assert_eq!(Rc::strong_count(&live), 1);
    assert_eq!(*live, 0);
}

#[test]
fn pending_decode_is_reweighted_when_dimensions_become_known() {
    let mut cache = ImageCache::new(4, 48);
    let key = [1; 32];
    cache.insert([0; 32], "other", 16);
    cache.insert(key, "pending", browser_bytes(8, None, true, 48));
    assert_eq!(cache.get(key), Some("pending"));
    let ready = browser_bytes(8, Some((2, 2)), false, 48);
    assert_eq!(ready, 32);
    cache.insert(key, "ready", ready);
    assert_eq!(cache.get([0; 32]), Some("other"));
    assert_eq!(cache.get(key), Some("ready"));
    cache.insert(key, "oversized", browser_bytes(8, Some((9, 9)), false, 48));
    assert_eq!(cache.get(key), None);
    assert_eq!(cache.get([0; 32]), Some("other"));
    assert_eq!(browser_bytes(8, Some((9, 9)), true, 48), 48);
    assert!(browser_bytes(25, None, true, 48) > 48);
    assert!(browser_bytes(usize::MAX, None, true, 48) > 48);
    assert!(browser_bytes(8, Some((0, 0)), false, 48) > 48);
    assert_eq!(rgba_bytes(u32::MAX, u32::MAX), None);
}

#[test]
fn failed_decoder_markers_are_bounded_even_without_pixels() {
    let mut cache = ImageCache::new(2, 4);
    cache.insert([0; 32], None, 0);
    cache.insert([1; 32], Some("canvas"), 4);
    assert_eq!(cache.get([0; 32]), Some(None));
    assert_eq!(cache.get([1; 32]), Some(Some("canvas")));
    cache.insert([2; 32], None, 0);
    assert_eq!(cache.get([0; 32]), None);
    assert_eq!(cache.get([1; 32]), Some(Some("canvas")));
}

#[test]
fn a_raster_promotion_must_not_evict_another_pending_draw() {
    let mut cache = ImageCache::new(2, 48);
    for id in [0, 1] {
        cache.insert_pending([id; 32], "waiting", browser_bytes(8, None, true, 48));
    }
    cache.insert([0; 32], "first", browser_bytes(8, Some((3, 2)), false, 48));
    assert_eq!(cache.get([1; 32]), Some("waiting"));
    assert_eq!(cache.get([0; 32]), None);
    cache.insert([1; 32], "second", browser_bytes(8, Some((3, 2)), false, 48));
    assert_eq!(cache.get([1; 32]), Some("second"));
}

#[test]
fn pending_and_vector_handles_share_the_url_budget() {
    let mut cache = ImageCache::new(3, 32);
    for id in [0, 1] {
        cache.insert_pending([id; 32], "waiting", browser_bytes(8, None, true, 32));
    }
    for id in [0, 1] {
        assert_eq!(cache.get([id; 32]), Some("waiting"));
        cache.insert([id; 32], "vector", browser_bytes(8, None, false, 32));
    }
    assert_eq!(cache.get([0; 32]), Some("vector"));
    cache.insert_pending([2; 32], "waiting", 16);
    assert_eq!(cache.get([1; 32]), None);
    cache.insert_pending([3; 32], "waiting", 16);
    cache.insert_pending([4; 32], "waiting", 16);
    assert_eq!(cache.get([2; 32]), None);
    assert_eq!(cache.get([3; 32]), Some("waiting"));
    assert_eq!(cache.get([4; 32]), Some("waiting"));
}
