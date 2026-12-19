//! #7536: a vertically split picture cell creates an empty text paragraph.
//! The source picture owns a tall stored row that must not be copied into it.
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;

const INPUT: &[u8] = include_bytes!("../../samples/issue7536/g3.hwpx");

fn table(core: &DocumentCore) -> &Table {
    match &core.document().sections[0].paragraphs[12].controls[0] {
        Control::Table(table) => table,
        _ => panic!("expected the source picture table"),
    }
}

fn assert_blank_cell(core: &DocumentCore) {
    let table = table(core);
    assert_eq!((table.row_count, table.col_count), (2, 1));
    assert!(table.cells[0]
        .paragraphs
        .iter()
        .any(|p| { p.controls.iter().any(|c| matches!(c, Control::Picture(_))) }));
    let cell = &table.cells[1];
    assert_eq!(cell.paragraphs.len(), 1);
    let paragraph = &cell.paragraphs[0];
    assert!(paragraph.text.is_empty() && paragraph.controls.is_empty());
    assert!(
        paragraph
            .line_segs
            .iter()
            .all(|line| line.line_height <= 1600),
        "new blank paragraph retains picture geometry: {:?}",
        paragraph.line_segs
    );
    let cursor: serde_json::Value = serde_json::from_str(
        &core
            .get_cursor_rect_in_cell_native(0, 12, 0, 1, 0, 0)
            .unwrap(),
    )
    .unwrap();
    assert!(
        cursor["height"]
            .as_f64()
            .is_some_and(|height| height > 0.0 && height <= 30.0),
        "blank cell caret must use a normal text line: {cursor}"
    );
}

#[test]
fn vertical_split_keeps_picture_and_gives_new_cell_a_text_line() {
    let mut core = DocumentCore::from_bytes(INPUT).unwrap();
    assert_eq!(
        table(&core).cells[0].paragraphs[0].line_segs[0].line_height,
        28421
    );
    core.merge_table_cells_native(0, 12, 0, 0, 0, 1, 0).unwrap();
    core.split_table_cell_native(0, 12, 0, 0, 0).unwrap();
    assert_blank_cell(&core);
    for _ in 0..2 {
        core = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        assert_blank_cell(&core);
    }
    let reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    assert_blank_cell(&reopened);
}
