//! Mixed TAC host and lower-paper overlay must not push preceding body text.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn positions(node: &RenderNode, output: &mut Vec<(usize, f64, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if let Some(index) = run.para_index {
            if index < 5 && !run.text.trim().is_empty() && run.cell_context.is_none() {
                output.push((index, node.bbox.x, node.bbox.y));
            }
        }
    }
    for child in &node.children {
        positions(child, output);
    }
}

fn body(bytes: &[u8]) -> Vec<(usize, f64, f64)> {
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let mut output = Vec::new();
    positions(&page.root, &mut output);
    output
}

#[test]
fn absolute_in_front_shape_on_last_mixed_host_keeps_preceding_body() {
    for (same, split) in [
        (
            include_bytes!("../../samples/issue10074/10074-1col-same.hwpx").as_slice(),
            include_bytes!("../../samples/issue10074/10074-1col-split.hwpx").as_slice(),
        ),
        (
            include_bytes!("../../samples/issue10074/10074-2col-same.hwpx").as_slice(),
            include_bytes!("../../samples/issue10074/10074-2col-split.hwpx").as_slice(),
        ),
    ] {
        let same = body(same);
        let split = body(split);
        assert!((0..5).all(|i| same.iter().any(|(para, _, _)| *para == i)));
        assert_eq!(same.len(), split.len());
        for ((pi, x, y), (control_pi, cx, cy)) in same.iter().zip(&split) {
            assert_eq!(pi, control_pi);
            assert!(
                (x - cx).abs() <= 1.0 && (y - cy).abs() <= 1.0,
                "{same:?} vs {split:?}"
            );
            assert!(*y < 400.0, "body outside upper band: {y}");
        }
    }
}
