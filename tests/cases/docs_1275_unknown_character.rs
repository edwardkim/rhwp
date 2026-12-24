//! 관계형. 문서 #1275의 HWPX unknownch(짝 없는 서로게이트)의 코드 단위와 문단 안 위치를 검사한다.
//! 주석 갱신 2026-12-24T20:37:34+09:00.
//! 원본 XML에는 unknownchar 56194(0xDB82)가 3079289에 1개, 3079287에 2개 있다.
//! 한글 2020 인쇄본(pdf/docs1275)은 세 자리 모두 네모(□)를 그린다. 화면 좌표는 고정하지 않는다.

use rhwp::parser::hwpx::{parse_hwpx, section::parse_hwpx_section};
use rhwp::serializer::hwpx::serialize_hwpx;
use rhwp::DocumentCore;
use std::io::Read;

fn section(items: &str) -> rhwp::model::document::Document {
    let xml = format!(
        r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
      <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">
        {items}<hp:t/></hp:run></hp:p></hs:sec>"#
    );
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let mut doc = blank.document().clone();
    doc.sections = vec![parse_hwpx_section(&xml).unwrap()];
    doc.provenance.format = rhwp::model::provenance::SourceFormat::Hwpx;
    doc
}

const HIGH: &str = r#"<hp:unknownch unknownchar="56194"/>"#;
const LOW: &str = r#"<hp:unknownch unknownchar="57343"></hp:unknownch>"#;

fn units(bytes: &[u8]) -> Vec<u16> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    roxmltree::Document::parse(&xml)
        .unwrap()
        .descendants()
        .filter(|e| e.has_tag_name("unknownch"))
        .map(|e| e.attribute("unknownchar").unwrap().parse::<u16>().unwrap())
        .collect()
}

#[test]
fn unknown_characters_follow_supplementary_letters_and_literal_squares() {
    let mut doc = section(&format!(r#"<hp:t>가□󰠲{HIGH}□</hp:t><hp:t>{LOW}나</hp:t>"#));
    for _ in 0..2 {
        let p = &doc.sections[0].paragraphs[0];
        assert_eq!(p.text, "가□\u{f0832}□□□나");
        assert_eq!(p.unpaired_surrogates, [(3, 0xdb82), (5, 0xdfff)]);
        assert_eq!(
            p.char_offsets
                .iter()
                .map(|off| *off - p.char_offsets[0])
                .collect::<Vec<_>>(),
            [0, 1, 2, 4, 5, 6, 7]
        );
        let bytes = serialize_hwpx(&doc).unwrap();
        assert_eq!(units(&bytes), [0xdb82, 0xdfff]);
        doc = parse_hwpx(&bytes).unwrap();
    }
}

#[test]
fn edits_split_and_merge_preserve_only_the_surviving_code_units() {
    let mut doc = section(&format!(r#"<hp:t>가{HIGH}나{LOW}다□</hp:t>"#));
    let p = &mut doc.sections[0].paragraphs[0];
    p.insert_text_at(0, "👀");
    assert_eq!(p.unpaired_surrogates, [(2, 0xdb82), (4, 0xdfff)]);
    let mut right = p.split_at(3);
    assert_eq!(p.unpaired_surrogates, [(2, 0xdb82)]);
    assert_eq!(right.unpaired_surrogates, [(1, 0xdfff)]);
    right.insert_text_at(0, "라");
    p.merge_from(&right);
    assert_eq!(p.unpaired_surrogates, [(2, 0xdb82), (5, 0xdfff)]);
    p.delete_text_at(2, 1);
    assert_eq!(p.unpaired_surrogates, [(4, 0xdfff)]);
    let bytes = serialize_hwpx(&doc).unwrap();
    assert_eq!(units(&bytes), [0xdfff]);
    let saved = parse_hwpx(&bytes).unwrap();
    assert_eq!(saved.sections[0].paragraphs[0].text, "👀가라나□다□");
}
#[test]
fn other_inline_elements_and_character_runs_do_not_shift_unknown_units() {
    let mut doc = section(&format!(
        r##"<hp:t>글<hp:markpenBegin color="#FFCC00"/>{HIGH}<hp:markpenEnd/>□</hp:t>
      </hp:run><hp:run charPrIDRef="1"><hp:t>끝<hp:nbSpace/>{HIGH}</hp:t>"##
    ));
    for _ in 0..2 {
        let p = &doc.sections[0].paragraphs[0];
        assert_eq!(p.text, "글□□끝\u{00a0}□");
        assert_eq!(p.unpaired_surrogates, [(1, 0xdb82), (5, 0xdb82)]);
        let bytes = serialize_hwpx(&doc).unwrap();
        assert_eq!(units(&bytes), [0xdb82, 0xdb82]);
        doc = parse_hwpx(&bytes).unwrap();
    }
}
#[test]
fn hwp5_conversion_and_ordinary_squares_stay_literal() {
    let mut doc = section(r#"<hp:t>□글□</hp:t>"#);
    assert!(units(&serialize_hwpx(&doc).unwrap()).is_empty());
    doc.provenance.format = rhwp::model::provenance::SourceFormat::Hwp5;
    doc.sections[0].paragraphs[0]
        .unpaired_surrogates
        .push((2, 0xdb80));
    let bytes = serialize_hwpx(&doc).unwrap();
    assert!(units(&bytes).is_empty());
    assert_eq!(
        parse_hwpx(&bytes).unwrap().sections[0].paragraphs[0].text,
        "□글□"
    );
}

#[test]
fn original_unknown_characters_survive_two_saves() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/docs1275");
    for (name, count) in [("3079289.hwpx", 1), ("3079287.hwpx", 2)] {
        let bytes = std::fs::read(root.join(name)).unwrap();
        assert_eq!(units(&bytes), vec![0xdb82; count], "{name}");
        let mut doc = parse_hwpx(&bytes).unwrap();
        for pass in 1..=2 {
            // 반복 기호 뒤에 한글이 그리는 네모가 문단의 마지막 글자로 남는다.
            let ends = doc.sections[0]
                .paragraphs
                .iter()
                .filter(|p| !p.unpaired_surrogates.is_empty() && p.text.ends_with('□'))
                .count();
            assert_eq!(ends, count, "{name} {pass}");
            let saved = serialize_hwpx(&doc).unwrap();
            assert_eq!(units(&saved), vec![0xdb82; count], "{name} {pass}");
            doc = parse_hwpx(&saved).unwrap();
        }
    }
}
