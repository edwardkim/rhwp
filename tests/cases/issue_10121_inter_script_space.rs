//! #10121: distinct script columns after an explicit space are measured from Hancom Print.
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

fn script_origins(node: &LayoutBox, x: f64, glyphs: &mut Vec<(char, f64)>) {
    let x = x + node.x;
    match &node.kind {
        LayoutKind::HancomGlyphs(run) if node.font_size < 12.0 => {
            glyphs.extend(run.glyphs.chars().zip(run.positions.iter().map(|p| x + p)));
        }
        LayoutKind::Row(children) => {
            for child in children {
                script_origins(child, x, glyphs);
            }
        }
        LayoutKind::Subscript { base, sub } => {
            script_origins(base, x, glyphs);
            script_origins(sub, x, glyphs);
        }
        LayoutKind::Superscript { base, sup } => {
            script_origins(base, x, glyphs);
            script_origins(sup, x, glyphs);
        }
        LayoutKind::SubSup { base, sub, sup } => {
            script_origins(base, x, glyphs);
            script_origins(sub, x, glyphs);
            script_origins(sup, x, glyphs);
        }
        _ => {}
    }
}

#[test]
fn separation_of_subscript_and_superscript_matches_print() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10121/10121-equations.hwpx"
    ))
    .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let mut layouts = Vec::new();
    equations(&page.root, &mut layouts);
    assert_eq!(layouts.len(), 3);
    // Independent PDF in points: the two script origins differ by 5.1572
    // for a backtick or 9.2350 for a tilde. Layout uses 96 DPI pixels.
    for (layout, expected) in layouts.iter().zip([5.1572, 9.2350]) {
        let mut glyphs = Vec::new();
        script_origins(layout, 0.0, &mut glyphs);
        let x1 = glyphs.iter().find(|(c, _)| *c == '\u{e034}').unwrap().1;
        let x2 = glyphs.iter().find(|(c, _)| *c == '\u{e035}').unwrap().1;
        let delta = x2 - x1;
        assert!(
            (delta - expected * 4.0 / 3.0).abs() <= 1.0,
            "{delta}: {glyphs:?}"
        );
    }
}
