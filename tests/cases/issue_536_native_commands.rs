//! Native command content/history contracts, not a claim of visual parity.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection, NativeVerticalDirection,
};
use rhwp::model::control::Control;
use rhwp::model::{style::Alignment, table::Table};
use rhwp::native_host::commands::{
    NativeCharacterFormatting, NativeCommandOutcome, NativeEditCommand as Command,
    NativeFormattingValue::Uniform, NativeParagraphAlignment, NativeSelectionFormatting,
};
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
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

fn selected(anchor: NativeTextPosition, focus: NativeTextPosition) -> NativeTextSelection {
    NativeTextSelection { anchor, focus }
}

fn caret(paragraph: u32, offset: u32) -> NativeTextSelection {
    selected(position(paragraph, offset), position(paragraph, offset))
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

fn editor(paragraphs: &[&str]) -> NativeEditor {
    NativeEditor::new(
        NativeDocumentSession::from_core(core(paragraphs)),
        caret(0, 0),
    )
    .unwrap()
}

fn texts(editor: &NativeEditor) -> Vec<&str> {
    editor.session().document().document().sections[0]
        .paragraphs
        .iter()
        .map(|paragraph| paragraph.text.as_str())
        .collect()
}

fn run(editor: &mut NativeEditor, command: Command) -> NativeCommandOutcome {
    editor
        .execute_command(editor.session().revision(), command)
        .unwrap()
}

fn select(editor: &mut NativeEditor, selection: NativeTextSelection) {
    editor
        .set_selection(editor.session().revision(), selection)
        .unwrap();
}

#[test]
fn native_commands_move_by_extended_graphemes_in_scalar_units() {
    let mut editor = editor(&["a\u{301}👩\u{200d}💻🇰🇷👍🏽z"]);
    // Scalar counts per cluster: 2, 3, 2, 2, 1; UTF-16 and byte offsets differ.
    for expected in [2, 5, 7, 9, 10] {
        let outcome = run(
            &mut editor,
            Command::MoveRight {
                extend_selection: false,
            },
        );
        assert_eq!(outcome.outcome.selection, caret(0, expected));
        assert!(!outcome.outcome.document_changed);
        assert_eq!(outcome.outcome.revision, 0);
    }
    for expected in [9, 7, 5, 2, 0] {
        assert_eq!(
            run(
                &mut editor,
                Command::MoveLeft {
                    extend_selection: false
                }
            )
            .outcome
            .selection,
            caret(0, expected)
        );
    }
    assert!(!editor.can_undo());
}

#[test]
fn native_commands_interior_scalar_caret_moves_to_grapheme_edges() {
    let mut editor = editor(&["a\u{301}👩\u{200d}💻z"]);
    select(&mut editor, caret(0, 3));
    assert_eq!(
        run(
            &mut editor,
            Command::MoveLeft {
                extend_selection: false
            }
        )
        .outcome
        .selection,
        caret(0, 2)
    );
    select(&mut editor, caret(0, 3));
    assert_eq!(
        run(
            &mut editor,
            Command::MoveRight {
                extend_selection: false
            }
        )
        .outcome
        .selection,
        caret(0, 5)
    );
}

#[test]
fn native_commands_extension_keeps_anchor_and_arrow_collapses_range() {
    let mut editor = editor(&["가😀나다"]);
    select(&mut editor, caret(0, 2));
    run(
        &mut editor,
        Command::MoveLeft {
            extend_selection: true,
        },
    );
    assert_eq!(
        editor.selection(),
        &selected(position(0, 2), position(0, 1))
    );
    run(
        &mut editor,
        Command::MoveRight {
            extend_selection: false,
        },
    );
    assert_eq!(editor.selection(), &caret(0, 2));
    run(
        &mut editor,
        Command::End {
            extend_selection: true,
        },
    );
    assert_eq!(
        editor.selection(),
        &selected(position(0, 2), position(0, 4))
    );
    run(
        &mut editor,
        Command::MoveLeft {
            extend_selection: false,
        },
    );
    assert_eq!(editor.selection(), &caret(0, 2));
    run(
        &mut editor,
        Command::Home {
            extend_selection: false,
        },
    );
    assert_eq!(editor.selection(), &caret(0, 0));
}

#[test]
fn native_commands_backspace_restores_cluster_and_original_caret_on_undo() {
    let mut editor = editor(&["a\u{301}b"]);
    select(&mut editor, caret(0, 2));
    let outcome = run(&mut editor, Command::DeleteBackward {}).outcome;
    assert_eq!(texts(&editor), ["b"]);
    assert_eq!(editor.selection(), &caret(0, 0));
    assert!(outcome.document_changed && outcome.history_changed);
    editor.undo(outcome.revision).unwrap();
    assert_eq!(texts(&editor), ["a\u{301}b"]);
    assert_eq!(editor.selection(), &caret(0, 2));
    assert!(!editor.can_undo());
    editor.redo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["b"]);
}

#[test]
fn native_commands_forward_delete_removes_whole_emoji_zwj_sequence() {
    let mut editor = editor(&["a👩\u{200d}💻b"]);
    select(&mut editor, caret(0, 1));
    run(&mut editor, Command::DeleteForward {});
    assert_eq!(texts(&editor), ["ab"]);
    assert_eq!(editor.selection(), &caret(0, 1));
    editor.undo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["a👩\u{200d}💻b"]);
}

#[test]
fn native_commands_interior_deletion_never_leaves_an_orphan_mark() {
    for command in [Command::DeleteBackward {}, Command::DeleteForward {}] {
        let mut editor = editor(&["a\u{301}z"]);
        select(&mut editor, caret(0, 1));
        run(&mut editor, command);
        assert_eq!(texts(&editor), ["z"]);
        editor.undo(editor.session().revision()).unwrap();
        assert_eq!(texts(&editor), ["a\u{301}z"]);
        assert_eq!(editor.selection(), &caret(0, 1));
    }
}

#[test]
fn native_commands_paragraph_edge_navigation_and_delete_join_once() {
    let mut editor = editor(&["가😀", "나다"]);
    select(&mut editor, caret(0, 2));
    run(
        &mut editor,
        Command::MoveRight {
            extend_selection: false,
        },
    );
    assert_eq!(editor.selection(), &caret(1, 0));
    run(
        &mut editor,
        Command::MoveLeft {
            extend_selection: false,
        },
    );
    assert_eq!(editor.selection(), &caret(0, 2));
    run(&mut editor, Command::DeleteForward {});
    assert_eq!(texts(&editor), ["가😀나다"]);
    assert_eq!(editor.selection(), &caret(0, 2));
    editor.undo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["가😀", "나다"]);
    assert!(!editor.can_undo());
    select(&mut editor, caret(1, 0));
    run(&mut editor, Command::DeleteBackward {});
    assert_eq!(texts(&editor), ["가😀나다"]);
    editor.undo(editor.session().revision()).unwrap();
    assert_eq!(editor.selection(), &caret(1, 0));
}

#[test]
fn native_commands_split_replaces_range_and_undo_restores_formatting() {
    {
        let mut editor = editor(&["가😀나"]);
        select(&mut editor, caret(0, 2));
        run(&mut editor, Command::SplitParagraph {});
        assert_eq!(texts(&editor), ["가😀", "나"]);
        assert_eq!(editor.selection(), &caret(1, 0));
        editor.undo(editor.session().revision()).unwrap();
        assert_eq!(texts(&editor), ["가😀나"]);
        assert_eq!(editor.selection(), &caret(0, 2));
    }
    let mut core = core(&["가😀나", "다라마"]);
    core.apply_char_format_native(0, 0, 1, 2, r#"{"bold":true}"#)
        .unwrap();
    let before = serde_json::to_value(&core.document().sections[0].paragraphs).unwrap();
    let selection = selected(position(0, 1), position(1, 2));
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), selection.clone()).unwrap();
    let outcome = run(&mut editor, Command::SplitParagraph {}).outcome;
    assert_eq!(texts(&editor), ["가", "마"]);
    assert_eq!(outcome.selection, caret(1, 0));
    assert_eq!(outcome.revision, 1);
    editor.undo(outcome.revision).unwrap();
    assert_eq!(editor.selection(), &selection);
    assert_eq!(
        serde_json::to_value(&editor.session().document().document().sections[0].paragraphs)
            .unwrap(),
        before
    );
    assert!(!editor.can_undo());
    editor.redo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["가", "마"]);
}

#[test]
fn native_commands_explicit_join_restores_empty_paragraph_on_undo() {
    let mut editor = editor(&["가", "", "나"]);
    select(&mut editor, caret(1, 0));
    run(&mut editor, Command::JoinPreviousParagraph {});
    assert_eq!(texts(&editor), ["가", "나"]);
    assert_eq!(editor.selection(), &caret(0, 1));
    editor.undo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["가", "", "나"]);
    assert_eq!(editor.selection(), &caret(1, 0));
    select(&mut editor, selected(position(0, 0), position(0, 1)));
    let revision = editor.session().revision();
    assert!(matches!(
        editor.execute_command(revision, Command::JoinPreviousParagraph {}),
        Err(NativeHostError::InvalidArgument(_))
    ));
    assert_eq!(texts(&editor), ["가", "", "나"]);
    assert!(editor.can_redo());
}

#[test]
fn native_commands_boundary_noops_and_movement_preserve_redo() {
    let mut editor = editor(&[""]);
    editor.replace_selection(0, "x").unwrap();
    editor.undo(1).unwrap();
    let revision = editor.session().revision();
    for command in [
        Command::DeleteBackward {},
        Command::DeleteForward {},
        Command::JoinPreviousParagraph {},
        Command::MoveLeft {
            extend_selection: false,
        },
        Command::MoveRight {
            extend_selection: false,
        },
        Command::SelectAll {},
    ] {
        let outcome = run(&mut editor, command).outcome;
        assert_eq!(outcome.revision, revision);
        assert!(!outcome.document_changed && !outcome.history_changed);
        assert!(editor.can_redo());
    }
    editor.redo(revision).unwrap();
    assert_eq!(texts(&editor), ["x"]);
}

#[test]
fn native_commands_stale_revision_and_preedit_reject_without_mutation() {
    let mut editor = editor(&["가"]);
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    editor.update_composition(0, id, "각").unwrap();
    let before = format!("{:?}", editor.session().document().document());
    let selection = editor.selection().clone();
    for command in [
        Command::SplitParagraph {},
        Command::DeleteForward {},
        Command::MoveRight {
            extend_selection: true,
        },
    ] {
        assert!(matches!(
            editor.execute_command(0, command.clone()),
            Err(NativeHostError::StaleRevision { .. })
        ));
        assert!(matches!(
            editor.execute_command(editor.session().revision(), command),
            Err(NativeHostError::InvalidArgument(_))
        ));
    }
    assert_eq!(
        format!("{:?}", editor.session().document().document()),
        before
    );
    assert_eq!(editor.selection(), &selection);
    assert_eq!(editor.composition_id(), Some(id));
    editor
        .cancel_composition(editor.session().revision(), id)
        .unwrap();
    assert_eq!(texts(&editor), ["가"]);
}

#[test]
fn native_commands_select_all_is_limited_to_the_current_body_section() {
    let mut core = core(&["가😀", "나다"]);
    let mut document = core.document().clone();
    document.sections.push(document.sections[0].clone());
    core.set_document(document);
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(0, 1)).unwrap();
    run(&mut editor, Command::SelectAll {});
    assert_eq!(
        editor.selection(),
        &selected(position(0, 0), position(1, 2))
    );
    run(&mut editor, Command::DeleteForward {});
    assert_eq!(texts(&editor), [""]);
    assert_eq!(
        editor.session().document().document().sections[1].paragraphs[0].text,
        "가😀"
    );
    editor.undo(editor.session().revision()).unwrap();
    assert_eq!(texts(&editor), ["가😀", "나다"]);
}

#[test]
fn native_commands_navigate_adjacent_inline_paragraph_and_join_it_whole() {
    let mut core = core(&["가", "나"]);
    let mut document = core.document().clone();
    document.sections[0].paragraphs[1]
        .controls
        .push(Control::CharOverlap(rhwp::model::control::CharOverlap {
            chars: vec!['①', '나'],
            ..Default::default()
        }));
    core.set_document(document);
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(0, 1)).unwrap();
    let before = format!("{:?}", editor.session().document().document());
    let overlaps = |editor: &NativeEditor| {
        editor.session().document().document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .filter(|control| matches!(control, Control::CharOverlap(_)))
            .count()
    };
    run(&mut editor, Command::DeleteForward {});
    assert_eq!((texts(&editor), overlaps(&editor)), (vec!["가나"], 1));
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
    assert_eq!(editor.selection(), &caret(0, 1));
    run(
        &mut editor,
        Command::MoveRight {
            extend_selection: false,
        },
    );
    assert_eq!(editor.selection(), &caret(1, 0));
    run(&mut editor, Command::SelectAll {});
    let end = NativeTextPosition {
        inline_affinity: 1,
        ..position(1, 1)
    };
    let all = selected(position(0, 0), end);
    assert_eq!(editor.selection(), &all);
    let revision = editor.session().revision();
    editor.replace_selection(revision, "").unwrap();
    assert_eq!((texts(&editor), overlaps(&editor)), (vec![""], 0));
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
    assert_eq!(editor.selection(), &all);
    assert_eq!(
        format!("{:?}", editor.session().document().document()),
        before
    );
}

#[test]
fn native_commands_floating_middle_object_leaves_with_the_range_and_returns_on_undo() {
    let mut core = core(&["A", "B", "C"]);
    let mut document = core.document().clone();
    let mut table = Table::default();
    table.common.treat_as_char = false;
    document.sections[0].paragraphs[1]
        .controls
        .push(Control::Table(Box::new(table)));
    core.set_document(document);
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(0, 0)).unwrap();
    let range = selected(position(0, 1), position(2, 0));
    select(&mut editor, range.clone());
    let before = format!("{:?}", editor.session().document().document());
    let tables = |editor: &NativeEditor| {
        editor.session().document().document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
    };
    let restored = |editor: &mut NativeEditor| {
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert_eq!(
            format!("{:?}", editor.session().document().document()),
            before
        );
        assert_eq!(editor.selection(), &range);
    };
    for (command, expected) in [
        (Command::DeleteForward {}, &["AC"][..]),
        (Command::DeleteBackward {}, &["AC"]),
        (Command::SplitParagraph {}, &["A", "C"]),
    ] {
        run(&mut editor, command);
        assert_eq!((texts(&editor), tables(&editor)), (expected.to_vec(), 0));
        restored(&mut editor);
    }
    let revision = editor.session().revision();
    editor.replace_selection(revision, "x").unwrap();
    assert_eq!((texts(&editor), tables(&editor)), (vec!["AxC"], 0));
    restored(&mut editor);

    let revision = editor.session().revision();
    let id = editor
        .begin_composition(revision)
        .unwrap()
        .composition_id
        .unwrap();
    let revision = editor
        .update_composition(revision, id, "가")
        .unwrap()
        .revision;
    assert_eq!((texts(&editor), tables(&editor)), (vec!["A가C"], 0));
    editor.cancel_composition(revision, id).unwrap();
    assert_eq!(
        format!("{:?}", editor.session().document().document()),
        before
    );
    assert_eq!(editor.selection(), &range);
    assert!(!editor.can_undo());
}

#[test]
fn native_commands_join_keeps_the_object_of_the_previous_paragraph() {
    let mut core = core(&["A", "B"]);
    let mut document = core.document().clone();
    let mut table = Table::default();
    table.common.treat_as_char = false;
    document.sections[0].paragraphs[0]
        .controls
        .push(Control::Table(Box::new(table)));
    core.set_document(document);
    let range = caret(1, 0);
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), range.clone()).unwrap();
    let before = format!("{:?}", editor.session().document().document());
    for command in [
        Command::JoinPreviousParagraph {},
        Command::DeleteBackward {},
    ] {
        run(&mut editor, command);
        assert_eq!(texts(&editor), ["AB"]);
        let joined = &editor.session().document().document().sections[0].paragraphs[0];
        assert!(matches!(joined.controls.last(), Some(Control::Table(_))));
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert_eq!(
            format!("{:?}", editor.session().document().document()),
            before
        );
        assert_eq!(editor.selection(), &range);
    }
}

#[test]
fn native_commands_split_a_bookmarked_paragraph_in_one_undo_step() {
    let mut core = core(&["A", "B"]);
    let mut document = core.document().clone();
    document.sections[0].paragraphs[1]
        .controls
        .push(Control::Bookmark(Default::default()));
    core.set_document(document);
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(1, 1)).unwrap();
    let before = format!("{:?}", editor.session().document().document());
    editor
        .execute_command(0, Command::SplitParagraph {})
        .unwrap();
    let paragraphs = &editor.session().document().document().sections[0].paragraphs;
    let texts: Vec<_> = paragraphs.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, ["A", "B", ""]);
    let marks = paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .filter(|control| matches!(control, Control::Bookmark(_)))
        .count();
    assert_eq!(marks, 1);
    assert_eq!(editor.selection(), &caret(2, 0));
    editor.undo(1).unwrap();
    assert_eq!(
        format!("{:?}", editor.session().document().document()),
        before
    );
    assert!(!editor.can_undo());
}

#[test]
fn native_commands_bookmarked_paragraph_edits_text_and_keeps_the_mark() {
    let mut core = core(&["A"]);
    let mut document = core.document().clone();
    document.sections[0].paragraphs[0]
        .controls
        .push(Control::Bookmark(Default::default()));
    core.set_document(document);
    let range = selected(position(0, 0), position(0, 1));
    let mut editor = NativeEditor::new(NativeDocumentSession::from_core(core), range).unwrap();
    let before = format!("{:?}", editor.session().document().document());
    assert!(!editor.replace_selection(0, "A").unwrap().document_changed);
    assert_eq!(editor.selection(), &caret(0, 1));
    run(
        &mut editor,
        Command::MoveLeft {
            extend_selection: false,
        },
    );
    assert_eq!(editor.selection(), &caret(0, 0));
    select(&mut editor, selected(position(0, 0), position(0, 1)));
    assert!(editor.replace_selection(0, "B").unwrap().document_changed);
    let paragraph = &editor.session().document().document().sections[0].paragraphs[0];
    assert_eq!(paragraph.text, "B");
    assert!(paragraph
        .controls
        .iter()
        .any(|control| matches!(control, Control::Bookmark(_))));
    editor.undo(1).unwrap();
    assert_eq!(
        format!("{:?}", editor.session().document().document()),
        before
    );
}

#[test]
fn native_commands_vertical_navigation_consumes_core_query_and_returns_preferred_column() {
    let mut editor = editor(&["abc", "def"]);
    let expected = editor
        .session()
        .document()
        .native_move_vertical(&position(0, 0), NativeVerticalDirection::Down, None)
        .unwrap();
    let outcome = run(
        &mut editor,
        Command::MoveDown {
            extend_selection: true,
            preferred_x: None,
        },
    );
    assert_eq!(
        outcome.outcome.selection,
        selected(position(0, 0), expected.position)
    );
    assert_eq!(outcome.preferred_x, Some(expected.preferred_x));
    let selection = editor.selection().clone();
    assert!(matches!(
        editor.execute_command(
            0,
            Command::MoveUp {
                extend_selection: false,
                preferred_x: Some(f64::NAN),
            }
        ),
        Err(NativeHostError::InvalidArgument(_))
    ));
    assert_eq!(editor.selection(), &selection);
    let up = run(
        &mut editor,
        Command::MoveUp {
            extend_selection: false,
            preferred_x: outcome.preferred_x,
        },
    );
    assert_eq!(up.outcome.selection.focus.paragraph, 0);
    assert_eq!(up.outcome.revision, 0);
    assert!(!editor.can_undo());
}

#[test]
fn native_commands_json_contract_uses_explicit_camel_case_fields() {
    let command = Command::MoveDown {
        extend_selection: true,
        preferred_x: Some(12.5),
    };
    let json = serde_json::to_value(&command).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"command":"moveDown","extendSelection":true,"preferredX":12.5})
    );
    assert_eq!(serde_json::from_value::<Command>(json).unwrap(), command);
    assert_eq!(
        serde_json::from_str::<Command>(r#"{"command":"moveLeft"}"#).unwrap(),
        Command::MoveLeft {
            extend_selection: false
        }
    );
    for json in [
        r#"{"command":"moveLeft","utf16Offset":2}"#,
        r#"{"command":"moveLeft","extendSelection":"true"}"#,
        r#"{"command":"deleteForward","unexpected":true}"#,
    ] {
        assert!(serde_json::from_str::<Command>(json).is_err(), "{json}");
    }
}

#[test]
fn ime_context_is_read_only_bounded_and_scalar_based_during_preedit() {
    let mut editor = editor(&["A😀é나"]);
    select(&mut editor, caret(0, 2));
    let context = editor.ime_context(0).unwrap();
    assert_eq!(context.cursor_scalar, 2);
    assert_eq!(context.text, "A😀é나");
    assert_eq!(context.anchor_scalar, Some(2));
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    editor.update_composition(0, id, "가").unwrap();
    let revision = editor.session().revision();
    assert!(editor.ime_context(revision).unwrap().text.contains('가'));
    assert_eq!(editor.session().revision(), revision);
    assert!(editor.ime_context(0).is_err());
    editor.cancel_composition(revision, id).unwrap();
    let long = "x".repeat(5000);
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(core(&[&long])),
        caret(0, 4000),
    )
    .unwrap();
    let context = editor.ime_context(0).unwrap();
    assert!(context.text.chars().count() <= 4096);
    assert!(context.text_truncated);
    assert_eq!(context.absolute_start_scalar + context.cursor_scalar, 4000);
}

#[test]
fn argument_free_commands_reject_unknown_fields() {
    for command in [
        "deleteBackward",
        "deleteForward",
        "splitParagraph",
        "joinPreviousParagraph",
        "selectAll",
    ] {
        let input = format!("{{\"command\":\"{command}\",\"unexpected\":true}}");
        assert!(serde_json::from_str::<Command>(&input).is_err());
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ParagraphFormatting {
    text: String,
    characters: Vec<(bool, i32)>,
    alignment: Alignment,
}

fn paragraph_formatting(core: &DocumentCore, point: &NativeTextPosition) -> ParagraphFormatting {
    let document = core.document();
    let mut paragraph =
        &document.sections[point.section as usize].paragraphs[point.paragraph as usize];
    for entry in &point.cell_path {
        let Control::Table(table) = &paragraph.controls[entry.control as usize] else {
            panic!("missing table at {entry:?}");
        };
        paragraph = &table.cells[entry.cell as usize].paragraphs[entry.paragraph as usize];
    }
    let characters = paragraph
        .text
        .chars()
        .enumerate()
        .map(|(offset, _)| {
            let id = paragraph.char_shape_id_at(offset).unwrap_or(0);
            let shape = &document.doc_info.char_shapes[id as usize];
            (shape.bold, shape.base_size)
        })
        .collect();
    ParagraphFormatting {
        text: paragraph.text.clone(),
        characters,
        alignment: document.doc_info.para_shapes[paragraph.para_shape_id as usize].alignment,
    }
}

fn exercise_native_formatting(
    mut editor: NativeEditor,
    target: NativeTextPosition,
    neighbor: NativeTextPosition,
) {
    let current = |editor: &NativeEditor, point: &NativeTextPosition| {
        paragraph_formatting(editor.session().document(), point)
    };
    let before = current(&editor, &target);
    let neighbor_before = current(&editor, &neighbor);

    let selected_characters = selected(
        NativeTextPosition {
            scalar_offset: 2,
            ..target.clone()
        },
        NativeTextPosition {
            scalar_offset: 1,
            ..target.clone()
        },
    );
    select(&mut editor, selected_characters.clone());
    let (bold, font_size) = before.characters[1];
    let new_size = if font_size == 1500 { 1600 } else { 1500 };
    let characters = Command::FormatCharacters(NativeCharacterFormatting {
        bold: Some(!bold),
        font_size: Some(new_size),
        ..NativeCharacterFormatting::default()
    });
    let mut expected = before.clone();
    expected.characters[1] = (!bold, new_size);
    let formatted = run(&mut editor, characters.clone());
    assert!(formatted.outcome.document_changed && formatted.outcome.history_changed);
    assert_eq!(formatted.outcome.revision, 1);
    assert_eq!(formatted.outcome.selection, selected_characters);
    assert_eq!(current(&editor, &target), expected);
    assert_eq!(current(&editor, &neighbor), neighbor_before);

    let target_caret = selected(target.clone(), target.clone());
    select(&mut editor, target_caret.clone());
    let (new_alignment, model_alignment) = if before.alignment == Alignment::Right {
        (NativeParagraphAlignment::Center, Alignment::Center)
    } else {
        (NativeParagraphAlignment::Right, Alignment::Right)
    };
    let aligned = run(
        &mut editor,
        Command::SetParagraphAlignment {
            alignment: new_alignment,
        },
    );
    assert!(aligned.outcome.document_changed && aligned.outcome.history_changed);
    assert_eq!(aligned.outcome.revision, 2);
    assert_eq!(aligned.outcome.selection, target_caret);
    let characters_only = expected.clone();
    expected.alignment = model_alignment;
    assert_eq!(current(&editor, &target), expected);
    assert_eq!(current(&editor, &neighbor), neighbor_before);

    let undone = editor.undo(2).unwrap();
    assert_eq!(undone.selection, target_caret);
    assert_eq!(current(&editor, &target), characters_only);
    select(&mut editor, selected_characters.clone());
    let unchanged = run(&mut editor, characters);
    assert!(!unchanged.outcome.document_changed && !unchanged.outcome.history_changed);
    assert_eq!(unchanged.outcome.revision, undone.revision);
    assert!(editor.can_redo());
    let undone = editor.undo(unchanged.outcome.revision).unwrap();
    assert_eq!(undone.selection, selected_characters);
    assert_eq!(current(&editor, &target), before);
    assert!(!editor.can_undo());
    let redone = editor.redo(undone.revision).unwrap();
    assert_eq!(redone.selection, selected_characters);
    assert_eq!(current(&editor, &target), characters_only);
    let redone = editor.redo(redone.revision).unwrap();
    assert_eq!(redone.selection, target_caret);
    assert_eq!(current(&editor, &target), expected);

    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let prepared = editor.prepare_save(format).unwrap();
        let reopened = DocumentCore::from_bytes(prepared.bytes()).unwrap();
        assert_eq!(
            paragraph_formatting(&reopened, &target),
            expected,
            "{format:?}"
        );
        assert_eq!(
            paragraph_formatting(&reopened, &neighbor),
            neighbor_before,
            "{format:?}"
        );
    }
}

#[test]
fn native_formatting_changes_only_the_selected_body_characters_and_paragraph() {
    exercise_native_formatting(
        editor(&["가😀나", "neighbor"]),
        position(0, 0),
        position(1, 0),
    );
}

fn applicant_name_position(cell: u32) -> NativeTextPosition {
    NativeTextPosition {
        cell_path: vec![
            NativeCellPathEntry {
                control: 0,
                cell: 1,
                paragraph: 1,
            },
            NativeCellPathEntry {
                control: 0,
                cell,
                paragraph: 0,
            },
        ],
        ..position(1, 0)
    }
}

#[test]
fn native_formatting_changes_only_the_applicant_name_field_in_a_nested_table() {
    let bytes = include_bytes!("../../samples/issue5599_oracle/3191107_leave_request_form.hwpx");
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let target = applicant_name_position(3);
    let neighbor = applicant_name_position(2);
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(core),
        selected(target.clone(), target.clone()),
    )
    .unwrap();
    assert!(paragraph_formatting(editor.session().document(), &target)
        .text
        .trim()
        .is_empty());
    assert_eq!(
        paragraph_formatting(editor.session().document(), &neighbor)
            .text
            .replace(' ', ""),
        "성명"
    );
    assert!(matches!(
        editor.execute_command(
            0,
            Command::FormatCharacters(NativeCharacterFormatting {
                bold: Some(true),
                ..Default::default()
            })
        ),
        Err(NativeHostError::InvalidArgument(_))
    ));
    exercise_native_formatting(editor, target, neighbor);
}

#[test]
fn native_formatting_validates_properties_and_selection_before_mutation() {
    let mut editor = editor(&["가😀나", "neighbor"]);
    let span = selected(position(0, 1), position(0, 2));
    let before = paragraph_formatting(editor.session().document(), &span.focus);
    select(&mut editor, span);
    for font_size in [None, Some(0), Some(-1), Some(409_601)] {
        assert!(matches!(
            editor.execute_command(
                0,
                Command::FormatCharacters(NativeCharacterFormatting {
                    font_size,
                    ..NativeCharacterFormatting::default()
                })
            ),
            Err(NativeHostError::InvalidArgument(_))
        ));
    }
    select(&mut editor, caret(0, 1));
    let reserved = run(
        &mut editor,
        Command::FormatCharacters(NativeCharacterFormatting {
            bold: Some(true),
            ..NativeCharacterFormatting::default()
        }),
    );
    assert!(!reserved.outcome.document_changed && !reserved.outcome.history_changed);
    assert_eq!(typing_format(&editor).bold, Uniform(true));
    select(&mut editor, caret(0, 0));
    assert_eq!(typing_format(&editor).bold, Uniform(before.characters[0].0));
    select(&mut editor, selected(position(0, 1), position(1, 1)));
    assert!(matches!(
        editor.execute_command(
            0,
            Command::SetParagraphAlignment {
                alignment: NativeParagraphAlignment::Center,
            }
        ),
        Err(NativeHostError::Unsupported(_))
    ));
    assert_eq!(editor.session().revision(), 0);
    assert!(!editor.can_undo() && !editor.can_redo());
    assert_eq!(
        paragraph_formatting(editor.session().document(), &position(0, 0)),
        before
    );
}

fn typing_format(editor: &NativeEditor) -> NativeSelectionFormatting {
    editor
        .selection_formatting(
            editor.session().revision(),
            editor.session().font_generation(),
            editor.selection(),
        )
        .unwrap()
}

#[test]
fn body_typing_shape_survives_korean_preview_and_two_save_cycles() {
    use rhwp::native_host::editor::ime_edit::{
        NativeImeEdit, NativeImePreedit, NativeImeReplacement, NativeImeUtf16Range,
    };

    let mut ed = editor(&["가나"]);
    let at = caret(0, 1);
    select(&mut ed, at.clone());
    let before = paragraph_formatting(ed.session().document(), &at.focus);
    let before_info = ed
        .session()
        .document()
        .document()
        .doc_info
        .char_shapes
        .len();
    let size = 1750;
    let bold = !before.characters[0].0;
    run(
        &mut ed,
        Command::FormatCharacters(NativeCharacterFormatting {
            bold: Some(bold),
            font_size: Some(size),
            ..Default::default()
        }),
    );
    let reserved = run(
        &mut ed,
        Command::FormatCharacters(NativeCharacterFormatting {
            font_name: Some(" 바탕 ".into()),
            ..Default::default()
        }),
    )
    .outcome;
    assert_eq!(reserved.revision, 0);
    assert!(!reserved.document_changed && !reserved.history_changed);
    for fonts in [
        serde_json::json!(["바탕", null, null, null, null, null, null]),
        serde_json::json!([null, "Arial", null, null, null, null, null]),
    ] {
        let reserve = serde_json::from_value(serde_json::json!({
            "command":"formatTextShape","selection": at, "character":{"fontFamilies": fonts}
        }))
        .unwrap();
        let result = run(&mut ed, reserve).outcome;
        assert_eq!(result.revision, 0);
        assert!(!result.document_changed && !result.history_changed);
    }
    let fmt = typing_format(&ed);
    assert_eq!(fmt.font_names[0], Uniform(Some("바탕".into())));
    assert_eq!(fmt.font_names[1], Uniform(Some("Arial".into())));
    assert_eq!(fmt.bold, Uniform(bold));
    assert_eq!(fmt.font_size, Uniform(size));
    assert_eq!(
        paragraph_formatting(ed.session().document(), &at.focus),
        before
    );

    let id = ed.begin_composition(0).unwrap().composition_id.unwrap();
    for text in ["ㅎ", "하", "한"] {
        ed.update_composition(ed.session().revision(), id, text)
            .unwrap();
        let preview = paragraph_formatting(ed.session().document(), &at.focus);
        assert_eq!(preview.text, format!("가{text}나"));
        assert_eq!(preview.characters[1], (bold, size));
    }
    let cancel = ed.cancel_composition(ed.session().revision(), id).unwrap();
    assert_eq!(cancel.selection, at);
    assert!(!ed.can_undo());
    assert_eq!(
        ed.session()
            .document()
            .document()
            .doc_info
            .char_shapes
            .len(),
        before_info
    );
    assert_eq!(
        paragraph_formatting(ed.session().document(), &at.focus),
        before
    );

    let replace = |start, end, text: &str| NativeImeReplacement {
        range: NativeImeUtf16Range { start, end },
        text: text.into(),
    };
    let preview = |index, text| {
        Some(NativeImePreedit {
            replacement: replace(index, index, text),
            selection: None,
        })
    };
    let mut step = |edit| {
        let rev = ed.session().revision();
        let ctx = ed.ime_edit_context(rev).unwrap();
        ed.apply_ime_edit(rev, &ctx, edit).unwrap()
    };
    step(NativeImeEdit::Commit {
        replacement: replace(1, 1, ""),
        selection: None,
        preedit: preview(1, "ㅎ"),
    });
    step(NativeImeEdit::Continue {
        replacement: replace(1, 2, "하"),
        selection: None,
    });
    let next = step(NativeImeEdit::Commit {
        replacement: replace(1, 2, "한"),
        selection: None,
        preedit: preview(2, "ㄱ"),
    });
    let mut expected = before.clone();
    expected.text = "가한나".into();
    expected.characters.insert(1, (bold, size));
    let result = ed
        .cancel_composition(next.revision, next.composition_id.unwrap())
        .unwrap();
    assert_eq!(result.selection, caret(0, 2));
    assert_eq!(
        paragraph_formatting(ed.session().document(), &at.focus),
        expected
    );
    let undo = ed.undo(result.revision).unwrap();
    assert_eq!(undo.selection, at);
    assert!(!ed.can_undo());
    assert_eq!(
        paragraph_formatting(ed.session().document(), &at.focus),
        before
    );
    ed.redo(undo.revision).unwrap();

    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let mut saved = ed.prepare_save(format).unwrap();
        ed.cancel_save(saved.token()).unwrap();
        for _ in 0..2 {
            let core = DocumentCore::from_bytes(saved.bytes()).unwrap();
            assert_eq!(paragraph_formatting(&core, &at.focus), expected);
            let target = selected(position(0, 1), position(0, 2));
            let mut reopened =
                NativeEditor::new(NativeDocumentSession::from_core(core), target.clone()).unwrap();
            assert_eq!(
                typing_format(&reopened).font_names[0],
                Uniform(Some("바탕".into()))
            );
            let shape = reopened.text_shape(0, &target, false).unwrap().0;
            assert_eq!(shape.character["fontFamilies"][0], "바탕");
            assert_eq!(shape.character["fontFamilies"][1], "Arial");
            saved = reopened.prepare_save(format).unwrap();
        }
    }
}

#[test]
fn blank_body_caret_reserves_direct_commit_and_plain_typing_without_undo_entries() {
    let mut ed = editor(&[""]);
    let initial = typing_format(&ed);
    let bold = initial.bold != Uniform(true);
    let pending = run(
        &mut ed,
        Command::FormatCharacters(NativeCharacterFormatting {
            bold: Some(bold),
            font_size: Some(1700),
            ..Default::default()
        }),
    );
    assert_eq!(pending.outcome.revision, 0);
    assert!(!ed.can_undo());
    let id = ed.begin_composition(0).unwrap().composition_id.unwrap();
    let rev = ed.update_composition(0, id, "한").unwrap().revision;
    ed.commit_composition(rev, id).unwrap();
    let rev = ed.replace_selection(rev, "글").unwrap().revision;
    let actual = paragraph_formatting(ed.session().document(), &position(0, 0));
    assert_eq!(actual.text, "한글");
    assert_eq!(actual.characters, [(bold, 1700), (bold, 1700)]);
    let undo = ed.undo(rev).unwrap();
    assert_eq!(texts(&ed), ["한"]);
    ed.undo(undo.revision).unwrap();
    assert_eq!(texts(&ed), [""]);
    assert!(!ed.can_undo());
    assert_eq!(typing_format(&ed), initial);
}

#[test]
fn ime_batch_formats_only_the_caret_insertion_in_scalar_units() {
    use rhwp::native_host::editor::ime_edit::{
        NativeImeEdit, NativeImeReplacement, NativeImeUtf16Range,
    };
    let mut ed = editor(&["가나다"]);
    select(&mut ed, caret(0, 1));
    let initial = paragraph_formatting(ed.session().document(), &position(0, 0));
    let bold = !initial.characters[0].0;
    run(
        &mut ed,
        Command::FormatCharacters(NativeCharacterFormatting {
            bold: Some(bold),
            text_color: Some("#012345".into()),
            shade_color: Some("#FFFFFF".into()),
            ..Default::default()
        }),
    );
    assert_eq!(
        typing_format(&ed).text_color,
        Uniform(Some("#012345".into()))
    );
    assert_eq!(typing_format(&ed).shade_color, Uniform(None));
    let context = ed.ime_edit_context(0).unwrap();
    let edit = NativeImeEdit::CommitBatch {
        replacements: vec![
            NativeImeReplacement {
                range: NativeImeUtf16Range { start: 1, end: 1 },
                text: "😀".into(),
            },
            NativeImeReplacement {
                range: NativeImeUtf16Range { start: 2, end: 3 },
                text: "라".into(),
            },
        ],
        selection: None,
    };
    let outcome = ed.apply_ime_edit(0, &context, edit).unwrap();
    let actual = paragraph_formatting(ed.session().document(), &position(0, 0));
    assert_eq!(actual.text, "가😀나라");
    assert_eq!(actual.characters[1].0, bold);
    assert_eq!(actual.characters[2..], initial.characters[1..]);
    assert_eq!(typing_format(&ed).bold, Uniform(!bold));
    ed.undo(outcome.revision).unwrap();
    assert_eq!(
        paragraph_formatting(ed.session().document(), &position(0, 0)),
        initial
    );
    assert!(!ed.can_undo());
}

#[test]
fn committing_a_selected_ime_preview_releases_the_typing_format() {
    use rhwp::native_host::editor::ime_edit::{
        NativeImeEdit, NativeImePreedit, NativeImeReplacement, NativeImeUtf16Range,
        NativeImeUtf16Selection,
    };
    use rhwp::native_host::editor::NativeCompositionFocusLoss;

    let mut ed = editor(&["가나"]);
    select(&mut ed, caret(0, 1));
    let toggle = |bold| {
        Command::FormatCharacters(NativeCharacterFormatting {
            bold: Some(bold),
            ..Default::default()
        })
    };
    run(&mut ed, toggle(true));
    let insert = |text: &str| NativeImeReplacement {
        range: NativeImeUtf16Range { start: 1, end: 1 },
        text: text.into(),
    };
    let context = ed.ime_edit_context(0).unwrap();
    let preview = ed
        .apply_ime_edit(
            0,
            &context,
            NativeImeEdit::Commit {
                replacement: insert(""),
                selection: None,
                preedit: Some(NativeImePreedit {
                    replacement: insert("한"),
                    selection: Some(NativeImeUtf16Selection {
                        anchor: 1,
                        focus: 2,
                    }),
                }),
            },
        )
        .unwrap();
    ed.focus_lost(preview.revision, NativeCompositionFocusLoss::Commit)
        .unwrap();
    assert_eq!(ed.selection(), &selected(position(0, 1), position(0, 2)));
    assert_eq!(typing_format(&ed).bold, Uniform(true));
    run(&mut ed, toggle(false));
    assert_eq!(typing_format(&ed).bold, Uniform(false));
}
