//! 관계형. 유효하지 않은 그라데이션이 기존 단색으로 그려지는지와
//! 실제로 그리기를 시도한 횟수를 같은 합성 사각형에서 대조한다.
//! 주석 갱신 2026-12-16T10:47:35+09:00. 직전 파일 커밋 2026-12-16T02:13:39+09:00 (`c2ca36e73ab`).
//! 근거는 mydocs/working/task_m100_10357_stage1.md다. 합성 셰이더 실패 횟수를
//! 검사하므로 인쇄 문서의 전쪽 실루엣 수치는 해당하지 않는다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
use rhwp::renderer::render_tree::{BoundingBox, RectangleNode};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::renderer::{GradientFillInfo, ShapeStyle};

fn rectangles(counts: &[Option<usize>]) -> PageLayerTree {
    let bounds = BoundingBox::new(0.0, 0.0, 64.0, 16.0);
    let mut ops = Vec::new();
    for (i, count) in counts.iter().enumerate() {
        let gradient = count.map(|n| {
            Box::new(GradientFillInfo {
                gradient_type: 1,
                angle: 0,
                center_x: 50,
                center_y: 50,
                colors: vec![0x00ff_0000; n],
                positions: vec![],
            })
        });
        let style = ShapeStyle {
            fill_color: Some(if *count == Some(0) {
                0x0000_00ff
            } else {
                0x00ff_0000
            }),
            ..Default::default()
        };
        ops.push(PaintOp::rectangle(
            BoundingBox::new(i as f64 * 16.0, 0.0, 16.0, 16.0),
            RectangleNode::new(0.0, style, gradient),
        ));
    }
    PageLayerTree::new(64.0, 16.0, LayerNode::leaf(bounds, None, ops))
}

#[test]
fn only_missing_gradient_shaders_are_counted_and_the_count_is_per_call() {
    let renderer = SkiaLayerRenderer::new();
    let run = |counts: &[Option<usize>]| {
        renderer
            .render_raster_with_options(&rectangles(counts), Default::default())
            .unwrap()
    };
    let output = run(&[Some(0), Some(1), Some(4097), None]);
    assert_eq!(output.diagnostics.gradient_fallbacks, 3);
    let image = image::load_from_memory(&output.bytes).unwrap().to_rgba8();
    assert_eq!(image.get_pixel(8, 8).0, [255, 0, 0, 255]);
    for x in [24, 40, 56] {
        assert_eq!(image.get_pixel(x, 8).0, [0, 0, 255, 255]);
    }
    let valid = run(&[None, Some(2), Some(4096)]);
    assert_eq!(valid.diagnostics.gradient_fallbacks, 0);
}
