//! 관계형 검사는 글머리표 문자 왕복, 목록 JSON 구조, 두 표기의 SVG 일치를 검사한다.
//! 고정형 검사는 XML 속성값, 목록 JSON의 문자·코드값, SVG 글머리표 글자를 검사한다.
//! 주석 갱신 2026-12-08T10:42:19+09:00 (Asia/Seoul).
//! OWPML Header의 bullet/@char·@checkedChar는 xs:string이다. #9564의 저장소 표본에서
//! 기준판 65f4039b15는 char="&quot;"를 '&'로 읽고 char="&amp;"로 저장한다.
//! 검사한 저장소 원본의 Native SVG는 같다. 독립 검수의 숫자 참조 표본 첫 쪽은
//! 기준판의 '&' 네 개가 수정판에서 '❍' 네 개로 바뀐다. 수정판 SVG는 직접 표기와 같다.

use std::io::{Cursor, Read, Write};

use rhwp::parser::hwpx::header::parse_hwpx_header;
use rhwp::wasm_api::HwpDocument;
use serde_json::json;

const SAMPLE: &[u8] = include_bytes!("../../samples/cellzone-merged-end-fill.hwpx");
const HEADER_XML: &str = "Contents/header.xml";

fn check_bullet_round_trips(export: impl Fn(&HwpDocument) -> Vec<u8>) {
    for symbol in ['"', '\'', '<', '>', '&', '★', ')'] {
        let mut doc = HwpDocument::from_bytes(SAMPLE).unwrap();
        let id = doc
            .create_bullet_native(&json!({"char": symbol}).to_string(), None)
            .unwrap();
        for pass in 1..=2 {
            doc = HwpDocument::from_bytes(&export(&doc)).unwrap();
            let bullet = &doc.document().doc_info.bullets[usize::from(id) - 1];
            assert_eq!(bullet.bullet_char, symbol, "char {symbol:?} {pass}회");
        }
    }
}

#[test]
fn hwpx_preserves_bullet_characters() {
    check_bullet_round_trips(|doc| doc.export_hwpx().unwrap());
}

#[test]
fn hwp_adapter_preserves_bullet_characters() {
    check_bullet_round_trips(|doc| doc.export_hwp().unwrap());
}

#[test]
fn native_hwp_preserves_bullet_characters() {
    check_bullet_round_trips(|doc| doc.export_hwp_native().unwrap());
}

fn check_checked_char_round_trips(export: impl Fn(&HwpDocument) -> Vec<u8>) {
    for symbol in ['"', '\'', '<', '>', '&'] {
        let mut doc = HwpDocument::from_bytes(SAMPLE).unwrap();
        let id = doc.create_bullet_native(r#"{"char":"●"}"#, None).unwrap();
        let index = usize::from(id) - 1;
        // 글머리표 생성 API는 char를 받고, checkedChar는 공개 문서 모델에서 설정한다.
        doc.document_mut().doc_info.bullets[index].check_bullet_char = symbol;

        for pass in 1..=2 {
            doc = HwpDocument::from_bytes(&export(&doc)).unwrap();
            let bullet = &doc.document().doc_info.bullets[index];
            assert_eq!(bullet.bullet_char, '●');
            assert_eq!(
                bullet.check_bullet_char, symbol,
                "checkedChar {symbol:?} {pass}회"
            );
        }
    }
}

#[test]
fn hwpx_preserves_checked_bullet_characters() {
    check_checked_char_round_trips(|doc| doc.export_hwpx().unwrap());
}

#[test]
fn hwp_adapter_preserves_checked_bullet_characters() {
    check_checked_char_round_trips(|doc| doc.export_hwp().unwrap());
}

#[test]
fn native_hwp_preserves_checked_bullet_characters() {
    check_checked_char_round_trips(|doc| doc.export_hwp_native().unwrap());
}

#[test]
fn bullet_attributes_decode_once_then_take_the_first_character() {
    for (source, expected) in [
        (None, '\0'),
        (Some(""), '\0'),
        (Some("가나"), '가'),
        (Some("&#60;"), '<'),
        (Some("&#x3E;"), '>'),
        (Some("&amp;lt;"), '&'),
        (Some("&unknown;"), '&'),
    ] {
        let attribute = |name| source.map_or(String::new(), |s| format!(" {name}=\"{s}\""));
        let header = format!(
            concat!(
                "<hh:head><hh:refList><hh:bullets>",
                "<hh:bullet{}{}></hh:bullet>",
                "</hh:bullets></hh:refList></hh:head>"
            ),
            attribute("char"),
            attribute("checkedChar")
        );
        let (info, _) = parse_hwpx_header(&header).unwrap();
        assert_eq!(info.bullets[0].bullet_char, expected, "char {source:?}");
        assert_eq!(info.bullets[0].check_bullet_char, expected, "{source:?}");
    }
}

fn check_bullet_list_json(symbol: char) {
    let mut doc = HwpDocument::from_bytes(SAMPLE).unwrap();
    let normal = doc.create_bullet_native(r#"{"char":"❏"}"#, None).unwrap();
    let escaped = doc
        .create_bullet_native(&json!({"char": symbol}).to_string(), None)
        .unwrap();
    let reopened = HwpDocument::from_bytes(&doc.export_hwpx().unwrap()).unwrap();

    for doc in [&doc, &reopened] {
        let list = doc.get_bullet_list();
        let bullets: Vec<serde_json::Value> = serde_json::from_str(&list)
            .unwrap_or_else(|error| panic!("글머리표 {symbol:?} 목록 JSON: {error}: {list}"));
        assert_eq!(
            bullets[usize::from(normal) - 1],
            json!({"id": normal, "char": "❏", "rawCode": u32::from('❏')})
        );
        assert_eq!(
            bullets[usize::from(escaped) - 1],
            json!({"id": escaped, "char": symbol, "rawCode": u32::from(symbol)})
        );
    }
}

#[test]
fn bullet_list_json_preserves_double_quote() {
    check_bullet_list_json('"');
}

#[test]
fn bullet_list_json_preserves_backslash() {
    check_bullet_list_json('\\');
}

fn replace_header(bytes: &[u8], old: &str, new: &str) -> Vec<u8> {
    let mut source = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        if entry.name().unwrap() == HEADER_XML {
            let mut xml = String::new();
            entry.read_to_string(&mut xml).unwrap();
            assert_eq!(xml.matches(old).count(), 1);
            output
                .start_file(HEADER_XML, zip::write::SimpleFileOptions::default())
                .unwrap();
            output.write_all(xml.replace(old, new).as_bytes()).unwrap();
        } else {
            output.raw_copy_file(entry).unwrap();
        }
    }
    output.finish().unwrap().into_inner()
}

#[test]
fn issue_9564_reexports_the_quoted_bullet_attribute() {
    let input = replace_header(
        SAMPLE,
        r#"<hh:bullet id="1" char="•""#,
        r#"<hh:bullet id="1" char="&quot;""#,
    );
    let doc = HwpDocument::from_bytes(&input).unwrap();
    let decoded = doc.document().doc_info.bullets[0].bullet_char;
    let saved = doc.export_hwpx().unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(saved)).unwrap();
    let mut header = String::new();
    archive
        .by_name(HEADER_XML)
        .unwrap()
        .read_to_string(&mut header)
        .unwrap();
    let saved_bullet = header
        .split("<hh:bullet ")
        .nth(1)
        .unwrap()
        .split('>')
        .next()
        .unwrap();
    assert_eq!(
        (decoded, saved_bullet.contains(r#"id="1" char="&quot;""#)),
        ('"', true),
        "저장한 첫 글머리표 {saved_bullet}"
    );
}

#[test]
fn numeric_bullet_reference_renders_like_the_literal() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "본문").unwrap();
    let id = doc.create_bullet_native(r#"{"char":"❍"}"#, None).unwrap();
    doc.apply_para_format_native(
        0,
        0,
        &json!({"headType": "Bullet", "numberingId": id, "paraLevel": 0}).to_string(),
    )
    .unwrap();
    let literal = doc.export_hwpx().unwrap();
    let numeric = replace_header(&literal, r#"char="❍""#, r#"char="&#x274D;""#);

    let render = |bytes: &[u8]| {
        HwpDocument::from_bytes(bytes)
            .unwrap()
            .render_page_svg_native(0)
            .unwrap()
    };
    let expected = render(&literal);
    assert!(expected.contains(">❍</text>"));
    let actual = render(&numeric);
    assert!(
        actual.contains(">❍</text>"),
        "숫자 문자 참조로 표기한 글머리표는 ❍로 그려야 한다"
    );
    assert_eq!(actual, expected);
}
