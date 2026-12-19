//! #7623: preserve the source Unicode and the Hancom text presentation.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

#[test]
fn missing_sign_advance_and_white_circle_keep_the_print_positions() {
    let source = include_bytes!("../../samples/issue7623/issue7623.hwp");
    let doc = HwpDocument::new(source).unwrap();
    assert_eq!(doc.page_count(), 1);
    let layout: Value = serde_json::from_str(&doc.get_page_text_layout(0).unwrap()).unwrap();
    let runs = layout["runs"].as_array().unwrap();
    let title = runs
        .iter()
        .find(|r| r["text"].as_str().unwrap().starts_with('𝍲'))
        .unwrap();
    let first_advance = title["charX"][1].as_f64().unwrap();
    assert!((first_advance - title["fontSize"].as_f64().unwrap()).abs() <= 0.2);
    let circles: Vec<_> = runs
        .iter()
        .filter(|r| r["text"].as_str().unwrap().starts_with('⚪'))
        .collect();
    assert_eq!(circles.len(), 6);
    for circle in circles {
        let advance = circle["charX"][1].as_f64().unwrap();
        assert!(
            (advance - 15.52).abs() <= 0.2,
            "HCR Batang regular circle: {circle}"
        );
    }
}
