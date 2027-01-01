//! Native clipboard content/history contracts; no OS clipboard or visual claim.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::native_host::clipboard::{
    NativeClipboardPayload, MAX_CLIPBOARD_BYTES, MAX_CLIPBOARD_PARAGRAPHS,
};
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;

fn position(paragraph: u32, scalar_offset: u32) -> NativeTextPosition {
    NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset,
        cell_path: Vec::new(),
        inline_affinity: 0,
    }
}

fn selection(from: (u32, u32), to: (u32, u32)) -> NativeTextSelection {
    NativeTextSelection {
        anchor: position(from.0, from.1),
        focus: position(to.0, to.1),
    }
}

fn core(paragraphs: &[&str]) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    for (index, text) in paragraphs.iter().enumerate() {
        if index > 0 {
            core.split_paragraph_native(0, index - 1, paragraphs[index - 1].chars().count(), None)
                .unwrap();
        }
        core.insert_text_native(0, index, 0, text).unwrap();
    }
    core
}

fn editor(paragraphs: &[&str], range: NativeTextSelection) -> NativeEditor {
    NativeEditor::new(NativeDocumentSession::from_core(core(paragraphs)), range).unwrap()
}

fn texts(editor: &NativeEditor) -> Vec<&str> {
    editor.session().document().document().sections[0]
        .paragraphs
        .iter()
        .map(|paragraph| paragraph.text.as_str())
        .collect()
}

fn document(editor: &NativeEditor) -> String {
    format!("{:?}", editor.session().document().document())
}

fn cell_editor(protected: bool, bookmark: bool) -> (NativeEditor, NativeTextSelection) {
    let mut core = core(&[""]);
    core.paste_html_native(0, 0, 0, "<table><tr><td><p>가😀나</p></td></tr></table>")
        .unwrap();
    let mut document = core.document().clone();
    let (paragraph, control, table) = document.sections[0]
        .paragraphs
        .iter_mut()
        .enumerate()
        .find_map(|(paragraph, host)| {
            host.controls
                .iter_mut()
                .enumerate()
                .find_map(|(control, value)| match value {
                    Control::Table(table) => Some((paragraph as u32, control as u32, table)),
                    _ => None,
                })
        })
        .unwrap();
    table.cells[0].set_cell_protect(protected);
    core.set_document(document);
    if bookmark {
        let place = serde_json::from_value(serde_json::json!({
            "section": 0, "para": paragraph, "cellPath": [[control, 0, 0]]
        }))
        .unwrap();
        core.add_bookmark_at_native(&place, 0, "셀 위치").unwrap();
    }
    let mut anchor = position(paragraph, 2);
    anchor.cell_path.push(NativeCellPathEntry {
        control,
        cell: 0,
        paragraph: 0,
    });
    let mut focus = anchor.clone();
    focus.scalar_offset = 1;
    let selection = NativeTextSelection { anchor, focus };
    let editor = NativeEditor::new(NativeDocumentSession::from_core(core), selection.clone())
        .expect("cell permits read-only selection");
    (editor, selection)
}

#[test]
fn native_clipboard_cell_text_is_read_only_or_one_undoable_edit() {
    let (mut editor, range) = cell_editor(false, false);
    let before = document(&editor);
    let payload = editor.copy_selection(0).unwrap();
    assert_eq!(payload.plain_text, "😀");
    assert_eq!(payload.html, None);
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert_eq!(editor.session().revision(), 0);
    assert!(!editor.can_undo());

    assert!(matches!(
        editor.paste_html(0, "<p><b>나</b></p>"),
        Err(NativeHostError::Unsupported(_))
    ));
    assert_eq!(editor.selection(), &range);
    assert_eq!(document(&editor), before);
    assert_eq!(editor.session().revision(), 0);
    assert!(!editor.can_undo());

    // Lines become cell paragraphs, and one undo removes them together.
    let mut revision = 0;
    for text in ["가\r나", "가\r\n나", "가\n나"] {
        let pasted = editor.paste_text(revision, text).unwrap();
        let focus = &pasted.selection.focus;
        assert_eq!((focus.cell_path[0].paragraph, focus.scalar_offset), (1, 1));
        revision = editor.undo(pasted.revision).unwrap().revision;
        assert_eq!(document(&editor), before);
        assert_eq!(editor.selection(), &range);
        assert!(!editor.can_undo());
    }

    let (cut_payload, cut) = editor.cut_selection(revision).unwrap();
    assert_eq!(cut_payload, payload);
    assert_eq!(cut.revision, revision + 1);
    assert_eq!(cut.selection.anchor, range.focus);
    assert_eq!(cut.selection.focus, range.focus);
    let pasted = editor.paste_text(cut.revision, "각😀").unwrap();
    assert_eq!(pasted.revision, cut.revision + 1);
    assert_eq!(pasted.selection.anchor.cell_path, range.focus.cell_path);
    assert_eq!(pasted.selection.anchor.scalar_offset, 3);
    let undo_paste = editor.undo(pasted.revision).unwrap();
    assert_eq!(undo_paste.selection, cut.selection);
    editor.undo(undo_paste.revision).unwrap();
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert!(!editor.can_undo());
}

#[test]
fn native_clipboard_protected_cell_refuses_edits_and_marked_cell_keeps_its_bookmark() {
    for (protected, bookmark) in [(true, false), (false, true)] {
        let (mut editor, range) = cell_editor(protected, bookmark);
        let before = document(&editor);
        let copied = editor.copy_selection(0);
        if protected {
            assert_eq!(copied.unwrap().plain_text, "😀");
        } else {
            assert!(matches!(copied, Err(NativeHostError::Unsupported(_))));
        }
        assert!(matches!(
            editor.cut_selection(0),
            Err(NativeHostError::Unsupported(_))
        ));
        if protected {
            assert!(matches!(
                editor.paste_text(0, "replacement"),
                Err(NativeHostError::Unsupported(_))
            ));
            assert_eq!(editor.selection(), &range);
            assert_eq!(document(&editor), before);
            assert_eq!(editor.session().revision(), 0);
            assert!(!editor.can_undo() && !editor.can_redo());
        } else {
            let paste = editor.paste_text(0, "replacement").unwrap();
            assert!(paste.document_changed && editor.can_undo());
        }
        for format in [
            rhwp::native_host::save::NativeSaveFormat::Hwp,
            rhwp::native_host::save::NativeSaveFormat::Hwpx,
        ] {
            let saved = editor.prepare_save(format).unwrap();
            let reopened = DocumentCore::from_bytes(saved.bytes()).unwrap();
            let first = reopened.document().sections[0]
                .paragraphs
                .iter()
                .flat_map(|p| &p.controls)
                .find_map(|c| match c {
                    Control::Table(table) => Some(&table.cells[0]),
                    _ => None,
                })
                .unwrap();
            assert_eq!(first.cell_protect(), protected);
            assert_eq!(
                first.paragraphs[0].text,
                if protected {
                    "가😀나"
                } else {
                    "가replacement나"
                }
            );
            if bookmark {
                let marks: serde_json::Value =
                    serde_json::from_str(&reopened.get_bookmarks_native().unwrap()).unwrap();
                assert_eq!(marks[0]["name"], "셀 위치");
                assert_eq!(marks[0]["start"], 0);
            }
            assert_eq!(
                first.paragraphs[0]
                    .controls
                    .iter()
                    .any(|c| matches!(c, Control::Bookmark(mark) if mark.name == "셀 위치")),
                bookmark
            );
        }
        if !protected {
            assert_eq!(
                editor.undo(editor.session().revision()).unwrap().selection,
                range
            );
            assert_eq!(document(&editor), before);
            assert!(!editor.can_undo());
        }
    }
}

#[test]
fn native_clipboard_copy_is_read_only_and_uses_scalar_ranges() {
    let range = selection((0, 4), (0, 1));
    let editor = editor(&["가😀a\u{301}나"], range.clone());
    let before = document(&editor);
    let payload = editor.copy_selection(0).unwrap();
    assert_eq!(payload.plain_text, "😀a\u{301}");
    assert!(payload.html.as_ref().unwrap().contains("😀a\u{301}"));
    assert_eq!(editor.selection(), &range);
    assert_eq!(editor.session().revision(), 0);
    assert_eq!(document(&editor), before);
    assert!(!editor.can_undo());
}

#[test]
fn native_clipboard_copy_retains_supported_html_style_and_strict_payload_schema() {
    let mut core = core(&["가😀나"]);
    core.apply_char_format_native(0, 0, 1, 2, r#"{"bold":true}"#)
        .unwrap();
    let editor = NativeEditor::new(
        NativeDocumentSession::from_core(core),
        selection((0, 1), (0, 2)),
    )
    .unwrap();
    let payload = editor.copy_selection(0).unwrap();
    assert_eq!(payload.plain_text, "😀");
    assert!(payload.html.as_ref().unwrap().contains("font-weight:bold"));
    let encoded = serde_json::to_value(&payload).unwrap();
    assert!(encoded.get("plainText").is_some());
    assert_eq!(
        serde_json::from_value::<NativeClipboardPayload>(encoded).unwrap(),
        payload
    );
    assert!(serde_json::from_str::<NativeClipboardPayload>(
        r#"{"plainText":"a","html":null,"extra":true}"#
    )
    .is_err());
}

#[test]
fn native_clipboard_empty_fragments_use_lossless_plain_text_fallback() {
    let editor = editor(&["가", "", "나"], selection((0, 0), (2, 1)));
    let payload = editor.copy_selection(0).unwrap();
    assert_eq!(payload.plain_text, "가\n\n나");
    assert!(
        payload.html.is_none(),
        "legacy exporter omits empty selected paragraphs"
    );
    let mut empty = NativeEditor::new(
        NativeDocumentSession::from_core(core(&["abc"])),
        selection((0, 1), (0, 1)),
    )
    .unwrap();
    let (payload, outcome) = empty.cut_selection(0).unwrap();
    assert_eq!(
        payload,
        NativeClipboardPayload {
            plain_text: String::new(),
            html: None
        }
    );
    assert!(!outcome.document_changed && !outcome.history_changed);
    assert_eq!(texts(&empty), ["abc"]);
}

#[test]
fn native_clipboard_cut_is_one_undo_and_restores_selection_and_formatting() {
    let mut core = core(&["가😀나", "다라마"]);
    core.apply_char_format_native(0, 0, 1, 2, r#"{"italic":true}"#)
        .unwrap();
    let range = selection((1, 2), (0, 1));
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), range.clone()).unwrap();
    let before = document(&editor);
    let (payload, outcome) = editor.cut_selection(0).unwrap();
    assert_eq!(payload.plain_text, "😀나\n다라");
    assert_eq!(texts(&editor), ["가마"]);
    assert_eq!(editor.selection(), &selection((0, 1), (0, 1)));
    assert_eq!(outcome.revision, 1);
    editor.undo(1).unwrap();
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert!(!editor.can_undo());
    editor.redo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["가마"]);
}

#[test]
fn native_clipboard_plain_text_normalizes_newlines_and_preserves_unicode_order() {
    let mut editor = editor(&["앞뒤"], selection((0, 1), (0, 1)));
    let outcome = editor.paste_text(0, "가😀\r\n나\r다\n").unwrap();
    assert_eq!(texts(&editor), ["앞가😀", "나", "다", "뒤"]);
    assert_eq!(outcome.selection, selection((3, 0), (3, 0)));
    assert_eq!(outcome.revision, 1);
    editor.undo(1).unwrap();
    assert_eq!(texts(&editor), ["앞뒤"]);
    assert_eq!(editor.selection(), &selection((0, 1), (0, 1)));
    assert!(!editor.can_undo());
    editor.redo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["앞가😀", "나", "다", "뒤"]);
}

#[test]
fn native_clipboard_identical_and_empty_plain_paste_preserve_redo() {
    let range = selection((0, 0), (1, 1));
    let mut editor = editor(&["가😀", "나"], range.clone());
    editor.paste_text(0, "x").unwrap();
    editor.undo(1).unwrap();
    let revision = editor.session().revision();
    let empty = editor.paste_text(revision, "").unwrap();
    assert_eq!(empty.selection, range);
    assert!(!empty.document_changed && !empty.history_changed);
    let identical = editor.paste_text(revision, "가😀\r\n나").unwrap();
    assert_eq!(identical.revision, revision);
    assert_eq!(identical.selection, selection((1, 1), (1, 1)));
    assert!(editor.can_redo());
    editor.redo(revision).unwrap();
    assert_eq!(texts(&editor), ["x"]);
}

#[test]
fn native_clipboard_html_preserves_core_formatting_and_scalar_caret_in_one_undo() {
    let range = selection((0, 1), (0, 3));
    let mut editor = editor(&["앞가나뒤"], range.clone());
    let before = document(&editor);
    let outcome = editor
        .paste_html(0, "<p><b>😀한</b></p><p><i>글</i></p>")
        .unwrap();
    assert_eq!(texts(&editor), ["앞😀한", "글뒤"]);
    assert_eq!(outcome.selection, selection((1, 1), (1, 1)));
    editor.set_selection(1, selection((0, 1), (0, 3))).unwrap();
    assert!(editor
        .copy_selection(1)
        .unwrap()
        .html
        .unwrap()
        .contains("font-weight:bold"));
    editor.undo(1).unwrap();
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert!(!editor.can_undo());
    editor.redo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["앞😀한", "글뒤"]);
}

#[test]
fn native_clipboard_own_html_roundtrip_preserves_text_and_one_undo() {
    for paragraphs in [&["각"][..], &[" 앞😀 ", "뒤 "][..]] {
        let last = paragraphs.len() - 1;
        let range = selection(
            (0, 0),
            (last as u32, paragraphs[last].chars().count() as u32),
        );
        let mut editor = editor(paragraphs, range);
        let (payload, cut) = editor.cut_selection(0).unwrap();
        let after_cut: Vec<String> = texts(&editor).into_iter().map(str::to_owned).collect();
        let pasted = editor
            .paste_html(cut.revision, payload.html.as_deref().unwrap())
            .unwrap();
        assert_eq!(texts(&editor), paragraphs);
        editor.undo(pasted.revision).unwrap();
        assert_eq!(texts(&editor), after_cut);
        editor.redo(editor.session().revision()).unwrap();
        assert_eq!(texts(&editor), paragraphs);
    }
}

#[test]
fn native_clipboard_empty_html_restores_parser_metadata_and_preserves_redo() {
    let range = selection((0, 0), (0, 1));
    let mut editor = editor(&["가나"], range.clone());
    editor.paste_text(0, "x").unwrap();
    editor.undo(1).unwrap();
    let revision = editor.session().revision();
    let before = document(&editor);
    for html in [
        "",
        " \n ",
        "<html><body></body></html>",
        "<p></p>",
        "<p style=\"font-size:43pt\"></p>",
    ] {
        let outcome = editor.paste_html(revision, html).unwrap();
        assert_eq!(outcome.revision, revision, "{html}");
        assert!(
            !outcome.document_changed && !outcome.history_changed,
            "{html}"
        );
        assert_eq!(editor.selection(), &range, "{html}");
        assert_eq!(document(&editor), before, "{html}");
        assert!(editor.can_redo());
    }
}

#[test]
fn native_clipboard_unsupported_middle_table_rolls_back_entire_html_import() {
    let range = selection((0, 1), (0, 3));
    let mut editor = editor(&["앞가나뒤"], range.clone());
    editor.paste_text(0, "x").unwrap();
    editor.undo(1).unwrap();
    let revision = editor.session().revision();
    let before = document(&editor);
    let result = editor.paste_html(
        revision,
        "<p><b>first</b></p><table><tr><td>cell</td></tr></table><p>last</p>",
    );
    assert!(matches!(result, Err(NativeHostError::Unsupported(_))));
    assert_eq!(
        document(&editor),
        before,
        "styles, paragraphs and table must all roll back"
    );
    assert_eq!(editor.selection(), &range);
    assert_eq!(editor.session().revision(), revision);
    assert!(editor.can_redo());
    assert!(!editor.can_undo());
}

#[test]
fn native_clipboard_floating_object_in_source_span_is_not_silently_discarded() {
    let mut core = core(&["A", "B", "C"]);
    let mut model = core.document().clone();
    let mut table = Table::default();
    table.common.treat_as_char = false;
    model.sections[0].paragraphs[1]
        .controls
        .push(Control::Table(Box::new(table)));
    core.set_document(model);
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(core),
        selection((0, 0), (0, 0)),
    )
    .unwrap();
    // Editing another paragraph stays supported, and rejection must preserve redo.
    editor.replace_selection(0, "x").unwrap();
    editor.undo(1).unwrap();
    let revision = editor.session().revision();
    let range = selection((0, 1), (2, 0));
    editor.set_selection(revision, range.clone()).unwrap();
    let before = document(&editor);
    for operation in ["copy", "cut"] {
        let result = match operation {
            "copy" => editor.copy_selection(revision).map(|_| ()),
            _ => editor.cut_selection(revision).map(|_| ()),
        };
        assert!(
            matches!(result, Err(NativeHostError::Unsupported(_))),
            "{operation}"
        );
        assert_eq!(document(&editor), before, "{operation}");
        assert_eq!(editor.selection(), &range, "{operation}");
        assert_eq!(editor.session().revision(), revision, "{operation}");
        assert!(editor.can_redo(), "{operation}");
        assert!(!editor.can_undo(), "{operation}");
    }
    // Replacing the span removes the object as one edit that undo brings back.
    let mut revision = revision;
    for text in ["replacement", "one\ntwo", "<p>replacement</p>"] {
        let pasted = if text.starts_with('<') {
            editor.paste_html(revision, text).unwrap()
        } else {
            editor.paste_text(revision, text).unwrap()
        };
        assert!(editor.session().document().document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .all(|control| !matches!(control, Control::Table(_))));
        revision = editor.undo(pasted.revision).unwrap().revision;
        assert_eq!(document(&editor), before, "{text}");
        assert_eq!(editor.selection(), &range, "{text}");
    }
}

#[test]
fn native_clipboard_html_source_objects_reject_before_lossy_import() {
    let range = selection((0, 0), (0, 2));
    let mut editor = editor(&["원문"], range.clone());
    editor.replace_selection(0, "x").unwrap();
    editor.undo(1).unwrap();
    let revision = editor.session().revision();
    let before = document(&editor);
    for html in [
        "<p>앞<img src=\"missing.png\">뒤</p>",
        "<p>앞<IMG alt=\">\" SRC='missing.png'>뒤</p>",
        "<p>앞<img src='data:image/png;base64,invalid'>뒤</p>",
        "<p>앞<svg><text>object</text></svg>뒤</p>",
        "<p>앞<object data='missing.bin'></object>뒤</p>",
        "<p>앞<iframe src='missing.html'></iframe>뒤</p>",
    ] {
        assert!(
            matches!(
                editor.paste_html(revision, html),
                Err(NativeHostError::Unsupported(_))
            ),
            "{html}"
        );
        assert_eq!(document(&editor), before, "{html}");
        assert_eq!(editor.selection(), &range, "{html}");
        assert_eq!(editor.session().revision(), revision, "{html}");
        assert!(editor.can_redo(), "{html}");
        assert!(!editor.can_undo(), "{html}");
    }
}

#[test]
fn native_clipboard_bookmark_in_middle_paragraph_is_not_plain_text() {
    let mut core = core(&["A", "B", "C"]);
    let mut model = core.document().clone();
    model.sections[0].paragraphs[1]
        .controls
        .push(Control::Bookmark(Default::default()));
    core.set_document(model);
    let range = selection((0, 1), (2, 0));
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), range.clone()).unwrap();
    let before = document(&editor);
    assert!(matches!(
        editor.copy_selection(0),
        Err(NativeHostError::Unsupported(_))
    ));
    assert!(matches!(
        editor.cut_selection(0),
        Err(NativeHostError::Unsupported(_))
    ));
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert_eq!(editor.session().revision(), 0);
    assert!(!editor.can_undo());
}

#[test]
fn native_clipboard_html_escaped_object_text_and_comments_remain_text() {
    let mut editor = editor(&["원문"], selection((0, 0), (0, 2)));
    editor
        .paste_html(
            0,
            "<html><body><!--StartFragment--><p><b>앞</b>&lt;img&gt;<i>뒤</i></p><!-- <img src='ignored'> --><!--EndFragment--></body></html>",
        )
        .unwrap();
    assert_eq!(texts(&editor), ["앞<img>뒤"]);
    editor.undo(1).unwrap();
    assert_eq!(texts(&editor), ["원문"]);
}

#[test]
fn native_clipboard_payload_limits_and_controls_reject_before_editing() {
    let range = selection((0, 0), (0, 1));
    let mut editor = editor(&["가나"], range.clone());
    let before = document(&editor);
    for text in ["a\0b", "a\u{0085}b"] {
        assert!(matches!(
            editor.paste_text(0, text),
            Err(NativeHostError::Unsupported(_))
        ));
    }
    let oversized = "x".repeat(MAX_CLIPBOARD_BYTES + 1);
    assert!(matches!(
        editor.paste_text(0, &oversized),
        Err(NativeHostError::LimitExceeded(_))
    ));
    assert!(matches!(
        editor.paste_html(0, &oversized),
        Err(NativeHostError::LimitExceeded(_))
    ));
    assert!(matches!(
        editor.paste_text(0, &"\n".repeat(MAX_CLIPBOARD_PARAGRAPHS)),
        Err(NativeHostError::LimitExceeded(_))
    ));
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert_eq!(editor.session().revision(), 0);
    assert!(!editor.can_undo());
}

#[test]
fn native_clipboard_failed_copy_never_cuts_unsupported_source_content() {
    let range = selection((0, 0), (0, 3));
    let mut editor = editor(&["a\u{0085}b"], range.clone());
    let before = document(&editor);
    assert!(matches!(
        editor.copy_selection(0),
        Err(NativeHostError::Unsupported(_))
    ));
    assert!(matches!(
        editor.cut_selection(0),
        Err(NativeHostError::Unsupported(_))
    ));
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert_eq!(editor.session().revision(), 0);
    assert!(!editor.can_undo());
}

#[test]
fn native_clipboard_all_entry_points_reject_stale_revision_and_active_composition() {
    let mut editor = editor(&["가나"], selection((0, 0), (0, 1)));
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    editor.update_composition(0, id, "각").unwrap();
    let revision = editor.session().revision();
    let before = document(&editor);
    let range = editor.selection().clone();
    assert!(matches!(
        editor.copy_selection(0),
        Err(NativeHostError::StaleRevision { .. })
    ));
    assert!(matches!(
        editor.cut_selection(0),
        Err(NativeHostError::StaleRevision { .. })
    ));
    assert!(matches!(
        editor.paste_text(0, "x"),
        Err(NativeHostError::StaleRevision { .. })
    ));
    assert!(matches!(
        editor.paste_html(0, "<p>x</p>"),
        Err(NativeHostError::StaleRevision { .. })
    ));
    assert!(matches!(
        editor.copy_selection(revision),
        Err(NativeHostError::InvalidArgument(_))
    ));
    assert!(matches!(
        editor.cut_selection(revision),
        Err(NativeHostError::InvalidArgument(_))
    ));
    assert!(matches!(
        editor.paste_text(revision, "x"),
        Err(NativeHostError::InvalidArgument(_))
    ));
    assert!(matches!(
        editor.paste_html(revision, "<p>x</p>"),
        Err(NativeHostError::InvalidArgument(_))
    ));
    assert_eq!(document(&editor), before);
    assert_eq!(editor.selection(), &range);
    assert_eq!(editor.composition_id(), Some(id));
}

#[test]
fn native_clipboard_runtime_schema_rejects_unknown_fields_and_redacts_payloads() {
    use rhwp::native_host::runtime::NativeRuntimeCommand;

    for mut value in [
        serde_json::json!({"op":"copySelection","target":{"documentId":1,"revision":0}}),
        serde_json::json!({"op":"cutSelection","target":{"documentId":1,"revision":0}}),
        serde_json::json!({"op":"pasteText","target":{"documentId":1,"revision":0},"text":"PRIVATE"}),
        serde_json::json!({"op":"pasteHtml","target":{"documentId":1,"revision":0},"html":"<p>PRIVATE</p>"}),
    ] {
        let command: NativeRuntimeCommand = serde_json::from_value(value.clone()).unwrap();
        assert!(!format!("{command:?}").contains("PRIVATE"));
        value["unexpected"] = serde_json::json!(true);
        assert!(serde_json::from_value::<NativeRuntimeCommand>(value.clone()).is_err());
        value.as_object_mut().unwrap().remove("unexpected");
        value.as_object_mut().unwrap().remove("target");
        assert!(serde_json::from_value::<NativeRuntimeCommand>(value).is_err());
    }
}

#[test]
fn native_clipboard_runtime_reserves_output_ceiling_and_owned_input_capacity() {
    use rhwp::native_host::runtime::{
        NativeRequestId, NativeRuntime, NativeRuntimeCommand as Command, NativeRuntimeConfig,
        NativeRuntimeError, NativeRuntimeTarget,
    };

    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig {
        max_pending_bytes: MAX_CLIPBOARD_BYTES - 1,
        ..Default::default()
    })
    .unwrap();
    let target = NativeRuntimeTarget {
        document_id: NativeRequestId::from_raw(1),
        revision: 0,
    };
    for command in [
        Command::CopySelection { target },
        Command::CutSelection { target },
    ] {
        assert_eq!(
            runtime.try_submit(command).unwrap_err().error,
            NativeRuntimeError::ByteCapacity,
            "copy/cut must reserve their possible output before acceptance"
        );
    }
    for html in [false, true] {
        let mut text = String::with_capacity(MAX_CLIPBOARD_BYTES);
        text.push('x');
        let rejected = runtime
            .try_submit(if html {
                Command::PasteHtml { target, html: text }
            } else {
                Command::PasteText { target, text }
            })
            .unwrap_err();
        assert_eq!(rejected.error, NativeRuntimeError::ByteCapacity);
        match *rejected.command {
            Command::PasteText { text, .. } | Command::PasteHtml { html: text, .. } => {
                assert_eq!(text, "x");
                assert!(text.capacity() >= MAX_CLIPBOARD_BYTES);
            }
            other => panic!("rejected input ownership changed: {other:?}"),
        }
    }
    runtime.close();
}
