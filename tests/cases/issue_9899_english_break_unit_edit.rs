//! #9899: HWPX에서 온 문단 모양의 영문 줄나눔 단위(`englishBreakUnit`)를 바꾸면
//! HWP·HWPX 저장본에도 바뀐 값이 들어간다.
//!
//! HWPX 파서는 `breakLatinWord`를 원문 문자열로 보존하고, 두 저장기는 그 문자열을
//! attr1 bits 5-6보다 앞세운다. 편집이 그 문자열을 함께 바꿔야 저장본에 남는다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};

use rhwp::document_core::DocumentCore;

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "Latin words").unwrap();
    core
}

/// HWPX로 한 번 저장했다 연 문서. 문단 모양마다 `breakLatinWord` 원문이 있다.
fn hwpx_origin() -> DocumentCore {
    DocumentCore::from_bytes(&blank().export_hwpx_native().unwrap()).unwrap()
}

fn english_break_unit(core: &DocumentCore) -> serde_json::Value {
    let props: serde_json::Value =
        serde_json::from_str(&core.get_para_properties_at_native(0, 0).unwrap()).unwrap();
    props["englishBreakUnit"].clone()
}

fn hwpx_header(core: &DocumentCore) -> String {
    let bytes = core.export_hwpx_native().unwrap();
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("Contents/header.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

fn set_hyphenation(core: &mut DocumentCore) {
    let result = core
        .apply_para_format_native(0, 0, r#"{"englishBreakUnit":1}"#)
        .unwrap();
    assert!(result.contains("\"ok\":true"), "{result}");
    assert_eq!(english_break_unit(core), 1);
}

#[test]
fn an_edit_on_a_hwpx_origin_paragraph_reaches_the_hwp_file() {
    let mut core = hwpx_origin();
    set_hyphenation(&mut core);
    let reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    assert_eq!(english_break_unit(&reopened), 1);
}

#[test]
fn an_edit_on_a_hwpx_origin_paragraph_reaches_the_hwpx_file() {
    let mut core = hwpx_origin();
    assert!(!hwpx_header(&core).contains(r#"breakLatinWord="HYPHENATION""#));
    for (unit, token) in [(1, "HYPHENATION"), (2, "BREAK_WORD"), (0, "KEEP_WORD")] {
        let edit = serde_json::json!({"englishBreakUnit": unit}).to_string();
        let result = core.apply_para_format_native(0, 0, &edit).unwrap();
        assert!(result.contains("\"ok\":true"), "{result}");
        for _ in 0..2 {
            assert!(hwpx_header(&core).contains(&format!(r#"breakLatinWord="{token}""#)));
            core = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
            assert_eq!(english_break_unit(&core), unit);
        }
    }
}

#[test]
fn an_edit_on_a_hwp_origin_paragraph_is_unchanged() {
    let mut core = blank();
    set_hyphenation(&mut core);
    let reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    assert_eq!(english_break_unit(&reopened), 1);
    assert!(hwpx_header(&core).contains(r#"breakLatinWord="HYPHENATION""#));
}
