//! 고정형: 한컴 2020 Print가 75쪽의 24비트 BMP를 원본 폭 1,920px·높이 455px인 두 JPEG로 보낸다.
//! 주석 갱신 2026-12-31T23:44:31+09:00. 직전 파일 커밋 2026-12-25T18:31:00+09:00 (e15b5263f4687e2a1008bb820ed6432a7dc5cbf6).
//! 관계형: 두 띠는 같은 그림 클립 안에서 이어지고 Screen에는 원본 BMP 한 개가 남는다.
//! Native 실측: 75쪽 raw 99.99792% (표시 100.00%, 96dpi·한컴 2020 Print·2px).
//! 독립 근거: pdf/issue10298/nqf_framework_study-hancom2020.pdf, 75쪽 Im10·Im11.

use std::io::Cursor;

use rhwp::paint::{ClipKind, LayerNode, LayerNodeKind, PaintOp, RenderProfile, ResolvedImageKind};
use rhwp::renderer::render_tree::BoundingBox;
use rhwp::DocumentCore;

fn find_print_clip(node: &LayerNode) -> Option<(BoundingBox, &[PaintOp])> {
    match &node.kind {
        LayerNodeKind::ClipRect {
            clip,
            clip_kind: ClipKind::PrintBitmapFill,
            child,
        } => match &child.kind {
            LayerNodeKind::Leaf { ops } => Some((*clip, ops)),
            _ => find_print_clip(child),
        },
        LayerNodeKind::Group { children, .. } => children.iter().find_map(find_print_clip),
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            find_print_clip(child)
        }
        LayerNodeKind::Leaf { .. } => None,
    }
}

#[test]
fn clipped_bmp_keeps_full_width_and_transmits_two_consecutive_jpeg_bands() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10298/nqf_framework_study.hwp"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 120);
    let print = core
        .build_page_layer_tree_with_profile(74, RenderProfile::Print)
        .unwrap();
    let (clip, ops) = find_print_clip(&print.root).expect("75쪽 원본 그림 클립");
    assert_eq!(ops.len(), 2, "독립 Print의 JPEG 두 띠");

    let mut previous_end: Option<f64> = None;
    for op in ops {
        let PaintOp::Image {
            bbox,
            resolved: Some(payload),
            ..
        } = op
        else {
            panic!("클립 아래에 전송용 이미지가 있어야 한다");
        };
        assert_eq!(payload.kind, ResolvedImageKind::OutputDeviceWindow);
        assert_eq!(payload.mime, "image/jpeg");
        let size = image::ImageReader::new(Cursor::new(&payload.data))
            .with_guessed_format()
            .unwrap()
            .into_dimensions()
            .unwrap();
        assert_eq!(size, (1920, 455));
        assert!(bbox.x < clip.x && bbox.x + bbox.width > clip.x + clip.width);
        if let Some(end) = previous_end {
            assert!((bbox.y - end).abs() < 0.001);
        } else {
            assert!(bbox.y < clip.y);
        }
        previous_end = Some(bbox.y + bbox.height);
    }
    assert!(previous_end.unwrap() > clip.y + clip.height);
    let screen = core
        .build_page_layer_tree_with_profile(74, RenderProfile::Screen)
        .unwrap();
    assert!(find_print_clip(&screen.root).is_none());
}

fn collect_jpeg_bands(node: &LayerNode, output: &mut Vec<(u32, u32)>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            for child in children {
                collect_jpeg_bands(child, output);
            }
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            collect_jpeg_bands(child, output);
        }
        LayerNodeKind::Leaf { ops } => {
            for op in ops {
                if let PaintOp::Image {
                    resolved: Some(payload),
                    ..
                } = op
                {
                    if payload.kind == ResolvedImageKind::OutputDeviceWindow
                        && payload.mime == "image/jpeg"
                    {
                        output.push(
                            image::ImageReader::new(Cursor::new(&payload.data))
                                .with_guessed_format()
                                .unwrap()
                                .into_dimensions()
                                .unwrap(),
                        );
                    }
                }
            }
        }
    }
}

// #10762. 투명 여백이 있는 PNG를 합성하고 안쪽의 불투명 창만 전송한다.
// 그림 바깥의 투명도와 인쇄할 창 안의 투명도를 따로 검사한다.
#[test]
fn cropped_png_uses_only_the_opaque_window_for_print_bands() {
    for transparent_inside in [false, true] {
        let pixels = image::RgbaImage::from_fn(1300, 1200, |x, y| {
            let inside = (100..1200).contains(&x) && (50..1150).contains(&y);
            let alpha = if inside && !(transparent_inside && x == 200 && y == 200) {
                255
            } else {
                0
            };
            image::Rgba([x as u8, y as u8, (x + y) as u8, alpha])
        });
        let mut png = Cursor::new(Vec::new());
        pixels.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let mut doc = DocumentCore::new_empty();
        doc.create_blank_document_native().unwrap();
        let inserted: serde_json::Value = serde_json::from_str(
            &doc.insert_picture_native(
                0,
                0,
                0,
                &[],
                png.get_ref(),
                30000,
                30000,
                1300,
                1200,
                "png",
                "",
                None,
                None,
            )
            .unwrap(),
        )
        .unwrap();
        doc.set_picture_properties_native(
            0,
            0,
            inserted["controlIdx"].as_u64().unwrap() as usize,
            r#"{"cropLeft":7500,"cropTop":3750,"cropRight":7500,"cropBottom":3750}"#,
        )
        .unwrap();
        let mut doc = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
        doc.set_hangul2024_compat(true);
        let print = doc
            .build_page_layer_tree_with_profile(0, RenderProfile::Print)
            .unwrap();
        let mut bands = Vec::new();
        collect_jpeg_bands(&print.root, &mut bands);
        if transparent_inside {
            assert!(bands.is_empty());
        } else {
            assert_eq!(bands, [(1100, 550), (1100, 550)]);
        }
        let screen = doc
            .build_page_layer_tree_with_profile(0, RenderProfile::Screen)
            .unwrap();
        assert!(find_print_clip(&screen.root).is_none());
    }
}

// #10814. 한컴 2024 Print 5·12쪽의 JPEG는 원본 너비를 유지한다.
// 각 띠의 행 수 합은 원본 세로 크기와 같고 화면은 원본 그림을 유지한다.
#[test]
fn large_jpeg_uses_complete_bands_in_2024_print_only() {
    let mut doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue6181/156562368_inline_tac_table_line_advance.hwpx"
    ))
    .unwrap();
    doc.set_hangul2024_compat(true);
    for (page, width, height, count) in [(4, 1854, 1205, 3), (11, 2480, 3508, 9)] {
        let print = doc
            .build_page_layer_tree_with_profile(page, RenderProfile::Print)
            .unwrap();
        let mut bands = Vec::new();
        collect_jpeg_bands(&print.root, &mut bands);
        assert_eq!(bands.len(), count);
        assert!(bands.iter().all(|&(w, _)| w == width));
        assert_eq!(bands.iter().map(|&(_, h)| h).sum::<u32>(), height);
        assert!(bands.windows(2).all(|pair| pair[0].1 >= pair[1].1));
        let screen = doc
            .build_page_layer_tree_with_profile(page, RenderProfile::Screen)
            .unwrap();
        let mut screen_bands = Vec::new();
        collect_jpeg_bands(&screen.root, &mut screen_bands);
        assert!(screen_bands.is_empty());
    }
}

// #10739. 공개 문서의 이미지 한 개만 합성 격자로 교체한 견본이다.
// 한컴 2020 인쇄의 5쪽에는 같은 폭의 네 띠가 있다. 앞 세 띠와 마지막
// 띠의 색 수가 다르므로 양자화 표도 다르다. 화면의 원래 BMP는 유지한다.
// pdf/issue10739/10739-device-edge-2020.pdf 기준 96dpi raw, Native와 fresh WASM 모두 5쪽 100%.
#[test]
fn cropped_bmp_limits_the_transmitted_columns_and_uses_each_bands_palette() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/issue10739/10739-device-edge.hwpx"
    ))
    .unwrap();
    assert_eq!(doc.page_count(), 6);
    let print = doc
        .build_page_layer_tree_with_profile(4, RenderProfile::Print)
        .unwrap();
    let (clip, ops) = find_print_clip(&print.root).expect("5쪽의 BMP 클립");
    let mut bands = Vec::new();
    collect_jpeg_bands(&print.root, &mut bands);
    assert_eq!(bands, [(3295, 229), (3295, 229), (3295, 229), (3295, 228)]);
    assert_eq!(ops.len(), bands.len());
    let mut previous_end: Option<f64> = None;
    for (index, op) in ops.iter().enumerate() {
        let PaintOp::Image {
            bbox,
            resolved: Some(payload),
            ..
        } = op
        else {
            panic!("인쇄용 JPEG 띠가 필요하다")
        };
        assert!(bbox.x < clip.x && bbox.x + bbox.width > clip.x + clip.width);
        if let Some(end) = previous_end {
            assert!((bbox.y - end).abs() < 0.001);
        }
        previous_end = Some(bbox.y + bbox.height);
        let bytes = &payload.data;
        let marker = bytes
            .windows(2)
            .position(|win| win == [0xff, 0xdb])
            .unwrap();
        let table = &bytes[marker + 5..marker + 9];
        let expected = if index == 3 {
            [16, 11, 12, 14]
        } else {
            [9, 6, 6, 8]
        };
        assert_eq!(table, expected, "띠 {index}의 양자화 표");
    }
    let screen = doc
        .build_page_layer_tree_with_profile(4, RenderProfile::Screen)
        .unwrap();
    assert!(find_print_clip(&screen.root).is_none());
}

// #11239 문서 #746. 한컴 2020 Print의 355쪽 그림 두 개는 각 다섯 띠로 구성된다.
// 전체 원본은 마지막 행까지 전송하고, Screen의 원본은 분할하지 않는다.
#[test]
fn whole_bmp_partitions_by_pixel_budget_without_extra_halving() {
    let bytes = std::fs::read("samples/docs746/smoke-free-sports-facility-study.hwp").unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    let print = doc
        .build_page_layer_tree_with_profile(354, RenderProfile::Print)
        .unwrap();
    let mut bands = Vec::new();
    collect_jpeg_bands(&print.root, &mut bands);
    assert_eq!(bands.len(), 10);
    for (parts, (width, rows, last)) in bands
        .chunks_exact(5)
        .zip([(2455, 345, 342), (3027, 309, 305)])
    {
        assert_eq!(parts[..4], [(width, rows); 4]);
        assert_eq!(parts[4], (width, last));
    }
    let screen = doc
        .build_page_layer_tree_with_profile(354, RenderProfile::Screen)
        .unwrap();
    bands.clear();
    collect_jpeg_bands(&screen.root, &mut bands);
    assert!(bands.is_empty());
}
