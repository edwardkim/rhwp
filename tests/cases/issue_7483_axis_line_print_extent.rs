//! 관계형 — #7483 새 수평·수직선의 저장 크기와 실제 끝점, 재개방 계약.
//! 주석 갱신: 2026-12-18T10:02:00+09:00 (새 파일).
//! 독립 한컴 2020 진단 Print에서 저장 폭 1HU일 때 화살표 표시 복원, 양 backend 100%.

use rhwp::document_core::DocumentCore;
use rhwp::model::{control::Control, shape::ShapeObject};

#[test]
fn axis_aligned_line_preserves_direction_and_nonzero_storage_extents() {
    for (width, height, flip_x, flip_y) in [
        (0, 2000, false, false),
        (2000, 0, false, false),
        (0, 2000, false, true),
        (2000, 0, true, false),
        (300, 2000, false, false),
    ] {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        let result: serde_json::Value = serde_json::from_str(
            &core
                .create_shape_control_native(
                    0,
                    0,
                    0,
                    width,
                    height,
                    1000,
                    1000,
                    false,
                    "InFrontOfText",
                    "line",
                    flip_x,
                    flip_y,
                    &[],
                )
                .unwrap(),
        )
        .unwrap();
        let para = result["paraIdx"].as_u64().unwrap() as usize;
        let control = result["controlIdx"].as_u64().unwrap() as usize;
        core.set_shape_properties_native(0, para, control, r#"{"arrowEnd":1,"borderWidth":120}"#)
            .unwrap();
        for bytes in [
            core.export_hwp_native().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&bytes).unwrap();
            let Control::Shape(shape) =
                &reopened.document().sections[0].paragraphs[para].controls[control]
            else {
                panic!("generated shape")
            };
            let ShapeObject::Line(line) = shape.as_ref() else {
                panic!("line")
            };
            assert_eq!(
                (line.common.width, line.common.height),
                (width.max(1), height.max(1))
            );
            let attr = &line.drawing.shape_attr;
            assert_eq!(
                (attr.original_width, attr.original_height),
                (width.max(1), height.max(1))
            );
            assert_eq!(
                (attr.current_width, attr.current_height),
                (width.max(1), height.max(1))
            );
            assert_eq!(
                line.end.x - line.start.x,
                if flip_x {
                    -(width as i32)
                } else {
                    width as i32
                }
            );
            assert_eq!(
                line.end.y - line.start.y,
                if flip_y {
                    -(height as i32)
                } else {
                    height as i32
                }
            );
        }
    }
}
