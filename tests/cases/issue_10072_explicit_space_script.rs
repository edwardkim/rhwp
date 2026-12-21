//! Independent Hancom Print establishes that literal space operands preserve the formula tail.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::equation::parser::parse;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn equations(node: &RenderNode, out: &mut Vec<serde_json::Value>) {
    if let RenderNodeType::Equation(eq) = &node.node_type {
        out.push(serde_json::to_value(eq.layout_box.as_ref()).unwrap());
    }
    for child in &node.children {
        equations(child, out);
    }
}

fn has_kind(value: &serde_json::Value, kind: &str) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            map.contains_key(kind) || map.values().any(|child| has_kind(child, kind))
        }
        serde_json::Value::Array(items) => items.iter().any(|child| has_kind(child, kind)),
        _ => false,
    }
}

#[test]
fn explicit_script_spaces_keep_fraction_denominators_and_sum_limits() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10072/10072-equations.hwpx"
    ))
    .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let mut boxes = Vec::new();
    equations(&page.root, &mut boxes);
    assert_eq!(boxes.len(), 5);
    for layout in &boxes[..3] {
        assert!(has_kind(layout, "Fraction"), "{layout}");
    }
    assert!(has_kind(&boxes[3], "BigOp"));
    let big_op = &boxes[3].to_string();
    assert!(!big_op.contains("\"sup\":null"), "{big_op}");
    assert!(big_op.contains("\u{e067}"), "{big_op}");
    assert!(!boxes[4].to_string().contains("!="));
    assert_eq!(parse("a != 1"), parse("a neq 1"));
}

#[test]
fn optional_sum_glyph_does_not_require_private_font_in_canvaskit_preflight() {
    use rhwp::model::control::Control;
    use rhwp::paint::RenderProfile;

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_equation_native(0, 0, 0, "sum", 1100, 0)
        .unwrap();
    let control = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|item| matches!(item, Control::Equation(_)))
        .unwrap();
    core.set_equation_properties_native(0, 0, control, None, None, r#"{"fontName":"HYhwpEQ"}"#)
        .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let mut boxes = Vec::new();
    equations(&page.root, &mut boxes);
    assert_eq!(boxes.len(), 1);
    assert!(boxes[0].to_string().contains("\u{e067}"), "{}", boxes[0]);
    let report: serde_json::Value = serde_json::from_str(
        &core
            .get_canvaskit_document_preflight_native("default", RenderProfile::Screen)
            .unwrap(),
    )
    .unwrap();
    assert!(
        !report["requiredFontFamilies"]
            .as_array()
            .unwrap()
            .iter()
            .any(|family| {
                family
                    .as_str()
                    .is_some_and(|name| name.eq_ignore_ascii_case("HyhwpEQ"))
            }),
        "{report}"
    );
}
