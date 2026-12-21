//! #10077: actual document equation layout, with measured Hancom 2020 Print controls.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn equations<'a>(node: &'a RenderNode, out: &mut Vec<&'a LayoutBox>) {
    if let RenderNodeType::Equation(eq) = &node.node_type {
        out.push(eq.layout_box.as_ref());
    }
    for child in &node.children {
        equations(child, out);
    }
}

fn glyph_x(node: &LayoutBox, glyph: char, x: f64) -> Option<f64> {
    let x = x + node.x;
    match &node.kind {
        LayoutKind::HancomGlyphs(run) => run
            .glyphs
            .chars()
            .position(|c| c == glyph)
            .map(|i| x + run.positions[i]),
        LayoutKind::FontGlyph { text, .. } if text.starts_with(glyph) => Some(x),
        LayoutKind::Symbol(text) | LayoutKind::MathSymbol(text) if text.starts_with(glyph) => {
            Some(x)
        }
        LayoutKind::Row(children) => children.iter().find_map(|child| glyph_x(child, glyph, x)),
        _ => None,
    }
}

#[test]
fn hancom_explicit_spaces_and_symbol_positions_match_independent_print() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10077/10077-equations.hwpx"
    ))
    .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let mut layouts = Vec::new();
    equations(&page.root, &mut layouts);
    assert_eq!(layouts.len(), 11);
    let expect_px = |actual: f64, expected_pt: f64| {
        assert!(
            (actual - expected_pt * 4.0 / 3.0).abs() <= 1.0,
            "actual {actual}px, expected {expected_pt}pt"
        );
    };
    let position = |i: usize, ch| glyph_x(layouts[i], ch, 0.0).unwrap();
    expect_px(position(1, '\u{e0fc}') - position(0, '\u{e0fc}'), 1.4392);
    assert_eq!(
        serde_json::to_value(layouts[2]).unwrap(),
        serde_json::to_value(layouts[3]).unwrap()
    );
    expect_px(position(4, '\u{e0e6}') - position(4, '\u{e0e5}'), 20.269);
    expect_px(position(5, '\u{e0e6}') - position(5, '\u{e0e5}'), 18.83);
    for i in [6, 7] {
        expect_px(position(i, '\u{e001}') - position(i, '\u{e000}'), 18.7099);
    }
    expect_px(position(9, '\u{e0e6}') - position(8, '\u{e0e6}'), 1.4392);
    // 10pt absolute-value delimiters have a 1650 HU source width.
    expect_px(layouts[10].width, 16.5);
}
