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
