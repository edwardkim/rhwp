//! 관계형 · #10279. 쪽 트리의 재생과 완성된 타일 수를 별도로 대조한다.
//! 주석 갱신 2026-12-13. 합성 문서, 시간 임계값 없음.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::native_host::NativeDocumentSession;
use rhwp::renderer::raster_pixels::RasterRegion;
use rhwp::DocumentCore;

fn sample() -> NativeDocumentSession {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "한글 문서의 페이지 타일")
        .unwrap();
    NativeDocumentSession::from_core(core)
}

fn window() -> RasterRegion {
    RasterRegion {
        x: 0.,
        y: 0.,
        width: 768.,
        height: 960.,
    }
}

#[test]
fn four_cold_tiles_use_one_tree_replay_and_warm_tiles_use_none() {
    let session = sample();
    let first = session.render_tiled_region(0, window(), 1.).unwrap();
    let cold = session.region_cache_stats();
    assert_eq!((cold.tile_tree_replays, cold.tile_replays), (1, 4));
    let second = session.render_tiled_region(0, window(), 1.).unwrap();
    assert!(first.pixels.bytes == second.pixels.bytes);
    let warm = session.region_cache_stats();
    assert_eq!(warm.tile_hits, 4);
    assert_eq!(warm.tile_tree_replays, cold.tile_tree_replays);
    assert_eq!(warm.tile_replays, cold.tile_replays);
}
