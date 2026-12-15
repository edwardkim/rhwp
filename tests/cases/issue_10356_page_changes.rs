//! 관계형. 명시적 쪽 나눔으로 만든 세 쪽에서 WASM 화면 무효화 토큰을 확인한다.
//! #10269와 같은 고정 입력으로 쪽 번호, 세대, 조회의 비파괴성을 비교한다.
#![cfg(feature = "wasm-api")]

use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

mod pages {
    include!("../support/raster_page_core.rs");
}

fn changes(doc: &HwpDocument, since: &str, full: bool, pages: &[u32]) -> String {
    let result: Value = serde_json::from_str(&doc.get_screen_page_changes_js(since)).unwrap();
    let revision = result["revision"].as_str().unwrap();
    assert_eq!(revision, revision.parse::<u64>().unwrap().to_string());
    assert_eq!(
        result,
        json!({
            "revision": revision,
            "pageCount": doc.page_count(),
            "full": full,
            "pages": pages,
        })
    );
    revision.to_owned()
}

#[test]
fn initial_invalid_and_future_tokens_request_a_full_refresh() {
    let doc = HwpDocument::from(pages::core(3, "ABC"));
    let current = changes(&doc, "", true, &[]);
    let future = (current.parse::<u64>().unwrap() + 1).to_string();
    for invalid in [
        format!("+{current}"),
        format!(" {current}"),
        format!("{current}.0"),
        "-1".to_owned(),
        "18446744073709551616".to_owned(),
        future,
    ] {
        assert_eq!(changes(&doc, &invalid, true, &[]), current);
    }
    assert_eq!(changes(&doc, &current, false, &[]), current);
}

#[test]
fn local_changes_are_sorted_unique_and_independent_for_each_reader() {
    let mut doc = HwpDocument::from(pages::core(3, "ABC"));
    let old = changes(&doc, "", true, &[]);
    doc.set_show_control_codes(true);
    let initial = changes(&doc, &old, true, &[]);
    assert_eq!(changes(&doc, &initial, false, &[]), initial);
    doc.toggle_hide_header_footer(2, true).unwrap();
    let first = changes(&doc, &initial, false, &[2]);
    assert_eq!(first, doc.page_generation(2).to_string());
    doc.toggle_hide_header_footer(0, true).unwrap();
    doc.toggle_hide_header_footer(0, false).unwrap();
    let latest = changes(&doc, &first, false, &[0]);
    assert_eq!(latest, doc.page_generation(0).to_string());
    assert_eq!(changes(&doc, &old, true, &[]), latest);
    assert_eq!(changes(&doc, &initial, false, &[0, 2]), latest);
    doc.clear_render_caches();
    assert_eq!(changes(&doc, &latest, false, &[]), latest);
    assert_eq!(changes(&doc, &initial, false, &[0, 2]), latest);
}

#[test]
fn a_local_body_edit_then_repagination_and_replacement_retire_old_tokens() {
    let mut doc = HwpDocument::from(pages::core(3, "ABC"));
    let initial = changes(&doc, "", true, &[]);
    doc.replace_body_text_local_native(0, 3, 1, 0, "Z").unwrap();
    let edited = changes(&doc, &initial, false, &[1]);
    doc.insert_page_break(0, 1, 1).unwrap();
    assert!(doc.page_count() > 3);
    let moved = changes(&doc, &edited, true, &[]);
    doc.toggle_hide_header_footer(1, true).unwrap();
    let latest = changes(&doc, &moved, false, &[1]);
    assert_eq!(changes(&doc, &edited, true, &[]), latest);
    doc.create_blank_document().unwrap();
    assert_eq!(doc.page_count(), 1);
    let blank = changes(&doc, &latest, true, &[]);
    assert_eq!(changes(&doc, &blank, false, &[]), blank);
}
