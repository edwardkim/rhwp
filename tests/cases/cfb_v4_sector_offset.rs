//! 고정형(컨테이너 읽기 계약): 4,096바이트 섹터(v4) CFB 의 스트림·루트 CLSID 를 `cfb` 크레이트와 같은 자리에서 읽는지 검사한다.
//! 주석 갱신 2026-12-19 KST. 새 파일이라 직전 파일 변경 커밋은 없다.
//! 시각 측정 비해당: 컨테이너 바이트 읽기만 검사하며 조판·렌더링 출력이 없다.
//!
//! MS-CFB 2.2: 헤더 구조체는 512바이트지만 섹터 하나를 통째로 차지하고, v4 는 뒤 3,584바이트를
//! 0 으로 채운다. 섹터 SID `n` 의 파일 오프셋은 `(n + 1) × 섹터 크기` 다. `LenientCfbReader` 와
//! `root_clsid` 는 `512 + n × 섹터 크기` 로 세어 v4 에서 모든 섹터를 3,584바이트 앞에서 읽었다.
//! 기대값 근거: 같은 바이트를 `cfb` 크레이트(엄격 경로 `CfbReader` 가 쓰는 구현)가 읽은 값.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::parser::cfb_reader::{root_clsid, LenientCfbReader};
use std::io::{Cursor, Read, Write};

const SECTOR: usize = 4096;

/// 0x00..0xFA 를 되풀이하되 시작값을 달리한 스트림(섹터 경계가 어긋나면 내용이 달라진다).
fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| ((i + seed as usize) % 251) as u8)
        .collect()
}

/// `cfb` 크레이트로 만든 v4 컨테이너: 큰 스트림 둘(정규 섹터), 작은 스트림 하나(미니 스트림).
fn v4_container() -> (Vec<u8>, Vec<(&'static str, Vec<u8>)>) {
    let streams = vec![
        ("/FileHeader", pattern(256, 3)),
        ("/DocInfo", pattern(9000, 17)),
        ("/BodyText/Section0", pattern(20000, 101)),
    ];
    let mut comp =
        cfb::CompoundFile::create_with_version(cfb::Version::V4, Cursor::new(Vec::new()))
            .expect("v4 생성");
    comp.create_storage("/BodyText").expect("storage");
    for (path, data) in &streams {
        comp.create_stream(path)
            .expect("stream")
            .write_all(data)
            .expect("write");
    }
    comp.flush().expect("flush");
    let bytes = comp.into_inner().into_inner();
    assert_eq!(u16::from_le_bytes([bytes[0x1A], bytes[0x1B]]), 4, "v4");
    assert_eq!(
        u16::from_le_bytes([bytes[0x1E], bytes[0x1F]]),
        12,
        "4,096바이트 섹터"
    );
    (bytes, streams)
}

#[test]
fn lenient_reader_reads_v4_streams_at_spec_sector_offsets() {
    let (bytes, streams) = v4_container();
    let lenient = LenientCfbReader::open(&bytes).expect("lenient open");
    let mut strict = cfb::CompoundFile::open(Cursor::new(bytes.clone())).expect("cfb open");
    for (path, data) in &streams {
        let mut expected = Vec::new();
        strict
            .open_stream(path)
            .expect("cfb stream")
            .read_to_end(&mut expected)
            .expect("cfb read");
        assert_eq!(&expected, data, "{path}: cfb 크레이트 왕복");
        assert_eq!(
            lenient.read_stream(path).expect("lenient stream"),
            expected,
            "{path}"
        );
    }
}

#[test]
fn root_clsid_reads_v4_root_entry_at_spec_sector_offset() {
    const CLSID: [u8; 16] = [
        0x37, 0xa1, 0x3d, 0x4c, 0x90, 0xdc, 0xb9, 0x47, 0x9b, 0xed, 0x59, 0xda, 0xe3, 0x52, 0xa2,
        0x80,
    ];
    let (mut bytes, _) = v4_container();
    // 사양 자리 (디렉터리 시작 SID + 1) × 4096 의 루트 엔트리 +80 에 CLSID 를 쓰고,
    // cfb 크레이트가 같은 값을 루트 CLSID 로 읽는지 먼저 확인한다(자리의 독립 확인).
    let dir_start = u32::from_le_bytes(bytes[0x30..0x34].try_into().unwrap()) as usize;
    let root = (dir_start + 1) * SECTOR;
    bytes[root + 80..root + 96].copy_from_slice(&CLSID);
    let strict = cfb::CompoundFile::open(Cursor::new(bytes.clone())).expect("cfb open");
    assert_eq!(strict.root_entry().clsid().to_bytes_le(), CLSID);

    assert_eq!(root_clsid(&bytes), Some(CLSID));
}
