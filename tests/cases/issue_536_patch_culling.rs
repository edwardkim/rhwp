//! 관계형·고정형: 편집 패치는 표면 밖의 그림과 셀을 건너뛰어도 컬링을 끈 재생과 픽셀이 같고 뒤이은 타일·쪽 재생과 색인을 함께 쓴다.
//! 주석 갱신: 2026-12-23 03:33 KST
//! 합성 문서의 Native 출력끼리 비교하며 문서 조판을 바꾸지 않는다. 한컴 PDF와의 실물 시각 측정은 비해당이다.
//! 고정형은 용지 좌표로 놓은 단색 PNG의 장치 픽셀 경계 검사뿐이다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::diagnostics::perf_counters::{thread_skia_content_digests, thread_skia_replay_indexes};
use rhwp::native_host::{NativeDocumentSession, NativeFrame};
use rhwp::paint::RenderProfile;
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::raster_pixels::RasterRegion;
use rhwp::renderer::skia::{SkiaLayerRenderer, SkiaTilePlan};
use rhwp::DocumentCore;

const SCALES: [f64; 3] = [1.0, 1.25, 2.0];
const HWPUNIT_PER_PX: i32 = 75;

/// 용지 기준 논리 픽셀의 [왼쪽, 위, 오른쪽, 아래]. 4의 배수라 세 배율 모두 정수 장치 픽셀에 놓인다.
type Edges = [i32; 4];
const PNG: Edges = [200, 640, 280, 700];
/// 배율 1에서 고정 타일의 가로·세로 경계를 모두 넘는다.
const JPEG: Edges = [440, 480, 560, 540];
/// 머리말 아래 첫 본문 줄과 그 아래 표를 각각 포함한다.
const TYPED_LINE: Edges = [80, 124, 400, 152];
const TABLE: Edges = [80, 200, 400, 320];

const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255; 4];

fn solid(format: image::ImageFormat) -> Vec<u8> {
    let mut encoded = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(2, 2, image::Rgb([0, 0, 255]))
        .write_to(&mut encoded, format)
        .unwrap();
    encoded.into_inner()
}

/// 머리말, 본문 한 줄, 반투명 그림을 담은 표, 용지에 놓은 PNG와 JPEG가 있는 한 쪽.
fn session() -> NativeDocumentSession {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.create_header_footer_native(0, true, 0).unwrap();
    core.insert_text_in_header_footer_native(0, true, 0, 0, 0, "Header")
        .unwrap();
    let line = "Typed line";
    core.insert_text_native(0, 0, 0, line).unwrap();
    core.split_paragraph_native(0, 0, line.len(), None).unwrap();
    for paragraph in 1..5 {
        core.split_paragraph_native(0, paragraph, 0, None).unwrap();
    }
    for ([left, top, right, bottom], format, extension) in [
        (PNG, image::ImageFormat::Png, "png"),
        (JPEG, image::ImageFormat::Jpeg, "jpg"),
    ] {
        core.insert_picture_overlay_native(
            0,
            0,
            0,
            &solid(format),
            ((right - left) * HWPUNIT_PER_PX) as u32,
            ((bottom - top) * HWPUNIT_PER_PX) as u32,
            2,
            2,
            extension,
            "",
            left * HWPUNIT_PER_PX,
            top * HWPUNIT_PER_PX,
        )
        .unwrap();
    }
    let table: serde_json::Value =
        serde_json::from_str(&core.create_table_native(0, 5, 0, 1, 1).unwrap()).unwrap();
    let [paragraph, control] =
        ["paraIdx", "controlIdx"].map(|key| table[key].as_u64().unwrap() as usize);
    let picture: serde_json::Value = serde_json::from_str(
        &core
            .insert_picture_in_cell_native(
                0,
                paragraph,
                0,
                &[(control, 0, 0)],
                &solid(image::ImageFormat::Png),
                3000,
                3000,
                2,
                2,
                "png",
                "",
                None,
                None,
            )
            .unwrap(),
    )
    .unwrap();
    // 투명도가 있는 그림은 범위 증명에서 제외되므로 셀의 빈 클립만이 이 그림을 건너뛰게 한다.
    core.set_cell_picture_properties_by_path_native(
        0,
        paragraph,
        &format!(r#"[{{"controlIdx":{control},"cellIdx":0,"cellParaIdx":0}}]"#),
        picture["controlIdx"].as_u64().unwrap() as usize,
        r#"{"transparency":50}"#,
    )
    .unwrap();
    let session = NativeDocumentSession::from_core(core);
    assert_eq!(session.document().page_count(), 1);
    session
}

/// 지정한 장치 픽셀 창과 정확히 일치하는 논리 영역. 양 끝을 안쪽으로 들여 배율 나눗셈의 반올림이 창을 넓히지 않게 한다.
fn device_region([left, top, right, bottom]: Edges, scale: f64) -> RasterRegion {
    let near = |edge: i32| (f64::from(edge) + 0.25) / scale;
    let far = |edge: i32| (f64::from(edge) - 0.25) / scale;
    RasterRegion {
        x: near(left),
        y: near(top),
        width: far(right) - near(left),
        height: far(bottom) - near(top),
    }
}

fn device_edges(edges: Edges, scale: f64) -> Edges {
    edges.map(|edge| (f64::from(edge) * scale) as i32)
}

fn patch(session: &NativeDocumentSession, edges: Edges, scale: f64) -> NativeFrame {
    let frame = session
        .render_patch(0, device_region(edges, scale), scale)
        .unwrap();
    assert_eq!(
        [
            frame.origin_x,
            frame.origin_y,
            frame.origin_x + frame.pixels.width,
            frame.origin_y + frame.pixels.height,
        ],
        edges
    );
    frame
}

fn image_lookups(session: &NativeDocumentSession) -> u64 {
    let images = session.cache_stats().images;
    images.hits + images.misses
}

#[test]
fn tile_sized_patches_match_replay_without_culling() {
    let session = session();
    let tree = session
        .document()
        .build_page_layer_tree_shared_with_profile(0, RenderProfile::Screen)
        .unwrap();
    let reference = SkiaLayerRenderer::new().with_viewport_culling(false);
    let step = SkiaTilePlan::TILE_SIZE;
    for scale in SCALES {
        let options = RasterRenderOptions {
            scale,
            transparent: false,
            ..Default::default()
        };
        let extent = |length: f64| (length * scale).ceil() as i32;
        for top in (0..extent(tree.page_height)).step_by(step as usize) {
            for left in (0..extent(tree.page_width)).step_by(step as usize) {
                // 창이 고정 타일 하나와 같으면 두 경로의 여백, 원점과 표면 크기도 같다.
                let tile = [left, top, left + step, top + step];
                let expected = reference
                    .render_tiled_region_pixels_with_options(
                        &tree,
                        device_region(tile, scale),
                        options,
                    )
                    .unwrap();
                let actual = patch(&session, tile, scale);
                assert!(
                    actual.pixels.bytes == expected.pixels.bytes,
                    "scale {scale}, tile {tile:?}"
                );
            }
        }
    }
}

#[test]
fn patch_beside_or_across_a_picture_edge_keeps_known_pixels() {
    let session = session();
    const DEPTH: i32 = 24;
    for scale in SCALES {
        let [left, top, right, bottom] = device_edges(PNG, scale);
        // 그림과 한 픽셀 겹침, 맞닿음, 한 픽셀 떨어짐, 컬링 여유보다 멀리 떨어짐.
        for overlap in [1, 0, -1, -DEPTH] {
            for edges in [
                [left + overlap - DEPTH, top, left + overlap, bottom],
                [right - overlap, top, right - overlap + DEPTH, bottom],
                [left, top + overlap - DEPTH, right, top + overlap],
                [left, bottom - overlap, right, bottom - overlap + DEPTH],
            ] {
                let frame = patch(&session, edges, scale);
                for (row, line) in frame.pixels.bytes.chunks(frame.pixels.stride).enumerate() {
                    for (column, pixel) in line.chunks_exact(4).enumerate() {
                        let (x, y) = (edges[0] + column as i32, edges[1] + row as i32);
                        let inside = (left..right).contains(&x) && (top..bottom).contains(&y);
                        assert_eq!(
                            pixel,
                            if inside { BLUE } else { WHITE },
                            "scale {scale}, patch {edges:?}, pixel ({x}, {y})"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn typed_line_patch_never_looks_up_pictures_outside_it() {
    for scale in SCALES {
        let session = session();
        let indexes = thread_skia_replay_indexes();
        patch(&session, device_edges(TYPED_LINE, scale), scale);
        assert_eq!(thread_skia_replay_indexes() - indexes, 1);
        assert_eq!(image_lookups(&session), 0, "scale {scale}");
        for picture in [TABLE, PNG, JPEG] {
            let before = image_lookups(&session);
            patch(&session, device_edges(picture, scale), scale);
            assert_eq!(
                image_lookups(&session) - before,
                1,
                "scale {scale}, {picture:?}"
            );
        }
    }
}

#[test]
fn tiles_or_page_after_a_patch_reuse_its_replay_index() {
    let step = SkiaTilePlan::TILE_SIZE;
    // 새 세션마다 색인과 내용 키의 증가량을 잰다. 완성된 쪽 래스터가 없어 두 요청 모두 재생한다.
    let work = |patch_first: bool, tiled: bool| {
        let session = session();
        let (indexes, digests) = (thread_skia_replay_indexes(), thread_skia_content_digests());
        if patch_first {
            patch(&session, [0, 0, step, TYPED_LINE[3]], 1.0);
            assert!(thread_skia_content_digests() > digests);
        }
        let region = device_region([0, 0, step, step], 1.0);
        let frame = if tiled {
            session.render_tiled_region(0, region, 1.0)
        } else {
            session.render_region(0, region, 1.0)
        }
        .unwrap();
        let work = (
            thread_skia_replay_indexes() - indexes,
            thread_skia_content_digests() - digests,
        );
        (work, frame.pixels.bytes)
    };
    for tiled in [true, false] {
        let (alone, expected) = work(false, tiled);
        assert_eq!(alone.0, 1, "tiled {tiled}");
        let (after_patch, actual) = work(true, tiled);
        assert_eq!(after_patch, alone, "tiled {tiled}");
        assert!(actual == expected, "tiled {tiled}");
    }
}
