//! 합친 칸의 선은 왼쪽·위가 첫 칸, 오른쪽·아래가 마지막 칸에서 온다.
//!
//! 한글 2022 실측: 칸마다 네 변의 선 종류가 다른 4×4 표에서 1×2·2×1·2×2·1×3을 합치면
//! 합친 칸은 첫 칸의 왼쪽·위 선과 배경, 마지막 칸의 오른쪽·아래 선을 가진다.

use rhwp::model::control::Control;
use rhwp::model::style::{BorderFill, BorderLine, BorderLineType};
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

const FIRST: BorderLineType = BorderLineType::Dash;
const LAST: BorderLineType = BorderLineType::Dot;

fn index(answer: &serde_json::Value, key: &str) -> usize {
    answer[key].as_u64().expect(key) as usize
}

fn document_with_table(rows: u16, cols: u16) -> (HwpDocument, (usize, usize)) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    let created = doc
        .create_table_native(0, 0, 0, rows, cols)
        .expect("표 만들기");
    let answer: serde_json::Value = serde_json::from_str(&created).expect("createTable JSON");
    let at = (index(&answer, "paraIdx"), index(&answer, "controlIdx"));
    (doc, at)
}

/// 네 변이 같은 종류이고 배경색이 있는 칸 속성.
fn look(line: BorderLineType, fill: &str) -> String {
    let border = serde_json::json!({"type": line as u8, "width": 6, "color": "#0000ff"});
    serde_json::json!({
        "borderLeft": border, "borderRight": border,
        "borderTop": border, "borderBottom": border,
        "fillType": "solid", "fillColor": fill,
    })
    .to_string()
}

fn table_of(doc: &HwpDocument, (para, ctrl): (usize, usize)) -> &Table {
    match &doc.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Table(table) => table,
        _ => panic!("표 컨트롤"),
    }
}

fn fill_at<'a>(doc: &'a HwpDocument, table: &Table, row: u16, col: u16) -> &'a BorderFill {
    let id = table.cell_at(row, col).expect("칸").border_fill_id;
    &doc.document().doc_info.border_fills[usize::from(id) - 1]
}

fn line_types(fill: &BorderFill) -> [BorderLineType; 4] {
    fill.borders.map(|border: BorderLine| border.line_type)
}

/// `rows`×`cols` 범위를 합치기 전 첫 칸은 파선, 마지막 칸은 점선으로 두고 결과를 본다.
fn assert_merged_corners(rows: u16, cols: u16) {
    let name = format!("{rows}x{cols}");
    let (mut doc, at) = document_with_table(4, 4);
    let last = usize::from((rows - 1) * 4 + cols - 1);
    doc.set_cell_properties_native(0, at.0, at.1, 0, &look(FIRST, "#ffcccc"))
        .expect("첫 칸");
    doc.set_cell_properties_native(0, at.0, at.1, last, &look(LAST, "#ccffcc"))
        .expect("마지막 칸");
    let first_fill = fill_at(&doc, table_of(&doc, at), 0, 0).fill.clone();

    doc.merge_table_cells_native(0, at.0, at.1, 0, 0, rows - 1, cols - 1)
        .expect("칸 합치기");

    let check = |doc: &HwpDocument, stage: &str| {
        let merged = fill_at(doc, table_of(doc, at), 0, 0);
        assert_eq!(
            line_types(merged),
            [FIRST, LAST, FIRST, LAST],
            "{name} {stage}"
        );
        assert_eq!(
            merged.fill.solid, first_fill.solid,
            "{name} {stage}: 배경은 첫 칸"
        );
    };
    check(&doc, "합친 뒤");
    let hwp = doc.export_hwp_native().expect("HWP 저장");
    check(&HwpDocument::from_bytes(&hwp).expect("HWP 열기"), "HWP");
    let hwpx = doc.export_hwpx_native().expect("HWPX 저장");
    check(&HwpDocument::from_bytes(&hwpx).expect("HWPX 열기"), "HWPX");
}

#[test]
fn merged_cell_takes_right_and_bottom_borders_from_last_cell() {
    for (rows, cols) in [(1, 2), (2, 1), (2, 2), (1, 3)] {
        assert_merged_corners(rows, cols);
    }
}

/// 연 문서는 테두리 레코드의 원본 바이트를 들고 있다. 그 바이트가 새 테두리로 옮겨가면
/// 저장할 때 마지막 칸의 선이 사라진다.
#[test]
fn merged_borders_survive_saving_a_reopened_document() {
    let (mut doc, at) = document_with_table(2, 2);
    doc.set_cell_properties_native(0, at.0, at.1, 0, &look(FIRST, "#ffcccc"))
        .expect("첫 칸");
    doc.set_cell_properties_native(0, at.0, at.1, 3, &look(LAST, "#ccffcc"))
        .expect("마지막 칸");
    let bytes = doc.export_hwp_native().expect("HWP 저장");
    let mut reopened = HwpDocument::from_bytes(&bytes).expect("HWP 열기");

    reopened
        .merge_table_cells_native(0, at.0, at.1, 0, 0, 1, 1)
        .expect("칸 합치기");

    let bytes = reopened.export_hwp_native().expect("다시 저장");
    let saved = HwpDocument::from_bytes(&bytes).expect("다시 열기");
    assert_eq!(
        line_types(fill_at(&saved, table_of(&saved, at), 0, 0)),
        [FIRST, LAST, FIRST, LAST]
    );
}

/// 표 안의 표도 같은 규칙을 쓴다.
#[test]
fn merging_in_a_nested_table_uses_the_same_borders() {
    let (mut doc, at) = document_with_table(2, 2);
    let host = [(at.1, 0, 0)];
    let created = doc
        .create_table_in_cell_by_path_native(0, at.0, &host, 0, 2, 2, None, None, true)
        .expect("안쪽 표");
    let answer: serde_json::Value = serde_json::from_str(&created).expect("안쪽 표 JSON");
    let path: Vec<(usize, usize, usize)> = answer["cellPath"]
        .as_array()
        .expect("cellPath")
        .iter()
        .map(|step| {
            (
                index(step, "controlIndex"),
                index(step, "cellIndex"),
                index(step, "cellParaIndex"),
            )
        })
        .collect();
    let inner_control = path.last().expect("안쪽 표 경로").0;
    for (cell, props) in [(0, look(FIRST, "#ffcccc")), (3, look(LAST, "#ccffcc"))] {
        doc.set_cell_properties_by_path_native(0, at.0, &path, cell, &props)
            .expect("안쪽 칸");
    }

    doc.merge_table_cells_by_path_native(0, at.0, &path, 0, 0, 1, 1)
        .expect("안쪽 칸 합치기");

    let host_cell = table_of(&doc, at).cell_at(0, 0).expect("바깥 칸");
    let Control::Table(inner) = &host_cell.paragraphs[0].controls[inner_control] else {
        panic!("안쪽 표");
    };
    assert_eq!(
        line_types(fill_at(&doc, inner, 0, 0)),
        [FIRST, LAST, FIRST, LAST]
    );
}

/// 두 칸의 선이 같으면 테두리 정의를 늘리지 않는다.
#[test]
fn merging_cells_with_equal_borders_adds_no_border_definition() {
    let (mut doc, at) = document_with_table(2, 2);
    let before = doc.document().doc_info.border_fills.len();
    let id = table_of(&doc, at)
        .cell_at(0, 0)
        .expect("첫 칸")
        .border_fill_id;

    doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 0, 1)
        .expect("칸 합치기");

    assert_eq!(doc.document().doc_info.border_fills.len(), before);
    assert_eq!(
        table_of(&doc, at)
            .cell_at(0, 0)
            .expect("합친 칸")
            .border_fill_id,
        id
    );
}

#[test]
fn merged_corners_handle_absent_border_fill_on_either_cell() {
    use BorderLineType::None;
    for empty_first in [true, false] {
        let (mut doc, at) = document_with_table(1, 2);
        let empty = usize::from(!empty_first);
        let styled = 1 - empty;
        doc.set_cell_properties_native(0, at.0, at.1, empty, r#"{"borderFillId":0}"#)
            .expect("테두리 없음");
        doc.set_cell_properties_native(0, at.0, at.1, styled, &look(FIRST, "#ffcccc"))
            .expect("테두리 있음");
        assert_eq!(table_of(&doc, at).cells[empty].border_fill_id, 0);
        doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 0, 1)
            .expect("병합");
        let expected = if empty_first {
            [None, FIRST, None, FIRST]
        } else {
            [FIRST, None, FIRST, None]
        };
        let check = |doc: &HwpDocument| {
            let table = table_of(doc, at);
            let merged = table.cell_at(0, 0).expect("병합 셀");
            assert_ne!(merged.border_fill_id, 0, "유효한 모서리 선이 남아야 한다");
            assert_eq!(line_types(fill_at(doc, table, 0, 0)), expected);
        };
        check(&doc);
        let hwp = doc.export_hwp_native().expect("HWP 저장");
        check(&HwpDocument::from_bytes(&hwp).expect("HWP 재열기"));
        let hwpx = doc.export_hwpx_native().expect("HWPX 저장");
        check(&HwpDocument::from_bytes(&hwpx).expect("HWPX 재열기"));
    }
}
