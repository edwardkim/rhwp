//! 검사 유형: 고정형(한컴이 낸 글·훑기 항목과 일치).
//! 주석 갱신 2026-12-16T23:30:00+09:00. 새 파일이라 직전 커밋은 없다.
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

fn text(path: &str) -> String {
    serde_json::from_str(&open(path).text_file_unicode_json()).expect("문서 글 JSON")
}

fn scan(path: &str) -> Vec<(u64, String)> {
    let items: Value = serde_json::from_str(&open(path).scan_items_json()).expect("훑기 JSON");
    items
        .as_array()
        .expect("훑기 목록")
        .iter()
        .map(|i| {
            (
                i["state"].as_u64().expect("상태"),
                i["text"].as_str().expect("글").to_string(),
            )
        })
        .collect()
}

fn items(expected: &[(u64, &str)]) -> Vec<(u64, String)> {
    expected
        .iter()
        .map(|(state, text)| (*state, text.to_string()))
        .collect()
}

#[test]
fn footnotes_and_endnotes_follow_their_mark() {
    for (path, line, rest) in [
        (
            "samples/footnote-01.hwp",
            "❍ 플라스틱 액체1)1) 플라스틱 액체란",
            "와 같은 원료를 사출해 3차원 모양의 고체 물질을 자유롭게 찍어내는 기술",
        ),
        (
            "samples/footnote-01.hwp",
            "기술발전에 따른 예상되는 사회적 변화3)3) 표안의 각주",
            "와 문제점",
        ),
        (
            "samples/endnote-01.hwp",
            "❍ 플라스틱 액체1)1) 플라스틱 액체라는 것은",
            "와 같은 원료를 사출해 3차원 모양의 고체 물질을 자유롭게 찍어내는 기술",
        ),
        // 여러 문단으로 된 각주는 문단마다 줄이 된다.
        (
            "samples/통합재정통계(2014.8월).hwp",
            " 경상수입1)1) 경상수입 ",
            "  ․조세수입 : 사회보장기여금 포함",
        ),
        // 번호 대신 사용자 기호를 쓴 각주.
        (
            "samples/issue6044/156513948.hwpx",
            "    - (증가** 표시는 전년동기대비 증감을 의미함",
            ") 제조업(+46천명), 숙박 및 음식점업(+35천명), 건설업(+34천명), 도매 및 소매업(+26천명) 등임",
        ),
    ] {
        let text = text(path);
        let lines: Vec<&str> = text.split("\r\n").collect();
        let at = lines
            .iter()
            .position(|l| *l == line)
            .unwrap_or_else(|| panic!("{path}: {line}"));
        assert_eq!(lines[at + 1], rest, "{path}");
    }
}

#[test]
fn a_document_with_an_endnote_matches_hancom() {
    let text = text("samples/issue7593/repro-equation-issue7593.hwpx");
    assert_eq!(text.split("\r\n").nth(2), Some("1.1. ③"));
    assert_eq!(text.split("\r\n").count(), 24);
}

#[test]
fn picture_and_shape_captions_match_hancom() {
    for (path, expected) in [
        (
            "samples/issue7797/figure-stored-top-caption.hwpx",
            "\r\n\r\nLeftControl\r\n\r\nChart title\r\n\r\n\r\nSource note\r\n\r\nAfterFigureTable",
        ),
        ("samples/draw-group.hwp", "\r\n그림  레코드 구조\r\n"),
        ("samples/issue9981/shape-caption.hwpx", "\r\n그림 \r\n"),
    ] {
        assert_eq!(text(path), expected, "{path}");
    }
}

#[test]
fn table_captions_stay_out_as_in_hancom() {
    let path = "samples/issue9060/m2-full-t2tall-para-offset-next-page.hwp";
    let core = open(path);
    let captioned = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .any(|c| matches!(c, rhwp::model::control::Control::Table(t) if t.caption.is_some()));
    assert!(captioned, "{path}: 표 캡션이 있는 표본이어야 한다");
    assert!(!text(path).contains("캡션"), "{path}");
}

#[test]
fn numbers_outside_notes_keep_only_the_note_kind() {
    // 주석 밖에 저장된 미주 번호는 장식 글자와 함께 나오고, 쪽 번호는 나오지 않는다.
    assert_eq!(
        text("samples/eq-002.hwp").split("\r\n").next(),
        Some("문11） ②")
    );
    assert_eq!(
        text("samples/issue9982/page-number-equation-input.hwpx"),
        "앞뒤"
    );
}

#[test]
fn scan_items_enter_notes_and_captions_without_numbers() {
    assert_eq!(
        scan("samples/semanticist21-20261123/textbox-notes.hwp"),
        items(&[
            (2, ""),
            (2, ""),
            (2, "본문"),
            (4, ""),
            (2, " \r\n"),
            (5, " 시\r\n"),
            (3, ""),
            (4, "상자"),
            (5, ""),
            (2, " 상자미주\r\n"),
            (5, " 문장\r\n"),
            (5, "작\r\n"),
        ])
    );
    assert_eq!(
        scan("samples/issue7797/figure-stored-top-caption.hwpx"),
        items(&[
            (2, ""),
            (2, ""),
            (2, "\r\n"),
            (3, ""),
            (4, "LeftControl\r\n"),
            (2, ""),
            (5, "Chart title\r\n"),
            (5, "\r\n"),
            (3, "\r\n"),
            (3, "Source note\r\n"),
            (5, "\r\n"),
            (3, "AfterFigureTable\r\n"),
        ])
    );
    assert_eq!(
        scan("samples/issue9981/shape-caption.hwpx"),
        items(&[
            (2, ""),
            (2, ""),
            (2, ""),
            (4, "그림 "),
            (2, "\r\n"),
            (5, "\r\n"),
        ])
    );
}
