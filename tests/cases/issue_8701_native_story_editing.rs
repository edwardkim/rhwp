//! 관계형. 머리말·꼬리말과 각주·미주 글을 셀 경로로 고치는 명령의 소속·순서·보존을 검사한다.
//! 주석 갱신 2026-12-24T04:56:44+09:00.
//! 합성 문서의 문단 소속과 커서 관계만 본다. 절대 좌표·쪽수를 고정하지 않으므로
//! 한컴 PDF 대비 Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeStoryKind, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::{control::Control, paragraph::Paragraph};
use rhwp::native_host::accessibility::NativeAccessibilityRequest;
use rhwp::native_host::commands::NativeEditCommand as Command;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::story_edit::{NativePageHide, NativeStoryAction as Action};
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

fn caret(position: NativeTextPosition) -> NativeTextSelection {
    NativeTextSelection {
        anchor: position.clone(),
        focus: position,
    }
}

fn editor(text: &str) -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    NativeEditor::new(
        NativeDocumentSession::from_core(core),
        caret(position(0, text.chars().count() as u32)),
    )
    .unwrap()
}

/// 저장하고 다시 열기를 두 번 되풀이한 편집기.
fn reopened(editor: &mut NativeEditor, format: NativeSaveFormat) -> NativeEditor {
    let again = |editor: &mut NativeEditor| {
        let saved = editor.prepare_save(format).unwrap();
        let core = DocumentCore::from_bytes(saved.bytes()).unwrap();
        NativeEditor::new(
            NativeDocumentSession::from_core(core),
            caret(position(0, 0)),
        )
        .unwrap()
    };
    again(&mut again(editor))
}

const BOTH: [NativeSaveFormat; 2] = [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx];

fn story(editor: &mut NativeEditor, action: Action) -> NativeTextPosition {
    let revision = editor.session().revision();
    editor
        .execute_command(revision, Command::EditStory { action })
        .unwrap();
    editor.selection().focus.clone()
}

fn run(editor: &mut NativeEditor, command: Command) {
    let revision = editor.session().revision();
    editor.execute_command(revision, command).unwrap();
}

fn type_text(editor: &mut NativeEditor, text: &str) {
    let revision = editor.session().revision();
    editor.replace_selection(revision, text).unwrap();
}

/// 첫 문단에 달린 글의 문단들. `pick`이 고른 컨트롤 하나만 본다.
fn story_texts<'a>(
    editor: &'a NativeEditor,
    pick: impl Fn(&'a Control) -> Option<&'a [Paragraph]>,
) -> Vec<&'a str> {
    editor.session().document().document().sections[0].paragraphs[0]
        .controls
        .iter()
        .find_map(pick)
        .map(|paragraphs| paragraphs.iter().map(|p| p.text.as_str()).collect())
        .unwrap_or_default()
}

fn header(control: &Control) -> Option<&[Paragraph]> {
    match control {
        Control::Header(header) => Some(&header.paragraphs),
        _ => None,
    }
}

fn note(control: &Control) -> Option<&[Paragraph]> {
    match control {
        Control::Footnote(note) => Some(&note.paragraphs),
        Control::Endnote(note) => Some(&note.paragraphs),
        _ => None,
    }
}

fn body(editor: &NativeEditor) -> &str {
    &editor.session().document().document().sections[0].paragraphs[0].text
}

#[test]
fn header_text_is_edited_like_body_text_and_undone_as_one_history() {
    let mut editor = editor("본문");
    let start = story(
        &mut editor,
        Action::OpenHeaderFooter {
            page: 0,
            is_header: true,
            apply_to: None,
        },
    );
    assert_eq!(start.cell_path.len(), 1);
    type_text(&mut editor, "앞뒤");
    run(
        &mut editor,
        Command::MoveLeft {
            extend_selection: false,
        },
    );
    run(&mut editor, Command::SplitParagraph {});
    assert_eq!(story_texts(&editor, header), ["앞", "뒤"]);
    assert_eq!(body(&editor), "본문");
    for format in BOTH {
        let saved = reopened(&mut editor, format);
        assert_eq!(story_texts(&saved, header), ["앞", "뒤"], "{format:?}");
        assert_eq!(body(&saved), "본문", "{format:?}");
    }

    // Delete at the end of the first paragraph and Backspace at the start of the
    // second join the same two paragraphs, and never reach the body.
    let end_of_first = NativeTextPosition {
        scalar_offset: 1,
        ..start.clone()
    };
    let revision = editor.session().revision();
    editor.set_selection(revision, caret(end_of_first)).unwrap();
    run(&mut editor, Command::DeleteForward {});
    assert_eq!(story_texts(&editor, header), ["앞뒤"]);
    run(&mut editor, Command::SelectAll {});
    let selected = editor.selection().clone();
    assert_eq!(
        (selected.anchor, selected.focus.scalar_offset),
        (start.clone(), 2)
    );

    let caret_rect = editor
        .session()
        .document()
        .native_caret_rect(&editor.selection().focus)
        .unwrap();
    let shown = caret_rect.story.expect("the caret is in a header");
    assert_eq!(
        (shown.kind, shown.section, shown.path_length),
        (NativeStoryKind::Header, 0, 1)
    );

    let left = story(&mut editor, Action::Leave {});
    assert!(left.cell_path.is_empty());
    assert_eq!(story_texts(&editor, header), ["앞뒤"]);
}

#[test]
fn a_paragraph_style_reaches_a_header_and_a_nested_table_cell() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.paste_html_native(
        0,
        0,
        0,
        "<table><tr><td>밖<table><tr><td>안</td></tr></table></td></tr></table>",
    )
    .unwrap();
    let session = NativeDocumentSession::from_core(core);
    let mut editor = NativeEditor::new(session, caret(position(0, 0))).unwrap();
    let body = editor.session().document().document().sections[0]
        .paragraphs
        .clone();
    let table = |paragraphs: &[Paragraph]| {
        paragraphs.iter().enumerate().find_map(|(index, para)| {
            let control = para
                .controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))?;
            Some((index as u32, control as u32))
        })
    };
    let (paragraph, control) = table(&body).unwrap();
    let Control::Table(outer) = &body[paragraph as usize].controls[control as usize] else {
        unreachable!()
    };
    let (inner_paragraph, inner_control) = table(&outer.cells[0].paragraphs).unwrap();
    let step = |control, paragraph| NativeCellPathEntry {
        control,
        cell: 0,
        paragraph,
    };
    let nested = NativeTextPosition {
        cell_path: vec![step(control, inner_paragraph), step(inner_control, 0)],
        ..position(paragraph, 0)
    };
    let header = story(
        &mut editor,
        Action::OpenHeaderFooter {
            page: 0,
            is_header: true,
            apply_to: None,
        },
    );
    for place in [header, nested] {
        let revision = editor.session().revision();
        editor.set_selection(revision, caret(place)).unwrap();
        let current = |editor: &NativeEditor| {
            let revision = editor.session().revision();
            let selection = editor.selection().clone();
            editor.paragraph_styles(revision, &selection).unwrap()
        };
        let before = current(&editor);
        let style = before
            .styles
            .iter()
            .map(|style| style.id)
            .find(|id| Some(*id) != before.current_style_id)
            .unwrap();
        run(
            &mut editor,
            Command::ApplyParagraphStyle { style_id: style },
        );
        assert_eq!(current(&editor).current_style_id, Some(style));
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert_eq!(current(&editor).current_style_id, before.current_style_id);
    }
}

#[test]
fn leaving_a_header_returns_to_the_body_selection() {
    let mut editor = editor("본문 글자");
    let open = |is_header| Action::OpenHeaderFooter {
        page: 0,
        is_header,
        apply_to: None,
    };
    let selected = NativeTextSelection {
        anchor: position(0, 1),
        focus: position(0, 3),
    };
    let revision = editor.session().revision();
    editor.set_selection(revision, selected.clone()).unwrap();

    // 머리말에서 꼬리말로 옮겨 가도 처음 떠난 본문 자리로 돌아온다.
    let header = story(&mut editor, open(true));
    type_text(&mut editor, "머리");
    story(&mut editor, open(false));
    story(&mut editor, Action::Leave {});
    assert_eq!(editor.selection(), &selected);

    // 떠난 자리가 되돌리기로 없어졌으면 그 구역 앞으로 간다.
    let revision = editor.session().revision();
    editor
        .set_selection(revision, caret(position(0, 5)))
        .unwrap();
    run(&mut editor, Command::SplitParagraph {});
    assert_eq!(editor.selection().focus, position(1, 0));
    story(&mut editor, open(true));
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
    let revision = editor.session().revision();
    editor.set_selection(revision, caret(header)).unwrap();
    assert_eq!(story(&mut editor, Action::Leave {}), position(0, 0));
}

#[test]
fn notes_keep_their_number_and_leave_beside_it() {
    for endnote in [false, true] {
        let mut editor = editor("가나");
        let revision = editor.session().revision();
        editor
            .set_selection(revision, caret(position(0, 1)))
            .unwrap();
        let inside = story(&mut editor, Action::InsertNote { endnote });
        assert!(
            inside.scalar_offset > 0,
            "the caret starts after the number"
        );
        let number: String = story_texts(&editor, note)[0].to_owned();
        type_text(&mut editor, "주석");
        assert_eq!(story_texts(&editor, note), [format!("{number}주석")]);

        // Backspace right after the number must not remove or join it.
        let revision = editor.session().revision();
        editor
            .set_selection(revision, caret(inside.clone()))
            .unwrap();
        run(&mut editor, Command::DeleteBackward {});
        assert_eq!(story_texts(&editor, note), [format!("{number}주석")]);
        let revision = editor.session().revision();
        assert!(matches!(
            editor.execute_command(
                revision,
                Command::EditStory {
                    action: Action::InsertNote { endnote }
                }
            ),
            Err(NativeHostError::Unsupported(_))
        ));

        let left = story(&mut editor, Action::Leave {});
        assert!(left.cell_path.is_empty() && left.scalar_offset == 1);
        for format in BOTH {
            let saved = reopened(&mut editor, format);
            let expected = [format!("{number}주석")];
            assert_eq!(story_texts(&saved, note), expected, "{format:?}");
            let kind = saved
                .session()
                .note_at(saved.session().revision(), &left)
                .unwrap();
            assert_eq!(kind == Some(NativeStoryKind::Endnote), endnote);
            assert_eq!(body(&saved), "가나", "{format:?}");
        }
        assert_eq!(
            editor
                .session()
                .note_at(editor.session().revision(), &left)
                .unwrap(),
            Some(if endnote {
                NativeStoryKind::Endnote
            } else {
                NativeStoryKind::Footnote
            })
        );
        assert_eq!(story(&mut editor, Action::OpenNote {}), inside);
        story(&mut editor, Action::DeleteNote {});
        assert!(story_texts(&editor, note).is_empty());
        assert_eq!(body(&editor), "가나");
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert_eq!(story_texts(&editor, note), [format!("{number}주석")]);
    }
}

#[test]
fn a_table_cell_is_not_a_story_and_keeps_cell_rules() {
    let mut editor = editor("");
    run(
        &mut editor,
        Command::CreateTable {
            rows: 1,
            columns: 2,
        },
    );
    type_text(&mut editor, "칸");
    let cell = editor.selection().focus.clone();
    let rect = editor
        .session()
        .document()
        .native_caret_rect(&cell)
        .unwrap();
    assert!(rect.story.is_none());
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
    type_text(&mut editor, "칸");
    // Delete at the end of a cell paragraph stays put; only stories join forward.
    let before = editor.session().revision();
    run(&mut editor, Command::DeleteForward {});
    assert_eq!(editor.session().revision(), before);

    // A note inside the cell is a story one level deeper than the cell.
    story(&mut editor, Action::InsertNote { endnote: false });
    let inside = editor.selection().focus.clone();
    assert_eq!(inside.cell_path.len(), cell.cell_path.len() + 1);
    let story_rect = editor
        .session()
        .document()
        .native_caret_rect(&inside)
        .unwrap();
    assert_eq!(
        story_rect.story.unwrap().path_length as usize,
        inside.cell_path.len()
    );
    let left = story(&mut editor, Action::Leave {});
    assert_eq!(left.cell_path, cell.cell_path);
}

#[test]
fn page_hiding_round_trips_without_moving_the_caret() {
    let mut editor = editor("본문");
    let before = editor.selection().clone();
    let hide = NativePageHide {
        header: true,
        page_number: true,
        ..NativePageHide::default()
    };
    story(&mut editor, Action::SetPageHide { page: 0, hide });
    let revision = editor.session().revision();
    assert_eq!(editor.session().page_hide(revision, 0).unwrap(), hide);
    assert_eq!(editor.selection(), &before);
    for format in BOTH {
        let saved = reopened(&mut editor, format);
        let revision = saved.session().revision();
        let kept = saved.session().page_hide(revision, 0).unwrap();
        assert_eq!(kept, hide, "{format:?}");
    }
    story(
        &mut editor,
        Action::SetPageHide {
            page: 0,
            hide: NativePageHide::default(),
        },
    );
    let revision = editor.session().revision();
    assert_eq!(
        editor.session().page_hide(revision, 0).unwrap(),
        NativePageHide::default()
    );
    assert_eq!(body(&editor), "본문");
}

#[test]
fn story_paths_reject_other_controls() {
    let mut editor = editor("본문");
    let bogus = NativeTextPosition {
        cell_path: vec![NativeCellPathEntry {
            control: 0,
            cell: 0,
            paragraph: 0,
        }],
        ..position(0, 0)
    };
    let revision = editor.session().revision();
    assert!(editor.set_selection(revision, caret(bogus)).is_err());
}

/// 화면 읽기 조회는 커서가 어디 있든 본문과 선택을 함께 돌려준다.
#[test]
fn accessibility_reads_the_selection_of_a_story() {
    let mut editor = editor("본문");
    for (action, title) in [
        (
            Action::OpenHeaderFooter {
                page: 0,
                is_header: true,
                apply_to: None,
            },
            "머리말",
        ),
        (Action::Leave {}, "본문"),
        (Action::InsertNote { endnote: false }, "각주"),
    ] {
        story(&mut editor, action);
        type_text(&mut editor, "가나");
        run(&mut editor, Command::SplitParagraph {});
        type_text(&mut editor, "다");
        for extend_selection in [false, true] {
            let selection = if extend_selection {
                let mut selection = editor.selection().clone();
                let focus = &mut selection.focus;
                focus.scalar_offset = 1;
                match focus.cell_path.last_mut() {
                    Some(leaf) => leaf.paragraph -= 1,
                    None => focus.paragraph -= 1,
                }
                selection
            } else {
                editor.selection().clone()
            };
            let snapshot = editor
                .session()
                .accessibility_snapshot(
                    &NativeAccessibilityRequest {
                        geometry: true,
                        ..Default::default()
                    },
                    Some(&selection),
                )
                .unwrap();
            assert_eq!(snapshot.selection.as_ref(), Some(&selection), "{title}");
            let geometry = snapshot.selection_geometry.unwrap();
            assert!(geometry.focus_caret.is_some(), "{title}");
            assert_eq!(geometry.rectangles.is_empty(), !extend_selection, "{title}");
        }
    }
}
