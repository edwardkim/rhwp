//! 관계형. 공개 HWP·HWPX의 셀 편집 이력과 저장 결과를 문서 스냅샷 방식과 대조한다.
//! 주석 갱신 2026-12-13. 조판 기대 좌표와 시간 임계값을 사용하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

fn selection(paragraph: u32, path: &[(u32, u32, u32)]) -> NativeTextSelection {
    let anchor = NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset: 0,
        cell_path: path
            .iter()
            .map(|&(control, cell, paragraph)| NativeCellPathEntry {
                control,
                cell,
                paragraph,
            })
            .collect(),
        inline_affinity: 0,
    };
    NativeTextSelection {
        focus: anchor.clone(),
        anchor,
    }
}

fn editor(mut core: DocumentCore, selected: &NativeTextSelection, reserve: bool) -> NativeEditor {
    if reserve {
        core.save_snapshot_native();
    }
    NativeEditor::new(NativeDocumentSession::from_core(core), selected.clone()).unwrap()
}

fn save(editor: &mut NativeEditor, format: NativeSaveFormat) -> Vec<u8> {
    let file = editor.prepare_save(format).unwrap();
    editor.cancel_save(file.token()).unwrap();
    file.into_parts().0
}

fn check_equal_save(a: &mut NativeEditor, b: &mut NativeEditor, format: NativeSaveFormat) {
    let saved = save(a, format);
    let reference = save(b, format);
    assert!(
        saved == reference,
        "saved bytes differ for {format:?} ({} and {})",
        saved.len(),
        reference.len()
    );
}

fn check_reopened(
    data: &[u8],
    selection: &NativeTextSelection,
    format: NativeSaveFormat,
    expected: &str,
) {
    let open = |bytes: &[u8]| editor(DocumentCore::from_bytes(bytes).unwrap(), selection, false);
    let mut reopened = open(data);
    assert!(reopened
        .ime_edit_context(0)
        .unwrap()
        .context
        .text
        .starts_with(expected));
    let saved = save(&mut reopened, format);
    let again = open(&saved);
    assert!(again
        .ime_edit_context(0)
        .unwrap()
        .context
        .text
        .starts_with(expected));
}

fn compare_input(bytes: &[u8], selected: NativeTextSelection, format: NativeSaveFormat) {
    let open = |reserved| {
        editor(
            DocumentCore::from_bytes(bytes).unwrap(),
            &selected,
            reserved,
        )
    };
    let mut live = open(false);
    let mut reference = open(true);
    let original = live.ime_edit_context(0).unwrap().context.text;
    let mut counts = Vec::new();
    for ed in [&mut live, &mut reference] {
        let start = WorkCounters::current();
        let id = ed.begin_composition(0).unwrap().composition_id.unwrap();
        let mut rev = 0;
        for text in ["ㅎ", "하", "한"] {
            rev = ed.update_composition(rev, id, text).unwrap().revision;
        }
        ed.cancel_composition(rev, id).unwrap();
        assert_eq!(ed.selection(), &selected);
        rev = ed.session().revision();
        assert_eq!(ed.ime_edit_context(rev).unwrap().context.text, original);
        let id = ed.begin_composition(rev).unwrap().composition_id.unwrap();
        for text in ["ㅎ", "하", "한"] {
            rev = ed.update_composition(rev, id, text).unwrap().revision;
        }
        ed.commit_composition(rev, id).unwrap();
        counts.push(WorkCounters::current().since(start).document_snapshots);
    }
    eprintln!("{format:?} IME cancel and commit snapshots {counts:?}");
    assert!(counts[1] > 0);
    assert_eq!(counts[0], 0);
    check_equal_save(&mut live, &mut reference, format);
    for ed in [&mut live, &mut reference] {
        let undone = ed.undo(ed.session().revision()).unwrap();
        assert_eq!(undone.selection, selected);
        assert_eq!(
            ed.ime_edit_context(undone.revision).unwrap().context.text,
            original
        );
    }
    check_equal_save(&mut live, &mut reference, format);
    for ed in [&mut live, &mut reference] {
        let redone = ed.redo(ed.session().revision()).unwrap();
        assert!(ed
            .ime_edit_context(redone.revision)
            .unwrap()
            .context
            .text
            .starts_with("한"));
    }
    check_equal_save(&mut live, &mut reference, format);
    check_reopened(&save(&mut live, format), &selected, format, "한");
}

#[test]
fn hwp_cell_composition_matches_full_history() {
    let bytes = std::fs::read("samples/basic/issue2007_nested_cell_pagination_42065.hwp").unwrap();
    compare_input(&bytes, selection(0, &[(4, 0, 0)]), NativeSaveFormat::Hwp);
}

#[test]
fn nested_hwpx_cell_composition_matches_full_history() {
    let bytes = std::fs::read("samples/issue5599_oracle/3191107_leave_request_form.hwpx").unwrap();
    compare_input(
        &bytes,
        selection(1, &[(0, 1, 1), (0, 4, 0)]),
        NativeSaveFormat::Hwpx,
    );
}

fn body_editor(reserve: bool) -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "ABC").unwrap();
    editor(core, &selection(0, &[]), reserve)
}

#[test]
fn body_history_preserves_selection_and_saved_caret_without_document_copies() {
    let mut live = body_editor(false);
    let mut full = body_editor(true);
    for input in ["가", "123", "나"] {
        let start = WorkCounters::current();
        let edit = live
            .replace_selection(live.session().revision(), input)
            .unwrap();
        assert_eq!(WorkCounters::current().since(start).document_snapshots, 0);
        assert_eq!(
            edit,
            full.replace_selection(full.session().revision(), input)
                .unwrap()
        );
    }
    for undo in [true, true, true, false, false, false] {
        let act = |ed: &mut NativeEditor| {
            let rev = ed.session().revision();
            if undo {
                ed.undo(rev).unwrap()
            } else {
                ed.redo(rev).unwrap()
            }
        };
        assert_eq!(act(&mut live), act(&mut full));
        check_equal_save(&mut live, &mut full, NativeSaveFormat::Hwp);
    }
}

#[test]
fn budget_trims_distant_undo_then_farthest_redo_without_changing_contents() {
    let mut live = body_editor(false);
    for text in ["가", "나", "다"] {
        live.replace_selection(live.session().revision(), text)
            .unwrap();
    }
    let bytes = live.history_payload_bytes();
    assert!(bytes > 0 && bytes <= live.history_byte_budget());
    for _ in 0..2 {
        live.undo(live.session().revision()).unwrap();
    }
    assert_eq!(live.history_payload_bytes(), bytes);
    let rev = live.session().revision();
    assert!(live.set_history_byte_budget(rev - 1, 0).is_err());
    live.set_history_byte_budget(rev, bytes - 1).unwrap();
    assert!(!live.can_undo());
    assert!(live.can_redo());
    let remaining = live.history_payload_bytes();
    assert!(remaining > 0 && remaining < bytes);
    live.set_history_byte_budget(rev, remaining - 1).unwrap();
    live.redo(rev).unwrap();
    let rev = live.session().revision();
    assert_eq!(live.ime_edit_context(rev).unwrap().context.text, "가나ABC");
    assert!(!live.can_redo());
    assert!(live.can_undo());
    live.set_history_byte_budget(rev, 0).unwrap();
    live.replace_selection(rev, "라").unwrap();
    assert!(!live.can_undo() && !live.can_redo());
    assert_eq!(live.history_payload_bytes(), 0);
}

#[test]
fn selected_preview_commits_once_and_undo_restores_reverse_selection() {
    let mut live = body_editor(false);
    let mut full = body_editor(true);
    let mut reverse = selection(0, &[]);
    reverse.anchor.scalar_offset = 2;
    let mut snapshots = Vec::new();
    for ed in [&mut live, &mut full] {
        ed.set_selection(0, reverse.clone()).unwrap();
        let start = WorkCounters::current();
        let id = ed.begin_composition(0).unwrap().composition_id.unwrap();
        for preedit in ["ㅎ", "하", "", "한"] {
            ed.update_composition(ed.session().revision(), id, preedit)
                .unwrap();
        }
        ed.commit_composition(ed.session().revision(), id).unwrap();
        assert_eq!(
            ed.ime_edit_context(ed.session().revision())
                .unwrap()
                .context
                .text,
            "한C"
        );
        ed.undo(ed.session().revision()).unwrap();
        assert_eq!(*ed.selection(), reverse);
        ed.redo(ed.session().revision()).unwrap();
        snapshots.push(WorkCounters::current().since(start).document_snapshots);
    }
    assert_eq!(snapshots[0], 0);
    assert!(snapshots[1] > 0);
    check_equal_save(&mut live, &mut full, NativeSaveFormat::Hwp);
}

#[test]
fn atomic_commit_and_next_preview_keep_separate_undo_and_cancel_origins() {
    use rhwp::native_host::editor::ime_edit::{
        NativeImeEdit, NativeImePreedit, NativeImeReplacement, NativeImeUtf16Range,
    };
    let mut live = body_editor(false);
    let mut full = body_editor(true);
    let replace = |start, end, text: &str| NativeImeReplacement {
        range: NativeImeUtf16Range { start, end },
        text: text.into(),
    };
    for (index, ed) in [&mut live, &mut full].into_iter().enumerate() {
        let start = WorkCounters::current();
        let ctx = ed.ime_edit_context(0).unwrap();
        let outcome = ed
            .apply_ime_edit(
                0,
                &ctx,
                NativeImeEdit::Commit {
                    replacement: replace(0, 0, "가"),
                    selection: None,
                    preedit: Some(NativeImePreedit {
                        replacement: replace(1, 1, "ㄴ"),
                        selection: None,
                    }),
                },
            )
            .unwrap();
        let next = ed.ime_edit_context(outcome.revision).unwrap();
        let changed = ed
            .apply_ime_edit(
                outcome.revision,
                &next,
                NativeImeEdit::Continue {
                    replacement: replace(1, 2, "나"),
                    selection: None,
                },
            )
            .unwrap();
        let cancel = ed
            .cancel_composition(changed.revision, outcome.composition_id.unwrap())
            .unwrap();
        let ctx = ed.ime_edit_context(cancel.revision).unwrap();
        assert_eq!(ctx.context.text, "가ABC");
        let applied = ed
            .apply_ime_edit(
                cancel.revision,
                &ctx,
                NativeImeEdit::CommitBatch {
                    replacements: vec![replace(1, 2, "하"), replace(3, 4, "다")],
                    selection: None,
                },
            )
            .unwrap();
        assert_eq!(
            ed.ime_edit_context(applied.revision).unwrap().context.text,
            "가하B다"
        );
        let undone = ed.undo(applied.revision).unwrap();
        assert_eq!(
            ed.ime_edit_context(undone.revision).unwrap().context.text,
            "가ABC"
        );
        ed.undo(undone.revision).unwrap();
        let snapshots = WorkCounters::current().since(start).document_snapshots;
        assert_eq!(
            ed.ime_edit_context(ed.session().revision())
                .unwrap()
                .context
                .text,
            "ABC"
        );
        eprintln!("atomic commit with preedit and batch {snapshots}");
        assert_eq!(snapshots == 0, index == 0);
    }
    check_equal_save(&mut live, &mut full, NativeSaveFormat::Hwp);
}

#[test]
fn committing_a_paragraph_break_during_preedit_can_restore_the_original_shape() {
    use rhwp::native_host::editor::ime_edit::{
        NativeImeEdit, NativeImeReplacement, NativeImeUtf16Range,
    };
    let mut live = body_editor(false);
    let mut full = body_editor(true);
    for ed in [&mut live, &mut full] {
        let id = ed.begin_composition(0).unwrap().composition_id.unwrap();
        let preview = ed.update_composition(0, id, "ㅎ").unwrap();
        let ctx = ed.ime_edit_context(preview.revision).unwrap();
        let outcome = ed
            .apply_ime_edit(
                preview.revision,
                &ctx,
                NativeImeEdit::Commit {
                    replacement: NativeImeReplacement {
                        range: NativeImeUtf16Range { start: 0, end: 1 },
                        text: "한\n".into(),
                    },
                    selection: None,
                    preedit: None,
                },
            )
            .unwrap();
        assert!(
            ed.session().document().document().sections[0]
                .paragraphs
                .len()
                > 1
        );
        let undone = ed.undo(outcome.revision).unwrap();
        assert_eq!(
            ed.ime_edit_context(undone.revision).unwrap().context.text,
            "ABC"
        );
    }
    check_equal_save(&mut live, &mut full, NativeSaveFormat::Hwp);
    for ed in [&mut live, &mut full] {
        ed.redo(ed.session().revision()).unwrap();
    }
    check_equal_save(&mut live, &mut full, NativeSaveFormat::Hwp);
}

#[test]
fn rejected_body_preview_preserves_revision_and_cancel_token() {
    use rhwp::model::control::Control;
    use rhwp::native_host::NativeHostError;

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "A").unwrap();
    core.insert_equation_native(0, 0, 1, "x", 1000, 0).unwrap();
    let mut doc = core.document().clone();
    for control in &mut doc.sections[0].paragraphs[0].controls {
        if let Control::Equation(equation) = control {
            equation.common.locked = true;
        }
    }
    core.set_document(doc);
    // 잠긴 수식까지 고른 범위는 조합 글자로 바꿀 수 없다.
    let mut caret = selection(0, &[]);
    caret.anchor.scalar_offset = 0;
    caret.focus.scalar_offset = 1;
    caret.focus.inline_affinity = 1;
    let mut live = editor(core, &caret, false);
    let prepared = live.prepare_save(NativeSaveFormat::Hwp).unwrap();
    assert!(!live.acknowledge_save(prepared.token()).unwrap().dirty);
    let id = live.begin_composition(0).unwrap().composition_id.unwrap();
    assert!(matches!(
        live.update_composition(0, id, "ㅎ"),
        Err(NativeHostError::Unsupported(_))
    ));
    assert_eq!(live.session().revision(), 0);
    live.cancel_composition(0, id).unwrap();
    assert_eq!(live.selection(), &caret);
    assert_eq!(
        live.session().document().document().sections[0].paragraphs[0].text,
        "A"
    );
    assert!(!live.session().is_dirty());
    assert!(!live.can_undo());
}

#[test]
fn oversized_direct_preview_is_rejected_before_editing() {
    use rhwp::native_host::NativeHostError;

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut live = editor(core, &selection(0, &[]), false);
    let id = live.begin_composition(0).unwrap().composition_id.unwrap();
    let initial = live.ime_edit_context(0).unwrap();
    for text in ["가".repeat(4097), "🙂".repeat(4097)] {
        assert!(matches!(
            live.update_composition(0, id, &text),
            Err(NativeHostError::LimitExceeded(_))
        ));
        assert_eq!(live.ime_edit_context(0).unwrap(), initial);
    }
    live.cancel_composition(0, id).unwrap();
}

#[test]
fn first_hwp_body_preedit_restores_pages_without_retypesetting_earlier_sections() {
    use rhwp::native_host::editor::ime_edit::{
        NativeImeEdit, NativeImePreedit, NativeImeReplacement, NativeImeUtf16Range,
    };

    // A reopened HWP5 toggles session_edited on its first edit. A fresh
    // synthetic document alone would never exercise the profile transition.
    let mut source = DocumentCore::new_empty();
    source.create_blank_document_native().unwrap();
    let body = "가나다라마바사 ".repeat(15);
    for (i, text) in [
        "첫 구역",
        "앞 문단",
        "둘째 구역",
        body.as_str(),
        "뒤 문단",
        "셋째 구역",
    ]
    .into_iter()
    .enumerate()
    {
        if i > 0 {
            source.insert_paragraph_native(0, i).unwrap();
        }
        source.insert_text_native(0, i, 0, text).unwrap();
    }
    source.split_section_native(0, 5, 0).unwrap();
    source.split_section_native(0, 2, 0).unwrap();
    let bytes = source.export_hwp_with_adapter_snapshot().unwrap();
    let mut selected = selection(1, &[]);
    selected.anchor.section = 1;
    selected.anchor.scalar_offset = 1;
    selected.focus = selected.anchor.clone();
    let replace = |start, end, text: &str| NativeImeReplacement {
        range: NativeImeUtf16Range { start, end },
        text: text.into(),
    };
    let pages = |core: &DocumentCore| {
        (0..core.page_count())
            .map(|page| core.render_page_svg_native(page).unwrap())
            .collect::<Vec<_>>()
    };

    for finish in ["cancel", "continue", "commit"] {
        let mut counts = Vec::new();
        // An external snapshot forces the full-document reference path.
        for reserve in [false, true] {
            let mut ed = editor(
                DocumentCore::from_bytes(&bytes).unwrap(),
                &selected,
                reserve,
            );
            let core = ed.session().document();
            assert!(!core.document().layout_profile().session_edited());
            let original = pages(core);
            let caret = core.native_caret_rect(&selected.focus).unwrap();
            let text = ed.ime_edit_context(0).unwrap().context.text;
            let id = if finish == "cancel" {
                let id = ed.begin_composition(0).unwrap().composition_id.unwrap();
                ed.update_composition(0, id, "ㅎ").unwrap();
                id
            } else {
                let ctx = ed.ime_edit_context(0).unwrap();
                ed.apply_ime_edit(
                    0,
                    &ctx,
                    NativeImeEdit::Commit {
                        replacement: replace(1, 1, ""),
                        selection: None,
                        preedit: Some(NativeImePreedit {
                            replacement: replace(1, 1, "ㅎ"),
                            selection: None,
                        }),
                    },
                )
                .unwrap()
                .composition_id
                .unwrap()
            };
            let rev = ed.session().revision();
            let ctx = ed.ime_edit_context(rev).unwrap();
            assert!(ed
                .session()
                .document()
                .document()
                .layout_profile()
                .session_edited());
            assert_ne!(ctx.context.text, text);
            let start = WorkCounters::current();
            let result = match finish {
                "cancel" => ed.cancel_composition(rev, id),
                "continue" => ed.apply_ime_edit(
                    rev,
                    &ctx,
                    NativeImeEdit::Continue {
                        replacement: replace(1, 2, ""),
                        selection: None,
                    },
                ),
                _ => ed.apply_ime_edit(
                    rev,
                    &ctx,
                    NativeImeEdit::Commit {
                        replacement: replace(1, 2, ""),
                        selection: None,
                        preedit: None,
                    },
                ),
            }
            .unwrap();
            counts.push(WorkCounters::current().since(start).typeset_paragraphs);
            assert!(result.document_changed && !result.history_changed);
            assert_eq!(result.selection, selected);
            assert_eq!(result.composition_id, (finish == "continue").then_some(id));
            assert_eq!(
                ed.ime_edit_context(result.revision).unwrap().context.text,
                text
            );
            let restored = ed.session().document();
            assert!(!restored.document().layout_profile().session_edited());
            assert_eq!(restored.native_caret_rect(&selected.focus).unwrap(), caret);
            assert!(pages(restored) == original, "{finish}, reserve={reserve}");
            assert!(!ed.can_undo() && !ed.can_redo());
        }
        assert!(counts[0] < counts[1], "{finish}: {counts:?}");
    }
}
