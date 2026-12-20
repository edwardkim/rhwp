//! #9660: a stored page reset after a Square table releases its exclusion band.
use rhwp::DocumentCore;
use serde_json::Value;

#[test]
fn following_tac_table_keeps_its_saved_page() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue9660/square-tac.hwpx"))
            .unwrap();
    doc.set_hangul2024_compat(true);
    assert_eq!(doc.page_count(), 2);
    let controls = |page| {
        let layout: Value =
            serde_json::from_str(&doc.get_page_control_layout_native(page).unwrap()).unwrap();
        layout["controls"].as_array().unwrap().clone()
    };
    let first = controls(0);
    assert!(first.iter().any(|c| c["paraIdx"] == 26));
    assert!(!first.iter().any(|c| c["paraIdx"] == 27));
    let second = controls(1);
    let table = second.iter().find(|c| c["paraIdx"] == 27).unwrap();
    assert!(
        (table["y"].as_f64().unwrap() - 29.72705 * 96.0 / 72.0).abs() <= 0.5,
        "{table}"
    );
}
