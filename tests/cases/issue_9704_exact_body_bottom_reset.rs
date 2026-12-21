//! 고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 새 파일.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9704-touch, Native 4쪽 최저 100.00%, fresh WASM 4쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00, 100.00, 100.00, 100.00%.
//! WASM 쪽별 점수: 100.00, 100.00, 100.00, 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9704/native/touch/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9704/wasm/touch/silhouette.tsv.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9704-control, Native 3쪽 최저 100.00%, fresh WASM 3쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00, 100.00, 100.00%.
//! WASM 쪽별 점수: 100.00, 100.00, 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9704/native/control/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9704/wasm/control/silhouette.tsv.
//!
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
