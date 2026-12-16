//! 관계형. 명시한 대시 간격이 이중선·삼중선의 모든 구성 획에 남는지 검사한다.
//! 주석 갱신 2026-12-16T10:47:35+09:00. 직전 파일 커밋 2026-12-16T02:13:40+09:00 (`60c8bed93ae`).
//! 근거는 mydocs/working/task_m100_10357_stage3.md다. 합성 직선 획 사이의
//! 상대적인 간격을 검사하므로 인쇄 문서의 전쪽 실루엣 수치는 해당하지 않는다.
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
