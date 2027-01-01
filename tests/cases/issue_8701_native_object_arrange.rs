//! 관계형. 본문 개체의 묶기·풀기·순서·캡션·지우기와 차트 값, 누른 개체의 주소를 검사한다.
//! 주석 갱신 2026-12-24T05:10:39+09:00.
//! 새 문서와 공개 차트 표본의 컨트롤 소속과 값만 본다. 절대 좌표·쪽수를 고정하지 않으므로
//! 한컴 PDF 대비 Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::model::control::Control;
use rhwp::model::shape::ShapeObject;
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::document_query::NativeDocumentQuery;
use rhwp::native_host::editable_object::NativeObjectAddress;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;
use serde_json::{json, Value};

const CHART: &[u8] = include_bytes!("../../samples/chart/세로막대형/묶은세로막대형.hwpx");

fn caret(paragraph: u32, scalar_offset: u32) -> NativeTextSelection {
    let position = NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset,
        cell_path: Vec::new(),
        inline_affinity: 0,
    };
    NativeTextSelection {
        anchor: position.clone(),
        focus: position,
    }
}

fn open(core: DocumentCore) -> NativeEditor {
    NativeEditor::new(NativeDocumentSession::from_core(core), caret(0, 0)).unwrap()
}

fn blank() -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    open(core)
}

fn attempt(
    editor: &mut NativeEditor,
    command: Value,
) -> Result<Option<NativeObjectAddress>, NativeHostError> {
    let revision = editor.session().revision();
    let command: NativeEditCommand = serde_json::from_value(command).unwrap();
    editor
        .execute_command(revision, command)
        .map(|result| result.object)
}

fn run(editor: &mut NativeEditor, command: Value) {
    attempt(editor, command.clone()).unwrap_or_else(|error| panic!("{command}: {error}"));
}

fn arrange(action: Value) -> Value {
    json!({ "command": "arrangeObjects", "action": action })
}

fn query(editor: &NativeEditor, query: Value) -> Value {
    let query: NativeDocumentQuery = serde_json::from_value(query).unwrap();
    let revision = editor.session().revision();
    let result = editor.session().document_query(revision, query).unwrap();
    serde_json::from_str(&result).unwrap()
}

fn state(editor: &NativeEditor, object: NativeObjectAddress) -> Value {
    query(editor, json!({ "kind": "objectState", "object": object }))
}

fn chart_data(editor: &NativeEditor, object: NativeObjectAddress) -> Value {
    query(editor, json!({ "kind": "chartData", "object": object }))
}

fn type_text(editor: &mut NativeEditor, text: &str) {
    let revision = editor.session().revision();
    editor.replace_selection(revision, text).unwrap();
}

fn undo(editor: &mut NativeEditor) {
    let revision = editor.session().revision();
    editor.undo(revision).unwrap();
}

/// 문서 끝 문단에 도형을 넣는다.
fn shape(editor: &mut NativeEditor, kind: &str) {
    let last = editor.session().document().document().sections[0]
        .paragraphs
        .len() as u32
        - 1;
    let revision = editor.session().revision();
    editor.set_selection(revision, caret(last, 0)).unwrap();
    run(
        editor,
        json!({ "command": "insertShape", "shape": kind, "width": 7200, "height": 3600 }),
    );
}

/// `pick`이 고른 컨트롤의 주소를 차례대로 모은다.
fn objects(editor: &NativeEditor, pick: impl Fn(&Control) -> bool) -> Vec<NativeObjectAddress> {
    let paragraphs = &editor.session().document().document().sections[0].paragraphs;
    let mut found = Vec::new();
    for (paragraph, owner) in paragraphs.iter().enumerate() {
        for (control, item) in owner.controls.iter().enumerate() {
            if pick(item) {
                found.push(NativeObjectAddress {
                    section: 0,
                    paragraph: paragraph as u32,
                    control: control as u32,
                });
            }
        }
    }
    found
}

fn shapes(editor: &NativeEditor) -> Vec<NativeObjectAddress> {
    objects(editor, |control| matches!(control, Control::Shape(_)))
}

fn shape_at(editor: &NativeEditor, object: NativeObjectAddress) -> &ShapeObject {
    let owner =
        &editor.session().document().document().sections[0].paragraphs[object.paragraph as usize];
    match &owner.controls[object.control as usize] {
        Control::Shape(shape) => shape,
        _ => panic!("도형이 아니다"),
    }
}

/// 저장하고 다시 열기를 두 번 되풀이한 편집기.
fn reopened(editor: &mut NativeEditor, format: NativeSaveFormat) -> NativeEditor {
    let again = |editor: &mut NativeEditor| {
        let saved = editor.prepare_save(format).unwrap();
        open(DocumentCore::from_bytes(saved.bytes()).unwrap())
    };
    again(&mut again(editor))
}

#[test]
fn shapes_are_grouped_reordered_and_ungrouped() {
    let mut editor = blank();
    shape(&mut editor, "rectangle");
    shape(&mut editor, "ellipse");
    let before = shapes(&editor);
    assert_eq!(before.len(), 2);
    let order = |editor: &NativeEditor, object| shape_at(editor, object).z_order();
    let to = |object: NativeObjectAddress, to: &str| {
        arrange(json!({ "kind": "order", "object": object, "to": to }))
    };
    run(&mut editor, to(before[0], "front"));
    assert!(order(&editor, before[0]) > order(&editor, before[1]));
    let revision = editor.session().revision();
    run(&mut editor, to(before[0], "front"));
    assert_eq!(editor.session().revision(), revision);
    run(&mut editor, to(before[0], "backward"));
    assert!(order(&editor, before[0]) < order(&editor, before[1]));

    let one = arrange(json!({ "kind": "group", "objects": [before[0]] }));
    assert!(attempt(&mut editor, one).is_err());
    let group = arrange(json!({ "kind": "group", "objects": before }));
    let grouped = attempt(&mut editor, group).unwrap().unwrap();
    assert_eq!(shapes(&editor), [grouped]);
    let ShapeObject::Group(group) = shape_at(&editor, grouped) else {
        panic!("묶은 개체가 아니다");
    };
    assert_eq!(group.children.len(), 2);
    let found = state(&editor, grouped);
    assert_eq!(found["canUngroup"], true);
    assert_eq!(found["canCaption"], false);

    let ungroup =
        |object: NativeObjectAddress| arrange(json!({ "kind": "ungroup", "object": object }));
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let mut saved = reopened(&mut editor, format);
        let address = shapes(&saved).remove(0);
        run(&mut saved, ungroup(address));
        assert_eq!(shapes(&saved).len(), 2, "{format:?}");
    }
    run(&mut editor, ungroup(grouped));
    let after = shapes(&editor);
    assert_eq!(after.len(), 2);
    assert!(attempt(&mut editor, ungroup(after[0])).is_err());
    undo(&mut editor);
    undo(&mut editor);
    assert_eq!(shapes(&editor), before);
}

/// 개체 하나가 없어지고 글은 남으며, 되돌리면 같은 자리에 돌아온다.
fn check_delete(editor: &mut NativeEditor, object: NativeObjectAddress) {
    let host = |editor: &NativeEditor| {
        let document = editor.session().document().document();
        let paragraph = &document.sections[0].paragraphs[object.paragraph as usize];
        (paragraph.text.clone(), paragraph.controls.len())
    };
    let (text, controls) = host(editor);
    assert_eq!(state(editor, object)["canDelete"], true);
    run(
        editor,
        arrange(json!({ "kind": "delete", "object": object })),
    );
    assert_eq!(host(editor), (text.clone(), controls - 1));
    type_text(editor, "자리");
    undo(editor);
    undo(editor);
    assert_eq!(host(editor), (text, controls));
    assert_eq!(state(editor, object)["canDelete"], true);
}

#[test]
fn shapes_equations_and_charts_are_deleted() {
    let mut editor = blank();
    type_text(&mut editor, "앞 문단");
    run(
        &mut editor,
        json!({ "command": "insertEquation", "script": "x over 2", "inline": true }),
    );
    let equation = objects(&editor, |control| matches!(control, Control::Equation(_)))[0];
    check_delete(&mut editor, equation);

    let mut editor = blank();
    shape(&mut editor, "rectangle");
    shape(&mut editor, "ellipse");
    let kept = shapes(&editor);
    check_delete(&mut editor, kept[0]);
    assert_eq!(shapes(&editor), kept);

    let mut editor = open(DocumentCore::from_bytes(CHART).unwrap());
    let chart = shapes(&editor)[0];
    assert_eq!(state(&editor, chart)["isChart"], true);
    check_delete(&mut editor, chart);
}

/// 표는 표 지우기 명령이 지우고, 고정한 개체는 지우지 않는다.
#[test]
fn a_locked_drawing_or_a_table_is_not_deleted_as_a_drawing() {
    let mut editor = blank();
    run(
        &mut editor,
        json!({ "command": "createTable", "rows": 1, "columns": 1 }),
    );
    let delete =
        |object: NativeObjectAddress| arrange(json!({ "kind": "delete", "object": object }));
    let table = objects(&editor, |control| matches!(control, Control::Table(_)))[0];
    assert_eq!(state(&editor, table)["canDelete"], false);
    assert!(attempt(&mut editor, delete(table)).is_err());

    let mut core = DocumentCore::from_bytes(CHART).unwrap();
    let address = shapes(&open(DocumentCore::from_bytes(CHART).unwrap()))[0];
    let mut document = core.document().clone();
    let host = &mut document.sections[0].paragraphs[address.paragraph as usize];
    match &mut host.controls[address.control as usize] {
        Control::Shape(shape) => shape.common_mut().locked = true,
        _ => panic!("차트가 도형이 아니다"),
    }
    core.set_document(document);
    let mut editor = open(core);
    assert_eq!(state(&editor, address)["canDelete"], false);
    assert!(attempt(&mut editor, delete(address)).is_err());
    assert_eq!(shapes(&editor)[0], address);
}

/// 캡션을 만들고 그 안에서 글을 쓴 뒤 자리를 바꾸고 지운다.
#[test]
fn a_caption_is_added_moved_and_removed() {
    for kind in ["rectangle", "table", "picture"] {
        let mut editor = blank();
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
                editor.insert_picture(0, image.get_ref()).unwrap();
            }
            _ => shape(&mut editor, kind),
        }
        let object = objects(&editor, |control| {
            matches!(
                control,
                Control::Shape(_) | Control::Table(_) | Control::Picture(_)
            )
        })[0];
        assert_eq!(state(&editor, object)["caption"], Value::Null);
        assert_eq!(state(&editor, object)["canCaption"], true);
        run(
            &mut editor,
            arrange(json!({ "kind": "setCaption", "object": object })),
        );
        let caption = |editor: &NativeEditor| state(editor, object)["caption"].clone();
        assert_eq!(caption(&editor)["layout"]["side"], "bottom");
        assert_eq!(editor.selection().focus.cell_path.len(), 1, "{kind}");
        let number = caption(&editor)["text"].as_str().unwrap().to_string();
        type_text(&mut editor, "설명");
        assert_eq!(caption(&editor)["text"], format!("{number}설명"));

        let top = json!({ "side": "top", "align": "top", "width": 9000, "spacing": 500 });
        run(
            &mut editor,
            arrange(json!({ "kind": "setCaption", "object": object, "layout": top })),
        );
        assert_eq!(caption(&editor)["layout"], top, "{kind}");
        assert_eq!(caption(&editor)["text"], format!("{number}설명"));
        // 이미 있는 캡션은 커서만 옮긴다.
        let revision = editor.session().revision();
        run(
            &mut editor,
            arrange(json!({ "kind": "setCaption", "object": object })),
        );
        assert_eq!(editor.session().revision(), revision);
        assert_eq!(
            editor.selection().focus.cell_path[0].control,
            object.control
        );

        let remove = arrange(json!({ "kind": "removeCaption", "object": object }));
        run(&mut editor, remove.clone());
        assert_eq!(caption(&editor), Value::Null);
        assert!(editor.selection().focus.cell_path.is_empty());
        let revision = editor.session().revision();
        run(&mut editor, remove);
        assert_eq!(editor.session().revision(), revision);
        undo(&mut editor);
        assert_eq!(caption(&editor)["text"], format!("{number}설명"));
    }
}

#[test]
fn chart_values_and_names_are_edited() {
    let mut editor = open(DocumentCore::from_bytes(CHART).unwrap());
    let object = shapes(&editor)[0];
    let before = chart_data(&editor, object);
    let labels = before["labels"].as_array().unwrap().clone();
    let series = before["series"].as_array().unwrap().clone();
    assert!(labels.len() > 1 && !series.is_empty());
    let mut names: Vec<String> = labels
        .iter()
        .map(|label| label.as_str().unwrap().to_string())
        .collect();
    let mut data: Vec<Value> = series
        .iter()
        .map(|item| {
            let values: Vec<String> = item["values"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| match value {
                    Value::Null => String::new(),
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .collect();
            json!({ "name": item["name"], "values": values })
        })
        .collect();
    let edit = |labels: Option<&[String]>, series: &[Value]| {
        let mut data = json!({ "series": series });
        if let Some(labels) = labels {
            data["labels"] = json!(labels);
        }
        arrange(json!({ "kind": "setChartData", "object": object, "data": data }))
    };
    let revision = editor.session().revision();
    run(&mut editor, edit(Some(&names), &data));
    assert_eq!(editor.session().revision(), revision);

    names[0] = "바뀐 항목".into();
    data[0]["name"] = "바뀐 계열".into();
    data[0]["values"][0] = "42.5".into();
    run(&mut editor, edit(Some(&names), &data));
    let check = |editor: &NativeEditor| {
        let after = chart_data(editor, shapes(editor)[0]);
        assert_eq!(after["labels"][0], "바뀐 항목");
        assert_eq!(after["series"][0]["name"], "바뀐 계열");
        let value = &after["series"][0]["values"][0];
        assert!(value == "42.5" || value == 42.5, "{value}");
    };
    check(&editor);
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        check(&reopened(&mut editor, format));
    }

    // 항목 없이 주면 값과 계열 이름만 바뀐다.
    data[0]["values"][0] = "7".into();
    run(&mut editor, edit(None, &data));
    let after = chart_data(&editor, object);
    let value = &after["series"][0]["values"][0];
    assert!(value == "7" || value == 7, "{value}");
    assert_eq!(after["labels"][0], "바뀐 항목");
    let mut longer = data.clone();
    longer[0]["values"].as_array_mut().unwrap().push("1".into());
    assert!(attempt(&mut editor, edit(None, &longer)).is_err());
    names.pop();
    assert!(matches!(
        attempt(&mut editor, edit(Some(&names), &data)),
        Err(NativeHostError::InvalidArgument(_))
    ));
    data[0]["values"] = json!(vec!["글자"; labels.len()]);
    names.push("끝".into());
    assert!(attempt(&mut editor, edit(Some(&names), &data)).is_err());
    undo(&mut editor);
    undo(&mut editor);
    assert_eq!(chart_data(&editor, object), before);

    let mut other = blank();
    shape(&mut other, "rectangle");
    let rectangle = shapes(&other)[0];
    assert_eq!(state(&other, rectangle)["isChart"], false);
    let refused =
        arrange(json!({ "kind": "setChartData", "object": rectangle, "data": { "series": [] } }));
    assert!(attempt(&mut other, refused).is_err());
}
