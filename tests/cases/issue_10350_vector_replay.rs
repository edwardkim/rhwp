//! 관계형: 정적 SVG 그림과 페이지 조각을 확대해도 칠·클립의 순서와 영역이 일치한다.
//! 주석 갱신: 2026-12-24T07:02:28+09:00.
//! 직전 변경: 2026-12-17T01:52:08+09:00, e132a21494eb4eb818620c1fee14c4dd05748a05.
//! 독립 기준은 samples/issue3460/svg_picture_repro.hwpx와
//! pdf/issue3460/svg_picture_repro-hwpx-2024.pdf (한컴 2024 Print, 96dpi, 2px).
//! 기준 devel bb7d231c186의 3쪽 실루엣 최저는 Native 99.98%, fresh WASM 99.98%.
//! 아래 합성 입력은 화면 배율과 재생 경로의 계약을 추가로 확인한다.
//! #6469 자르기 비교 기준은 samples/issue6469/wmf_fill_shapes.hwpx와
//! pdf/issue6469/wmf_fill_shapes-2020.pdf의 1·12쪽이다. 2026-12-15 기준판의
//! 96dpi raw 실루엣(2px)은 Native 96.35·97.55%, fresh WASM 96.41·97.75%.
//! 15쪽 최저값은 별개 WMF가 있는 2쪽 87.46·87.12%다. 자르기 회귀는 위 두 쪽의
//! 입력과 선택 영역의 관계만 검사한다. 근거는 mydocs/working/task_m100_10350_stage3.md.
#![cfg(not(target_arch = "wasm32"))]

#[cfg(feature = "native-skia")]
use rhwp::paint::{LayerNode, PageLayerTree};
use rhwp::paint::{PaintOp, RenderProfile};
#[cfg(feature = "native-skia")]
use rhwp::renderer::layer_renderer::{
    LayerRasterRenderer, RasterRenderOptions, RasterRenderOutput,
};
#[cfg(feature = "native-skia")]
use rhwp::renderer::render_tree::RawSvgNode;
use rhwp::renderer::render_tree::{BoundingBox, ImageNode};
#[cfg(feature = "native-skia")]
use rhwp::renderer::skia::SkiaLayerRenderer;

#[cfg(feature = "native-skia")]
fn draw(
    renderer: &SkiaLayerRenderer,
    op: PaintOp,
    bounds: BoundingBox,
    zoom: f64,
    profile: RenderProfile,
) -> RasterRenderOutput {
    let mut tree = PageLayerTree::new(64., 48., LayerNode::leaf(bounds, None, vec![op]));
    tree.profile = profile;
    renderer
        .render_raster(
            &tree,
            RasterRenderOptions {
                scale: zoom,
                ..Default::default()
            },
        )
        .unwrap()
}

#[cfg(feature = "native-skia")]
fn image_op(bounds: BoundingBox, content: &str) -> PaintOp {
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16" viewBox="0 0 24 16">{content}</svg>"#
    );
    PaintOp::image(bounds, ImageNode::new(1, Some(data.into_bytes())), None)
}

#[cfg(feature = "native-skia")]
#[test]
fn magnified_svg_and_page_fragment_place_the_same_clipped_artwork() {
    let bounds = BoundingBox::new(19., 12., 24., 16.);
    let renderer = SkiaLayerRenderer::new().with_cache_limits(8, 1024 * 1024);
    let path = r##"<path fill="#ff0000" d="M-4 0H28V16H-4Z"/><path fill="#0000ff" fill-rule="evenodd" d="M0 0H24V16H0Z M6 4H18V12H6Z"/>"##;
    let fragment = format!(
        r#"<g transform="translate({} {})">{path}</g>"#,
        bounds.x, bounds.y
    );
    let mut saved = None;
    for zoom in [4., 8.] {
        for op in [
            image_op(bounds, path),
            PaintOp::raw_svg(bounds, RawSvgNode::new(fragment.clone())),
        ] {
            let out = draw(&renderer, op, bounds, zoom, RenderProfile::Screen);
            assert_eq!(out.diagnostics.svg_vector_replays, 1);
            assert_eq!(out.diagnostics.svg_raster_fallbacks, 0);
            let image = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
            let at = |fx: f64, fy: f64| {
                image
                    .get_pixel(
                        ((bounds.x + fx * bounds.width) * zoom) as u32,
                        ((bounds.y + fy * bounds.height) * zoom) as u32,
                    )
                    .0
            };
            assert_eq!(at(0.5, 0.5), [255, 0, 0, 255]);
            assert_eq!(at(0.125, 0.5), [0, 0, 255, 255]);
            assert_eq!(at(-0.1, 0.5)[3], 0);
            assert_eq!(at(1.1, 0.5)[3], 0);
            if let Some(previous) = saved.take() {
                assert_eq!(image, previous);
            } else {
                saved = Some(image);
            }
        }
    }
    assert!(renderer.cache_stats().images.hits >= 2);
}

#[cfg(feature = "native-skia")]
#[test]
fn unsupported_content_falls_back_once_without_painting_earlier_siblings_twice() {
    let renderer = SkiaLayerRenderer::new().with_cache_limits(8, 1024 * 1024);
    let bounds = BoundingBox::new(2., 4., 24., 16.);
    let content = r##"<rect width="24" height="16" fill="red" fill-opacity=".5"/><defs><mask id="m"><rect width="24" height="16" fill="white"/></mask></defs><rect x="12" width="12" height="16" fill="blue" mask="url(#m)"/>"##;
    for _ in 0..2 {
        let out = draw(
            &renderer,
            image_op(bounds, content),
            bounds,
            4.,
            RenderProfile::Screen,
        );
        assert_eq!(out.diagnostics.svg_vector_replays, 0);
        assert_eq!(out.diagnostics.svg_raster_fallbacks, 1);
        let im = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
        let center = |x: f64| {
            im.get_pixel(
                ((bounds.x + bounds.width * x) * 4.) as u32,
                ((bounds.y + bounds.height * 0.5) * 4.) as u32,
            )
            .0
        };
        assert!((127..=128).contains(&center(0.25)[3]));
        assert_eq!(center(0.75), [0, 0, 255, 255]);
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn device_grid_preview_and_print_do_not_use_the_screen_picture() {
    let renderer = SkiaLayerRenderer::new();
    let bounds = BoundingBox::new(2., 4., 24., 16.);
    for (profile, scale) in [
        (RenderProfile::Screen, 1.),
        (RenderProfile::Print, 4.),
        (RenderProfile::FastPreview, 4.),
    ] {
        let op = image_op(bounds, r#"<rect width="24" height="16"/>"#);
        let out = draw(&renderer, op, bounds, scale, profile);
        assert_eq!(out.diagnostics.svg_vector_replays, 0);
        assert_eq!(out.diagnostics.svg_raster_fallbacks, 0);
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn stored_full_source_window_and_a_right_crop_are_distinct() {
    let renderer = SkiaLayerRenderer::new();
    let bounds = BoundingBox::new(2., 4., 24., 16.);
    for full in [true, false] {
        let mut op = image_op(
            bounds,
            r#"<rect width="24" height="16" fill="red"/><rect x="12" width="12" height="16" fill="blue"/>"#,
        );
        let PaintOp::Image { image, .. } = &mut op else {
            unreachable!()
        };
        image.original_size_hu = Some((2400, 1600));
        image.crop = Some((0, 0, if full { 2400 } else { 1200 }, 1600));
        let out = draw(&renderer, op, bounds, 4., RenderProfile::Screen);
        assert_eq!(out.diagnostics.svg_vector_replays, usize::from(full));
        let im = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
        let pixel = im.get_pixel(
            ((bounds.x + 0.75 * bounds.width) * 4.) as u32,
            ((bounds.y + 0.5 * bounds.height) * 4.) as u32,
        );
        assert_eq!(
            pixel.0,
            if full {
                [0, 0, 255, 255]
            } else {
                [255, 0, 0, 255]
            }
        );
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn overlapping_shapes_receive_group_opacity_once() {
    let renderer = SkiaLayerRenderer::new();
    let bounds = BoundingBox::new(2., 4., 24., 16.);
    let op = image_op(
        bounds,
        r#"<g opacity="0.5"><rect width="18" height="16" fill="red"/><rect x="6" width="18" height="16" fill="blue"/></g>"#,
    );
    let out = draw(&renderer, op, bounds, 4., RenderProfile::Screen);
    assert_eq!(out.diagnostics.svg_vector_replays, 1);
    let im = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
    let center = |x: f64| {
        im.get_pixel(
            ((bounds.x + bounds.width * x) * 4.) as u32,
            ((bounds.y + bounds.height * 0.5) * 4.) as u32,
        )
        .0
    };
    assert!((127..=128).contains(&center(0.5)[3]));
    assert_eq!(center(0.5), center(0.875));
    assert_ne!(center(0.5), center(0.125));
}

#[cfg(feature = "native-skia")]
#[test]
fn color_jpeg_preview_keeps_an_independent_size_bucket() {
    use image::ImageEncoder;
    let source = image::RgbImage::from_pixel(2048, 2048, image::Rgb([180, 90, 130]));
    let mut data = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut data)
        .write_image(
            &source,
            source.width(),
            source.height(),
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    let renderer = SkiaLayerRenderer::new().with_cache_limits(8, 64 * 1024 * 1024);
    let render = |renderer: &SkiaLayerRenderer, size: f64| {
        let bounds = BoundingBox::new(0., 0., size, size);
        let op = PaintOp::image(bounds, ImageNode::new(1, Some(data.clone())), None);
        let tree = PageLayerTree::new(size, size, LayerNode::leaf(bounds, None, vec![op]));
        renderer
            .render_pixels_with_options(&tree, Default::default())
            .unwrap()
    };
    let initial = render(&renderer, 64.);
    let small = renderer.cache_stats().images;
    assert!(small.approximate_bytes < data.len() + source.len() / 2);
    render(&renderer, 96.);
    let reused = renderer.cache_stats().images;
    assert!(reused.hits > small.hits);
    let large = render(&renderer, 1024.);
    // 원본 크기 그림은 별도 항목이며, 복호를 미루므로 압축 바이트만 더 센다.
    let separate = renderer.cache_stats().images;
    assert_eq!(separate.entries, reused.entries + 1);
    assert!(separate.approximate_bytes - reused.approximate_bytes < source.len() / 2);
    assert_eq!(large.bytes, render(&SkiaLayerRenderer::new(), 1024.).bytes);
    assert_eq!(initial.bytes, render(&renderer, 64.).bytes);
}

#[cfg(feature = "native-skia")]
#[test]
fn quarter_turn_preserves_the_magnified_stripe_axis() {
    // One axis shrinks fourfold and the other grows eightfold. Isotropic
    // mipmaps average the entire stripe pattern away.
    let pixels = image::RgbaImage::from_fn(256, 8, |_, row| {
        let v = if row % 2 == 0 { 255 } else { 0 };
        image::Rgba([v, v, v, 255])
    });
    let mut buffer = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    let mut node = ImageNode::new(1, Some(buffer.into_inner()));
    node.transform.rotation = 90.;
    let bounds = BoundingBox::new(0., 0., 64., 64.);
    let tree = PageLayerTree::new(
        64.,
        64.,
        LayerNode::leaf(bounds, None, vec![PaintOp::image(bounds, node, None)]),
    );
    let mut hq = tree;
    hq.profile = RenderProfile::HighQuality;
    let output = SkiaLayerRenderer::new()
        .render_pixels_with_options(&hq, Default::default())
        .unwrap();
    let centers: Vec<_> = (0..pixels.height())
        .map(|row| {
            let x = (2 * row + 1) * output.width as u32 / (2 * pixels.height());
            output.bytes[output.stride * (output.height / 2) as usize + x as usize * 4]
        })
        .collect();
    assert!(
        centers
            .windows(2)
            .all(|pair| pair[0].abs_diff(pair[1]) > 200),
        "{centers:?}"
    );
}

#[cfg(feature = "native-skia")]
#[test]
fn lossless_webp_is_drawn_instead_of_a_missing_picture() {
    let encoded=b"RIFF\x1c\0\0\0WEBPVP8L\x0f\0\0\0\x2f\x01\x40\0\0\x07\x10\xfd\x8f\xfe\x07\x22\xa2\xff\x01\0";
    let bounds = BoundingBox::new(0., 0., 16., 16.);
    let renderer = SkiaLayerRenderer::new().with_cache_limits(4, 1024 * 1024);
    for _ in 0..2 {
        let op = PaintOp::image(bounds, ImageNode::new(1, Some(encoded.to_vec())), None);
        let out = draw(&renderer, op, bounds, 1., RenderProfile::Screen);
        let im = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
        assert_eq!(
            im.get_pixel((bounds.width / 2.) as u32, (bounds.height / 2.) as u32)
                .0,
            [255, 0, 0, 255]
        );
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn wide_ordered_dithering_respects_the_pixel_budget() {
    use rhwp::model::image::ImageEffect;
    let source = image::RgbaImage::from_pixel(4097, 8, image::Rgba([100, 100, 100, 255]));
    let mut data = std::io::Cursor::new(Vec::new());
    source.write_to(&mut data, image::ImageFormat::Png).unwrap();
    let mut node = ImageNode::new(1, Some(data.into_inner()));
    node.effect = ImageEffect::Pattern8x8;
    let bounds = BoundingBox::new(0., 0., source.width() as f64, source.height() as f64);
    let tree = PageLayerTree::new(
        bounds.width,
        bounds.height,
        LayerNode::leaf(bounds, None, vec![PaintOp::image(bounds, node, None)]),
    );
    let out = SkiaLayerRenderer::new()
        .render_raster(&tree, Default::default())
        .unwrap();
    assert_eq!(out.diagnostics.image_effect_fallback_to_filter, 0);
    let rgba = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
    assert!(rgba
        .pixels()
        .all(|p| p[3] == 255 && matches!(p[0], 0 | 255)));
    assert!(rgba.pixels().any(|p| p[0] == 255) && rgba.pixels().any(|p| p[0] == 0));
}

#[cfg(feature = "native-skia")]
#[test]
fn embedded_rgb_profile_is_applied_before_drawing() {
    use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
    let profile = include_bytes!("../../vendor/rhwp-hayro-jpeg2000/assets/ProPhoto-v2-micro.icc");
    let mut bytes = Vec::new();
    let mut enc = PngEncoder::new(&mut bytes);
    enc.set_icc_profile(profile.to_vec()).unwrap();
    enc.write_image(&[180, 90, 130].repeat(64), 8, 8, ExtendedColorType::Rgb8)
        .unwrap();
    let bounds = BoundingBox::new(0., 0., 8., 8.);
    let op = PaintOp::image(bounds, ImageNode::new(1, Some(bytes)), None);
    let out = draw(
        &SkiaLayerRenderer::new(),
        op,
        bounds,
        1.,
        RenderProfile::Screen,
    );
    let pixels = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
    let actual = pixels.get_pixel(4, 4).0;
    // LittleCMS transform from the bundled RGB profile to sRGB, relative
    // colorimetric intent. Allow rounding between 8-bit color pipelines.
    assert!(
        actual
            .into_iter()
            .zip([242, 73, 153, 255])
            .all(|(a, b)| a.abs_diff(b) <= 2),
        "{actual:?}"
    );
}

#[cfg(feature = "native-skia")]
fn alpha_tree() -> PageLayerTree {
    let bounds = BoundingBox::new(0., 0., 32., 32.);
    let op = image_op(
        bounds,
        r##"<rect width="24" height="16" fill="#ff0000" fill-opacity=".5"/>"##,
    );
    PageLayerTree::new(64., 32., LayerNode::leaf(bounds, None, vec![op]))
}

#[cfg(feature = "native-skia")]
#[test]
fn jpeg_flattens_and_webp_retains_transparency() {
    use rhwp::renderer::layer_renderer::RasterOutputFormat;
    let tree = alpha_tree();
    let renderer = SkiaLayerRenderer::new();
    for format in [RasterOutputFormat::Jpeg, RasterOutputFormat::WebP] {
        let out = renderer
            .render_raster(
                &tree,
                RasterRenderOptions {
                    format,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(out.format, format);
        let pixels = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), (64, 32));
        let red = pixels.get_pixel(16, 16).0;
        let empty = pixels.get_pixel(48, 16).0;
        if format == RasterOutputFormat::WebP {
            assert_eq!(
                image::guess_format(&out.bytes).unwrap(),
                image::ImageFormat::WebP
            );
            assert_eq!(red, [255, 0, 0, 128]);
            assert_eq!(empty, [0; 4]);
        } else {
            assert_eq!(
                image::guess_format(&out.bytes).unwrap(),
                image::ImageFormat::Jpeg
            );
            assert!(red
                .into_iter()
                .zip([255, 127, 127, 255])
                .all(|(a, b)| a.abs_diff(b) <= 2));
            assert_eq!(empty, [255; 4]);
        }
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn png_compression_levels_preserve_pixels_and_one_resolution_chunk() {
    use rhwp::renderer::layer_renderer::RasterOutputFormat::{Jpeg, PngWithCompression};
    let renderer = SkiaLayerRenderer::new();
    let tree = alpha_tree();
    let original = renderer.render_png(&tree).unwrap();
    let decoded = image::load_from_memory(&original).unwrap().to_rgba8();
    let mut lengths = Vec::new();
    for format in [
        PngWithCompression { level: 0 },
        PngWithCompression { level: 9 },
        Jpeg,
    ] {
        let png = renderer
            .render_png_with_options(
                &tree,
                RasterRenderOptions {
                    format,
                    dpi: Some(300.),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(image::load_from_memory(&png).unwrap().to_rgba8(), decoded);
        let mut chunks = &png[8..];
        let mut count = 0;
        while !chunks.is_empty() {
            let n = u32::from_be_bytes(chunks[..4].try_into().unwrap()) as usize;
            if &chunks[4..8] == b"pHYs" {
                count += 1;
                assert_eq!(&chunks[8..8 + n], &[0, 0, 46, 35, 0, 0, 46, 35, 1]);
            }
            chunks = &chunks[12 + n..];
        }
        assert_eq!(count, 1);
        lengths.push(png.len());
    }
    assert!(lengths[0] > lengths[1]);
    for opt in [
        RasterRenderOptions {
            format: PngWithCompression { level: 10 },
            ..Default::default()
        },
        RasterRenderOptions {
            dpi: Some(1e12),
            ..Default::default()
        },
    ] {
        assert!(renderer.render_png_with_options(&tree, opt).is_err());
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn encode_padded_rgba_does_not_take_padding_as_pixels() {
    use rhwp::renderer::layer_renderer::RasterColorSpace;
    use rhwp::renderer::raster_pixels::{RasterPixelFormat, RasterPixels};
    let pixels = RasterPixels {
        width: 1,
        height: 2,
        stride: 8,
        format: RasterPixelFormat::Rgba8Premultiplied,
        bytes: vec![255, 0, 0, 255, 1, 2, 3, 4, 0, 128, 0, 128, 5, 6, 7, 8],
        color_space: RasterColorSpace::Srgb,
        dpi: None,
    };
    let out = SkiaLayerRenderer::encode_pixels_png(&pixels).unwrap();
    let decoded = image::load_from_memory(&out.bytes).unwrap().to_rgba8();
    assert_eq!(decoded.as_raw(), &[255, 0, 0, 255, 0, 255, 0, 128]);
}

// #6469의 이미지 교체 후에도 이전 자르기 좌표가 남는다. 한컴 2020 Print에서
// 일부만 남은 그림은 틀을 채우고, 원본 밖에서 시작하는 그림은 인쇄되지 않는다.
#[test]
fn print_intersects_unscaled_bitmap_only_when_both_crop_axes_overflow() {
    use rhwp::paint::{LayerBuilder, LayerNodeKind};
    use rhwp::renderer::render_tree::{PageRenderTree, RenderNode, RenderNodeType};
    use std::io::Read;

    fn painted(image: ImageNode, profile: RenderProfile, latest: bool) -> ImageNode {
        let mut page = PageRenderTree::new(0, 640., 480.);
        page.root.children.push(RenderNode::new(
            1,
            RenderNodeType::Image(image),
            BoundingBox::new(100., 100., 140., 50.),
        ));
        let layer = LayerBuilder::new(profile)
            .with_hancom2024_print_bitmap(latest)
            .build(&page);
        let LayerNodeKind::Group { children, .. } = layer.root.kind else {
            panic!("expected a page group");
        };
        let LayerNodeKind::Leaf { ops } = &children[0].kind else {
            panic!("expected a picture");
        };
        let [PaintOp::Image { image, .. }] = ops.as_slice() else {
            panic!("expected a single picture");
        };
        image.as_ref().clone()
    }

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue6469/wmf_fill_shapes.hwpx");
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut picture = |name: &str| {
        let mut bytes = Vec::new();
        zip.by_name(name).unwrap().read_to_end(&mut bytes).unwrap();
        ImageNode::new(1, Some(bytes))
    };
    let mut logo = picture("BinData/image1.jpg");
    logo.crop = Some((445, 0, 13405, 2640));
    let mut rotated = picture("BinData/image12.png");
    rotated.crop = Some((0, 2722, 8100, 10080));
    rotated.transform.rotation = 270.;
    rotated.opacity = 128. / 255.;
    for input in [&logo, &rotated] {
        let bitmap = image::load_from_memory(input.data.as_ref().unwrap()).unwrap();
        let (w, h) = (bitmap.width() * 75, bitmap.height() * 75);
        let output = painted(input.clone(), RenderProfile::Print, false);
        assert_eq!(output.original_size_hu, Some((w, h)));
        let (left, top, right, bottom) = output.crop.unwrap();
        assert_eq!((right, bottom), (w as i32, h as i32));
        if input.transform.rotation == 0. {
            assert_eq!(left, input.crop.unwrap().0);
            assert!(left < right);
        } else {
            assert_eq!(top, bottom);
        }
        let screen = painted(input.clone(), RenderProfile::Screen, false);
        assert_eq!(screen.crop, input.crop);
        assert_eq!(screen.original_size_hu, None);
        assert_eq!(
            painted(input.clone(), RenderProfile::Print, true).crop,
            input.crop
        );
    }

    let unchanged = |image: ImageNode| {
        let out = painted(image.clone(), RenderProfile::Print, false);
        assert_eq!(out.crop, image.crop);
        assert_eq!(out.original_size_hu, image.original_size_hu);
    };
    // #7015의 단일 기준 축으로 원본 안에 들어가는 창과 #3239의 스캔 원점을 보존한다.
    for crop in [(0, 900, 3200, 2400), (0, 0, 3200, 2900), (100, 0, 500, 600)] {
        let mut control = logo.clone();
        control.crop = Some(crop);
        unchanged(control);
    }
    let mut explicit = logo.clone();
    explicit.original_size_hu = Some((16500, 2800));
    unchanged(explicit);
    let mut truncated = logo.clone();
    truncated.data.as_mut().unwrap().truncate(14);
    unchanged(truncated);
    // IHDR와 IDAT 사이에 단위가 미터인 물리 해상도를 넣는다.
    let data = rotated.data.as_mut().unwrap();
    let mut density = b"pHYs\x00\x00\x0e\xc4\x00\x00\x0e\xc4\x01".to_vec();
    density.extend(crc32fast::hash(&density).to_be_bytes());
    data.splice(33..33, 9_u32.to_be_bytes().into_iter().chain(density));
    unchanged(rotated);
    let data = logo.data.as_mut().unwrap();
    assert_eq!(&data[6..11], b"JFIF\0");
    data[13] = 1; // 단위가 인치인 JFIF
    unchanged(logo);
}

// #6469의 WMFC는 같은 패널을 GDI 1비트 DIB와 EMF+ 반투명 사각형으로 담는다.
// 변형은 메모리의 GDI 레코드에만 가한다. 대응이 깨져도 SVG 채움은 남아야 한다.
#[test]
fn brush_is_bottom_up_and_rejects_different_patterns() {
    use rhwp::paint::{LayerBuilder, LayerNodeKind, ResolvedImageKind};
    use rhwp::renderer::render_tree::{PageRenderTree, RenderNode, RenderNodeType};
    use std::io::Read;

    fn first_row(bytes: Vec<u8>) -> Option<u8> {
        let mut page = PageRenderTree::new(0, 595.28 / 0.75, 841.89 / 0.75);
        page.root.children.push(RenderNode::new(
            1,
            RenderNodeType::Image(ImageNode::new(1, Some(bytes))),
            BoundingBox::new(0., 0., 594., 281.),
        ));
        let layer = LayerBuilder::new(RenderProfile::Print).build(&page);
        let LayerNodeKind::Group { children, .. } = &layer.root.kind else {
            panic!("expected a page group");
        };
        let LayerNodeKind::Leaf { ops } = &children[0].kind else {
            panic!("expected an image leaf");
        };
        let [PaintOp::Image {
            resolved: Some(payload),
            ..
        }] = ops.as_slice()
        else {
            panic!("expected one converted WMF");
        };
        let svg = roxmltree::Document::parse(std::str::from_utf8(&payload.data).unwrap()).unwrap();
        let mut fills = svg
            .descendants()
            .filter(|n| n.attribute("fill") == Some("#d9d9d9"));
        let fill = fills
            .next()
            .expect("the original gray panel is still present");
        assert!(fills.next().is_none());
        let marker = fill
            .parent_element()
            .unwrap()
            .attribute("data-rhwp-wmf-gray-mask");
        assert_eq!(
            payload.kind == ResolvedImageKind::OutputDeviceWindow,
            marker.is_some()
        );
        marker.map(|value| {
            value
                .split_ascii_whitespace()
                .nth(5)
                .unwrap()
                .parse()
                .unwrap()
        })
    }

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue6469/wmf_fill_shapes.hwpx");
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut wmf = Vec::new();
    zip.by_name("BinData/image3.wmf")
        .unwrap()
        .read_to_end(&mut wmf)
        .unwrap();
    // EMR_CREATEDIBPATTERNBRUSHPT, 8×8 1bpp. 원본 첫 저장 행은 아래쪽이다.
    let header = [94, 116, 2, 0, 36, 48, 84, 32, 0, 40, 8, 8, 0x10001].map(u32::to_le_bytes);
    let header = header.as_flattened();
    let at = wmf
        .windows(header.len())
        .position(|data| data == header)
        .unwrap();
    assert_eq!(wmf[at + 84], 0xaa);
    assert_eq!(wmf[at + 112], 0x55);
    assert_eq!(first_row(wmf.clone()), Some(0x55));
    let mut corrupt = wmf.clone();
    corrupt[at + 84] ^= 1;
    assert_eq!(first_row(corrupt), None);
    // 짧은 DIB 뒤에 빈 EMR_GDICOMMENT를 넣어 후속 EMF+의 위치와 정렬은 유지한다.
    wmf[at + 4..at + 8].copy_from_slice(&104u32.to_le_bytes());
    wmf[at + 104..at + 116].copy_from_slice([70, 12, 0].map(u32::to_le_bytes).as_flattened());
    assert_eq!(first_row(wmf), None);
}

#[cfg(feature = "native-skia")]
#[test]
fn independent_stencils_overlap_only_on_their_shared_device_edge() {
    let bounds = BoundingBox::new(0., 0., 66., 34.);
    // A4 인쇄의 600 dpi 프레임에서 오른쪽으로 이어지는 16×16 마스크 두 장.
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="66" height="34"
        data-rhwp-print-wmf-frame="1 59528 84189 0 0 413 213 413 213 0 0 66 34 96">
        <g data-rhwp-wmf-gray-mask="0 0 2 1 200 85"/></svg>"#;
    let op = PaintOp::image(bounds, ImageNode::new(1, Some(svg.to_vec())), None);
    let output = draw(
        &SkiaLayerRenderer::new(),
        op,
        bounds,
        1.,
        RenderProfile::Print,
    );
    let rgba = image::load_from_memory(&output.bytes).unwrap().to_rgba8();
    // 32 * 96 / 600 = 5.12. 첫 11×6픽셀에만 잉크가 있고 두 타일이 겹치는 열은 5다.
    for (x, y, pixel) in rgba.enumerate_pixels() {
        let alpha = pixel[3];
        assert_eq!(alpha > 0, x < 11 && y < 6, "({x}, {y})");
        assert_eq!(alpha > 160, x == 5 && y < 6, "({x}, {y})");
        // Native 출력은 premultiplied 8비트를 거치므로 같은 표현에서 비교한다.
        let premul = |c: u8| (u16::from(c) * u16::from(alpha) + 127) / 255;
        for &channel in &pixel.0[..3] {
            assert_eq!(premul(channel), premul(200), "({x}, {y})");
        }
    }
}
