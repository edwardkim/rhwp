//! 관계형. 글자처럼 취급한 개체의 앞뒤 위치를 이동·입력·조합·지우기·실행 취소가 같은 좌표로
//! 다루는지, 개체 앞과 뒤에 넣은 글이 두 번 저장하고 열어도 제자리에 있는지 검사한다.
//! 주석 갱신 2026-12-27 16:34 KST · 직전 변경 fb38aa042176 2026-12-27 12:38:16 +0900
//! 합성 문서의 글과 컨트롤 순서만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::control::Control;
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;

fn fixture(nested: bool, adjacent: bool) -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut position = NativeTextPosition {
        section: 0,
        paragraph: 0,
        scalar_offset: 0,
        cell_path: Vec::new(),
        inline_affinity: 0,
    };
    if nested {
        core.paste_html_native(0, 0, 0,
            "<table><tr><td><table><tr><td>inner</td></tr></table></td><td>neighbor</td></tr></table>").unwrap();
    } else {
        core.create_table_native(0, 0, 0, 1, 1).unwrap();
    }
    let mut document = core.document().clone();
    let (paragraph, control) = document.sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(p, paragraph)| {
            paragraph
                .controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))
                .map(|c| (p, c))
        })
        .unwrap();
    position.paragraph = paragraph as u32;
    let host = if nested {
        let Control::Table(outer) =
            &mut document.sections[0].paragraphs[paragraph].controls[control]
        else {
            unreachable!()
        };
        let inner_paragraph = outer.cells[0]
            .paragraphs
            .iter()
            .position(|paragraph| {
                paragraph
                    .controls
                    .iter()
                    .any(|control| matches!(control, Control::Table(_)))
            })
            .unwrap();
        position.cell_path.push(NativeCellPathEntry {
            control: control as u32,
            cell: 0,
            paragraph: inner_paragraph as u32,
        });
        &mut outer.cells[0].paragraphs[inner_paragraph]
    } else {
        &mut document.sections[0].paragraphs[paragraph]
    };
    for control in &mut host.controls {
        if let Control::Table(table) = control {
            table.common.treat_as_char = true;
            // HWP로 저장할 때는 원본 속성 바이트를 쓰므로 같은 비트를 켠다.
            table.common.attr |= 1;
            if let Some(byte) = table.raw_ctrl_data.first_mut() {
                *byte |= 1;
            }
        }
    }
    if adjacent {
        let item = host
            .controls
            .iter()
            .find(|control| matches!(control, Control::Table(_)))
            .unwrap()
            .clone();
        host.controls.push(item);
    }
    core.set_document(document);
    NativeEditor::new(
        NativeDocumentSession::from_core(core),
        NativeTextSelection {
            anchor: position.clone(),
            focus: position,
        },
    )
    .unwrap()
}

fn command(editor: &mut NativeEditor, command: NativeEditCommand) {
    editor
        .execute_command(editor.session().revision(), command)
        .unwrap();
}
fn right(editor: &mut NativeEditor) {
    command(
        editor,
        NativeEditCommand::MoveRight {
            extend_selection: false,
        },
    );
}
fn left(editor: &mut NativeEditor) {
    command(
        editor,
        NativeEditCommand::MoveLeft {
            extend_selection: false,
        },
    );
}
fn text(editor: &NativeEditor) -> String {
    editor
        .ime_context(editor.session().revision())
        .unwrap()
        .text
}

/// 저장하고 다시 열기를 두 번 되풀이한 뒤 `start`에 커서를 둔 편집기.
fn reopened(
    editor: &mut NativeEditor,
    format: NativeSaveFormat,
    start: &NativeTextPosition,
) -> NativeEditor {
    let again = |editor: &mut NativeEditor| {
        let saved = editor.prepare_save(format).unwrap();
        let core = DocumentCore::from_bytes(saved.bytes()).unwrap();
        let selection = NativeTextSelection {
            anchor: start.clone(),
            focus: start.clone(),
        };
        NativeEditor::new(NativeDocumentSession::from_core(core), selection).unwrap()
    };
    again(&mut again(editor))
}

#[test]
fn body_and_nested_cell_typing_ime_and_delete_preserve_the_same_object_boundary() {
    for nested in [false, true] {
        let mut editor = fixture(nested, false);
        editor.replace_selection(0, "앞").unwrap();
        assert_eq!(editor.selection().focus.scalar_offset, 1);
        assert_eq!(editor.selection().focus.inline_affinity, 0);
        right(&mut editor);
        assert_eq!(editor.selection().focus.inline_affinity, 1);
        let after_object = editor.selection().clone();
        let context = editor.ime_context(editor.session().revision()).unwrap();
        assert_eq!(context.start_inline_affinity, 1);
        assert!(
            context.text.is_empty(),
            "surrounding text must stop at the preceding object"
        );
        let id = editor
            .begin_composition(editor.session().revision())
            .unwrap()
            .composition_id
            .unwrap();
        for syllable in ["ㅎ", "하", "한"] {
            editor
                .update_composition(editor.session().revision(), id, syllable)
                .unwrap();
            assert_eq!(text(&editor), syllable);
        }
        editor
            .cancel_composition(editor.session().revision(), id)
            .unwrap();
        assert_eq!(editor.selection(), &after_object);
        assert!(text(&editor).is_empty());
        editor
            .replace_selection(editor.session().revision(), "😀나")
            .unwrap();
        assert_eq!(text(&editor), "😀나");
        let mut start = after_object.focus.clone();
        (start.scalar_offset, start.inline_affinity) = (0, 0);
        for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
            let mut saved = reopened(&mut editor, format, &start);
            assert_eq!(text(&saved), "앞", "{format:?}");
            right(&mut saved);
            right(&mut saved);
            assert_eq!(text(&saved), "😀나", "{format:?}");
        }
        left(&mut editor);
        left(&mut editor);
        assert_eq!(editor.selection().focus.scalar_offset, 1);
        assert_eq!(editor.selection().focus.inline_affinity, 1);
        command(&mut editor, NativeEditCommand::DeleteBackward {});
        assert_eq!(text(&editor), "앞😀나");
        editor.undo(editor.session().revision()).unwrap();
        assert_eq!(editor.selection(), &after_object);
        assert_eq!(text(&editor), "😀나");
        let mut invalid = editor.selection().clone();
        invalid.focus.inline_affinity = 2;
        let revision = editor.session().revision();
        assert!(matches!(
            editor.set_selection(revision, invalid),
            Err(NativeHostError::InvalidArgument(_))
        ));
        assert_eq!(editor.session().revision(), revision);
    }
}

#[test]
fn adjacent_inline_slots_keep_a_distinct_gap_for_text_and_selection() {
    let mut editor = fixture(false, true);
    right(&mut editor);
    assert_eq!(editor.selection().focus.scalar_offset, 0);
    assert_eq!(editor.selection().focus.inline_affinity, 1);
    let before = editor.selection().clone();
    editor.replace_selection(0, "사이").unwrap();
    assert_eq!(text(&editor), "사이");
    editor.undo(editor.session().revision()).unwrap();
    assert_eq!(editor.selection(), &before);
    assert!(text(&editor).is_empty());
    right(&mut editor);
    assert_eq!(editor.selection().focus.inline_affinity, 2);
    left(&mut editor);
    assert_eq!(editor.selection().focus.inline_affinity, 1);
    command(&mut editor, NativeEditCommand::DeleteForward {});
    editor.undo(editor.session().revision()).unwrap();
    assert_eq!(editor.selection().focus.inline_affinity, 1);
}

/// 텍스트 클립보드에 담지 못하는 표는 잘라내기에서도 보존한다.
#[test]
fn cutting_inline_table_alone_or_with_text_cannot_lose_it() {
    for prefix in ["", "앞"] {
        let mut editor = fixture(false, false);
        let anchor = editor.selection().anchor.clone();
        if !prefix.is_empty() {
            editor.replace_selection(0, prefix).unwrap();
        }
        right(&mut editor);
        let revision = editor.session().revision();
        let focus = editor.selection().focus.clone();
        assert_eq!(focus.inline_affinity, 1);
        let selection = NativeTextSelection { anchor, focus };
        editor.set_selection(revision, selection.clone()).unwrap();
        assert!(matches!(
            editor.copy_selection(revision),
            Err(NativeHostError::Unsupported(_))
        ));
        assert!(matches!(
            editor.cut_selection(revision),
            Err(NativeHostError::Unsupported(_))
        ));
        assert_eq!(editor.session().revision(), revision);
        assert_eq!(editor.selection(), &selection);
        let para = &editor.session().document().document().sections[0].paragraphs
            [selection.anchor.paragraph as usize];
        assert_eq!(para.text, prefix);
        assert!(para.controls.iter().any(|c| matches!(c, Control::Table(_))));
    }
}
