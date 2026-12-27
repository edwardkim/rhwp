//! 관계형. 모양이 섞인 글과 표 셀에 바뀐 글자·문단 모양만 입히는지, 저장과 실행 취소를 검사한다.
//! 주석 갱신 2026-12-24T04:44:51+09:00.
//! 합성 문서의 글과 모양 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;
use serde_json::{json, Value};

const BOTH: [NativeSaveFormat; 2] = [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx];

fn at(paragraph: u32, scalar_offset: u32) -> NativeTextPosition {
    NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset,
        cell_path: Vec::new(),
        inline_affinity: 0,
    }
}

fn range(anchor: NativeTextPosition, focus: NativeTextPosition) -> NativeTextSelection {
    NativeTextSelection { anchor, focus }
}

fn caret(position: NativeTextPosition) -> NativeTextSelection {
    range(position.clone(), position)
}

fn editor(text: &str) -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(at(0, 0))).unwrap();
    editor.paste_text(0, text).unwrap();
    editor
}

fn attempt(editor: &mut NativeEditor, command: Value) -> Result<(), NativeHostError> {
    let revision = editor.session().revision();
    let command: NativeEditCommand = serde_json::from_value(command).unwrap();
    editor.execute_command(revision, command).map(drop)
}

fn select(editor: &mut NativeEditor, selection: &NativeTextSelection) {
    let revision = editor.session().revision();
    editor.set_selection(revision, selection.clone()).unwrap();
}

/// 고른 글이나 셀에 모양을 입힌다.
fn format(
    editor: &mut NativeEditor,
    selection: &NativeTextSelection,
    cell_block: bool,
    paragraph: Value,
    character: Value,
) -> Result<(), NativeHostError> {
    if !cell_block {
        select(editor, selection);
    }
    attempt(
        editor,
        json!({
            "command": "formatTextShape", "selection": selection, "cellBlock": cell_block,
            "paragraph": paragraph, "character": character,
        }),
    )
}

fn shape(editor: &mut NativeEditor, selection: &NativeTextSelection, cell_block: bool) -> Value {
    if !cell_block {
        select(editor, selection);
    }
    let revision = editor.session().revision();
    let (shape, _) = editor.text_shape(revision, selection, cell_block).unwrap();
    serde_json::to_value(shape).unwrap()
}

fn undo(editor: &mut NativeEditor) {
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
}

/// 저장하고 다시 열기를 두 번 되풀이한 편집기.
fn reopened(editor: &mut NativeEditor, format: NativeSaveFormat) -> NativeEditor {
    let again = |editor: &mut NativeEditor| {
        let saved = editor.prepare_save(format).unwrap();
        let core = DocumentCore::from_bytes(saved.bytes()).unwrap();
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(at(0, 0))).unwrap()
    };
    again(&mut again(editor))
}

#[test]
fn only_the_changed_values_reach_text_with_mixed_shapes() {
    let mut editor = editor("굵은 글과 보통 글\n둘째 문단");
    let (bold, plain) = (range(at(0, 0), at(0, 4)), range(at(0, 6), at(0, 10)));
    format(
        &mut editor,
        &bold,
        false,
        json!({}),
        json!({ "bold": true, "ratios": [80, null, null, null, null, null, null] }),
    )
    .unwrap();
    let untouched = shape(&mut editor, &range(at(1, 0), at(1, 2)), false);

    let whole = range(at(0, 0), at(0, 10));
    let mixed = shape(&mut editor, &whole, false)["character"].clone();
    assert_eq!(mixed["bold"], Value::Null);
    assert_eq!(mixed["ratios"][0], Value::Null);
    assert_eq!(mixed["ratios"][1], 100);
    format(
        &mut editor,
        &whole,
        false,
        json!({ "alignment": "center", "indent": -600, "lineSpacingType": "Fixed", "lineSpacing": 1400,
            "tabStops": [{ "position": 3000, "type": 1, "fill": 2 }] }),
        json!({ "fontSize": 1500, "underlineType": "Top", "textColor": "#AA0011",
            "fontFamilies": ["함초롬돋움", "Arial", null, null, null, null, null] }),
    )
    .unwrap();
    let check = |editor: &mut NativeEditor| {
        let (bold, plain) = (shape(editor, &bold, false), shape(editor, &plain, false));
        for found in [&bold, &plain] {
            let character = &found["character"];
            assert_eq!(character["fontSize"], 1500);
            assert_eq!(character["underlineType"], "Top");
            assert_eq!(character["textColor"], "#aa0011");
            assert_eq!(character["fontFamilies"][0], "함초롬돋움");
            assert_eq!(character["fontFamilies"][1], "Arial");
            let paragraph = &found["paragraph"];
            assert_eq!(paragraph["alignment"], "center");
            assert_eq!(paragraph["indent"], -600);
            assert_eq!(paragraph["lineSpacing"], 1400);
            assert_eq!(paragraph["tabStops"][0]["position"], 3000);
        }
        // 서로 다르던 값은 그대로 남는다.
        let own = |found: &Value| {
            let character = &found["character"];
            (character["bold"].clone(), character["ratios"][0].clone())
        };
        assert_eq!(own(&bold), (true.into(), 80.into()));
        assert_eq!(own(&plain), (false.into(), 100.into()));
        let rest = shape(editor, &range(at(1, 0), at(1, 2)), false);
        assert_eq!(
            rest["character"]["fontSize"],
            untouched["character"]["fontSize"]
        );
        assert_eq!(
            rest["paragraph"]["alignment"],
            untouched["paragraph"]["alignment"]
        );
    };
    check(&mut editor);
    for format in BOTH {
        check(&mut reopened(&mut editor, format));
    }

    // 이미 같은 값이면 문서도 실행 취소 기록도 바뀌지 않는다.
    let revision = editor.session().revision();
    format(
        &mut editor,
        &whole,
        false,
        json!({ "indent": -600 }),
        json!({ "fontSize": 1500 }),
    )
    .unwrap();
    assert_eq!(editor.session().revision(), revision);
    undo(&mut editor);
    assert_eq!(shape(&mut editor, &whole, false)["character"], mixed);
}

#[test]
fn a_body_caret_applies_paragraph_changes_and_reserves_the_next_character_shape() {
    let mut editor = editor("글이 있는 문단\n");
    let inside = caret(at(0, 3));
    let existing = range(at(0, 0), at(0, 8));
    let original = shape(&mut editor, &existing, false)["character"].clone();
    let next_bold = !original["bold"].as_bool().unwrap();
    let revision = editor.session().revision();
    // 본문 커서의 예약은 기존 글자를 바꾸지 않고 커서가 옮겨지면 해제된다.
    format(
        &mut editor,
        &inside,
        false,
        json!({}),
        json!({ "bold": next_bold }),
    )
    .unwrap();
    assert_eq!(editor.session().revision(), revision);
    assert_eq!(
        shape(&mut editor, &inside, false)["character"]["bold"],
        next_bold
    );
    assert_eq!(shape(&mut editor, &existing, false)["character"], original);
    assert_eq!(
        shape(&mut editor, &inside, false)["character"]["bold"],
        original["bold"]
    );
    // 속성 검증은 예약 때에도 그대로 적용한다.
    assert!(matches!(
        format(
            &mut editor,
            &inside,
            false,
            json!({}),
            json!({ "fontSize": 0 })
        ),
        Err(NativeHostError::InvalidArgument(_))
    ));
    for wrong in [
        json!({ "lineSpacing": -1 }),
        json!({ "tabStops": [{ "position": 9, "type": 0, "fill": 0 }, { "position": 9, "type": 0, "fill": 0 }] }),
        json!({ "bold": true }),
    ] {
        format(&mut editor, &inside, false, wrong, json!({})).unwrap_err();
    }
    for wrong in [
        json!({ "emboss": true, "engrave": true }),
        json!({ "ratios": [null, null, null, null, null, null, null] }),
        json!({ "ratios": [100, 100] }),
        json!({ "fontFamilies": ["", null, null, null, null, null, null] }),
    ] {
        format(
            &mut editor,
            &range(at(0, 0), at(0, 2)),
            false,
            json!({}),
            wrong,
        )
        .unwrap_err();
    }
    assert_eq!(editor.session().revision(), revision);

    format(
        &mut editor,
        &inside,
        false,
        json!({ "marginLeft": 2000 }),
        json!({}),
    )
    .unwrap();
    assert_eq!(
        shape(&mut editor, &inside, false)["paragraph"]["marginLeft"],
        2000
    );

    // 빈 문단에는 다음에 칠 글자의 모양이 된다.
    let empty = caret(at(1, 0));
    format(
        &mut editor,
        &empty,
        false,
        json!({}),
        json!({ "bold": true, "fontSize": 2000 }),
    )
    .unwrap();
    let revision = editor.session().revision();
    editor.replace_selection(revision, "새 글").unwrap();
    let typed = shape(&mut editor, &range(at(1, 0), at(1, 3)), false);
    assert_eq!(typed["character"]["bold"], true);
    assert_eq!(typed["character"]["fontSize"], 2000);
}

#[test]
fn list_heads_bring_their_definition_and_survive_saving() {
    let mut editor = editor("하나\n둘");
    let both = range(at(0, 0), at(1, 1));
    for head in ["Bullet", "Number"] {
        format(
            &mut editor,
            &both,
            false,
            json!({ "headType": head, "paraLevel": 0 }),
            json!({}),
        )
        .unwrap();
        let id = shape(&mut editor, &both, false)["paragraph"]["numberingId"].clone();
        assert!(id.as_u64().unwrap() > 0, "{head}");
        for format in BOTH {
            let mut saved = reopened(&mut editor, format);
            let found = shape(&mut saved, &both, false)["paragraph"].clone();
            assert_eq!(found["headType"], head);
            assert_eq!(found["numberingId"], id);
            let info = &saved.session().document().document().doc_info;
            let count = if head == "Bullet" {
                info.bullets.len()
            } else {
                info.numberings.len()
            };
            assert!(id.as_u64().unwrap() as usize <= count, "{head}");
        }
    }
    format(
        &mut editor,
        &both,
        false,
        json!({ "headType": "None" }),
        json!({}),
    )
    .unwrap();
    let cleared = shape(&mut editor, &both, false)["paragraph"].clone();
    assert_eq!(cleared["numberingId"], 0);
}

#[test]
fn selected_cells_change_together_and_protected_cells_refuse() {
    let mut editor = editor("");
    attempt(
        &mut editor,
        json!({ "command": "createTable", "rows": 1, "columns": 3 }),
    )
    .unwrap();
    let first = editor.selection().focus.clone();
    let cell = |index: u32| {
        let mut position = first.clone();
        position.cell_path.last_mut().unwrap().cell = index;
        position
    };
    let one = |index: u32| caret(cell(index));
    let line =
        |width: u32| json!({ "borderLeft": { "type": 1, "width": width, "color": "#112233" } });
    format(&mut editor, &one(0), true, line(4), json!({})).unwrap();
    format(&mut editor, &one(1), true, line(7), json!({})).unwrap();
    let block = range(cell(0), cell(1));
    let before = shape(&mut editor, &block, true);
    assert_eq!(before["paragraph"]["borderLeft"]["width"], Value::Null);

    // 선의 색만 바꾸면 셀마다 굵기는 그대로다.
    format(
        &mut editor,
        &block,
        true,
        json!({ "borderLeft": { "color": "#ab3412" } }),
        json!({ "shadowType": 1, "shadowOffsetX": 7 }),
    )
    .unwrap();
    for (index, width) in [(0, 4), (1, 7)] {
        let found = shape(&mut editor, &one(index), true);
        assert_eq!(found["paragraph"]["borderLeft"]["width"], width);
        assert_eq!(found["paragraph"]["borderLeft"]["color"], "#ab3412");
        assert_eq!(found["character"]["shadowOffsetX"], 7);
    }
    assert_ne!(
        shape(&mut editor, &one(2), true)["paragraph"]["borderLeft"]["color"],
        "#ab3412"
    );
    undo(&mut editor);
    assert_eq!(shape(&mut editor, &block, true), before);

    attempt(
        &mut editor,
        json!({
            "command": "formatTableCells", "selection": one(1), "properties": { "cellProtect": true },
        }),
    )
    .unwrap();
    let revision = editor.session().revision();
    assert!(matches!(
        format(
            &mut editor,
            &block,
            true,
            json!({ "indent": 200 }),
            json!({})
        ),
        Err(NativeHostError::Unsupported(_))
    ));
    assert_eq!(editor.session().revision(), revision);
}
