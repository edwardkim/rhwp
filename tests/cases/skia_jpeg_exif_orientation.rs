//! 관계형. Skia 출력은 JPEG의 EXIF 방향 값과 상관없이 저장된 화소 배치를 따른다.
//! 주석 갱신: 2026-12-23 02:10 KST. 새 파일이며 직전 파일 커밋은 없다.
//! 합성 JPEG와 `jpeg_exif_orientation.rs`의 한 쪽 문서에서 방향 값만 다른 두 입력의 출력을 대조한다.
//! 조판 좌표를 고정하지 않는다. 같은 문서의 한컴 2024 Print 측정값은 그 파일 첫머리에 있다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder, RgbImage, RgbaImage};
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::image_resolver::upright_jpeg;
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::render_tree::{BoundingBox, ImageNode};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::DocumentCore;

const PROFILES: [RenderProfile; 4] = [
    RenderProfile::FastPreview,
    RenderProfile::Screen,
    RenderProfile::Print,
    RenderProfile::HighQuality,
];
const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;
/// 저장된 화소의 왼쪽 위, 오른쪽 위, 왼쪽 아래, 오른쪽 아래 사분면 색.
const QUADRANTS: [[u8; 3]; 4] = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0]];

fn jpeg(orientation: u8) -> Vec<u8> {
    let image = RgbImage::from_fn(WIDTH, HEIGHT, |x, y| {
        let right = usize::from(x >= WIDTH / 2);
        let bottom = usize::from(y >= HEIGHT / 2);
        image::Rgb(QUADRANTS[bottom * 2 + right])
    });
    // 리틀 엔디언 TIFF 머리와 방향(0x0112, SHORT 1개) 항목만 있는 IFD0.
    let mut exif = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    exif.extend_from_slice(&[orientation, 0, 0, 0, 0, 0, 0, 0]);
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, 100);
    encoder.set_exif_metadata(exif).unwrap();
    encoder
        .write_image(image.as_raw(), WIDTH, HEIGHT, ExtendedColorType::Rgb8)
        .unwrap();
    bytes
}

fn render(renderer: &SkiaLayerRenderer, tree: &PageLayerTree) -> RgbaImage {
    let output = renderer
        .render_raster_with_options(tree, RasterRenderOptions::default())
        .unwrap();
    image::load_from_memory(&output.bytes).unwrap().to_rgba8()
}

fn picture(
    bytes: Vec<u8>,
    profile: RenderProfile,
    (width, height): (f64, f64),
    crop: Option<(i32, i32, i32, i32)>,
) -> PageLayerTree {
    let bbox = BoundingBox::new(0.0, 0.0, width, height);
    let mut image = ImageNode::new(1, Some(bytes));
    image.crop = crop;
    image.original_size_hu = Some((WIDTH, HEIGHT));
    let mut tree = PageLayerTree::new(
        width,
        height,
        LayerNode::leaf(bbox, None, vec![PaintOp::image(bbox, image, None)]),
    );
    tree.profile = profile;
    tree
}

/// 축소·확대와 자르기는 서로 다른 디코드·표본화 경로를 지난다.
#[test]
fn every_profile_draws_the_stored_pixels_for_all_eight_orientations() {
    let right_half = (WIDTH as i32 / 2, 0, WIDTH as i32, HEIGHT as i32);
    let renderer = SkiaLayerRenderer::new();
    for profile in PROFILES {
        for (crop, visible) in [(None, [0, 1, 2, 3]), (Some(right_half), [1, 1, 3, 3])] {
            for size in [(16.0, 12.0), (160.0, 120.0)] {
                let draw = |orientation| {
                    render(&renderer, &picture(jpeg(orientation), profile, size, crop))
                };
                let stored = draw(1);
                for (at, quadrant) in visible.into_iter().enumerate() {
                    let x = stored.width() * (at as u32 % 2 * 2 + 1) / 4;
                    let y = stored.height() * (at as u32 / 2 * 2 + 1) / 4;
                    let [r, g, b, _] = stored.get_pixel(x, y).0;
                    assert_eq!(
                        [r, g, b].map(|channel| channel > 127),
                        QUADRANTS[quadrant].map(|channel| channel > 127),
                        "{profile:?} {size:?} {crop:?}: ({x}, {y})의 색"
                    );
                }
                for orientation in 2..=8 {
                    assert!(
                        draw(orientation) == stored,
                        "{profile:?} {size:?} {crop:?}: 방향 {orientation}이 화소를 옮겼다"
                    );
                }
            }
        }
    }
}

#[test]
fn every_profile_draws_the_sample_photo_like_its_upright_copy() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/semanticist21-20261123/jpeg-exif-original-photo.hwpx");
    let input = std::fs::read(path).unwrap();
    let original = DocumentCore::from_bytes(&input).unwrap();
    let mut upright = DocumentCore::from_bytes(&input).unwrap();
    let mut changed = 0;
    for entry in &mut upright.document_mut().bin_data_content {
        if let Some(bytes) = upright_jpeg(&entry.data.load_shared()) {
            entry.data = bytes.into();
            changed += 1;
        }
    }
    assert_eq!(changed, 1, "방향이 1이 아닌 사진 한 장");

    let renderer = SkiaLayerRenderer::new();
    for profile in PROFILES {
        let [actual, expected] = [&original, &upright].map(|core| {
            let tree = core.build_page_layer_tree_with_profile(0, profile).unwrap();
            render(&renderer, &tree)
        });
        assert!(actual == expected, "{profile:?}: 사진의 화소 배치가 다르다");
    }
}
