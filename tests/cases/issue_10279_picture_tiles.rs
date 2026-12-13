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

#[test]
fn neighboring_requests_reuse_the_recording_until_clear_or_pressure() {
    let session = sample();
    let small = RasterRegion {
        width: 10.,
        height: 10.,
        ..window()
    };
    session.render_tiled_region(0, small, 1.).unwrap();
    let first = session.region_cache_stats();
    assert_eq!(first.tile_tree_replays, 1);
    assert!(first.picture_retained_bytes > 0);
    session
        .render_tiled_region(0, RasterRegion { x: 600., ..small }, 1.)
        .unwrap();
    let next = session.region_cache_stats();
    assert_eq!(
        (next.picture_hits, next.tile_tree_replays, next.tile_replays),
        (1, 1, 2)
    );
    assert!(
        next.retained_bytes + next.picture_retained_bytes
            <= rhwp::native_host::region_cache::DEFAULT_REGION_CACHE_BYTES
    );
    session.clear_caches();
    assert_eq!(session.region_cache_stats().picture_retained_bytes, 0);
    session
        .set_region_cache_limit(first.retained_bytes)
        .unwrap();
    session.render_tiled_region(0, small, 1.).unwrap();
    let limited = session.region_cache_stats();
    assert_eq!(limited.picture_retained_bytes, 0);
    assert_eq!(limited.tile_entries, 1);
    session.set_region_cache_limit(0).unwrap();
    session.render_tiled_region(0, window(), 1.).unwrap();
    let off = session.region_cache_stats();
    assert_eq!((off.retained_bytes, off.picture_retained_bytes), (0, 0));
    assert_eq!(off.tile_tree_replays, limited.tile_tree_replays + 1);
}

#[test]
fn speculative_neighbor_is_not_admitted_after_cancel() {
    let session = sample();
    let mut polls = 0;
    let frame = session
        .render_tiled_region_cancellable(0, window(), 1., || {
            polls += 1;
            polls < 3
        })
        .unwrap();
    assert!(frame.is_none());
    let partial = session.region_cache_stats();
    assert_eq!(partial.tile_entries, 1);
    assert_eq!(partial.tile_replays, 1);
    assert_eq!(partial.tile_tree_replays, 1);
    let frame = session.render_tiled_region(0, window(), 1.).unwrap();
    let complete = session.region_cache_stats();
    assert_eq!(complete.tile_hits, 1);
    assert_eq!(complete.tile_replays, 4);
    assert_eq!(complete.tile_tree_replays, 1);
    assert!(complete.parallel_tile_pairs <= 2);
    let reference = sample().render_tiled_region(0, window(), 1.).unwrap();
    assert!(frame.pixels.bytes == reference.pixels.bytes);
    eprintln!(
        "speculative tile pairs before and after retry: {} -> {}",
        partial.parallel_tile_pairs, complete.parallel_tile_pairs
    );
}

#[test]
fn plain_text_picture_survives_zoom_and_preserves_direct_pixels() {
    use rhwp::paint::RenderProfile;
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    use rhwp::renderer::skia::SkiaLayerRenderer;

    let session = sample();
    let tree = session
        .document()
        .build_page_layer_tree_shared_with_profile(0, RenderProfile::Screen)
        .unwrap();
    let direct = SkiaLayerRenderer::new();
    for scale in [1.25, 0.75, 1.] {
        let frame = session.render_tiled_region(0, window(), scale).unwrap();
        let expected = direct
            .render_tiled_region_pixels_with_options(
                &tree,
                window(),
                RasterRenderOptions {
                    scale,
                    transparent: false,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(expected.pixels.bytes == frame.pixels.bytes, "zoom {scale}");
        assert_eq!(session.region_cache_stats().tile_tree_replays, 1);
    }
}

#[test]
fn preview_returns_only_a_fully_cached_lower_grid() {
    let session = sample();
    let small = RasterRegion {
        width: 32.,
        height: 32.,
        ..window()
    };
    assert!(session
        .cached_tiled_preview(0, window(), 2.)
        .unwrap()
        .is_none());
    let lower = session.render_tiled_region(0, window(), 0.5).unwrap();
    let higher = session.render_tiled_region(0, small, 1.).unwrap();
    let before = session.region_cache_stats();
    for (region, scale, reference) in [(window(), 0.5, lower), (small, 1., higher)] {
        let (actual, preview) = session
            .cached_tiled_preview(0, region, 2.)
            .unwrap()
            .unwrap();
        assert_eq!(actual, scale);
        assert_eq!(preview.revision, reference.revision);
        assert_eq!(preview.font_generation, reference.font_generation);
        assert!(preview.pixels.bytes == reference.pixels.bytes);
    }
    assert!(session
        .cached_tiled_preview(0, small, 0.5)
        .unwrap()
        .is_none());
    let after = session.region_cache_stats();
    assert_eq!(before.tile_replays, after.tile_replays);
    assert_eq!(before.tile_tree_replays, after.tile_tree_replays);
    session.clear_caches();
    assert!(session
        .cached_tiled_preview(0, small, 2.)
        .unwrap()
        .is_none());
}
