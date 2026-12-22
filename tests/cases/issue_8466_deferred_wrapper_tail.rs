//! #8466: 중첩 1칸 자리차지 표가 다음 쪽으로 통째 이월될 때 바깥 여백은 흐름에 남는다.
//! 독립 한컴 2024 Print 두 형식 모두 8쪽이며, 모든 쪽에 같은 표 두 개가 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn outer_tables(node: &RenderNode, boxes: &mut Vec<[f64; 4]>) {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        let b = &node.bbox;
        boxes.push([b.x, b.y, b.width, b.height]);
        return;
    }
    for child in &node.children {
        outer_tables(child, boxes);
    }
}

#[test]
fn moved_wrapper_keeps_the_next_table_at_the_same_position_as_hancom_resave() {
    let mut hwp = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8466/nested-rowbreak-wrapper.hwp"
    ))
    .unwrap();
    let mut hwpx = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8466/nested-rowbreak-wrapper.hwpx"
    ))
    .unwrap();
    for doc in [&mut hwp, &mut hwpx] {
        doc.set_hangul2024_compat(true);
        assert_eq!(doc.page_count(), 8);
    }
    for page in 0..8 {
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        outer_tables(
            &hwp.build_page_render_tree(page).unwrap().root,
            &mut expected,
        );
        outer_tables(
            &hwpx.build_page_render_tree(page).unwrap().root,
            &mut actual,
        );
        assert_eq!(expected.len(), 2);
        assert_eq!(actual.len(), 2);
        for (a, e) in actual.iter().zip(&expected) {
            for (actual, expected) in a.iter().zip(e) {
                assert!(
                    (actual - expected).abs() < 0.6,
                    "{}쪽 표: {a:?} != {e:?}",
                    page + 1
                );
            }
        }
    }
}
