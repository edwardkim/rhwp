//! [#9623] 메모·답글이 든 글을 지운 뒤 새 메모를 달면, 같은 필드 id 를 다시 받은 새 메모가 지난 메모의
//! 답글 관계를 물려받던 문제.
//!
//! 답글 관계(`memo_parents`)는 메모 필드의 필드 id 로 적힌다. 메모 지우기는 제 관계를 정리하지만, 글 지우기로
//! 메모 필드가 사라지면 관계가 모델에 남는다. 새 메모의 id 는 모든 필드 id 의 가장 큰 값 + 1 이라 사라진 id 를
//! 다시 받을 수 있고, 두 id 가 모두 다시 살아나면 저장의 `live_links` 도 거르지 못해 파일에 남았다.
//! 고침은 메모를 넣은 뒤 그 필드 id 가 든 관계를 지운다(메모 번호가 아니라 필드 id 로 견준다).
//! 모델의 메모 목록·관계와 저장 뒤 다시 연 문서를 보며, 화면 좌표는 보지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::memo_extended::live_links;
use serde_json::Value;

fn memo(text: &str) -> String {
    format!(r#"{{"author":"검사","text":"{text}"}}"#)
}

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core
}

/// 넣기 결과의 (필드 id, 메모 번호)
fn ids(result: &str) -> (u32, u32) {
    let value: Value = serde_json::from_str(result).unwrap();
    (
        value["id"].as_u64().unwrap() as u32,
        value["index"].as_u64().unwrap() as u32,
    )
}

/// (id, 부모 id)를 id 차례로
fn parents(core: &DocumentCore) -> Vec<(u64, Option<u64>)> {
    let list: Value = serde_json::from_str(&core.get_memo_list_json()).unwrap();
    let mut out: Vec<_> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|memo| (memo["id"].as_u64().unwrap(), memo["parentId"].as_u64()))
        .collect();
    out.sort();
    out
}

/// 문단 넷(0 "첫째 문단 글", 1 "부모 메모 문단", 2 "답글 달 문단", 3 "넷째 문단 글")에 메모 1(문단 1),
/// 메모 2(문단 2)와 그 답글 3 을 단 뒤 문단 2 의 글을 지운 문서. 모델에는 (3, 2) 가 남는다.
fn doc_with_stale_reply_link() -> DocumentCore {
    let mut core = blank();
    for (para, text) in [
        "첫째 문단 글",
        "부모 메모 문단",
        "답글 달 문단",
        "넷째 문단 글",
    ]
    .iter()
    .enumerate()
    {
        if para > 0 {
            let end = core.document().sections[0].paragraphs[para - 1]
                .text
                .chars()
                .count();
            core.split_paragraph_native(0, para - 1, end, None).unwrap();
        }
        core.insert_text_native(0, para, 0, text).unwrap();
    }
    core.insert_memo_json_native(0, 1, 0, 2, &memo("부모"))
        .unwrap();
    let (other, _) = ids(&core
        .insert_memo_json_native(0, 2, 0, 2, &memo("다른"))
        .unwrap());
    core.insert_memo_reply_json_native(other, &memo("답글"))
        .unwrap();
    assert_eq!(
        core.document().memo_parents,
        vec![(3, 2)],
        "전제: 메모 1·2 와 2 의 답글 3"
    );
    let len = core.document().sections[0].paragraphs[2]
        .text
        .chars()
        .count();
    core.delete_text_native(0, 2, 0, len).unwrap();
    assert_eq!(parents(&core), vec![(1, None)], "전제: 메모 1 만 남는다");
    assert_eq!(
        core.document().memo_parents,
        vec![(3, 2)],
        "전제: 글 지우기로 사라진 메모의 답글 관계가 모델에 남는다"
    );
    core
}

#[test]
fn new_memo_does_not_inherit_the_reply_link_of_a_memo_deleted_with_its_text() {
    let mut core = doc_with_stale_reply_link();
    let (first, _) = ids(&core
        .insert_memo_json_native(0, 3, 0, 2, &memo("새 메모"))
        .unwrap());
    let (second, _) = ids(&core
        .insert_memo_json_native(0, 0, 0, 2, &memo("또 새 메모"))
        .unwrap());
    assert_eq!(
        (first, second),
        (2, 3),
        "전제: 새 메모 둘이 사라진 id 2·3 을 다시 받는다"
    );
    assert_eq!(
        parents(&core),
        vec![(1, None), (2, None), (3, None)],
        "따로 단 새 메모 둘은 서로 답글이 아니다"
    );
    assert!(
        live_links(core.document()).is_empty(),
        "저장되는 답글 관계도 없다"
    );
    for (format, bytes) in [
        ("HWP", core.export_hwp_native().unwrap()),
        ("HWPX", core.export_hwpx_native().unwrap()),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(
            parents(&reopened),
            vec![(1, None), (2, None), (3, None)],
            "{format} 저장 뒤 다시 열어도 답글이 아니다"
        );
    }
    // 진짜 답글은 그대로 단다
    let (reply, _) = ids(&core
        .insert_memo_reply_json_native(2, &memo("진짜 답글"))
        .unwrap());
    assert_eq!(live_links(core.document()), vec![(reply, 2)]);
}

#[test]
fn new_memo_in_a_table_cell_does_not_inherit_a_stale_reply_link() {
    // 표 칸 안의 메모(cellPath 로 넣는 길)도 같다.
    let mut core = blank();
    let table: Value =
        serde_json::from_str(&core.create_table_native(0, 0, 0, 1, 1).unwrap()).unwrap();
    let para = table["paraIdx"].as_u64().unwrap() as usize;
    let control = table["controlIdx"].as_u64().unwrap() as usize;
    let path = [(control, 0, 0)];
    core.insert_text_in_cell_native(0, para, control, 0, 0, 0, "칸 안의 글")
        .unwrap();
    let (other, _) = ids(&core
        .insert_memo_by_path(0, para, &path, 0, 2, "검사", "다른")
        .unwrap());
    let (reply, _) = ids(&core
        .insert_memo_reply_json_native(other, &memo("답글"))
        .unwrap());
    assert_eq!(core.document().memo_parents, vec![(reply, other)]);
    let len = "칸 안의 글".chars().count();
    core.delete_text_in_cell_native(0, para, control, 0, 0, 0, len)
        .unwrap();
    assert!(
        parents(&core).is_empty(),
        "전제: 칸의 글과 함께 메모 둘이 사라진다"
    );
    core.insert_text_in_cell_native(0, para, control, 0, 0, 0, "새로 친 글")
        .unwrap();
    let (first, _) = ids(&core
        .insert_memo_by_path(0, para, &path, 0, 2, "검사", "새 메모")
        .unwrap());
    let (second, _) = ids(&core
        .insert_memo_by_path(0, para, &path, 3, 4, "검사", "또 새 메모")
        .unwrap());
    assert_eq!(
        (first, second),
        (other, reply),
        "전제: 사라진 id 를 다시 받는다"
    );
    assert_eq!(
        parents(&core),
        vec![(first as u64, None), (second as u64, None)],
        "칸 안에서 따로 단 새 메모 둘은 서로 답글이 아니다"
    );
    assert!(live_links(core.document()).is_empty());
}

#[test]
fn new_memo_keeps_live_reply_links_when_memo_numbers_and_field_ids_differ() {
    // 관계는 필드 id 로 적힌다. 메모 번호("index")는 누름틀 같은 다른 필드가 있으면 필드 id 와 달라진다.
    // 새 메모의 번호로 관계를 고르면, 그 번호가 살아 있는 메모의 필드 id 와 같을 때 살아 있는 관계를 지운다.
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "이름:  끝").unwrap();
    core.insert_click_here_field_at(0, 0, 4, "이름", "", "name", true)
        .unwrap();
    let end = core.document().sections[0].paragraphs[0]
        .text
        .chars()
        .count();
    core.split_paragraph_native(0, 0, end, None).unwrap();
    core.insert_text_native(0, 1, 0, "메모를 달 글과 또 다른 글")
        .unwrap();
    let (parent, parent_number) = ids(&core
        .insert_memo_json_native(0, 1, 0, 2, &memo("부모"))
        .unwrap());
    let (reply, reply_number) = ids(&core
        .insert_memo_reply_json_native(parent, &memo("답글"))
        .unwrap());
    assert_ne!(
        parent, parent_number,
        "전제: 메모의 필드 id 와 번호가 다르다"
    );
    assert_eq!(core.document().memo_parents, vec![(reply, parent)]);
    let (_, next_number) = ids(&core
        .insert_memo_json_native(0, 1, 6, 8, &memo("새 메모"))
        .unwrap());
    assert_eq!(
        (next_number, reply_number + 1),
        (reply, next_number),
        "전제: 새 메모의 번호가 살아 있는 답글의 필드 id 와 같다"
    );
    assert_eq!(
        live_links(core.document()),
        vec![(reply, parent)],
        "살아 있는 답글 관계는 그대로"
    );
}

#[test]
fn failed_memo_insertion_keeps_the_stale_reply_link_untouched() {
    // 관계는 메모를 실제로 넣은 뒤에만 지운다 — 거절된 넣기는 관계를 바꾸지 않는다.
    let mut core = doc_with_stale_reply_link();
    let len = core.document().sections[0].paragraphs[3]
        .text
        .chars()
        .count();
    assert!(core
        .insert_memo_json_native(0, 3, 0, len + 5, &memo("범위 밖"))
        .is_err());
    assert_eq!(core.document().memo_parents, vec![(3, 2)]);
    assert_eq!(parents(&core), vec![(1, None)]);
}
