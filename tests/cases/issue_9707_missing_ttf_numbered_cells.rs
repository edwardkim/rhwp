//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 새 파일.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9707, Native 2쪽 최저 100.00%, fresh WASM 2쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00, 100.00%.
//! WASM 쪽별 점수: 100.00, 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9707/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9707/wasm/silhouette.tsv.
//!
//! #9707: the absent TTF's language slots resolve independently and reflow numbered cells.
use rhwp::{renderer::font_environment::FontEnvironment, DocumentCore};
use serde_json::{json, Value};

#[test]
fn missing_source_font_reflows_numbered_cells_using_actual_substitute_programs() {
    let mut doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9707/numbered_cells_missing_font.hwpx"
    ))
    .unwrap();
    doc.set_hangul2024_compat(true);
    // Host observations use a 32-byte program identity. Short placeholder IDs
    // deliberately cannot authorize a new row layout.
    let hb = "01".repeat(32);
    let hcr = "02".repeat(32);
    let programs = json!([
        {"query":"Haansoft Batang","family":"Haansoft Batang","programId":hb,"trueType":true},
        {"query":"한컴바탕","family":"Haansoft Batang","programId":hb,"trueType":true},
        {"query":"HCR Batang","family":"HCR Batang","programId":hcr,"trueType":true},
        {"query":"함초롬바탕","family":"HCR Batang","programId":hcr,"trueType":true}
    ]);
    let env =
        FontEnvironment::from_available_programs(&doc.document().doc_info, &programs.to_string())
            .unwrap()
            .unwrap();
    let serialized = serde_json::to_value(&env).unwrap();
    assert_eq!(
        serialized["replaceSourceMetricsFor"],
        json!(["NoSuchFont Narrow"])
    );
    let slots = serialized["documentSubstitutions"].as_array().unwrap();
    for lang in 0..7 {
        let slot = slots
            .iter()
            .find(|slot| slot["source"] == "NoSuchFont Narrow" && slot["languageSlot"] == lang)
            .unwrap();
        assert_eq!(
            slot["target"],
            if lang == 2 {
                "HCR Batang"
            } else {
                "Haansoft Batang"
            }
        );
    }
    doc.set_font_environment(Some(env)).unwrap();
    assert_eq!(doc.page_count(), 2);
    let page: Value =
        serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
    let table = page["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|control| control["type"] == "table")
        .unwrap();
    let cells = table["cells"].as_array().unwrap();
    assert_eq!(cells.len(), 12);
    // 2024 Print uses 12 two-line rows, approximately 38.4 px per row.
    for cell in cells {
        let height = cell["h"].as_f64().unwrap();
        assert!((height - 38.4).abs() < 1.0, "{cell}");
    }
}
