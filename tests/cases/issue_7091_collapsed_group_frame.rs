//! 커서 좌표나 저장된 도형을 바꾸지 않고 최상위 벡터 묶음의 인쇄 외곽을 확인한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn verify_groups(node: &RenderNode, nested: bool, counts: &mut (usize, usize)) {
    let group = matches!(&node.node_type, RenderNodeType::Group(_));
    if let RenderNodeType::Group(frame) = &node.node_type {
        if nested {
            assert!(frame.paint_transform.is_none(), "안쪽 묶음까지 다시 늘어남");
        } else {
            let b = node.bbox;
            let right = node
                .children
                .iter()
                .map(|n| n.bbox.x + n.bbox.width)
                .fold(b.x, f64::max);
            let bottom = node
                .children
                .iter()
                .map(|n| n.bbox.y + n.bbox.height)
                .fold(b.y, f64::max);
            if let Some([sx, bx, by, sy, dx, dy]) = frame.paint_transform {
                assert!(sx >= 1.0 && sy >= 1.0 && (sx > 1.0 || sy > 1.0));
                assert_eq!((bx, by), (0.0, 0.0));
                assert!((sx * b.x + dx - b.x).abs() < 0.001);
                assert!((sy * b.y + dy - b.y).abs() < 0.001);
                assert!((sx * right + dx - b.x - b.width).abs() < 0.1);
                assert!((sy * bottom + dy - b.y - b.height).abs() < 0.1);
                counts.0 += 1;
            } else {
                assert!((right - b.x - b.width).abs() < 0.1);
                assert!((bottom - b.y - b.height).abs() < 0.1);
                counts.1 += 1;
            }
        }
    }
    for child in &node.children {
        verify_groups(child, nested || group, counts);
    }
}

#[test]
fn zero_current_size_vector_groups_fill_the_print_frame_once() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    // 50쪽의 연결 장치 네 개는 이미 원본 크기에 맞아 배율이 필요 없다.
    for (page, expected) in [(50, (4, 4)), (140, (6, 0))] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let mut counts = (0, 0);
        verify_groups(&tree.root, false, &mut counts);
        assert_eq!(counts, expected, "{page}쪽의 확대·유지한 묶음");
    }
}
