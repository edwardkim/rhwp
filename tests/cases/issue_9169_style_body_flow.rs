//! #9169: style changes must immediately reconnect the following stored body lines.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

#[test]
fn style_application_has_the_same_page_count_as_the_text_edit_path() {
    let mut doc = HwpDocument::new(include_bytes!("../../samples/hwpx/hwpx-02.hwpx")).unwrap();
    let style: Value = serde_json::from_str(&doc.get_style_at(0, 58)).unwrap();
    let next_style = u32::from(style["id"] == 0);
    doc.apply_style(0, 58, next_style).unwrap();
    assert_eq!(
        doc.page_count(),
        5,
        "style application alone must recompute pagination"
    );
    let end = doc.get_paragraph_length(0, 58).unwrap();
    doc.insert_text(0, 58, end, "x").unwrap();
    doc.delete_text(0, 58, end, 1).unwrap();
    assert_eq!(doc.page_count(), 5);
    assert_eq!(
        HwpDocument::new(&doc.export_hwpx().unwrap())
            .unwrap()
            .page_count(),
        5
    );
}

#[test]
fn increasing_the_default_style_moves_the_last_math_row_to_page_two() {
    let mut doc = HwpDocument::new(include_bytes!("../../samples/hwpx/math-001.hwpx")).unwrap();
    assert!(doc.update_style_shapes(0, r#"{"fontSize":1500}"#, "{}"));
    assert_eq!(doc.page_count(), 2);
    let saved = doc.export_hwpx().unwrap();
    assert_eq!(HwpDocument::new(&saved).unwrap().page_count(), 2);
}
