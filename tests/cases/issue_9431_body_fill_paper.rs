//! 관계형 회귀(#9431): 쪽 채우기 영역이 본문이어도 PNG의 여백은 흰 종이다.
//! 주석 갱신: 2026-12-24 21:34 KST (+0900). 새 파일이라 직전 커밋이 없다.
//! Native/fresh WASM Visual Sweep은 실행하지 않아 raw 일치율이 없다. 한컴 출력의 좌표를 기대값으로
//! 두지 않고, 종이의 불투명도와 전체·타일 그림의 관계만 검사한다.
//!
//! `samples/issue10147/vert-pair-none-2020.hwp`의 쪽 배경은 본문만 덮는다. 종이는 희므로
//! 여백이 투명하면 어두운 화면이나 색 있는 바탕에서 쪽이 잘려 보인다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::raster_pixels::{RasterPixels, RasterRegion};
use rhwp::renderer::render_tree::BoundingBox;
use rhwp::renderer::skia::SkiaLayerRenderer;

const BODY_FILL: &[u8] = include_bytes!("../../samples/issue10147/vert-pair-none-2020.hwp");

fn page_tree(profile: RenderProfile) -> PageLayerTree {
    DocumentCore::from_bytes(BODY_FILL)
        .unwrap()
        .build_page_layer_tree_with_profile(0, profile)
        .unwrap()
}

fn backgrounds<'a>(node: &'a LayerNode, out: &mut Vec<&'a PaintOp>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            children.iter().for_each(|child| backgrounds(child, out))
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            backgrounds(child, out)
        }
        LayerNodeKind::Leaf { ops } => out.extend(
            ops.iter()
                .filter(|op| matches!(op, PaintOp::PageBackground { .. })),
        ),
    }
}

fn background_mut(node: &mut LayerNode) -> Option<&mut PaintOp> {
    match &mut node.kind {
        LayerNodeKind::Group { children, .. } => children.iter_mut().find_map(background_mut),
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            background_mut(child)
        }
        LayerNodeKind::Leaf { ops } => ops
            .iter_mut()
            .find(|op| matches!(op, PaintOp::PageBackground { .. })),
    }
}

fn pixel(pixels: &RasterPixels, x: usize, y: usize) -> [u8; 4] {
    let start = y * pixels.stride + x * 4;
    pixels.bytes[start..start + 4].try_into().unwrap()
}

/// 배율의 나머지 때문에 종이를 일부만 덮는 마지막 가로·세로 줄은 모든 문서에서 반투명이다.
fn transparent_inside(pixels: &RasterPixels) -> usize {
    let (width, height) = (pixels.width as usize - 1, pixels.height as usize - 1);
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(pixels, x, y)[3] != 255)
        .count()
}

#[test]
fn margins_around_a_body_fill_are_opaque_white_paper() {
    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        let tree = page_tree(profile);
        let mut found = Vec::new();
        backgrounds(&tree.root, &mut found);
        // 쪽 배경 노드는 여전히 하나이며 자기 영역만 가진다.
        let [PaintOp::PageBackground { bbox, .. }] = found[..] else {
            panic!("쪽 배경 {}개", found.len());
        };
        assert!(bbox.x > 1.0 && bbox.width + 1.0 < tree.page_width);

        let pixels = SkiaLayerRenderer::new()
            .render_pixels_with_options(&tree, RasterRenderOptions::default())
            .unwrap();
        assert_eq!(pixel(&pixels, 0, 0), [255; 4], "{profile:?} 모서리");
        assert_eq!(transparent_inside(&pixels), 0, "{profile:?}");
    }
}

/// 흰 종이는 본문의 색 채우기 밑에 깔리고 타일로 나눠 그려도 같다.
#[test]
fn paper_stays_below_a_coloured_body_fill_and_in_every_tile() {
    let mut tree = page_tree(RenderProfile::Screen);
    let Some(PaintOp::PageBackground { bbox, background }) = background_mut(&mut tree.root) else {
        panic!("쪽 배경");
    };
    background.background_color = Some(0x0000ff);
    let inside = (bbox.x as usize + 3, bbox.y as usize + 3);

    let renderer = SkiaLayerRenderer::new();
    let options = RasterRenderOptions::default();
    let pixels = renderer.render_pixels_with_options(&tree, options).unwrap();
    assert_eq!(pixel(&pixels, inside.0, inside.1), [255, 0, 0, 255]);
    assert_eq!(pixel(&pixels, 0, 0), [255; 4]);

    let (width, height) = (pixels.width as usize, pixels.height as usize);
    let tiled = renderer
        .render_tiled_region_pixels_with_options(
            &tree,
            RasterRegion {
                x: 0.0,
                y: 0.0,
                width: width as f64,
                height: height as f64,
            },
            options,
        )
        .unwrap()
        .pixels;
    // 본문 밖 여백은 쪽 전체 그림과 바이트까지 같다.
    for (x, y) in [
        (0, 0),
        (width - 2, 0),
        (0, height - 2),
        (width - 2, height - 2),
        (width / 2, 1),
    ] {
        assert_eq!(pixel(&tiled, x, y), pixel(&pixels, x, y), "({x}, {y})");
    }
    assert_eq!(transparent_inside(&tiled), 0);
}

/// 쪽 배경이 없는 트리(겹쳐 그릴 부분 그림)는 종전처럼 투명하다.
#[test]
fn page_without_a_background_keeps_its_transparent_canvas() {
    let bounds = BoundingBox::new(0.0, 0.0, 40.0, 40.0);
    let tree = PageLayerTree::new(40.0, 40.0, LayerNode::leaf(bounds, None, Vec::new()));
    let pixels = SkiaLayerRenderer::new()
        .render_pixels_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    assert!(pixels.bytes.iter().all(|byte| *byte == 0));
}
