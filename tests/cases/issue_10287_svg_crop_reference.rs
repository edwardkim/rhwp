//! 관계형. 원본 크기가 생략된 그림의 축별 자르기 추정과 명시한 크기의 적용 순서를 검사한다.
//! 주석 갱신 2026-12-22 12:18 KST.
//! 근거는 src/renderer/svg.rs의 compute_image_crop_src와 #10287의 자르기 범위 계약이다.
//! 공개 SVG API에 16×12 합성 JPEG를 직접 넣어 원본 단위로 계산한 자르기 창을 대조한다.
//! 문서 조판이나 화면 픽셀을 측정하지 않으므로 한컴 인쇄본과의 일치율은 해당하지 않는다.

use image::ImageEncoder;
use rhwp::renderer::render_tree::{
    BoundingBox, ImageNode, PageRenderTree, RenderNode, RenderNodeType,
};
use rhwp::renderer::svg::SvgRenderer;

fn crop_view_box(crop: (i32, i32, i32, i32), size: Option<(u32, u32)>) -> [f64; 4] {
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .write_image(&[128; 16 * 12], 16, 12, image::ExtendedColorType::L8)
        .unwrap();
    let mut image = ImageNode::new(1, Some(jpeg));
    image.crop = Some(crop);
    image.original_size_hu = size;
    let mut tree = PageRenderTree::new(0, 300.0, 200.0);
    tree.root.children.push(RenderNode::new(
        1,
        RenderNodeType::Image(image),
        BoundingBox::new(0.0, 0.0, 200.0, 100.0),
    ));
    let mut renderer = SvgRenderer::new();
    renderer.render_tree(&tree);
    let svg = roxmltree::Document::parse(renderer.output()).unwrap();
    let viewport = svg
        .descendants()
        .find(|node| node.has_tag_name("image"))
        .and_then(|image| image.parent_element())
        .expect("그림을 감싸는 요소");
    assert!(viewport.has_tag_name("svg") && viewport != svg.root_element());
    viewport
        .attribute("viewBox")
        .unwrap()
        .split_whitespace()
        .map(|value| value.parse().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

#[test]
fn inferred_scale_cannot_move_the_crop_outside_the_bitmap() {
    // x 또는 y의 시작점이 0인 축에서 37.5 HU/px로 추정하면 다른 축의 시작점이
    // 그림을 벗어난다. 명시한 크기가 없는 경우에만 표준 75 HU/px로 돌아간다.
    let lower = (0, 675, 600, 825);
    let right = (900, 0, 1125, 450);
    let explicit = Some((600, 450));
    assert_eq!(crop_view_box(lower, None), [0.0, 9.0, 8.0, 2.0]);
    assert_eq!(crop_view_box(right, None), [12.0, 0.0, 3.0, 6.0]);
    assert_eq!(crop_view_box(lower, explicit), [0.0, 18.0, 16.0, 4.0]);
    assert_eq!(crop_view_box(right, explicit), [24.0, 0.0, 6.0, 12.0]);

    // 같은 폭으로 추정해도 그림 안에 들어오는 창은 37.5 HU/px를 유지한다.
    let inside = (0, 75, 600, 300);
    assert_eq!(crop_view_box(inside, None), [0.0, 2.0, 16.0, 6.0]);
}
