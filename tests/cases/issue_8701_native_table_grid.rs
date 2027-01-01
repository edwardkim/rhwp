//! 관계형. 표의 줄·칸을 넣고 지우고 합치고 나눈 뒤 셀의 글과 커서의 소속, 구역 테두리와 저장 뒤 보존을 검사한다.
//! 주석 갱신 2026-12-28T10:56:34+09:00.
//! 합성 문서의 셀 소속과 병합·서식 관계만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::{control::Control, paragraph::Paragraph, table::Table};
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::{NativeDocumentSession, NativeHostError};
use rhwp::DocumentCore;
use serde_json::{json, Value};

const ROWS: &str =
    "<tr><td>가</td><td>나</td><td>다</td></tr><tr><td>라</td><td>마</td><td>바</td></tr>";

fn body(paragraph: u32) -> NativeTextPosition {
    NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset: 0,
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

fn open(html: &str) -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.paste_html_native(0, 0, 0, html).unwrap();
    NativeEditor::new(NativeDocumentSession::from_core(core), caret(body(0))).unwrap()
}

/// 표가 든 문단과 컨트롤의 번호.
fn table_at(paragraphs: &[Paragraph]) -> Option<(usize, usize)> {
    paragraphs.iter().enumerate().find_map(|(index, para)| {
        let is_table = |control: &Control| matches!(control, Control::Table(_));
        Some((index, para.controls.iter().position(is_table)?))
    })
}

/// `nested`이면 첫 셀에 든 표를, 아니면 본문의 표를 그 셀 주소의 틀과 함께 준다.
fn table(editor: &NativeEditor, nested: bool) -> (&Table, NativeTextPosition) {
    let mut paragraphs = &editor.session().document().document().sections[0].paragraphs;
    let mut position = body(0);
    let mut found = None;
    for depth in 0..=usize::from(nested) {
        let (paragraph, control) = table_at(paragraphs).unwrap();
        if depth == 0 {
            position.paragraph = paragraph as u32;
        } else {
            position.cell_path[depth - 1].paragraph = paragraph as u32;
        }
        position.cell_path.push(NativeCellPathEntry {
            control: control as u32,
            cell: 0,
            paragraph: 0,
        });
        let Control::Table(table) = &paragraphs[paragraph].controls[control] else {
            unreachable!()
        };
        paragraphs = &table.cells[0].paragraphs;
        found = Some(&**table);
    }
    (found.unwrap(), position)
}

fn cell(editor: &NativeEditor, nested: bool, row: u16, column: u16) -> NativeTextPosition {
    let (table, mut position) = table(editor, nested);
    position.cell_path.last_mut().unwrap().cell = table.cell_index_at(row, column).unwrap() as u32;
    position
}

/// 줄마다 셀의 글. 합친 셀은 덮은 자리마다 같은 글이 나온다.
fn grid(editor: &NativeEditor, nested: bool) -> Vec<String> {
    let (table, _) = table(editor, nested);
    (0..table.row_count)
        .map(|row| {
            (0..table.col_count)
                .map(|column| {
                    let cell = &table.cells[table.cell_index_at(row, column).unwrap()];
                    let text: String = cell.paragraphs.iter().map(|p| p.text.as_str()).collect();
                    if text.is_empty() {
                        "-".into()
                    } else {
                        text
                    }
                })
                .collect::<Vec<String>>()
                .join(" ")
        })
        .collect()
}

fn attempt(
    editor: &mut NativeEditor,
    selection: NativeTextSelection,
    action: Value,
) -> Result<(), NativeHostError> {
    let revision = editor.session().revision();
    let command: NativeEditCommand = serde_json::from_value(
        json!({ "command": "editTableGrid", "selection": selection, "action": action }),
    )
    .unwrap();
    editor.execute_command(revision, command).map(drop)
}

/// 저장하고 다시 열기를 두 번 되풀이한 편집기.
fn reopened(editor: &mut NativeEditor, format: NativeSaveFormat) -> NativeEditor {
    let again = |editor: &mut NativeEditor| {
        let saved = editor.prepare_save(format).unwrap();
        let core = DocumentCore::from_bytes(saved.bytes()).unwrap();
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(body(0))).unwrap()
    };
    again(&mut again(editor))
}

fn check_grid(nested: bool) {
    let html = if nested {
        format!("<table><tr><td><table>{ROWS}</table></td><td>밖</td></tr></table>")
    } else {
        format!("<table>{ROWS}</table>")
    };
    let mut editor = open(&html);
    let before = grid(&editor, nested);
    assert_eq!(before, ["가 나 다", "라 마 바"]);
    // 넣고 지운 뒤의 표와, 커서가 남아야 할 셀.
    let steps = [
        (
            "insertRowAbove",
            vec!["가 나 다", "- - -", "라 마 바"],
            (2, 1),
        ),
        (
            "insertRowBelow",
            vec!["가 나 다", "라 마 바", "- - -"],
            (1, 1),
        ),
        ("insertColumnLeft", vec!["가 - 나 다", "라 - 마 바"], (1, 2)),
        (
            "insertColumnRight",
            vec!["가 나 - 다", "라 마 - 바"],
            (1, 1),
        ),
        ("deleteRow", vec!["가 나 다"], (0, 1)),
        ("deleteColumn", vec!["가 다", "라 바"], (1, 1)),
    ];
    for (kind, after, (row, column)) in steps {
        let start = caret(cell(&editor, nested, 1, 1));
        attempt(&mut editor, start, json!({ "kind": kind })).unwrap();
        assert_eq!(grid(&editor, nested), after, "{kind}");
        let expected = caret(cell(&editor, nested, row, column));
        assert_eq!(editor.selection(), &expected, "{kind}");
        for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
            assert_eq!(
                grid(&reopened(&mut editor, format), nested),
                after,
                "{kind}"
            );
        }
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert_eq!(grid(&editor, nested), before, "{kind}");
    }
}

#[test]
fn rows_and_columns_are_added_and_removed_around_the_caret_cell() {
    check_grid(false);
}

#[test]
fn a_table_inside_a_cell_is_edited_in_place() {
    check_grid(true);
}

#[test]
fn cells_are_merged_split_and_unmerged() {
    let mut editor = open(&format!("<table>{ROWS}</table>"));
    let block = NativeTextSelection {
        anchor: cell(&editor, false, 0, 0),
        focus: cell(&editor, false, 1, 1),
    };
    let one = caret(block.anchor.clone());
    let refused = |editor: &mut NativeEditor, selection: &NativeTextSelection, action: Value| {
        let revision = editor.session().revision();
        attempt(editor, selection.clone(), action).unwrap_err();
        assert_eq!(editor.session().revision(), revision);
    };
    refused(&mut editor, &one, json!({ "kind": "merge" }));
    refused(&mut editor, &one, json!({ "kind": "unmerge" }));
    let split = |rows: u16, columns: u16| {
        json!({ "kind": "split", "rows": rows, "columns": columns,
            "equalRowHeight": false, "mergeFirst": false })
    };
    refused(&mut editor, &one, split(1, 1));
    refused(&mut editor, &one, split(0, 2));

    attempt(&mut editor, block, json!({ "kind": "merge" })).unwrap();
    let merged = |editor: &NativeEditor| {
        let (table, _) = table(editor, false);
        let cell = &table.cells[table.cell_index_at(0, 0).unwrap()];
        (cell.row_span, cell.col_span, table.cells.len())
    };
    assert_eq!(merged(&editor), (2, 2, 3));
    let first = grid(&editor, false)[0].clone();
    for text in ["가", "나", "라", "마"] {
        assert!(first.contains(text), "{first}");
    }
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        assert_eq!(merged(&reopened(&mut editor, format)), (2, 2, 3));
    }
    let one = caret(cell(&editor, false, 0, 0));
    attempt(&mut editor, one.clone(), json!({ "kind": "unmerge" })).unwrap();
    assert_eq!(merged(&editor), (1, 1, 6));

    // 셀 하나를 둘로 나누면 그 줄의 다른 셀은 그대로다.
    let last = caret(cell(&editor, false, 0, 2));
    attempt(&mut editor, last, split(1, 2)).unwrap();
    let (found, _) = table(&editor, false);
    assert_eq!(
        (found.cells.len(), found.row_count, found.col_count),
        (7, 2, 4)
    );
    assert!(grid(&editor, false)[1].ends_with("바 바"));
}

#[test]
fn a_protected_cell_keeps_the_table_as_it_is() {
    let mut editor = open(&format!("<table>{ROWS}</table>"));
    let one = caret(cell(&editor, false, 0, 0));
    let revision = editor.session().revision();
    let protect: NativeEditCommand = serde_json::from_value(json!({
        "command": "formatTableCells", "selection": one, "properties": { "cellProtect": true },
    }))
    .unwrap();
    editor.execute_command(revision, protect).unwrap();
    let revision = editor.session().revision();
    let other = caret(cell(&editor, false, 1, 1));
    assert!(matches!(
        attempt(&mut editor, other, json!({ "kind": "insertRowBelow" })),
        Err(NativeHostError::Unsupported(_))
    ));
    let outside = editor.selection().clone();
    let outside = NativeTextSelection {
        anchor: body(0),
        focus: outside.focus,
    };
    assert!(attempt(&mut editor, outside, json!({ "kind": "deleteRow" })).is_err());
    assert_eq!(editor.session().revision(), revision);
    assert_eq!(grid(&editor, false), ["가 나 다", "라 마 바"]);
}

fn format_cells(
    editor: &mut NativeEditor,
    selection: &NativeTextSelection,
    scope: &str,
    patch: Value,
) {
    let command = serde_json::from_value(json!({
        "command": "formatTableCells", "selection": selection,
        "borderScope": scope, "properties": patch,
    }))
    .unwrap();
    editor
        .execute_command(editor.session().revision(), command)
        .unwrap();
}

fn appearance(editor: &NativeEditor, row: u16, col: u16) -> Value {
    let session = editor.session();
    let selection = caret(cell(editor, false, row, col));
    Value::Object(
        session
            .table_cell_appearance(session.revision(), &selection, false)
            .unwrap()
            .values,
    )
}

#[test]
fn changing_one_cell_fill_does_not_copy_the_zone_outline_to_interior_edges() {
    let mut editor = open(&format!("<table>{ROWS}</table>"));
    let block = NativeTextSelection {
        anchor: cell(&editor, false, 0, 0),
        focus: cell(&editor, false, 1, 1),
    };
    let line = json!({"type": 1, "width": 7, "color": "#951234"});
    format_cells(
        &mut editor,
        &block,
        "asOne",
        json!({
            "borderTop": line, "borderLeft": line, "borderBottom": line, "borderRight": line,
        }),
    );
    let before = appearance(&editor, 0, 0);
    let one = caret(block.anchor.clone());
    format_cells(&mut editor, &one, "each", json!({"fillColor": "#126756"}));
    let check = |editor: &NativeEditor| {
        let after = appearance(editor, 0, 0);
        assert_eq!(after["fillColor"], "#126756");
        assert_eq!(after["borderLeft"], line);
        assert_eq!(after["borderTop"], line);
        assert_eq!(after["borderRight"], before["borderRight"]);
        assert_eq!(after["borderBottom"], before["borderBottom"]);
        assert_ne!(appearance(editor, 1, 1)["fillColor"], after["fillColor"]);
    };
    check(&editor);
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        check(&reopened(&mut editor, format));
    }
}

#[test]
fn clearing_the_middle_of_a_zone_edge_preserves_both_ends_and_the_fill() {
    // 이 문서의 바깥 선은 구역에만 있다. 물리 셀에 같은 선이 있으면 구역의
    // 변 전체를 지우고도 남은 구간을 보존한 것으로 잘못 판정할 수 있다.
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.paste_html_native(0, 0, 0, &format!("<table>{ROWS}</table>"))
        .unwrap();
    let (paragraph, control) = table_at(&core.document().sections[0].paragraphs).unwrap();
    let line = json!({"type": 1, "width": 7, "color": "#951234"});
    let outline = json!({
        "borderTop": line, "borderBottom": line, "borderLeft": line, "borderRight": line,
        "fillType": "solid", "fillColor": "#127654",
    });
    core.set_cell_zone_properties_native(0, paragraph, control, 0, 0, 1, 2, &outline.to_string())
        .unwrap();
    let mut editor =
        NativeEditor::new(NativeDocumentSession::from_core(core), caret(body(0))).unwrap();
    let middle = caret(cell(&editor, false, 0, 1));
    let clear = json!({"borderTop": {"type": 0}});
    format_cells(&mut editor, &middle, "each", clear.clone());
    let check = |editor: &NativeEditor| {
        assert_eq!(appearance(editor, 0, 1)["borderTop"]["type"], 0);
        assert_eq!(appearance(editor, 0, 1)["fillColor"], "#127654");
        for col in [0, 2] {
            assert_eq!(appearance(editor, 0, col)["borderTop"], line);
        }
        assert_eq!(appearance(editor, 1, 1)["borderBottom"], line);
    };
    check(&editor);
    let revision = editor.session().revision();
    format_cells(&mut editor, &middle, "each", clear);
    assert_eq!(editor.session().revision(), revision);
    editor.undo(revision).unwrap();
    assert_eq!(appearance(&editor, 0, 1)["borderTop"], line);
    editor.redo(editor.session().revision()).unwrap();
    check(&editor);
    let first = caret(cell(&editor, false, 0, 0));
    format_cells(
        &mut editor,
        &first,
        "each",
        json!({"borderLeft": {"type": 0}}),
    );
    let check_both = |editor: &NativeEditor| {
        check(editor);
        assert_eq!(appearance(editor, 0, 0)["borderLeft"]["type"], 0);
        assert_eq!(appearance(editor, 1, 0)["borderLeft"], line);
    };
    check_both(&editor);
    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        check_both(&reopened(&mut editor, format));
    }
}
