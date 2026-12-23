//! 빈 첫 칸과 글이 있는 칸을 합치면 첫 칸의 빈 문단을 남기지 않는다.
//!
//! 한글 2022 실측: 빈 문단 하나뿐인 칸은 자리와 상관없이 버리고, 나머지 칸은 문단을
//! 모두 남긴다. 합칠 칸이 모두 비었으면 첫 칸의 빈 문단 하나가 남는다.

use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

fn table_of(doc: &HwpDocument, (para, ctrl): (usize, usize)) -> &Table {
    match &doc.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Table(table) => table,
        _ => panic!("표 컨트롤"),
    }
}

fn document_with_row(cols: u16) -> (HwpDocument, (usize, usize)) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    let created = doc
        .create_table_native(0, 0, 0, 1, cols)
        .expect("표 만들기");
    let parsed: serde_json::Value = serde_json::from_str(&created).expect("createTable JSON");
    let index = |key: &str| parsed[key].as_u64().expect(key) as usize;
    let at = (index("paraIdx"), index("controlIdx"));
    (doc, at)
}

fn type_in(doc: &mut HwpDocument, at: (usize, usize), cell: usize, text: &str) {
    doc.insert_text_in_cell_native(0, at.0, at.1, cell, 0, 0, text)
        .expect("칸 글자");
}

fn merged_texts(doc: &HwpDocument, at: (usize, usize)) -> Vec<String> {
    let cell = table_of(doc, at).cell_at(0, 0).expect("합친 칸");
    cell.paragraphs.iter().map(|p| p.text.clone()).collect()
}

#[test]
fn merging_empty_first_cell_with_text_leaves_no_blank_line() {
    let (mut doc, at) = document_with_row(3);
    type_in(&mut doc, at, 2, "가가");

    doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 0, 2)
        .expect("칸 합치기");

    assert_eq!(merged_texts(&doc, at), vec!["가가"]);

    for (name, bytes) in [
        ("HWP", doc.export_hwp_native().expect("HWP 저장")),
        ("HWPX", doc.export_hwpx_native().expect("HWPX 저장")),
    ] {
        let reopened = HwpDocument::from_bytes(&bytes).expect("다시 열기");
        assert_eq!(merged_texts(&reopened, at), vec!["가가"], "{name}");
    }
}

#[test]
fn merging_keeps_first_cell_with_several_empty_paragraphs() {
    let (mut doc, at) = document_with_row(2);
    doc.split_paragraph_in_cell_native(0, at.0, at.1, 0, 0, 0, None)
        .expect("첫 칸 문단 나누기");
    type_in(&mut doc, at, 1, "가가");

    doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 0, 1)
        .expect("칸 합치기");

    assert_eq!(merged_texts(&doc, at), vec!["", "", "가가"]);
}

#[test]
fn merging_only_empty_cells_keeps_one_paragraph() {
    let (mut doc, at) = document_with_row(3);

    doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 0, 2)
        .expect("칸 합치기");

    assert_eq!(merged_texts(&doc, at), vec![""]);
}

#[test]
fn merging_keeps_a_field_in_the_first_cell() {
    let (mut doc, at) = document_with_row(2);
    doc.insert_click_here_field_at_in_cell(0, at.0, at.1, 0, 0, 0, false, "이름", "", "name", true)
        .expect("첫 칸 누름틀");
    type_in(&mut doc, at, 1, "가가");
    doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 0, 1)
        .expect("칸 합치기");
    let check = |doc: &HwpDocument| {
        let cell = table_of(doc, at).cell_at(0, 0).expect("합친 칸");
        assert_eq!(cell.paragraphs.len(), 2);
        assert!(matches!(
            cell.paragraphs[0].controls.as_slice(),
            [Control::Field(_)]
        ));
        assert_eq!(cell.paragraphs[0].field_ranges.len(), 1);
        assert_eq!(cell.paragraphs[1].text, "가가");
    };
    check(&doc);
    let hwp = doc.export_hwp_native().expect("HWP 저장");
    check(&HwpDocument::from_bytes(&hwp).expect("HWP 재열기"));
    let hwpx = doc.export_hwpx_native().expect("HWPX 저장");
    check(&HwpDocument::from_bytes(&hwpx).expect("HWPX 재열기"));
}
