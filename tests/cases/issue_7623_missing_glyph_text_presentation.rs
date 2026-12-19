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

    // Screen replay must prepare and consume the same actual glyph supplier.
    // Keep the source run and the other scalar (space) in the original face.
    let tree: Value = serde_json::from_str(&doc.get_page_layer_tree(0).unwrap()).unwrap();
    let mut pending = vec![&tree["root"]];
    let mut supplied_circles = 0;
    while let Some(node) = pending.pop() {
        if let Some(children) = node["children"].as_array() {
            pending.extend(children);
        }
        if let Some(child) = node.get("child") {
            pending.push(child);
        }
        if let Some(ops) = node["ops"].as_array() {
            for op in ops {
                if op["type"] == "textRun"
                    && op["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with('⚪'))
                {
                    assert_eq!(op["style"]["fontFamily"], "KoPub돋움체 Light");
                    assert_eq!(
                        op["glyphPaintFamilies"],
                        serde_json::json!([[0, "함초롬바탕"]])
                    );
                    supplied_circles += 1;
                }
            }
        }
    }
    assert_eq!(supplied_circles, 6);
    let preflight: Value = serde_json::from_str(
        &doc.get_canvaskit_document_preflight("default", "screen")
            .unwrap(),
    )
    .unwrap();
    assert!(preflight["requiredFontFamilies"]
        .as_array()
        .unwrap()
        .contains(&Value::from("함초롬바탕")));
    assert!(
        !preflight.to_string().contains("scriptTextRequiresShaping"),
        "the independent U+1D372 tally mark must not exclude its heading"
    );
}
