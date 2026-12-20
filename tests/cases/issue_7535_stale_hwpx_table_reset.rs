//! #7535: source page-start records may outlive a change to the preceding flow.
//! Both original public HWPX files were independently printed by Hancom 2024.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;

const CONTINUOUS: &[u8] = include_bytes!("../../samples/issue7535/g3_05.hwpx");
const SAVED: &[u8] = include_bytes!("../../samples/issue7535/g3_0927.hwpx");

fn page(doc: &HwpDocument, paragraph: u32) -> u64 {
    let value: serde_json::Value =
        serde_json::from_str(&doc.get_page_of_position(0, paragraph).unwrap()).unwrap();
    value["page"].as_u64().unwrap()
}

#[test]
fn stale_zero_after_continuous_source_does_not_split_title_from_table() {
    let doc = HwpDocument::new(CONTINUOUS).unwrap();
    assert_eq!(doc.page_count(), 6);
    assert_eq!(page(&doc, 39), 3);
    assert_eq!(page(&doc, 40), 3);
}

#[test]
fn editing_releases_old_table_page_boundary_and_survives_saves() {
    let mut doc = HwpDocument::new(SAVED).unwrap();
    // The original full table legitimately starts the fourth page.
    assert_eq!(doc.page_count(), 6);
    assert_eq!(page(&doc, 39), 2);
    assert_eq!(page(&doc, 40), 3);
    for cell in 0..8u32 {
        let count = doc.get_cell_paragraph_count(0, 40, 0, cell).unwrap();
        let first = doc.get_cell_paragraph_length(0, 40, 0, cell, 0).unwrap();
        let last = doc
            .get_cell_paragraph_length(0, 40, 0, cell, count - 1)
            .unwrap();
        if count > 1 || first > 8 {
            doc.delete_range_in_cell(0, 40, 0, cell, 0, first.min(8), count - 1, last)
                .unwrap();
        }
    }
    for p in [29, 30, 33, 34, 35] {
        let len = doc.get_paragraph_length(0, p).unwrap();
        if len > 4 {
            doc.delete_text(0, p, 4, len - 4).unwrap();
        }
    }
    for save in 0..3 {
        assert_eq!(doc.page_count(), 5, "after {save} saves");
        assert_eq!(page(&doc, 39), 2);
        assert_eq!(page(&doc, 40), 2);
        doc = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    }
}
