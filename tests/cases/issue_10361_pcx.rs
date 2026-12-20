//! 관계형. 복학원서의 실제 PCX를 합성 쪽 배경에 넣어 독립 PNG 경로와 대조한다.
//! 원본 문서의 쪽 배치 또는 한컴 출력 좌표를 고정하지 않는다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use std::io::Cursor;

use rhwp::model::{bin_data::MAX_BIN_DATA_BYTES, image::ImageEffect, style::ImageFillMode};
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::pdf::{
    layer_trees_to_pdf_with_source_pages, preflight_direct_pdf, DirectPdfExportOptions,
    DirectPdfFailure, DirectPdfFailureStage, DirectPdfPreflightLimits,
    DirectPdfPreflightReason as Reason, DirectPdfPreflightReport,
};
use rhwp::renderer::render_tree::{
    BoundingBox, ImageNode, PageBackgroundImage, PageBackgroundNode,
};

fn sample_pcx() -> Vec<u8> {
    let doc = rhwp::parser::parse_hwp(include_bytes!("../../samples/복학원서.hwp")).unwrap();
    doc.bin_data_content
        .iter()
        .find(|item| item.id == 1 && item.extension.eq_ignore_ascii_case("pcx"))
        .expect("BIN0001.PCX")
        .data
        .load_limited(MAX_BIN_DATA_BYTES)
        .unwrap()
}

fn reference_png(pcx: &[u8]) -> Vec<u8> {
    // Use the codec's complete RGB reader independently of the renderer's
    // row conversion. HWP logos key out exactly white pixels.
    let mut reader = pcx::Reader::from_mem(pcx).unwrap();
    let (w, h) = reader.dimensions();
    let count = usize::from(w) * usize::from(h);
    assert!(count <= 32 * 1024 * 1024);
    let mut rgb = vec![0; count * 3];
    reader.read_rgb_pixels(&mut rgb).unwrap();
    let mut rgba = image::RgbaImage::new(w.into(), h.into());
    for (pixel, color) in rgba.pixels_mut().zip(rgb.chunks_exact(3)) {
        let alpha = if color == [255; 3] { 0 } else { 255 };
        *pixel = image::Rgba([color[0], color[1], color[2], alpha]);
    }
    assert!(rgba.pixels().any(|pixel| pixel[3] == 255));
    let mut bytes = Cursor::new(Vec::new());
    rgba.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn bounds() -> BoundingBox {
    BoundingBox::new(0.0, 0.0, 320.0, 240.0)
}

fn page(op: PaintOp) -> PageLayerTree {
    PageLayerTree::with_profile(
        bounds().width,
        bounds().height,
        LayerNode::leaf(bounds(), None, vec![op]),
        RenderProfile::Print,
    )
}

fn neutral(data: Vec<u8>) -> PageBackgroundImage {
    PageBackgroundImage {
        data,
        fill_mode: ImageFillMode::FitToSize,
        brightness: 0,
        contrast: 0,
        effect: ImageEffect::RealPic,
    }
}

fn background(image: PageBackgroundImage) -> PageLayerTree {
    page(PaintOp::page_background(
        bounds(),
        PageBackgroundNode {
            background_color: Some(0x00e0f0fc),
            border_color: None,
            border_width: 0.0,
            gradient: None,
            image: Some(image),
        },
    ))
}

fn inspect(tree: &PageLayerTree) -> DirectPdfPreflightReport {
    preflight_direct_pdf(
        std::slice::from_ref(tree),
        &DirectPdfExportOptions::default(),
        DirectPdfPreflightLimits::default(),
    )
}

fn export(tree: PageLayerTree) -> Result<Vec<u8>, DirectPdfFailure> {
    layer_trees_to_pdf_with_source_pages(
        &[tree],
        &[vec![]],
        &[],
        &[17],
        &DirectPdfExportOptions::default(),
    )
}

#[test]
fn public_pcx_background_matches_the_independent_png_export() {
    let data = sample_pcx();
    let png = background(neutral(reference_png(&data)));
    let pcx = background(neutral(data));
    for tree in [&pcx, &png] {
        let report = inspect(tree);
        assert!(report.is_admitted(), "{report:?}");
    }
    let actual = export(pcx).unwrap();
    let expected = export(png).unwrap();
    if let Some(dir) = std::env::var_os("RHWP_10361_PCX_DIR").filter(|dir| !dir.is_empty()) {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("background-pcx.pdf"), &actual).unwrap();
        std::fs::write(dir.join("background-png.pdf"), &expected).unwrap();
    }
    let marker = b"/Subtype /Image";
    assert!(actual.windows(marker.len()).any(|bytes| bytes == marker));
    assert!(actual == expected, "PCX and PNG background PDFs differ");
}

#[test]
fn truncated_data_and_valid_oversized_pcx_fail_during_decode() {
    let mut truncated = sample_pcx();
    truncated.truncate(128);
    let mut wide = Vec::new();
    let mut row = vec![90; 8193 * 3];
    let mut writer = pcx::WriterRgb::new(&mut wide, (8193, 1), (96, 96)).unwrap();
    writer.write_row(&row).unwrap();
    writer.finish().unwrap();
    row.fill(0);
    pcx::Reader::from_mem(&wide)
        .unwrap()
        .read_rgb_pixels(&mut row)
        .unwrap();
    assert!(row.iter().all(|&v| v == 90));
    for data in [truncated, wide] {
        let tree = background(neutral(data));
        // Static admission recognizes the format without decoding pixels.
        assert!(inspect(&tree).is_admitted());
        let failure = export(tree).unwrap_err();
        assert_eq!(failure.stage, DirectPdfFailureStage::Decode);
        assert_eq!(failure.reason, Some(Reason::InvalidImagePayload));
        assert_eq!(failure.source_page, Some(17));
        assert_eq!(failure.selection_index, Some(0));
    }
}

#[test]
fn raw_placed_pcx_and_non_neutral_backgrounds_remain_unsupported() {
    let pcx = sample_pcx();
    let base = neutral(pcx.clone());
    let placed = page(PaintOp::image(bounds(), ImageNode::new(1, Some(pcx)), None));
    for tree in [
        placed,
        background(PageBackgroundImage {
            brightness: 1,
            ..base.clone()
        }),
        background(PageBackgroundImage {
            contrast: -1,
            ..base.clone()
        }),
        background(PageBackgroundImage {
            effect: ImageEffect::GrayScale,
            ..base
        }),
    ] {
        let report = inspect(&tree);
        assert!(!report.is_admitted());
        assert!(!report.truncated);
        assert_eq!(report.issues[0].reason, Reason::UnsupportedImageFormat);
        let failure = export(tree).unwrap_err();
        assert_eq!(failure.stage, DirectPdfFailureStage::Preflight);
        assert_eq!(failure.reason, Some(Reason::UnsupportedImageFormat));
        assert_eq!(failure.suggested_backend, Some("svg"));
    }
}
