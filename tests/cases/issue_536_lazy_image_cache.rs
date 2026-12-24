//! 관계형 · #536. 복호를 미룬 그림의 캐시 비용과 캐시를 끈 렌더의 픽셀 일치를 검사한다.
//! 주석 갱신: 2026-12-24T07:02:28+09:00. 합성 그림만 쓰며 시간 임계값은 없다.
//! 실물 쪽의 조판 좌표를 고정하지 않으므로 한컴 Print 대비 raw 측정은 비해당이다.
//! 근거: bindings/README.md의 cacheStats 설명.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use image::ImageEncoder;
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::raster_pixels::RasterRegion;
use rhwp::renderer::render_tree::{BoundingBox, ImageNode};
use rhwp::renderer::skia::{NativeSkiaCacheUsage, SkiaLayerRenderer};

/// 압축하면 작고 복호하면 `side * side * 4` 바이트인 색 그림.
fn source(side: u32) -> image::RgbImage {
    image::RgbImage::from_fn(side, side, |x, y| {
        image::Rgb([(x / 8) as u8, (y / 8) as u8, ((x + y) / 16) as u8])
    })
}

fn jpeg(side: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut bytes)
        .write_image(&source(side), side, side, image::ExtendedColorType::Rgb8)
        .unwrap();
    bytes
}

fn png(side: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&source(side), side, side, image::ExtendedColorType::Rgb8)
        .unwrap();
    bytes
}

fn picture_page(bytes: Vec<u8>, size: f64, profile: RenderProfile) -> PageLayerTree {
    let bounds = BoundingBox::new(0.0, 0.0, size, size);
    let picture = PaintOp::image(bounds, ImageNode::new(1, Some(bytes)), None);
    let mut tree = PageLayerTree::new(size, size, LayerNode::leaf(bounds, None, vec![picture]));
    tree.profile = profile;
    tree
}

fn images(renderer: &SkiaLayerRenderer) -> NativeSkiaCacheUsage {
    renderer.cache_stats().images
}

#[test]
fn a_large_lazy_picture_is_reused_by_every_tile_under_a_smaller_byte_limit() {
    const SIDE: u32 = 1024;
    const LIMIT: usize = 1024 * 1024;
    for bytes in [jpeg(SIDE), png(SIDE)] {
        assert!(bytes.len() < LIMIT / 2 && LIMIT < (SIDE * SIDE * 4) as usize);
        let encoded = bytes.len();
        let tree = picture_page(bytes, f64::from(SIDE), RenderProfile::Screen);
        // 원본 크기로 놓아 축소 미리보기 없이 512픽셀 타일 네 장을 요청한다.
        let page = RasterRegion {
            x: 0.0,
            y: 0.0,
            width: f64::from(SIDE),
            height: f64::from(SIDE),
        };
        let draw = |renderer: &SkiaLayerRenderer| {
            renderer
                .render_tiled_region_pixels_with_options(
                    &tree,
                    page,
                    RasterRenderOptions::default(),
                )
                .unwrap()
                .pixels
        };
        let cached = SkiaLayerRenderer::new().with_cache_limits(8, LIMIT);
        let drawn = draw(&cached);
        let usage = images(&cached);
        assert_eq!((usage.misses, usage.hits), (1, 3), "타일마다 다시 복호함");
        assert_eq!((usage.entries, usage.skipped_oversized), (1, 0));
        // 압축 바이트와 항목 자체의 작은 고정 비용만 센다.
        assert!((encoded..encoded + 1024).contains(&usage.approximate_bytes));

        let uncached = SkiaLayerRenderer::new().with_cache_limits(0, 0);
        assert!(drawn.bytes == draw(&uncached).bytes);
        assert_eq!(images(&uncached).entries, 0);
        assert!(drawn
            .bytes
            .chunks_exact(4)
            .any(|px| px[..3] != drawn.bytes[..3]));
    }
}

#[test]
fn a_reduced_jpeg_preview_is_still_charged_for_its_decoded_pixels() {
    // 2048픽셀 원본을 256픽셀로 표시하면 512픽셀 미리보기를 미리 복호한다.
    let bytes = jpeg(2048);
    let preview = 512 * 512 * 4;
    assert!(bytes.len() < preview / 2);
    let tree = picture_page(bytes, 256.0, RenderProfile::Screen);
    let draw = |renderer: &SkiaLayerRenderer| {
        renderer
            .render_pixels_with_options(&tree, RasterRenderOptions::default())
            .unwrap()
            .bytes
    };
    let roomy = SkiaLayerRenderer::new().with_cache_limits(8, 2 * preview);
    let drawn = draw(&roomy);
    assert_eq!(images(&roomy).entries, 1);
    assert!(images(&roomy).approximate_bytes >= preview);

    let tight = SkiaLayerRenderer::new().with_cache_limits(8, preview);
    assert!(drawn == draw(&tight));
    let usage = images(&tight);
    assert_eq!((usage.entries, usage.skipped_oversized), (0, 1));
}

#[test]
fn a_device_sized_high_quality_picture_is_reused_when_the_page_is_drawn_again() {
    // 1400픽셀 PNG를 장치 크기 700픽셀로 미리 줄이는 고품질 경로다. 줄인
    // PNG도 압축 바이트로만 보관하므로 복호 크기보다 작은 한도에 들어간다.
    let bytes = png(1400);
    let limit = 700 * 700 * 4;
    assert!(bytes.len() < limit / 4);
    let tree = picture_page(bytes, 700.0, RenderProfile::HighQuality);
    let draw = |renderer: &SkiaLayerRenderer| {
        renderer
            .render_pixels_with_options(&tree, RasterRenderOptions::default())
            .unwrap()
            .bytes
    };
    let cached = SkiaLayerRenderer::new().with_cache_limits(8, limit);
    let first = draw(&cached);
    let cold = images(&cached);
    assert_eq!((cold.misses, cold.hits), (2, 0), "원본과 장치 크기 그림");
    assert_eq!((cold.entries, cold.skipped_oversized), (2, 0));
    let second = draw(&cached);
    let warm = images(&cached);
    assert_eq!((warm.misses, warm.hits), (2, 2));

    let uncached = draw(&SkiaLayerRenderer::new().with_cache_limits(0, 0));
    assert!(first == second);
    assert!(first == uncached);
}
