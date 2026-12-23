//! 관계형. 표·도형·그림 캡션의 글을 누르고, 쓰고, 화살표로 드나드는 동작을 검사한다.
//! 주석 갱신 2026-12-24T05:08:20+09:00.
//! 새 문서에서 만든 개체의 글 소속과 순서만 본다. 절대 좌표·쪽수를 고정하지 않으므로
//! 한컴 PDF 대비 Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::Caption;
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;
use serde_json::{json, Value};

const HAS_CAPTION: &str = r#"{"hasCaption":true}"#;

fn at(paragraph: u32, scalar_offset: u32) -> NativeTextPosition {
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

fn attempt(editor: &mut NativeEditor, command: Value) -> Result<(), String> {
    let revision = editor.session().revision();
    let command: NativeEditCommand = serde_json::from_value(command).unwrap();
    editor
        .execute_command(revision, command)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn run(editor: &mut NativeEditor, command: Value) {
    attempt(editor, command.clone()).unwrap_or_else(|error| panic!("{command}: {error}"));
}

fn select(editor: &mut NativeEditor, position: NativeTextPosition) {
    let revision = editor.session().revision();
    editor.set_selection(revision, caret(position)).unwrap();
}

fn type_text(editor: &mut NativeEditor, text: &str) {
    let revision = editor.session().revision();
    editor.replace_selection(revision, text).unwrap();
}

fn body_text(editor: &NativeEditor, paragraph: u32) -> &str {
    let section = &editor.session().document().document().sections[0];
    &section.paragraphs[paragraph as usize].text
}

/// 첫 표·도형·그림의 자리와 캡션 글의 셀 번호.
fn object(core: &DocumentCore) -> (usize, usize, u32) {
    let paragraphs = &core.document().sections[0].paragraphs;
    paragraphs
        .iter()
        .enumerate()
        .find_map(|(paragraph, owner)| {
            let (control, cell) =
                owner
                    .controls
                    .iter()
                    .enumerate()
                    .find_map(|(control, item)| match item {
                        Control::Table(_) | Control::Shape(_) => Some((control, 65534)),
                        Control::Picture(_) => Some((control, 0)),
                        _ => None,
                    })?;
            Some((paragraph, control, cell))
        })
        .unwrap()
}

/// `앞 문단`, 개체가 놓인 빈 문단, `뒤 문단`. 커서는 캡션 끝에 있다.
fn captioned(kind: &str) -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "앞 문단").unwrap();
    core.split_paragraph_native(0, 0, 4, None).unwrap();
    core.split_paragraph_native(0, 1, 0, None).unwrap();
    core.insert_text_native(0, 2, 0, "뒤 문단").unwrap();
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(at(1, 0))).unwrap();
    match kind {
        "table" => run(
            &mut editor,
            json!({ "command": "createTable", "rows": 1, "columns": 2 }),
        ),
        "picture" => {
            let mut image = std::io::Cursor::new(Vec::new());
            image::DynamicImage::new_rgb8(40, 30)
                .write_to(&mut image, image::ImageFormat::Png)
                .unwrap();
            let revision = editor.session().revision();
            editor.insert_picture(revision, image.get_ref()).unwrap();
        }
        _ => run(
            &mut editor,
            json!({ "command": "insertShape", "shape": kind, "width": 7200, "height": 3600 }),
        ),
    }
    let saved = editor.prepare_save(NativeSaveFormat::Hwpx).unwrap();
    let mut core = DocumentCore::from_bytes(saved.bytes()).unwrap();
    let (paragraph, control, cell) = object(&core);
    match kind {
        "table" => core.set_table_properties_native(0, paragraph, control, HAS_CAPTION),
        "picture" => core.set_picture_properties_native(0, paragraph, control, HAS_CAPTION),
        _ => core.set_shape_properties_native(0, paragraph, control, HAS_CAPTION),
    }
    .unwrap();
    let mut position = at(paragraph as u32, 0);
    position.cell_path.push(NativeCellPathEntry {
        control: control as u32,
        cell,
        paragraph: 0,
    });
    let text = &caption_of(&core).paragraphs[0];
    position.scalar_offset = text.text.chars().count() as u32;
    // 글 끝에 있는 캡션 번호의 뒤에 선다.
    position.inline_affinity = text
        .control_text_positions()
        .iter()
        .filter(|&&offset| offset >= position.scalar_offset as usize)
        .count() as u32;
    NativeEditor::new(NativeDocumentSession::from_core(core), caret(position)).unwrap()
}

fn caption_of(core: &DocumentCore) -> &Caption {
    let (paragraph, control, _) = object(core);
    let caption = match &core.document().sections[0].paragraphs[paragraph].controls[control] {
        Control::Table(table) => table.caption.as_ref(),
        Control::Picture(picture) => picture.caption.as_ref(),
        Control::Shape(shape) => shape.drawing().and_then(|drawing| drawing.caption.as_ref()),
        _ => None,
    };
    caption.unwrap()
}

fn caption(editor: &NativeEditor) -> Vec<String> {
    caption_of(editor.session().document())
        .paragraphs
        .iter()
        .map(|paragraph| paragraph.text.clone())
        .collect()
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
fn a_caption_is_typed_split_and_clicked_on_the_page() {
    for kind in ["table", "rectangle", "picture"] {
        let mut editor = captioned(kind);
        let number = caption(&editor).remove(0);
        type_text(&mut editor, "설명");
        assert_eq!(caption(&editor), [format!("{number}설명")], "{kind}");

        // 커서 자리와 글 오른쪽 빈자리를 눌러도 캡션 글로 간다.
        let focus = editor.selection().focus.clone();
        let core = editor.session().document();
        let rect = core.native_caret_rect(&focus).unwrap();
        for x in [rect.x - 1.0, rect.x + 5.0] {
            let hit = core
                .native_hit_test(rect.page, x, rect.y + rect.height / 2.0)
                .unwrap();
            assert_eq!(hit.position, focus, "{kind}: {rect:?}");
        }

        run(&mut editor, json!({ "command": "splitParagraph" }));
        type_text(&mut editor, "둘째 줄");
        assert_eq!(
            caption(&editor),
            [format!("{number}설명"), "둘째 줄".into()]
        );
        for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
            let saved = reopened(&mut editor, format);
            assert_eq!(caption(&saved), caption(&editor), "{kind} {format:?}");
        }
        let mut start = editor.selection().focus.clone();
        start.scalar_offset = 0;
        select(&mut editor, start);
        run(&mut editor, json!({ "command": "joinPreviousParagraph" }));
        assert_eq!(caption(&editor), [format!("{number}설명둘째 줄")]);
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert_eq!(
            caption(&editor),
            [format!("{number}설명"), "둘째 줄".into()]
        );
    }
}

/// 위아래 화살표는 캡션의 문단을 차례로 지나 본문으로 나간다.
#[test]
fn arrows_pass_through_a_caption_into_the_body() {
    for kind in ["table", "rectangle"] {
        let mut editor = captioned(kind);
        let mut start = editor.selection().focus.clone();
        type_text(&mut editor, "첫째");
        run(&mut editor, json!({ "command": "splitParagraph" }));
        type_text(&mut editor, "둘째");
        let second = editor.selection().focus.cell_path.clone();
        assert_ne!(second, start.cell_path);
        start.scalar_offset = 0;
        start.inline_affinity = 0;
        for (command, outside, between) in [
            ("moveUp", "앞 문단", None),
            ("moveDown", "뒤 문단", Some(&second)),
        ] {
            select(&mut editor, start.clone());
            let mut visited = Vec::new();
            for _ in 0..4 {
                run(&mut editor, json!({ "command": command }));
                visited.push(editor.selection().focus.clone());
            }
            let last = visited.last().unwrap();
            assert!(last.cell_path.is_empty(), "{kind} {command}: {visited:?}");
            assert_eq!(body_text(&editor, last.paragraph), outside, "{kind}");
            if let Some(path) = between {
                assert_eq!(&visited[0].cell_path, path, "{kind}: {visited:?}");
            }
        }
    }
}

/// 캡션은 표의 셀이 아니므로 셀을 옮기거나 고치는 명령을 받지 않는다.
#[test]
fn cell_commands_are_refused_in_a_caption() {
    let mut editor = captioned("table");
    let position = editor.selection().focus.clone();
    let text = json!({ "anchor": position, "focus": position });
    let revision = editor.session().revision();
    for command in [
        json!({ "command": "navigateTableCell", "direction": "next" }),
        json!({ "command": "advanceTableCell" }),
        json!({ "command": "editTableGrid", "selection": text, "action": { "kind": "deleteRow" } }),
        json!({ "command": "editTableTools", "selection": text, "action": { "kind": "split" } }),
        json!({ "command": "formatTableCells", "selection": text, "properties": { "paddingLeft": 300 } }),
    ] {
        assert!(attempt(&mut editor, command.clone()).is_err(), "{command}");
        assert_eq!(editor.session().revision(), revision, "{command}");
    }
}

#[test]
fn a_long_caption_keeps_its_line_through_undo_and_redo() {
    for (kind, repeat) in [("table", 8), ("picture", 1)] {
        let mut editor = captioned(kind);
        let lines = |editor: &NativeEditor| -> Vec<Vec<(i32, i32)>> {
            let paragraphs = &editor.session().document().document().sections[0].paragraphs;
            let line = |para: &Paragraph| {
                let lines = para.line_segs.iter();
                lines
                    .map(|line| (line.vertical_pos, line.line_height))
                    .collect()
            };
            paragraphs.iter().map(line).collect()
        };
        let before = lines(&editor);
        let start = editor.selection().focus.clone();
        type_text(
            &mut editor,
            &"개체 너비보다 훨씬 긴 설명을 이어 쓴다. ".repeat(repeat),
        );
        let after = lines(&editor);
        let core = editor.session().document();
        let rect = |position: &NativeTextPosition| core.native_caret_rect(position).unwrap();
        let last = rect(&editor.selection().focus);
        assert!(last.y > rect(&start).y, "{kind}: 캡션이 한 줄이다");
        let paragraphs = &core.document().sections[0].paragraphs;
        let below = paragraphs.iter().position(|para| para.text == "뒤 문단");
        assert!(
            last.y + last.height <= rect(&at(below.unwrap() as u32, 0)).y + 1.0,
            "{kind}: 뒤 문단이 캡션에 겹친다"
        );

        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert_eq!(lines(&editor), before, "{kind}");
        let revision = editor.session().revision();
        editor.redo(revision).unwrap();
        assert_eq!(lines(&editor), after, "{kind}");
    }
}

#[test]
fn a_table_pasted_in_a_caption_survives_saving() {
    for kind in ["table", "picture", "rectangle"] {
        let mut editor = captioned(kind);
        let revision = editor.session().revision();
        for command in [
            json!({ "command": "createTable", "rows": 1, "columns": 1 }),
            json!({ "command": "insertShape", "shape": "rectangle", "width": 7200, "height": 3600 }),
            json!({ "command": "insertEquation", "script": "x" }),
        ] {
            assert!(attempt(&mut editor, command.clone()).is_err(), "{command}");
        }
        let html = "<p>앞</p><table><tr><td>칸</td></tr></table>";
        editor.paste_html_objects(revision, html).unwrap();
        for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
            let saved = reopened(&mut editor, format);
            let paragraphs = &caption_of(saved.session().document()).paragraphs;
            assert!(paragraphs[0].text.ends_with('앞'), "{kind} {format:?}");
            let Some(Control::Table(table)) = paragraphs[1].controls.first() else {
                panic!("{kind} {format:?}: 캡션에 표가 없다");
            };
            assert_eq!(table.cells[0].paragraphs[0].text, "칸", "{kind} {format:?}");
        }
    }
}
