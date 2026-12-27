//! ByteReader::read_utf16_string 길이 오버플로 및 범위 초과 거부 회귀 테스트.

use std::io;

use rhwp::parser::byte_reader::ByteReader;

#[test]
fn test_read_utf16_string_rejects_length_overflow() {
    let data = [0x41u8, 0x00];
    let mut reader = ByteReader::new(&data);
    let err = reader.read_utf16_string(usize::MAX).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    assert_eq!(reader.remaining(), 2);
}

#[test]
fn test_read_utf16_string_rejects_length_past_end() {
    let data = [0x41u8, 0x00];
    let mut reader = ByteReader::new(&data);
    let err = reader.read_utf16_string(2).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    assert_eq!(reader.remaining(), 2);
}
