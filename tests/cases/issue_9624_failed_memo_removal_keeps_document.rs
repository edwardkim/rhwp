//! [#9624] 메모 지우기가 실패해도 답글 관계(와 앞서 지운 답글)가 이미 바뀌어 있던 문제.
//!
//! `remove_memo` 는 답글부터 하나씩 `remove_memo_only` 로 지운다. 하나를 지울 때 그 메모가 든 답글 관계를 먼저
//! `memo_parents` 에서 지운 뒤 실패할 수 있는 단계(메모 자리, 원시 위치, 필드 범위·끝 표시 확인)를 지나므로,
//! 지우기가 오류로 끝나도 관계는 사라져 있었고 앞서 지운 답글도 사라진 채 남았다. 오류를 받은 쪽은 문서가 그대로라고
//! 여기므로(되돌리기 기록도 남지 않는다) 문서가 기록과 달라진다.
//! 덧말이 있는 문단은 원시 위치를 셀 수 없어(`raw_slot_gaps`) 메모 지우기가 실패한다 — 그 길로 실패를 만든다.
//! 모델·저장 바이트·쪽 SVG 를 지우기 전과 견주며, 절대 좌표 기대값은 쓰지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::{ComposeHost, DocumentCore};
use serde_json::Value;

const RUBY: &str = r#"{"mainText":"덧말","rubyText":"ㄱ","below":false,"styleId":null}"#;

fn memo(text: &str) -> String {
    format!(r#"{{"author":"검사","text":"{text}"}}"#)
}

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core
}

fn id_of(result: &str) -> u32 {
    let value: Value = serde_json::from_str(result).unwrap();
    value["id"].as_u64().unwrap() as u32
}

/// 지우기 전후를 견줄 문서 상태: 메모 목록(부모 포함), 답글 관계, HWP 저장 바이트, 쪽마다 SVG
fn state(core: &DocumentCore) -> (String, Vec<(u32, u32)>, Vec<u8>, Vec<String>) {
    let svgs = (0..core.page_count())
        .map(|page| core.render_page_svg_native(page).unwrap())
        .collect();
    (
        core.get_memo_list_json(),
        core.document().memo_parents.clone(),
        core.export_hwp_native().unwrap(),
        svgs,
    )
}

fn assert_unchanged(core: &DocumentCore, before: &(String, Vec<(u32, u32)>, Vec<u8>, Vec<String>)) {
    let after = state(core);
    assert_eq!(after.0, before.0, "메모 목록이 그대로");
    assert_eq!(after.1, before.1, "답글 관계가 그대로");
    assert!(after.2 == before.2, "HWP 저장 바이트가 그대로");
    assert_eq!(after.3.len(), before.3.len(), "쪽 수가 그대로");
    assert!(after.3 == before.3, "쪽 SVG 가 그대로");
}

#[test]
fn failed_memo_removal_leaves_the_document_unchanged() {
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "메모와 덧말이 함께 있는 문단")
        .unwrap();
    let parent = id_of(
        &core
            .insert_memo_json_native(0, 0, 0, 2, &memo("부모"))
            .unwrap(),
    );
    let reply = id_of(
        &core
            .insert_memo_reply_json_native(parent, &memo("답글"))
            .unwrap(),
    );
    core.insert_ruby_native(0, 0, 8, RUBY).unwrap();
    assert_eq!(core.document().memo_parents, vec![(reply, parent)]);
    let before = state(&core);
    assert!(
        state(&core).2 == before.2,
        "전제: 같은 문서의 저장 바이트는 같다"
    );

    let error = core
        .remove_memo(parent)
        .expect_err("전제: 덧말이 있는 문단의 메모는 지우지 못한다");
    assert!(format!("{error:?}").contains("원시 위치"), "{error:?}");
    assert_unchanged(&core, &before);
}

#[test]
fn failed_memo_removal_restores_the_replies_removed_before_the_failure() {
    // 파일에서 읽은 답글 관계는 다른 문단의 메모를 이을 수 있다. 답글(덧말 없는 문단)은 먼저 지워지고
    // 부모(덧말 있는 문단)에서 실패한다 — 그때 앞서 지운 답글도 돌아와야 한다.
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "덧말이 있는 부모 문단")
        .unwrap();
    let end = core.document().sections[0].paragraphs[0]
        .text
        .chars()
        .count();
    core.split_paragraph_native(0, 0, end, None).unwrap();
    core.insert_text_native(0, 1, 0, "답글이 달린 보통 문단")
        .unwrap();
    let parent = id_of(
        &core
            .insert_memo_json_native(0, 0, 0, 2, &memo("부모"))
            .unwrap(),
    );
    let reply = id_of(
        &core
            .insert_memo_json_native(0, 1, 0, 2, &memo("답글"))
            .unwrap(),
    );
    core.insert_ruby_native(0, 0, 4, RUBY).unwrap();
    core.document_mut().memo_parents = vec![(reply, parent)];
    let list: Value = serde_json::from_str(&core.get_memo_list_json()).unwrap();
    let parent_of_reply = list
        .as_array()
        .unwrap()
        .iter()
        .find(|memo| memo["id"].as_u64() == Some(reply as u64))
        .map(|memo| memo["parentId"].as_u64());
    assert_eq!(
        parent_of_reply,
        Some(Some(parent as u64)),
        "전제: 다른 문단의 메모가 답글로 보인다"
    );
    let before = state(&core);

    core.remove_memo(parent)
        .expect_err("전제: 덧말이 있는 문단의 부모는 지우지 못한다");
    assert_unchanged(&core, &before);

    // 되돌린 문서에서 이어지는 편집도 그대로 된다 — 답글만 지우면 관계와 그 메모만 사라진다.
    core.remove_memo(reply).unwrap();
    assert!(core.document().memo_parents.is_empty());
    let list: Value = serde_json::from_str(&core.get_memo_list_json()).unwrap();
    let ids: Vec<_> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|memo| memo["id"].as_u64().unwrap() as u32)
        .collect();
    assert_eq!(ids, vec![parent]);
    assert_eq!(
        core.document().sections[0].paragraphs[1].text,
        "답글이 달린 보통 문단",
        "기준 글은 남는다"
    );
}

#[test]
fn failed_memo_removal_in_a_table_cell_leaves_the_document_unchanged() {
    // 표 칸 안의 메모(칸 문단을 cellPath 로 꺼내는 길)도 같다. 저장해 다시 연 문서에서도 본다.
    for reopen in [false, true] {
        let mut core = blank();
        let table: Value =
            serde_json::from_str(&core.create_table_native(0, 0, 0, 1, 1).unwrap()).unwrap();
        let para = table["paraIdx"].as_u64().unwrap() as usize;
        let control = table["controlIdx"].as_u64().unwrap() as usize;
        let path = [(control, 0, 0)];
        core.insert_text_in_cell_native(0, para, control, 0, 0, 0, "칸 안의 메모와 덧말")
            .unwrap();
        let parent = id_of(
            &core
                .insert_memo_by_path(0, para, &path, 0, 2, "검사", "부모")
                .unwrap(),
        );
        let reply = id_of(
            &core
                .insert_memo_reply_json_native(parent, &memo("답글"))
                .unwrap(),
        );
        let cell = ComposeHost::Cell {
            sec: 0,
            parent_para: para,
            path: &path,
        };
        core.insert_ruby_at(cell, 6, RUBY).unwrap();
        if reopen {
            core = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
        }
        assert_eq!(core.document().memo_parents, vec![(reply, parent)]);
        let before = state(&core);

        core.remove_memo(parent)
            .expect_err("전제: 덧말이 있는 칸 문단의 메모는 지우지 못한다");
        assert_unchanged(&core, &before);
    }
}
