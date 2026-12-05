//! #9906: 하이퍼링크와 메모처럼 서로 엇갈린 필드 범위가 HWP·HWPX 저장 뒤에도 같다.
//!
//! 두 파서는 필드 끝을 가장 최근에 열린 필드와 짝지었다. 엇갈린 범위는 저장 뒤 서로의
//! 끝을 가져가 중첩 범위로 읽혔다. 끝 표식이 가리키는 필드(HWP5 끝 표식의 종류, HWPX
//! `beginIDRef`)와 짝지어야 한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::{Control, FieldType};

const LINK: (usize, usize) = (1, 3);

/// "가나다라마바"에 링크 1..3과 메모 `memo`를 건 문서.
fn with_link_and_memo(memo: (usize, usize)) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "가나다라마바").unwrap();
    core.insert_hyperlink_native(
        &HyperlinkTarget::body(0, 0),
        LINK.0,
        LINK.1,
        "https://a.example",
    )
    .unwrap();
    core.insert_memo_at(0, 0, memo.0, memo.1, "작성자", "m")
        .unwrap();
    core
}

/// (링크 범위, 메모 범위)
fn spans(core: &DocumentCore) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    let para = &core.document().sections[0].paragraphs[0];
    let (mut links, mut memos) = (Vec::new(), Vec::new());
    for range in &para.field_ranges {
        let Some(Control::Field(field)) = para.controls.get(range.control_idx) else {
            continue;
        };
        let span = (range.start_char_idx, range.end_char_idx);
        match field.field_type {
            FieldType::Hyperlink => links.push(span),
            FieldType::Memo => memos.push(span),
            _ => {}
        }
    }
    (links, memos)
}

fn reopened(core: &DocumentCore) -> [(&'static str, DocumentCore); 2] {
    [
        (
            "HWP",
            DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap(),
        ),
        (
            "HWPX",
            DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap(),
        ),
    ]
}

fn check(memo: (usize, usize)) {
    let core = with_link_and_memo(memo);
    let expected = (vec![LINK], vec![memo]);
    assert_eq!(spans(&core), expected, "편집 직후 {memo:?}");
    for (format, reopened) in reopened(&core) {
        assert_eq!(spans(&reopened), expected, "{format} {memo:?}");
    }
}

#[test]
fn a_memo_crossing_the_end_of_a_link_keeps_its_range() {
    check((2, 4));
}

#[test]
fn a_memo_crossing_the_start_of_a_link_keeps_its_range() {
    check((0, 2));
}

#[test]
fn nested_ranges_are_unchanged() {
    check((0, 4));
    check((1, 2));
}
