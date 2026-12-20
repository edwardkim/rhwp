//! 관계형 — #10259 그림 저장소의 공유와 변환된 부모 아래의 그림 소유권을 검사한다.
//! 주석 갱신 2026-12-13 11:16 KST
//! 합성 바이트와 PageRenderTree를 사용한 내부 API 계약이다. 실제 문서의
//! 배치나 픽셀을 비교하지 않으므로 Native·fresh WASM 시각 측정은 해당하지 않는다.

use rhwp::model::text_clip::{ClipCommand, TextClipPath};
use rhwp::paint::{LayerBuilder, LayerNode, LayerNodeKind, PaintOp, RenderProfile, ResourceArena};
use rhwp::renderer::render_tree::{
    BoundingBox, ImageNode, PageRenderTree, RectangleNode, RenderNode, RenderNodeType,
};
use rhwp::renderer::{ShadowStyle, ShapeStyle};

#[test]
fn arena_clones_share_image_bytes_but_keep_independent_id_tables() {
    let mut arena = ResourceArena::default();
    let source = vec![7; 4096];
    let id = arena.intern_image_bytes(&source);
    let mut copy = arena.clone();
    assert!(std::ptr::eq(
        arena.image_bytes(id).unwrap(),
        copy.image_bytes(id).unwrap()
    ));
    assert_eq!(arena.image_resource_key(id), copy.image_resource_key(id));
    let other = copy.intern_image_bytes(b"other");
    assert!(arena.image_bytes(other).is_none());
    drop(arena);
    assert_eq!(copy.image_bytes(id), Some(source.as_slice()));
    assert_eq!(copy.intern_image_bytes(&source), id);
}

fn images<'a>(layer: &'a LayerNode, out: &mut Vec<(&'a ImageNode, BoundingBox)>) {
    match &layer.kind {
        LayerNodeKind::ClipPath { child, .. } | LayerNodeKind::ClipRect { child, .. } => {
            images(child, out);
        }
        LayerNodeKind::Group { children, .. } => {
            for child in children {
                images(child, out);
            }
        }
        LayerNodeKind::Leaf { ops } => {
            for op in ops {
                if let PaintOp::Image { image, bbox, .. } = op {
                    out.push((image, *bbox));
                }
            }
        }
    }
}

#[test]
fn clipped_shadow_and_transforms_keep_the_picture_only_in_the_body() {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    let bytes = bytes.into_inner();
    let mut tree = PageRenderTree::new(0, 256.0, 256.0);
    let frame = BoundingBox::new(20.0, 20.0, 120.0, 80.0);
    let style = ShapeStyle {
        fill_color: Some(0xffffff),
        shadow: Some(ShadowStyle {
            shadow_type: 4,
            color: 0,
            offset_x: 1.0,
            offset_y: 1.0,
            alpha: 0,
        }),
        ..Default::default()
    };
    let mut rect = RectangleNode::new(0.0, style, None);
    rect.transform.skew = Some([1.0, 0.0, 0.25, 1.0, 0.0, 0.0]);
    rect.transform.rotation = 30.0;
    let mut parent = RenderNode::new(1, RenderNodeType::Rectangle(rect), frame);
    parent.paint_clip = Some(vec![TextClipPath {
        commands: vec![
            ClipCommand::Move(frame.x, frame.y),
            ClipCommand::Line(frame.x + frame.width, frame.y),
            ClipCommand::Line(frame.x, frame.y + frame.height),
            ClipCommand::Close,
        ],
        even_odd: false,
    }]);
    let screen = BoundingBox::new(40.0, 50.0, 10.0, 20.0);
    let print = BoundingBox::new(55.0, 50.0, 10.0, 20.0);
    let mut picture = RenderNode::new(
        2,
        RenderNodeType::Image(ImageNode::new(1, Some(bytes.clone()))),
        screen,
    );
    picture.print_bbox = Some(print);
    parent.children.push(picture);
    tree.root.children.push(parent);

    for (profile, expected) in [
        (RenderProfile::Screen, screen),
        (RenderProfile::HighQuality, print),
    ] {
        let page = LayerBuilder::new(profile).build(&tree);
        let LayerNodeKind::Group { children, .. } = &page.root.kind else {
            panic!("쪽 레이어 누락")
        };
        let LayerNodeKind::ClipPath { paths, child } = &children[0].kind else {
            panic!("도형의 바깥 clip 누락")
        };
        assert_eq!(Some(paths), tree.root.children[0].paint_clip.as_ref());
        let mut found = Vec::new();
        images(child, &mut found);
        assert_eq!(found.len(), tree.root.children[0].children.len());
        assert_eq!(found[0].0.data.as_deref(), Some(bytes.as_slice()));
        assert_eq!(found[0].1.x, expected.x);
    }
}
