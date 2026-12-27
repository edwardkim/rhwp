//! 관계형·고정형. UTF-16 길이 오류 시 읽기 위치 보존과 오류 종류를 확인한다.
//! 주석 갱신 2026-12-27T15:26:51+09:00. 직전 파일 변경 2026-12-27T13:10:17+09:00 cc552c2673141d33d70d405d83e90d49ab88cc3d.
//! 2026-12-27에 UTF-16LE 한 글자(41 00)에서 코드 단위 수로 `usize::MAX`와 2를 요청했다.
//! 두 경우 모두 `InvalidData`를 반환하고 2바이트가 그대로 남았다.
//! 바이트 판독만 검사하므로 문서의 쪽별 실루엣 측정은 적용하지 않는다.
//! 근거는 mydocs/pr/assets/dragonnite1221-20261227/README.md의 regression_suite_006 결과다.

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
