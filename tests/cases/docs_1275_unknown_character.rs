//! 관계형. 문서 #1275의 HWPX unknownch(짝 없는 서로게이트)의 코드 단위와 문단 안 위치를 검사한다.
//! 주석 갱신 2026-12-24T23:05:05+09:00.
//! 원본 XML에는 unknownchar 56194(0xDB82)가 3079289에 1개, 3079287에 2개 있다.
//! 한글 2020 인쇄본(pdf/docs1275)은 세 자리 모두 네모(□)를 그린다. 화면 좌표는 고정하지 않는다.
//! 측정 2026-12-24, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 3079289: 전체 1쪽, 1쪽 Native 100.00 / fresh WASM 100.00, 전쪽 최저 100.00 / 100.00.
//! 3079287: 전체 2쪽, 1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 전쪽 최저 100.00 / 100.00.
//! 증거: mydocs/pr/assets/issue_1275_unknown_character/

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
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

/// 표 칸 안 문단 가운데 unknownch 하나로 끝나는 문단 수. 칸 밖에서 나오면 실패한다.
fn closing_squares(paragraphs: &[Paragraph], in_cell: bool) -> usize {
    let mut count = 0;
    for p in paragraphs {
        if !p.unpaired_surrogates.is_empty() {
            let last = p.text.chars().count() - 1;
            assert!(in_cell, "{:?}", p.text);
            assert!(p.text.ends_with('□'), "{:?}", p.text);
            assert_eq!(p.unpaired_surrogates, [(last, 0xdb82)]);
            count += 1;
        }
        for control in &p.controls {
            if let Control::Table(table) = control {
                for cell in &table.cells {
                    count += closing_squares(&cell.paragraphs, true);
                }
            }
        }
    }
    count
}

#[test]
fn original_unknown_characters_survive_two_saves() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/docs1275");
    for (name, count) in [("3079289.hwpx", 1), ("3079287.hwpx", 2)] {
        let bytes = std::fs::read(root.join(name)).unwrap();
        assert_eq!(units(&bytes), vec![0xdb82; count], "{name}");
        let mut doc = parse_hwpx(&bytes).unwrap();
        for pass in 1..=2 {
            // 원본의 세 글자는 모두 표 칸 안에서 반복 기호 뒤 문단 마지막 글자다.
            let ends = closing_squares(&doc.sections[0].paragraphs, false);
            assert_eq!(ends, count, "{name} {pass}");
            let saved = serialize_hwpx(&doc).unwrap();
            assert_eq!(units(&saved), vec![0xdb82; count], "{name} {pass}");
            doc = parse_hwpx(&saved).unwrap();
        }
    }
}
