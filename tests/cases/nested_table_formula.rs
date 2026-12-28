//! 표 안의 표에서 계산식을 계산하고 결과를 그 표의 셀에 쓴다.
//!
//! 기대값은 한/글 2022에서 같은 모양의 표를 만들어 [계산식]과 [블록 합계]를
//! 실행하고 저장한 문서에서 읽었다. 안쪽 표 `3 4 _ / 10 20 _` 의 C1 에서 `=SUM(A1:B1)` 은 7,
//! A3 에서 `=SUM(above)` 는 13 이고, 결과는 안쪽 표의 커서 셀에 들어간다. 첫 줄 앞 두 칸을
//! 합친 표(`3 _ / 10 20 _`)의 C1 에서는 3 이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;

const FORMULA_CELL: (usize, usize, usize) = (0, 0, 0);

fn table_of(controls: &[Control], index: usize) -> &Table {
    match &controls[index] {
        Control::Table(table) => table,
        _ => panic!("컨트롤 {index} 는 표여야 한다"),
    }
}

/// 본문 2×3 표(각 셀에 1000 단위 수)의 B1 안에 3×3 표를 만든다. 본문 표의 컨트롤 번호와
/// 안쪽 표까지의 경로를 준다.
fn nested_document() -> (HwpDocument, usize, Path) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().expect("빈 문서");
    doc.create_table_ex_native(0, 0, 0, 2, 3, true, None, None)
        .expect("본문 표");
    let outer = doc.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|control| matches!(control, Control::Table(_)))
        .expect("본문 표 컨트롤");
    for (cell, text) in [(0, "1000"), (3, "3000"), (4, "4000"), (5, "5000")] {
        doc.insert_text_in_cell_native(0, 0, outer, cell, 0, 0, text)
            .expect("본문 표 셀 입력");
    }
    doc.create_table_in_cell_by_path_native(0, 0, &[(outer, 1, 0)], 0, 3, 3, None, None, true)
        .expect("칸 안 표");
    let mut path = vec![(outer, 1, 0), FORMULA_CELL];
    for (cell, text) in [(0, "3"), (1, "4"), (3, "10"), (4, "20")] {
        path[1].1 = cell;
        doc.insert_text_in_cell_by_path(0, 0, &path, 0, text)
            .expect("안쪽 표 셀 입력");
    }
    path[1] = FORMULA_CELL;
    (doc, outer, path)
}

fn texts(table: &Table) -> Vec<String> {
    table
        .cells
        .iter()
        .map(|cell| cell.paragraphs[0].text.clone())
        .collect()
}

/// (본문 표 셀 글, 안쪽 표 셀 글)
fn both(doc: &HwpDocument, outer: usize) -> (Vec<String>, Vec<String>) {
    let table = table_of(&doc.document().sections[0].paragraphs[0].controls, outer);
    let inner = table_of(&table.cells[1].paragraphs[0].controls, 0);
    (texts(table), texts(inner))
}

fn evaluate(
    doc: &mut HwpDocument,
    path: &Path,
    (row, col): (usize, usize),
    formula: &str,
    write: bool,
) -> f64 {
    let json: Value = serde_json::from_str(
        &doc.evaluate_table_formula_by_path_native(0, 0, path, row, col, formula, write)
            .expect(formula),
    )
    .expect("결과 JSON");
    json["result"].as_f64().expect("숫자 결과")
}

#[test]
fn formula_reads_and_writes_the_inner_table() {
    for (cell, formula, expected, index) in [
        ((0, 2), "=SUM(A1:B1)", 7.0, 2),
        ((0, 2), "=SUM(left)", 7.0, 2),
        ((2, 0), "=SUM(above)", 13.0, 6),
        ((1, 2), "=SUM(A2:B2)", 30.0, 5),
    ] {
        let (mut doc, outer, path) = nested_document();
        let (outer_before, mut inner_expected) = both(&doc, outer);

        assert_eq!(evaluate(&mut doc, &path, cell, formula, false), expected);
        assert_eq!(
            both(&doc, outer),
            (outer_before.clone(), inner_expected.clone()),
            "{formula}: 계산만 할 때는 문서를 바꾸지 않는다"
        );

        assert_eq!(evaluate(&mut doc, &path, cell, formula, true), expected);
        inner_expected[index] = format!("{expected}");
        assert_eq!(
            both(&doc, outer),
            (outer_before, inner_expected),
            "{formula}: 결과는 안쪽 표의 그 셀에만 들어간다"
        );
    }
}

#[test]
fn result_replaces_the_old_value_of_the_cell() {
    let (mut doc, outer, path) = nested_document();
    evaluate(&mut doc, &path, (0, 2), "=PRODUCT(A2:B2)", true);
    evaluate(&mut doc, &path, (0, 2), "=SUM(A1:B1)", true);
    assert_eq!(both(&doc, outer).1[2], "7");
}

#[test]
fn merged_cells_do_not_shift_the_result_cell() {
    let (mut doc, outer, path) = nested_document();
    let mut cell = path.clone();
    cell[1].1 = 1;
    doc.delete_text_in_cell_by_path(0, 0, &cell, 0, 1)
        .expect("B1 비우기");
    doc.merge_table_cells_by_path_native(0, 0, &path, 0, 0, 0, 1)
        .expect("A1:B1 병합");
    // 병합 뒤 셀 번호는 A1=0, C1=1, A2=2 … 로 당겨진다.
    assert_eq!(evaluate(&mut doc, &path, (0, 2), "=SUM(left)", true), 3.0);
    let inner = both(&doc, outer).1;
    assert_eq!(inner[..3], ["3", "3", "10"], "C1 에만 쓴다: {inner:?}");
}

#[test]
fn body_table_path_gives_the_same_result_as_the_flat_call() {
    let (doc, outer, _) = nested_document();
    let (mut flat, mut by_path) = (nested_document().0, doc);
    flat.evaluate_table_formula(0, 0, outer as u32, 1, 2, "=SUM(A2:B2)", true)
        .expect("평면 호출");
    evaluate(
        &mut by_path,
        &vec![(outer, 0, 0)],
        (1, 2),
        "=SUM(A2:B2)",
        true,
    );
    assert_eq!(both(&flat, outer), both(&by_path, outer));
    assert_eq!(both(&flat, outer).0[5], "7000");
}

#[test]
fn covered_coordinate_and_wrong_path_are_rejected_without_changes() {
    let (mut doc, outer, path) = nested_document();
    doc.merge_table_cells_by_path_native(0, 0, &path, 0, 0, 0, 1)
        .expect("A1:B1 병합");
    let before = both(&doc, outer);
    for (target, row, col) in [
        (path.clone(), 0, 1),
        (path.clone(), 9, 0),
        (vec![(outer, 1, 0), (7, 0, 0)], 0, 0),
    ] {
        assert!(
            doc.evaluate_table_formula_by_path_native(0, 0, &target, row, col, "=1+1", true)
                .is_err(),
            "{target:?} ({row}, {col})"
        );
    }
    assert_eq!(both(&doc, outer), before);
}

#[test]
fn formula_replaces_all_digits_after_an_inline_table() {
    let (mut doc, outer, _) = nested_document();
    // B1의 첫 자리는 글자처럼 취급하는 안쪽 표다. 그 뒤에 기존 숫자를 쓴다.
    let address = serde_json::json!([{
        "controlIndex": outer, "cellIndex": 1, "cellParaIndex": 0
    }])
    .to_string();
    doc.replace_text_at_cell_caret_by_path(0, 0, &address, 1, 0, "19")
        .expect("안쪽 표 뒤에 19 입력");
    let (mut expected, inner) = both(&doc, outer);
    assert_eq!(expected[1], "19");

    let path = vec![(outer, 1, 0)];
    assert_eq!(
        evaluate(&mut doc, &path, (0, 1), "=SUM(left)", true),
        1000.0
    );
    expected[1] = "1000".into();
    assert_eq!(
        both(&doc, outer),
        (expected, inner),
        "B1의 두 숫자를 모두 교체하고 안쪽 표와 다른 칸은 보존한다"
    );
}
