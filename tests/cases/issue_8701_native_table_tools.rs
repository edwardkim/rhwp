//! 관계형. 표를 나누고 잇고 계산식을 넣은 뒤 셀의 글·크기·결과의 소속과 저장 뒤 보존을 검사한다.
//! 주석 갱신 2026-12-24T05:05:07+09:00.
//! 합성 문서의 글과 셀 소속만 본다. 절대 좌표·쪽수를 고정하지 않으므로
//! 한컴 PDF 대비 Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use rhwp::model::control::Control;
use rhwp::model::table::Table;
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

fn open(core: DocumentCore) -> NativeEditor {
    NativeEditor::new(NativeDocumentSession::from_core(core), caret(at(0, 0))).unwrap()
}

fn blank() -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    open(core)
}

fn attempt(editor: &mut NativeEditor, command: Value) -> Result<(), NativeHostError> {
    let revision = editor.session().revision();
    let command: NativeEditCommand = serde_json::from_value(command).unwrap();
    editor.execute_command(revision, command).map(|_| ())
}

fn run(editor: &mut NativeEditor, command: Value) {
    attempt(editor, command).unwrap();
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

/// 문서의 표를 (문단, 컨트롤, 표)로 차례대로 모은다.
fn tables(editor: &NativeEditor) -> Vec<(u32, u32, &Table)> {
    let paragraphs = &editor.session().document().document().sections[0].paragraphs;
    paragraphs
        .iter()
        .enumerate()
        .flat_map(|(paragraph, owner)| {
            owner
                .controls
                .iter()
                .enumerate()
                .filter_map(move |(control, item)| match item {
                    Control::Table(table) => {
                        Some((paragraph as u32, control as u32, table.as_ref()))
                    }
                    _ => None,
                })
        })
        .collect()
}

/// 줄마다 셀 글을 모은다.
fn grid(editor: &NativeEditor, table: usize) -> Vec<Vec<String>> {
    let table = tables(editor)[table].2;
    (0..table.row_count)
        .map(|row| {
            (0..table.col_count)
                .map(|column| {
                    let cell = table.cell_index_at(row, column).unwrap();
                    table.cells[cell].paragraphs[0].text.clone()
                })
                .collect()
        })
        .collect()
}

fn cell(editor: &NativeEditor, table: usize, row: u16, column: u16) -> NativeTextPosition {
    let (paragraph, control, table) = tables(editor)[table];
    NativeTextPosition {
        cell_path: vec![NativeCellPathEntry {
            control,
            cell: table.cell_index_at(row, column).unwrap() as u32,
            paragraph: 0,
        }],
        ..at(paragraph, 0)
    }
}

fn block(editor: &NativeEditor, from: (u16, u16), to: (u16, u16)) -> NativeTextSelection {
    range(cell(editor, 0, from.0, from.1), cell(editor, 0, to.0, to.1))
}

fn tool(selection: NativeTextSelection, action: Value) -> Value {
    json!({ "command": "editTableTools", "selection": selection, "action": action })
}

fn table_editor(rows: &[&[&str]]) -> NativeEditor {
    let mut editor = blank();
    run(
        &mut editor,
        json!({ "command": "createTable", "rows": rows.len(), "columns": rows[0].len() }),
    );
    for (row, texts) in rows.iter().enumerate() {
        for (column, text) in texts.iter().enumerate() {
            let position = caret(cell(&editor, 0, row as u16, column as u16));
            select(&mut editor, position);
            type_text(&mut editor, text);
        }
    }
    editor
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
fn a_table_is_split_at_the_caret_row_and_joined_again() {
    let mut editor = table_editor(&[&["1", "2"], &["3", "4"], &["5", "6"]]);
    let top = caret(cell(&editor, 0, 0, 1));
    assert!(attempt(&mut editor, tool(top, json!({ "kind": "split" }))).is_err());
    let second = caret(cell(&editor, 0, 1, 1));
    run(&mut editor, tool(second, json!({ "kind": "split" })));
    assert_eq!(tables(&editor).len(), 2);
    assert_eq!(grid(&editor, 0), [["1", "2"]]);
    assert_eq!(grid(&editor, 1), [["3", "4"], ["5", "6"]]);
    // 커서는 나누기 전에 있던 셀을 따라간다.
    assert_eq!(editor.selection().focus, cell(&editor, 1, 0, 1));

    let first = caret(cell(&editor, 0, 0, 0));
    run(&mut editor, tool(first, json!({ "kind": "joinNext" })));
    assert_eq!(tables(&editor).len(), 1);
    assert_eq!(grid(&editor, 0), [["1", "2"], ["3", "4"], ["5", "6"]]);
    let alone = caret(cell(&editor, 0, 0, 0));
    assert!(attempt(&mut editor, tool(alone, json!({ "kind": "joinNext" }))).is_err());
    undo(&mut editor);
    undo(&mut editor);
    assert_eq!(grid(&editor, 0), [["1", "2"], ["3", "4"], ["5", "6"]]);
}

#[test]
fn a_nested_table_is_split_inside_its_cell() {
    let mut editor = table_editor(&[&["", ""]]);
    let inside = caret(cell(&editor, 0, 0, 1));
    select(&mut editor, inside.clone());
    let revision = editor.session().revision();
    editor
        .paste_html_objects(
            revision,
            "<table><tr><td>위</td></tr><tr><td>아래</td></tr></table>",
        )
        .unwrap();
    let nested = |editor: &NativeEditor| {
        let owner = &tables(editor)[0].2.cells[1];
        owner
            .paragraphs
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .filter(|control| matches!(control, Control::Table(_)))
            .count()
    };
    assert_eq!(nested(&editor), 1);
    let (host, control) = tables(&editor)[0].2.cells[1]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(host, paragraph)| {
            let control = paragraph
                .controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))?;
            Some((host as u32, control as u32))
        })
        .unwrap();
    let mut lower = inside.focus;
    lower.cell_path[0].paragraph = host;
    lower.cell_path.push(NativeCellPathEntry {
        control,
        cell: 1,
        paragraph: 0,
    });
    let split = tool(caret(lower.clone()), json!({ "kind": "split" }));
    run(&mut editor, split);
    assert_eq!(nested(&editor), 2);
    let moved = &editor.selection().focus;
    assert_eq!(moved.cell_path.len(), 2);
    assert!(moved.cell_path[0].paragraph > host);
    assert_eq!(moved.cell_path[1].cell, 0);
    // 표 안의 표에는 계산식을 넣지 않는다.
    let formula = json!({ "kind": "setFormula", "formula": "=1+2", "format": "%g" });
    let nested_caret = caret(moved.clone());
    assert!(matches!(
        attempt(&mut editor, tool(nested_caret, formula)),
        Err(NativeHostError::Unsupported(_))
    ));
}

#[test]
fn cells_get_equal_sizes_without_empty_history() {
    // 첫 칸을 넓히고 둘째 칸을 좁힌 표에서 시작한다.
    let even = table_editor(&[&["1", "2"], &["3", "4"]]);
    let mut document = even.session().document().document().clone();
    let (paragraph, control, _) = tables(&even)[0];
    let host = &mut document.sections[0].paragraphs[paragraph as usize];
    let Control::Table(table) = &mut host.controls[control as usize] else {
        panic!("표가 아니다");
    };
    for cell in &mut table.cells {
        cell.width = if cell.col == 0 {
            cell.width + 1500
        } else {
            cell.width - 1500
        };
    }
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    let mut editor = open(core);
    let first = caret(cell(&editor, 0, 0, 0));
    let widths = |editor: &NativeEditor| -> Vec<u32> {
        let table = tables(editor)[0].2;
        (0..2)
            .map(|column| table.cells[table.cell_index_at(0, column).unwrap()].width)
            .collect()
    };
    let before = widths(&editor);
    assert_ne!(before[0], before[1]);
    let all = json!({
        "command": "editTableTools", "selection": first, "all": true,
        "action": { "kind": "equalizeWidths" },
    });
    run(&mut editor, all.clone());
    let equal = widths(&editor);
    assert!(equal[0].abs_diff(equal[1]) <= 1);
    assert!((equal[0] + equal[1]).abs_diff(before[0] + before[1]) <= 1);
    let revision = editor.session().revision();
    run(&mut editor, all);
    assert_eq!(editor.session().revision(), revision);
    undo(&mut editor);
    assert_eq!(widths(&editor), before);
}

#[test]
fn rows_and_columns_are_swapped_into_cells_or_a_new_table() {
    let mut editor = table_editor(&[&["1", "2", "3"], &["4", "5", "6"], &["", "", ""]]);
    let swap_paste = json!({ "kind": "pasteTransposed" });
    let first = caret(cell(&editor, 0, 0, 0));
    assert!(attempt(&mut editor, tool(first.clone(), swap_paste.clone())).is_err());
    let copied = block(&editor, (0, 0), (1, 2));
    let revision = editor.session().revision();
    run(
        &mut editor,
        tool(copied, json!({ "kind": "copyTransposed" })),
    );
    assert_eq!(editor.session().revision(), revision);
    run(&mut editor, tool(first, swap_paste.clone()));
    assert_eq!(
        grid(&editor, 0),
        [["1", "4", "3"], ["2", "5", "6"], ["3", "6", ""]]
    );
    undo(&mut editor);

    let paragraphs = editor.session().document().document().sections[0]
        .paragraphs
        .len() as u32;
    run(&mut editor, tool(caret(at(paragraphs - 1, 0)), swap_paste));
    assert_eq!(tables(&editor).len(), 2);
    assert_eq!(grid(&editor, 1), [["1", "4"], ["2", "5"], ["3", "6"]]);
    assert_eq!(editor.selection().focus, cell(&editor, 1, 0, 0));
    undo(&mut editor);

    let corner = caret(cell(&editor, 0, 0, 2));
    run(&mut editor, tool(corner, json!({ "kind": "transpose" })));
    assert_eq!(
        grid(&editor, 0),
        [["1", "4", ""], ["2", "5", ""], ["3", "6", ""]]
    );
    assert_eq!(editor.selection().focus, cell(&editor, 0, 2, 0));
}

#[test]
fn a_formula_follows_the_cells_it_reads() {
    let mut editor = table_editor(&[&["10", "20", ""], &["1", "2", "3"]]);
    let total = cell(&editor, 0, 0, 2);
    let preview = |editor: &NativeEditor, formula: &str| {
        query(
            editor,
            json!({
                "kind": "formulaPreview", "position": total, "formula": formula, "format": "%.1f",
            }),
        )
    };
    assert_eq!(preview(&editor, "=A1+B1")["text"], "30.0");
    assert!(preview(&editor, "=A1+(")["error"].is_string());
    let set = |formula: &str| json!({ "kind": "setFormula", "formula": formula, "format": "%g" });
    let own_cell = tool(caret(total.clone()), set("=C1+1"));
    assert!(attempt(&mut editor, own_cell).is_err());
    run(&mut editor, tool(caret(total.clone()), set("=A1+B1")));
    assert_eq!(grid(&editor, 0)[0], ["10", "20", "30"]);
    let formula = |editor: &NativeEditor, position: &NativeTextPosition| {
        query(
            editor,
            json!({ "kind": "cellFormula", "position": position }),
        )["formula"]
            .clone()
    };
    assert_eq!(
        formula(&editor, &total),
        json!({ "formula": "=A1+B1", "format": "%g", "text": "30" })
    );
    let source = cell(&editor, 0, 0, 0);
    assert_eq!(formula(&editor, &source), Value::Null);

    // 셀을 고치면 되돌리기 한 번에 결과까지 함께 바뀐다.
    select(&mut editor, caret(source.clone()));
    type_text(&mut editor, "1");
    assert_eq!(grid(&editor, 0)[0], ["110", "20", "130"]);
    undo(&mut editor);
    assert_eq!(grid(&editor, 0)[0], ["10", "20", "30"]);
    let revision = editor.session().revision();
    editor.redo(revision).unwrap();
    assert_eq!(grid(&editor, 0)[0], ["110", "20", "130"]);

    // 조합한 글도 같다. 취소하면 결과도 돌아온다.
    select(&mut editor, caret(source.clone()));
    let revision = editor.session().revision();
    let id = editor
        .begin_composition(revision)
        .unwrap()
        .composition_id
        .unwrap();
    let preview = editor.update_composition(revision, id, "2").unwrap();
    assert_eq!(grid(&editor, 0)[0], ["2110", "20", "2130"]);
    editor.cancel_composition(preview.revision, id).unwrap();
    assert_eq!(grid(&editor, 0)[0], ["110", "20", "130"]);
    let revision = editor.session().revision();
    let id = editor
        .begin_composition(revision)
        .unwrap()
        .composition_id
        .unwrap();
    let preview = editor.update_composition(revision, id, "3").unwrap();
    editor.commit_composition(preview.revision, id).unwrap();
    assert_eq!(grid(&editor, 0)[0], ["3110", "20", "3130"]);
    undo(&mut editor);
    assert_eq!(grid(&editor, 0)[0], ["110", "20", "130"]);

    // 모바일 입력기가 보내는 편집도 같다.
    let ime = |editor: &mut NativeEditor, edit: Value| {
        let revision = editor.session().revision();
        let context = editor.ime_edit_context(revision).unwrap();
        let edit = serde_json::from_value(edit).unwrap();
        editor.apply_ime_edit(revision, &context, edit).unwrap();
    };
    let first = |text: &str| json!({ "range": { "start": 0, "end": 1 }, "text": text });
    for edit in [
        json!({ "kind": "commit", "replacement": first("7") }),
        json!({ "kind": "commitBatch", "replacements": [first("7")] }),
    ] {
        select(&mut editor, caret(source.clone()));
        ime(&mut editor, edit.clone());
        assert_eq!(grid(&editor, 0)[0], ["710", "20", "730"], "{edit}");
        undo(&mut editor);
        assert_eq!(grid(&editor, 0)[0], ["110", "20", "130"], "{edit}");
    }

    for format in [NativeSaveFormat::Hwp, NativeSaveFormat::Hwpx] {
        let mut saved = reopened(&mut editor, format);
        assert_eq!(formula(&saved, &total)["formula"], "=A1+B1");
        select(&mut saved, caret(source.clone()));
        type_text(&mut saved, "9");
        assert_eq!(grid(&saved, 0)[0], ["9110", "20", "9130"]);
    }

    let remove = tool(caret(total.clone()), json!({ "kind": "removeFormula" }));
    run(&mut editor, remove.clone());
    assert_eq!(grid(&editor, 0)[0], ["110", "20", "130"]);
    assert_eq!(formula(&editor, &total), Value::Null);
    let revision = editor.session().revision();
    run(&mut editor, remove);
    assert_eq!(editor.session().revision(), revision);
}

#[test]
fn a_block_formula_fills_the_empty_edge() {
    let mut editor = table_editor(&[&["1", "2", ""], &["3", "4", ""], &["", "", ""]]);
    let sum = |function: &str| json!({ "kind": "blockFormula", "function": function });
    let ambiguous = block(&editor, (0, 0), (2, 2));
    assert!(attempt(&mut editor, tool(ambiguous, sum("sum"))).is_err());
    let rows = block(&editor, (0, 0), (1, 2));
    run(&mut editor, tool(rows, sum("sum")));
    assert_eq!(
        grid(&editor, 0),
        [["1", "2", "3"], ["3", "4", "7"], ["", "", ""]]
    );
    let columns = block(&editor, (0, 0), (2, 1));
    run(&mut editor, tool(columns, sum("product")));
    assert_eq!(grid(&editor, 0)[2], ["3", "8", ""]);
    undo(&mut editor);
    assert_eq!(grid(&editor, 0)[2], ["", "", ""]);
}

#[test]
fn number_shapes_change_text_and_formula_formats() {
    let mut editor = table_editor(&[&["-1234567", "이름", ""], &["1.5", "", ""]]);
    let formula = json!({ "kind": "setFormula", "formula": "=A1*2", "format": "%g" });
    let total = caret(cell(&editor, 0, 0, 2));
    run(&mut editor, tool(total, formula));
    let all = |change: &str, editor: &NativeEditor| {
        json!({
            "command": "editTableTools", "all": true, "selection": caret(cell(editor, 0, 0, 0)),
            "action": { "kind": "numberFormat", "change": change },
        })
    };
    let command = all("toggleThousands", &editor);
    run(&mut editor, command.clone());
    assert_eq!(grid(&editor, 0)[0], ["-1,234,567", "이름", "-2,469,134"]);
    run(&mut editor, command);
    assert_eq!(grid(&editor, 0)[0], ["-1234567", "이름", "-2469134"]);
    let command = all("addDecimal", &editor);
    run(&mut editor, command);
    assert_eq!(grid(&editor, 0)[0], ["-1234567.0", "이름", "-2469134.0"]);
    assert_eq!(grid(&editor, 0)[1][0], "1.50");
    let command = all("removeDecimal", &editor);
    run(&mut editor, command);
    assert_eq!(grid(&editor, 0)[0], ["-1234567", "이름", "-2469134"]);
    assert_eq!(grid(&editor, 0)[1][0], "1.5");
}
