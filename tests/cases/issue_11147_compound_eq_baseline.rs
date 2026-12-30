//! Unpositioned HWPX compound equations must align to the host baseline in
//! both Hancom 2022 and 2024 compatibility modes (#11147).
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
fn unpositioned_compound_hwpx_equation_matches_compat2024_baseline() {
    let bytes = include_bytes!("../../mydocs/pr/assets/issue_11147/synth_compound_eq.hwpx");

    let mut core_2022 = DocumentCore::from_bytes(bytes).unwrap();
    core_2022.set_hangul2024_compat(false);
    assert_eq!(core_2022.page_count(), 1);
    let tree_2022 = core_2022.build_page_render_tree(0).unwrap();

    let mut core_2024 = DocumentCore::from_bytes(bytes).unwrap();
    core_2024.set_hangul2024_compat(true);
    assert_eq!(core_2024.page_count(), 1);
    let tree_2024 = core_2024.build_page_render_tree(0).unwrap();

    let mut eqs_2022 = Vec::new();
    let mut eqs_2024 = Vec::new();
    equation_nodes(&tree_2022.root, &mut eqs_2022);
    equation_nodes(&tree_2024.root, &mut eqs_2024);
    assert_eq!(eqs_2022.len(), 1);
    assert_eq!(eqs_2024.len(), 1);

    let (RenderNodeType::Equation(eq_2022), RenderNodeType::Equation(eq_2024)) =
        (&eqs_2022[0].node_type, &eqs_2024[0].node_type)
    else {
        unreachable!()
    };

    assert!(
        eq_2022.layout_box.y > 0.0,
        "compound equation without linesegarray must project onto host baseline in compat=2022; got y={}",
        eq_2022.layout_box.y
    );

    assert!(
        (eq_2022.layout_box.y - eq_2024.layout_box.y).abs() <= 0.05,
        "compat=2022 layout_box.y ({}) must match compat=2024 ({})",
        eq_2022.layout_box.y,
        eq_2024.layout_box.y
    );

    let baseline_2022 = eqs_2022[0].bbox.y + eq_2022.layout_box.y + eq_2022.layout_box.baseline;
    let baseline_2024 = eqs_2024[0].bbox.y + eq_2024.layout_box.y + eq_2024.layout_box.baseline;
    assert!(
        (baseline_2022 - baseline_2024).abs() <= 0.5,
        "compat=2022 baseline ({baseline_2022}px) must match compat=2024 ({baseline_2024}px)"
    );
}
