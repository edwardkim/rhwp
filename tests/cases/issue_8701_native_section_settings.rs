//! 관계형. 구역 설정과 각주·미주 모양의 값, 잘못된 값의 거절, 저장 뒤의 보존을 검사한다.
//! 주석 갱신 2026-12-24T04:36:33+09:00.
//! 합성 문서의 글과 모양 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::document_query::NativeDocumentQuery;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;
use serde_json::{json, Value};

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

fn run(editor: &mut NativeEditor, command: &str, action: Value) {
    attempt(editor, json!({ "command": command, "action": action })).unwrap();
}

/// 거절된 명령은 문서를 바꾸지 않는다.
fn refused(editor: &mut NativeEditor, command: &str, action: Value) -> NativeHostError {
    let revision = editor.session().revision();
    let error = attempt(editor, json!({ "command": command, "action": action })).unwrap_err();
    assert_eq!(editor.session().revision(), revision);
    error
}

/// 달라지는 것이 없으면 되돌릴 기록도 남기지 않는다.
fn unchanged(editor: &mut NativeEditor, command: &str, action: Value) {
    let revision = editor.session().revision();
    run(editor, command, action);
    assert_eq!(editor.session().revision(), revision);
}

fn query(editor: &NativeEditor, query: Value) -> Value {
    let query: NativeDocumentQuery = serde_json::from_value(query).unwrap();
    let session = editor.session();
    serde_json::from_str(&session.document_query(session.revision(), query).unwrap()).unwrap()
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

const BOTH: [NativeSaveFormat; 2] = [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx];

#[test]
fn section_and_note_shapes_are_checked_and_saved() {
    let mut editor = editor("구역");
    let settings =
        |editor: &NativeEditor| query(editor, json!({ "kind": "sectionSettings", "section": 0 }));
    let set = |properties: Value| json!({ "kind": "setSection", "properties": properties });
    let current = settings(&editor);
    unchanged(&mut editor, "editSection", set(current));
    for properties in [
        json!({ "pageNum": -1 }),
        json!({ "hideHeader": 1 }),
        json!({ "nothing": 1 }),
        json!({ "columnSpacing": 40000 }),
    ] {
        refused(&mut editor, "editSection", set(properties));
    }
    refused(
        &mut editor,
        "editSection",
        json!({ "kind": "setSection", "section": 3, "properties": { "pageNum": 2 } }),
    );
    run(
        &mut editor,
        "editSection",
        set(json!({ "pageNum": 7, "hideHeader": true, "defaultTabSpacing": 5000 })),
    );
    let check = |editor: &NativeEditor| {
        let found = settings(editor);
        assert_eq!(found["pageNum"], 7);
        assert_eq!(found["hideHeader"], true);
        assert_eq!(found["defaultTabSpacing"], 5000);
    };
    check(&editor);
    for format in BOTH {
        check(&reopened(&mut editor, format));
    }

    for endnote in [false, true] {
        let shape = |editor: &NativeEditor| {
            query(
                editor,
                json!({ "kind": "noteShape", "section": 0, "endnote": endnote }),
            )
        };
        let set = |properties: Value| json!({ "kind": "setNoteShape", "endnote": endnote, "properties": properties });
        let current = shape(&editor);
        assert_eq!(current.get("ok"), None);
        unchanged(&mut editor, "editSection", set(current.clone()));
        refused(&mut editor, "editSection", set(json!({ "nothing": 1 })));
        refused(
            &mut editor,
            "editSection",
            set(json!({ "startNumber": "하나" })),
        );
        run(
            &mut editor,
            "editSection",
            set(json!({ "startNumber": 3, "noteSpacing": 900, "suffixChar": "." })),
        );
        let check = |editor: &NativeEditor| {
            let found = shape(editor);
            assert_eq!(found["startNumber"], 3);
            assert_eq!(found["noteSpacing"], 900);
            assert_eq!(found["suffixChar"], ".");
            assert_eq!(found["numberFormat"], current["numberFormat"]);
        };
        check(&editor);
        for format in BOTH {
            check(&reopened(&mut editor, format));
        }
        undo(&mut editor);
        assert_eq!(shape(&editor), current);
    }
}
