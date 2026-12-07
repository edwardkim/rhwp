//! 관계형·고정형: 공개 Native raster 경로의 기존 단위 검사를 integration 경로로 이관한다.
//! 주석 갱신: 2026-12-03 01:03 +0900. 직전 파일 변경 dc5f347ae87f (2026-11-19T03:00:33+09:00).
//! 한컴 바탕 HWP의 일반 한글·영문에 대해 글꼴 관측 설정 양쪽의 전체 쪽 RGBA를 대조한다.
//! 주석 갱신: 2026-11-07 13:59 +0900. 직전 파일 변경 1ab72b32062a5d694d1ad4e981434eaed365e731
//! (2026-11-05T13:04:12+09:00). 원 기호의 합성 paint 반례를 같은 공개 raster 경로에 추가한다.
//! 주석 갱신: 2026-11-05 11:40 (+0900). 직전 파일 변경 6097253468 (2026-10-24 15:11:35 +0900).
//! 기존 검사는 합성 paint 트리와 저장소 fixture 글꼴만 쓰며 실물 PDF 시각 측정을 대신하지 않는다.
//! 원 기호 추가 근거: 2026-11-07 ef77d740e1의 sungeo.hwp ↔ sungeo-hwp-2020.pdf 전94쪽.
//! 96 DPI·Print·보정 전2px raw 최저 Native99.98%/fresh WASM99.99%, 5쪽100.00%/99.99%.
//! 원본은 samples/basic/, PDF는 pdf/basic/에 있으며 양쪽94쪽 일치·같은5쪽 확대 판독을 마쳤다.
//! SHA·TSV·review·overlay: mydocs/pr/assets/planet6897_20261106/pr8611/r33-source-symbol/.
//! 추가 반례는 독립 PDF Wingdings glyph3의 em 윤곽을 검사하며 페이지 절대 배치 px 핀이 아니다.
//! 고정형은 합성 캔버스의 픽셀 색·잉크 폭 상한이고, 관계형은 같은 렌더러의 다른 입력끼리의 잉크 폭 비교다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
use rhwp::renderer::layer_renderer::{LayerRasterRenderer, RasterRenderOptions};
use rhwp::renderer::render_tree::{
    BoundingBox, ImageNode, PageBackgroundNode, PathNode, RawSvgNode, RectangleNode, TextRunNode,
};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::renderer::{GradientFillInfo, PathCommand, ShapeStyle, TextStyle};
fn decode_rgba(bytes: &[u8]) -> image::RgbaImage {
    image::load_from_memory(bytes).unwrap().to_rgba8()
}
fn assert_channel(pixel: image::Rgba<u8>, channel: usize, min: u8, max: u8) {
    assert!(
        pixel[channel] >= min && pixel[channel] <= max,
        "pixel={pixel:?} channel={channel} expected={min}..={max}"
    );
}
fn count_ink(image: &image::RgbaImage) -> usize {
    image.pixels().filter(|p| p[3] > 0).count()
}

#[test]
fn hwpx_flat_path_arc_draws_alongside_a_regular_arc() {
    // This one-page fixture uses saved/blank_hwpx.hwpx with two hp:arc objects.
    // At 96 dpi the flat red arc runs from (96, 96) to (192, 96).
    let document = rhwp::document_core::DocumentCore::from_bytes(include_bytes!(
        "../fixtures/native_skia_paths/collapsed-arc.hwpx"
    ))
    .unwrap();
    let image = decode_rgba(&document.render_page_png_native(0).unwrap());
    let red = image.get_pixel(144, 96).0;
    assert!(red[0] > 220 && red[1] < 30 && red[2] < 30, "{red:?}");
    assert!(image
        .pixels()
        .any(|pixel| pixel[2] > 220 && pixel[0] < 30 && pixel[1] < 30));
}

fn stroked_path_pixels(commands: Vec<PathCommand>) -> Vec<u8> {
    let bounds = BoundingBox::new(0.0, 0.0, 64.0, 64.0);
    let path = PathNode::new(
        commands,
        ShapeStyle {
            stroke_color: Some(0),
            stroke_width: 2.0,
            ..Default::default()
        },
        None,
    );
    let tree = PageLayerTree::new(
        bounds.width,
        bounds.height,
        LayerNode::leaf(bounds, None, vec![PaintOp::path(bounds, path)]),
    );
    SkiaLayerRenderer::new()
        .render_pixels_with_options(&tree, RasterRenderOptions::default())
        .unwrap()
        .bytes
}

#[test]
fn degenerate_path_arc_preserves_the_line_and_following_arc_origin() {
    use PathCommand::{ArcTo, LineTo, MoveTo};

    let start = MoveTo(8.0, 12.0);
    let tail = ArcTo(12.0, 12.0, 0.0, false, true, 44.0, 24.0);
    let expected = stroked_path_pixels(vec![start, LineTo(32.0, 12.0), tail]);
    assert!(expected.chunks_exact(4).any(|pixel| pixel[3] > 0));
    for (rx, ry) in [(0.0, 8.0), (8.0, 0.0), (1e-8, 8.0)] {
        let actual = stroked_path_pixels(vec![
            start,
            ArcTo(rx, ry, 0.0, false, true, 32.0, 12.0),
            tail,
        ]);
        assert!(actual == expected, "arc radii ({rx}, {ry})");
    }
}

#[test]
fn path_arc_after_close_starts_at_the_latest_move() {
    use PathCommand::{ArcTo, ClosePath, LineTo, MoveTo};

    // A second contour ensures that ClosePath returns to its own start.
    let outline = vec![
        MoveTo(4.0, 4.0),
        LineTo(8.0, 4.0),
        MoveTo(16.0, 32.0),
        LineTo(16.0, 44.0),
        LineTo(24.0, 44.0),
        ClosePath,
    ];
    let arc = ArcTo(12.0, 12.0, 0.0, false, true, 40.0, 32.0);
    let mut explicit = outline.clone();
    explicit.extend([MoveTo(16.0, 32.0), arc]);
    let mut implicit = outline;
    implicit.push(arc);
    assert!(stroked_path_pixels(implicit) == stroked_path_pixels(explicit));
}

#[test]
fn implicit_source_marker_ink_is_independent_of_display_face_and_scales_in_em() {
    // 독립 Print glyph3: UPEM2048, bbox(173,444)..(765,1036).
    // 원본의 em 계약을 서로 다른 합성 크기·장평·face에서 실제 raster로 소비한다.
    for (size, ratio) in [(32.0, 1.0), (64.0, 0.75)] {
        let mut reference = None;
        for family in ["RHWP Missing Marker Face", "RHWP Host Fixture"] {
            let bounds = BoundingBox::new(12.0, 4.0, size, 80.0);
            let run = TextRunNode {
                text: "\u{f09f}".into(),
                style: TextStyle {
                    font_family: family.into(),
                    font_size: size,
                    ratio,
                    color: 0x00800000,
                    ..Default::default()
                },
                char_shape_id: None,
                para_shape_id: None,
                section_index: None,
                para_index: None,
                char_start: None,
                cell_context: None,
                is_para_end: false,
                is_line_break_end: false,
                rotation: 0.0,
                is_vertical: false,
                char_overlap: None,
                border_fill_id: 0,
                baseline: 64.0,
                field_marker: Default::default(),
                layout_positions: Some(vec![0.0, size * ratio * 937.0 / 2048.0]),
                display_text: Some("•".into()),
            };
            let tree = PageLayerTree::new(
                100.0,
                90.0,
                LayerNode::leaf(bounds, None, vec![PaintOp::text_run(bounds, run)]),
            );
            let out = SkiaLayerRenderer::new()
                .try_with_font_data(&[include_bytes!(
                    "../fixtures/fonts/RHWPHostFixture-Regular.ttf"
                )
                .to_vec()])
                .unwrap()
                .render_raster_with_options(&tree, RasterRenderOptions::default())
                .unwrap();
            let image = decode_rgba(&out.bytes);
            if let Some(before) = reference.as_ref() {
                assert_eq!(
                    before, &image,
                    "표시 face가 원 기호의 잉크를 덮어쓰면 안 된다"
                );
            }
            let ink: Vec<_> = image
                .enumerate_pixels()
                .filter(|(_, _, p)| p[0] < 24 && p[1] < 24 && p[2] > 80 && p[3] > 200)
                .map(|(x, y, _)| (f64::from(x) + 0.5, f64::from(y) + 0.5))
                .collect();
            assert!(
                !ink.is_empty(),
                "명령만 생성하고 실제 잉크가 없으면 실패한다"
            );
            let cx = bounds.x + size * ratio * 469.0 / 2048.0;
            let cy = bounds.y + 64.0 - size * 740.0 / 2048.0;
            let rx = size * ratio * 296.0 / 2048.0;
            let ry = size * 296.0 / 2048.0;
            assert!(ink
                .iter()
                .all(|(x, y)| (x - cx).abs() <= rx + 1.0 && (y - cy).abs() <= ry + 1.0));
            let min_x = ink.iter().map(|(x, _)| *x).fold(f64::INFINITY, f64::min);
            let max_x = ink
                .iter()
                .map(|(x, _)| *x)
                .fold(f64::NEG_INFINITY, f64::max);
            let min_y = ink.iter().map(|(_, y)| *y).fold(f64::INFINITY, f64::min);
            let max_y = ink
                .iter()
                .map(|(_, y)| *y)
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((max_x - min_x + 1.0 - 2.0 * rx).abs() <= 2.0);
            assert!((max_y - min_y + 1.0 - 2.0 * ry).abs() <= 2.0);
            reference = Some(image);
        }
    }
}

#[test]
fn renders_gradient_background_hard_stops_opacity_and_radial_shapes() {
    let linear = GradientFillInfo {
        gradient_type: 1,
        angle: 90,
        center_x: 0,
        center_y: 50,
        colors: vec![0x000000ff, 0x00ff0000],
        positions: vec![0.0, 1.0],
    };
    let background = PageBackgroundNode {
        gradient: Some(Box::new(linear.clone())),
        background_color: None,
        border_color: None,
        border_width: 0.0,
        image: None,
    };
    let hard_stop = GradientFillInfo {
        colors: vec![0x000000ff, 0x000000ff, 0x00ff0000, 0x00ff0000],
        positions: vec![0.0, 0.5, 0.5, 1.0],
        ..linear.clone()
    };
    let radial = GradientFillInfo {
        gradient_type: 2,
        center_x: 50,
        ..linear.clone()
    };
    let tree = PageLayerTree::new(
        120.0,
        120.0,
        LayerNode::leaf(
            BoundingBox::new(0.0, 0.0, 120.0, 120.0),
            None,
            vec![
                PaintOp::page_background(BoundingBox::new(0.0, 0.0, 120.0, 120.0), background),
                PaintOp::rectangle(
                    BoundingBox::new(10.0, 10.0, 40.0, 20.0),
                    RectangleNode::new(
                        0.0,
                        ShapeStyle {
                            opacity: 0.5,
                            ..Default::default()
                        },
                        Some(Box::new(hard_stop)),
                    ),
                ),
                PaintOp::ellipse(
                    BoundingBox::new(10.0, 50.0, 40.0, 20.0),
                    rhwp::renderer::render_tree::EllipseNode::new(
                        ShapeStyle::default(),
                        Some(Box::new(radial)),
                    ),
                ),
                PaintOp::path(
                    BoundingBox::new(60.0, 50.0, 40.0, 20.0),
                    PathNode::new(
                        vec![
                            PathCommand::MoveTo(60.0, 50.0),
                            PathCommand::LineTo(100.0, 50.0),
                            PathCommand::LineTo(100.0, 70.0),
                            PathCommand::LineTo(60.0, 70.0),
                            PathCommand::ClosePath,
                        ],
                        ShapeStyle::default(),
                        Some(Box::new(linear)),
                    ),
                ),
            ],
        ),
    );
    let output = SkiaLayerRenderer::new()
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .expect("render gradient consumers");
    let image = decode_rgba(&output.bytes);
    let left = *image.get_pixel(2, 115);
    let right = *image.get_pixel(117, 115);
    assert_channel(left, 0, 240, 255);
    assert_channel(right, 2, 240, 255);
    let before_stop = *image.get_pixel(29, 20);
    let after_stop = *image.get_pixel(30, 20);
    assert!(
        before_stop[0] > after_stop[0] + 100,
        "hard stop must remain abrupt"
    );
    assert!(before_stop[2] + 100 < after_stop[2]);
    assert_channel(after_stop, 0, 85, 105); // 반투명 파랑과 빨강/파랑 배경의 합성
    assert_channel(*image.get_pixel(30, 60), 0, 240, 255);
    assert_channel(*image.get_pixel(12, 60), 2, 180, 230);
    assert_channel(*image.get_pixel(65, 60), 0, 200, 230);
    assert_channel(*image.get_pixel(95, 60), 2, 210, 240);
}

#[test]
fn renders_complete_svg_image_larger_than_a_raw_fragment() {
    // WMF/EPS의 완결 그림은 내장 래스터 때문에 조각보다 크다.
    // 큰 입력도 실제 그림을 그려야 하며 회색 decode fallback이면 실패한다.
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"><!--{}--><rect width=\"8\" height=\"8\" fill=\"#ff0000\"/></svg>",
        " ".repeat(4 * 1024 * 1024),
    );
    let tree = PageLayerTree::new(
        8.0,
        8.0,
        LayerNode::leaf(
            BoundingBox::new(0.0, 0.0, 8.0, 8.0),
            None,
            vec![PaintOp::image(
                BoundingBox::new(0.0, 0.0, 8.0, 8.0),
                ImageNode::new(1, Some(svg.into_bytes())),
                None,
            )],
        ),
    );
    let output = SkiaLayerRenderer::new()
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .expect("render complete SVG image");
    let image = decode_rgba(&output.bytes);
    let pixel = *image.get_pixel(4, 4);
    assert_channel(pixel, 0, 250, 255);
    assert_channel(pixel, 1, 0, 5);
    assert_channel(pixel, 2, 0, 5);
    assert_eq!(pixel[3], 255);
}

#[test]
fn text_glyph_fit_uses_layout_advance_without_distribution_spacing() {
    let render = |advance: f64, distribution: f64, letter_spacing: f64| {
        let bounds = BoundingBox::new(8.0, 0.0, 56.0, 56.0);
        let run = TextRunNode {
            text: "A".into(),
            style: TextStyle {
                font_family: "RHWP Host Fixture".into(),
                font_size: 32.0,
                extra_char_spacing: distribution,
                letter_spacing,
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline: 40.0,
            field_marker: Default::default(),
            layout_positions: Some(vec![0.0, advance]),
            display_text: None,
        };
        let tree = PageLayerTree::new(
            72.0,
            56.0,
            LayerNode::leaf(
                BoundingBox::new(0.0, 0.0, 72.0, 56.0),
                None,
                vec![PaintOp::text_run(bounds, run)],
            ),
        );
        let out = SkiaLayerRenderer::new()
            // The bundled fixture's A has a 900/1000em advance. A much
            // narrower source advance must control its painted width, without
            // relying on a contributor's installed system fallback face.
            .try_with_font_data(&[
                include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf").to_vec(),
            ])
            .unwrap()
            .render_raster_with_options(&tree, RasterRenderOptions::default())
            .unwrap();
        decode_rgba(&out.bytes)
    };
    let compact = render(8.0, 0.0, 0.0);
    let distributed = render(20.0, 12.0, 0.0);
    assert_eq!(
        compact, distributed,
        "배분 간격은 다음 글리프 원점을 옮기며 윤곽을 늘리지 않는다"
    );
    let ink_width = |image: &image::RgbaImage| {
        let columns: Vec<_> = (0..image.width())
            .filter(|x| (0..image.height()).any(|y| image.get_pixel(*x, y)[3] > 32))
            .collect();
        columns.last().unwrap() - columns.first().unwrap() + 1
    };
    assert!(
        ink_width(&compact) <= 9,
        "합의한 8px advance 안의 글리프가 뒤 글자를 침범하지 않는다: {}",
        ink_width(&compact)
    );
    // 넘치는 잉크만 칸 폭에 맞추는 #8319 계약에서 compact 는 잉크를 8px 로 누른다.
    // 음수 자간은 그 맞춤에서 빠지므로, 같은 원점 위상(advance 30.8 → 가운데 정렬
    // 이동 1px)에서 칸을 넘지 않는 자연 폭 렌더와 잉크 폭이 같아야 한다(#8613).
    let negative = render(8.0, 0.0, -2.0);
    let natural = render(30.8, 0.0, 0.0);
    assert_eq!(
        ink_width(&negative),
        ink_width(&natural),
        "음수 자간은 후속 원점의 겹침을 허용하며 글리프 자체를 압축하지 않는다"
    );
    assert!(
        ink_width(&negative) > ink_width(&compact),
        "음수 자간 글리프는 칸에 맞춘 compact 글리프보다 넓다: {} <= {}",
        ink_width(&negative),
        ink_width(&compact)
    );
}

#[test]
fn lao_vowel_and_tone_stay_attached_to_the_tall_base_in_hwpx() {
    let document = rhwp::DocumentCore::from_bytes(include_bytes!(
        "../fixtures/native_lao_marks/stacked-marks.hwpx"
    ))
    .unwrap();
    assert_eq!(document.page_count(), 1);
    let face =
        include_bytes!("../../vendor/rhwp-pdf-import-backend/src/fonts/assets/DejaVuSans.ttf");
    let renderer = SkiaLayerRenderer::new()
        .try_with_font_data(&[face.to_vec()])
        .unwrap();
    let page = document.build_page_layer_tree(0).unwrap();
    let output = renderer
        .render_raster_with_options(&page, Default::default())
        .unwrap();
    let image = decode_rgba(&output.bytes);

    // 관계형 검사. 같은 DejaVu Sans로 그린 자음·모음·성조를 비교한다.
    // 기준은 이 fixture의 잉크이며 한컴 Print 일치율이나 페이지 절대 좌표를 고정하지 않는다.
    let ink_pixels = |channel: usize| {
        image.enumerate_pixels().filter(move |&(_, _, pixel)| {
            let rgb = &pixel.0[..3];
            pixel[3] > 128
                && (0..3).all(|i| i == channel || rgb[channel].saturating_sub(rgb[i]) > 65)
        })
    };
    let ink_extent = |channel: usize| {
        let (mut top, mut bottom, mut right) = (u32::MAX, 0, 0);
        for (x, y, _) in ink_pixels(channel) {
            top = top.min(y);
            bottom = bottom.max(y);
            right = right.max(x);
        }
        assert!(top < bottom, "missing fixture ink in channel {channel}");
        (right, top, bottom)
    };
    let (_, base_top, base_bottom) = ink_extent(0);
    let base_height = base_bottom - base_top;
    let vowel = ink_extent(1);
    let toned = ink_extent(2);
    assert!(
        toned.0 <= vowel.0 + 1,
        "adding a tone moved the right edge from {} to {}",
        vowel.0,
        toned.0
    );
    for (channel, (right, top, bottom)) in [(1, vowel), (2, toned)] {
        let height = bottom - top;
        assert!(
            height >= base_height + 14,
            "base {base_height}, marked {height}"
        );
        // 음절 셰이핑은 자음 자체의 위치도 바꿀 수 있다. 해당 음절의 아래쪽
        // 자음 몸통을 기준으로 결합 부호가 오른쪽으로 이탈하는지 검사한다.
        let stem_right = ink_pixels(channel)
            .filter(|&(_, y, _)| y >= bottom - base_height / 2)
            .map(|(x, _, _)| x)
            .max()
            .expect("missing consonant ink");
        assert!(right <= stem_right + 1, "stem {stem_right}, marked {right}");
    }
}

#[test]
fn renders_arc_path_segments_as_ink() {
    let path = PathNode::new(
        vec![
            PathCommand::MoveTo(4.0, 12.0),
            PathCommand::ArcTo(8.0, 8.0, 0.0, false, true, 20.0, 12.0),
        ],
        ShapeStyle {
            stroke_color: Some(0x000000ff),
            stroke_width: 2.0,
            ..Default::default()
        },
        None,
    );
    let tree = PageLayerTree::new(
        24.0,
        18.0,
        LayerNode::leaf(
            BoundingBox::new(0.0, 0.0, 24.0, 18.0),
            None,
            vec![PaintOp::path(BoundingBox::new(4.0, 4.0, 16.0, 12.0), path)],
        ),
    );
    let output = SkiaLayerRenderer::new()
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .expect("render arc path");
    let image = decode_rgba(&output.bytes);

    assert!(count_ink(&image) > 8);
}

#[test]
fn renders_raw_svg_fragment_as_colored_ink() {
    let tree = PageLayerTree::new(
        32.0,
        24.0,
        LayerNode::leaf(
            BoundingBox::new(0.0, 0.0, 32.0, 24.0),
            None,
            vec![PaintOp::raw_svg(
                BoundingBox::new(4.0, 4.0, 18.0, 12.0),
                RawSvgNode::new(
                    "<rect x=\"0\" y=\"0\" width=\"18\" height=\"12\" fill=\"#00ff00\"/>"
                        .to_string(),
                ),
            )],
        ),
    );
    let output = SkiaLayerRenderer::new()
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .expect("render raw svg");
    let image = decode_rgba(&output.bytes);
    let green_ink = image
        .pixels()
        .filter(|pixel| pixel[0] < 48 && pixel[1] > 180 && pixel[2] < 48 && pixel[3] > 0)
        .count();

    assert!(
        green_ink > 100,
        "raw SVG fragment should render as green ink"
    );
}

#[test]
fn plain_hwp_pixels_match_the_observed_font_lookup_path() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let input = std::fs::read(root.join("samples/re-font-batang-hancom.hwp")).unwrap();
    let document = rhwp::DocumentCore::from_bytes(&input).unwrap();
    let font = std::fs::read(root.join("ttfs/opensource/NotoSansKR-Regular.ttf")).unwrap();
    let renderer = |observe| {
        SkiaLayerRenderer::new()
            .try_with_font_data(std::slice::from_ref(&font))
            .unwrap()
            .with_font_fallback_reporting(observe)
    };
    let fast = renderer(false);
    let observed = renderer(true);
    assert!(document.page_count() > 0);
    for page in 0..document.page_count() {
        let tree = document.build_page_layer_tree(page).unwrap();
        let render = |renderer: &SkiaLayerRenderer| {
            renderer
                .render_pixels_with_options(&tree, Default::default())
                .unwrap()
        };
        let pixels = render(&fast);
        let reference = render(&observed);
        assert_eq!(
            (pixels.width, pixels.height),
            (reference.width, reference.height)
        );
        assert!(pixels
            .bytes
            .chunks_exact(4)
            .any(|rgba| rgba[3] != 0 && rgba[0] < 128));
        assert!(pixels.bytes == reference.bytes, "page {}", page + 1);
    }
}

#[test]
fn tibetan_and_myanmar_stacks_match_the_supplied_font_in_hwpx() {
    // The green consonant stack and blue stack with vowel use the natural
    // 64 px RAQM/FreeType ink extents of the original fonts. The red unmarked
    // base retains its previous HWPX layout advance and nominal rendering.
    for (script, file, font, expected) in [
        (
            "Tibetan",
            include_bytes!("../fixtures/native_stacked_scripts/tibetan.hwpx").as_slice(),
            include_bytes!("../fixtures/native_stacked_scripts/tibetan.ttf").as_slice(),
            [(31, 74), (39, 54), (39, 78)],
        ),
        (
            "Myanmar",
            include_bytes!("../fixtures/native_stacked_scripts/myanmar.hwpx").as_slice(),
            include_bytes!("../fixtures/native_stacked_scripts/myanmar.ttf").as_slice(),
            [(31, 36), (64, 64), (105, 64)],
        ),
    ] {
        let core = rhwp::DocumentCore::from_bytes(file).unwrap();
        assert_eq!(core.page_count(), 1);
        let page = core.build_page_layer_tree(0).unwrap();
        let output = SkiaLayerRenderer::new()
            .try_with_font_data(&[font.to_vec()])
            .unwrap()
            .render_raster_with_options(&page, Default::default())
            .unwrap();
        let image = decode_rgba(&output.bytes);
        for (channel, (width, height)) in expected.into_iter().enumerate() {
            let mut left = u32::MAX;
            let mut top = u32::MAX;
            let mut right = 0;
            let mut bottom = 0;
            for (x, y, pixel) in image.enumerate_pixels() {
                if pixel[3] > 128
                    && (0..3).all(|i| i == channel || pixel[channel].saturating_sub(pixel[i]) > 65)
                {
                    left = left.min(x);
                    right = right.max(x);
                    top = top.min(y);
                    bottom = bottom.max(y);
                }
            }
            assert!(left < right && top < bottom, "{script} ink {channel}");
            let actual = (right - left + 1, bottom - top + 1);
            assert!(
                actual.0.abs_diff(width) <= 2 && actual.1.abs_diff(height) <= 2,
                "{script} run {channel}: {actual:?} vs ({width}, {height})"
            );
        }
    }
}

#[test]
fn tibetan_section_opening_line_keeps_the_saved_baseline_inside_its_box() {
    use rhwp::renderer::hwpunit_to_px;
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType, TextLineNode};

    fn section_opening_line(node: &RenderNode) -> Option<&TextLineNode> {
        match &node.node_type {
            RenderNodeType::TextLine(line)
                if line.section_index == Some(0)
                    && line.para_index == Some(0)
                    && line.line_index == Some(0) =>
            {
                Some(line)
            }
            _ => node.children.iter().find_map(section_opening_line),
        }
    }

    // 관계형: 같은 저장 줄의 기준선과 출력 줄을 비교한다.
    // 한컴 2024 Print 1쪽에서 Native·fresh WASM 모두 raw 100.00%를 확인했다.
    let fixture = include_bytes!("../../samples/issue8701/tibetan-stacked-resaved-2024.hwpx");
    let source = rhwp::parser::parse_document(fixture).unwrap();
    let saved = &source.sections[0].paragraphs[0].line_segs[0];
    assert!(saved.text_height < saved.baseline_distance);
    assert!(saved.baseline_distance <= saved.line_height);

    let mut core = rhwp::DocumentCore::from_bytes(fixture).unwrap();
    core.set_hangul2024_compat(true);
    let tree = core.build_page_render_tree(0).unwrap();
    let line = section_opening_line(&tree.root).expect("구역의 첫 저장 줄");
    let stored_baseline = hwpunit_to_px(saved.baseline_distance, 96.0);
    assert!((line.baseline - stored_baseline).abs() <= f64::EPSILON);
}
