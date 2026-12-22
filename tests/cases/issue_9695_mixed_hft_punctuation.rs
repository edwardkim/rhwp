//! 한컴 2020 Hancom PDF에서 확인한 혼합 글꼴 칸의 괄호와 줄 나눔 (#9695).
use rhwp::document_core::DocumentCore;
use serde_json::Value;
use std::collections::BTreeMap;

#[test]
fn declared_latin_hft_slot_keeps_parenthesized_word_on_one_line() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9695/mixed-script-table.hwpx"
    ))
    .expect("open mixed script fixture");
    let layout: Value = serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    let mut rows = BTreeMap::<i64, Vec<(f64, &str)>>::new();
    for run in layout["runs"].as_array().unwrap() {
        let y = run["y"].as_f64().unwrap();
        let x = run["x"].as_f64().unwrap();
        rows.entry((y * 10.0).round() as i64)
            .or_default()
            .push((x, run["text"].as_str().unwrap()));
    }
    let text: Vec<String> = rows
        .into_values()
        .map(|mut runs| {
            runs.sort_by(|a, b| a.0.total_cmp(&b.0));
            runs.into_iter().map(|(_, t)| t).collect()
        })
        .collect();
    assert!(
        text.iter().any(|line| line.contains("종결용역(물품)대")),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|line| line.contains("(당해월 고용하고 있는 인원이며")),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|line| line.contains("다음 항목") && !line.contains("인원이며")),
        "{text:?}"
    );
}
