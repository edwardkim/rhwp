use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

fn make_shape(doc: &mut HwpDocument, kind: &str, x: u32) -> Value {
    let result = doc
        .create_shape_control(
            &json!({
                "sectionIdx": 0, "paraIdx": 0, "charOffset": 0,
                "width": 9000, "height": 6750, "horzOffset": x, "vertOffset": 1000,
                "treatAsChar": false, "textWrap": "InFrontOfText", "shapeType": kind,
            })
            .to_string(),
        )
        .unwrap();
    let result: Value = serde_json::from_str(&result).unwrap();
    json!({"paraIdx": result["paraIdx"], "controlIdx": result["controlIdx"]})
}

fn assert_rendered_bbox(doc: &HwpDocument, shape: &Value, kind: &str) {
    let paragraph = shape["paraIdx"].as_u64().unwrap() as u32;
    let control = shape["controlIdx"].as_u64().unwrap() as u32;
    let bbox: Value = serde_json::from_str(&doc.get_shape_bbox(0, paragraph, control).unwrap())
        .expect("shape bounds");
    let layout: Value = serde_json::from_str(&doc.get_page_control_layout(0).unwrap()).unwrap();
    let node = layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| {
            item["type"] == kind && item["paraIdx"] == paragraph && item["controlIdx"] == control
        })
        .expect("rendered object");
    assert_eq!(bbox["pageIndex"], 0);
    assert_eq!(bbox["x"], node["x"]);
    assert_eq!(bbox["y"], node["y"]);
    assert_eq!(bbox["width"], node["w"]);
    assert_eq!(bbox["height"], node["h"]);
}

#[test]
fn shape_bbox_resolves_rendered_line_and_group_after_reopen() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    let line = make_shape(&mut doc, "line", 1000);
    let rectangle = make_shape(&mut doc, "rectangle", 11000);
    assert_rendered_bbox(&doc, &line, "line");
    assert_rendered_bbox(&doc, &rectangle, "shape");

    let group: Value = serde_json::from_str(
        &doc.group_shapes(&json!({"sectionIdx": 0, "targets": [line, rectangle]}).to_string())
            .unwrap(),
    )
    .unwrap();
    assert_rendered_bbox(&doc, &group, "group");
    for saved in [doc.export_hwp().unwrap(), doc.export_hwpx().unwrap()] {
        let reopened = HwpDocument::new(&saved).unwrap();
        assert_rendered_bbox(&reopened, &group, "group");
    }
}
