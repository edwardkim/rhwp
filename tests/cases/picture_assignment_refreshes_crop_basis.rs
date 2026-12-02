use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

const ORIGINAL: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 8, 0, 0, 0, 6, 8, 2, 0,
    0, 0, 113, 103, 72, 172, 0, 0, 0, 20, 73, 68, 65, 84, 120, 156, 99, 148, 8, 184, 193, 128, 13,
    48, 97, 21, 165, 147, 4, 0, 188, 90, 1, 76, 19, 98, 142, 98, 0, 0, 0, 0, 73, 69, 78, 68, 174,
    66, 96, 130,
];
const REPLACEMENT: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 3, 8, 2, 0,
    0, 0, 54, 136, 73, 214, 0, 0, 0, 20, 73, 68, 65, 84, 120, 156, 99, 188, 111, 167, 194, 192,
    192, 192, 196, 0, 6, 80, 10, 0, 24, 226, 1, 71, 93, 42, 234, 20, 0, 0, 0, 0, 73, 69, 78, 68,
    174, 66, 96, 130,
];

#[test]
fn assignment_sets_full_replacement_crop_without_resizing_the_frame() {
    for (before, from_w, from_h, after, to_w, to_h) in [
        (ORIGINAL, 8, 6, REPLACEMENT, 2, 3),
        (REPLACEMENT, 2, 3, ORIGINAL, 8, 6),
    ] {
        let mut source = DocumentCore::new_empty();
        source.create_blank_document_native().unwrap();
        let result = source
            .insert_picture_native(
                0,
                0,
                0,
                &[],
                before,
                3000,
                2400,
                from_w,
                from_h,
                "png",
                "fixture",
                None,
                None,
            )
            .unwrap();
        let result: serde_json::Value = serde_json::from_str(&result).unwrap();
        let para = result["paraIdx"].as_u64().unwrap() as usize;
        let control = result["controlIdx"].as_u64().unwrap() as usize;
        source
            .set_picture_properties_native(0, para, control, r#"{"transparency":35}"#)
            .unwrap();
        let retained_tail = |doc: &DocumentCore| {
            let Control::Picture(pic) =
                &doc.document().sections[0].paragraphs[para].controls[control]
            else {
                panic!("expected picture")
            };
            pic.raw_picture_extra.clone()
        };
        let picture = |doc: &DocumentCore| {
            let Control::Picture(pic) =
                &doc.document().sections[0].paragraphs[para].controls[control]
            else {
                panic!("expected picture")
            };
            (
                (pic.common.width, pic.common.height),
                pic.crop_reference_size(),
                pic.render_crop_rect(),
            )
        };
        let geometry = |w: u32, h: u32| {
            (
                (3000, 2400),
                Some((w * 75, h * 75)),
                Some((0, 0, (w * 75) as i32, (h * 75) as i32)),
            )
        };
        for (source_format, source_bytes) in [
            ("hwp", source.export_hwp_with_adapter_snapshot().unwrap()),
            ("hwpx", source.export_hwpx_native().unwrap()),
        ] {
            let mut doc = DocumentCore::from_bytes(&source_bytes).unwrap();
            assert_eq!(
                picture(&doc),
                geometry(from_w, from_h),
                "{source_format} before"
            );
            let before_tail = retained_tail(&doc);
            doc.assign_picture_image_native(0, para, &[], control, after, to_w, to_h, "png")
                .unwrap();
            assert_eq!(
                doc.get_control_image_data_native(0, para, &[], control)
                    .unwrap(),
                after
            );
            assert_eq!(
                picture(&doc),
                geometry(to_w, to_h),
                "{source_format} assigned"
            );
            for (format, bytes) in [
                ("hwp", doc.export_hwp_with_adapter_snapshot().unwrap()),
                ("hwpx", doc.export_hwpx_native().unwrap()),
            ] {
                let reopened = DocumentCore::from_bytes(&bytes).unwrap();
                if source_format == "hwp" && format == "hwp" {
                    let after_tail = retained_tail(&reopened);
                    // This synthetic HWP fixture has an unadorned 18-byte picture tail.
                    assert_eq!(before_tail.len(), 18);
                    assert_eq!(after_tail.len(), 18);
                    assert_ne!(before_tail[17], 0, "transparency must have a nonzero byte");
                    assert_eq!(&after_tail[..9], &before_tail[..9]);
                    assert_eq!(&after_tail[17..], &before_tail[17..]);
                }
                let mut expected = geometry(to_w, to_h);
                if source_format == "hwpx" && format == "hwp" {
                    // The HWPX-to-HWP adapter deliberately emits the HWP zero
                    // size sentinel. The full replacement crop must still survive.
                    expected.1 = None;
                }
                assert_eq!(picture(&reopened), expected, "{source_format} → {format}");
                assert_eq!(
                    reopened
                        .get_control_image_data_native(0, para, &[], control)
                        .unwrap(),
                    after
                );
            }
        }
    }
}

fn verify_replaced_hwp_tail(original_tail: &[u8], expected_tail: &[u8], has_known_size: bool) {
    let mut document = DocumentCore::new_empty();
    document.create_blank_document_native().unwrap();
    let result = document
        .insert_picture_native(
            0,
            0,
            0,
            &[],
            ORIGINAL,
            3000,
            2400,
            8,
            6,
            "png",
            "tail",
            None,
            None,
        )
        .unwrap();
    let address: serde_json::Value = serde_json::from_str(&result).unwrap();
    let para = address["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = address["controlIdx"].as_u64().unwrap() as usize;
    let Control::Picture(picture) =
        &mut document.document_mut().sections[0].paragraphs[para].controls[ctrl]
    else {
        panic!("그림 개체");
    };
    picture.raw_picture_extra = original_tail.to_vec();

    let source = document.export_hwp_with_adapter_snapshot().unwrap();
    let mut reopened = DocumentCore::from_bytes(&source).unwrap();
    let picture =
        |doc: &DocumentCore| match &doc.document().sections[0].paragraphs[para].controls[ctrl] {
            Control::Picture(picture) => (
                picture.raw_picture_extra.clone(),
                picture.img_dim,
                picture.render_crop_rect(),
            ),
            _ => panic!("그림 개체"),
        };
    assert_eq!(picture(&reopened).0, original_tail, "교체 전 HWP 원본 꼬리");
    reopened
        .assign_picture_image_native(0, para, &[], ctrl, REPLACEMENT, 2, 3, "png")
        .unwrap();

    for _ in 0..2 {
        let saved = reopened.export_hwp_with_adapter_snapshot().unwrap();
        reopened = DocumentCore::from_bytes(&saved).unwrap();
        let (tail, size, crop) = picture(&reopened);
        assert_eq!(tail, expected_tail, "저장 후 효과·치수·투명도 바이트");
        if has_known_size {
            assert_eq!(size, (150, 225));
        }
        assert_eq!(crop, Some((0, 0, 150, 225)));
        assert_eq!(
            reopened
                .get_control_image_data_native(0, para, &[], ctrl)
                .unwrap(),
            REPLACEMENT
        );
    }
}

#[test]
fn replacement_preserves_shadow_color_and_updates_only_its_size_fields() {
    // 한컴 5.0 표 109·113: 그림자 고정 44바이트 다음에 종류별 색상 값과 색상 효과 목록이 온다.
    for (kind, components) in [(0u32, 1), (1, 1), (2, 1), (3, 1), (4, 1), (5, 3), (6, 3)] {
        let mut effect = vec![0; 9 + 44];
        effect[5..9].copy_from_slice(&1u32.to_le_bytes());
        effect[9..13].copy_from_slice(&2u32.to_le_bytes());
        effect[13..17].copy_from_slice(&0.25f32.to_le_bytes());
        effect.extend_from_slice(&kind.to_le_bytes());
        for _ in 0..components {
            effect.extend_from_slice(&0x11223344u32.to_le_bytes());
        }
        effect.extend_from_slice(&1u32.to_le_bytes());
        effect.extend_from_slice(&3i32.to_le_bytes());
        effect.extend_from_slice(&0.5f32.to_le_bytes());

        for alpha in [&[][..], &[0][..]] {
            let before = [
                effect.as_slice(),
                &600u32.to_le_bytes(),
                &450u32.to_le_bytes(),
                alpha,
            ]
            .concat();
            let after = [
                effect.as_slice(),
                &150u32.to_le_bytes(),
                &225u32.to_le_bytes(),
                alpha,
            ]
            .concat();
            verify_replaced_hwp_tail(&before, &after, true);
        }
    }
}

#[test]
fn replacement_keeps_unrecognized_effect_bytes_and_fills_omitted_known_sizes() {
    let mut unknown = vec![0; 25];
    unknown[5..9].copy_from_slice(&0x80u32.to_le_bytes());
    unknown[9..17].copy_from_slice(b"preserve");
    verify_replaced_hwp_tail(&unknown, &unknown, false);

    for legacy in [
        &[7][..],
        &[7, 1, 2, 3, 4][..],
        &[7, 1, 2, 3, 4, 0, 0, 0, 0][..],
    ] {
        let mut expanded = legacy.to_vec();
        expanded.resize(9, 0);
        expanded.extend_from_slice(&150u32.to_le_bytes());
        expanded.extend_from_slice(&225u32.to_le_bytes());
        verify_replaced_hwp_tail(legacy, &expanded, true);
    }
}
