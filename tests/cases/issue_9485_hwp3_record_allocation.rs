//! #9485: HWP3 drawing point counts and record lengths cannot allocate from absent bytes.
use rhwp::parser::hwp3::drawing::{
    Hwp3DrawingCurve, Hwp3DrawingExtendedPolygon, Hwp3DrawingPolygon, Hwp3DrawingTextBox,
};
use rhwp::parser::hwp3::records::Hwp3AdditionalInfoBlock;
use std::io::ErrorKind;

fn drawing_header(count: u32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&count.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data
}

#[test]
fn oversized_point_storage_is_rejected_before_reading_payload() {
    // The old element-count cap admitted a 2 GiB coordinate allocation.
    let input = drawing_header(256 * 1024 * 1024);
    assert_eq!(
        Hwp3DrawingPolygon::read(input.as_slice())
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        Hwp3DrawingCurve::read(input.as_slice()).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        Hwp3DrawingExtendedPolygon::read(input.as_slice())
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    // The extended record has an additional byte per point.
    let input = drawing_header(256 * 1024 * 1024 / 8);
    assert_eq!(
        Hwp3DrawingExtendedPolygon::read(input.as_slice())
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn normal_points_and_truncated_records_keep_their_read_contract() {
    let mut input = drawing_header(2);
    for value in [10i32, -20, 30, 40] {
        input.extend_from_slice(&value.to_le_bytes());
    }
    let expected = [[10, -20], [30, 40]];
    assert_eq!(
        Hwp3DrawingPolygon::read(input.as_slice()).unwrap().points,
        expected
    );
    assert_eq!(
        Hwp3DrawingCurve::read(input.as_slice()).unwrap().points,
        expected
    );
    assert_eq!(
        Hwp3DrawingExtendedPolygon::read(input.as_slice())
            .unwrap_err()
            .kind(),
        ErrorKind::UnexpectedEof
    );
    input.extend_from_slice(&[1, 2]);
    let parsed = Hwp3DrawingExtendedPolygon::read(input.as_slice()).unwrap();
    assert_eq!(parsed.points, expected);
    assert_eq!(parsed.line_attrs, [1, 2]);
    // Declared lengths below the byte cap still require a complete payload.
    let mut record = Vec::new();
    record.extend_from_slice(&1u32.to_le_bytes());
    record.extend_from_slice(&(128 * 1024 * 1024u32).to_le_bytes());
    assert_eq!(
        Hwp3AdditionalInfoBlock::read(record.as_slice())
            .unwrap_err()
            .kind(),
        ErrorKind::UnexpectedEof
    );
    assert_eq!(
        Hwp3DrawingTextBox::read(record.as_slice())
            .unwrap_err()
            .kind(),
        ErrorKind::UnexpectedEof
    );
    let normal = [1u32.to_le_bytes(), 3u32.to_le_bytes()].concat();
    let normal = [normal, vec![7, 8, 9]].concat();
    assert_eq!(
        Hwp3AdditionalInfoBlock::read(normal.as_slice())
            .unwrap()
            .data,
        [7, 8, 9]
    );
}
