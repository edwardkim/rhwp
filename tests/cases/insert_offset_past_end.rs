//! 관계형. 본문과 표 칸에서 문단 끝 모양이 붙여 넣은 글자의 모양을 바꾸지 않아야 한다.
//! 주석 갱신 2026-12-30T14:11:26+09:00. 직전 파일 커밋 2026-12-30T11:55:05+09:00 (4bfc6cb9093b54eedd6afe9cb5683e88c6dbc585).
//! 문자·자원 또는 선택 결과를 검사하며 쪽 일치율을 판정하지 않는다. 근거는 mydocs/tech/investigations/oldest4_20261230/11141.md에 있다.
//!
//! 검사 유형: 관계형. 문단 끝을 넘는 위치에 넣은 결과가 문단 끝에 넣은 결과와 같은지 본다.
//! 주석 갱신 2026-12-17T00:20:00+09:00. 직전 커밋 88d0b55998e77a7e5d3846390b465c7e46ae29f1.
//! 입력은 테스트가 만드는 합성 문서다. 화면 좌표와 글자 모양의 그림은 검사하지 않는다.
//!
//! 글은 원래도 문단 끝에 들어갔지만 돌려준 `charOffset` 은 넘겨받은 위치에서 세어 문단 밖을
//! 가리켰다. 그 값을 다음 편집에 쓰면 아무 일도 일어나지 않고 성공으로 끝난다.

use rhwp::document_core::DocumentCore;
use serde_json::Value;

const PAST_END: usize = 100;

fn blank(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core.insert_text_native(0, 0, 0, text).expect("처음 글");
    core
}

fn offset(json: &str) -> usize {
    let value: Value = serde_json::from_str(json).expect("JSON");
    assert_eq!(value["ok"], true, "{json}");
    value["charOffset"].as_u64().expect("charOffset") as usize
}

fn body_text(core: &DocumentCore) -> &str {
    &core.document().sections[0].paragraphs[0].text
}

/// 글자마다 걸린 글자 모양 번호.
fn char_shapes(core: &DocumentCore) -> Vec<Option<u32>> {
    let para = &core.document().sections[0].paragraphs[0];
    (0..para.text.chars().count())
        .map(|i| para.char_shape_id_at(i))
        .collect()
}

/// 한 칸짜리 표를 넣고 (문단, 컨트롤) 번호를 돌려준다.
fn with_table() -> (DocumentCore, usize, usize) {
    let mut core = blank("본문");
    let made: Value =
        serde_json::from_str(&core.create_table_native(0, 0, 2, 1, 1).expect("표")).expect("JSON");
    let para = made["paraIdx"].as_u64().expect("문단") as usize;
    let control = made["controlIdx"].as_u64().expect("컨트롤") as usize;
    (core, para, control)
}

#[test]
fn body_insert_returns_the_place_after_the_inserted_text() {
    for (at, text, caret) in [
        (0, "라가나다", 1),
        (2, "가나라다", 3),
        (3, "가나다라", 4),
        (4, "가나다라", 4),
        (PAST_END, "가나다라", 4),
    ] {
        let mut core = blank("가나다");
        let next = offset(&core.insert_text_native(0, 0, at, "라").expect("삽입"));
        assert_eq!((body_text(&core), next), (text, caret), "위치 {at}");
        // 돌려준 위치로 바로 앞 글자를 지우면 방금 넣은 글자가 지워진다.
        core.delete_text_native(0, 0, next - 1, 1).expect("삭제");
        assert_eq!(body_text(&core), "가나다", "위치 {at}");
    }
}

#[test]
fn local_and_inheriting_replacements_return_the_same_place_as_the_paragraph_end() {
    for at in [3, PAST_END] {
        let mut core = blank("가나다");
        let local = core
            .replace_body_text_local_native(0, 0, at, 0, "라마")
            .expect("짧은 편집");
        assert_eq!(
            (body_text(&core), offset(&local)),
            ("가나다라마", 5),
            "{at}"
        );

        let mut core = blank("가나다");
        let inherited = core
            .replace_text_inheriting_char_shapes_native(0, 0, at, 0, "라마")
            .expect("모양을 잇는 교체");
        assert_eq!(
            (body_text(&core), offset(&inherited)),
            ("가나다라마", 5),
            "{at}"
        );
    }
}

#[test]
fn cell_insert_returns_the_place_after_the_inserted_text() {
    for at in [0, 1, 50] {
        let (mut core, para, control) = with_table();
        let first = core
            .insert_text_in_cell_native(0, para, control, 0, 0, at, "칸")
            .expect("빈 칸");
        assert_eq!(offset(&first), 1, "빈 칸 위치 {at}");
        let second = core
            .insert_text_in_cell_native(0, para, control, 0, 0, at.max(1), "글")
            .expect("글이 있는 칸");
        assert_eq!(offset(&second), 2, "글이 있는 칸 위치 {at}");
    }
}

#[test]
fn the_place_after_a_trailing_note_is_kept() {
    let mut core = blank("가나다");
    core.insert_footnote_native(0, 0, 3).expect("각주");
    // 각주 앞은 3, 뒤는 4다. 4는 글자 수를 넘지만 올바른 자리다.
    let next = offset(&core.insert_text_native(0, 0, 4, "라").expect("각주 뒤"));
    assert_eq!((body_text(&core), next), ("가나다라", 5));
}

#[test]
fn pasting_past_the_end_keeps_the_copied_format_and_returns_the_end() {
    let paste = |at: usize| {
        let mut core = blank("가나다");
        core.apply_char_format_native(0, 0, 0, 2, r#"{"bold":true}"#)
            .expect("굵게");
        core.copy_selection_native(0, 0, 0, 0, 2).expect("복사");
        let next = offset(&core.paste_internal_native(0, 0, at).expect("붙여넣기"));
        (body_text(&core).to_string(), next, char_shapes(&core))
    };
    let at_end = paste(3);
    assert_eq!((at_end.0.as_str(), at_end.1), ("가나다가나", 5));
    assert_eq!(at_end.2[0], at_end.2[3], "붙인 글자도 굵어야 한다");
    assert_ne!(at_end.2[2], at_end.2[3]);
    assert_eq!(paste(PAST_END), at_end);
}

#[test]
fn pasting_in_a_cell_past_the_end_returns_the_end() {
    for at in [0, 50] {
        let (mut core, para, control) = with_table();
        core.copy_selection_native(0, 0, 0, 0, 2).expect("복사");
        let pasted: Value = serde_json::from_str(
            &core
                .paste_internal_in_cell_native(0, para, control, 0, 0, at)
                .expect("칸 붙여넣기"),
        )
        .expect("JSON");
        assert_eq!(pasted["charOffset"], 2, "위치 {at}: {pasted}");
    }
}

#[test]
fn text_and_format_pasted_past_the_end_survive_saving_twice() {
    // 각주와 표가 함께 있는 문서에서 본문에 붙여넣고 칸에 글을 넣는다.
    let edit = |past: bool| {
        let (mut core, para, control) = with_table();
        core.insert_footnote_native(0, 0, 1).expect("각주");
        core.apply_char_format_native(0, 0, 0, 1, r#"{"bold":true}"#)
            .expect("굵게");
        core.copy_selection_native(0, 0, 0, 0, 1).expect("복사");
        let end = core.get_paragraph_length_native(0, 0).expect("문단 길이");
        let at = if past { PAST_END } else { end };
        core.paste_internal_native(0, 0, at).expect("붙여넣기");
        let at = if past { PAST_END } else { 0 };
        core.insert_text_in_cell_native(0, para, control, 0, 0, at, "칸")
            .expect("칸 글");
        (core, para, control)
    };
    let state = |core: &DocumentCore, para: usize, control: usize| {
        let host = &core.document().sections[0].paragraphs[0];
        let notes = host
            .controls
            .iter()
            .filter(|c| matches!(c, rhwp::model::control::Control::Footnote(_)))
            .count();
        let cell = core
            .get_text_in_cell_native(0, para, control, 0, 0, 0, 1)
            .expect("칸 글");
        let last = host.text.chars().count() - 1;
        let bold: Value = serde_json::from_str(
            &core
                .get_char_properties_at_native(0, 0, last)
                .expect("모양"),
        )
        .expect("JSON");
        (host.text.clone(), notes, cell, bold["bold"].clone())
    };
    let (past, para, control) = edit(true);
    let (at_end, ..) = edit(false);
    let edited = state(&past, para, control);
    assert_eq!(edited, state(&at_end, para, control));
    assert_eq!((edited.0.as_str(), edited.1), ("본문본", 1));
    assert_eq!(edited.3, true);
    // 저장 → 다시 열기 → 재저장 → 다시 열기.
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let first = DocumentCore::from_bytes(&save(&past).expect("저장")).expect("열기");
        let second = DocumentCore::from_bytes(&save(&first).expect("재저장")).expect("열기");
        assert_eq!(state(&first, para, control), edited);
        assert_eq!(state(&second, para, control), edited);
    }
}

#[test]
fn inserting_past_the_end_leaves_no_empty_slots() {
    let offsets = |at: usize| {
        let mut core = blank("가나다");
        core.insert_footnote_native(0, 0, 1).expect("각주");
        core.insert_text_native(0, 0, at, "라").expect("넣기");
        core.document().sections[0].paragraphs[0]
            .char_offsets
            .clone()
    };
    for at in [4, PAST_END] {
        assert_eq!(offsets(at), offsets(3), "위치 {at}");
    }
}

// #11141. 마지막 글자를 지워 남긴 문단 끝 모양은 실제 붙이는 글자의 모양이 아니다.
// 보조 평면 문자 뒤의 마지막 글자에는 별도 기울임을 두어 그 모양은 유지되는지 확인한다.
#[test]
fn issue_11141_paragraph_end_style_does_not_overwrite_body_or_cell_text() {
    let mut source = blank("가🦦다라");
    source
        .apply_char_format_native(0, 0, 2, 3, r#"{"italic":true}"#)
        .unwrap();
    source
        .apply_char_format_native(0, 0, 3, 4, r#"{"bold":true}"#)
        .unwrap();
    source.delete_text_native(0, 0, 3, 1).unwrap();
    let style = |core: &DocumentCore, at| {
        let p = &core.document().sections[0].paragraphs[0];
        let shape = &core.document().doc_info.char_shapes[p.char_shape_id_at(at).unwrap() as usize];
        (shape.bold, shape.italic)
    };
    let expected = [style(&source, 0), style(&source, 1), style(&source, 2)];
    assert_eq!(expected, [(false, false), (false, false), (false, true)]);
    assert!(style(&source, 3).0);
    let mut other = blank("앞뒤");
    other
        .paste_foreign_document_native(0, 0, 1, source.document().clone())
        .unwrap();
    source.copy_selection_native(0, 0, 0, 0, 3).unwrap();
    source.paste_internal_native(0, 0, 3).unwrap();

    // 편집 직후와 같은 형식으로 두 번 저장·재열기한 각 단계에서 검사한다.
    let check_roundtrips = |doc: &DocumentCore, check: &dyn Fn(&DocumentCore)| {
        check(doc);
        for save in [
            DocumentCore::export_hwp_native,
            DocumentCore::export_hwpx_native,
        ] {
            let first = DocumentCore::from_bytes(&save(doc).unwrap()).unwrap();
            check(&first);
            let second = DocumentCore::from_bytes(&save(&first).unwrap()).unwrap();
            check(&second);
        }
    };

    for (doc, at, text) in [(&source, 3, "가🦦다가🦦다"), (&other, 1, "앞가🦦다뒤")] {
        let check = |core: &DocumentCore| {
            assert_eq!(body_text(core), text);
            assert_eq!(
                [style(core, at), style(core, at + 1), style(core, at + 2)],
                expected
            );
        };
        check_roundtrips(doc, &check);
    }

    let made: Value =
        serde_json::from_str(&source.create_table_native(0, 0, 0, 1, 1).unwrap()).unwrap();
    let p = made["paraIdx"].as_u64().unwrap() as usize;
    let c = made["controlIdx"].as_u64().unwrap() as usize;
    source
        .insert_text_in_cell_native(0, p, c, 0, 0, 0, "앞뒤")
        .unwrap();
    source
        .paste_internal_in_cell_by_path_logical_native(0, p, &[(c, 0, 0)], 1)
        .unwrap();
    check_roundtrips(&source, &|core| {
        assert_eq!(
            core.get_text_in_cell_native(0, p, c, 0, 0, 0, 5).unwrap(),
            "앞가🦦다뒤"
        );
        for (i, (bold, italic)) in expected.into_iter().enumerate() {
            let s: Value = serde_json::from_str(
                &core
                    .get_cell_char_properties_at_native(0, p, c, 0, 0, i + 1)
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(s["bold"], bold);
            assert_eq!(s["italic"], italic);
        }
    });
}
