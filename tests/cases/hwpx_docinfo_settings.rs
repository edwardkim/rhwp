//! 관계형·고정형 검사. HWPX 헤더와 DocInfo의 금칙 문자 목록 및 호환 설정을 대조한다.
//! 주석 갱신 2026-12-22T03:21:50+09:00 (새 파일).
//! 2026-12-22 한컴 2024 13.0.0.4225의 양방향 저장으로 문서 #1289의 원본 20804791·20804793에서
//! 태그 94의 길이 0·0·92·51과 네 문자열을 확인했다. 문서 #1290의 22012513·22012403과 탭
//! 설정 대조군의 레코드 30·31은 같은 Word 기본값이다. 화면 위치를 고정하지 않는 저장 검사다.

use rhwp::parser::hwpx::header::parse_hwpx_header;
use rhwp::DocumentCore;
use std::io::Read;

fn document(settings: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let xml = format!(
        r#"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
        <hh:refList></hh:refList>{settings}</hh:head>"#
    );
    let (info, _) = parse_hwpx_header(&xml).unwrap();
    let base = &mut core.document_mut().doc_info;
    base.extra_records = info.extra_records;
    base.hwpx_head_tail = info.hwpx_head_tail;
    core
}

fn record(core: &DocumentCore, tag: u16) -> &[u8] {
    let records = &core.document().doc_info.extra_records;
    let mut found = records.iter().filter(|r| r.tag_id == tag);
    let r = found.next().expect("DocInfo 레코드");
    assert!(found.next().is_none());
    if tag == 94 {
        assert_eq!(r.level, 1);
        assert!(records
            .windows(2)
            .any(|p| p[0].tag_id == 27 && p[1].tag_id == 94));
    }
    &r.data
}

fn header(core: &DocumentCore) -> String {
    let bytes = core.export_hwpx_native().unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("Contents/header.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

const LINK: &str = "<hh:docOption><hh:linkinfo/></hh:docOption>";

#[test]
fn four_lists_keep_their_utf16_lengths_and_positions_through_hwp() {
    // 빈 목록의 공백과 보조 평면 문자 한 개(두 코드 단위)를 구별한다.
    let settings = r#"<hh:forbiddenWordList itemCnt="4">
        <hh:forbiddenWord>IAA=</hh:forbiddenWord><hh:forbiddenWord>AKw=</hh:forbiddenWord>
        <hh:forbiddenWord>QQBC
        AA==</hh:forbiddenWord><hh:forbiddenWord>PdgA3g==</hh:forbiddenWord>
        </hh:forbiddenWordList>"#;
    for option in ["", LINK] {
        let mut core = document(&format!("{settings}{option}"));
        let expected = [
            0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0, 0x00, 0xac, 0x41, 0, 0x42, 0, 0x3d,
            0xd8, 0, 0xde,
        ];
        for _ in 0..2 {
            assert_eq!(record(&core, 94), expected);
            core = DocumentCore::from_bytes(&core.export_hwp_with_adapter().unwrap()).unwrap();
            assert_eq!(record(&core, 94), expected);
            let xml = header(&core);
            let tree = roxmltree::Document::parse(&xml).unwrap();
            let list = tree
                .root_element()
                .children()
                .find(|e| e.has_tag_name("forbiddenWordList"))
                .unwrap();
            assert_eq!(list.attribute("itemCnt"), Some("4"));
            let words: Vec<_> = list
                .children()
                .filter(|e| e.has_tag_name("forbiddenWord"))
                .map(|e| e.text().unwrap())
                .collect();
            assert_eq!(words, ["IAA=", "AKw=", "QQBCAA==", "PdgA3g=="]);
            core = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        }
    }
}

#[test]
fn short_list_is_zero_padded_but_invalid_or_nested_lists_do_not_replace_the_default() {
    let one = r#"<hh:forbiddenWordList itemCnt="1"><hh:forbiddenWord>AKw=</hh:forbiddenWord></hh:forbiddenWordList>"#;
    let doc = document(&format!("{one}{LINK}"));
    assert_eq!(
        record(&doc, 94),
        [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xac]
    );
    for list in [
        String::new(),
        format!("<hh:other>{one}</hh:other>"),
        one.replace("AKw=", "AQ=="),
        one.replace("AKw=", "???"),
        one.replace("\"1\"", "\"2\""),
    ] {
        let doc = document(&format!("{list}{LINK}"));
        assert_eq!(record(&doc, 94), [0; 16]);
    }
}

#[test]
fn invalid_record_lengths_never_export_partial_strings() {
    for data in [vec![0; 16], vec![255; 16], vec![0; 17], vec![1; 12]] {
        let mut doc = document(LINK);
        let info = &mut doc.document_mut().doc_info;
        info.hwpx_head_tail = None;
        info.extra_records
            .iter_mut()
            .find(|r| r.tag_id == 94)
            .unwrap()
            .data = data;
        assert!(!header(&doc).contains("forbiddenWord"));
    }
}

fn word_source(flags: &str) -> DocumentCore {
    let core = document(&format!(
        r#"<hh:compatibleDocument targetProgram="MS_WORD">
        <hh:layoutCompatibility>{flags}</hh:layoutCompatibility></hh:compatibleDocument>{LINK}"#
    ));
    DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap()
}

fn exported_flags(core: &DocumentCore) -> Vec<String> {
    let xml = header(core);
    let tree = roxmltree::Document::parse(&xml).unwrap();
    tree.descendants()
        .find(|p| p.has_tag_name("layoutCompatibility"))
        .unwrap()
        .children()
        .filter(|e| e.is_element())
        .map(|e| e.tag_name().name().to_owned())
        .collect()
}

#[test]
fn hwp_keeps_the_word_preset_while_xml_recovers_only_the_requested_flags() {
    let preset = [
        0xe3, 9, 0, 0, 0xff, 0xf8, 0xcd, 0, 0x4f, 0, 0, 0, 0xec, 7, 0, 0, 0, 0, 0, 0,
    ];
    for flags in [
        "",
        "<hh:applyTabPosBasedOnSegment/>",
        "<hh:applyTabPosBasedOnSegment></hh:applyTabPosBasedOnSegment><hh:breakTabOverLine/>",
    ] {
        let mut core = word_source(flags);
        let expected = exported_flags(&core);
        for _ in 0..2 {
            core = DocumentCore::from_bytes(&core.export_hwp_with_adapter().unwrap()).unwrap();
            assert_eq!(record(&core, 30), [2, 0, 0, 0]);
            assert_eq!(record(&core, 31), preset);
            assert_eq!(exported_flags(&core), expected);
            core = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        }
    }
}

#[test]
fn modified_or_truncated_word_settings_cannot_revive_a_previous_xml_flag() {
    let source = word_source("<hh:applyTabPosBasedOnSegment/>");
    let hwp = source.export_hwp_with_adapter().unwrap();
    for tag in [30, 31, 0] {
        let mut core = DocumentCore::from_bytes(&hwp).unwrap();
        let doc = core.document_mut();
        if tag == 0 {
            doc.extra_streams
                .iter_mut()
                .find(|(p, _)| p == "/RhwpLayoutFlags")
                .unwrap()
                .1
                .truncate(7);
        } else {
            let r = doc
                .doc_info
                .extra_records
                .iter_mut()
                .find(|r| r.tag_id == tag)
                .unwrap();
            r.data.fill(0);
        }
        let flags = exported_flags(&core);
        assert!(!flags.iter().any(|flag| flag == "applyTabPosBasedOnSegment"));
        if tag == 31 {
            assert!(flags.is_empty());
        } else {
            assert!(flags.iter().any(|flag| flag == "breakTabOverLine"));
        }
    }
}
