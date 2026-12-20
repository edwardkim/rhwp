//! #7282: KGS public three-page sample, full-width stored Square table.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

#[test]
fn top_square_table_reserves_the_first_column_before_column_fit() {
    let source = include_bytes!("../../samples/issue7282/kgs-paper-template-dummy.hwp");
    let doc = HwpDocument::new(source).unwrap();
    let layout: Value = serde_json::from_str(&doc.get_page_text_layout(0).unwrap()).unwrap();
    let info: Value = serde_json::from_str(&doc.get_page_info(0).unwrap()).unwrap();
    let bottom = info["footerArea"]["y"].as_f64().unwrap();
    let center = info["width"].as_f64().unwrap() / 2.0;
    let runs = layout["runs"].as_array().unwrap();
    let title = runs
        .iter()
        .find(|run| {
            run["paraIdx"] == 0
                && run.get("cellIdx").is_none()
                && run["text"]
                    .as_str()
                    .is_some_and(|text| !text.trim().is_empty())
        })
        .expect("first body title below the shared table");
    let y = title["y"].as_f64().unwrap();
    let table: Value = serde_json::from_str(&doc.get_table_bbox(0, 0, 3).unwrap()).unwrap();
    let table_bottom = table["y"].as_f64().unwrap() + table["height"].as_f64().unwrap();
    assert!(
        (y - table_bottom).abs() <= 1.0,
        "stored title origin {y} and table bottom {table_bottom}"
    );
    let mut first = false;
    let mut second = false;
    for run in runs
        .iter()
        .filter(|r| r["paraIdx"] == 6 && r.get("cellIdx").is_none())
    {
        let x = run["x"].as_f64().unwrap();
        first |= x < center;
        second |= x > center;
    }
    assert!(
        first && second,
        "the third list item is divided across both columns in Hancom Print"
    );
    for run in runs.iter().filter(|r| {
        r["secIdx"] == 0
            && r["paraIdx"].as_u64().is_some_and(|pi| pi <= 19)
            && r.get("cellIdx").is_none()
    }) {
        let end = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap();
        assert!(end <= bottom + 1.0, "page 1 body overflow: {run}");
    }
    let p20: Value = serde_json::from_str(&doc.get_page_of_position(0, 20).unwrap()).unwrap();
    assert_eq!(p20["page"], 1);
    assert_eq!(doc.page_count(), 3);
}

#[test]
fn blank_after_bottom_square_table_owns_the_next_page_prefix() {
    let source = include_bytes!("../../samples/issue7282/kgs-paper-template-dummy.hwp");
    let doc = HwpDocument::new(source).unwrap();
    assert_eq!(doc.page_count(), 3);
    let blank: Value = serde_json::from_str(&doc.get_page_of_position(0, 69).unwrap()).unwrap();
    assert_eq!(blank["page"], 2);
    let layout: Value = serde_json::from_str(&doc.get_page_text_layout(2).unwrap()).unwrap();
    let runs = layout["runs"].as_array().unwrap();
    let first_text = runs
        .iter()
        .find(|run| {
            run["paraIdx"] == 70
                && run.get("cellIdx").is_none()
                && run["text"]
                    .as_str()
                    .is_some_and(|text| !text.trim().is_empty())
        })
        .expect("the first paragraph follows the carried blank line");
    // Hancom Print: body top 93.3 px plus one saved 1476 HU line = 113 px.
    assert!((first_text["y"].as_f64().unwrap() - 113.0).abs() <= 1.0);
}

#[test]
fn paper_table_above_its_host_preserves_the_saved_host_line_advance() {
    let source = include_bytes!("../../samples/issue7282/wide_paper_table_two_columns.hwp");
    let doc = HwpDocument::new(source).unwrap();
    assert_eq!(doc.page_count(), 2);
    let page: Value = serde_json::from_str(&doc.get_page_text_layout(0).unwrap()).unwrap();
    let runs = page["runs"].as_array().unwrap();
    let last_before = runs
        .iter()
        .find(|run| {
            run["paraIdx"] == 12
                && run["text"]
                    .as_str()
                    .is_some_and(|text| text.contains("voluptate id."))
        })
        .expect("last text before the table's empty host");
    let first_after = runs
        .iter()
        .find(|run| {
            run["paraIdx"] == 14
                && run["text"]
                    .as_str()
                    .is_some_and(|text| text.contains("Officia"))
        })
        .expect("first text after the table's empty host");
    // The original host occupies one complete 1600 HU row between these lines.
    // Hancom Print: last text y 779px, following text y 821.7px at 96dpi.
    let pitch = 1600.0 * 96.0 / 7200.0;
    let delta = first_after["y"].as_f64().unwrap() - last_before["y"].as_f64().unwrap();
    assert!(
        (delta - 2.0 * pitch).abs() <= 1.0,
        "saved two-line advance: {delta}"
    );
}
