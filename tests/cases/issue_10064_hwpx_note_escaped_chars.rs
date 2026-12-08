//! 관계형 검사는 각주·미주 장식 문자를 편집하고 두 차례 저장·재개봉한 값과 비교한다.
//! 고정형 검사는 구역 XML의 장식 속성값을 검사한다.
//! 주석 갱신 2026-12-08T10:42:19+09:00 (Asia/Seoul).
//! OWPML ParaList의 autoNumFormat 속성 prefixChar·suffixChar·userChar는 xs:string이다.
//! table-cell-notes.hwpx로 확인한 기준판 65f4039b15는 따옴표·부등호를 올바르게 저장한 뒤
//! HWPX에서 '&'로 읽는다. HWP5의 두 저장 경로에서는 해당 글자를 보존한다.

use rhwp::model::footnote::FootnoteShape;
use rhwp::parser::hwpx::section::parse_hwpx_section;
use rhwp::wasm_api::HwpDocument;
use serde_json::json;

const NOTES: &[u8] = include_bytes!("../../samples/semanticist21-20261123/table-cell-notes.hwpx");

fn decorations(shape: &FootnoteShape) -> [char; 3] {
    [shape.prefix_char, shape.suffix_char, shape.user_char]
}

fn check_round_trips(export: impl Fn(&HwpDocument) -> Vec<u8>) {
    for symbol in ['"', '\'', '<', '>', '&', '★', ')'] {
        let mut doc = HwpDocument::from_bytes(NOTES).unwrap();
        let shape = json!({
            "numberFormat": "userChar",
            "prefixChar": symbol,
            "suffixChar": symbol,
            "userChar": symbol
        });
        doc.apply_footnote_shape_native(0, &shape.to_string())
            .unwrap();
        doc.apply_endnote_shape_native(0, &shape.to_string())
            .unwrap();
        for pass in 1..=2 {
            doc = HwpDocument::from_bytes(&export(&doc)).unwrap();
            let section = &doc.document().sections[0].section_def;
            assert_eq!(
                decorations(&section.footnote_shape),
                [symbol; 3],
                "각주 {symbol:?} {pass}회"
            );
            assert_eq!(
                decorations(&section.endnote_shape),
                [symbol; 3],
                "미주 {symbol:?} {pass}회"
            );
        }
    }
}

#[test]
fn hwpx_preserves_note_decorations() {
    check_round_trips(|doc| doc.export_hwpx().unwrap());
}

#[test]
fn hwp_adapter_preserves_note_decorations() {
    check_round_trips(|doc| doc.export_hwp().unwrap());
}

#[test]
fn native_hwp_preserves_note_decorations() {
    check_round_trips(|doc| doc.export_hwp_native().unwrap());
}

#[test]
fn note_attributes_decode_once_then_take_the_first_character() {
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
        let format = format!(
            "<hp:autoNumFormat{}{}{}/>",
            attribute("prefixChar"),
            attribute("suffixChar"),
            attribute("userChar")
        );
        let section = format!(
            concat!(
                "<hs:sec><hp:p><hp:run><hp:secPr>",
                "<hp:footNotePr>{0}</hp:footNotePr><hp:endNotePr>{0}</hp:endNotePr>",
                "</hp:secPr></hp:run></hp:p></hs:sec>"
            ),
            format
        );
        let shape = parse_hwpx_section(&section).unwrap().section_def;
        assert_eq!(
            decorations(&shape.footnote_shape),
            [expected; 3],
            "각주 {source:?}"
        );
        assert_eq!(
            decorations(&shape.endnote_shape),
            [expected; 3],
            "미주 {source:?}"
        );
    }
}
