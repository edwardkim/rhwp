//! 관계형. 스타일과 번호·글머리표 모양이 가리키는 글, 복사한 모양이 닿는 범위와 저장 뒤 보존을 검사한다.
//! 주석 갱신 2026-12-24T04:49:59+09:00.
//! 합성 문서의 글과 모양 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::{control::Control, paragraph::Paragraph};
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

/// 그 자리의 글자·문단 모양. 읽은 뒤 선택을 되돌린다.
fn shape(editor: &mut NativeEditor, position: &NativeTextPosition) -> Value {
    let before = editor.selection().clone();
    let here = caret(position.clone());
    select(editor, here.clone());
    let revision = editor.session().revision();
    let (shape, _) = editor.text_shape(revision, &here, false).unwrap();
    select(editor, before);
    serde_json::to_value(shape).unwrap()
}

fn styles(editor: &NativeEditor) -> Vec<Value> {
    query(editor, json!({ "kind": "styles" }))["styles"]
        .as_array()
        .unwrap()
        .clone()
}

fn style_shape(editor: &NativeEditor, id: &Value) -> Value {
    query(editor, json!({ "kind": "styleShape", "id": id }))
}

fn level(format: &str, number_format: u8) -> Value {
    json!({
        "format": format, "numberFormat": number_format, "start": 1, "align": 0,
        "useInstWidth": true, "autoIndent": true, "widthAdjust": 0, "textOffset": 50,
    })
}

fn lists(editor: &NativeEditor) -> Value {
    query(editor, json!({ "kind": "listDefinitions" }))
}

/// 그 문단의 머리 종류와 번호 모양 번호.
fn head(editor: &mut NativeEditor, paragraph: u32) -> (String, u64) {
    let paragraph = shape(editor, &at(paragraph, 0))["paragraph"].clone();
    (
        paragraph["headType"].as_str().unwrap().to_string(),
        paragraph["numberingId"].as_u64().unwrap(),
    )
}

/// 표 안에 든 표의 첫 셀.
fn nested_cell(editor: &NativeEditor) -> NativeTextPosition {
    let table = |paragraphs: &[Paragraph]| {
        paragraphs.iter().enumerate().find_map(|(index, para)| {
            let control = para
                .controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))?;
            Some((index as u32, control as u32))
        })
    };
    let body = &editor.session().document().document().sections[0].paragraphs;
    let (paragraph, control) = table(body).unwrap();
    let Control::Table(outer) = &body[paragraph as usize].controls[control as usize] else {
        unreachable!()
    };
    let (inner_paragraph, inner_control) = table(&outer.cells[0].paragraphs).unwrap();
    let mut position = at(paragraph, 0);
    position.cell_path = vec![
        NativeCellPathEntry {
            control,
            cell: 0,
            paragraph: inner_paragraph,
        },
        NativeCellPathEntry {
            control: inner_control,
            cell: 0,
            paragraph: 0,
        },
    ];
    position
}

#[test]
fn a_style_is_made_changed_and_deleted_with_its_text() {
    let mut editor = editor("제목 문단\n본문 문단\n끝 문단");
    // 같은 스타일을 머리말과 표 안의 표에서도 쓴다.
    attempt(
        &mut editor,
        json!({
            "command": "editStory",
            "action": { "kind": "openHeaderFooter", "page": 0, "isHeader": true },
        }),
    )
    .unwrap();
    type_text(&mut editor, "머리말 글");
    let header = editor.selection().focus.clone();
    select(&mut editor, caret(at(2, 0)));
    let revision = editor.session().revision();
    editor
        .paste_html_objects(
            revision,
            "<table><tr><td>바깥<table><tr><td>안쪽</td></tr></table></td></tr></table>",
        )
        .unwrap();
    let nested = nested_cell(&editor);

    let count = styles(&editor).len();
    select(&mut editor, caret(at(0, 1)));
    for name in ["", "  ", "줄\n바꿈"] {
        refused(
            &mut editor,
            "editStyle",
            json!({ "kind": "create", "name": name }),
        );
    }
    run(
        &mut editor,
        "editStyle",
        json!({
            "kind": "create", "name": "내 제목", "englishName": "My Title",
            "character": { "fontSize": 2000, "bold": true },
            "paragraph": { "alignment": "center" },
        }),
    );
    let made = styles(&editor);
    assert_eq!(made.len(), count + 1);
    let style = made[count].clone();
    assert_eq!(style["name"], "내 제목");
    assert_eq!(style["englishName"], "My Title");
    assert_eq!(style["characterStyle"], false);
    assert_eq!(style["nextStyleId"], style["id"]);
    let id = style["id"].clone();
    let made = style_shape(&editor, &id);
    assert_eq!(made["character"]["fontSize"], 2000);
    assert_eq!(made["paragraph"]["alignment"], "center");
    // 만들기만 해서는 커서 문단이 바뀌지 않는다.
    assert_ne!(shape(&mut editor, &at(0, 1))["character"]["fontSize"], 2000);

    for place in [at(0, 0), header.clone(), nested.clone()] {
        select(&mut editor, caret(place));
        attempt(
            &mut editor,
            json!({ "command": "applyParagraphStyle", "styleId": id }),
        )
        .unwrap();
    }
    run(
        &mut editor,
        "editStyle",
        json!({
            "kind": "update", "id": id, "name": "큰 제목", "nextStyleId": 0,
            "character": { "fontSize": 2400, "fontFamilies": vec!["함초롬돋움"; 7] },
            "paragraph": { "alignment": "right" },
        }),
    );
    let check = |editor: &mut NativeEditor| {
        for place in [&at(0, 1), &header, &nested] {
            let found = shape(editor, place);
            assert_eq!(found["character"]["fontSize"], 2400, "{place:?}");
            assert_eq!(
                found["character"]["fontFamilies"][0], "함초롬돋움",
                "{place:?}"
            );
            assert_eq!(found["paragraph"]["alignment"], "right", "{place:?}");
        }
        assert_ne!(shape(editor, &at(1, 0))["character"]["fontSize"], 2400);
    };
    check(&mut editor);
    let renamed = &styles(&editor)[count];
    assert_eq!(renamed["name"], "큰 제목");
    assert_eq!(renamed["nextStyleId"], 0);
    for format in BOTH {
        let mut saved = reopened(&mut editor, format);
        assert_eq!(styles(&saved)[count]["name"], "큰 제목");
        check(&mut saved);
    }
    unchanged(
        &mut editor,
        "editStyle",
        json!({
            "kind": "update", "id": id, "name": "큰 제목",
            "character": { "fontSize": 2400 }, "paragraph": { "alignment": "right" },
        }),
    );
    undo(&mut editor);
    assert_eq!(shape(&mut editor, &header)["character"]["fontSize"], 2000);
    let revision = editor.session().revision();
    editor.redo(revision).unwrap();
    check(&mut editor);

    assert!(matches!(
        refused(
            &mut editor,
            "editStyle",
            json!({ "kind": "delete", "id": 0 })
        ),
        NativeHostError::Unsupported(_)
    ));
    refused(
        &mut editor,
        "editStyle",
        json!({ "kind": "delete", "id": count + 1 }),
    );
    run(
        &mut editor,
        "editStyle",
        json!({ "kind": "delete", "id": id }),
    );
    assert_eq!(styles(&editor).len(), count);
    let section = &editor.session().document().document().sections[0];
    assert_eq!(section.paragraphs[0].style_id, 0);
}

#[test]
fn a_character_style_has_no_paragraph_shape() {
    let mut editor = editor("글자 스타일");
    let create = |paragraph: Value| {
        json!({
            "kind": "create", "name": "강조", "characterStyle": true,
            "character": { "bold": true }, "paragraph": paragraph,
        })
    };
    refused(
        &mut editor,
        "editStyle",
        create(json!({ "alignment": "center" })),
    );
    run(&mut editor, "editStyle", create(json!({})));
    let made = styles(&editor).pop().unwrap();
    assert_eq!(made["characterStyle"], true);
    let shape = style_shape(&editor, &made["id"]);
    assert_eq!(shape["paragraph"], json!({}));
    assert_eq!(shape["character"]["bold"], true);
}

#[test]
fn numbering_and_bullets_are_defined_applied_and_restarted() {
    let mut editor = editor("하나\n둘\n셋\n넷");
    let before = lists(&editor)["numberings"].as_array().unwrap().len();
    select(&mut editor, range(at(0, 1), at(1, 1)));
    let levels: Vec<Value> = (1..=7).map(|n| level(&format!("제^{n}조"), 0)).collect();
    refused(
        &mut editor,
        "editStyle",
        json!({ "kind": "defineNumbering", "id": before + 1, "levels": levels }),
    );
    run(
        &mut editor,
        "editStyle",
        json!({ "kind": "defineNumbering", "levels": levels }),
    );
    let made = lists(&editor)["numberings"].as_array().unwrap().clone();
    assert_eq!(made.len(), before + 1);
    let id = before as u64 + 1;
    assert_eq!(made[before]["id"], id);
    assert_eq!(made[before]["levels"][0], levels[0]);
    assert_eq!(head(&mut editor, 0), ("Number".into(), id));
    assert_eq!(head(&mut editor, 1), ("Number".into(), id));
    assert_eq!(head(&mut editor, 2).0, "None");

    // 이미 있는 모양을 다른 문단에 쓴다.
    select(&mut editor, range(at(2, 0), at(3, 1)));
    let apply = json!({ "kind": "applyList", "bullet": false, "id": id, "level": 1 });
    run(&mut editor, "editStyle", apply.clone());
    assert_eq!(head(&mut editor, 3), ("Number".into(), id));
    assert_eq!(shape(&mut editor, &at(3, 0))["paragraph"]["paraLevel"], 1);
    unchanged(&mut editor, "editStyle", apply);
    // 정의를 고치면 그 모양을 쓰는 문단이 모두 따른다.
    let mut changed = made[before]["levels"].as_array().unwrap().clone();
    changed[0]["format"] = "(^1)".into();
    changed[0]["numberFormat"] = 8.into();
    select(&mut editor, caret(at(0, 0)));
    run(
        &mut editor,
        "editStyle",
        json!({ "kind": "defineNumbering", "id": id, "levels": changed }),
    );
    for format in BOTH {
        let mut saved = reopened(&mut editor, format);
        let level = &lists(&saved)["numberings"][before]["levels"][0];
        assert_eq!(level["format"], "(^1)");
        assert_eq!(level["numberFormat"], 8);
        assert_eq!(head(&mut saved, 1), ("Number".into(), id));
    }

    select(&mut editor, caret(at(1, 0)));
    let restart = |restart: Value| json!({ "kind": "restartNumbering", "restart": restart });
    run(
        &mut editor,
        "editStyle",
        restart(json!({ "kind": "new", "start": 5 })),
    );
    unchanged(
        &mut editor,
        "editStyle",
        restart(json!({ "kind": "new", "start": 5 })),
    );
    for format in BOTH {
        let mut saved = reopened(&mut editor, format);
        assert_eq!(head(&mut saved, 1).0, "Number", "{format:?}");
    }
    run(
        &mut editor,
        "editStyle",
        restart(json!({ "kind": "continue" })),
    );

    select(&mut editor, caret(at(3, 0)));
    let bullets = lists(&editor)["bullets"].as_array().unwrap().len();
    run(
        &mut editor,
        "editStyle",
        json!({
            "kind": "defineBullet",
            "bullet": {
                "char": "★", "align": 0, "useInstWidth": true, "autoIndent": true,
                "widthAdjust": 0, "textOffset": 50,
            },
        }),
    );
    let made = lists(&editor)["bullets"].as_array().unwrap().clone();
    assert_eq!(made.len(), bullets + 1);
    assert_eq!(made[bullets]["char"], "★");
    assert_eq!(head(&mut editor, 3), ("Bullet".into(), bullets as u64 + 1));
    undo(&mut editor);
    assert_eq!(head(&mut editor, 3), ("Number".into(), id));
}

/// 개요 문단은 옆 수준의 스타일로, 다른 번호 문단은 수준만 바뀐다.
#[test]
fn outline_and_list_levels_move_one_step() {
    let mut editor = editor("하나\n둘\n셋");
    let id_of = |editor: &NativeEditor, name: &str| {
        let style = styles(editor).into_iter().find(|s| s["name"] == name);
        style.unwrap()["id"].as_u64().unwrap()
    };
    let (first, second) = (id_of(&editor, "개요 1"), id_of(&editor, "개요 2"));
    select(&mut editor, caret(at(0, 0)));
    let command = json!({ "command": "applyParagraphStyle", "styleId": first });
    attempt(&mut editor, command).unwrap();
    select(&mut editor, range(at(1, 0), at(1, 1)));
    let numbered = json!({ "kind": "applyList", "bullet": false, "id": 1, "level": 0 });
    run(
        &mut editor,
        "editStyle",
        json!({ "kind": "defineNumbering", "levels": (1..=7)
            .map(|n| level(&format!("^{n}."), 0)).collect::<Vec<_>>() }),
    );
    run(&mut editor, "editStyle", numbered);

    // 번호가 없는 셋째 문단은 그대로 두고 나머지만 함께 옮긴다.
    select(&mut editor, range(at(0, 0), at(2, 1)));
    let change = |down: bool| json!({ "kind": "changeLevel", "down": down });
    let state = |editor: &mut NativeEditor| {
        let style = editor.session().document().document().sections[0].paragraphs[0].style_id;
        let level = shape(editor, &at(1, 0))["paragraph"]["paraLevel"].clone();
        (u64::from(style), level, head(editor, 2).0)
    };
    let plain = shape(&mut editor, &at(2, 0));
    unchanged(&mut editor, "editStyle", change(false));
    run(&mut editor, "editStyle", change(true));
    assert_eq!(state(&mut editor), (second, 1.into(), "None".into()));
    assert_eq!(shape(&mut editor, &at(2, 0)), plain);
    undo(&mut editor);
    assert_eq!(state(&mut editor), (first, 0.into(), "None".into()));
    for _ in 0..6 {
        run(&mut editor, "editStyle", change(true));
    }
    assert_eq!(state(&mut editor).1, 6);
    unchanged(&mut editor, "editStyle", change(true));
    run(&mut editor, "editStyle", change(false));
    for format in BOTH {
        let mut saved = reopened(&mut editor, format);
        assert_eq!(state(&mut saved), state(&mut editor), "{format:?}");
    }
}

/// 복사한 글자·문단 모양이 다른 글에 그대로 옮겨지고 글과 다른 문단은 그대로다.
#[test]
fn a_copied_format_moves_every_text_property() {
    let mut editor = editor("모양이 있는 글\n받는 글\n그대로인 글");
    let written = range(at(0, 0), at(0, 8));
    select(&mut editor, written.clone());
    attempt(
        &mut editor,
        json!({
            "command": "formatTextShape", "selection": written, "cellBlock": false,
            "paragraph": {
                "alignment": "center", "indent": 2400, "lineSpacing": 210, "keepWithNext": true,
                "tabStops": [{ "position": 9000, "type": 1, "fill": 0 }],
                "borderBottom": { "type": 1, "width": 3, "color": "#aa0000" },
            },
            "character": {
                "bold": true, "fontSize": 1700, "textColor": "#123456", "superscript": true,
                "fontFamilies": ["함초롬바탕", "Arial", null, null, null, null, null],
                "ratios": [80, null, null, null, null, null, null],
                "spacings": [-5, null, null, null, null, null, null],
                "relativeSizes": [90, null, null, null, null, null, null],
                "charOffsets": [3, null, null, null, null, null, null],
            },
        }),
    )
    .unwrap();
    run(
        &mut editor,
        "editStyle",
        json!({
            "kind": "defineBullet",
            "bullet": {
                "char": "★", "align": 0, "useInstWidth": true, "autoIndent": true,
                "widthAdjust": 0, "textOffset": 50,
            },
        }),
    );
    let source = shape(&mut editor, &at(0, 3));
    let untouched = shape(&mut editor, &at(2, 1));
    assert_ne!(source, untouched);

    let paste =
        |selection: &NativeTextSelection| json!({ "kind": "pasteFormat", "selection": selection });
    let target = range(at(1, 0), at(1, 3));
    select(&mut editor, target.clone());
    refused(&mut editor, "editStyle", paste(&target));
    unchanged(
        &mut editor,
        "editStyle",
        json!({ "kind": "copyFormat", "position": at(0, 3) }),
    );
    run(&mut editor, "editStyle", paste(&target));
    assert_eq!(shape(&mut editor, &at(1, 2)), source);
    // 고르지 않은 글자는 글자 모양을 지키고 문단 모양만 따른다.
    let rest = shape(&mut editor, &at(1, 4));
    assert_eq!(rest["character"], untouched["character"]);
    assert_eq!(rest["paragraph"], source["paragraph"]);
    assert_eq!(shape(&mut editor, &at(2, 1)), untouched);
    unchanged(&mut editor, "editStyle", paste(&target));
    let text = |editor: &NativeEditor| {
        let paragraphs = &editor.session().document().document().sections[0].paragraphs;
        paragraphs
            .iter()
            .map(|p| p.text.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(text(&editor), ["모양이 있는 글", "받는 글", "그대로인 글"]);
    for format in BOTH {
        let mut saved = reopened(&mut editor, format);
        assert_eq!(shape(&mut saved, &at(1, 2)), shape(&mut saved, &at(0, 3)));
    }

    // 커서만 있으면 문단 모양만 따른다.
    let end = caret(at(2, 6));
    select(&mut editor, end.clone());
    run(&mut editor, "editStyle", paste(&end));
    let last = shape(&mut editor, &at(2, 3));
    assert_eq!(last["character"], untouched["character"]);
    assert_eq!(last["paragraph"], source["paragraph"]);
}

/// 셀에서 복사하면 고른 셀에 셀의 모양만 옮기고, 셀 이름·보호와 글은 옮기지 않는다.
#[test]
fn a_copied_cell_format_moves_to_other_cells() {
    let mut editor = editor("");
    attempt(
        &mut editor,
        json!({ "command": "createTable", "rows": 2, "columns": 2 }),
    )
    .unwrap();
    let cell = |cell: u32| {
        let mut position = at(0, 0);
        let paragraph = &editor.session().document().document().sections[0].paragraphs;
        position.paragraph = paragraph
            .iter()
            .position(|p| !p.controls.is_empty() && p.text.is_empty())
            .unwrap() as u32;
        let control = paragraph[position.paragraph as usize]
            .controls
            .iter()
            .position(|c| matches!(c, Control::Table(_)))
            .unwrap() as u32;
        position.cell_path = vec![NativeCellPathEntry {
            control,
            cell,
            paragraph: 0,
        }];
        position
    };
    let cells: Vec<_> = (0..4).map(cell).collect();
    let one = |cell: usize| range(cells[cell].clone(), cells[cell].clone());
    let look = |editor: &NativeEditor, cell: usize| {
        let session = editor.session();
        let look = session
            .table_cell_appearance(session.revision(), &one(cell), false)
            .unwrap();
        serde_json::to_value(look).unwrap()["values"].clone()
    };
    attempt(
        &mut editor,
        json!({
            "command": "formatTableCells", "selection": one(0),
            "properties": {
                "fillColor": "#ffeecc", "verticalAlign": 2, "applyInnerMargin": true,
                "paddingLeft": 900, "fieldName": "이름", "isHeader": true,
                "borderTop": { "type": 1, "width": 6, "color": "#0000ff" },
            },
        }),
    )
    .unwrap();
    let (source, before) = (look(&editor, 0), look(&editor, 3));
    let copied = json!({ "kind": "copyFormat", "position": cells[0] });
    unchanged(&mut editor, "editStyle", copied);
    let block = range(cells[1].clone(), cells[3].clone());
    let paste = json!({ "kind": "pasteFormat", "selection": block, "cellBlock": true });
    run(&mut editor, "editStyle", paste);
    for target in [1, 3] {
        let after = look(&editor, target);
        for key in [
            "fillType",
            "fillColor",
            "verticalAlign",
            "paddingLeft",
            "borderTop",
        ] {
            assert_eq!(after[key], source[key], "{target} {key}");
        }
        for key in ["fieldName", "isHeader", "cellProtect", "width", "height"] {
            assert_eq!(after[key], before[key], "{target} {key}");
        }
    }
    // 고르지 않은 셀은 채우기와 여백이 그대로다.
    assert_eq!(look(&editor, 2)["fillType"], "none");
    assert_eq!(look(&editor, 2)["paddingLeft"], before["paddingLeft"]);
    // 마지막에 입힌 셀은 이미 같은 모양이므로 다시 붙여도 달라지지 않는다.
    let again = json!({ "kind": "pasteFormat", "selection": one(3), "cellBlock": true });
    unchanged(&mut editor, "editStyle", again);
    undo(&mut editor);
    assert_eq!(look(&editor, 3), before);
    // 셀을 고르지 않았으면 셀 모양은 옮기지 않는다.
    select(&mut editor, one(3));
    let text = json!({ "kind": "pasteFormat", "selection": one(3) });
    run(&mut editor, "editStyle", text);
    assert_eq!(look(&editor, 3), before);
}
