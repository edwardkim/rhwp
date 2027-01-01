//! 관계형. 메모와 댓글의 글·작성자, 단 자리와 실행 취소, 저장 뒤의 보존을 검사한다.
//! 주석 갱신 2026-12-24T04:36:18+09:00.
//! 합성 문서의 글과 모양 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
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

fn select(editor: &mut NativeEditor, selection: NativeTextSelection) {
    let revision = editor.session().revision();
    editor.set_selection(revision, selection).unwrap();
}

fn type_text(editor: &mut NativeEditor, text: &str) {
    let revision = editor.session().revision();
    editor.replace_selection(revision, text).unwrap();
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

fn memos(editor: &NativeEditor) -> Vec<Value> {
    query(editor, json!({ "kind": "memos" }))["memos"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn a_memo_is_written_answered_changed_and_removed() {
    let mut editor = editor("검토할 문장이다\n둘째");
    let insert = json!({ "kind": "insert", "author": "검토자", "text": "확인 바람" });
    refused(&mut editor, "editMemo", insert.clone());
    select(&mut editor, range(at(0, 0), at(1, 1)));
    refused(&mut editor, "editMemo", insert.clone());
    let words = range(at(0, 0), at(0, 3));
    select(&mut editor, words.clone());
    run(&mut editor, "editMemo", insert);
    let memo = memos(&editor).pop().unwrap();
    assert_eq!(memo["author"], "검토자");
    assert_eq!(memo["text"], "확인 바람");
    assert_eq!(memo["anchorText"], "검토할");
    assert_eq!(memo["editable"], true);
    assert_eq!(memo["parent"], Value::Null);
    let anchor: NativeTextPosition = serde_json::from_value(memo["anchor"].clone()).unwrap();
    assert_eq!((anchor.paragraph, anchor.scalar_offset), (0, 0));
    let id = memo["id"].clone();

    let change = json!({ "kind": "setText", "id": id, "text": "다시 확인" });
    run(&mut editor, "editMemo", change.clone());
    unchanged(&mut editor, "editMemo", change);
    run(
        &mut editor,
        "editMemo",
        json!({ "kind": "reply", "id": id, "author": "글쓴이", "text": "고침" }),
    );
    let check = |editor: &NativeEditor| {
        let found = memos(editor);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0]["text"], "다시 확인");
        assert_eq!(found[1]["text"], "고침");
        assert_eq!(found[1]["parent"], found[0]["id"]);
    };
    check(&editor);
    for format in BOTH {
        check(&reopened(&mut editor, format));
    }
    refused(
        &mut editor,
        "editMemo",
        json!({ "kind": "remove", "id": 9999 }),
    );
    run(
        &mut editor,
        "editMemo",
        json!({ "kind": "remove", "id": id }),
    );
    assert!(memos(&editor).is_empty());
    let text = &editor.session().document().document().sections[0].paragraphs[0].text;
    assert_eq!(text, "검토할 문장이다");
    undo(&mut editor);
    check(&editor);

    let shape = |editor: &NativeEditor| query(editor, json!({ "kind": "memoShape", "section": 0 }));
    let mut wide = shape(&editor);
    unchanged(
        &mut editor,
        "editMemo",
        json!({ "kind": "setShape", "shape": wide }),
    );
    wide["width"] = 20000.into();
    wide["fillColor"] = "#ffeecc".into();
    run(
        &mut editor,
        "editMemo",
        json!({ "kind": "setShape", "shape": wide }),
    );
    unchanged(
        &mut editor,
        "editMemo",
        json!({ "kind": "setShape", "shape": wide }),
    );
    assert_eq!(shape(&editor)["fillColor"], "#FFEECC");
    for format in BOTH {
        assert_eq!(shape(&reopened(&mut editor, format))["width"], 20000);
    }
}

#[test]
fn a_memo_is_written_in_a_table_cell() {
    let mut editor = editor("앞");
    let table = json!({ "command": "createTable", "rows": 1, "columns": 2 });
    attempt(&mut editor, table).unwrap();
    type_text(&mut editor, "칸 글");
    let end = editor.selection().focus.clone();
    let start = NativeTextPosition {
        scalar_offset: 0,
        ..end.clone()
    };
    select(&mut editor, range(start, end.clone()));
    run(
        &mut editor,
        "editMemo",
        json!({ "kind": "insert", "author": "", "text": "칸 메모" }),
    );
    let memo = memos(&editor).pop().unwrap();
    assert_eq!(memo["anchorText"], "칸 글");
    let anchor: NativeTextPosition = serde_json::from_value(memo["anchor"].clone()).unwrap();
    let path: Vec<NativeCellPathEntry> = anchor.cell_path;
    assert_eq!(path, end.cell_path);
}
