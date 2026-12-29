//! 관계형 — #5890 한쪽 앵커 이동과 취소·재실행의 끝점, 경로, 변환 및 저장 바이트.
//! 주석 갱신 2026-12-30T08:47:16+09:00. 2026-12-30 한컴 2020 Print 96dpi, 2px 이웃 raw 실루엣.
//! connector-stroke.hwp 및 .hwpx 각각 1쪽, 원본·실행 취소 후 저장본 1쪽과 최저 Native 100.00%, fresh WASM 100.00%.
//! connector-arc.hwp 및 .hwpx 각각 1쪽, 원본·실행 취소 후 저장본 1쪽과 최저 Native 100.00%, fresh WASM 100.00%.
//! 근거 mydocs/pr/assets/oldest3_20261230/5890/pages.tsv. 그림의 음수 위치와 상쇄 행렬은 좌표와 저장 바이트로 별도 판정.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{LineShape, ShapeObject};

fn sample(kind: &str, format: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/semanticist21-20261124-rework")
        .join(format!("connector-{kind}.{format}"));
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn shape(doc: &DocumentCore, ci: usize) -> &ShapeObject {
    let Control::Shape(s) = &doc.document().sections[0].paragraphs[0].controls[ci] else {
        panic!("도형이 아니다")
    };
    s
}

fn connector(doc: &DocumentCore) -> &LineShape {
    let ShapeObject::Line(line) = shape(doc, 3) else {
        panic!("연결선이 아니다")
    };
    line
}

fn check_anchors(doc: &DocumentCore) {
    let a = shape(doc, 2).common();
    let b = shape(doc, 5).common();
    let line = connector(doc);
    let world = |x: i32, y: i32| {
        (
            line.common.horizontal_offset + x as u32,
            line.common.vertical_offset + y as u32,
        )
    };
    assert_eq!(
        world(line.start.x, line.start.y),
        (
            a.horizontal_offset + a.width,
            a.vertical_offset + a.height / 2
        )
    );
    assert_eq!(
        world(line.end.x, line.end.y),
        (b.horizontal_offset, b.vertical_offset + b.height / 2)
    );
}

fn save(doc: &DocumentCore) -> [Vec<u8>; 2] {
    check_anchors(doc);
    let files = [
        doc.export_hwp_with_adapter_snapshot().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ];
    for file in &files {
        check_anchors(&DocumentCore::from_bytes(file).unwrap());
    }
    files
}

fn move_by(doc: &mut DocumentCore, ci: usize, dx: i32) -> u32 {
    let c = shape(doc, ci).common();
    let x = c.horizontal_offset.checked_add_signed(dx).unwrap();
    let y = c.vertical_offset;
    let id = doc
        .move_connected_object_native(0, 0, ci, x, y)
        .unwrap()
        .unwrap();
    assert_eq!(shape(doc, ci).common().horizontal_offset, x);
    id
}

#[test]
fn each_side_restores_route_and_storage_after_repeated_undo_redo() {
    for kind in ["stroke", "arc"] {
        for format in ["hwp", "hwpx"] {
            for ci in [2, 5] {
                let mut doc = sample(kind, format);
                let raw = doc.document().sections[0].raw_stream.clone();
                if format == "hwp" {
                    assert!(raw.is_some());
                }
                let before = save(&doc);
                let original = connector(&doc).drawing.shape_attr.raw_rendering.clone();
                let id = move_by(&mut doc, ci, 850);
                assert!(doc.document().sections[0].raw_stream.is_none());
                let moved = save(&doc);
                assert_ne!(before, moved);
                for _ in 0..2 {
                    doc.swap_picture_transform_native(id).unwrap();
                    assert!(doc.document().sections[0].raw_stream == raw);
                    assert_eq!(connector(&doc).drawing.shape_attr.raw_rendering, original);
                    assert!(save(&doc) == before, "{kind}.{format} {ci} 취소");
                    doc.swap_picture_transform_native(id).unwrap();
                    assert!(doc.document().sections[0].raw_stream.is_none());
                    assert!(save(&doc) == moved, "{kind}.{format} {ci} 재실행");
                }
                doc.discard_picture_transform_native(id);
                assert!(doc.swap_picture_transform_native(id).is_err());
            }
        }
    }
}

#[test]
fn opposite_steps_restore_different_routes_at_the_same_anchor_position() {
    let mut doc = sample("stroke", "hwpx");
    let Control::Shape(s) = &mut doc.document_mut().sections[0].paragraphs[0].controls[3] else {
        panic!("도형이 아니다")
    };
    // 합성값은 항등이지만 실제 행렬 두 개의 이동 성분은 0이 아니다.
    let mut raw = 1u16.to_le_bytes().to_vec();
    let matrix = |x: f64| [1.0, 0.0, x, 0.0, 1.0, 0.0];
    raw.extend(
        [matrix(10.0), matrix(-10.0), matrix(0.0)]
            .into_iter()
            .flatten()
            .flat_map(f64::to_le_bytes),
    );
    s.shape_attr_mut().raw_rendering = raw.clone();
    let before = save(&doc);
    let first = move_by(&mut doc, 2, 850);
    let second = move_by(&mut doc, 2, -850);
    let moved = save(&doc);
    assert_ne!(before, moved);
    for id in [second, first] {
        doc.swap_picture_transform_native(id).unwrap();
    }
    assert_eq!(connector(&doc).drawing.shape_attr.raw_rendering, raw);
    assert!(save(&doc) == before);
    for id in [first, second] {
        doc.swap_picture_transform_native(id).unwrap();
    }
    assert!(save(&doc) == moved);
}

#[test]
fn connected_picture_keeps_signed_offsets_through_undo_and_redo() {
    let mut doc = sample("stroke", "hwpx");
    let mut common = shape(&doc, 2).common().clone();
    common.instance_id = connector(&doc).connector.as_ref().unwrap().start_subject_id;
    let (x, y, width) = (
        common.horizontal_offset,
        common.vertical_offset,
        common.width,
    );
    let picture = rhwp::model::image::Picture {
        common,
        ..Default::default()
    };
    doc.document_mut().sections[0].paragraphs[0].controls[2] = Control::Picture(Box::new(picture));
    let check = |doc: &DocumentCore, expected: i32| {
        let Control::Picture(p) = &doc.document().sections[0].paragraphs[0].controls[2] else {
            panic!("그림이 아니다")
        };
        assert_eq!(p.common.horizontal_offset as i32, expected);
        let line = connector(doc);
        assert_eq!(
            line.common.horizontal_offset as i32 + line.start.x,
            expected + width as i32
        );
    };
    check(&doc, x as i32);
    let id = doc
        .move_connected_object_native(0, 0, 2, (-100i32) as u32, y)
        .unwrap()
        .unwrap();
    check(&doc, -100);
    doc.swap_picture_transform_native(id).unwrap();
    check(&doc, x as i32);
    doc.swap_picture_transform_native(id).unwrap();
    check(&doc, -100);
}

#[test]
fn disconnected_object_is_untouched_and_relinked_line_blocks_swap() {
    let mut doc = sample("arc", "hwpx");
    let before = save(&doc);
    assert_eq!(
        doc.move_connected_object_native(0, 0, 4, 12000, 40000)
            .unwrap(),
        None
    );
    assert!(save(&doc) == before);
    let id = move_by(&mut doc, 5, 850);
    let moved = shape(&doc, 5).common().horizontal_offset;
    let Control::Shape(s) = &mut doc.document_mut().sections[0].paragraphs[0].controls[3] else {
        panic!("도형이 아니다")
    };
    let ShapeObject::Line(line) = s.as_mut() else {
        panic!("연결선이 아니다")
    };
    line.connector.as_mut().unwrap().end_subject_id = 0;
    assert!(doc.swap_picture_transform_native(id).is_err());
    assert_eq!(shape(&doc, 5).common().horizontal_offset, moved);
    assert_eq!(
        connector(&doc).connector.as_ref().unwrap().end_subject_id,
        0
    );
}
