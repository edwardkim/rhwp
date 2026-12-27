//! 관계형 — #10262 불변 쪽의 색인과 내용 키 수명, 모드 전환과 캐시 비우기를 검사한다.
//! 주석 갱신 2026-12-23 03:33 KST
//! 합성 문서를 같은 렌더러로 재생해 비교한다. 한컴 PDF와의 실물 시각 측정은 비해당이다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::diagnostics::perf_counters::{thread_skia_content_digests, thread_skia_replay_indexes};
use rhwp::native_host::NativeDocumentSession;
use rhwp::paint::RenderProfile;
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::raster_pixels::RasterRegion;
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::DocumentCore;

fn session() -> NativeDocumentSession {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.create_header_footer_native(0, true, 0).unwrap();
    core.insert_text_in_header_footer_native(0, true, 0, 0, 0, "Header")
        .unwrap();
    core.insert_text_native(0, 0, 0, "Page A").unwrap();
    let mut document = core.document().clone();
    document.sections.push(document.sections[0].clone());
    core.set_document(document);
    core.insert_text_native(1, 0, 0, "Page B + ").unwrap();
    NativeDocumentSession::from_core(core)
}

#[test]
fn shared_page_reuses_content_across_scale_but_not_across_replacement_or_clear() {
    let session = session();
    let start = thread_skia_replay_indexes();
    let before = thread_skia_content_digests();
    let page = session.render_page(0, 1.0).unwrap();
    let cold = thread_skia_content_digests();
    assert!(cold > before, "header must exercise static picture caching");
    let warm = session.render_page(0, 1.0).unwrap();
    assert_eq!(page.pixels.bytes, warm.pixels.bytes);
    assert!(session.cache_stats().pictures.hits > 0);
    let zoomed = session.render_page(0, 0.5).unwrap();
    assert_ne!(zoomed.pixels.width, page.pixels.width);
    assert_eq!(thread_skia_content_digests(), cold);
    assert_eq!(thread_skia_replay_indexes() - start, 1);
    let other = session.render_page(1, 1.0).unwrap();
    assert_ne!(page.pixels.bytes, other.pixels.bytes);
    assert_eq!(
        session.render_page(0, 1.0).unwrap().pixels.bytes,
        page.pixels.bytes
    );
    assert_eq!(thread_skia_replay_indexes() - start, 3);
    session.clear_caches();
    assert_eq!(
        session.render_page(0, 0.5).unwrap().pixels.bytes,
        zoomed.pixels.bytes
    );
    assert_eq!(thread_skia_replay_indexes() - start, 4);
}

#[test]
fn tile_proofs_extend_the_page_index_and_all_hits_skip_preparation() {
    let session = session();
    let region = RasterRegion {
        x: 0.,
        y: 0.,
        width: 32.,
        height: 32.,
    };
    let start = thread_skia_replay_indexes();
    let page = session.render_page(0, 1.0).unwrap();
    assert_eq!(thread_skia_replay_indexes() - start, 1);
    // 쪽 색인에는 타일용 그림 증명이 없어 새로 만들고, 타일 색인은 쪽 재생에도 쓴다.
    let first = session.render_tiled_region(0, region, 1.0).unwrap();
    assert_eq!(thread_skia_replay_indexes() - start, 2);
    session
        .render_tiled_region(0, RasterRegion { x: 545., ..region }, 1.0)
        .unwrap();
    assert_eq!(
        session.render_page(0, 1.0).unwrap().pixels.bytes,
        page.pixels.bytes
    );
    let hit = session.render_tiled_region(0, region, 1.0).unwrap();
    assert_eq!(first.pixels.bytes, hit.pixels.bytes);
    session.render_tiled_region(0, region, 1.5).unwrap();
    assert_eq!(thread_skia_replay_indexes() - start, 2);
}

#[test]
fn borrowed_trees_are_rechecked_even_at_the_same_address() {
    let session = session();
    let mut tree = session
        .document()
        .build_page_layer_tree_with_profile(0, RenderProfile::Screen)
        .unwrap();
    let renderer = SkiaLayerRenderer::new();
    let start = thread_skia_replay_indexes();
    let first = renderer
        .render_pixels_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    let replacement = session
        .document()
        .build_page_layer_tree_with_profile(1, RenderProfile::Screen)
        .unwrap();
    // A root transplanted without the matching source table must be rejected.
    tree.root = replacement.root.clone();
    assert!(renderer
        .render_pixels_with_options(&tree, RasterRenderOptions::default())
        .is_err());
    tree = replacement;
    let second = renderer
        .render_pixels_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    assert_ne!(first.bytes, second.bytes);
    assert_eq!(thread_skia_replay_indexes() - start, 2);
}
