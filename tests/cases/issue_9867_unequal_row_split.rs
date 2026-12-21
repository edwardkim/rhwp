//! #9867 셀 분할의 높이 분배 선택을 보존한다.
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

fn text_document(text: &str) -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, text).unwrap();
    doc
}

#[test]
fn issue_9867_split_equal_row_height() {
    let mut heights = vec![];
    for equal in [false, true] {
        let mut doc = text_document("");
        doc.create_table_native(0, 0, 0, 1, 1).unwrap();
        doc.split_table_cell_into_native(0, 0, 2, 0, 0, 2, 1, equal, false)
            .unwrap();
        let p = &doc.document().sections[0].paragraphs[0];
        let Control::Table(table) = &p.controls[2] else {
            panic!("expected table")
        };
        let values: Vec<_> = table.cells.iter().map(|cell| cell.height).collect();
        println!("equal={equal} heights={values:?}");
        heights.push(values);
    }
    assert_eq!(heights[0], [1282, 0]);
    assert_eq!(heights[1][0], heights[1][1]);
}
