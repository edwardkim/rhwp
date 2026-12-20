//! 검사 유형: 고정형(한컴이 낸 글과 일치)과 관계형(훑기에는 번호가 섞이지 않음).
//! 주석 갱신 2026-12-16T19:30:00+09:00. 새 파일이라 직전 커밋은 없다.
//! 기대값은 한컴 공개 웹한글(`HwpCtrl.Version` 10.80.0.2874)의 `GetTextFile("UNICODE", "")` 와
//! `InitScan`·`GetText` 를 2026-12-16 에 불러 얻었다. 입력은 저장소의 공개 표본이며 화면 좌표와
//! 글자 모양은 검사하지 않는다.

use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn open(path: &str) -> DocumentCore {
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("{path}: {e:?}"))
}

fn text(core: &DocumentCore) -> String {
    serde_json::from_str(&core.text_file_unicode_json()).expect("문서 글 JSON")
}

#[test]
fn body_numbers_match_hancom_including_an_empty_numbered_paragraph() {
    assert_eq!(
        text(&open("samples/issue10073/numbering-5024-start-26.hwp")),
        "26. 첫 번째 항목입니다.\r\n27. 두 번째 항목입니다.\r\n28. 세 번째 항목입니다.\r\n29. "
    );
}

#[test]
fn cell_numbers_match_hancom() {
    assert_eq!(
        text(&open(
            "samples/pr4093/outline_navigation_table_cell_number.hwpx"
        )),
        "\r\n1. 개요\r\n가. 목적\r\n1. 일반 본문\r\n\r\n2. 표 셀 번호 문단\r\n\r\n3. 요구사항"
    );
}

#[test]
fn symbol_font_bullets_use_the_characters_hancom_emits() {
    for (path, line) in [
        ("samples/hwp-multi-002.hwp", "■ 공문서 유통 XML"),
        (
            "samples/hwpx/korean-public-institutions/moe-high-tech-colleges-2026.hwpx",
            "● (지원기간) ’27년~, 4년(2+2)",
        ),
        (
            "samples/task2430/1382000_domestic_violence_survey.hwp",
            "○ 조사방법: 설문조사",
        ),
    ] {
        let text = text(&open(path));
        assert!(text.split("\r\n").any(|l| l == line), "{path}: {line}");
    }
}

#[test]
fn scan_items_keep_the_paragraph_text_without_numbers() {
    for path in [
        "samples/issue10073/numbering-5024-start-26.hwp",
        "samples/pr4093/outline_navigation_table_cell_number.hwpx",
    ] {
        let core = open(path);
        let items: Value = serde_json::from_str(&core.scan_items_json()).expect("훑기 JSON");
        let items = items.as_array().expect("훑기 목록");
        assert!(
            items.iter().all(|i| i["kind"] != 3),
            "{path}: 번호 조각이 훑기에 나왔다"
        );
        let body = &core.document().sections[0].paragraphs;
        let last = format!("{}\r\n", body.last().expect("문단").text);
        assert_eq!(items.last().expect("항목")["text"], last, "{path}");
        let entries = items.iter().filter(|i| i["state"] == 4).count();
        let tables = body
            .iter()
            .flat_map(|p| &p.controls)
            .filter(|c| matches!(c, rhwp::model::control::Control::Table(_)))
            .count();
        assert_eq!(entries, tables, "{path}: 개체 진입 상태");
    }
}
