//! 관계형과 합성 고정형으로 Native 편집 상태, Undo, 조합 취소 전후의 페이지 배치를 검사한다.
//! 주석 갱신 시각은 2026-12-10T13:29:12+09:00이며 직전 파일 커밋은 2026-12-10T01:52:54+09:00 (1197a58c12d61af921ef8926b77dcdd5ae97ee4b)이다.
//! 2026-12-10 공개 원본 측정 raw(96dpi, 2px 실루엣)는 2쪽 Native 99.45% / fresh WASM 99.40%이다.
//! 전 21쪽 최저 raw는 Native 98.79% / fresh WASM 98.81%이다.
//! 근거는 mydocs/pr/assets/pr10144-ime-cancellation/README.md에 기록했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters;
use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::native_host::commands::{NativeEditCommand, NativeParagraphAlignment};
use rhwp::native_host::editor::{NativeCompositionFocusLoss, NativeEditor};
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;
use serde_json::Value;

fn position(paragraph: u32, scalar_offset: u32) -> NativeTextPosition {
    NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset,
        cell_path: Vec::new(),
        inline_affinity: 0,
    }
}

fn selection(anchor: u32, focus: u32) -> NativeTextSelection {
    NativeTextSelection {
        anchor: position(0, anchor),
        focus: position(0, focus),
    }
}

fn body_point(paragraph: u32, offset: u32) -> NativeTextSelection {
    let point = position(paragraph, offset);
    NativeTextSelection {
        anchor: point.clone(),
        focus: point,
    }
}

fn core_with_text(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    if !text.is_empty() {
        core.insert_text_native(0, 0, 0, text).unwrap();
    }
    core
}

fn middle_body_core(middle: &str) -> DocumentCore {
    let mut core = core_with_text("First page");
    core.insert_page_break_native(0, 0, "First page".len())
        .unwrap();
    core.insert_text_native(0, 1, 0, "Middle page").unwrap();
    core.split_paragraph_native(0, 1, "Middle page".len(), None)
        .unwrap();
    core.insert_text_native(0, 2, 0, middle).unwrap();
    core.split_paragraph_native(0, 2, middle.chars().count(), None)
        .unwrap();
    core.insert_text_native(0, 3, 0, "Following line").unwrap();
    core.insert_page_break_native(0, 3, "Following line".len())
        .unwrap();
    core.insert_text_native(0, 4, 0, "Last page").unwrap();
    assert_eq!(core.page_count(), 3);
    core
}

fn body_caret(core: &DocumentCore, paragraph: usize, offset: usize) -> Value {
    serde_json::from_str(&core.get_cursor_rect_native(0, paragraph, offset).unwrap()).unwrap()
}

fn editor(text: &str) -> NativeEditor {
    NativeEditor::new(
        NativeDocumentSession::from_core(core_with_text(text)),
        selection(0, 0),
    )
    .unwrap()
}

fn text(editor: &NativeEditor) -> &str {
    &editor.session().document().document().sections[0].paragraphs[0].text
}

fn revision(editor: &NativeEditor) -> u64 {
    editor.session().revision()
}

fn cell_editor(protected: bool) -> (NativeEditor, NativeTextSelection) {
    let mut core = core_with_text("");
    core.paste_html_native(
        0,
        0,
        0,
        "<table><tr><td><p>가😀나</p><p>다음 문단</p></td><td><p>이웃 칸</p></td></tr></table>",
    )
    .unwrap();
    let mut document = core.document().clone();
    let (paragraph, control) = document.sections[0]
        .paragraphs
        .iter_mut()
        .enumerate()
        .find_map(|(paragraph, host)| {
            host.controls
                .iter_mut()
                .enumerate()
                .find_map(|(control, item)| match item {
                    Control::Table(table) => {
                        table.cells[0].set_cell_protect(protected);
                        Some((paragraph as u32, control as u32))
                    }
                    _ => None,
                })
        })
        .expect("fixture table");
    core.set_document(document);
    let anchor = NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset: 2,
        cell_path: vec![NativeCellPathEntry {
            control,
            cell: 0,
            paragraph: 0,
        }],
        inline_affinity: 0,
    };
    let mut focus = anchor.clone();
    focus.scalar_offset = 1;
    let selection = NativeTextSelection { anchor, focus };
    let editor = NativeEditor::new(NativeDocumentSession::from_core(core), selection.clone())
        .expect("cell selection is available");
    (editor, selection)
}

fn table_at<'a>(editor: &'a NativeEditor, position: &NativeTextPosition) -> &'a Table {
    let section = &editor.session().document().document().sections[position.section as usize];
    let paragraph = &section.paragraphs[position.paragraph as usize];
    let Control::Table(table) = &paragraph.controls[position.cell_path[0].control as usize] else {
        panic!("fixture table moved");
    };
    table
}

#[test]
fn issue_536_native_editor_replaces_scalar_selection_and_restores_it() {
    let mut editor = editor("가😀나다");
    // Reversed anchor/focus and a non-BMP character use scalar indices.
    editor.set_selection(0, selection(3, 1)).unwrap();
    let changed = editor.replace_selection(0, "한글").unwrap();
    assert_eq!(text(&editor), "가한글다");
    assert_eq!(changed.selection, selection(3, 3));
    assert!(changed.document_changed && changed.history_changed);
    editor.undo(changed.revision).unwrap();
    assert_eq!(text(&editor), "가😀나다");
    assert_eq!(editor.selection(), &selection(3, 1));
    editor.redo(revision(&editor)).unwrap();
    assert_eq!(text(&editor), "가한글다");
}

#[test]
fn middle_body_insert_keeps_unedited_page_trees_and_saves_the_edit() {
    let mut local = middle_body_core("가나다");
    let result: Value = serde_json::from_str(
        &local
            .replace_body_text_local_native(0, 2, 1, 0, "한")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(result["affectedPageIndex"], 1);
    assert_eq!(result["documentPaginationPending"], false);
    assert_eq!(result["flowChanged"], false);

    let initial_selection = body_point(2, 1);
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(middle_body_core("가나다")),
        initial_selection.clone(),
    )
    .unwrap();
    let core = editor.session().document();
    let first = body_caret(core, 0, 2);
    let middle = body_caret(core, 2, 1);
    let tail = body_caret(core, 2, 3);
    let last = body_caret(core, 4, 2);
    assert_eq!(first["pageIndex"], 0);
    assert_eq!(middle["pageIndex"], 1);
    assert_eq!(last["pageIndex"], 2);

    let edited = editor.replace_selection(0, "한").unwrap();
    assert_eq!(edited.selection.focus, position(2, 2));
    let core = editor.session().document();
    assert_eq!(core.page_count(), 3);
    perf_counters::reset_thread_page_tree_builds();
    assert_eq!(body_caret(core, 0, 2), first);
    assert_eq!(body_caret(core, 4, 2), last);
    assert_eq!(
        perf_counters::thread_page_tree_builds(),
        0,
        "the edit and queries must reuse both unaffected page trees"
    );
    let updated = body_caret(core, 2, 2);
    assert_eq!(updated["pageIndex"], middle["pageIndex"]);
    assert_eq!(updated["y"], middle["y"]);
    assert!(updated["x"].as_f64().unwrap() > middle["x"].as_f64().unwrap());
    assert!(body_caret(core, 2, 4)["x"].as_f64().unwrap() > tail["x"].as_f64().unwrap());
    assert_eq!(core.document().sections[0].paragraphs[2].text, "가한나다");

    let saved = editor.prepare_save(NativeSaveFormat::Hwpx).unwrap();
    let reopened = DocumentCore::from_bytes(saved.bytes()).unwrap();
    assert_eq!(reopened.page_count(), 3);
    assert_eq!(
        reopened.document().sections[0].paragraphs[2].text,
        "가한나다"
    );
    let undone = editor.undo(edited.revision).unwrap();
    assert_eq!(undone.selection, initial_selection);
    let core = editor.session().document();
    assert_eq!(core.document().sections[0].paragraphs[2].text, "가나다");
    assert_eq!(body_caret(core, 2, 1), middle);
    editor.redo(undone.revision).unwrap();
    assert_eq!(body_caret(editor.session().document(), 2, 2), updated);
}

#[test]
fn middle_body_insert_that_wraps_matches_eager_layout() {
    // Measure a full line using the active fonts. Use only BMP Korean letters
    // so this stored line start is also the number of characters that fit.
    let probe = middle_body_core(&"가".repeat(120));
    let width = probe.document().sections[0].paragraphs[2].line_segs[1].text_start as usize;
    let text = "가".repeat(width);
    let mut local = middle_body_core(&text);
    let mut eager = middle_body_core(&text);
    let offset = width / 2;
    assert_eq!(
        local.document().sections[0].paragraphs[2].line_segs.len(),
        1
    );
    let following_before = body_caret(&local, 3, 0);
    body_caret(&local, 2, offset);

    let result: Value = serde_json::from_str(
        &local
            .replace_body_text_local_native(0, 2, offset, 0, "가")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(result["flowChanged"], true);
    assert!(result.get("affectedPageIndex").is_none());
    local.repaginate_if_needed();
    eager.insert_text_native(0, 2, offset, "가").unwrap();

    assert_eq!(local.page_count(), eager.page_count());
    assert_eq!(
        local.document().sections[0].paragraphs[2].line_segs.len(),
        2
    );
    let following = body_caret(&local, 3, 0);
    assert!(following["y"].as_f64().unwrap() > following_before["y"].as_f64().unwrap());
    assert_eq!(following, body_caret(&eager, 3, 0));
    assert_eq!(
        local.dump_page_items_json(None),
        eager.dump_page_items_json(None)
    );
    for page in 0..local.page_count() {
        assert_eq!(
            local.get_page_text_layout_native(page).unwrap(),
            eager.get_page_text_layout_native(page).unwrap()
        );
    }
}

#[test]
fn distinct_page_inserts_keep_prior_edits_and_the_other_warm_trees() {
    let mut core = middle_body_core("가나다");
    core.split_paragraph_native(0, 4, "Last page".len(), None)
        .unwrap();
    core.insert_text_native(0, 5, 0, "라마바").unwrap();
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), body_point(2, 1)).unwrap();
    let core = editor.session().document();
    let first = body_caret(core, 0, 2);
    let last = body_caret(core, 5, 3);
    let first_edit = editor.replace_selection(0, "한").unwrap();
    let middle = body_caret(editor.session().document(), 2, 4);
    editor
        .set_selection(first_edit.revision, body_point(5, 1))
        .unwrap();
    let second_edit = editor.replace_selection(first_edit.revision, "글").unwrap();
    assert_eq!(second_edit.selection, body_point(5, 2));
    let core = editor.session().document();
    perf_counters::reset_thread_page_tree_builds();
    assert_eq!(body_caret(core, 0, 2), first);
    assert_eq!(body_caret(core, 2, 4), middle);
    assert_eq!(perf_counters::thread_page_tree_builds(), 0);
    assert!(body_caret(core, 5, 4)["x"].as_f64().unwrap() > last["x"].as_f64().unwrap());
    assert_eq!(core.document().sections[0].paragraphs[2].text, "가한나다");
    assert_eq!(core.document().sections[0].paragraphs[5].text, "라글마바");
}

#[test]
fn middle_korean_preedit_updates_caret_and_commits_as_one_edit() {
    let initial = body_point(2, 1);
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(middle_body_core("가나다")),
        initial.clone(),
    )
    .unwrap();
    let before = body_caret(editor.session().document(), 2, 1);
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    for preedit in ["ㅎ", "하", "한"] {
        let preview = editor
            .update_composition(revision(&editor), id, preedit)
            .unwrap();
        assert!(preview.document_changed);
        assert!(!preview.history_changed);
        assert_eq!(preview.selection, body_point(2, 2));
        let core = editor.session().document();
        assert_eq!(core.page_count(), 3);
        assert_eq!(
            core.document().sections[0].paragraphs[2].text,
            format!("가{preedit}나다")
        );
        let current = body_caret(core, 2, 2);
        assert_eq!(current["pageIndex"], before["pageIndex"]);
        assert_eq!(current["y"], before["y"]);
    }
    assert!(!editor.can_undo());
    assert!(editor.prepare_save(NativeSaveFormat::Hwpx).is_err());
    let preview_revision = revision(&editor);
    let committed = editor.commit_composition(preview_revision, id).unwrap();
    assert_eq!(committed.revision, preview_revision);
    assert!(!committed.document_changed && committed.history_changed);
    let mut eager = middle_body_core("가나다");
    eager.insert_text_native(0, 2, 1, "한").unwrap();
    assert_eq!(
        body_caret(editor.session().document(), 2, 2),
        body_caret(&eager, 2, 2)
    );
    let undo = editor.undo(committed.revision).unwrap();
    assert_eq!(undo.selection, initial);
    assert!(!editor.can_undo());
    assert_eq!(body_caret(editor.session().document(), 2, 1), before);
}

#[test]
fn cancelling_middle_korean_preedit_restores_selection_and_layout() {
    let mut core = middle_body_core("가나다");
    core.apply_char_format_native(0, 2, 1, 2, r#"{"bold":true}"#)
        .unwrap();
    let initial = NativeTextSelection {
        anchor: position(2, 2),
        focus: position(2, 1),
    };
    let before = core.get_page_text_layout_native(1).unwrap();
    let middle = body_caret(&core, 2, 1);
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), initial.clone()).unwrap();
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    let preview = editor.update_composition(0, id, "ㅎ").unwrap();
    let core = editor.session().document();
    assert_eq!(core.document().sections[0].paragraphs[2].text, "가ㅎ다");
    assert_ne!(core.get_page_text_layout_native(1).unwrap(), before);
    let cancelled = editor.cancel_composition(preview.revision, id).unwrap();
    assert_eq!(cancelled.selection, initial);
    assert!(!cancelled.history_changed);
    assert!(!editor.can_undo());
    let core = editor.session().document();
    assert_eq!(core.get_page_text_layout_native(1).unwrap(), before);
    assert_eq!(body_caret(core, 2, 1), middle);
}

#[test]
fn middle_cell_insert_wraps_like_eager_edit_and_preserves_surrounding_content() {
    let table_core = || {
        let mut core = middle_body_core("가나다");
        core.split_paragraph_native(0, 2, 3, None).unwrap();
        let table: Value =
            serde_json::from_str(&core.create_table_native(0, 3, 0, 1, 2).unwrap()).unwrap();
        let paragraph = table["paraIdx"].as_u64().unwrap() as usize;
        let control = table["controlIdx"].as_u64().unwrap() as usize;
        core.insert_text_in_cell_native(0, paragraph, control, 0, 0, 0, "가나다")
            .unwrap();
        core.insert_text_in_cell_native(0, paragraph, control, 1, 0, 0, "이웃 칸")
            .unwrap();
        (core, paragraph, control)
    };
    let (core, paragraph, control) = table_core();
    let mut point = position(paragraph as u32, 1);
    point.cell_path.push(NativeCellPathEntry {
        control: control as u32,
        cell: 0,
        paragraph: 0,
    });
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(core),
        NativeTextSelection {
            anchor: point.clone(),
            focus: point.clone(),
        },
    )
    .unwrap();
    assert_eq!(
        table_at(&editor, &point).cells[0].paragraphs[0]
            .line_segs
            .len(),
        1
    );
    let insertion = "한글".repeat(45);
    let applied = editor.replace_selection(0, &insertion).unwrap();
    assert_eq!(applied.selection.focus.cell_path, point.cell_path);
    assert_eq!(applied.selection.focus.scalar_offset, 91);
    let table = table_at(&editor, &point);
    assert!(table.cells[0].paragraphs[0].line_segs.len() > 1);
    assert_eq!(table.cells[1].paragraphs[0].text, "이웃 칸");
    let edited = editor.session().document();
    assert_eq!(edited.document().sections[0].paragraphs[2].text, "가나다");

    let (mut eager, _, _) = table_core();
    eager
        .insert_text_in_cell_native(0, paragraph, control, 0, 0, 1, &insertion)
        .unwrap();
    assert_eq!(edited.page_count(), eager.page_count());
    for page in 0..edited.page_count() {
        assert_eq!(
            edited.get_page_text_layout_native(page).unwrap(),
            eager.get_page_text_layout_native(page).unwrap(),
        );
    }
}

#[test]
fn cross_paragraph_replacement_between_page_breaks_matches_eager_layout() {
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(middle_body_core("가나다")),
        NativeTextSelection {
            anchor: position(2, 1),
            focus: position(3, 3),
        },
    )
    .unwrap();
    let changed = editor.replace_selection(0, "한글").unwrap();
    assert_eq!(changed.selection, body_point(2, 3));
    let core = editor.session().document();
    assert_eq!(core.page_count(), 3);
    assert_eq!(
        core.document().sections[0].paragraphs[2].text,
        "가한글lowing line",
    );
    let mut eager = middle_body_core("가나다");
    eager.delete_range_native(0, 2, 1, 3, 3, None).unwrap();
    eager.insert_text_native(0, 2, 1, "한글").unwrap();
    assert_eq!(body_caret(core, 2, 3), body_caret(&eager, 2, 3));
    assert_eq!(
        core.dump_page_items_json(None),
        eager.dump_page_items_json(None)
    );
}

#[test]
fn issue_536_native_editor_replaces_one_cell_paragraph_and_restores_it() {
    let (mut editor, original) = cell_editor(false);
    let changed = editor.replace_selection(0, "한글").unwrap();
    let mut caret = original.focus.clone();
    caret.scalar_offset = 3;
    assert_eq!(changed.selection.anchor, caret);
    assert_eq!(changed.selection.focus, caret);
    assert!(changed.document_changed && changed.history_changed);
    let table = table_at(&editor, &caret);
    assert_eq!(table.cells[0].paragraphs[0].text, "가한글나");
    assert_eq!(table.cells[0].paragraphs[1].text, "다음 문단");
    assert_eq!(table.cells[1].paragraphs[0].text, "이웃 칸");

    assert!(matches!(
        editor.replace_selection(0, "늦은 입력"),
        Err(NativeHostError::StaleRevision { .. })
    ));
    editor.undo(changed.revision).unwrap();
    assert_eq!(
        table_at(&editor, &caret).cells[0].paragraphs[0].text,
        "가😀나"
    );
    assert_eq!(editor.selection(), &original);
    editor.redo(revision(&editor)).unwrap();
    assert_eq!(
        table_at(&editor, &caret).cells[0].paragraphs[0].text,
        "가한글나"
    );

    editor.replace_selection(revision(&editor), "😀").unwrap();
    assert_eq!(
        table_at(&editor, &caret).cells[0].paragraphs[0].text,
        "가한글😀나"
    );
    let mut after_insert = caret.clone();
    after_insert.scalar_offset += 1;
    editor
        .set_selection(
            revision(&editor),
            NativeTextSelection {
                anchor: caret.clone(),
                focus: after_insert,
            },
        )
        .unwrap();
    editor.replace_selection(revision(&editor), "").unwrap();
    assert_eq!(
        table_at(&editor, &caret).cells[0].paragraphs[0].text,
        "가한글나"
    );
}

#[test]
fn issue_536_native_editor_keeps_protected_cells_read_only() {
    let (mut editor, selection) = cell_editor(true);
    let mut sibling = selection.focus.clone();
    sibling.cell_path[0].cell = 1;
    assert!(matches!(
        editor.set_selection(
            0,
            NativeTextSelection {
                anchor: selection.anchor.clone(),
                focus: sibling
            }
        ),
        Err(NativeHostError::Unsupported(_))
    ));
    let mut next_paragraph = selection.focus.clone();
    next_paragraph.cell_path[0].paragraph = 1;
    let across_paragraphs = NativeTextSelection {
        anchor: selection.anchor.clone(),
        focus: next_paragraph,
    };
    let selected = editor.set_selection(0, across_paragraphs.clone()).unwrap();
    assert_eq!(selected.selection, across_paragraphs);
    assert!(!selected.document_changed && !selected.history_changed);
    assert_eq!(editor.copy_selection(0).unwrap().plain_text, "나\n다");
    assert!(matches!(
        editor.cut_selection(0),
        Err(NativeHostError::Unsupported(_))
    ));
    assert!(matches!(
        editor.replace_selection(0, "한"),
        Err(NativeHostError::Unsupported(_))
    ));
    editor.set_selection(0, selection.clone()).unwrap();
    let mut invalid = selection.clone();
    invalid.anchor.scalar_offset = 4;
    assert!(matches!(
        editor.set_selection(0, invalid),
        Err(NativeHostError::InvalidArgument(_))
    ));
    let mut caption = selection.focus.clone();
    caption.cell_path[0].cell = 65_534;
    assert!(matches!(
        editor.set_selection(
            0,
            NativeTextSelection {
                anchor: caption.clone(),
                focus: caption,
            }
        ),
        Err(NativeHostError::Unsupported(_))
    ));

    for result in [
        editor.replace_selection(0, "한"),
        editor
            .execute_command(0, NativeEditCommand::SplitParagraph {})
            .map(|result| result.outcome),
        editor.begin_composition(0),
        editor.paste_text(0, "새 내용"),
        editor.paste_text(0, "새\n내용"),
        editor.paste_html(0, "<p>새 내용</p>"),
    ] {
        assert!(matches!(result, Err(NativeHostError::Unsupported(_))));
    }
    let copied = editor.copy_selection(0).unwrap();
    assert_eq!(copied.plain_text, "😀");
    assert_eq!(copied.html, None);
    assert!(matches!(
        editor.cut_selection(0),
        Err(NativeHostError::Unsupported(_))
    ));
    assert!(matches!(
        editor.ime_context(0),
        Err(NativeHostError::Unsupported(_))
    ));
    assert_eq!(editor.selection(), &selection);
    assert_eq!(revision(&editor), 0);
    assert!(!editor.can_undo() && !editor.can_redo());
    let table = table_at(&editor, &selection.focus);
    assert!(table.cells[0].cell_protect());
    assert_eq!(table.cells[0].paragraphs[0].text, "가😀나");
    assert_eq!(table.cells[0].paragraphs[1].text, "다음 문단");
    assert_eq!(table.cells[1].paragraphs[0].text, "이웃 칸");
}

#[test]
fn issue_536_native_editor_rejects_writes_through_a_protected_nested_cell_ancestor() {
    let bytes = include_bytes!("../../samples/issue5599_oracle/3191107_leave_request_form.hwpx");
    let point = NativeTextPosition {
        section: 0,
        paragraph: 1,
        scalar_offset: 0,
        cell_path: vec![
            NativeCellPathEntry {
                control: 0,
                cell: 1,
                paragraph: 1,
            },
            NativeCellPathEntry {
                control: 0,
                cell: 5,
                paragraph: 0,
            },
        ],
        inline_affinity: 0,
    };
    let selection = NativeTextSelection {
        anchor: point.clone(),
        focus: point.clone(),
    };

    for lock_outer_table in [false, true] {
        let mut core = DocumentCore::from_bytes(bytes).unwrap();
        let mut document = core.document().clone();
        let Control::Table(outer) = &mut document.sections[0].paragraphs[1].controls[0] else {
            panic!("missing outer table");
        };
        if lock_outer_table {
            outer.common.locked = true;
        } else {
            outer.cells[1].set_cell_protect(true);
        }
        let Control::Table(inner) = &outer.cells[1].paragraphs[1].controls[0] else {
            panic!("missing applicant table");
        };
        assert!(!inner.common.locked);
        assert!(!inner.cells[5].cell_protect());
        assert!(inner.cells[5].paragraphs[0].text.is_empty());
        core.set_document(document);

        let mut editor =
            NativeEditor::new(NativeDocumentSession::from_core(core), selection.clone())
                .expect("a protected cell permits read-only selection");
        assert!(matches!(
            editor.replace_selection(0, "1991.07.23"),
            Err(NativeHostError::Unsupported(_))
        ));
        assert!(matches!(
            editor.execute_command(
                0,
                NativeEditCommand::SetParagraphAlignment {
                    alignment: NativeParagraphAlignment::Right,
                },
            ),
            Err(NativeHostError::Unsupported(_))
        ));
        assert!(matches!(
            editor.begin_composition(0),
            Err(NativeHostError::Unsupported(_))
        ));
        assert_eq!(editor.selection(), &selection);
        assert_eq!(revision(&editor), 0);
        assert!(!editor.can_undo() && !editor.can_redo());
        let outer = table_at(&editor, &point);
        let Control::Table(inner) = &outer.cells[1].paragraphs[1].controls[0] else {
            panic!("missing applicant table");
        };
        assert!(inner.cells[5].paragraphs[0].text.is_empty());
    }
}

#[test]
fn issue_536_native_editor_ime_commits_one_undo_without_reinserting() {
    let mut editor = editor("");
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    for preedit in ["ㄱ", "가", "각", "각😀"] {
        let result = editor
            .update_composition(revision(&editor), id, preedit)
            .unwrap();
        assert!(result.document_changed);
        assert!(!result.history_changed);
        assert!(!editor.can_undo());
        assert_eq!(text(&editor), preedit);
    }
    let final_revision = revision(&editor);
    let committed = editor.commit_composition(final_revision, id).unwrap();
    assert_eq!(committed.revision, final_revision);
    assert!(!committed.document_changed);
    assert!(committed.history_changed);
    assert_eq!(text(&editor), "각😀");
    editor.undo(final_revision).unwrap();
    assert_eq!(text(&editor), "");
    assert!(!editor.can_undo());
    editor.redo(revision(&editor)).unwrap();
    assert_eq!(text(&editor), "각😀");
}

#[test]
fn issue_536_native_editor_cancel_restores_selection_and_formatting() {
    let mut core = core_with_text("가😀나다");
    core.apply_char_format_native(0, 0, 1, 3, r#"{"bold":true}"#)
        .unwrap();
    let before = serde_json::to_value(&core.document().sections[0].paragraphs[0]).unwrap();
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), selection(1, 3)).unwrap();
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    editor.update_composition(0, id, "한").unwrap();
    assert_eq!(text(&editor), "가한다");
    let cancelled = editor.cancel_composition(revision(&editor), id).unwrap();
    assert!(cancelled.document_changed);
    assert!(!cancelled.history_changed);
    assert_eq!(editor.selection(), &selection(1, 3));
    let restored =
        serde_json::to_value(&editor.session().document().document().sections[0].paragraphs[0])
            .unwrap();
    assert_eq!(
        restored, before,
        "cancel must restore metadata, not merely reinsert text"
    );
    assert!(!editor.can_undo());
}

#[test]
fn issue_536_native_editor_focus_loss_requires_explicit_commit_or_cancel() {
    let mut editor = editor("");
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    editor.update_composition(0, id, "가").unwrap();
    editor
        .focus_lost(revision(&editor), NativeCompositionFocusLoss::Cancel)
        .unwrap();
    assert_eq!(text(&editor), "");
    assert!(!editor.can_undo());
    let id = editor
        .begin_composition(revision(&editor))
        .unwrap()
        .composition_id
        .unwrap();
    editor
        .update_composition(revision(&editor), id, "나")
        .unwrap();
    editor
        .focus_lost(revision(&editor), NativeCompositionFocusLoss::Commit)
        .unwrap();
    assert_eq!(text(&editor), "나");
    assert!(editor.can_undo());
}

#[test]
fn issue_536_native_editor_noop_and_cancel_preserve_redo() {
    let mut editor = editor("가");
    editor.replace_selection(0, "나").unwrap();
    editor.undo(revision(&editor)).unwrap();
    assert!(editor.can_redo());
    let before = revision(&editor);
    let noop = editor.replace_selection(before, "").unwrap();
    assert_eq!(noop.revision, before);
    assert!(!noop.history_changed && !noop.document_changed);
    editor.set_selection(before, selection(0, 1)).unwrap();
    editor.replace_selection(before, "가").unwrap();
    assert!(
        editor.can_redo(),
        "identical selection replacement preserves redo"
    );
    let id = editor
        .begin_composition(before)
        .unwrap()
        .composition_id
        .unwrap();
    editor.update_composition(before, id, "ㄴ").unwrap();
    editor.cancel_composition(revision(&editor), id).unwrap();
    assert!(editor.can_redo());
    editor.redo(revision(&editor)).unwrap();
    assert_eq!(text(&editor), "나가");
    editor.undo(revision(&editor)).unwrap();
    editor.replace_selection(revision(&editor), "다").unwrap();
    assert!(
        !editor.can_redo(),
        "a committed new edit discards the old future"
    );
}

#[test]
fn issue_536_native_editor_ime_returning_to_original_does_not_record_history() {
    let mut editor = editor("가");
    editor.replace_selection(0, "나").unwrap();
    editor.undo(revision(&editor)).unwrap();
    editor
        .set_selection(revision(&editor), selection(0, 1))
        .unwrap();
    let id = editor
        .begin_composition(revision(&editor))
        .unwrap()
        .composition_id
        .unwrap();
    editor
        .update_composition(revision(&editor), id, "다")
        .unwrap();
    editor
        .update_composition(revision(&editor), id, "가")
        .unwrap();
    let result = editor.commit_composition(revision(&editor), id).unwrap();
    assert!(!result.document_changed && !result.history_changed);
    assert_eq!(text(&editor), "가");
    assert!(editor.can_redo());
}

#[test]
fn issue_536_native_editor_stale_revision_rejects_before_state_changes() {
    let mut editor = editor("");
    editor.replace_selection(0, "가").unwrap();
    let live_revision = revision(&editor);
    for result in [
        editor.set_selection(0, selection(0, 0)),
        editor.replace_selection(0, "나"),
        editor.begin_composition(0),
        editor.undo(0),
        editor.redo(0),
        editor.clear_history(0),
    ] {
        assert!(
            matches!(result, Err(NativeHostError::StaleRevision { expected: 0, actual }) if actual == live_revision)
        );
    }
    assert_eq!(text(&editor), "가");
    assert_eq!(editor.selection(), &selection(1, 1));
    assert!(editor.can_undo());
    let id = editor
        .begin_composition(live_revision)
        .unwrap()
        .composition_id
        .unwrap();
    assert!(editor.update_composition(0, id, "나").is_err());
    assert!(editor.commit_composition(0, id).is_err());
    assert!(editor.cancel_composition(0, id).is_err());
    assert_eq!(editor.composition_id(), Some(id));
    assert_eq!(text(&editor), "가");
}

#[test]
fn issue_536_native_editor_rejects_late_ime_events_without_revision_change() {
    let mut editor = editor("");
    let old = editor.begin_composition(0).unwrap().composition_id.unwrap();
    editor.cancel_composition(0, old).unwrap();
    let current = editor.begin_composition(0).unwrap().composition_id.unwrap();
    assert_ne!(old, current);
    assert!(editor.update_composition(0, old, "가").is_err());
    assert!(editor.commit_composition(0, old).is_err());
    assert!(editor.cancel_composition(0, old).is_err());
    assert_eq!(editor.composition_id(), Some(current));
    assert_eq!(revision(&editor), 0);
    assert_eq!(text(&editor), "");
}

#[test]
fn issue_536_native_editor_rejects_invalid_ranges_cells_and_control_input() {
    let mut editor = editor("😀");
    assert!(matches!(
        editor.set_selection(0, selection(2, 2)),
        Err(NativeHostError::InvalidArgument(_))
    ));
    let mut cell = selection(0, 0);
    cell.anchor.cell_path.push(NativeCellPathEntry {
        control: 0,
        cell: 0,
        paragraph: 0,
    });
    assert!(matches!(
        editor.set_selection(0, cell),
        Err(NativeHostError::Unsupported(_))
    ));
    for input in ["\n", "\r", "\t", "\0"] {
        assert!(matches!(
            editor.replace_selection(0, input),
            Err(NativeHostError::Unsupported(_))
        ));
    }
    assert_eq!(revision(&editor), 0);
    assert_eq!(text(&editor), "😀");
    assert!(!editor.can_undo());
}

#[test]
fn issue_536_native_editor_cross_paragraph_replacement_is_one_action() {
    let mut core = core_with_text("가나다라마");
    core.split_paragraph_native(0, 0, 2, None).unwrap();
    let range = NativeTextSelection {
        anchor: position(0, 1),
        focus: position(1, 2),
    };
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), range.clone()).unwrap();
    editor.replace_selection(0, "😀").unwrap();
    assert_eq!(text(&editor), "가😀마");
    assert_eq!(
        editor.session().document().document().sections[0]
            .paragraphs
            .len(),
        1
    );
    editor.undo(revision(&editor)).unwrap();
    let document = editor.session().document().document();
    assert_eq!(document.sections[0].paragraphs[0].text, "가나");
    assert_eq!(document.sections[0].paragraphs[1].text, "다라마");
    assert_eq!(editor.selection(), &range);
}

#[test]
fn issue_536_native_editor_semantic_middle_paragraph_is_replaced_whole_and_restored() {
    let mut table = Table::default();
    table.common.treat_as_char = false;
    for control in [
        Control::Table(Box::new(table)),
        Control::Bookmark(Default::default()),
    ] {
        let mut core = core_with_text("ABC");
        core.split_paragraph_native(0, 0, 2, None).unwrap();
        core.split_paragraph_native(0, 0, 1, None).unwrap();
        let mut document = core.document().clone();
        document.sections[0].paragraphs[1].controls.push(control);
        core.set_document(document);
        let mut editor =
            NativeEditor::new(NativeDocumentSession::from_core(core), selection(0, 0)).unwrap();
        let range = NativeTextSelection {
            anchor: position(2, 0),
            focus: position(0, 1),
        };
        editor
            .set_selection(revision(&editor), range.clone())
            .unwrap();
        let before = format!("{:?}", editor.session().document().document());
        let body = |editor: &NativeEditor| {
            let paragraphs = &editor.session().document().document().sections[0].paragraphs;
            let markers = paragraphs
                .iter()
                .flat_map(|paragraph| &paragraph.controls)
                .filter(|control| matches!(control, Control::Table(_) | Control::Bookmark(_)))
                .count();
            let texts: Vec<_> = paragraphs.iter().map(|p| p.text.clone()).collect();
            (texts, markers)
        };
        for (replacement, expected) in [("", "AC"), ("가😀", "A가😀C")] {
            editor
                .replace_selection(revision(&editor), replacement)
                .unwrap();
            assert_eq!(body(&editor), (vec![expected.to_string()], 0));
            editor.undo(revision(&editor)).unwrap();
            assert_eq!(
                format!("{:?}", editor.session().document().document()),
                before
            );
            assert_eq!(editor.selection(), &range);
        }
        let id = editor
            .begin_composition(revision(&editor))
            .unwrap()
            .composition_id
            .unwrap();
        editor
            .update_composition(revision(&editor), id, "가")
            .unwrap();
        assert_eq!(body(&editor), (vec!["A가C".to_string()], 0));
        editor.cancel_composition(revision(&editor), id).unwrap();
        assert_eq!(
            format!("{:?}", editor.session().document().document()),
            before
        );
        assert_eq!(editor.selection(), &range);
    }
}

#[test]
fn issue_536_native_editor_semantic_selection_and_identical_noops_preserve_redo() {
    let mut core = core_with_text("AB");
    core.split_paragraph_native(0, 0, 1, None).unwrap();
    let mut document = core.document().clone();
    document.sections[0].paragraphs[1]
        .controls
        .push(Control::Bookmark(Default::default()));
    core.set_document(document);
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), selection(0, 0)).unwrap();
    editor.replace_selection(0, "x").unwrap();
    editor.undo(revision(&editor)).unwrap();
    let live_revision = revision(&editor);
    let range = NativeTextSelection {
        anchor: position(1, 0),
        focus: position(1, 1),
    };
    editor.set_selection(live_revision, range.clone()).unwrap();
    let before = format!("{:?}", editor.session().document().document());
    let noop = editor.replace_selection(live_revision, "B").unwrap();
    assert!(!noop.document_changed && !noop.history_changed);
    assert_eq!(noop.selection.anchor, position(1, 1));
    assert_eq!(noop.selection.focus, position(1, 1));
    editor.set_selection(live_revision, range.clone()).unwrap();
    let id = editor
        .begin_composition(live_revision)
        .unwrap()
        .composition_id
        .unwrap();
    let preview = editor.update_composition(live_revision, id, "B").unwrap();
    assert!(!preview.document_changed && !preview.history_changed);
    let committed = editor.commit_composition(live_revision, id).unwrap();
    assert!(!committed.document_changed && !committed.history_changed);
    assert_eq!(
        format!("{:?}", editor.session().document().document()),
        before
    );
    assert_eq!(revision(&editor), live_revision);
    assert!(editor.can_redo());
    assert!(!editor.can_undo());
}

#[test]
fn issue_536_native_editor_long_preedit_uses_normal_edit_path() {
    let mut editor = editor("");
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    let preedit = "가나다라마바사아자차😀";
    editor.update_composition(0, id, preedit).unwrap();
    assert_eq!(text(&editor), preedit);
    assert_eq!(editor.selection(), &selection(11, 11));
    editor.cancel_composition(revision(&editor), id).unwrap();
    assert_eq!(text(&editor), "");
}

#[test]
fn issue_536_native_editor_history_evicts_oldest_and_releases_resources() {
    let session = NativeDocumentSession::from_core(core_with_text(""));
    let mut editor = NativeEditor::with_history_capacity(session, selection(0, 0), 2).unwrap();
    for _ in 0..110 {
        editor.replace_selection(revision(&editor), "가").unwrap();
    }
    for _ in 0..2 {
        editor.undo(revision(&editor)).unwrap();
    }
    assert!(!editor.can_undo());
    assert_eq!(text(&editor).chars().count(), 108);
    for _ in 0..2 {
        editor.redo(revision(&editor)).unwrap();
    }
    assert_eq!(text(&editor).chars().count(), 110);
    for _ in 0..110 {
        editor.replace_selection(revision(&editor), "나").unwrap();
        editor.clear_history(revision(&editor)).unwrap();
    }
    assert!(!editor.can_undo());
    let selection = editor.selection().clone();
    let session = match editor.into_session() {
        Ok(session) => session,
        Err(_) => panic!("no active composition"),
    };
    // A leaking discard path would leave too few slots for this maximum capacity.
    assert!(NativeEditor::with_history_capacity(
        session,
        selection,
        (DocumentCore::MAX_SNAPSHOTS - 2) / 2
    )
    .is_ok());
}

#[test]
fn issue_536_native_editor_full_history_keeps_composition_and_undo_snapshots_live() {
    let session = NativeDocumentSession::from_core(core_with_text(""));
    let capacity = (DocumentCore::MAX_SNAPSHOTS - 2) / 2;
    let mut editor =
        NativeEditor::with_history_capacity(session, selection(0, 0), capacity).unwrap();
    for _ in 0..capacity {
        editor.replace_selection(revision(&editor), "가").unwrap();
    }
    let id = editor
        .begin_composition(revision(&editor))
        .unwrap()
        .composition_id
        .unwrap();
    for value in ["ㄴ", "나", "난"] {
        editor
            .update_composition(revision(&editor), id, value)
            .unwrap();
    }
    editor.cancel_composition(revision(&editor), id).unwrap();
    for _ in 0..capacity {
        editor.undo(revision(&editor)).unwrap();
    }
    assert_eq!(text(&editor), "");
    assert!(!editor.can_undo());
    for _ in 0..capacity {
        editor.redo(revision(&editor)).unwrap();
    }
    assert_eq!(text(&editor).chars().count(), capacity);
    let id = editor
        .begin_composition(revision(&editor))
        .unwrap()
        .composition_id
        .unwrap();
    editor
        .update_composition(revision(&editor), id, "나")
        .unwrap();
    editor.commit_composition(revision(&editor), id).unwrap();
    for _ in 0..capacity {
        editor.undo(revision(&editor)).unwrap();
    }
    assert_eq!(
        text(&editor),
        "가",
        "only the oldest committed entry is evicted"
    );
}

#[test]
fn issue_536_native_editor_preserves_preexisting_snapshot_reservation() {
    let mut core = core_with_text("");
    core.save_snapshot_native();
    let session = NativeDocumentSession::from_core(core);
    let available = (DocumentCore::MAX_SNAPSHOTS - 3) / 2;
    let mut editor =
        NativeEditor::with_history_capacity(session, selection(0, 0), available).unwrap();
    for _ in 0..available {
        editor.replace_selection(revision(&editor), "가").unwrap();
    }
    let selected = editor.selection().clone();
    let session = match editor.into_session() {
        Ok(session) => session,
        Err(_) => panic!("no active composition"),
    };
    assert!(matches!(
        NativeEditor::with_history_capacity(session, selected, available + 1),
        Err(NativeHostError::LimitExceeded(_))
    ));
}

#[test]
fn issue_536_native_editor_active_composition_prevents_history_and_session_transfer() {
    let mut editor = editor("");
    let id = editor.begin_composition(0).unwrap().composition_id.unwrap();
    assert!(editor.set_selection(0, selection(0, 0)).is_err());
    assert!(editor.replace_selection(0, "가").is_err());
    assert!(editor.begin_composition(0).is_err());
    assert!(editor.undo(0).is_err());
    assert!(editor.redo(0).is_err());
    assert!(editor.clear_history(0).is_err());
    let mut editor = match editor.into_session() {
        Err(editor) => *editor,
        Ok(_) => panic!("composition must be resolved explicitly"),
    };
    editor.cancel_composition(0, id).unwrap();
    assert!(editor.into_session().is_ok());
}

#[test]
fn issue_536_native_editor_does_not_treat_an_existing_batch_as_a_transaction() {
    let mut core = core_with_text("");
    core.begin_batch_native().unwrap();
    assert!(matches!(
        NativeEditor::new(NativeDocumentSession::from_core(core), selection(0, 0)),
        Err(NativeHostError::Unsupported(_))
    ));
}

#[test]
fn issue_536_native_editor_failed_begin_keeps_viewer_and_allows_retry() {
    let session = NativeDocumentSession::from_core(core_with_text("가😀"));
    let failed = match NativeEditor::try_new(session, selection(3, 3)) {
        Err(failed) => failed,
        Ok(_) => panic!("out-of-range selection must reject editing"),
    };
    let (session, error) = *failed;
    assert!(matches!(error, NativeHostError::InvalidArgument(_)));
    assert_eq!(session.revision(), 0);
    assert_eq!(
        session.document().document().sections[0].paragraphs[0].text,
        "가😀"
    );
    assert!(session.document().get_cursor_rect_native(0, 0, 0).is_ok());
    let mut editor = match NativeEditor::try_new(session, selection(2, 2)) {
        Ok(editor) => editor,
        Err(_) => panic!("the returned viewer session must remain usable"),
    };
    editor.replace_selection(0, "나").unwrap();
    assert_eq!(text(&editor), "가😀나");
}

#[test]
fn issue_536_native_editor_inline_first_paragraph_keeps_viewer_open() {
    use rhwp::model::control::Control;

    let mut core = core_with_text("");
    core.create_table_native(0, 0, 0, 1, 1).unwrap();
    let (paragraph, control) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(p, host)| {
            host.controls
                .iter()
                .position(|c| matches!(c, Control::Table(_)))
                .map(|c| (p, c))
        })
        .unwrap();
    core.set_table_properties_native(0, paragraph, control, r#"{"treatAsChar":true}"#)
        .unwrap();
    let paragraph = paragraph as u32;
    let before = serde_json::to_value(&core.document().sections[0].paragraphs).unwrap();
    let session = NativeDocumentSession::from_core(core);
    let at_object = NativeTextSelection {
        anchor: position(paragraph, 0),
        focus: position(paragraph, 0),
    };
    let mut missing = at_object.clone();
    missing.focus.inline_affinity = 2;
    let (session, error) = match NativeEditor::try_new(session, missing) {
        Err(failed) => *failed,
        Ok(_) => panic!("a single inline object has no second slot"),
    };
    assert!(matches!(error, NativeHostError::InvalidArgument(_)));
    assert_eq!(session.revision(), 0);
    assert_eq!(
        serde_json::to_value(&session.document().document().sections[0].paragraphs).unwrap(),
        before
    );
    let table_paragraphs = |core: &DocumentCore| {
        core.document().sections[0]
            .paragraphs
            .iter()
            .enumerate()
            .flat_map(|(p, paragraph)| {
                paragraph.controls.iter().filter_map(move |control| {
                    if let Control::Table(table) = control {
                        assert!(table.common.treat_as_char);
                        Some(p)
                    } else {
                        None
                    }
                })
            })
            .collect::<Vec<_>>()
    };
    // Both valid sides can start an editor on this first paragraph. Enter must
    // leave the table on the same side of the break, including after saving.
    let mut editor = NativeEditor::new(session, at_object.clone()).unwrap();
    for affinity in [0, 1] {
        let mut edge = at_object.focus.clone();
        edge.inline_affinity = affinity;
        let caret = NativeTextSelection {
            anchor: edge.clone(),
            focus: edge,
        };
        editor
            .set_selection(revision(&editor), caret.clone())
            .unwrap();
        let outcome = editor
            .execute_command(revision(&editor), NativeEditCommand::SplitParagraph {})
            .unwrap()
            .outcome;
        assert_eq!(outcome.selection.focus, position(paragraph + 1, 0));
        let expected = (paragraph + u32::from(affinity == 0)) as usize;
        assert_eq!(table_paragraphs(editor.session().document()), [expected]);
        for format in [
            rhwp::native_host::save::NativeSaveFormat::Hwp,
            rhwp::native_host::save::NativeSaveFormat::Hwpx,
        ] {
            let saved = editor.prepare_save(format).unwrap();
            let reopened = DocumentCore::from_bytes(saved.bytes()).unwrap();
            assert_eq!(table_paragraphs(&reopened), [expected]);
        }
        assert_eq!(editor.undo(outcome.revision).unwrap().selection, caret);
        assert_eq!(
            table_paragraphs(editor.session().document()),
            [paragraph as usize]
        );
        assert!(!editor.can_undo());

        let inserted = editor
            .execute_command(
                revision(&editor),
                NativeEditCommand::InsertEquation {
                    script: "x".into(),
                    font_size: None,
                    inline: false,
                    color: None,
                },
            )
            .unwrap()
            .outcome;
        let equation_paragraph = paragraph + affinity;
        let hosts = &editor.session().document().document().sections[0].paragraphs;
        assert!(hosts[equation_paragraph as usize]
            .controls
            .iter()
            .any(|control| matches!(control, Control::Equation(_))));
        assert_eq!(table_paragraphs(editor.session().document()), [expected]);
        assert_eq!(
            inserted.selection.focus,
            position(equation_paragraph + 1, 0)
        );
        assert_eq!(editor.undo(inserted.revision).unwrap().selection, caret);
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn issue_536_native_editor_font_changes_preserve_history_and_reject_preedit() {
    use rhwp::renderer::font_environment::FontEnvironment;
    let mut editor = editor("가");
    editor.replace_selection(0, "나").unwrap();
    let environment =
        FontEnvironment::from_json(r#"{"id":"native-editor-fonts","substitutions":{}}"#).unwrap();
    assert!(editor
        .set_font_sources(revision(&editor), &[], Some(environment.clone()))
        .unwrap());
    assert!(editor.can_undo());
    editor.undo(revision(&editor)).unwrap();
    assert_eq!(
        editor.session().document().font_environment(),
        Some(&environment)
    );
    editor.redo(revision(&editor)).unwrap();
    assert_eq!(
        editor.session().document().font_environment(),
        Some(&environment)
    );
    let composition = editor
        .begin_composition(revision(&editor))
        .unwrap()
        .composition_id
        .unwrap();
    assert!(editor
        .set_font_sources(revision(&editor), &[], None)
        .is_err());
    editor
        .cancel_composition(revision(&editor), composition)
        .unwrap();
    assert_eq!(editor.session().font_generation(), 1);
}

fn paragraph_state(editor: &NativeEditor) -> (String, String, String, String) {
    let core = editor.session().document();
    let paragraph = &core.document().sections[0].paragraphs[0];
    (
        paragraph.text.clone(),
        format!("{:?}", paragraph.char_shapes),
        format!("{:?}", paragraph.line_segs),
        core.render_page_svg_native(0).unwrap(),
    )
}

fn compose(editor: &mut NativeEditor, steps: &[&str]) {
    let revision = editor.session().revision();
    let id = editor
        .begin_composition(revision)
        .unwrap()
        .composition_id
        .unwrap();
    for step in steps {
        let revision = editor.session().revision();
        editor.update_composition(revision, id, step).unwrap();
    }
    let revision = editor.session().revision();
    editor.commit_composition(revision, id).unwrap();
}

#[test]
fn issue_536_native_editor_collapsed_composition_matches_typed_text() {
    let base = "가나다 라마바사";
    let mut composed = NativeEditor::new(
        NativeDocumentSession::from_core(core_with_text(base)),
        body_point(0, 3),
    )
    .unwrap();
    compose(&mut composed, &["ㅎ", "하", "한"]);
    // Shrinking to an empty preview and growing again reuses the same span.
    compose(&mut composed, &["ㄱ", "", "ㄱ", "그", "글"]);

    let mut typed = NativeEditor::new(
        NativeDocumentSession::from_core(core_with_text(base)),
        body_point(0, 3),
    )
    .unwrap();
    let revision = typed.session().revision();
    typed.replace_selection(revision, "한").unwrap();
    let revision = typed.session().revision();
    typed.replace_selection(revision, "글").unwrap();

    assert_eq!(paragraph_state(&composed), paragraph_state(&typed));
    assert_eq!(composed.selection(), &body_point(0, 5));

    for _ in 0..2 {
        let revision = composed.session().revision();
        composed.undo(revision).unwrap();
    }
    assert_eq!(
        composed.session().document().document().sections[0].paragraphs[0].text,
        base
    );
}

#[test]
fn issue_536_native_editor_cancelled_collapsed_composition_restores_text() {
    let base = "가나다";
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(core_with_text(base)),
        body_point(0, 1),
    )
    .unwrap();
    let original = paragraph_state(&editor);
    let revision = editor.session().revision();
    let id = editor
        .begin_composition(revision)
        .unwrap()
        .composition_id
        .unwrap();
    for step in ["ㅎ", "하", "한"] {
        let revision = editor.session().revision();
        editor.update_composition(revision, id, step).unwrap();
    }
    assert_eq!(
        editor.session().document().document().sections[0].paragraphs[0].text,
        "가한나다"
    );
    let revision = editor.session().revision();
    editor.cancel_composition(revision, id).unwrap();
    assert_eq!(paragraph_state(&editor), original);
    assert!(!editor.can_undo());
}

#[test]
fn issue_536_native_editor_cleared_or_cancelled_preedit_restores_page_layout() {
    use rhwp::native_host::editor::ime_edit::{NativeImeEdit, NativeImeReplacement};

    let bytes = include_bytes!("../../samples/3-11월_실전_통합_2022.hwp");
    let session = NativeDocumentSession::open_bytes(bytes, None).unwrap();
    let selection = body_point(119, 3);
    let page = body_caret(session.document(), 119, 3)["pageIndex"]
        .as_u64()
        .expect("the preedit target must be on a rendered page") as u32;
    let mut editor = NativeEditor::new(session, selection.clone()).unwrap();
    let layout = |editor: &NativeEditor| {
        editor
            .session()
            .document()
            .get_page_text_layout_native(page)
            .unwrap()
    };
    let original = layout(&editor);
    let assert_restored = |editor: &NativeEditor, step| {
        assert!(
            layout(editor) == original,
            "page text layout changed after {step}"
        );
        assert_eq!(editor.selection(), &selection, "{step}");
        assert!(!editor.can_undo(), "{step}");
    };
    let begin = |editor: &mut NativeEditor| {
        let id = editor
            .begin_composition(revision(editor))
            .unwrap()
            .composition_id
            .unwrap();
        for step in ["ㅎ", "하", "한"] {
            editor
                .update_composition(revision(editor), id, step)
                .unwrap();
        }
        assert!(layout(editor) != original, "preview must change the page");
        id
    };

    let id = begin(&mut editor);
    editor.cancel_composition(revision(&editor), id).unwrap();
    assert_restored(&editor, "cancellation");

    let id = begin(&mut editor);
    editor
        .update_composition(revision(&editor), id, "")
        .unwrap();
    assert_restored(&editor, "empty preview");
    editor
        .update_composition(revision(&editor), id, "한")
        .unwrap();
    assert!(layout(&editor) != original, "preview must grow again");
    editor.cancel_composition(revision(&editor), id).unwrap();
    assert_restored(&editor, "cancellation after preview regrowth");

    let id = begin(&mut editor);
    let context = editor.ime_edit_context(revision(&editor)).unwrap();
    editor
        .apply_ime_edit(
            revision(&editor),
            &context,
            NativeImeEdit::Continue {
                replacement: NativeImeReplacement {
                    range: context.preedit.unwrap(),
                    text: String::new(),
                },
                selection: None,
            },
        )
        .unwrap();
    assert_restored(&editor, "empty atomic preview");
    editor.cancel_composition(revision(&editor), id).unwrap();
    assert_restored(&editor, "cancellation after an empty atomic preview");
}

#[test]
fn issue_536_native_editor_consecutive_edits_share_baselines_across_eviction() {
    let mut editor = NativeEditor::with_history_capacity(
        NativeDocumentSession::from_core(core_with_text("ab")),
        body_point(0, 1),
        2,
    )
    .unwrap();
    for text in ["1", "2", "3"] {
        let revision = editor.session().revision();
        editor.replace_selection(revision, text).unwrap();
    }
    // A composition after typing also starts from the shared typing snapshot.
    compose(&mut editor, &["ㄱ", "가"]);
    let text = |editor: &NativeEditor| {
        editor.session().document().document().sections[0].paragraphs[0]
            .text
            .clone()
    };
    assert_eq!(text(&editor), "a123가b");

    // Only the newest two actions remain. Evicting older entries must keep the
    // snapshot that the oldest retained entry shares as its baseline.
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
    assert_eq!(text(&editor), "a123b");
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
    assert_eq!(text(&editor), "a12b");
    assert!(!editor.can_undo());

    let revision = editor.session().revision();
    editor.redo(revision).unwrap();
    let revision = editor.session().revision();
    editor.redo(revision).unwrap();
    assert_eq!(text(&editor), "a123가b");

    // A new edit after redo shares the redo target snapshot and remains undoable.
    let revision = editor.session().revision();
    editor.replace_selection(revision, "4").unwrap();
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
    assert_eq!(text(&editor), "a123가b");
}

fn all_pages_svg(editor: &NativeEditor) -> Vec<String> {
    let core = editor.session().document();
    (0..core.page_count())
        .map(|page| core.render_page_svg_native(page).unwrap())
        .collect()
}

#[test]
fn issue_536_native_editor_text_undo_restores_every_page_of_a_multi_section_document() {
    let bytes = include_bytes!("../../samples/exam_kor.hwp");
    let session = NativeDocumentSession::open_bytes(bytes, None).unwrap();
    let sections = session.document().document().sections.len();
    assert!(
        sections > 2,
        "the sample must have sections after the edited one"
    );
    // Edit the middle section so earlier and later sections keep their layout.
    let paragraph = session.document().document().sections[1]
        .paragraphs
        .iter()
        .position(|paragraph| paragraph.controls.is_empty() && paragraph.text.chars().count() > 1)
        .unwrap() as u32;
    let point = NativeTextPosition {
        section: 1,
        paragraph,
        scalar_offset: 1,
        cell_path: Vec::new(),
        inline_affinity: 0,
    };
    let mut editor = NativeEditor::new(
        session,
        NativeTextSelection {
            anchor: point.clone(),
            focus: point,
        },
    )
    .unwrap();
    let original = all_pages_svg(&editor);
    for text in ["가", "나"] {
        let revision = editor.session().revision();
        editor.replace_selection(revision, text).unwrap();
    }
    compose(&mut editor, &["ㅎ", "한"]);
    let edited_text = editor.session().document().document().sections[1].paragraphs
        [paragraph as usize]
        .text
        .clone();

    for _ in 0..3 {
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
    }
    assert_eq!(all_pages_svg(&editor), original);

    for _ in 0..3 {
        let revision = editor.session().revision();
        editor.redo(revision).unwrap();
    }
    assert_eq!(
        editor.session().document().document().sections[1].paragraphs[paragraph as usize].text,
        edited_text
    );
}
