//! [#10078] `mini_cfb` 형제 정렬은 이름의 UTF-16 코드 단위로 한다 (MS-CFB 2.6.4).
//!
//! 디렉터리 red-black 트리는 이름 길이(UTF-16 코드 단위 수)가 먼저, 길이가 같으면 대문자로
//! 바꾼 이름의 코드 단위 순이다. 정렬 키를 UTF-8 바이트 길이로 세면 한글 한 글자(UTF-16 1단위,
//! UTF-8 3바이트)가 영문 두 글자 뒤로 가고, `cfb` 크레이트는 그 컨테이너를
//! `Malformed directory (name ordering, ...)` 로 거부한다 — rhwp 자신의 OLE 열거
//! (`all_ole_streams`)도 그 크레이트로 읽으므로 재포장한 개체를 다시 열지 못한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::parser::ole_container::{all_ole_streams, ole_root_clsid};
use rhwp::serializer::mini_cfb::{build_cfb, build_cfb_with_root_clsid};
use rhwp::serializer::ole_container::replace_ole_stream;

const CLSID: [u8; 16] = [
    0x37, 0xa1, 0x3d, 0x4c, 0x90, 0xdc, 0xb9, 0x47, 0x9b, 0xed, 0x59, 0xda, 0xe3, 0x52, 0xa2, 0x80,
];

/// 독립 리더(`cfb` 크레이트)로 스트림 하나를 되읽는다.
fn read_stream(bytes: &[u8], path: &str) -> Vec<u8> {
    let mut cfb = cfb::CompoundFile::open(std::io::Cursor::new(bytes)).expect("CFB 열기");
    let mut out = Vec::new();
    std::io::Read::read_to_end(&mut cfb.open_stream(path).expect("스트림 열기"), &mut out)
        .expect("스트림 읽기");
    out
}

fn build_and_read_back(names: &[&str]) {
    let streams: Vec<(String, Vec<u8>)> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.to_string(), vec![i as u8 + 1; 8]))
        .collect();
    let refs: Vec<(&str, &[u8])> = streams
        .iter()
        .map(|(name, data)| (name.as_str(), data.as_slice()))
        .collect();
    let bytes = build_cfb(&refs).expect("CFB 만들기");
    for (name, data) in &streams {
        assert_eq!(&read_stream(&bytes, name), data, "{name}");
    }
}

/// 한글 한 글자 이름은 영문 두 글자 이름보다 짧다.
#[test]
fn hangul_names_sort_by_utf16_length() {
    build_and_read_back(&["/AB", "/가", "/CD", "/나다", "/EFG", "/HI"]);
}

/// 대문자 변환이 글자 수를 바꾸면(`ß` → `SS`) 길이 비교가 어긋난다. 정렬 키는 글자 하나를
/// 글자 하나로 바꾸는 대문자만 쓴다.
#[test]
fn uppercasing_keeps_one_char_for_one() {
    build_and_read_back(&["/ß", "/AB", "/C", "/DEF"]);
}

/// 제품 경로: 한글 이름 스트림이 든 중첩 OLE CFB 를 재포장하고 다시 연다.
#[test]
fn repacked_ole_container_with_hangul_stream_names_reopens() {
    let original = build_cfb_with_root_clsid(
        &[
            ("Contents", b"legacy-grid".as_slice()),
            ("가", b"hangul-1".as_slice()),
            ("AB", b"ascii-2".as_slice()),
            ("나다", b"hangul-2".as_slice()),
            ("EFG", b"ascii-3".as_slice()),
        ],
        CLSID,
    )
    .expect("샘플 CFB");
    assert!(all_ole_streams(&original).is_some(), "원본이 열려야 한다");

    let out = replace_ole_stream(&original, "Contents", b"new-grid").expect("재포장");
    let streams = all_ole_streams(&out).expect("재포장한 CFB 가 열려야 한다");
    let find = |name: &str| {
        streams
            .iter()
            .find(|(path, _)| path.trim_start_matches('/') == name)
            .map(|(_, data)| data.clone())
    };

    assert_eq!(find("Contents").as_deref(), Some(&b"new-grid"[..]));
    assert_eq!(find("가").as_deref(), Some(&b"hangul-1"[..]));
    assert_eq!(find("AB").as_deref(), Some(&b"ascii-2"[..]));
    assert_eq!(find("나다").as_deref(), Some(&b"hangul-2"[..]));
    assert_eq!(find("EFG").as_deref(), Some(&b"ascii-3"[..]));
    assert_eq!(ole_root_clsid(&out), Some(CLSID));
}
