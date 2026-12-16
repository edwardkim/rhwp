//! 관계형. 입력 픽셀과 PDF 변환기의 색조 적용 순서 및 거절 범위를 검사한다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use image::{ImageFormat, Rgba, RgbaImage};
use rhwp::{
    model::{image::ImageEffect, style::ImageFillMode},
    paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile},
    renderer::{
        pdf::{layer_trees_to_pdf, preflight_direct_pdf, DirectPdfPreflightReason as Reason},
        render_tree::{BoundingBox, ImageNode, PageBackgroundImage, PageBackgroundNode},
    },
};

fn png(width: u32, gray: u8) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    RgbaImage::from_pixel(width, 8, Rgba([gray, gray, gray, 255]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn tree(
    data: Vec<u8>,
    effect: ImageEffect,
    brightness: i8,
    contrast: i8,
    background: bool,
) -> PageLayerTree {
    let bounds = BoundingBox::new(0.0, 0.0, 80.0, 80.0);
    let op = if background {
        PaintOp::page_background(
            bounds,
            PageBackgroundNode {
                background_color: None,
                border_color: None,
                border_width: 0.0,
                gradient: None,
                image: Some(PageBackgroundImage {
                    data,
                    effect,
                    fill_mode: ImageFillMode::FitToSize,
                    // Page background IR stores the two fields in reverse display order.
                    brightness: contrast,
                    contrast: brightness,
                }),
            },
        )
    } else {
        let mut image = ImageNode::new(1, Some(data));
        image.brightness = brightness;
        image.contrast = contrast;
        image.effect = effect;
        PaintOp::image(bounds, image, None)
    };
    PageLayerTree::with_profile(
        80.,
        80.,
        LayerNode::leaf(bounds, None, vec![op]),
        RenderProfile::Print,
    )
}

fn admitted(tree: PageLayerTree, name: &str) -> Vec<u8> {
    let pages = [tree];
    let report = preflight_direct_pdf(&pages, &Default::default(), Default::default());
    assert!(report.is_admitted(), "{name}: {:?}", report.issues);
    let pdf = layer_trees_to_pdf(&pages).unwrap();
    assert!(pdf.windows(6).any(|w| w == b"/Image"));
    if let Some(path) = std::env::var_os("RHWP_10361_OUTPUT") {
        std::fs::write(
            std::path::PathBuf::from(path).join(format!("{name}.pdf")),
            &pdf,
        )
        .unwrap();
    }
    pdf
}

#[test]
fn single_axis_adjustment_precedes_thresholding_in_both_storage_orders() {
    for background in [false, true] {
        // 120 is below the neutral threshold. Positive brightness pushes it
        // above it, while contrast alone does not.
        for (name, brightness, contrast, gray) in [("light", 10, 0, 255), ("dark", 0, 10, 0)] {
            let actual = admitted(
                tree(
                    png(8, 120),
                    ImageEffect::BlackWhite,
                    brightness,
                    contrast,
                    background,
                ),
                &format!("{name}-{background}"),
            );
            let expected = admitted(
                tree(png(8, gray), ImageEffect::RealPic, 0, 0, background),
                &format!("reference-{name}-{background}"),
            );
            assert_eq!(actual.len(), expected.len());
            assert!(actual == expected, "{name}, background={background}");
        }
    }
}

#[test]
fn neutral_ordered_dither_is_admitted_for_placed_and_background_images() {
    for background in [false, true] {
        let actual = admitted(
            tree(png(8, 128), ImageEffect::Pattern8x8, 0, 0, background),
            &format!("pattern-{background}"),
        );
        let gray = admitted(
            tree(png(8, 128), ImageEffect::RealPic, 0, 0, background),
            &format!("gray-{background}"),
        );
        assert!(actual != gray);
    }
}

#[test]
fn unsupported_tones_and_oversized_dithering_still_fail_closed() {
    for background in [false, true] {
        for (width, effect, brightness, contrast, reason) in [
            (
                8,
                ImageEffect::BlackWhite,
                20,
                20,
                Reason::UnsupportedBlackWhiteAdjustment,
            ),
            (
                8,
                ImageEffect::Pattern8x8,
                0,
                20,
                Reason::UnsupportedPattern8x8,
            ),
            (
                8193,
                ImageEffect::Pattern8x8,
                0,
                0,
                Reason::UnsupportedPattern8x8,
            ),
        ] {
            let pages = [tree(
                png(width, 100),
                effect,
                brightness,
                contrast,
                background,
            )];
            let report = preflight_direct_pdf(&pages, &Default::default(), Default::default());
            assert!(!report.is_admitted());
            assert!(report.issues.iter().any(|i| i.reason == reason));
            assert!(layer_trees_to_pdf(&pages).is_err());
        }
    }
}

#[test]
fn strict_host_surface_keeps_effect_fallback_and_rejects_decode_failures() {
    let renderer = rhwp::renderer::skia::SkiaLayerRenderer::new();
    let mut surface = skia_safe::surfaces::raster_n32_premul((80, 80)).unwrap();
    for background in [false, true] {
        // The host can apply the existing filter fallback to a valid bitmap.
        // Direct PDF cannot represent this combination of adjustments.
        let page = tree(png(8, 120), ImageEffect::BlackWhite, 20, 20, background);
        renderer
            .render_to_surface_strict(&mut surface, &page, Default::default())
            .unwrap();
        assert!(layer_trees_to_pdf(&[page]).is_err());

        let broken = tree(
            png(8, 120)[..33].to_vec(),
            ImageEffect::BlackWhite,
            20,
            20,
            background,
        );
        assert!(renderer
            .render_to_surface_strict(&mut surface, &broken, Default::default())
            .is_err());
    }
}

#[test]
fn realpic_fill_preset_keeps_its_colors_and_opacity() {
    let doc = rhwp::DocumentCore::from_bytes(include_bytes!(
        "../../samples/253E164F57A1BC6934-empty.hwp"
    ))
    .unwrap();
    for page in 0..2 {
        let tree = doc
            .build_page_layer_tree_with_profile(page, RenderProfile::Print)
            .unwrap();
        let bytes = admitted(tree, &format!("watermark-{page}"));
        // No second alpha on a pre-baked image. The PDF's standalone
        // ExtGState carries the single fill opacity, rounded by Skia.
        let pdf = String::from_utf8_lossy(&bytes);
        assert!(
            pdf.contains("/ca .149") || pdf.contains("/ca 0.149"),
            "expected 38/255 fill alpha"
        );
    }
}
