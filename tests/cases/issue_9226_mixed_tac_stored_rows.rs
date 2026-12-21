//! #9226: Hancom-saved mixed TAC hosts follow each saved row, not each object's height.
use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn collect<'a>(node: &'a Value, kind: &str, result: &mut Vec<&'a Value>) {
    if node["type"] == kind {
        result.push(node);
    }
    for child in node["children"].as_array().into_iter().flatten() {
        collect(child, kind, result);
    }
}

#[test]
fn mixed_host_keeps_saved_page_and_horizontal_row_ownership() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/issue9226/mixed-reset-hancom2020.hwp"
    ))
    .unwrap();
    assert_eq!(doc.page_count(), 3);
    for (index, (table_count, shape_count)) in [(10, 13), (9, 15), (1, 2)].into_iter().enumerate() {
        let root: Value = serde_json::from_str(
            &doc.build_page_render_tree(index as u32)
                .unwrap()
                .root
                .to_json(),
        )
        .unwrap();
        let mut tables = Vec::new();
        let mut shapes = Vec::new();
        collect(&root, "Table", &mut tables);
        collect(&root, "Rect", &mut shapes);
        assert_eq!((tables.len(), shapes.len()), (table_count, shape_count));
        if index == 1 {
            let y = |node: &Value| node["bbox"]["y"].as_f64().unwrap();
            let x = |node: &Value| node["bbox"]["x"].as_f64().unwrap();
            // Independent 2020 Print: first two text boxes share the page's opening line.
            assert!((y(shapes[0]) - 136.01).abs() < 1.0);
            assert!((y(shapes[1]) - y(shapes[0])).abs() < 0.1);
            assert!((x(shapes[1]) - x(shapes[0]) - 193.97).abs() < 1.0);
            // Both subsequent table rows include their own upper outside margin.
            assert!((y(tables[0]) - 172.29).abs() < 1.0);
            assert!((y(tables[1]) - 261.95).abs() < 1.0);
        }
    }
}
