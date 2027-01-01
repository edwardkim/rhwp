//! 관계형. 링크·책갈피·누름틀의 소속과 글, 고치고 지운 뒤의 커서와 실행 취소를 검사한다.
//! 주석 갱신 2026-12-24T04:33:53+09:00.
//! 합성 문서의 글과 컨트롤 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::control::Control;
use rhwp::model::hyperlink::LinkDestinationKind;
use rhwp::native_host::commands::NativeEditCommand as Command;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::reference_edit::{
    NativeBookmark, NativeField, NativeFieldProperties, NativeFieldValue, NativeLink,
    NativeLinkDestination as Destination, NativeReferenceAction as Action,
};
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::story_edit::NativeStoryAction;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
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

fn in_first(control: u32, scalar_offset: u32) -> NativeTextPosition {
    NativeTextPosition {
        cell_path: vec![NativeCellPathEntry {
            control,
            cell: 0,
            paragraph: 0,
        }],
        ..at(0, scalar_offset)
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

fn refer(editor: &mut NativeEditor, action: Action) {
    run(editor, Command::EditReference { action });
}

fn refused(editor: &mut NativeEditor, action: Action) -> NativeHostError {
    let revision = editor.session().revision();
    let error = editor
        .execute_command(revision, Command::EditReference { action })
        .unwrap_err();
    assert_eq!(editor.session().revision(), revision);
    error
}

fn select(editor: &mut NativeEditor, selection: NativeTextSelection) {
    let revision = editor.session().revision();
    editor.set_selection(revision, selection).unwrap();
}

fn undo(editor: &mut NativeEditor) {
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
}

fn text(editor: &NativeEditor) -> &str {
    &editor.session().document().document().sections[0].paragraphs[0].text
}

fn link(editor: &NativeEditor, position: &NativeTextPosition) -> Option<NativeLink> {
    let session = editor.session();
    session.link_at(session.revision(), position).unwrap()
}

fn bookmarks(editor: &NativeEditor) -> Vec<NativeBookmark> {
    let session = editor.session();
    session.bookmarks(session.revision()).unwrap()
}

fn field(editor: &NativeEditor, position: &NativeTextPosition) -> Option<NativeField> {
    let session = editor.session();
    session.field_at(session.revision(), position).unwrap()
}

fn url(value: &str) -> Destination {
    Destination::Url(value.into())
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
fn a_link_is_followed_changed_and_removed_where_it_stands() {
    let mut editor = editor("앞 뒤\n표적 문단");
    select(&mut editor, caret(at(0, 2)));
    let insert = |text: Option<&str>| Action::InsertLink {
        destination: url("https://example.com/a"),
        text: text.map(Into::into),
    };
    refused(&mut editor, insert(None));
    refer(&mut editor, insert(Some("누리집")));
    assert_eq!(text(&editor), "앞 누리집뒤");
    let found = link(&editor, &at(0, 3)).unwrap();
    assert_eq!(found.text, "누리집");
    assert_eq!(found.selection, range(at(0, 2), at(0, 5)));
    assert_eq!(found.url.as_deref(), Some("https://example.com/a"));
    assert_eq!(found.destination, Some(LinkDestinationKind::Web));
    assert!(link(&editor, &at(0, 1)).is_none());

    let update = |destination, text: Option<&str>| Action::UpdateLink {
        position: at(0, 3),
        field_id: found.field_id,
        destination,
        text: text.map(Into::into),
    };
    refer(
        &mut editor,
        update(url("https://example.com/b"), Some("새 집")),
    );
    let changed = link(&editor, &at(0, 3)).unwrap();
    assert_eq!(
        (changed.text.as_str(), changed.url.as_deref()),
        ("새 집", Some("https://example.com/b"))
    );
    // 없는 책갈피로는 바꾸지 않고, 있는 책갈피로는 종류까지 바꾼다.
    refused(
        &mut editor,
        update(Destination::Bookmark("표적".into()), None),
    );
    select(&mut editor, caret(at(1, 0)));
    refer(
        &mut editor,
        Action::InsertBookmark {
            name: "표적".into(),
        },
    );
    refer(
        &mut editor,
        update(Destination::Bookmark("표적".into()), None),
    );
    let inner = link(&editor, &at(0, 3)).unwrap();
    assert_eq!(inner.bookmark.as_deref(), Some("표적"));
    assert_eq!((inner.url, inner.destination), (None, None));
    assert_eq!(text(&editor), "앞 새 집뒤");

    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let mut saved = reopened(&mut editor, format);
        assert_eq!(
            link(&saved, &at(0, 3)).unwrap().bookmark.as_deref(),
            Some("표적"),
            "{format:?}"
        );
        let field_id = link(&saved, &at(0, 3)).unwrap().field_id;
        refer(
            &mut saved,
            Action::RemoveLink {
                position: at(0, 3),
                field_id,
            },
        );
        assert!(link(&saved, &at(0, 3)).is_none());
        assert_eq!(text(&saved), "앞 새 집뒤");
        undo(&mut saved);
        assert!(link(&saved, &at(0, 3)).is_some());
    }
}

#[test]
fn bookmarks_are_listed_renamed_and_deleted_wherever_they_are() {
    let mut editor = editor("첫째 둘째");
    select(&mut editor, range(at(0, 0), at(0, 2)));
    refer(
        &mut editor,
        Action::InsertBookmark {
            name: "묶음".into(),
        },
    );
    select(&mut editor, caret(at(0, 3)));
    refer(&mut editor, Action::InsertBookmark { name: "점".into() });
    refused(&mut editor, Action::InsertBookmark { name: "점".into() });
    run(
        &mut editor,
        Command::EditStory {
            action: NativeStoryAction::OpenHeaderFooter {
                page: 0,
                is_header: true,
                apply_to: None,
            },
        },
    );
    let revision = editor.session().revision();
    editor.replace_selection(revision, "머리").unwrap();
    let in_header = editor.selection().focus.clone();
    refer(
        &mut editor,
        Action::InsertBookmark {
            name: "머리 자리".into(),
        },
    );
    assert_eq!(editor.selection().focus, in_header);

    let listed = bookmarks(&editor);
    let find = |name: &str| {
        listed
            .iter()
            .find(|mark| mark.name == name)
            .unwrap()
            .clone()
    };
    assert_eq!(listed.len(), 3);
    assert!(find("묶음").block && !find("점").block);
    assert_eq!(find("묶음").selection, Some(range(at(0, 0), at(0, 2))));
    assert_eq!(find("점").selection, Some(caret(at(0, 3))));
    assert_eq!(find("머리 자리").selection, Some(caret(in_header.clone())));

    let point = find("점");
    let rename = |name: &str| Action::RenameBookmark {
        place: point.place.clone(),
        control: point.control,
        name: name.into(),
    };
    refused(&mut editor, rename("묶음"));
    refer(&mut editor, rename("둘째 앞"));
    let header = find("머리 자리");
    refer(
        &mut editor,
        Action::DeleteBookmark {
            place: header.place,
            control: header.control,
        },
    );
    let mut names: Vec<_> = bookmarks(&editor)
        .into_iter()
        .map(|mark| mark.name)
        .collect();
    names.sort();
    assert_eq!(names, ["둘째 앞", "묶음"]);
    assert_eq!(text(&editor), "첫째 둘째");
}

#[test]
fn a_marker_before_a_table_keeps_the_caret_in_its_cell() {
    let mut editor = editor("앞");
    let revision = editor.session().revision();
    editor
        .paste_html_objects(revision, "<table><tr><td>칸</td></tr></table>")
        .unwrap();
    let paragraphs = &editor.session().document().document().sections[0].paragraphs;
    let (host, control) = paragraphs
        .iter()
        .enumerate()
        .find_map(|(index, paragraph)| {
            let control = paragraph
                .controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))?;
            Some((index as u32, control as u32))
        })
        .unwrap();
    let cell = NativeTextPosition {
        paragraph: host,
        ..in_first(control, 1)
    };
    select(&mut editor, caret(at(host, 0)));
    refer(
        &mut editor,
        Action::InsertBookmark {
            name: "표 앞".into(),
        },
    );
    let first = &editor.session().document().document().sections[0].paragraphs[host as usize];
    let moved = first
        .controls
        .iter()
        .position(|control| matches!(control, Control::Table(_)))
        .unwrap() as u32;
    let mut cell = cell;
    cell.cell_path[0].control = moved;
    select(&mut editor, caret(cell));
    let mark = bookmarks(&editor).remove(0);
    refer(
        &mut editor,
        Action::DeleteBookmark {
            place: mark.place,
            control: mark.control,
        },
    );
    let focus = editor.selection().focus.clone();
    assert_eq!(focus.cell_path[0].control, control);
    let core = editor.session().document();
    let revision = editor.session().revision();
    assert!(core.validate_native_text_position(&focus).is_ok());
    editor.replace_selection(revision, "안").unwrap();
    let Control::Table(table) = &editor.session().document().document().sections[0].paragraphs
        [host as usize]
        .controls[control as usize]
    else {
        panic!("표가 있어야 한다");
    };
    assert_eq!(table.cells[0].paragraphs[0].text, "칸안");
}

#[test]
fn a_field_in_a_cell_is_filled_changed_and_removed() {
    let mut editor = editor("");
    let revision = editor.session().revision();
    editor
        .paste_html_objects(revision, "<table><tr><td>성명</td></tr></table>")
        .unwrap();
    let paragraphs = &editor.session().document().document().sections[0].paragraphs;
    let (host, control) = paragraphs
        .iter()
        .enumerate()
        .find_map(|(index, paragraph)| {
            let control = paragraph
                .controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))?;
            Some((index as u32, control as u32))
        })
        .unwrap();
    let cell = |offset| NativeTextPosition {
        paragraph: host,
        ..in_first(control, offset)
    };
    select(&mut editor, caret(cell(2)));
    let properties = NativeFieldProperties {
        name: "이름".into(),
        guide: "이름을 적으세요".into(),
        memo: "도움말".into(),
        editable: true,
    };
    refer(
        &mut editor,
        Action::InsertField {
            field: properties.clone(),
        },
    );
    let found = field(&editor, &cell(2)).unwrap();
    assert!(found.empty);
    assert_eq!(found.properties, properties);
    let revision = editor.session().revision();
    editor.replace_selection(revision, "홍길동").unwrap();
    let filled = field(&editor, &cell(3)).unwrap();
    assert_eq!(filled.selection, range(cell(2), cell(5)));
    assert!(!filled.empty);

    let changed = NativeFieldProperties {
        name: "성명".into(),
        guide: "성과 이름".into(),
        memo: String::new(),
        editable: false,
    };
    refer(
        &mut editor,
        Action::UpdateField {
            field_id: filled.field_id,
            field: changed.clone(),
        },
    );
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let saved = reopened(&mut editor, format);
        let kept = field(&saved, &cell(3)).unwrap();
        assert_eq!(
            (kept.selection, kept.properties),
            (range(cell(2), cell(5)), changed.clone())
        );
    }
    refer(&mut editor, Action::RemoveField { position: cell(3) });
    assert!(field(&editor, &cell(2)).is_none());
    refused(&mut editor, Action::RemoveField { position: cell(2) });
    undo(&mut editor);
    assert_eq!(field(&editor, &cell(3)).unwrap().properties, changed);
}

#[test]
fn fields_are_listed_and_filled_in_one_step() {
    let mut editor = editor("받는 이  날짜 ");
    for (offset, name) in [(9, "날짜"), (5, "받는 이")] {
        select(&mut editor, caret(at(0, offset)));
        refer(
            &mut editor,
            Action::InsertField {
                field: NativeFieldProperties {
                    name: name.into(),
                    guide: format!("{name} 입력"),
                    memo: String::new(),
                    editable: true,
                },
            },
        );
    }
    let list = |editor: &NativeEditor| {
        let session = editor.session();
        session.fields(session.revision()).unwrap()
    };
    let fields = list(&editor);
    let names: Vec<_> = fields.iter().map(|field| field.name.as_str()).collect();
    assert_eq!(names, ["받는 이", "날짜"]);
    let fill = |values: [&str; 2]| Action::FillFields {
        values: fields
            .iter()
            .zip(values)
            .map(|(field, value)| NativeFieldValue {
                field_id: field.field_id,
                value: value.into(),
            })
            .collect(),
    };
    refer(&mut editor, fill(["김하나", "3월 2일"]));
    assert_eq!(text(&editor), "받는 이 김하나 날짜 3월 2일");
    let end = at(0, text(&editor).chars().count() as u32);
    select(&mut editor, caret(end));
    // 짧아진 문단에서는 커서를 문단 끝으로 당긴다.
    refer(&mut editor, fill(["이", ""]));
    let values: Vec<_> = list(&editor).into_iter().map(|field| field.value).collect();
    assert_eq!(
        (text(&editor), values),
        ("받는 이 이 날짜 ", vec!["이".into(), String::new()])
    );
    assert_eq!(editor.selection().focus.scalar_offset, 10);
    refused(&mut editor, fill(["두\n줄", ""]));
    undo(&mut editor);
    assert_eq!(text(&editor), "받는 이 김하나 날짜 3월 2일");
    undo(&mut editor);
    assert!(list(&editor).iter().all(|field| field.value.is_empty()));
}
