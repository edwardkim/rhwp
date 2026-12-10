#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "tests/fixtures/hft-triangular-bullet/modern.hwpx";
const PROTECTED: &str = "samples/issue9833/agri_vocational_education_report.hwp";

fn document(path: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    DocumentCore::from_bytes(&std::fs::read(path).expect("fixture")).expect("open fixture")
}

fn text_runs<'a>(node: &'a RenderNode, runs: &mut Vec<(&'a str, f64, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        runs.push((run.text.as_str(), node.bbox.x, node.bbox.y));
    }
    for child in &node.children {
        text_runs(child, runs);
    }
}

fn assert_modern_triangle_advances(core: &DocumentCore) {
    assert_eq!(core.page_count(), 1);
    let page = core.build_page_render_tree(0).expect("fixture page");
    let mut runs = Vec::new();
    text_runs(&page.root, &mut runs);
    let measured: Vec<_> = runs
        .windows(2)
        .filter_map(|pair| {
            let (bullet, x, y) = pair[0];
            let (_, following_x, following_y) = pair[1];
            (bullet == "‣" && (following_y - y).abs() < 0.1).then_some(following_x - x)
        })
        .collect();
    // Each row prints the same triangle at two positions. The eight rows mix
    // 13/9.5pt, 100/96% width, +1/-7% spacing, and useFontSpace on/off. Two
    // different Hangul families repeat the series. Values are 96 DPI.
    let hancom = [8.16, 8.16, 5.28, 5.28, 7.20, 7.20, 5.92, 5.92];
    assert_eq!(measured.len(), 32);
    for (index, observed) in measured.into_iter().enumerate() {
        let expected = hancom[(index / 2) % hancom.len()];
        assert!(
            (observed - expected).abs() <= 0.30,
            "row {}, symbol {}: Native {observed:.2}px, Hancom {expected:.2}px",
            index / 2 + 1,
            index % 2 + 1
        );
    }
}

#[test]
fn modern_hft_triangle_uses_the_batang_advance() {
    assert_modern_triangle_advances(&document(FIXTURE));
}

#[test]
fn display_glyph_fallback_keeps_modern_triangle_advances() {
    let mut core = document(FIXTURE);
    let environment = FontEnvironment::from_json(
        r#"{
            "id": "modern-triangle-paint-fallback",
            "preserveSourceMetrics": true,
            "substitutions": {"한양신명조": "NotoSansKR-Regular"},
            "glyphFallbacks": {"NotoSansKR-Regular": ["HCR Batang"]}
        }"#,
    )
    .expect("paint font environment");
    core.set_font_environment(Some(environment))
        .expect("apply paint font environment");
    assert_modern_triangle_advances(&core);
}

#[test]
fn existing_saved_report_keeps_its_full_width_triangle() {
    let core = document(PROTECTED);
    assert_eq!(core.page_count(), 609);
    let page = core.build_page_render_tree(273).expect("page 274");
    let mut runs = Vec::new();
    text_runs(&page.root, &mut runs);
    let advance = runs.windows(2).find_map(|pair| {
        let (bullet, x, y) = pair[0];
        let (following, following_x, following_y) = pair[1];
        (bullet == "‣"
            && following.starts_with("동물생명과학대학")
            && (following_y - y).abs() < 0.1)
            .then_some(following_x - x)
    });
    let advance = advance.expect("stored table's first triangle");
    assert!((advance - 11.36).abs() <= 0.30, "got {advance:.2}px");
}
