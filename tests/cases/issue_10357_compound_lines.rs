//! 관계형. 명시한 대시 간격이 이중선·삼중선의 모든 구성 획에 남는지 검사한다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
use rhwp::renderer::{
    render_tree::{BoundingBox, LineNode},
    skia::SkiaLayerRenderer,
    LineRenderType, LineStyle, StrokeDash,
};

#[test]
fn parallel_shafts_preserve_dash_phase() {
    for (kind, centers) in [
        (LineRenderType::Double, &[13, 27][..]),
        (LineRenderType::ThickThinDouble, &[14, 28]),
        (LineRenderType::ThinThickDouble, &[12, 26]),
        (LineRenderType::ThinThickThinTriple, &[11, 20, 28]),
    ] {
        let line = LineNode::new(
            4.,
            20.,
            68.,
            20.,
            LineStyle {
                width: 20.,
                line_type: kind,
                dash: StrokeDash::Dash,
                dash_pattern: Some(vec![8., 8.]),
                ..Default::default()
            },
        );
        let bounds = BoundingBox::new(0., 0., 72., 40.);
        let tree = PageLayerTree::new(
            72.,
            40.,
            LayerNode::leaf(bounds, None, vec![PaintOp::line(bounds, line)]),
        );
        let pixels = SkiaLayerRenderer::new()
            .render_pixels_with_options(&tree, Default::default())
            .unwrap();
        for &row in centers {
            for phase in 0..4 {
                let alpha = |x: usize| pixels.bytes[row * pixels.stride + 4 * x + 3];
                assert_eq!(alpha(7 + phase * 16), 255);
                assert_eq!(alpha(15 + phase * 16), 0);
            }
        }
    }
}
