//! The two-column HWP5 issue author probes, checked with independent Hancom Print.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn label_y(node: &RenderNode, label: &str) -> Option<f64> {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.text.starts_with(label) {
            return Some(node.bbox.y + run.baseline);
        }
    }
    node.children.iter().find_map(|child| label_y(child, label))
}

#[test]
fn second_column_inline_equation_keeps_spacing_with_and_without_stored_lines() {
    let sources = [
        include_bytes!("../../samples/issue10145/repro_a_nols.hwp").as_slice(),
        include_bytes!("../../samples/issue10145/repro_a_withls.hwp").as_slice(),
    ];
    for source in sources {
        for compat in [false, true] {
            let mut core = DocumentCore::from_bytes(source).unwrap();
            core.set_hangul2024_compat(compat);
            assert_eq!(core.page_count(), 1);
            let page = core.build_page_render_tree(0).unwrap();
            let first = label_y(&page.root, "[COL1_TOP]").unwrap();
            let second = label_y(&page.root, "[COL2_TOP]").unwrap();
            let expected = (188.5536 - 107.6424) * 4.0 / 3.0;
            assert!(
                (second - first - expected).abs() <= 1.0,
                "column label y: {first}, {second} (compat2024={compat})"
            );
        }
    }
}
