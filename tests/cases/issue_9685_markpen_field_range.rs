//! 검사 유형: 관계형. 형광펜 표지와 필드가 한 문단에 있어도 필드 범위가 그 글자만 덮고, 저장을 되풀이해도
//! 같은지 본다.
//! 주석 갱신 2026-12-17T21:30:00+09:00. 새 파일.
//! 기대값은 원본 HWPX 의 `fieldBegin`·`fieldEnd` 사이 글자다. 화면 좌표는 쓰지 않는다.
//!
//! 파서는 형광펜 표지를 `text_parts` 에 센티널(시작 9글자, 끝 2글자)로 싣는데, 필드 범위를 세는 순회만
//! 이 글자를 본문으로 셌다. 저장기가 그 범위로 `fieldEnd` 를 다시 쓰므로 저장할 때마다 끝이 늘어났다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use serde_json::Value;
use std::io::{Cursor, Read, Write};

/// 형광펜 → 하이퍼링크 → 형광펜 끝 순서의 문단이 표 칸에 있는 공개 문서.
const SAMPLE: &str =
    "samples/정책연구용역사업 중간진도보고서(살아있는 간장 기증자의 의학적 선별기준 연구).hwpx";
const LINK_TEXT: &str = "https://transplantliving.org/living-donation/";

fn open(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("문서 열기")
}

fn fields(core: &DocumentCore) -> Vec<Value> {
    serde_json::from_str(&core.get_field_list_json()).expect("필드 목록")
}

/// 필드 종류·범위·값. 저장 전후에 같아야 하는 항목만 남긴다.
fn summary(core: &DocumentCore) -> Vec<(String, u64, u64, String)> {
    fields(core)
        .iter()
        .map(|f| {
            (
                f["fieldType"].as_str().unwrap_or_default().to_string(),
                f["startCharIdx"].as_u64().expect("시작"),
                f["endCharIdx"].as_u64().expect("끝"),
                f["value"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

/// HWPX 의 `Contents/section0.xml` 만 바꾼다.
fn with_section(bytes: &[u8], edit: impl Fn(String) -> String) -> Vec<u8> {
    let mut source = zip::ZipArchive::new(Cursor::new(bytes)).expect("HWPX ZIP");
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).expect("항목");
        let name = entry.name().expect("항목 이름").to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).expect("항목 읽기");
        if name == "Contents/section0.xml" {
            data = edit(String::from_utf8(data).expect("UTF-8")).into_bytes();
        }
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        out.start_file(name, stored).expect("항목 쓰기");
        out.write_all(&data).expect("항목 내용");
    }
    out.finish().expect("ZIP 마감").into_inner()
}

#[test]
fn highlighted_hyperlink_covers_only_its_own_text() {
    let core = open(&std::fs::read(SAMPLE).expect("공개 문서"));
    let link = fields(&core)
        .into_iter()
        .find(|f| f["fieldType"] == "hyperlink")
        .expect("하이퍼링크");
    assert_eq!(link["value"], LINK_TEXT, "링크가 덮는 글");
}

#[test]
fn repeated_saves_keep_every_field_range() {
    let first = open(&std::fs::read(SAMPLE).expect("공개 문서"));
    let expected = summary(&first);
    assert!(expected.iter().any(|f| f.3 == LINK_TEXT));

    let mut bytes = first.export_hwpx_native().expect("HWPX 저장");
    for round in 1..=3 {
        let again = open(&bytes);
        assert_eq!(summary(&again), expected, "HWPX {round}번째 저장");
        bytes = again.export_hwpx_native().expect("HWPX 재저장");
    }

    let mut bytes = first.export_hwp_native().expect("HWP 저장");
    for round in 1..=2 {
        let again = open(&bytes);
        let links: Vec<_> = summary(&again)
            .into_iter()
            .filter(|f| f.0 == "hyperlink")
            .collect();
        let expected_links: Vec<_> = expected
            .iter()
            .filter(|f| f.0 == "hyperlink")
            .cloned()
            .collect();
        assert_eq!(links, expected_links, "HWP {round}번째 저장");
        bytes = again.export_hwp_native().expect("HWP 재저장");
    }
}

/// 시작 표지만이 아니라 끝 표지와 글자 사이(`hp:t` 안) 표지도 범위에 들지 않는다. 누름틀 앞에서 닫힌
/// 형광펜, 누름틀 안의 형광펜을 차례로 둔다.
#[test]
fn markpen_before_and_inside_a_click_here_field_takes_no_width() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core.insert_text_native(0, 0, 0, "앞글 ").expect("앞글");
    core.insert_click_here_field_at(0, 0, 3, "안내", "", "이름", true)
        .expect("누름틀");
    core.set_field_value_by_name("이름", "홍길동")
        .expect("누름틀 값");
    let plain = core.export_hwpx_native().expect("HWPX 저장");
    let expected = summary(&open(&plain));
    assert_eq!(expected.len(), 1);
    assert_eq!(expected[0].3, "홍길동");

    let marked = with_section(&plain, |xml| {
        let begin = r##"<hp:markpenBegin color="#FFFF00"/>"##;
        let end = "<hp:markpenEnd/>";
        let edited = xml
            .replacen("앞글 ", &format!("{begin}앞글{end} "), 1)
            .replacen("홍길동", &format!("홍{begin}길{end}동"), 1);
        assert_eq!(edited.matches("<hp:markpenBegin").count(), 2);
        edited
    });
    let core = open(&marked);
    assert_eq!(summary(&core), expected, "형광펜을 넣은 문서");

    let saved = open(&core.export_hwpx_native().expect("HWPX 재저장"));
    assert_eq!(summary(&saved), expected, "형광펜 문서를 다시 저장");
    let marks = |core: &DocumentCore| {
        core.document().sections[0].paragraphs[0]
            .markpen_marks
            .len()
    };
    assert_eq!(marks(&core), 4);
    assert_eq!(marks(&saved), 4, "형광펜 표지 보존");
}
