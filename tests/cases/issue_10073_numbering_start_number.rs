//! [관계형·고정형] 번호 정의와 문단 간 번호 흐름, 재시작 값과 저장 보존을 검사한다.
//! 주석 갱신 2026-12-13 04:50:41 KST. 직전 파일 변경 cc0a99630bf0db26dc1cc8fca4bb0340e499609e (2026-12-12 19:56:54 +09:00).
//! 2026-12-13 한컴 2020 Print 대비 96dpi, 색상 경계 보정 전 2px 내용 실루엣.
//! numbering-5024-start-26.hwp 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%, fresh WASM 100.00%.
//! 근거 mydocs/pr/assets/rionhwang0-20261213/comparison.tsv
//!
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
use rhwp::DocumentCore;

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

fn numbered_document() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10073/numbering-5024-start-26.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn reopen(document: &DocumentCore, hwpx: bool) -> DocumentCore {
    let bytes = if hwpx {
        document.export_hwpx_native().unwrap()
    } else {
        document.export_hwp_native().unwrap()
    };
    DocumentCore::from_bytes(&bytes).unwrap()
}

/// 첫 세 본문과 마지막 빈 문단의 머리를 실제 배치 순서로 확인한다.
fn check_heads(document: &DocumentCore, expected: [&str; 4]) {
    let layout: serde_json::Value =
        serde_json::from_str(&document.get_page_text_layout_native(0).unwrap()).unwrap();
    let heads: Vec<_> = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| run.get("charStart").is_none())
        .filter_map(|run| run["text"].as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .collect();
    assert_eq!(heads, expected);
}

fn check_restart(document: &DocumentCore, para: usize, mode: u8, start: u32) {
    let props: serde_json::Value =
        serde_json::from_str(&document.get_para_properties_at_native(0, para).unwrap()).unwrap();
    assert_eq!(props["numberingRestartMode"], mode);
    assert_eq!(props["numberingStartNum"], start);
}

#[test]
fn restart_replaces_the_definition_start_and_survives_two_saves() {
    for (start, expected) in [
        (1, ["26.", "1.", "2.", "3."]),
        (9, ["26.", "9.", "10.", "11."]),
        (26, ["26.", "26.", "27.", "28."]),
    ] {
        for hwpx in [false, true] {
            let mut document = numbered_document();
            if hwpx {
                // 원본 paraHead XML이 모델 값보다 앞서 저장되는 입력도 확인한다.
                document = reopen(&document, true);
            }
            check_heads(&document, ["26.", "27.", "28.", "29."]);
            document
                .set_numbering_restart_native(0, 1, 2, start)
                .unwrap();
            check_heads(&document, expected);
            for format in [hwpx, !hwpx] {
                document = reopen(&document, format);
                check_heads(&document, expected);
                check_restart(&document, 0, 2, 26);
                check_restart(&document, 1, 2, start);
                check_restart(&document, 2, 0, start);
            }
        }
    }
}

#[test]
fn resume_previous_list_then_join_the_preceding_list() {
    let mut document = numbered_document();
    document.set_numbering_restart_native(0, 1, 2, 9).unwrap();
    document.set_numbering_restart_native(0, 2, 1, 0).unwrap();
    check_heads(&document, ["26.", "9.", "27.", "28."]);
    let mut document = reopen(&document, true);
    check_restart(&document, 2, 1, 26);
    check_heads(&document, ["26.", "9.", "27.", "28."]);
    document.set_numbering_restart_native(0, 1, 0, 0).unwrap();
    check_heads(&document, ["26.", "27.", "28.", "29."]);
    let document = reopen(&document, false);
    check_restart(&document, 1, 0, 26);
    check_heads(&document, ["26.", "27.", "28.", "29."]);
}

#[test]
fn restart_only_changes_the_selected_level_until_its_parent_resumes() {
    let mut document = numbered_document();
    document
        .apply_para_format_native(0, 2, r#"{"paraLevel":1}"#)
        .unwrap();
    document.set_numbering_restart_native(0, 1, 2, 9).unwrap();
    check_heads(&document, ["26.", "9.", "가.", "10."]);
    check_heads(&reopen(&document, true), ["26.", "9.", "가.", "10."]);

    let mut document = numbered_document();
    for index in [1, 2] {
        document
            .apply_para_format_native(0, index, r#"{"paraLevel":1}"#)
            .unwrap();
    }
    document.set_numbering_restart_native(0, 1, 2, 9).unwrap();
    for hwpx in [true, false] {
        document = reopen(&document, hwpx);
        check_heads(&document, ["26.", "자.", "차.", "27."]);
        check_restart(&document, 1, 2, 9);
    }
}

#[test]
fn explicit_paragraph_restart_does_not_add_the_definition_start_twice() {
    use rhwp::model::paragraph::NumberingRestart;
    let mut document = numbered_document();
    let mut body = document.document().clone();
    body.sections[0].paragraphs[1].numbering_restart = Some(NumberingRestart::NewStart(9));
    document.set_document(body);
    check_heads(&document, ["26.", "9.", "10.", "11."]);
}

#[test]
fn restart_retains_other_attributes_when_the_source_omits_start() {
    let mut document = numbered_document();
    let original = "<hh:paraHead level='1' checkable='1'>^1.</hh:paraHead>";
    document.document_mut().doc_info.numberings[0].raw_para_heads = Some(original.into());
    // 생략된 시작값은 실제 HWPX 판독 경로에서 해석한다.
    let mut document = reopen(&document, true);
    let before = document.document().doc_info.numberings[0]
        .raw_para_heads
        .clone();
    document.set_numbering_restart_native(0, 1, 2, 9).unwrap();
    let definitions = &document.document().doc_info.numberings;
    assert_eq!(definitions[0].raw_para_heads, before);
    let edited = definitions
        .last()
        .unwrap()
        .raw_para_heads
        .as_deref()
        .unwrap();
    assert!(edited.contains("checkable='1'"));
    assert!(edited.contains("start=\"9\""));
    let saved = reopen(&document, true);
    let definitions = &saved.document().doc_info.numberings;
    assert_eq!(definitions[0].raw_para_heads, before);
    let updated = definitions.last().unwrap();
    assert_eq!(updated.level_start_numbers[0], 9);
    assert!(updated
        .raw_para_heads
        .as_deref()
        .unwrap()
        .contains("checkable='1'"));
}
