//! 관계형 계약: 셀을 나눠 새로 생긴 셀의 선이 원래 셀의 어느 변에서 오는지 검사한다.
//!
//! 한글 2022 실측(셀마다 네 변의 선이 다른 3×3 표를 한 칸씩·블록으로 나눠 HWPX로 저장):
//! 원래 자리에 남는 첫 셀은 네 변이 그대로다. 옆으로 생긴 셀은 왼쪽·오른쪽이 모두 원래 셀의
//! 오른쪽 선(표의 맨 오른쪽 셀이면 왼쪽 선)이고, 아래로 생긴 셀은 위·아래가 모두 원래 셀의
//! 아래 선(표의 맨 아래 셀이면 위 선)이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

const LEFT: u32 = 0;
const RIGHT: u32 = 1;
const TOP: u32 = 2;
const BOTTOM: u32 = 3;

/// 셀과 변마다 다른 색.
fn mark(cell: u32, side: u32) -> u32 {
    0x10_0000 + cell * 0x100 + side
}

fn index(answer: &str, key: &str) -> usize {
    let answer: serde_json::Value = serde_json::from_str(answer).expect("응답 JSON");
    answer[key].as_u64().expect(key) as usize
}

fn look(cell: u32) -> String {
    let border = |side: u32| serde_json::json!({"type": 1, "width": 1, "color": format!("#{:06x}", mark(cell, side))});
    serde_json::json!({
        "borderLeft": border(LEFT), "borderRight": border(RIGHT),
        "borderTop": border(TOP), "borderBottom": border(BOTTOM),
    })
    .to_string()
}

/// 셀마다 네 변의 선이 다른 3×3 표와, 편집하기 전 셀별 네 변의 색. 셀 선을 정하면 맞닿은 옆
/// 셀의 선도 같이 바뀌므로 기대값은 넣은 값이 아니라 편집 전 표에서 읽는다.
fn document_with_marked_table() -> (HwpDocument, (usize, usize), Vec<[u32; 4]>) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    let created = doc.create_table_native(0, 0, 0, 3, 3).expect("표 만들기");
    let at = (index(&created, "paraIdx"), index(&created, "controlIdx"));
    for cell in 0..9 {
        doc.set_cell_properties_native(0, at.0, at.1, cell, &look(cell as u32))
            .expect("셀 선");
    }
    let before = (0..9u16)
        .map(|cell| colors(&doc, table_of(&doc, at), cell / 3, cell % 3))
        .collect();
    (doc, at, before)
}

fn table_of(doc: &HwpDocument, (para, ctrl): (usize, usize)) -> &Table {
    match &doc.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Table(table) => table,
        _ => panic!("표 컨트롤"),
    }
}

fn nested_table(doc: &HwpDocument, at: (usize, usize), inner: usize) -> &Table {
    match &table_of(doc, at).cells[0].paragraphs[0].controls[inner] {
        Control::Table(table) => table,
        _ => panic!("안쪽 표"),
    }
}

/// 왼쪽·오른쪽·위·아래 선의 색. 저장 순서(BGR)와 입력 순서(RGB)의 차이를 없앤다.
fn colors(doc: &HwpDocument, table: &Table, row: u16, col: u16) -> [u32; 4] {
    let id = table.cell_at(row, col).expect("셀").border_fill_id;
    doc.document().doc_info.border_fills[usize::from(id) - 1]
        .borders
        .map(|border| (border.color & 0xff_ffff).swap_bytes() >> 8)
}

/// 편집 전 셀에서 고른 변의 색을 왼쪽·오른쪽·위·아래 차례로 늘어놓는다.
fn sides(before: [u32; 4], sides: [u32; 4]) -> [u32; 4] {
    sides.map(|side| before[side as usize])
}

fn assert_cells(
    doc: &HwpDocument,
    at: (usize, usize),
    expected: &[((u16, u16), [u32; 4])],
    name: &str,
) {
    let check = |doc: &HwpDocument, stage: &str| {
        for &((row, col), colors_expected) in expected {
            assert_eq!(
                colors(doc, table_of(doc, at), row, col),
                colors_expected,
                "{name} {stage} ({row},{col})"
            );
        }
    };
    check(doc, "편집 뒤");
    for (stage, bytes) in [
        ("HWP", doc.export_hwp().expect("HWP")),
        ("HWPX", doc.export_hwpx_native().expect("HWPX")),
    ] {
        check(&HwpDocument::from_bytes(&bytes).expect("다시 열기"), stage);
    }
}

#[test]
fn cells_split_into_columns_take_the_right_border() {
    let (mut doc, at, before) = document_with_marked_table();
    doc.split_table_cell_into_native(0, at.0, at.1, 1, 1, 1, 3, false, false)
        .expect("칸 나누기");
    assert_cells(
        &doc,
        at,
        &[
            ((1, 1), sides(before[4], [LEFT, RIGHT, TOP, BOTTOM])),
            ((1, 2), sides(before[4], [RIGHT, RIGHT, TOP, BOTTOM])),
            ((1, 3), sides(before[4], [RIGHT, RIGHT, TOP, BOTTOM])),
        ],
        "가운데 셀",
    );

    let (mut doc, at, before) = document_with_marked_table();
    doc.split_table_cell_into_native(0, at.0, at.1, 1, 2, 1, 2, false, false)
        .expect("칸 나누기");
    assert_cells(
        &doc,
        at,
        &[
            ((1, 2), sides(before[5], [LEFT, RIGHT, TOP, BOTTOM])),
            ((1, 3), sides(before[5], [LEFT, LEFT, TOP, BOTTOM])),
        ],
        "맨 오른쪽 셀",
    );
}

#[test]
fn cells_split_into_rows_take_the_bottom_border() {
    let (mut doc, at, before) = document_with_marked_table();
    doc.split_table_cell_into_native(0, at.0, at.1, 1, 1, 2, 1, false, false)
        .expect("줄 나누기");
    assert_cells(
        &doc,
        at,
        &[
            ((1, 1), sides(before[4], [LEFT, RIGHT, TOP, BOTTOM])),
            ((2, 1), sides(before[4], [LEFT, RIGHT, BOTTOM, BOTTOM])),
        ],
        "가운데 셀",
    );

    let (mut doc, at, before) = document_with_marked_table();
    doc.split_table_cell_into_native(0, at.0, at.1, 2, 1, 2, 1, false, false)
        .expect("줄 나누기");
    assert_cells(
        &doc,
        at,
        &[
            ((2, 1), sides(before[7], [LEFT, RIGHT, TOP, BOTTOM])),
            ((3, 1), sides(before[7], [LEFT, RIGHT, TOP, TOP])),
        ],
        "맨 아래 셀",
    );
}

#[test]
fn every_cell_of_a_split_range_uses_its_own_borders() {
    let (mut doc, at, before) = document_with_marked_table();
    doc.split_table_cells_in_range_native(0, at.0, at.1, 0, 0, 1, 1, 1, 2, false)
        .expect("블록 나누기");
    let mut expected = Vec::new();
    for row in 0..2u16 {
        for col in 0..2u16 {
            let cell = usize::from(row) * 3 + usize::from(col);
            expected.push((
                (row, col * 2),
                sides(before[cell], [LEFT, RIGHT, TOP, BOTTOM]),
            ));
            expected.push((
                (row, col * 2 + 1),
                sides(before[cell], [RIGHT, RIGHT, TOP, BOTTOM]),
            ));
        }
    }
    assert_cells(&doc, at, &expected, "블록");
}

#[test]
fn splitting_in_a_nested_table_uses_the_same_borders() {
    let (mut doc, at, _) = document_with_marked_table();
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
            let part = |key: &str| step[key].as_u64().expect("경로 번호") as usize;
            (
                part("controlIndex"),
                part("cellIndex"),
                part("cellParaIndex"),
            )
        })
        .collect();
    doc.set_cell_properties_by_path_native(0, at.0, &path, 0, &look(20))
        .expect("안쪽 셀 선");
    let inner = path.last().expect("안쪽 표 경로").0;
    let before = colors(&doc, nested_table(&doc, at, inner), 0, 0);
    doc.split_table_cell_into_by_path_native(0, at.0, &path, 0, 0, 1, 2, false, false)
        .expect("안쪽 칸 나누기");
    assert_eq!(
        colors(&doc, nested_table(&doc, at, inner), 0, 1),
        sides(before, [RIGHT, RIGHT, TOP, BOTTOM])
    );
}

#[test]
fn splitting_cells_with_equal_borders_adds_no_border_definition() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().expect("빈 문서");
    let created = doc.create_table_native(0, 0, 0, 2, 2).expect("표 만들기");
    let at = (index(&created, "paraIdx"), index(&created, "controlIdx"));
    let before = doc.document().doc_info.border_fills.len();
    doc.split_table_cell_into_native(0, at.0, at.1, 0, 0, 2, 2, false, false)
        .expect("나누기");
    assert_eq!(doc.document().doc_info.border_fills.len(), before);
}
