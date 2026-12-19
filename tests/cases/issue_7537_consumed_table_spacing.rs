//! #7537: a whole inline table has already consumed its stored trailing gap.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

#[test]
fn continuous_hwpx_tables_do_not_push_the_page_tail_heading_out() {
    let source = include_bytes!("../../samples/issue7537/ent_out.hwpx");
    let doc = HwpDocument::new(source).unwrap();
    assert_eq!(doc.page_count(), 6);
    let page: Value = serde_json::from_str(&doc.get_page_of_position(0, 38).unwrap()).unwrap();
    assert_eq!(page["page"], 2, "Hancom Print places the heading on page 3");
    let info: Value = serde_json::from_str(&doc.get_page_info(2).unwrap()).unwrap();
    let layout: Value = serde_json::from_str(&doc.get_page_text_layout(2).unwrap()).unwrap();
    let footer_top = info["footerArea"]["y"].as_f64().unwrap();
    let runs = layout["runs"].as_array().unwrap();
    let heading: Vec<_> = runs
        .iter()
        .filter(|r| r["paraIdx"] == 38 && r.get("cellIdx").is_none())
        .collect();
    assert!(!heading.is_empty());
    for run in heading {
        let bottom = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap();
        assert!(
            bottom <= footer_top + 1.0,
            "heading bottom {bottom} vs footer {footer_top}"
        );
    }
}
