//! 관계형. 넣은 도형의 종류와 문장 안 수식, 글상자의 소속과 커서를 검사한다.
//! 주석 갱신 2026-12-24T04:33:53+09:00.
//! 합성 문서의 글과 컨트롤 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::model::control::Control;
use rhwp::model::shape::ShapeObject;
use rhwp::native_host::commands::{NativeEditCommand as Command, NativeSimpleShape};
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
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

fn select(editor: &mut NativeEditor, selection: NativeTextSelection) {
    let revision = editor.session().revision();
    editor.set_selection(revision, selection).unwrap();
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

#[test]
fn every_shape_kind_is_inserted_as_its_own_object() {
    use NativeSimpleShape::*;
    let kind = |shape: &ShapeObject| match shape {
        ShapeObject::Polygon(polygon) => format!("polygon {}", polygon.points.len()),
        ShapeObject::Arc(_) => "arc".into(),
        ShapeObject::Line(line) => match &line.connector {
            Some(connector) => format!("connector {:?}", connector.link_type),
            None => "line".into(),
        },
        ShapeObject::Rectangle(_) => "rectangle".into(),
        ShapeObject::Ellipse(_) => "ellipse".into(),
        _ => "other".into(),
    };
    for (shape, expected) in [
        (Triangle, "polygon 3"),
        (Diamond, "polygon 4"),
        (Pentagon, "polygon 5"),
        (Hexagon, "polygon 6"),
        (Arc, "arc"),
        (ConnectorStraight, "connector StraightNoArrow"),
        (ConnectorStraightArrow, "connector StraightOneWay"),
        (ConnectorStroke, "connector StrokeNoArrow"),
        (ConnectorStrokeArrow, "connector StrokeOneWay"),
        (ConnectorArc, "connector ArcNoArrow"),
        (ConnectorArcArrow, "connector ArcOneWay"),
    ] {
        let mut editor = editor("도형");
        run(
            &mut editor,
            Command::InsertShape {
                shape,
                width: 8000,
                height: 6000,
            },
        );
        let shapes = |editor: &NativeEditor| -> Vec<String> {
            editor.session().document().document().sections[0]
                .paragraphs
                .iter()
                .flat_map(|paragraph| &paragraph.controls)
                .filter_map(|control| match control {
                    Control::Shape(shape) => Some(kind(shape)),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(shapes(&editor), [expected]);
        for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
            assert_eq!(shapes(&reopened(&mut editor, format)), [expected]);
        }
    }
}

#[test]
fn an_inline_equation_stays_in_its_sentence() {
    let mut editor = editor("앞뒤");
    select(&mut editor, caret(at(0, 1)));
    let before = editor.session().document().document().sections[0]
        .paragraphs
        .len();
    run(
        &mut editor,
        Command::InsertEquation {
            script: "x over 2".into(),
            font_size: None,
            inline: true,
            color: Some(0x0012_3456),
        },
    );
    let revision = editor.session().revision();
    editor.replace_selection(revision, "은 ").unwrap();
    let paragraphs = &editor.session().document().document().sections[0].paragraphs;
    assert_eq!(paragraphs.len(), before);
    assert_eq!(paragraphs[0].text, "앞은 뒤");
    let place = paragraphs[0]
        .controls
        .iter()
        .position(|control| matches!(control, Control::Equation(eq) if eq.color == 0x0012_3456))
        .expect("수식이 같은 문단에 있어야 한다");
    // 수식은 "앞" 바로 뒤에 있고, 이어 쓴 글은 그 뒤에 온다.
    assert_eq!(paragraphs[0].control_text_positions()[place], 1);
    undo(&mut editor);
    undo(&mut editor);
    let paragraph = &editor.session().document().document().sections[0].paragraphs[0];
    assert_eq!(paragraph.text, "앞뒤");
    assert!(!paragraph
        .controls
        .iter()
        .any(|control| matches!(control, Control::Equation(_))));
}

#[test]
fn typing_goes_into_a_new_text_box() {
    let mut editor = editor("본문");
    run(
        &mut editor,
        Command::InsertShape {
            shape: NativeSimpleShape::TextBox,
            width: 14_400,
            height: 7_200,
        },
    );
    let focus = editor.selection().focus.clone();
    assert_eq!(focus.cell_path.len(), 1);
    let revision = editor.session().revision();
    editor.replace_selection(revision, "상자 글").unwrap();
    let paragraphs = &editor.session().document().document().sections[0].paragraphs;
    let Control::Shape(shape) =
        &paragraphs[focus.paragraph as usize].controls[focus.cell_path[0].control as usize]
    else {
        panic!("글상자가 있어야 한다");
    };
    let text_box = shape.drawing().unwrap().text_box.as_ref().unwrap();
    assert_eq!(text_box.paragraphs[0].text, "상자 글");
}
