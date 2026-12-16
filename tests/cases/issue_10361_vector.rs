//! 관계형. 같은 합성 그림과 절대 좌표 SVG 조각의 PDF 명령, 래스터 해상도와 실패 동작을 검사한다.
//! 근거 mydocs/working/task_m100_10361_stage5.md. 주석 갱신 2026-12-16T13:26:41+09:00.
//! 직전 파일 커밋 2026-12-15T21:31:27+09:00 (`e59c3e38297`).
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use flate2::read::ZlibDecoder;
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::pdf::{layer_trees_to_pdf_with_options, DirectPdfExportOptions};
use rhwp::renderer::render_tree::{BoundingBox, ImageNode, RawSvgNode};
use std::io::Read;

fn placed(svg: &str) -> PaintOp {
    PaintOp::image(
        BoundingBox::new(8., 8., 32., 16.),
        ImageNode::new(1, Some(svg.as_bytes().to_vec())),
        None,
    )
}

fn fragment(svg: &str) -> PaintOp {
    PaintOp::raw_svg(
        BoundingBox::new(40., 48., 32., 16.),
        RawSvgNode::new(svg.to_owned()),
    )
}

fn page(ops: Vec<PaintOp>) -> PageLayerTree {
    let root = LayerNode::leaf(BoundingBox::new(0., 0., 96., 96.), None, ops);
    PageLayerTree::with_profile(96., 96., root, RenderProfile::Print)
}

// This page has paths only. Read Skia's direct-length streams so a missing
// drawing cannot satisfy the absence-of-image check on its own.
fn vector_commands(mut pdf: &[u8]) -> String {
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(!String::from_utf8_lossy(pdf).contains("/Subtype /Image"));
    let mut commands = String::new();
    while let Some(marker) = pdf.windows(7).position(|bytes| bytes == b"stream\n") {
        let header = &pdf[..marker];
        pdf = &pdf[marker + 7..];
        if header.ends_with(b"end") {
            continue;
        }
        let start = header.windows(2).rposition(|b| b == b"<<").unwrap();
        let dict = std::str::from_utf8(&header[start..]).unwrap();
        let length = dict.split_once("/Length ").unwrap().1;
        let length: usize = length
            .trim_start()
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let (stream, rest) = pdf.split_at(length);
        pdf = rest;
        if dict.contains("/FlateDecode") {
            ZlibDecoder::new(stream)
                .read_to_string(&mut commands)
                .unwrap();
        } else {
            commands.push_str(std::str::from_utf8(stream).unwrap());
        }
        commands.push('\n');
    }
    commands
}

#[test]
fn direct_pdf_records_placed_and_absolute_svg_paths_only_when_enabled() {
    let tree = page(vec![
        placed(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="16"><path d="M2 2 L30 2 L2 14 Z" fill="red"/></svg>"#,
        ),
        fragment(r#"<path d="M42 50 L70 50 L42 62 Z" fill="blue"/>"#),
    ]);
    let mut options = DirectPdfExportOptions::default();
    assert!(!options.vector_svg);
    let raster = layer_trees_to_pdf_with_options(std::slice::from_ref(&tree), &options).unwrap();
    let dicts = String::from_utf8_lossy(&raster);
    assert!(dicts.contains("/Subtype /Image"));
    assert!(dicts.contains("/Width 48") && dicts.contains("/Height 24"));

    options.vector_svg = true;
    let vector = layer_trees_to_pdf_with_options(&[tree], &options).unwrap();
    let commands = vector_commands(&vector);
    assert!(commands.contains("1 0 0 rg"), "{commands}");
    assert!(commands.contains("0 0 1 rg"), "{commands}");
    let operators = commands.split_whitespace();
    assert!(
        operators.clone().filter(|op| *op == "l").count() >= 4,
        "{commands}"
    );
    assert!(
        operators.filter(|op| matches!(*op, "f" | "f*")).count() >= 2,
        "{commands}"
    );

    if let Some(dir) = std::env::var_os("RHWP_10361_VECTOR_DIR").filter(|d| !d.is_empty()) {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("raster.pdf"), raster).unwrap();
        std::fs::write(dir.join("vector.pdf"), vector).unwrap();
    }
}

#[test]
fn direct_pdf_keeps_the_requested_raster_dpi_for_unsupported_svg() {
    let masked = r##"<defs><mask id="m"><rect x="40" y="48" width="32" height="16" fill="white"/></mask></defs><rect x="40" y="48" width="32" height="16" fill="red" mask="url(#m)"/>"##;
    let mut options = DirectPdfExportOptions::default();
    options.vector_svg = true;
    options.raster_dpi = 192.;
    let pdf = layer_trees_to_pdf_with_options(&[page(vec![fragment(masked)])], &options).unwrap();
    let dicts = String::from_utf8_lossy(&pdf);
    assert!(dicts.contains("/Subtype /Image"));
    assert!(dicts.contains("/Width 64") && dicts.contains("/Height 32"));

    // Check the placed image separately so the fragment cannot satisfy both checks.
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="16" viewBox="40 48 32 16">{masked}</svg>"#
    );
    let placed_pdf =
        layer_trees_to_pdf_with_options(&[page(vec![placed(&svg)])], &options).unwrap();
    let images = String::from_utf8_lossy(&placed_pdf);
    assert!(images.contains("/Subtype /Image"));
    assert!(images.contains("/Width 64") && images.contains("/Height 32"));
}

#[test]
fn direct_pdf_still_fails_if_the_vector_and_raster_decoders_reject_the_input() {
    let mut options = DirectPdfExportOptions::default();
    options.vector_svg = true;
    for (op, reason) in [
        (
            placed(r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="16"><rect"#),
            "Skia image decode failed",
        ),
        (fragment("<path"), "raw SVG raster fallback failed"),
    ] {
        let error = layer_trees_to_pdf_with_options(&[page(vec![op])], &options).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
}
