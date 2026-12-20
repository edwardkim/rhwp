//! 고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 새 파일.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9660, Native 2쪽 최저 100.00%, fresh WASM 2쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00, 100.00%.
//! WASM 쪽별 점수: 100.00, 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9660/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9660/wasm/silhouette.tsv.
//!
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
