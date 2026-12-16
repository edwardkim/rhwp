//! 관계형: 합성 무늬의 선 중심에서 잉크와 배경을 구분하고 교차점의 불투명도를 검사한다.
//! 주석 갱신 2026-12-16T10:47:35+09:00. 직전 파일 커밋 2026-12-16T02:13:40+09:00 (`9d539572eb2`).
//! 무늬 번호·방향의 근거는 tests/cases/issue_8978_fill_pattern_index.rs와
//! pdf/issue8978/hancom-print/fill-patterns-0-6-2024.pdf다. 합성 레이어의 표본화 계약을 검사하므로
//! 실문서의 전쪽 Native·WASM raw 일치율은 이 검사의 측정값에 해당하지 않는다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::{
    layer_renderer::RasterRenderOptions,
    raster_pixels::RasterPixels,
    render_tree::{BoundingBox, RectangleNode},
    skia::SkiaLayerRenderer,
    PatternFillInfo, ShapeStyle,
};

fn render(
    hatch: i32,
    tile_size: f64,
    opacity: f64,
    profile: RenderProfile,
    scale: f64,
) -> RasterPixels {
    // A shape-local tile origin would shift both axes away from the page grid.
    let bounds = BoundingBox::new(2., 3., 19., 18.);
    let style = ShapeStyle {
        pattern: Some(PatternFillInfo {
            pattern_type: hatch,
            tile_size,
            pattern_color: 0x0000ff,
            background_color: 0xff0000,
        }),
        opacity,
        ..Default::default()
    };
    let op = PaintOp::rectangle(bounds, RectangleNode::new(0., style, None));
    let tree =
        PageLayerTree::with_profile(24., 24., LayerNode::leaf(bounds, None, vec![op]), profile);
    SkiaLayerRenderer::new()
        .render_pixels_with_options(
            &tree,
            RasterRenderOptions {
                scale,
                ..Default::default()
            },
        )
        .unwrap()
}

fn distance_to_ink(hatch: i32, x: f64, y: f64, period: f64) -> f64 {
    let nearest = |value: f64| {
        let phase = value.rem_euclid(period);
        phase.min(period - phase)
    };
    let falling = nearest(x - y) * std::f64::consts::FRAC_1_SQRT_2;
    let rising = nearest(x + y) * std::f64::consts::FRAC_1_SQRT_2;
    match hatch {
        0 => nearest(y),
        1 => nearest(x),
        2 => falling,
        3 => rising,
        4 => nearest(x).min(nearest(y)),
        5 => falling.min(rising),
        _ => unreachable!(),
    }
}

#[test]
fn magnified_hatches_keep_one_dot_strokes_across_tile_edges_and_corners() {
    let scale = 8.;
    for (tile_size, opacity) in [(8., 1.), (576. * 96. / 7200., 0.5)] {
        let period = tile_size * scale;
        let dot = period / 8.;
        for hatch in 0..6 {
            let pixels = render(hatch, tile_size, opacity, RenderProfile::Screen, scale);
            for (y, row) in pixels.bytes.chunks_exact(pixels.stride).enumerate() {
                for (x, pixel) in row.chunks_exact(4).enumerate() {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    if !(2. * scale..21. * scale).contains(&px)
                        || !(3. * scale..21. * scale).contains(&py)
                    {
                        assert_eq!(pixel[3], 0, "outside hatch {hatch} at ({x},{y})");
                        continue;
                    }
                    let alpha = pixel[3];
                    assert!(alpha.abs_diff((opacity * 255.).round() as u8) <= 1);
                    // Exclude the antialiased edge. The inner half must be solid
                    // ink even where two adjacent tiles share the stroke.
                    let distance = distance_to_ink(hatch, px, py, period);
                    if distance <= dot * 0.25 || distance >= dot * 0.75 {
                        let (ink, paper) = if distance <= dot * 0.25 {
                            (0, 2)
                        } else {
                            (2, 0)
                        };
                        assert!(pixel[ink].abs_diff(alpha) <= 8 && pixel[paper] <= 8,
                            "hatch {hatch}, period {period}, ({x},{y}), distance {distance}, {pixel:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn screen_sharpens_only_when_magnified_and_print_keeps_its_raster_tile() {
    let paint = |profile, scale| render(2, 8., 1., profile, scale).bytes;
    assert!(paint(RenderProfile::Screen, 1.) == paint(RenderProfile::Print, 1.));
    assert!(paint(RenderProfile::Screen, 8.) != paint(RenderProfile::Print, 8.));
}

#[test]
fn invalid_screen_hatches_leave_only_the_background() {
    for (hatch, size) in [
        (-1, 8.),
        (6, 8.),
        (0, 0.),
        (1, -8.),
        (2, f64::NAN),
        (3, f64::INFINITY),
        (4, f64::MAX),
        (5, f64::MIN_POSITIVE),
    ] {
        let pixels = render(hatch, size, 1., RenderProfile::Screen, 8.);
        let mut painted = 0;
        for pixel in pixels.bytes.chunks_exact(4).filter(|p| p[3] != 0) {
            assert_eq!(pixel, [0, 0, 255, 255]);
            painted += 1;
        }
        assert!(painted > 0);
    }
}
