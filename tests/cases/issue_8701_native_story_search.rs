//! 관계형. 머리말·꼬리말과 주석까지 찾은 자리의 소속, 바꾸기와 실행 취소를 검사한다.
//! 주석 갱신 2026-12-24T04:33:53+09:00.
//! 합성 문서의 글과 컨트롤 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::commands::NativeEditCommand as Command;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::search::NativeSearchRequest;
use rhwp::native_host::story_edit::NativeStoryAction;
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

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

fn run(editor: &mut NativeEditor, command: Command) {
    let revision = editor.session().revision();
    editor.execute_command(revision, command).unwrap();
}

fn undo(editor: &mut NativeEditor) {
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
}

#[test]
fn searching_stories_finds_and_replaces_headers_notes_and_text_boxes() {
    let mut editor = editor("찾을 말과 찾을 말");
    let open = |is_header| NativeStoryAction::OpenHeaderFooter {
        page: 0,
        is_header,
        apply_to: None,
    };
    for (action, text) in [
        (
            NativeStoryAction::InsertNote { endnote: false },
            "각주의 찾을 말",
        ),
        (open(true), "머리말의 찾을 말"),
        (open(false), "꼬리말의 찾을 말"),
    ] {
        run(&mut editor, Command::EditStory { action });
        let revision = editor.session().revision();
        editor.replace_selection(revision, text).unwrap();
        run(
            &mut editor,
            Command::EditStory {
                action: NativeStoryAction::Leave {},
            },
        );
    }
    let request = |include_stories| NativeSearchRequest {
        query: "찾을 말".into(),
        case_sensitive: false,
        include_stories,
        max_matches: 16,
        range: None,
    };
    let body = editor.session().search_text(&request(false)).unwrap();
    assert_eq!((body.matches.len(), body.omitted_content), (2, true));
    let all = editor.session().search_text(&request(true)).unwrap();
    assert_eq!((all.matches.len(), all.omitted_content), (5, false));
    let mut kinds: Vec<_> = all
        .matches
        .iter()
        .filter_map(|found| {
            let caret = caret(found.selection.focus.clone());
            editor
                .set_selection(editor.session().revision(), caret)
                .unwrap();
            let rect = editor
                .session()
                .document()
                .native_caret_rect(&found.selection.focus)
                .unwrap();
            rect.story.map(|story| format!("{:?}", story.kind))
        })
        .collect();
    kinds.sort();
    assert_eq!(kinds, ["Footer", "Footnote", "Header"]);
    assert!(all.matches.iter().all(|found| found.editable));

    let revision = editor.session().revision();
    let replaced = editor
        .replace_all_matches(revision, &request(true), "바꾼 글")
        .unwrap();
    assert_eq!(replaced.replaced_count, 5);
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        // 저장하고 다시 열기를 두 번 되풀이해도 바꾼 글이 모두 남는다.
        let again = |editor: &mut NativeEditor| {
            let saved = editor.prepare_save(format).unwrap();
            let core = DocumentCore::from_bytes(saved.bytes()).unwrap();
            NativeEditor::new(NativeDocumentSession::from_core(core), caret(at(0, 0))).unwrap()
        };
        let saved = again(&mut again(&mut editor));
        let count = |query: &str| {
            let mut request = request(true);
            request.query = query.into();
            saved.session().search_text(&request).unwrap().matches.len()
        };
        assert_eq!((count("찾을 말"), count("바꾼 글")), (0, 5), "{format:?}");
    }
    assert!(editor
        .session()
        .search_text(&request(true))
        .unwrap()
        .matches
        .is_empty());
    undo(&mut editor);
    let again = editor.session().search_text(&request(true)).unwrap();
    assert_eq!(again.matches.len(), 5);
}
