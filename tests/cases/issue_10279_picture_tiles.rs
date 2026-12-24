//! 관계형 · #10279. 쪽 트리의 재생과 완성된 타일 수를 별도로 대조한다.
//! 주석 갱신 2026-12-24. 합성 문서와 samples/exam_kor.hwp, 시간 임계값 없음.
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

fn pages_of_bold_text(pages: u32) -> NativeDocumentSession {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    for page in 0..pages as usize {
        core.insert_text_native(0, page, 0, "쪽마다 따로 기록하는 굵은 글자")
            .unwrap();
        core.apply_char_format_native(0, page, 0, 17, r#"{"bold":true}"#)
            .unwrap();
        if page + 1 < pages as usize {
            core.insert_page_break_native(0, page, 17).unwrap();
        }
    }
    assert_eq!(core.page_count(), pages);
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

/// 앱이 하나씩 요청하는 화면 타일 가운데 쪽 안에 온전히 드는 것.
fn display_tiles(scale: f64) -> Vec<RasterRegion> {
    let step = 512. / scale;
    (0..(1100. / step) as usize)
        .flat_map(|row| (0..(780. / step) as usize).map(move |column| (column, row)))
        .map(|(column, row)| RasterRegion {
            x: column as f64 * step,
            y: row as f64 * step,
            width: step,
            height: step,
        })
        .collect()
}

/// 여백까지 온전한 타일 네 개. 이 한도를 다 채우면 기록이 들어갈 자투리가 없다.
const FOUR_TILES: usize = 4 * 516 * 516 * 4;

fn show_tile(session: &NativeDocumentSession, page: u32, tile: RasterRegion, scale: f64) {
    session
        .render_tiled_region_cancellable(page, tile, scale, || true)
        .unwrap()
        .unwrap();
}

#[test]
fn a_full_pixel_cache_keeps_the_recording_of_the_page_being_filled() {
    let session = pages_of_bold_text(1);
    let direct = pages_of_bold_text(1);
    direct.set_region_cache_limit(0).unwrap();
    let limit = FOUR_TILES;
    session.set_region_cache_limit(limit).unwrap();
    // 굵은 글자는 배율마다 따로 기록되므로 확대할 때 한 번만 다시 기록해야 한다.
    for (index, scale) in [3., 4.].into_iter().enumerate() {
        let tiles = display_tiles(scale);
        for tile in tiles.iter().filter(|tile| tile.x > 0. && tile.y > 0.) {
            let frame = session
                .render_tiled_region_cancellable(0, *tile, scale, || true)
                .unwrap()
                .unwrap();
            let expected = direct
                .render_tiled_region_cancellable(0, *tile, scale, || true)
                .unwrap()
                .unwrap();
            assert!(frame.pixels.bytes == expected.pixels.bytes, "{tile:?}");
            let stats = session.region_cache_stats();
            assert!(stats.retained_bytes <= limit);
        }
        let stats = session.region_cache_stats();
        assert!(stats.tile_evictions > 0, "the request must overflow");
        assert_eq!(stats.tile_tree_replays, index as u64 + 1);
        assert!(stats.picture_retained_bytes > 0);
    }
}

#[test]
fn pages_shown_together_are_each_recorded_once() {
    // 4K 창에 A4를 100%로 펴면 열두 쪽까지 한 화면에 든다.
    let pages = 12;
    let session = pages_of_bold_text(pages);
    let tiles = display_tiles(1.);
    for tile in &tiles {
        for page in 0..pages {
            show_tile(&session, page, *tile, 1.);
        }
    }
    let stats = session.region_cache_stats();
    assert!(stats.tile_evictions > 0, "the request must overflow");
    assert_eq!(stats.tile_tree_replays, u64::from(pages));
    assert_eq!(
        stats.picture_hits,
        (tiles.len() as u64 - 1) * u64::from(pages)
    );
}

/// 둘째, 셋째, 넷째 쪽의 그림 기록은 각각 약 4MB이고 다섯째 쪽은 약 8.0MB다.
fn pages_with_large_pictures() -> NativeDocumentSession {
    let bytes = std::fs::read("samples/exam_kor.hwp").unwrap();
    NativeDocumentSession::open_bytes(&bytes, None).unwrap()
}

#[test]
fn a_recording_may_use_all_the_room_that_tiles_leave() {
    let session = pages_with_large_pictures();
    let limit = 6 * 1024 * 1024;
    session.set_region_cache_limit(limit).unwrap();
    let tiles = display_tiles(1.);
    show_tile(&session, 1, tiles[0], 1.);
    let first = session.region_cache_stats();
    assert!(
        first.picture_retained_bytes > limit / 2,
        "the recording must be larger than its own share"
    );
    show_tile(&session, 1, tiles[1], 1.);
    let stats = session.region_cache_stats();
    assert_eq!((stats.tile_tree_replays, stats.picture_hits), (1, 1));
}

#[test]
fn recordings_and_tiles_stay_within_one_and_a_half_limits() {
    let session = pages_with_large_pictures();
    let limit = 8 * 1024 * 1024;
    session.set_region_cache_limit(limit).unwrap();
    for tile in display_tiles(1.) {
        for page in 1..=3 {
            show_tile(&session, page, tile, 1.);
            let stats = session.region_cache_stats();
            assert!(stats.retained_bytes <= limit);
            assert!(stats.retained_bytes + stats.picture_retained_bytes <= limit + limit / 2);
        }
    }
    let stats = session.region_cache_stats();
    assert!(
        stats.tile_tree_replays > 3,
        "the three recordings must not all fit"
    );
}

#[test]
fn a_recording_too_large_to_keep_leaves_the_other_pages_alone() {
    // 다섯째 쪽의 기록은 타일 하나와 함께 8MiB에 들어가지 않고, 둘째 쪽의 기록은 한도의 절반 안에 든다.
    let session = pages_with_large_pictures();
    let tiles = display_tiles(1.);
    for tile in &tiles {
        for page in [1, 4] {
            show_tile(&session, page, *tile, 1.);
        }
    }
    let stats = session.region_cache_stats();
    assert_eq!(stats.picture_hits, tiles.len() as u64 - 1);
    assert_eq!(stats.tile_tree_replays, 1 + tiles.len() as u64);
}

#[test]
fn recordings_never_push_tiles_out() {
    // 앱은 글자를 치면 바뀌지 않은 쪽의 타일도 다시 요청하고, 배율을 되돌리면 전의 타일을
    // 요청한다. 네 쪽의 타일이 한도를 꼭 채울 때 기록 때문에 타일을 지우면 매번 다시 그린다.
    let tile = RasterRegion {
        x: 512. / 3.,
        y: 512. / 3.,
        width: 512. / 3.,
        height: 512. / 3.,
    };
    for one_by_one in [true, false] {
        let session = pages_of_bold_text(4);
        session.set_region_cache_limit(FOUR_TILES).unwrap();
        for _ in 0..3 {
            for page in 0..4 {
                if one_by_one {
                    show_tile(&session, page, tile, 3.);
                } else {
                    session.render_tiled_region(page, tile, 3.).unwrap();
                }
            }
        }
        let stats = session.region_cache_stats();
        assert_eq!(stats.retained_bytes, FOUR_TILES);
        assert_eq!((stats.tile_replays, stats.tile_evictions), (4, 0));
        assert_eq!(stats.tile_hits, 8);
    }
}

#[test]
fn a_region_larger_than_the_cache_is_recorded_once() {
    let session = pages_of_bold_text(1);
    session.set_region_cache_limit(FOUR_TILES).unwrap();
    // 온전한 타일 여섯 개라 요청할 때마다 모두 다시 그린다.
    let region = RasterRegion {
        x: 256.,
        y: 256.,
        width: 512.,
        height: 768.,
    };
    let first = session.render_tiled_region(0, region, 2.).unwrap();
    let cold = session.region_cache_stats();
    assert_eq!((cold.tile_replays, cold.tile_evictions), (6, 2));
    let second = session.render_tiled_region(0, region, 2.).unwrap();
    assert!(first.pixels.bytes == second.pixels.bytes);
    let stats = session.region_cache_stats();
    assert_eq!((stats.tile_replays, stats.tile_tree_replays), (12, 1));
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
