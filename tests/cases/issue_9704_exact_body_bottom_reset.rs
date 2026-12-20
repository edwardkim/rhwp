//! #9704: a saved reset at the exact body bottom differs from one HU of slack.
use rhwp::DocumentCore;
use serde_json::Value;

#[test]
fn exact_bottom_and_one_hu_slack_match_the_independent_print_pages() {
    for (bytes, expected_pages, second_table_page) in [
        (
            &include_bytes!("../../samples/issue9704/touch_bottom.hwp")[..],
            4,
            2,
        ),
        (
            &include_bytes!("../../samples/issue9704/control_1hu_taller_body.hwp")[..],
            3,
            1,
        ),
    ] {
        let mut doc = DocumentCore::from_bytes(bytes).unwrap();
        doc.set_hangul2024_compat(true);
        assert_eq!(doc.page_count(), expected_pages);
        let layout: Value = serde_json::from_str(
            &doc.get_page_control_layout_native(second_table_page)
                .unwrap(),
        )
        .unwrap();
        assert!(layout["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|control| control["paraIdx"] == 3));
        if expected_pages == 4 {
            let page: Value =
                serde_json::from_str(&doc.get_page_control_layout_native(1).unwrap()).unwrap();
            assert!(page["controls"].as_array().unwrap().is_empty());
        }
    }
}
