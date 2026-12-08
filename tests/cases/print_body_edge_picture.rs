//! 본문 시작점에 놓인 표지 그림은 인쇄 장치 좌표로 옮겨도 본문 안에 표시된다.
use rhwp::paint::{ClipKind, LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::BoundingBox;
use rhwp::DocumentCore;

const ORIGINAL: &[u8] =
    include_bytes!("../../samples/hwpx/rural-administration/rda-administration-2026.hwpx");

fn cover_picture(
    node: &LayerNode,
    body: Option<BoundingBox>,
) -> Option<(BoundingBox, BoundingBox)> {
    match &node.kind {
        LayerNodeKind::ClipRect {
            child,
            clip,
            clip_kind,
        } => {
            let body = if *clip_kind == ClipKind::Body {
                Some(*clip)
            } else {
                body
            };
            cover_picture(child, body)
        }
        LayerNodeKind::ClipPath { child, .. } => cover_picture(child, body),
        LayerNodeKind::Group { children, .. } => {
            children.iter().find_map(|child| cover_picture(child, body))
        }
        LayerNodeKind::Leaf { ops } => ops.iter().find_map(|op| match op {
            PaintOp::Image { bbox, image, .. } if image.bin_data_id == 3 => Some((*bbox, body?)),
            _ => None,
        }),
    }
}

#[test]
fn the_body_contains_the_print_device_frame_of_a_picture_at_its_top_edge() {
    let core = DocumentCore::from_bytes(ORIGINAL).unwrap();
    let frame_and_body = |profile| {
        let tree = core.build_page_layer_tree_with_profile(0, profile).unwrap();
        cover_picture(&tree.root, None).unwrap()
    };
    let (screen_picture, screen_body) = frame_and_body(RenderProfile::Screen);
    assert!(screen_body.contains(&screen_picture));
    assert_eq!(screen_picture.y, screen_body.y);

    let (print_picture, print_body) = frame_and_body(RenderProfile::Print);
    assert!(print_picture.y < screen_picture.y);
    assert!(print_body.contains(&print_picture));
}
