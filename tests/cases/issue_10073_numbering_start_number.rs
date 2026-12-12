//! [#10073] HWP 5.0.2.5 미만 `HWPTAG_NUMBERING` 의 시작 번호가 1로 덮어써지던 문제.
//!
//! 5.0.2.5 미만 레코드는 7수준 정의 뒤 `UINT16 start_number` 에서 끝나고, 5.0.2.5부터 붙는
//! 수준별 시작번호 `UINT32[7]` 이 없다. 종전 파서는 없는 배열을 `unwrap_or(1)` 로 읽어
//! `level_start_numbers` 를 모두 1로 채웠고, 조판과 HWPX 직렬화가 이 배열을 쓰므로 시작
//! 번호 26인 문단 번호가 1부터 매겨지고 HWPX 로 저장하면 `start="1"` 로 굳었다.
//! 한/글 2022 는 이 시작 번호를 1수준 시작번호로 쓰고 2수준 이하는 1로 둔다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;

use rhwp::model::document::Document;
use rhwp::parser::doc_info::parse_doc_info;
use rhwp::parser::tags::HWPTAG_NUMBERING;
use rhwp::serializer::hwpx::serialize_hwpx;

/// 레코드 헤더(태그 10비트, 수준 10비트, 크기 12비트) + 데이터.
fn record(tag: u16, data: &[u8]) -> Vec<u8> {
    assert!(data.len() < 0xFFF);
    let header = u32::from(tag) | ((data.len() as u32) << 20);
    let mut out = header.to_le_bytes().to_vec();
    out.extend_from_slice(data);
    out
}

/// 7수준(머리 정보 12바이트 + 빈 형식 문자열) 뒤에 시작 번호만 있는 5.0.2.5 미만 레코드.
fn numbering_record(start_number: u16, level_starts: Option<[u32; 7]>) -> Vec<u8> {
    let mut data = Vec::new();
    for _ in 0..7 {
        data.extend_from_slice(&[0u8; 12]); // attr, 너비 보정, 본문과의 거리, 글자 모양
        data.extend_from_slice(&0u16.to_le_bytes()); // 형식 문자열 길이
    }
    data.extend_from_slice(&start_number.to_le_bytes());
    if let Some(starts) = level_starts {
        for start in starts {
            data.extend_from_slice(&start.to_le_bytes());
        }
    }
    record(HWPTAG_NUMBERING, &data)
}

/// header.xml 의 첫 번호 정의에서 수준별 paraHead `start` 값.
fn para_head_starts(hwpx: &[u8]) -> Vec<String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(hwpx)).expect("zip");
    let mut xml = String::new();
    zip.by_name("Contents/header.xml")
        .expect("header.xml")
        .read_to_string(&mut xml)
        .expect("read");
    let numbering = &xml[xml.find("<hh:numbering ").expect("번호 정의")..];
    let numbering = &numbering[..numbering.find("</hh:numbering>").expect("번호 정의 끝")];
    numbering
        .match_indices("<hh:paraHead")
        .map(|(at, _)| {
            let tag = &numbering[at..];
            let tag = &tag[..tag.find('>').expect("태그 끝")];
            let value = &tag[tag.find("start=\"").expect("start") + 7..];
            value[..value.find('"').expect("닫는 따옴표")].to_string()
        })
        .collect()
}

#[test]
fn pre_5025_numbering_uses_start_number_for_level_1() {
    let (doc_info, _) = parse_doc_info(&numbering_record(26, None)).expect("DocInfo 파싱");
    let numbering = &doc_info.numberings[0];

    assert_eq!(numbering.start_number, 26);
    assert_eq!(numbering.level_start_numbers[0], 26);
    assert!(numbering.level_start_numbers[1..].iter().all(|&n| n == 1));

    let mut doc = Document::default();
    doc.doc_info.numberings.push(numbering.clone());
    let hwpx = serialize_hwpx(&doc).expect("HWPX 직렬화");
    let starts = para_head_starts(&hwpx);
    assert_eq!(starts.first().map(String::as_str), Some("26"));
    assert!(starts[1..].iter().all(|s| s == "1"), "{starts:?}");
}

#[test]
fn level_start_numbers_are_read_when_present() {
    let starts = [5, 6, 7, 8, 9, 10, 11];
    let (doc_info, _) = parse_doc_info(&numbering_record(26, Some(starts))).expect("DocInfo 파싱");
    assert_eq!(doc_info.numberings[0].level_start_numbers[..7], starts);
}
