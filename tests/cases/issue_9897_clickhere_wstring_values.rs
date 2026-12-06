//! 관계형: 누름틀 command 의 안내문·메모를 넣은 그대로 읽는지, HWP·HWPX 저장 뒤에도 같은지 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9897] `Field::extract_wstring_value` 는 `wstring:{n}:` 의 길이 `n` 을 쓰지 않고, 명령
//! 어디서든 처음 나온 키를 찾은 뒤 다음 키워드에서 자르고 앞뒤 공백을 다듬었다. 그래서
//! 값 안에 ` HelpState:` 같은 글이 있거나 앞뒤 공백이 있으면 다르게 읽혔다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::{Control, Field};

/// (안내문, 메모)
const CASES: [(&str, &str); 5] = [
    ("x HelpState:wstring:1:y", "M"),
    ("G", "x Direction:wstring:1:y"),
    ("G", "x HelpState:wstring:1:y"),
    ("G", "x Name:wstring:1:z"),
    ("  가 ", "  가 "),
];

fn with_field(guide: &str, memo: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core.insert_text_native(0, 0, 0, "앞뒤").expect("글 넣기");
    core.insert_click_here_field_at(0, 0, 1, guide, memo, "", true)
        .expect("누름틀 넣기");
    core
}

fn field(core: &DocumentCore) -> Field {
    core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Field(field) => Some(field.clone()),
            _ => None,
        })
        .expect("누름틀")
}

/// (안내문, 메모) — 빈 값은 지금처럼 `None`
fn read(core: &DocumentCore) -> (Option<String>, Option<String>) {
    let field = field(core);
    (
        field.guide_text().map(str::to_string),
        field.memo_text().map(str::to_string),
    )
}

fn expected(guide: &str, memo: &str) -> (Option<String>, Option<String>) {
    (Some(guide.to_string()), Some(memo.to_string()))
}

#[test]
fn guide_and_memo_read_back_as_inserted() {
    for (guide, memo) in CASES {
        assert_eq!(
            read(&with_field(guide, memo)),
            expected(guide, memo),
            "{guide:?} {memo:?}"
        );
    }
}

#[test]
fn guide_and_memo_survive_hwp_and_hwpx_saves() {
    for (guide, memo) in CASES {
        let core = with_field(guide, memo);
        let hwp = DocumentCore::from_bytes(&core.export_hwp_native().expect("HWP 저장"))
            .expect("HWP 다시 열기");
        assert_eq!(read(&hwp), expected(guide, memo), "HWP {guide:?} {memo:?}");
        let hwpx = DocumentCore::from_bytes(&core.export_hwpx_native().expect("HWPX 저장"))
            .expect("HWPX 다시 열기");
        assert_eq!(
            read(&hwpx),
            expected(guide, memo),
            "HWPX {guide:?} {memo:?}"
        );
    }
}

#[test]
fn hancom_command_reads_as_before() {
    // 한컴 정답지 꼴(값 뒤 공백 두 개, 빈 메모)과 길이가 맞지 않는 명령은 지금처럼 읽는다.
    let mut field = field(&with_field("G", "M"));
    field.command =
        "Clickhere:set:48:Direction:wstring:6:여기에 입력 HelpState:wstring:0:  ".to_string();
    assert_eq!(field.guide_text(), Some("여기에 입력"));
    assert_eq!(field.memo_text(), None);
    field.command =
        "Clickhere:set:40:Direction:wstring:9:여기에 입력 HelpState:wstring:0:  ".to_string();
    assert_eq!(
        field.guide_text(),
        Some("여기에 입력"),
        "길이가 틀린 명령은 키워드로 자른다"
    );
}
