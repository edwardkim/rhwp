//! 관계형 회귀. 같은 쪽의 고정 격자 직접 재생과 세션 타일의 RGBA 바이트를 대조한다.
//! 주석 갱신 2026-12-14T12:37:46+09:00.
//! 직전 변경 2026-12-14T00:18:40+09:00, de6f9d5a89265adbbe08e998dffc178d25f12bf2.
//! 빈 문서에 그린 도형과 저장소 합성 글꼴의 타일 재사용 계약을 검사한다.
//! 실제 문서의 조판 좌표를 고정하지 않으므로 한컴 PDF 대비 raw 측정은 해당하지 않는다.
//! 근거는 mydocs/tech/native_skia_region.md 및 tests/fixtures/fonts/RHWPHostFixture.LICENSE.md.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::native_host::region_cache::DEFAULT_REGION_CACHE_BYTES;
use rhwp::native_host::{NativeDocumentSession, MAX_FRAME_PIXELS};
use rhwp::paint::RenderProfile;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::raster_pixels::RasterRegion;
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::DocumentCore;

fn compare_tiles(
    session: &NativeDocumentSession,
    direct: &SkiaLayerRenderer,
    region: RasterRegion,
    scale: f64,
    hits: u64,
    misses: u64,
) {
    // The direct API replays into each guarded tile. A full-page crop has a
    // different device origin and is not the reference for this contract.
    let tree = session
        .document()
        .build_page_layer_tree_shared_with_profile(0, RenderProfile::Screen)
        .unwrap();
    let expected = direct
        .render_tiled_region_pixels_with_options(
            &tree,
            region,
            RasterRenderOptions {
                scale,
                max_pixels: MAX_FRAME_PIXELS,
                transparent: false,
                ..Default::default()
            },
        )
        .unwrap();
    let before = session.region_cache_stats();
    let frame = session.render_tiled_region(0, region, scale).unwrap();
    let after = session.region_cache_stats();
    assert_eq!(
        (frame.origin_x, frame.origin_y),
        (expected.origin_x, expected.origin_y)
    );
    let (actual, reference) = (&frame.pixels, &expected.pixels);
    actual.validate().unwrap();
    reference.validate().unwrap();
    assert_eq!(actual.width, reference.width);
    assert_eq!(actual.height, reference.height);
    assert_eq!(actual.stride, reference.stride);
    assert_eq!(actual.format, reference.format);
    assert_eq!(actual.color_space, reference.color_space);
    assert_eq!(actual.dpi, reference.dpi);
    assert_eq!(actual.bytes.len(), reference.bytes.len());
    assert!(
        reference
            .bytes
            .chunks_exact(4)
            .any(|px| px[..3] != [255; 3]),
        "empty reference for {region:?} at {scale}"
    );
    for (index, (got, want)) in actual
        .bytes
        .chunks(4)
        .zip(reference.bytes.chunks(4))
        .enumerate()
    {
        if got != want {
            let x = frame.origin_x + (index * 4 % actual.stride / 4) as i32;
            let y = frame.origin_y + (index * 4 / actual.stride) as i32;
            panic!("RGBA mismatch at ({x}, {y}) for {region:?} at {scale}, session {got:?}, direct {want:?}");
        }
    }
    assert_eq!(
        (
            after.tile_hits - before.tile_hits,
            after.tile_misses - before.tile_misses
        ),
        (hits, misses),
        "tile lookups for {region:?} at {scale}"
    );
    assert_eq!(after.tile_replays - before.tile_replays, misses);
    assert!(after.retained_bytes <= DEFAULT_REGION_CACHE_BYTES);
}

#[test]
fn shape_tiles_match_direct_replay_across_the_grid_corner_and_zoom_changes() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    // An ellipse outline and a diagonal across the two grid axes. Both use
    // paper-relative positions so their coverage is independent of text metrics.
    for kind in ["ellipse", "line"] {
        core.create_shape_control_native(
            0,
            0,
            0,
            24_000,
            24_000,
            22_525,
            22_525,
            false,
            "InFrontOfText",
            kind,
            false,
            false,
            &[],
        )
        .unwrap();
    }
    let session = NativeDocumentSession::from_core(core);
    let direct = SkiaLayerRenderer::new().with_cache_limits(0, 0);
    let view = RasterRegion {
        x: 279.625,
        y: 279.25,
        width: 370.125,
        height: 373.625,
    };
    for scale in [1.0, 1.125] {
        compare_tiles(&session, &direct, view, scale, 0, 4);
        let seam = RasterRegion {
            x: (512.0 - 2.75) / scale,
            width: 5.5 / scale,
            ..view
        };
        compare_tiles(&session, &direct, seam, scale, 4, 0);
    }
    // Both scales fit in the default session budget.
    compare_tiles(&session, &direct, view, 1.0, 4, 0);
}

fn text_session(format: Option<&str>) -> (NativeDocumentSession, SkiaLayerRenderer) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let text = "A가".repeat(36);
    core.insert_text_native(0, 0, 0, &text).unwrap();
    if let Some(format) = format {
        core.apply_char_format_native(0, 0, 0, text.chars().count(), format)
            .unwrap();
    }
    let substitutions: std::collections::BTreeMap<_, _> = core
        .document()
        .doc_info
        .font_faces
        .iter()
        .flatten()
        .map(|font| (font.name.clone(), "RHWP Host Fixture"))
        .collect();
    let environment = FontEnvironment::from_json(
        &serde_json::json!({
            "id": "issue-10279-tile-text",
            "substitutions": substitutions,
        })
        .to_string(),
    )
    .unwrap();
    let font = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/fonts/RHWPHostFixture-Regular.ttf");
    let direct = SkiaLayerRenderer::new()
        .try_with_font_data(&[std::fs::read(&font).unwrap()])
        .unwrap()
        .with_cache_limits(0, 0);
    let mut session = NativeDocumentSession::from_core(core);
    session
        .set_font_sources(&[font], Some(environment))
        .unwrap();

    (session, direct)
}

#[test]
fn growing_text_window_matches_direct_replay_with_one_warm_tile() {
    let (session, direct) = text_session(None);
    let left = RasterRegion {
        x: 0.5,
        y: 0.75,
        width: 340.25,
        height: 245.625,
    };
    let wide = RasterRegion {
        width: 640.5,
        ..left
    };
    compare_tiles(&session, &direct, left, 1.25, 0, 1);
    compare_tiles(&session, &direct, wide, 1.25, 1, 1);
    compare_tiles(&session, &direct, wide, 1.25, 2, 0);
}

#[test]
fn outlined_text_keeps_the_device_pixel_stroke_floor_across_zoom_changes() {
    let (session, direct) = text_session(Some(r#"{"outlineType":1}"#));
    let region = RasterRegion {
        x: 0.5,
        y: 0.75,
        width: 340.25,
        height: 245.625,
    };
    // Begin at 1x to populate the page recording. Reusing the pen chosen
    // there would scale its one-device-pixel minimum along with the glyphs.
    compare_tiles(&session, &direct, region, 1.0, 0, 1);
    compare_tiles(&session, &direct, region, 0.75, 0, 1);
    compare_tiles(&session, &direct, region, 2.0, 0, 2);
    compare_tiles(&session, &direct, region, 2.0, 2, 0);
}

#[test]
fn synthetic_bold_matches_direct_tiles_at_initial_and_changed_scales() {
    let region = RasterRegion {
        x: 0.5,
        y: 0.75,
        width: 340.25,
        height: 245.625,
    };
    // The fixture supplies only a regular face. A 1x recording would bake
    // the one-pixel stroke floor into the very first non-1x request.
    for scales in [[(0.75, 1), (2.0, 2)], [(2.0, 2), (0.75, 1)]] {
        let (session, direct) = text_session(Some(r#"{"bold":true}"#));
        for (scale, tiles) in scales {
            compare_tiles(&session, &direct, region, scale, 0, tiles);
            compare_tiles(&session, &direct, region, scale, tiles, 0);
        }
        let stats = session.region_cache_stats();
        assert_eq!(stats.tile_tree_replays, 2);
        assert_eq!(stats.picture_hits, 0);
    }
}
