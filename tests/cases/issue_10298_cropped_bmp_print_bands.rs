//! 고정형: 한컴 2020 Print가 75쪽의 24비트 BMP를 원본 폭 1,920px·높이 455px인 두 JPEG로 보낸다.
//! 관계형: 두 띠는 같은 그림 클립 안에서 이어지고 Screen에는 원본 BMP 한 개가 남는다.
//! 주석 갱신: 2026-12-14T23:20:20+09:00.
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
