//! #9192: 저장 줄이 다음 쪽으로 되감길 때 첫 행도 남은 영역에 들어가지 않는 부동 표.
use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn find_table(node: &Value) -> Option<&Value> {
    if node["type"] == "Table" && node["pi"] == 40 && node["ci"] == 0 {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(find_table)
}

#[test]
fn entire_overlay_table_starts_on_the_next_stored_page() {
    let core = DocumentCore::from_bytes(include_bytes!("../fixtures/issue9192/test_hwp.hwp"))
        .expect("public issue fixture");
    assert_eq!(core.page_count(), 2);
    let first: Value =
        serde_json::from_str(&core.build_page_render_tree(0).unwrap().root.to_json()).unwrap();
    let second: Value =
        serde_json::from_str(&core.build_page_render_tree(1).unwrap().root.to_json()).unwrap();
    assert!(find_table(&first).is_none());
    let table = find_table(&second).expect("the whole table must be owned by page 2");
    assert_eq!(table["rows"], 12);
    assert_eq!(table["cols"], 1);
    let bbox = &table["bbox"];
    // The independent Hancom 2020 PDF's table starts at 61.57, 77.52 px at 96 DPI.
    assert!((bbox["x"].as_f64().unwrap() - 61.57).abs() <= 1.0, "{bbox}");
    assert!((bbox["y"].as_f64().unwrap() - 77.52).abs() <= 1.0, "{bbox}");
    assert!(
        (bbox["h"].as_f64().unwrap() - 962.45).abs() <= 1.0,
        "{bbox}"
    );
}
