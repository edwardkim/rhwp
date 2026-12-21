//! The unpositioned author probe has independent Hancom 2020 Print coordinates.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn equation_nodes<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    if matches!(node.node_type, RenderNodeType::Equation(_)) {
        out.push(node);
    }
    for child in &node.children {
        equation_nodes(child, out);
    }
}

#[test]
fn unpositioned_inline_equation_matches_print_baseline_in_both_generations() {
    for compat in [false, true] {
        let mut core = DocumentCore::from_bytes(include_bytes!(
            "../../samples/issue10146/repro_unpositioned_eq_nolineseg.hwpx"
        ))
        .unwrap();
        core.set_hangul2024_compat(compat);
        assert_eq!(core.page_count(), 1);
        let tree = core.build_page_render_tree(0).unwrap();
        let mut equations = Vec::new();
        equation_nodes(&tree.root, &mut equations);
        assert_eq!(equations.len(), 1);
        let node = equations[0];
        let RenderNodeType::Equation(eq) = &node.node_type else {
            unreachable!()
        };
        let glyph_baseline = node.bbox.y + eq.layout_box.y + eq.layout_box.baseline;
        assert!(
            (glyph_baseline - 126.821 * 4.0 / 3.0).abs() <= 1.0,
            "Hancom baseline 126.821pt; candidate {glyph_baseline}px (compat2024={compat})"
        );
    }
}

#[test]
fn containing_legacy_reservation_keeps_natural_paint_origin() {
    for bytes in [
        include_bytes!("../../samples/issue7873/eq-font-state-doc.hwpx").as_slice(),
        include_bytes!("../../tests/fixtures/issue7873/eq-rm-quarterspace-original.hwpx")
            .as_slice(),
    ] {
        let mut core = DocumentCore::from_bytes(bytes).unwrap();
        core.set_hangul2024_compat(false);
        let tree = core.build_page_render_tree(0).unwrap();
        let mut equations = Vec::new();
        equation_nodes(&tree.root, &mut equations);
        assert!(!equations.is_empty());
        for node in equations {
            let RenderNodeType::Equation(eq) = &node.node_type else {
                unreachable!()
            };
            assert!(eq.layout_box.width <= node.bbox.width + 1e-8);
            assert_eq!(eq.layout_box.y, 0.0);
        }
    }
}

#[test]
fn character_border_uses_the_line_baseline_above_ordinary_ascent() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10146/repro_unpositioned_eq_nolineseg.hwpx"
    ))
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    fn line_edges(node: &RenderNode, y: &mut Vec<f64>) {
        if let RenderNodeType::Line(edge) = &node.node_type {
            if (edge.y2 - edge.y1).abs() < 0.01 && (edge.x2 - edge.x1).abs() > 200.0 {
                y.push(edge.y1);
            }
        }
        for child in &node.children {
            line_edges(child, y);
        }
    }
    let mut edges = Vec::new();
    line_edges(&tree.root, &mut edges);
    edges.sort_by(f64::total_cmp);
    assert_eq!(edges.len(), 2, "{edges:?}");
    assert!((edges[0] - 135.53).abs() <= 1.0, "{edges:?}");
    assert!((edges[1] - 175.33).abs() <= 1.0, "{edges:?}");
}
