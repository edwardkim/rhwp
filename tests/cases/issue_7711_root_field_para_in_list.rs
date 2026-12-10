//! 관계형·고정형: 본문/중첩 커서 주소 관계와 실제 field-01의 구역·문단 주소 계약.
//! 주석 갱신: 2026-11-14T19:53:53+09:00; 직전 파일 커밋: 2026-11-14T12:27:47+09:00, d268b792eda1aa678ac5d67d285455f6760a2754.
//! 커서 API 계약이며 화면 좌표·glyph 모양을 검증하지 않는다. 실제 fresh WASM·저장 검증 근거는 mydocs/pr/pr_9072_review.md.
//! #7711: 본문 전역 문단 번호(`para_in_list`)와 중첩 리스트 호스트 문단 번호 계약 검증.
//!
//! 다중 구역 문서에서 `FieldInfo.para_in_list`는 본문 전역 0-based 인덱스를 따르고,
//! 표·글상자 등 중첩 리스트의 `para_in_list`는 해당 리스트 내 로컬 인덱스를 유지하며
//! `insert_click_here_field_at_cursor`도 본문 전역 번호로 올바른 구역·문단에 삽입되는지 확인한다.

use rhwp::document_core::queries::field_query::ROOT_LIST_ID;
use rhwp::document_core::DocumentCore;

#[test]
fn issue7711_sample_fields_and_create_field_follow_root_cursor() {
    let bytes = include_bytes!("../../samples/field-01.hwp");
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let model: serde_json::Value = serde_json::from_str(&core.get_cursor_model_json()).unwrap();
    assert_eq!(model["root"]["paraCount"], 16);

    let fields = core.collect_all_fields();
    let title = fields
        .iter()
        .find(|f| f.field.field_name() == Some("제목"))
        .unwrap();
    assert_eq!(
        (title.location.section_index, title.location.para_index),
        (2, 0)
    );
    assert_eq!((title.list_id, title.para_in_list), (0, 13));
    assert_eq!(core.cur_field_state(0, 13, title.start_pos), 0x12);

    for section_index in 0..3 {
        let mut core = DocumentCore::from_bytes(bytes).unwrap();
        let para_in_list: usize = core.document().sections[..section_index]
            .iter()
            .map(|s| s.paragraphs.len())
            .sum();
        let others: Vec<_> = core
            .document()
            .sections
            .iter()
            .map(|s| s.paragraphs[0].text.clone())
            .collect();
        core.insert_click_here_field_at_cursor(0, para_in_list, 0, "안내", "", "새필드", true)
            .unwrap();
        let inserted = core
            .collect_all_fields()
            .into_iter()
            .find(|f| f.field.field_name() == Some("새필드"))
            .unwrap();
        assert_eq!(inserted.location.section_index, section_index);
        assert_eq!(inserted.location.para_index, 0);
        assert_eq!(inserted.para_in_list, para_in_list);
        assert_eq!(
            core.cur_field_state(0, para_in_list, inserted.start_pos),
            0x12
        );
        for (si, text) in others.iter().enumerate() {
            if si != section_index {
                assert_eq!(&core.document().sections[si].paragraphs[0].text, text);
            }
        }
    }

    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    assert!(core
        .insert_click_here_field_at_cursor(0, 16, 0, "안내", "", "범위초과", true)
        .is_err());
}

#[test]
fn issue7711_nested_table_and_root_fields_keep_distinct_addressing() {
    let bytes = include_bytes!("../../samples/tac-case-001.hwp");
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    let (_, lists) = core.collect_fields_and_lists();
    let cell_list = lists.iter().find(|l| l.is_cell).unwrap();
    core.insert_click_here_field_at_cursor(cell_list.list_id, 0, 0, "셀안내", "", "셀필드", true)
        .unwrap();

    let (fields, lists) = core.collect_fields_and_lists();
    let cell_field = fields
        .iter()
        .find(|f| f.field.field_name() == Some("셀필드"))
        .unwrap();
    assert_ne!(cell_field.list_id, ROOT_LIST_ID);
    assert_eq!(cell_field.para_in_list, 0);
    assert_eq!(
        core.cur_field_state(
            cell_field.list_id,
            cell_field.para_in_list,
            cell_field.start_pos
        ),
        0x12
    );
    let entry = lists
        .iter()
        .find(|l| l.list_id == cell_field.list_id)
        .unwrap();
    assert_eq!(entry.host_list_id, ROOT_LIST_ID);
    assert!(
        entry.host_para_index
            < core.document().sections[entry.section_index]
                .paragraphs
                .len()
    );
}

fn document_with_plain_paragraph(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_paragraph_native(0, 1).unwrap();
    core.insert_text_native(0, 1, 0, text).unwrap();
    core
}

#[test]
fn hwpctrl_deletes_only_the_requested_utf16_range() {
    let mut core = document_with_plain_paragraph("A😀B");
    assert_eq!(core.caret_stops_json(ROOT_LIST_ID, 1), "[0,1,3,4]");
    core.delete_at_cursor(ROOT_LIST_ID, 1, 1, 3).unwrap();
    assert_eq!(core.document().sections[0].paragraphs[1].text, "AB");
}

#[test]
fn hwpctrl_field_cursor_and_public_field_list_keep_their_position_units() {
    fn assert_bounds(core: &DocumentCore, list: (usize, usize), cursor: (usize, usize)) {
        let positions = |json: String| {
            let fields: serde_json::Value = serde_json::from_str(&json).unwrap();
            let field = &fields[0];
            (
                field["startPos"].as_u64().unwrap() as usize,
                field["endPos"].as_u64().unwrap() as usize,
            )
        };
        assert_eq!(positions(core.get_field_list_json()), list);
        assert_eq!(positions(core.get_field_list_for_cursor_json()), cursor);
        for (pos, state) in [
            (cursor.0 - 1, 0),
            (cursor.0, 0x12),
            (cursor.1, 0x12),
            (cursor.1 + 1, 0),
        ] {
            assert_eq!(
                core.cur_field_state(ROOT_LIST_ID, 1, pos),
                state,
                "pos={pos}"
            );
        }
    }
    let mut core = document_with_plain_paragraph("😀");
    core.insert_click_here_field_at_cursor(ROOT_LIST_ID, 1, 2, "😀", "", "입력", true)
        .unwrap();
    assert_bounds(&core, (9, 10), (10, 12));
    core.set_field_value_by_name("입력", "😀\t").unwrap();
    assert_bounds(&core, (9, 11), (10, 20));
}

#[test]
fn hwpctrl_word_starts_follow_the_full_tab_slot() {
    let core = document_with_plain_paragraph("가\t나");
    assert_eq!(core.word_starts_json(ROOT_LIST_ID, 1), "[0,9,10]");
}
