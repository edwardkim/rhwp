//! 관계형: 합성 TextRun·공개 fixture 글꼴의 glyph coverage·replay와 typed 실패를 검사한다.
//! 주석 갱신 2026-12-22T08:41:20+09:00. 직전 파일 변경 2026-12-22T08:41:18+09:00 (858bb641c9e4f8d62d50f0e4c27c0341c56cb88a).
//! 입력은 파일 내부 합성 문서·PageLayerTree 또는 저장소의 허가된 글꼴 fixture다.
//! API·소유·자원/합성 paint 계약이며 실물 문서 페이지의 조판 위치를 고정하지 않는다.
//! 이 assertion의 독립 한컴 PDF 대비 Native/fresh WASM raw 측정값은 비해당이다.
//! 별도 실물 시각·플랫폼 실행 근거: mydocs/pr/assets/seo-rii-20261107/validation-scope.md.
//! 엄격한 Native Skia 대안은 정확한 자원을 그리거나 원래 TextRun을 보존한다.
//! #7640: 시스템 face의 조회·paint 프로그램 일치와 명시 공급 스타일의 윤곽 소유도 검사한다.

//! 추가 주석 갱신: 2026-11-18T01:33:03+09:00; 직전 파일 변경: 050e78455ea22857665973be3cdb68981fd71cb0 2026-11-10T12:58:35+09:00.
//! 원본 TTF/TTC 선택의 합성 RGBA 검사 2개를 기존 Native CI 실행 모듈로 이관했다.
//! assertion·fixture·제품 바이트는 같으며 독립 한컴 페이지의 좌표 검사가 아니다.
//! 추가 주석 갱신: 2026-11-18T14:04:04+09:00; RGBA 동등성은 유지하고 실패 출력만 요약한다.

#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use std::io::Cursor;

use rhwp::paint::*;
use rhwp::renderer::layer_renderer::LayerRasterRenderer;
use rhwp::renderer::render_tree::{BoundingBox, FieldMarkerType, TextRunNode};
use rhwp::renderer::skia::{
    native_skia_glyph_run_replay_proof, NativeGlyphPreparationFailure,
    NativeGlyphRunReplayProofReason, SkiaLayerRenderer,
};
use rhwp::renderer::{PathCommand, TextStyle};

const TTF: &[u8] = include_bytes!("../fixtures/fonts/RHWPExactKerningSmoke.ttf");
const TTC: &[u8] = include_bytes!("../fixtures/fonts/RHWPExactFaceSmoke.ttc");
const VARIABLE: &[u8] =
    include_bytes!("../../ttfs/redistributable/happiness-sans/HappinessSansVF.ttf");

fn fallback_tree() -> PageLayerTree {
    let run = TextRunNode {
        text: "A".into(),
        style: TextStyle {
            font_family: "sans-serif".into(),
            font_size: 32.0,
            color: 0x0000ff,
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
        baseline: 32.0,
        field_marker: FieldMarkerType::None,
        layout_positions: None,
        display_text: None,
    };
    PageLayerTree::new(
        180.0,
        80.0,
        LayerNode::leaf(
            BoundingBox::new(0.0, 0.0, 180.0, 80.0),
            None,
            vec![PaintOp::text_run(
                BoundingBox::new(120.0, 5.0, 40.0, 40.0),
                run,
            )],
        ),
    )
}

fn source(tree: &PageLayerTree) -> TextSourceSpan {
    let LayerNodeKind::Leaf { ops } = &tree.root.kind else {
        unreachable!()
    };
    let PaintOp::TextRun {
        source: Some(source),
        ..
    } = &ops[0]
    else {
        unreachable!()
    };
    source.clone()
}

fn ops_mut(tree: &mut PageLayerTree) -> &mut Vec<PaintOp> {
    let LayerNodeKind::Leaf { ops } = &mut tree.root.kind else {
        unreachable!()
    };
    ops
}

fn variant(kind: TextVariantKind) -> PaintVariantMeta {
    let mut variant = PaintVariantMeta::text_run_default("text-0");
    variant.variant_id = match kind {
        TextVariantKind::GlyphRun => "glyphRun",
        _ => "glyphOutline",
    }
    .into();
    variant.variant_kind = kind;
    variant.is_default_fallback = false;
    variant.quality = Some(TextVariantQuality::Exact);
    variant.anchor_op_id = Some("text-0".into());
    variant
}

fn diagnostics() -> GlyphRunDiagnostics {
    GlyphRunDiagnostics {
        quality: TextVariantQuality::Exact,
        replay_eligibility: GlyphRunReplayEligibility::Portable,
        strict_visual_eligible: true,
        max_origin_delta_px: 0.0,
        max_advance_delta_px: 0.0,
        max_residual_after_adjustment_px: 0.0,
        cluster_mismatch_count: 0,
        missing_glyph_count: 0,
        used_fallback_font_count: 0,
        reason: None,
    }
}

fn glyph_tree(bytes: &[u8], face_index: u32, character: char) -> PageLayerTree {
    let mut tree = fallback_tree();
    let digest = FontDigest {
        algorithm: "blake3".into(),
        value: resource_digest_hex(bytes),
    };
    let data_ref = BinaryResourceRef {
        kind: BinaryResourceKind::FontBlob,
        id: font_blob_resource_key(bytes.len(), &digest.value),
    };
    tree.resources.intern_font_blob_bytes(bytes);
    tree.resources
        .font_resources_mut()
        .blobs
        .push(FontBlobResource {
            id: FontBlobKey("blob".into()),
            digest: Some(digest.clone()),
            source: FontResourceSource::Embedded,
            data_ref: Some(data_ref.clone()),
            portability: FontPortability::PortableBlob { digest, data_ref },
        });
    tree.resources
        .font_resources_mut()
        .faces
        .push(FontFaceResource {
            id: FontFaceKey("face".into()),
            blob_key: FontBlobKey("blob".into()),
            face_index,
            postscript_name: None,
            family_names: Vec::new(),
            style_names: Vec::new(),
            weight_class: None,
            width_class: None,
            italic: None,
        });
    let glyph = ttf_parser::Face::parse(bytes, face_index)
        .unwrap()
        .glyph_index(character)
        .unwrap()
        .0;
    let run = LayerGlyphRunPaint {
        source: source(&tree),
        variant: variant(TextVariantKind::GlyphRun),
        paint_style: PaintTextStyle::from(&TextStyle {
            font_size: 32.0,
            ..Default::default()
        }),
        shape_key: ShapeKey {
            font_instance: FontInstanceKey {
                face_key: FontFaceKey("face".into()),
                size_px: 32.0,
                variations: Vec::new(),
                synthetic_bold: false,
                synthetic_italic: false,
            },
            direction: TextDirection::Ltr,
            writing_mode: WritingMode::HorizontalTb,
            script: None,
            language: None,
            features: Vec::new(),
            shaping_engine: ShapingEngineId("fixture".into()),
            fallback_policy: FontFallbackPolicyId("none".into()),
        },
        placement: TextRunPlacement {
            run_to_page: LayerAffineTransform {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                e: 10.0,
                f: 42.0,
            },
            baseline_y: 42.0,
        },
        glyph_ids: vec![u32::from(glyph)],
        positions: vec![LayerPoint { x: 0.0, y: 0.0 }],
        advances: None,
        clusters: vec![GlyphCluster {
            source_range_utf8: TextSourceRange::new(0, 1),
            source_range_utf16: Some(TextSourceRange::new(0, 1)),
            text_range_utf8: Some(TextSourceRange::new(0, 1)),
            glyph_range: GlyphRange::new(0, 1),
            flags: Vec::new(),
        }],
        direction: TextDirection::Ltr,
        bidi_level: Some(0),
        writing_mode: WritingMode::HorizontalTb,
        orientation: GlyphRunOrientation::Horizontal,
        glyph_transforms: None,
        diagnostics: diagnostics(),
    };
    ops_mut(&mut tree).push(PaintOp::glyph_run(
        BoundingBox::new(10.0, 10.0, 40.0, 40.0),
        run,
    ));
    tree
}

fn glyph_mut(tree: &mut PageLayerTree) -> &mut LayerGlyphRunPaint {
    let PaintOp::GlyphRun { run, .. } = &mut ops_mut(tree)[1] else {
        unreachable!()
    };
    run
}

fn proof(tree: &PageLayerTree) -> rhwp::renderer::skia::NativeGlyphRunReplayProof {
    let LayerNodeKind::Leaf { ops } = &tree.root.kind else {
        unreachable!()
    };
    let PaintOp::GlyphRun { run, .. } = &ops[1] else {
        unreachable!()
    };
    native_skia_glyph_run_replay_proof(run, &tree.resources)
}

fn render(tree: &PageLayerTree) -> image::RgbaImage {
    let png = SkiaLayerRenderer::new().render_png(tree).unwrap();
    image::load_from_memory(&png).unwrap().to_rgba8()
}

fn assert_same_pixels(actual: image::RgbaImage, expected: image::RgbaImage) {
    assert_eq!(actual.dimensions(), expected.dimensions());
    if let Some(((x, y, actual), expected)) = actual
        .enumerate_pixels()
        .zip(expected.pixels())
        .find(|((_, _, actual), expected)| *actual != *expected)
    {
        panic!("first differing pixel ({x}, {y}): {actual:?}, expected {expected:?}");
    }
}

fn assert_selected(tree: &PageLayerTree) -> image::RgbaImage {
    let image = render(tree);
    assert!(
        image
            .enumerate_pixels()
            .any(|(x, _, pixel)| x < 100 && pixel[3] > 64),
        "exact resource must paint visible left-side ink"
    );
    assert!(
        !image
            .enumerate_pixels()
            .any(|(x, _, pixel)| x >= 100 && pixel[3] > 64),
        "anchored right-side fallback must be suppressed"
    );
    image
}

#[test]
fn native_glyph_replay_constructs_ttf_and_exact_nonzero_ttc_face() {
    for tree in [glyph_tree(TTF, 0, 'A'), glyph_tree(TTC, 1, '\u{e104}')] {
        assert!(proof(&tree).typeface_constructible);
        assert_selected(&tree);
    }
}

#[test]
fn native_glyph_replay_changes_ink_for_exact_synthetic_instances() {
    let normal = glyph_tree(TTF, 0, 'A');
    let normal_pixels = assert_selected(&normal);
    for (bold, italic) in [(true, false), (false, true), (true, true)] {
        let mut tree = normal.clone();
        let instance = &mut glyph_mut(&mut tree).shape_key.font_instance;
        instance.synthetic_bold = bold;
        instance.synthetic_italic = italic;
        assert!(proof(&tree).typeface_constructible);
        assert!(normal_pixels != assert_selected(&tree));
    }
}

#[test]
fn native_glyph_replay_preserves_shadow_outline_and_relief_passes() {
    let normal = glyph_tree(TTF, 0, 'A');
    let normal_pixels = assert_selected(&normal);
    let mut images = Vec::new();
    for effect in 0..5 {
        let mut tree = normal.clone();
        let style = &mut glyph_mut(&mut tree).paint_style;
        match effect {
            0 | 4 => {
                style.shadow_type = 1;
                style.shadow_color = 0xff0000;
                style.shadow_offset_x = 8.0;
                style.shadow_offset_y = 5.0;
                if effect == 4 {
                    style.outline_type = 1;
                }
            }
            1 => style.outline_type = 1,
            2 => style.emboss = true,
            _ => style.engrave = true,
        }
        assert!(proof(&tree).typeface_constructible, "effect {effect}");
        let image = assert_selected(&tree);
        assert!(normal_pixels != image, "effect {effect}");
        if effect == 0 || effect == 4 {
            assert!(image.pixels().any(|pixel| pixel[2] > 200 && pixel[0] < 30));
        }
        images.push(image);
    }
    assert!(images[1] != images[4], "outline must retain its shadow");
    assert!(images[2] != images[3], "relief direction must change");
    let mut relief = normal.clone();
    glyph_mut(&mut relief).paint_style.emboss = true;
    let expected = assert_selected(&relief);
    let style = &mut glyph_mut(&mut relief).paint_style;
    style.engrave = true;
    style.outline_type = 1;
    style.shadow_type = 1;
    style.shadow_offset_x = 8.0;
    style.shadow_offset_y = 5.0;
    assert_same_pixels(assert_selected(&relief), expected);
    for offset in [f64::NAN, f64::INFINITY, f64::MAX] {
        let mut tree = normal.clone();
        let style = &mut glyph_mut(&mut tree).paint_style;
        style.shadow_type = 1;
        style.shadow_offset_x = offset;
        assert!(proof(&tree)
            .reasons
            .contains(&NativeGlyphRunReplayProofReason::UnsupportedPaintEffect));
        assert_same_pixels(render(&tree), render(&fallback_tree()));
    }
}

#[test]
fn native_glyph_replay_constructs_requested_variable_axis_and_rejects_invalid_tuples() {
    let normal = glyph_tree(VARIABLE, 0, '가');
    let axis = ttf_parser::Face::parse(VARIABLE, 0)
        .unwrap()
        .variation_axes()
        .into_iter()
        .find(|axis| axis.tag == ttf_parser::Tag::from_bytes(b"wght"))
        .unwrap();
    let mut images = Vec::new();
    for value in [axis.min_value, axis.def_value, axis.max_value] {
        let mut tree = normal.clone();
        glyph_mut(&mut tree).shape_key.font_instance.variations = vec![VariationAxisValue {
            tag: "wght".into(),
            value,
        }];
        assert!(proof(&tree).typeface_constructible);
        images.push(assert_selected(&tree));
    }
    assert!(images.first() != images.last());
    for axes in [
        vec![VariationAxisValue {
            tag: "wght".into(),
            value: axis.max_value + 1.0,
        }],
        vec![VariationAxisValue {
            tag: "nope".into(),
            value: 0.0,
        }],
        vec![VariationAxisValue {
            tag: "wght".into(),
            value: f32::NAN,
        }],
        vec![
            VariationAxisValue {
                tag: "wght".into(),
                value: axis.def_value
            };
            2
        ],
    ] {
        let mut tree = normal.clone();
        glyph_mut(&mut tree).shape_key.font_instance.variations = axes;
        assert!(proof(&tree)
            .reasons
            .contains(&NativeGlyphRunReplayProofReason::FontVariationUnsupported));
        assert_same_pixels(render(&tree), render(&fallback_tree()));
    }
}

#[test]
fn native_glyph_replay_rejects_invalid_bytes_digest_face_and_geometry_without_font_lookup() {
    let base = glyph_tree(TTF, 0, 'A');
    let fallback = render(&fallback_tree());
    for case in 0..7 {
        let mut tree = base.clone();
        match case {
            0 => {
                tree.resources.font_resources_mut().blobs[0]
                    .digest
                    .as_mut()
                    .unwrap()
                    .value = "wrong".into()
            }
            1 => tree.resources.font_resources_mut().faces[0].face_index = 99,
            2 => glyph_mut(&mut tree).glyph_ids[0] = u32::from(u16::MAX) + 1,
            3 => glyph_mut(&mut tree).positions[0].x = f64::MAX,
            4 => glyph_mut(&mut tree).shape_key.font_instance.size_px = f64::NAN,
            5 => glyph_mut(&mut tree).direction = TextDirection::Rtl,
            _ => {
                let face = tree.resources.font_resources().faces[0].clone();
                tree.resources.font_resources_mut().faces.push(face);
            }
        }
        assert!(!proof(&tree).typeface_constructible, "case {case}");
        assert_same_pixels(render(&tree), fallback.clone());
    }
}

fn rectangle_path() -> LayerGlyphOutlinePath {
    LayerGlyphOutlinePath {
        glyph_id: 1,
        source_range_utf8: TextSourceRange::new(0, 1),
        glyph_range: GlyphRange::new(0, 1),
        fill_rule: GlyphOutlineFillRule::NonZero,
        commands: vec![
            PathCommand::MoveTo(10.0, 10.0),
            PathCommand::LineTo(40.0, 10.0),
            PathCommand::LineTo(40.0, 40.0),
            PathCommand::LineTo(10.0, 40.0),
            PathCommand::ClosePath,
        ],
    }
}

fn outline_tree() -> PageLayerTree {
    let mut tree = fallback_tree();
    let outline = LayerGlyphOutlinePaint {
        source: source(&tree),
        variant: variant(TextVariantKind::GlyphOutline),
        payload_kind: GlyphOutlinePayloadKind::MonochromeFill,
        color_layers: None,
        bitmap_glyph: None,
        svg_glyph: None,
        paint_style: PaintTextStyle::from(&TextStyle {
            font_size: 32.0,
            ..Default::default()
        }),
        placement: TextRunPlacement {
            run_to_page: LayerAffineTransform {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                e: 0.0,
                f: 0.0,
            },
            baseline_y: 0.0,
        },
        paths: vec![rectangle_path()],
        stroke: None,
        diagnostics: diagnostics(),
    };
    ops_mut(&mut tree).push(PaintOp::glyph_outline(
        BoundingBox::new(10.0, 10.0, 30.0, 30.0),
        outline,
    ));
    tree
}

fn outline_mut(tree: &mut PageLayerTree) -> &mut LayerGlyphOutlinePaint {
    let PaintOp::GlyphOutline { outline, .. } = &mut ops_mut(tree)[1] else {
        unreachable!()
    };
    outline
}

#[test]
fn native_glyph_replay_renders_outline_fill_rule_transform_and_stroke_order() {
    let mut tree = outline_tree();
    outline_mut(&mut tree).placement.run_to_page.e = 5.0;
    let image = assert_selected(&tree);
    assert_eq!(image.get_pixel(20, 20).0, [0, 0, 0, 255]);
    assert_eq!(image.get_pixel(12, 20)[3], 0);
    for order in [
        GlyphOutlinePaintOrder::FillThenStroke,
        GlyphOutlinePaintOrder::StrokeThenFill,
    ] {
        let outline = outline_mut(&mut tree);
        outline.payload_kind = GlyphOutlinePayloadKind::MonochromeFillStroke;
        outline.stroke = Some(GlyphOutlineStrokeStyle {
            color: 0x0000ff,
            width: 8.0,
            join: GlyphOutlineStrokeJoin::Miter,
            cap: GlyphOutlineStrokeCap::Butt,
            miter_limit: 4.0,
            paint_order: order,
        });
        let image = assert_selected(&tree);
        let inside_edge = image.get_pixel(17, 20);
        assert_eq!(
            inside_edge[0] > 200,
            order == GlyphOutlinePaintOrder::FillThenStroke
        );
    }
}

#[test]
fn native_glyph_outline_preserves_degenerate_arc_edges() {
    use PathCommand::{ArcTo, ClosePath, LineTo, MoveTo};

    // The first two arcs lower to lines due to their radius. For the third,
    // the endpoints differ by less than the converter's coincidence tolerance.
    // Magnify its source coordinates so a missing edge stays visible in pixels.
    for (scale, rx, ry) in [(1.0, 1e-8, 4.0), (1.0, 4.0, -1e-8), (1e8, 1.0, 1.0)] {
        let (lo, hi) = (10.0 / scale, 40.0 / scale);
        let mut tree = outline_tree();
        let outline = outline_mut(&mut tree);
        outline.placement.run_to_page.a = scale;
        outline.placement.run_to_page.d = scale;
        outline.paths[0].commands = vec![
            MoveTo(lo, lo),
            LineTo(hi, lo),
            LineTo(hi, hi),
            LineTo(lo, hi),
            ClosePath,
        ];
        let expected = assert_selected(&tree);
        outline_mut(&mut tree).paths[0].commands[1] = ArcTo(rx, ry, 0.0, false, true, hi, lo);
        assert_same_pixels(assert_selected(&tree), expected);
    }
}

#[test]
fn native_glyph_outline_preserves_curvature_and_sweep_at_small_coordinates() {
    use PathCommand::{ArcTo, ClosePath, MoveTo};

    for large in [false, true] {
        for sweep in [false, true] {
            let render_arc = |scale| {
                let mut tree = outline_tree();
                let outline = outline_mut(&mut tree);
                outline.placement.run_to_page.a = scale;
                outline.placement.run_to_page.d = scale;
                outline.paths[0].commands = vec![
                    MoveTo(20.0 / scale, 32.0 / scale),
                    ArcTo(
                        14.0 / scale,
                        9.0 / scale,
                        0.0,
                        large,
                        sweep,
                        44.0 / scale,
                        32.0 / scale,
                    ),
                    ClosePath,
                ];
                assert_selected(&tree)
            };
            let reference = render_arc(1.0);
            let scaled = render_arc(1e8);
            let inside_y = if sweep { 29 } else { 35 };
            let beyond_small_arc = if sweep { 23 } else { 41 };
            assert!(reference.get_pixel(32, inside_y)[3] > 240);
            assert_eq!(reference.get_pixel(32, beyond_small_arc)[3] > 240, large);
            for (actual, expected) in scaled.pixels().zip(reference.pixels()) {
                assert!(actual[3].abs_diff(expected[3]) <= 32);
            }
        }
    }

    // Both endpoints round to (32, 32) in f32. Their distinct f64 positions
    // still specify a nearly complete ellipse whose interior is visible at 1:1.
    for sweep in [false, true] {
        let mut tree = outline_tree();
        outline_mut(&mut tree).paths[0].commands = vec![
            MoveTo(32.0, 32.0),
            ArcTo(13.0, 8.0, 0.0, true, sweep, 32.0 + 1e-7, 32.0),
            ClosePath,
        ];
        let image = assert_selected(&tree);
        assert!(image.pixels().filter(|pixel| pixel[3] > 245).count() > 250);
    }
}

#[test]
fn native_glyph_replay_requires_every_variant_part_and_every_path() {
    let mut invalid_style = outline_tree();
    outline_mut(&mut invalid_style).paint_style.font_size = 0.0;
    assert_same_pixels(render(&invalid_style), render(&fallback_tree()));

    let mut tree = outline_tree();
    let outline = outline_mut(&mut tree);
    outline.variant.part_count = 2;
    let mut second = outline.clone();
    second.variant.part_index = 1;
    second.paths[0].commands[0] = PathCommand::MoveTo(f64::NAN, 0.0);
    ops_mut(&mut tree).push(PaintOp::glyph_outline(
        BoundingBox::new(10.0, 10.0, 30.0, 30.0),
        second,
    ));
    assert_same_pixels(render(&tree), render(&fallback_tree()));
    ops_mut(&mut tree).pop();
    let error = SkiaLayerRenderer::new().render_png(&tree).unwrap_err();
    assert!(error.to_string().contains("has 1 parts, expected 2"));
}

fn bitmap_tree(bytes: &[u8]) -> PageLayerTree {
    let mut tree = outline_tree();
    let image_ref = tree.resources.intern_image_bytes(bytes);
    let outline = outline_mut(&mut tree);
    outline.payload_kind = GlyphOutlinePayloadKind::BitmapGlyph;
    outline.paths.clear();
    outline.bitmap_glyph = Some(BitmapGlyphPayload {
        image_ref,
        source_range_utf8: TextSourceRange::new(0, 1),
        glyph_range: GlyphRange::new(0, 1),
        placement: BoundingBox::new(25.0, 15.0, 20.0, 20.0),
        alpha_premultiplied: true,
        scaling_policy: BitmapGlyphScalingPolicy::SourceExact,
        filtering: BitmapGlyphFiltering::Nearest,
        transform_to_run: None,
    });
    tree
}

#[test]
fn native_glyph_replay_decodes_bitmap_before_selection_and_preserves_payload_placement() {
    let mut encoded = Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 255, 255]))
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
    let tree = bitmap_tree(encoded.get_ref());
    let image = assert_selected(&tree);
    assert_eq!(image.get_pixel(30, 20).0, [0, 0, 255, 255]);
    assert_eq!(image.get_pixel(12, 12)[3], 0);
    let corrupt = &encoded.get_ref()[..encoded.get_ref().len() / 2];
    assert_same_pixels(render(&bitmap_tree(corrupt)), render(&fallback_tree()));
}

fn svg_tree(fragment: &str) -> PageLayerTree {
    let mut tree = outline_tree();
    let svg_ref = tree.resources.intern_svg_fragment(fragment);
    let outline = outline_mut(&mut tree);
    outline.payload_kind = GlyphOutlinePayloadKind::SvgGlyph;
    outline.paths.clear();
    outline.svg_glyph = Some(SvgGlyphPayload {
        svg_ref,
        source_range_utf8: TextSourceRange::new(0, 1),
        glyph_range: GlyphRange::new(0, 1),
        view_box: BoundingBox::new(10.0, 20.0, 30.0, 30.0),
        font_em_box: None,
        intrinsic_size: None,
        static_sanitized: true,
        script_allowed: false,
        animation_allowed: false,
        external_resources_allowed: false,
        interactivity_allowed: false,
        transform_to_run: None,
    });
    tree
}

#[test]
fn native_glyph_replay_uses_static_svg_viewbox_and_rejects_unsafe_resources() {
    let tree = svg_tree("<svg xmlns=\"http://www.w3.org/2000/svg\"><path fill=\"#0000ff\" d=\"M10 20H40V50H10Z\"/></svg>");
    let image = assert_selected(&tree);
    assert_eq!(image.get_pixel(20, 20).0, [0, 0, 255, 255]);
    assert_selected(&svg_tree(
        "<svg><script>alert(1)</script><path d=\"M10 20H40V50Z\"/></svg>",
    ));
    // SVG currentColor inherits the run's foreground. Independent Chrome and
    // fresh WASM artwork evidence: issue8174/v2-s03, all seven cases raw 100%.
    let mut foreground = svg_tree(
        "<svg><rect x=\"10\" y=\"20\" width=\"30\" height=\"30\" fill=\"currentColor\"/></svg>",
    );
    outline_mut(&mut foreground).paint_style.color = 0x008000;
    assert!(assert_selected(&foreground)
        .pixels()
        .any(|pixel| pixel.0 == [0, 128, 0, 255]));
    for fragment in [
        "<svg><image href=\"file:///private/missing.png\"/><path d=\"M10 20H40V50Z\"/></svg>",
        "<svg><path d=\"Mbroken\"/></svg>",
        "<svg><defs><g id=\"a\"><use href=\"#b\"/></g><g id=\"b\"><use href=\"#a\"/></g></defs><use href=\"#a\"/></svg>",
    ] {
        assert_same_pixels(render(&svg_tree(fragment)), render(&fallback_tree()));
    }
    // Same valid artwork after an XML declaration and ignored executable subtree.
    // These are the two former static_svg source-unit contracts, through actual paint.
    let declared = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><svg><script><g id=\"ignored\"/></script><path fill=\"#0000ff\" d=\"M10 20H40V50H10Z\"/></svg>";
    assert_same_pixels(render(&svg_tree(declared)), render(&tree));
    let gradient_artwork = "<defs><linearGradient id=\"g\"><stop stop-color=\"#ff0000\"/></linearGradient></defs><path d=\"M10 20H40V50H10Z\" fill=\"url(#g)\"/>";
    let plain = svg_tree(&format!("<svg>{gradient_artwork}</svg>"));
    let declared = svg_tree(&format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><svg><script><g id=\"ignored\"/></script>{gradient_artwork}</svg>"));
    assert_same_pixels(render(&declared), render(&plain));
    assert!(assert_selected(&declared)
        .pixels()
        .any(|pixel| pixel.0 == [255, 0, 0, 255]));

    let mut expansion = String::from("<svg><defs><path id=\"a0\" d=\"M10 20H40V50Z\"/>");
    for i in 1..20 {
        expansion.push_str(&format!(
            "<g id=\"a{i}\"><use href=\"#a{}\"/><use href=\"#a{}\"/></g>",
            i - 1,
            i - 1
        ));
    }
    expansion.push_str("</defs><use href=\"#a19\"/></svg>");
    assert_same_pixels(render(&svg_tree(&expansion)), render(&fallback_tree()));
    assert_selected(&tree);
}

#[test]
fn native_glyph_replay_renders_resolved_colrv0_layers_in_order() {
    let mut tree = outline_tree();
    let outline = outline_mut(&mut tree);
    outline.payload_kind = GlyphOutlinePayloadKind::ColorLayers;
    outline.paths.clear();
    let layer = |rgba| ColorLayerNode {
        layer_index: Some(0),
        glyph_id: Some(1),
        glyph_range: Some(GlyphRange::new(0, 1)),
        source_range_utf8: Some(TextSourceRange::new(0, 1)),
        source_font_ref: None,
        commands: Some(rectangle_path().commands),
        fill: Some(ResolvedColor {
            color_space: Some("sRGB".into()),
            rgba,
        }),
        fill_rule: Some(GlyphOutlineFillRule::NonZero),
        palette_index: None,
        color: None,
        opacity: None,
        transform_to_run: None,
    };
    outline.color_layers = Some(ColorLayersPayload {
        color_format: ColorGlyphFormat::ColrV0,
        source_font_ref: None,
        palette_ref: None,
        layers: vec![layer([1.0, 0.0, 0.0, 1.0]), layer([0.0, 0.0, 1.0, 0.5])],
        paint_graph: None,
        source_range_utf8: None,
        glyph_range: None,
    });
    let image = assert_selected(&tree);
    let pixel = image.get_pixel(20, 20);
    assert!((120..=135).contains(&pixel[0]) && (120..=135).contains(&pixel[2]));
    outline_mut(&mut tree).color_layers.as_mut().unwrap().layers[1]
        .fill
        .as_mut()
        .unwrap()
        .rgba[0] = f32::NAN;
    assert_same_pixels(render(&tree), render(&fallback_tree()));
}

#[test]
fn native_glyph_preparation_reports_exact_proof_with_and_without_picture_cache() {
    use rhwp::renderer::layer_renderer::{RasterRenderOptions, VariantRejectReason};
    for case in 0..4 {
        let mut tree = glyph_tree(TTF, 0, 'A');
        let expected_reason = match case {
            0 => {
                tree.resources.font_resources_mut().blobs[0]
                    .digest
                    .as_mut()
                    .unwrap()
                    .value = "wrong".into();
                NativeGlyphRunReplayProofReason::FontBlobDigestMismatch
            }
            1 => {
                tree.resources.font_resources_mut().faces[0].face_index = 99;
                NativeGlyphRunReplayProofReason::ExactFaceUnavailable
            }
            2 => {
                glyph_mut(&mut tree).diagnostics.cluster_mismatch_count = 1;
                NativeGlyphRunReplayProofReason::ClusterMismatch
            }
            _ => {
                glyph_mut(&mut tree).shape_key.font_instance.face_key.0 = "missing".into();
                NativeGlyphRunReplayProofReason::FontFaceMissing
            }
        };
        let expected_proof = proof(&tree);
        assert!(expected_proof.reasons.contains(&expected_reason));
        tree.root = LayerNode::group(
            tree.root.bounds,
            None,
            vec![tree.root.clone()],
            CacheHint::StaticSubtree,
            GroupKind::Generic,
        );
        let cached = SkiaLayerRenderer::new();
        let cold = cached
            .render_raster_with_options(&tree, RasterRenderOptions::default())
            .unwrap();
        let warm = cached
            .render_raster_with_options(&tree, RasterRenderOptions::default())
            .unwrap();
        let uncached = SkiaLayerRenderer::new()
            .with_cache_limits(0, 0)
            .render_raster_with_options(&tree, RasterRenderOptions::default())
            .unwrap();
        assert!(warm.diagnostics.static_picture_cache_hits > 0);
        for output in [&cold, &warm, &uncached] {
            let rejected = &output.diagnostics.native_glyph_rejections;
            assert_eq!(rejected.len(), 1, "case {case}");
            assert_eq!(
                rejected[0].failure,
                NativeGlyphPreparationFailure::GlyphRunRejected(expected_proof.clone())
            );
            assert_eq!(output.diagnostics.native_glyph_rejections_dropped, 0);
            assert!(output.diagnostics.variant_selections[0].fallback_required);
            if case == 0 {
                assert_eq!(
                    output.diagnostics.variant_selections[0].rejected_variants[0].reasons,
                    vec![VariantRejectReason::FontBlobDigestMismatch]
                );
            }
            assert_same_pixels(
                image::load_from_memory(&output.bytes).unwrap().to_rgba8(),
                render(&fallback_tree()),
            );
        }
        assert_eq!(
            cold.diagnostics.variant_selections,
            warm.diagnostics.variant_selections
        );
        assert_eq!(
            cold.diagnostics.variant_selections,
            uncached.diagnostics.variant_selections
        );
    }
}

#[test]
fn native_outline_preparation_reports_payload_failure_and_retains_fallback() {
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    let mut tree = outline_tree();
    outline_mut(&mut tree).paint_style.font_size = 0.0;
    let output = SkiaLayerRenderer::new()
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    assert_eq!(
        output.diagnostics.native_glyph_rejections[0].failure,
        NativeGlyphPreparationFailure::UnsupportedOutlinePayload
    );
    assert_same_pixels(
        image::load_from_memory(&output.bytes).unwrap().to_rgba8(),
        render(&fallback_tree()),
    );
}

#[test]
fn native_preparation_reports_bound_count_and_unicode_identifiers_on_public_replay() {
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    let mut tree = glyph_tree(TTF, 0, 'A');
    tree.resources.font_resources_mut().blobs[0]
        .digest
        .as_mut()
        .unwrap()
        .value = "wrong".into();
    let candidate = ops_mut(&mut tree).pop().unwrap();
    let identifier = "한".repeat(256);
    for index in 0..259 {
        let mut candidate = candidate.clone();
        let PaintOp::GlyphRun { run, .. } = &mut candidate else {
            unreachable!()
        };
        run.variant.equivalence_group = identifier.clone();
        run.variant.anchor_op_id = Some(identifier.clone());
        run.variant.variant_id = format!("{identifier}-{index}");
        ops_mut(&mut tree).push(candidate);
    }
    tree.root = LayerNode::group(
        tree.root.bounds,
        None,
        vec![tree.root.clone()],
        CacheHint::StaticSubtree,
        GroupKind::Generic,
    );
    let renderer = SkiaLayerRenderer::new();
    let cold = renderer
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    let warm = renderer
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    let uncached = SkiaLayerRenderer::new()
        .with_cache_limits(0, 0)
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    assert!(warm.diagnostics.static_picture_cache_hits > 0);
    let expected = "한".repeat(85);
    for output in [&cold, &warm, &uncached] {
        assert_eq!(output.diagnostics.native_glyph_rejections.len(), 256);
        assert_eq!(output.diagnostics.native_glyph_rejections_dropped, 3);
        for report in &output.diagnostics.native_glyph_rejections {
            assert_eq!(report.equivalence_group, expected);
            assert_eq!(report.variant_id, expected);
            assert!(report.equivalence_group.len() <= 256 && report.variant_id.len() <= 256);
            assert!(matches!(&report.failure,
                NativeGlyphPreparationFailure::GlyphRunRejected(proof)
                if proof.reasons == vec![NativeGlyphRunReplayProofReason::FontBlobDigestMismatch]));
        }
        assert_same_pixels(
            image::load_from_memory(&output.bytes).unwrap().to_rgba8(),
            render(&fallback_tree()),
        );
    }
    assert_eq!(
        cold.diagnostics.native_glyph_rejections,
        warm.diagnostics.native_glyph_rejections
    );
    assert_eq!(
        cold.diagnostics.native_glyph_rejections,
        uncached.diagnostics.native_glyph_rejections
    );
}

#[test]
fn native_picture_diagnostics_do_not_retain_a_previous_siblings_report_cap() {
    use rhwp::renderer::layer_renderer::RasterRenderOptions;

    let mut first = glyph_tree(TTF, 0, 'A');
    first.resources.font_resources_mut().blobs[0]
        .digest
        .as_mut()
        .unwrap()
        .value = "wrong".into();
    let mut second = first.root.clone();
    let LayerNodeKind::Leaf { ops: second_ops } = &mut second.kind else {
        unreachable!()
    };
    let PaintOp::TextRun {
        source: Some(source),
        ..
    } = &mut second_ops[0]
    else {
        unreachable!()
    };
    source.id = TextSourceId(1);
    let PaintOp::GlyphRun { run, .. } = &mut second_ops[1] else {
        unreachable!()
    };
    run.source.id = TextSourceId(1);
    run.variant.equivalence_group = "text-1".into();
    run.variant.anchor_op_id = Some("text-1".into());
    let candidate = ops_mut(&mut first).pop().unwrap();
    for index in 0..256 {
        let mut candidate = candidate.clone();
        let PaintOp::GlyphRun { run, .. } = &mut candidate else {
            unreachable!()
        };
        run.variant.variant_id = format!("prefix-{index}");
        ops_mut(&mut first).push(candidate);
    }
    let bounds = first.root.bounds;
    let mut tree = PageLayerTree::new(
        first.page_width,
        first.page_height,
        LayerNode::group(
            bounds,
            None,
            vec![
                first.root,
                LayerNode::group(
                    bounds,
                    None,
                    vec![second],
                    CacheHint::StaticSubtree,
                    GroupKind::Generic,
                ),
            ],
            CacheHint::None,
            GroupKind::Generic,
        ),
    );
    tree.resources = first.resources;
    let renderer = SkiaLayerRenderer::new();
    let initial = renderer
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    assert_eq!(initial.diagnostics.native_glyph_rejections.len(), 256);
    assert_eq!(initial.diagnostics.native_glyph_rejections_dropped, 1);

    // Keep the same fallback/source count and the identical cached group, but
    // remove the earlier sibling's rejected alternatives. Its diagnostics must
    // not remain charged against the unchanged group's next replay.
    let LayerNodeKind::Group { children, .. } = &mut tree.root.kind else {
        unreachable!()
    };
    let LayerNodeKind::Leaf { ops } = &mut children[0].kind else {
        unreachable!()
    };
    ops.retain(|op| matches!(op, PaintOp::TextRun { .. }));
    let expected = SkiaLayerRenderer::new()
        .with_cache_limits(0, 0)
        .render_raster_with_options(&tree, RasterRenderOptions::default())
        .unwrap();
    assert_eq!(expected.diagnostics.native_glyph_rejections.len(), 1);
    assert_eq!(expected.diagnostics.native_glyph_rejections_dropped, 0);
    for _ in 0..2 {
        let actual = renderer
            .render_raster_with_options(&tree, RasterRenderOptions::default())
            .unwrap();
        assert_eq!(
            actual.diagnostics.native_glyph_rejections,
            expected.diagnostics.native_glyph_rejections
        );
        assert_eq!(actual.diagnostics.native_glyph_rejections_dropped, 0);
        assert_same_pixels(
            image::load_from_memory(&actual.bytes).unwrap().to_rgba8(),
            image::load_from_memory(&expected.bytes).unwrap().to_rgba8(),
        );
    }
    assert!(renderer.cache_stats().pictures.hits > 0);
}

fn bounded_vertical_glyph_tree() -> PageLayerTree {
    bounded_vertical_glyph_tree_with_font(TTF, 'A')
}

fn bounded_vertical_glyph_tree_with_font(bytes: &[u8], character: char) -> PageLayerTree {
    let mut tree = glyph_tree(bytes, 0, character);
    let run = glyph_mut(&mut tree);
    run.variant.variant_id = "verticalGlyphRun".into();
    run.variant.requires = vec![
        "fontResources".into(),
        "text.glyphRun".into(),
        "text.glyphRun.verticalUpright".into(),
    ];
    run.shape_key.writing_mode = WritingMode::VerticalRl;
    run.shape_key.shaping_engine.0 = "rustybuzz-q4-vertical-v1".into();
    run.writing_mode = WritingMode::VerticalRl;
    run.orientation = GlyphRunOrientation::VerticalUpright;
    run.placement.run_to_page = LayerAffineTransform {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        e: 0.0,
        f: 0.0,
    };
    run.placement.baseline_y = 0.0;
    run.positions = vec![LayerPoint { x: 10.0, y: 42.0 }];
    run.advances = Some(vec![LayerVector { dx: 0.0, dy: 32.0 }]);
    run.clusters[0].flags = vec![GlyphClusterFlag::FallbackBoundary];
    run.diagnostics.reason = Some("boundedVerticalHwp5TableCellV1".into());
    tree
}

#[test]
fn bounded_vertical_replay_checks_source_scalars_before_a_cached_glyph_is_selected() {
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    const SUPPLEMENTARY: &[u8] = include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf");

    let rebind = |tree: &mut PageLayerTree, text: &str| {
        let PaintOp::TextRun { run, source, .. } = &mut ops_mut(tree)[0] else {
            unreachable!()
        };
        run.text = text.into();
        let rebound = TextSourceSpan::for_text_run(0, run);
        *source = Some(rebound.clone());
        let run = glyph_mut(tree);
        run.source = rebound.clone();
        run.clusters[0].source_range_utf8 = rebound.utf8_range;
        run.clusters[0].source_range_utf16 = Some(rebound.utf16_range);
        run.clusters[0].text_range_utf8 = Some(rebound.utf8_range);
        tree.text_sources = TextSourceTable::from_layer_node(&tree.root);
    };
    let mut supplementary = bounded_vertical_glyph_tree_with_font(SUPPLEMENTARY, '😀');
    rebind(&mut supplementary, "😀");
    assert!(proof(&supplementary).typeface_constructible);
    assert_selected(&supplementary);
    let renderer = SkiaLayerRenderer::new();
    let positive = renderer
        .render_raster_with_options(&supplementary, RasterRenderOptions::default())
        .unwrap();
    assert_eq!(
        positive.diagnostics.variant_selections[0]
            .selected_variant_id
            .as_deref(),
        Some("verticalGlyphRun")
    );
    assert!(positive.diagnostics.native_glyph_rejections.is_empty());

    let uncached = SkiaLayerRenderer::new().with_cache_limits(0, 0);
    // Keep the glyph and its ID intact. Neither a stale TextRun span nor one
    // rebound to different text is proof that this glyph still represents it.
    for case in ["text", "rebound", "utf16", "key"] {
        let mut stale = supplementary.clone();
        let PaintOp::TextRun { run, source, .. } = &mut ops_mut(&mut stale)[0] else {
            unreachable!()
        };
        match case {
            "text" => run.text = "A".into(),
            "rebound" => {
                run.text = "A".into();
                *source = Some(TextSourceSpan::for_text_run(0, run));
            }
            "utf16" => source.as_mut().unwrap().utf16_range = TextSourceRange::new(1, 3),
            _ => source.as_mut().unwrap().stable_source_key = Some("different".into()),
        }
        stale.text_sources = TextSourceTable::from_layer_node(&stale.root);
        // Native preparation validates the canonical source table before
        // selecting any cached variant. Do not paint a stale run or its glyph.
        for renderer in [&renderer, &uncached] {
            assert!(
                matches!(
                    renderer.render_raster_with_options(&stale, RasterRenderOptions::default()),
                    Err(rhwp::HwpError::RenderError(reason))
                        if reason.contains("invalid PageLayerTree text contract")
                ),
                "{case}"
            );
        }
    }

    let mut multiple = supplementary.clone();
    rebind(&mut multiple, "éé");
    // The resource/run declaration is unchanged: both strings occupy four
    // UTF-8 bytes and two UTF-16 units. Only the actual source distinguishes
    // this malformed bounded claim from the supplementary-scalar control.
    assert!(proof(&multiple).typeface_constructible);
    let mut fallback = multiple.clone();
    ops_mut(&mut fallback).retain(|op| matches!(op, PaintOp::TextRun { .. }));
    let expected = render(&fallback);
    for renderer in [&renderer, &uncached] {
        for _ in 0..2 {
            let output = renderer
                .render_raster_with_options(&multiple, RasterRenderOptions::default())
                .unwrap();
            assert_eq!(
                output.diagnostics.variant_selections[0]
                    .selected_variant_id
                    .as_deref(),
                Some("textRun")
            );
            assert!(matches!(
                &output.diagnostics.native_glyph_rejections[0].failure,
                NativeGlyphPreparationFailure::GlyphRunRejected(proof)
                    if proof.reasons == vec![NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported]
            ));
            assert_same_pixels(
                image::load_from_memory(&output.bytes).unwrap().to_rgba8(),
                expected.clone(),
            );
        }
    }
}

#[test]
fn native_bounded_vertical_replay_uses_exact_upright_glyph_at_producer_origin() {
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    let tree = bounded_vertical_glyph_tree();
    assert!(proof(&tree).typeface_constructible);
    // The same unrotated glyph at the same origin is an independent control
    // for consuming page-space vertical placement without applying a 90° turn.
    assert_same_pixels(
        assert_selected(&tree),
        assert_selected(&glyph_tree(TTF, 0, 'A')),
    );
    let renderer = SkiaLayerRenderer::new();
    for _ in 0..2 {
        let output = renderer
            .render_raster_with_options(&tree, RasterRenderOptions::default())
            .unwrap();
        assert_eq!(
            output.diagnostics.variant_selections[0]
                .selected_variant_id
                .as_deref(),
            Some("verticalGlyphRun")
        );
        assert!(!output.diagnostics.variant_selections[0].fallback_required);
        assert!(output.diagnostics.native_glyph_rejections.is_empty());
    }
    assert!(renderer.cache_stats().glyphs.hits > 0);
}

#[test]
fn native_vertical_replay_keeps_fallback_for_unproven_modes_and_malformed_bounded_claims() {
    let base = bounded_vertical_glyph_tree();
    let fallback = render(&fallback_tree());
    for case in 0..18 {
        let mut tree = base.clone();
        let run = glyph_mut(&mut tree);
        let expected = match case {
            0 => {
                run.diagnostics.reason = None;
                NativeGlyphRunReplayProofReason::DirectionUnsupported
            }
            1 => {
                run.diagnostics.reason = Some("boundedVerticalHwpxTableCellV1".into());
                NativeGlyphRunReplayProofReason::VerticalOrientationUnsupported
            }
            2 => {
                run.orientation = GlyphRunOrientation::VerticalSideways;
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            3 => {
                run.orientation = GlyphRunOrientation::MixedPerGlyph;
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            4 => {
                run.shape_key.shaping_engine.0 = "unproven".into();
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            5 => {
                run.variant.requires.pop();
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            6 => {
                run.clusters[0].source_range_utf8.end = 2;
                NativeGlyphRunReplayProofReason::ClusterMismatch
            }
            7 => {
                run.clusters[0].flags.clear();
                NativeGlyphRunReplayProofReason::ClusterMismatch
            }
            8 => {
                run.advances = None;
                NativeGlyphRunReplayProofReason::AdvanceCountMismatch
            }
            9 => {
                run.placement.run_to_page.e = 1.0;
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            10 => {
                run.positions[0].y = f64::NAN;
                NativeGlyphRunReplayProofReason::PositionNotFinite
            }
            11 => {
                run.shape_key.font_instance.synthetic_bold = true;
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            12 => {
                run.diagnostics.quality = TextVariantQuality::PositionAdjusted;
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            13 => {
                run.paint_style.shadow_type = 1;
                NativeGlyphRunReplayProofReason::UnsupportedPaintEffect
            }
            14 => {
                run.writing_mode = WritingMode::HorizontalTb;
                run.shape_key.writing_mode = WritingMode::HorizontalTb;
                run.orientation = GlyphRunOrientation::Horizontal;
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            15 => {
                run.paint_style.font_size += 1.0;
                NativeGlyphRunReplayProofReason::VerticalAuthorityUnsupported
            }
            16 => {
                tree.resources.font_resources_mut().blobs[0]
                    .digest
                    .as_mut()
                    .unwrap()
                    .value = "wrong".into();
                NativeGlyphRunReplayProofReason::FontBlobDigestMismatch
            }
            _ => {
                tree.resources.font_resources_mut().faces[0].face_index = 99;
                NativeGlyphRunReplayProofReason::ExactFaceUnavailable
            }
        };
        let rejected = proof(&tree);
        assert!(!rejected.typeface_constructible, "case {case}");
        assert!(
            rejected.reasons.contains(&expected),
            "case {case}: {rejected:?}"
        );
        assert_same_pixels(render(&tree), fallback.clone());
    }
}

// 기존 Native CI 진입점에서 함께 실행한다. 개인 글꼴은 필수가 아니며,
// 읽을 수 있는 OS face를 대조하고 별도 OFL 명시 공급 검사는 항상 실행한다.
mod issue_7640_system_program {
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
    use rhwp::renderer::layer_renderer::LayerRasterRenderer;
    use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
    use rhwp::renderer::skia::SkiaLayerRenderer;
    use rhwp::renderer::TextStyle;
    use skia_safe::{FontMgr, FontStyle};

    fn tree(family: &str, text: &str, bold: bool) -> PageLayerTree {
        let bbox = BoundingBox::new(10.0, 10.0, 450.0, 60.0);
        let run = TextRunNode {
            text: text.into(),
            style: TextStyle {
                font_family: family.into(),
                font_size: 32.0,
                bold,
                source_font_is_ttf: true,
                shade_color: 0x00ff_ffff,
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
            layout_positions: None,
            display_text: None,
        };
        PageLayerTree::with_profile(
            480.0,
            90.0,
            LayerNode::leaf(bbox, None, vec![PaintOp::text_run(bbox, run)]),
            RenderProfile::Print,
        )
    }

    fn pixels(renderer: &SkiaLayerRenderer, tree: &PageLayerTree) -> image::RgbaImage {
        image::load_from_memory(&renderer.render_png(tree).unwrap())
            .unwrap()
            .to_rgba8()
    }

    #[test]
    fn available_system_faces_match_their_actual_program_snapshot() {
        let manager = FontMgr::default();
        let names: std::collections::HashSet<_> = manager.family_names().collect();
        let mut checked = 0;
        for family in [
            "Helvetica",
            "Arial",
            "DejaVu Sans",
            "Liberation Sans",
            "한컴돋움",
        ] {
            if !names.contains(family) {
                continue;
            }
            for bold in [false, true] {
                let style = if bold {
                    FontStyle::bold()
                } else {
                    FontStyle::normal()
                };
                let Some(face) = manager.match_family_style(family, style) else {
                    continue;
                };
                let Some((bytes, index)) = face.to_font_bytes() else {
                    continue;
                };
                // 이 대조는 정적 단일 프로그램 범위다. 컬렉션·가변 글꼴은 기존 별도 계약에서 검사한다.
                if index != 0
                    || ttf_parser::fonts_in_collection(&bytes).is_some()
                    || bytes.len() > 32 * 1024 * 1024
                    || face
                        .variation_design_position()
                        .is_some_and(|v| !v.is_empty())
                {
                    continue;
                }
                let parsed = ttf_parser::Face::parse(&bytes, 0).unwrap();
                let text = if "좌표공간의점글"
                    .chars()
                    .all(|c| parsed.glyph_index(c).is_some())
                {
                    "좌표공간의 점 글꼴"
                } else {
                    "AWM glyph program"
                };
                let page = tree(family, text, bold);
                let explicit = SkiaLayerRenderer::new()
                    .try_with_font_data(&[bytes])
                    .unwrap();
                assert!(
                    pixels(&SkiaLayerRenderer::new(), &page) == pixels(&explicit, &page),
                    "시스템 조회와 실제 프로그램의 glyph 소유가 같다: {family}, bold={bold}"
                );
                checked += 1;
            }
        }
        eprintln!("#7640 읽을 수 있는 정적 OS 프로그램 대조: {checked}");
    }

    #[test]
    fn explicit_regular_and_bold_programs_keep_their_own_outlines() {
        const REGULAR: &[u8] =
            include_bytes!("../fixtures/native_font_styles/RHWPSuppliedStyle-Regular.ttf");
        const BOLD: &[u8] =
            include_bytes!("../fixtures/native_font_styles/RHWPSuppliedStyle-Bold.ttf");
        let regular = SkiaLayerRenderer::new()
            .try_with_font_data(&[REGULAR.to_vec()])
            .unwrap();
        let bold = SkiaLayerRenderer::new()
            .try_with_font_data(&[BOLD.to_vec()])
            .unwrap();
        let mixed = SkiaLayerRenderer::new()
            .try_with_font_data(&[REGULAR.to_vec(), BOLD.to_vec()])
            .unwrap();
        let normal_page = tree("RHWP Supplied Style Contract", "AW 총투자", false);
        let bold_page = tree("RHWP Supplied Style Contract", "AW 총투자", true);
        assert_ne!(pixels(&regular, &normal_page), pixels(&bold, &bold_page));
        assert_eq!(pixels(&regular, &normal_page), pixels(&mixed, &normal_page));
        assert_eq!(pixels(&bold, &bold_page), pixels(&mixed, &bold_page));
    }
}

#[test]
fn native_glyph_replay_keeps_the_prepared_continuous_shadow_samples() {
    use rhwp::model::bin_data::{BinData, BinDataContent, BinDataType};
    use rhwp::DocumentCore;

    // 같은 MIT 글꼴로 실제 공통 계획과 엄격 glyph 자원을 만든다.
    let bytes = include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf");
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "A").unwrap();
    let mut doc = core.document().clone();
    for fonts in &mut doc.doc_info.font_faces {
        for font in fonts {
            font.name = "RHWP Host Fixture".into();
            font.is_embedded = true;
            font.resolved_bin_data_id = Some(1);
        }
    }
    for style in &mut doc.doc_info.char_shapes {
        style.base_size = 2400;
        style.shadow_type = 2;
        style.shadow_offset_x = 50;
        style.shadow_offset_y = 30;
    }
    doc.doc_info.bin_data_list.push(BinData {
        data_type: BinDataType::Embedding,
        storage_id: 1,
        extension: Some("ttf".into()),
        ..Default::default()
    });
    doc.bin_data_content.push(BinDataContent {
        id: 1,
        extension: "ttf".into(),
        data: bytes.to_vec().into(),
    });
    core.set_document(doc);
    core.set_hangul2024_compat(true);
    let layer = core
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .unwrap();
    fn find_run(node: &LayerNode) -> Option<&TextRunNode> {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => children.iter().find_map(find_run),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                find_run(child)
            }
            LayerNodeKind::Leaf { ops } => ops.iter().find_map(|op| match op {
                PaintOp::TextRun { run, .. } if run.display_or_text() == "A" => Some(run.as_ref()),
                _ => None,
            }),
        }
    }
    let plan = find_run(&layer.root)
        .unwrap()
        .style
        .continuous_shadow
        .clone()
        .unwrap();
    assert_eq!(plan.source_hash, *blake3::hash(bytes).as_bytes());
    assert!(plan.offsets().count() > 1);
    let mut tree = glyph_tree(bytes, 0, 'A');
    let style = &mut glyph_mut(&mut tree).paint_style;
    style.shadow_type = 2;
    style.shadow_color = 0xff0000;
    [style.shadow_offset_x, style.shadow_offset_y] = plan.extent();
    style.continuous_shadow = Some(plan);
    let continuous = assert_selected(&tree);
    glyph_mut(&mut tree).paint_style.continuous_shadow = None;
    let endpoint_only = assert_selected(&tree);
    assert!(
        continuous != endpoint_only,
        "엄격 glyph 대안도 공통 중간 그림자를 버리지 않는다"
    );
}

#[test]
fn issue_8856_replacement_symbol_ink_keeps_the_intrinsic_cell_under_negative_tracking() {
    super::replacement_symbol_cell::assert_replacement_symbol_ink_keeps_the_intrinsic_cell_under_negative_tracking();
}

#[test]
fn issue_8856_legacy_native_exporter_prepares_the_actual_supplied_program() {
    use super::legacy_shadow_fixture::{actual_run, host_request_document};
    use rhwp::document_core::queries::{
        png_export::NativePngExporter, rendering::PngExportOptions,
    };

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/fonts/RHWPHostFixture-Regular.ttf");
    let renderer = SkiaLayerRenderer::new().with_font_paths(std::slice::from_ref(&path));
    let print = RenderProfile::Print;
    let exporter = NativePngExporter::new(
        print,
        PngExportOptions {
            font_paths: vec![path],
            ..Default::default()
        },
    );
    let decode = |png: Vec<u8>| image::load_from_memory(&png).unwrap().to_rgba8();
    for current in [false, true] {
        let mut core = host_request_document(current, 2);
        exporter.prepare_document(&mut core).unwrap();
        let original = core.export_hwp_native().unwrap();
        let actual = decode(exporter.render_page(&core, 0).unwrap());
        assert_eq!(core.export_hwp_native().unwrap(), original);
        assert!(actual_run(&core, print).style.continuous_shadow.is_none());
        let unregistered = core.build_page_layer_tree_with_profile(0, print).unwrap();

        // 명시 등록한 fixture로 같은 쪽의 연속 그림자 출력을 독립적으로 구성한다.
        assert!(core
            .register_metafile_font_native(
                "RHWP Host Fixture",
                include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf"),
                0,
            )
            .unwrap());
        assert!(actual_run(&core, print).style.continuous_shadow.is_some());
        let registered = core.build_page_layer_tree_with_profile(0, print).unwrap();
        let expected = decode(renderer.render_png(&registered).unwrap());
        assert!(
            expected != decode(renderer.render_png(&unregistered).unwrap()),
            "글꼴 프로그램 공급에 따른 연속 그림자가 PNG에 보여야 한다: current={current}"
        );
        assert_same_pixels(actual, expected);
    }
}

mod native_containers {
    use rhwp::paint::RenderProfile;
    use rhwp::renderer::{layer_renderer::RasterRenderOptions, skia::SkiaLayerRenderer};
    use rhwp::DocumentCore;

    const TTF: &[u8] = include_bytes!("../fixtures/fonts/RHWPNativeContainer.ttf");
    const TTC: &[u8] = include_bytes!("../fixtures/fonts/RHWPNativeContainer.ttc");

    fn paint(renderer: SkiaLayerRenderer) -> Vec<u8> {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "AAAA").unwrap();
        let mut document = core.document().clone();
        for fonts in &mut document.doc_info.font_faces {
            fonts[0].name = "RHWP Native Container Probe".into();
            fonts[0].alt_type = 1;
        }
        for style in &mut document.doc_info.char_shapes {
            style.font_ids = [0; 7];
            style.base_size = 4800;
        }
        core.set_document(document);
        renderer.prepare_native_otf_fonts(&mut core).unwrap();
        let tree = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Print)
            .unwrap();
        renderer
            .render_pixels_with_options(&tree, RasterRenderOptions::default())
            .unwrap()
            .bytes
    }

    #[test]
    fn native_supplied_bytes_prefer_ttf_over_nonzero_ttc_face_in_both_orders() {
        let render = |sources: &[Vec<u8>]| {
            paint(
                SkiaLayerRenderer::new()
                    .try_with_font_data(sources)
                    .unwrap(),
            )
        };
        let standalone = render(&[TTF.to_vec()]);
        let collection = render(&[TTC.to_vec()]);
        assert!(
            standalone != collection,
            "서로 다른 A 윤곽이 실제로 그려지는 대조군"
        );
        for (order, sources) in [[TTC.to_vec(), TTF.to_vec()], [TTF.to_vec(), TTC.to_vec()]]
            .into_iter()
            .enumerate()
        {
            let actual = render(&sources);
            assert!(
                actual == standalone,
                "공급 순서와 무관하게 원본 TTF를 선택한다: order={order}, bytes={}/{}, first_difference={:?}",
                actual.len(), standalone.len(),
                actual.iter().zip(&standalone).position(|(actual, expected)| actual != expected)
            );
        }
    }

    #[test]
    fn native_directory_order_does_not_promote_ttc_over_ttf() {
        let folder =
            std::env::temp_dir().join(format!("rhwp-native-container-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(folder.clone());
        let standalone = paint(
            SkiaLayerRenderer::new()
                .try_with_font_data(&[TTF.to_vec()])
                .unwrap(),
        );
        for ttc_first in [true, false] {
            let ttc_path = folder.join(if ttc_first { "0.ttc" } else { "1.ttc" });
            let ttf_path = folder.join(if ttc_first { "1.ttf" } else { "0.ttf" });
            std::fs::write(&ttc_path, TTC).unwrap();
            std::fs::write(&ttf_path, TTF).unwrap();
            let actual =
                paint(SkiaLayerRenderer::new().with_font_paths(std::slice::from_ref(&folder)));
            assert!(
                actual == standalone,
                "파일명 정렬과 무관하게 같은 family의 TTF를 선택한다: ttc_first={ttc_first}, bytes={}/{}, first_difference={:?}",
                actual.len(), standalone.len(),
                actual.iter().zip(&standalone).position(|(actual, expected)| actual != expected)
            );
            std::fs::remove_file(ttc_path).unwrap();
            std::fs::remove_file(ttf_path).unwrap();
        }
    }
}

// Native CI selects this case module explicitly; keep the hermetic fallback
// regression nested here so its child test is covered by that same filter.
#[cfg(target_os = "linux")]
mod installed_character_fallback {
    //! 관계형: 원본 subset에 없는 글자는 설치된 공개 Serif 프로그램으로 그리고 원본 공급 우선순위를 보존한다.
    //! 주석 갱신: 2026-11-18T02:50:40+09:00. 기존 Native CI case에 포함한 hermetic paint 회귀다.
    //! 공개 입력은 저장소 Noto KR subset과 OFL RHWP Public Batang이며 시스템 설치 글꼴에 의존하지 않는다.
    //! 현재 devel 22da8358의 issue8590 공개 HWP 1쪽에서 Serif-only + subset cache는 한자 여섯 글자 잉크 0,
    //! 같은 Serif-only + 빈 cache는 글자별 39~60px였다. 이 검사는 합성 paint의 glyph 선택·잉크·우선순위만 보호한다.
    //! Native/fresh WASM·독립 한컴 Print의 전쪽 조판·모양 일치는 사용자 후속 검증이며 이 assertion과 구별한다.

    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};

    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
    use rhwp::renderer::skia::{NativeFontFallbackReport, SkiaLayerRenderer};
    use rhwp::renderer::TextStyle;

    const FAMILY: &str = "NotoSansKR-Regular";
    const CASE: &str = "RHWP_TEST_SYSTEM_CHARACTER_FALLBACK_CASE";
    const INPUTS: &str = "RHWP_TEST_SYSTEM_CHARACTER_FALLBACK_INPUTS";
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn xml_text(path: &Path) -> String {
        path.to_string_lossy()
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    fn prepare() -> Scratch {
        let path = std::env::temp_dir().join(format!(
            "rhwp-system-character-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).expect("isolated font inputs");
        for dir in ["primary", "serif", "empty", "cache"] {
            std::fs::create_dir(path.join(dir)).unwrap();
        }
        let primary = rhwp::renderer::native_webfonts::decode_font(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/fonts/NotoSansKR-Regular.woff2"
        )))
        .unwrap();
        let serif = rhwp::renderer::native_webfonts::decode_font(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/fonts/RHWPPublicBatang-Regular.woff2"
        )))
        .unwrap();
        let first = ttf_parser::Face::parse(&primary, 0).unwrap();
        let fallback = ttf_parser::Face::parse(&serif, 0).unwrap();
        for ch in "金丙女".chars() {
            assert!(first.glyph_index(ch).is_none(), "subset precondition");
            assert!(fallback.glyph_index(ch).is_some(), "available Serif glyph");
        }
        std::fs::write(path.join("primary/primary.ttf"), primary).unwrap();
        std::fs::write(path.join("serif/serif.ttf"), serif).unwrap();
        for (name, dir) in [("serif", "serif"), ("empty", "empty")] {
            std::fs::write(
                path.join(format!("{name}.conf")),
                format!(
                    "<?xml version=\"1.0\"?><!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\"><fontconfig><dir>{}</dir><cachedir>{}</cachedir></fontconfig>",
                    xml_text(&path.join(dir)),
                    xml_text(&path.join("cache"))
                ),
            )
            .unwrap();
        }
        Scratch(path)
    }

    fn render(paths: &[PathBuf], family: &str, text: &str) -> (Vec<u8>, NativeFontFallbackReport) {
        let operations = text
            .chars()
            .enumerate()
            .map(|(index, ch)| {
                let run = TextRunNode {
                    text: ch.to_string(),
                    style: TextStyle {
                        font_family: family.into(),
                        font_size: 18.0,
                        color: 0,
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
                    baseline: 20.0,
                    field_marker: Default::default(),
                    layout_positions: None,
                    display_text: None,
                };
                PaintOp::text_run(
                    BoundingBox::new(4.0 + index as f64 * 20.0, 4.0, 20.0, 24.0),
                    run,
                )
            })
            .collect();
        let tree = PageLayerTree::new(
            72.0,
            32.0,
            LayerNode::leaf(BoundingBox::new(0.0, 0.0, 72.0, 32.0), None, operations),
        );
        let renderer = SkiaLayerRenderer::new()
            .with_font_paths(paths)
            .with_font_fallback_reporting(true);
        let pixels = renderer
            .render_pixels_with_options(&tree, RasterRenderOptions::default())
            .expect("actual native CPU replay");
        assert_eq!((pixels.width, pixels.height, pixels.stride), (72, 32, 288));
        (pixels.bytes, renderer.font_fallback_report().unwrap())
    }

    fn inks(pixels: &[u8]) -> Vec<usize> {
        (0..3)
            .map(|index| {
                (4..28)
                    .flat_map(|y| (4 + index * 20..24 + index * 20).map(move |x| (x, y)))
                    .filter(|(x, y)| {
                        let p = &pixels[(y * 72 + x) * 4..][..4];
                        p[3] != 0 && p[..3].iter().any(|v| *v < 160)
                    })
                    .count()
            })
            .collect()
    }

    fn probe(case: &str, root: &Path) {
        let primary = root.join("primary");
        if case == "missing" {
            let (pixels, report) = render(&[primary], FAMILY, "金丙女");
            assert_eq!(
                inks(&pixels),
                [0, 0, 0],
                "no invented glyph without a supplier"
            );
            assert!(report.missing_requests.iter().any(|name| name == FAMILY));
            return;
        }
        let (pixels, report) = render(std::slice::from_ref(&primary), FAMILY, "金丙女");
        assert!(
            inks(&pixels).iter().all(|count| *count > 0),
            "available installed Serif glyphs must paint: {:?}",
            inks(&pixels)
        );
        assert!(report.missing_requests.is_empty());
        assert!(report
            .records
            .iter()
            .any(|record| record.source == "system" && record.resolved == "RHWP Public Batang"));

        let (hangul, primary_report) = render(std::slice::from_ref(&primary), FAMILY, "가나다");
        assert!(inks(&hangul).iter().all(|count| *count > 0));
        assert!(
            primary_report.records.is_empty(),
            "covered primary glyphs retain their declared program"
        );
        let paths = [primary, root.join("serif")];
        let (declared, declared_report) =
            render(&paths, "NotoSansKR-Regular,RHWP Public Batang", "金丙女");
        assert_eq!(
            pixels, declared,
            "system fallback paints the actual supplied Serif program"
        );
        assert!(
            declared_report.records.is_empty(),
            "explicit fallback precedes the system resolver"
        );
        let (with_extra, _) = render(&paths, FAMILY, "가나다");
        assert_eq!(
            hangul, with_extra,
            "another available face cannot replace covered primary glyphs"
        );
    }

    #[test]
    fn installed_serif_supplies_missing_subset_glyphs_without_overriding_declared_programs() {
        if let Ok(case) = std::env::var(CASE) {
            probe(&case, &PathBuf::from(std::env::var_os(INPUTS).unwrap()));
            println!("RHWP_SYSTEM_CHARACTER_PROBE_COMPLETE:{case}");
            return;
        }
        let scratch = prepare();
        let name = std::thread::current().name().unwrap().to_owned();
        for (case, config) in [("fallback", "serif"), ("missing", "empty")] {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &name, "--nocapture", "--test-threads=1"])
                .env(CASE, case)
                .env(INPUTS, &scratch.0)
                .env("FONTCONFIG_FILE", scratch.0.join(format!("{config}.conf")))
                .env("FONTCONFIG_PATH", &scratch.0)
                .env_remove("RHWP_FONT_PATH")
                .output()
                .unwrap();
            assert!(
                output.status.success()
                    && String::from_utf8_lossy(&output.stdout)
                        .contains(&format!("RHWP_SYSTEM_CHARACTER_PROBE_COMPLETE:{case}")),
                "{case}: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

#[test]
fn horizontal_glyph_replay_requires_absent_transforms_and_no_vertical_claim() {
    use rhwp::renderer::layer_renderer::{
        analyze_text_variant_selection, TextVariantSelectionOptions, VariantSelectionBackend,
    };
    let regular = glyph_tree(TTC, 1, '\u{e104}');
    let fallback = render(&fallback_tree());
    for case in [
        "regular",
        "empty-transforms",
        "vertical-variant-only",
        "vertical-reason-only",
    ] {
        let mut tree = regular.clone();
        let run = glyph_mut(&mut tree);
        match case {
            "vertical-variant-only" => run.variant.variant_id = "verticalGlyphRun".into(),
            "vertical-reason-only" => {
                run.diagnostics.reason = Some("boundedVerticalHwp5TableCellV1".into())
            }
            "empty-transforms" => run.glyph_transforms = Some(vec![]),
            "regular" => (),
            _ => unreachable!(),
        }
        let strict = case == "regular";
        let diagnostics = TextV2Diagnostics::from_layer_tree_with_profile(
            &tree,
            TextV2CompatibilityProfile::FallbackFreeStrict,
        );
        let expected = if strict {
            TextVariantKind::GlyphRun
        } else {
            TextVariantKind::TextRun
        };
        let original = render(&tree);
        let checked = proof(&tree);
        for backend in [
            VariantSelectionBackend::NativeSkia,
            VariantSelectionBackend::CanvasKitBrowser,
        ] {
            let report = analyze_text_variant_selection(
                &tree,
                TextVariantSelectionOptions {
                    backend,
                    ..TextVariantSelectionOptions::canvaskit()
                },
            );
            assert_eq!(report.len(), 1);
            assert_eq!(report[0].selected_variant_kind, Some(expected), "{case}");
        }
        assert_eq!(diagnostics.slot_diagnostics.len(), 1);
        assert_eq!(
            diagnostics.slot_diagnostics[0].strict_variant_available, strict,
            "{case}"
        );
        assert_eq!(checked.contract_replayable, strict, "{case}");
        assert_eq!(checked.typeface_constructible, strict, "{case}");
        if !strict {
            assert_same_pixels(original, fallback.clone());
        } else {
            assert_selected(&tree);
        }
    }
}
