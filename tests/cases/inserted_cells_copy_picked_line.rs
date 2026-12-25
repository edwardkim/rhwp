//! 관계형 계약: 줄·칸을 넣으면 새 셀이 누른 줄·칸의 셀을 본뜨는지 검사한다.
//! 주석 갱신: 2026-12-25T14:22:00+09:00. 합성 표의 관계만 보며 화면 일치율은 재지 않는다.
//!
//! 한글 2022 실측(셀마다 네 변의 선이 다른 3×3 표에 줄은 위·아래, 칸은 왼쪽·오른쪽으로 넣어
//! HWPX로 저장): 어느 쪽에 넣어도 새 셀의 네 변은 커서가 있던 줄·칸의 셀과 같다. 세로로 합친
//! 셀 옆에 넣은 칸은 그 셀처럼 합친 셀 하나다.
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
fn inserted_rows_copy_the_picked_row() {
    for (below, made) in [(true, 2), (false, 1)] {
        let (mut doc, at, before) = document_with_marked_table();
        doc.insert_table_row_native(0, at.0, at.1, 1, below)
            .expect("줄 넣기");
        let expected: Vec<_> = (0..3u16)
            .map(|col| {
                (
                    (made, col),
                    sides(before[3 + usize::from(col)], [LEFT, RIGHT, TOP, BOTTOM]),
                )
            })
            .collect();
        assert_cells(&doc, at, &expected, if below { "아래" } else { "위" });
    }
}

#[test]
fn inserted_columns_copy_the_picked_column() {
    for (right, made) in [(true, 2), (false, 1)] {
        let (mut doc, at, before) = document_with_marked_table();
        doc.insert_table_column_native(0, at.0, at.1, 1, right)
            .expect("칸 넣기");
        let expected: Vec<_> = (0..3u16)
            .map(|row| {
                (
                    (row, made),
                    sides(before[usize::from(row) * 3 + 1], [LEFT, RIGHT, TOP, BOTTOM]),
                )
            })
            .collect();
        assert_cells(&doc, at, &expected, if right { "오른쪽" } else { "왼쪽" });
    }
}

#[test]
fn lines_added_at_the_table_edge_copy_the_edge() {
    let (mut doc, at, before) = document_with_marked_table();
    doc.insert_table_row_native(0, at.0, at.1, 2, true)
        .expect("맨 아래 줄 넣기");
    assert_cells(
        &doc,
        at,
        &[((3, 0), sides(before[6], [LEFT, RIGHT, TOP, BOTTOM]))],
        "맨 아래",
    );

    let (mut doc, at, before) = document_with_marked_table();
    doc.insert_table_column_native(0, at.0, at.1, 2, true)
        .expect("맨 오른쪽 칸 넣기");
    assert_cells(
        &doc,
        at,
        &[((0, 3), sides(before[2], [LEFT, RIGHT, TOP, BOTTOM]))],
        "맨 오른쪽",
    );
}

#[test]
fn a_column_beside_a_merged_cell_copies_the_merged_cell() {
    let (mut doc, at, before) = document_with_marked_table();
    doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 0, 1)
        .expect("합치기");
    let merged = colors(&doc, table_of(&doc, at), 0, 0);
    doc.insert_table_column_native(0, at.0, at.1, 1, true)
        .expect("칸 넣기");
    assert_cells(
        &doc,
        at,
        &[
            ((0, 2), merged),
            ((1, 2), sides(before[4], [LEFT, RIGHT, TOP, BOTTOM])),
            ((2, 2), sides(before[7], [LEFT, RIGHT, TOP, BOTTOM])),
        ],
        "합친 셀 옆",
    );
}

/// 한글 2022 실측: 2줄을 합친 셀의 왼쪽·오른쪽에 칸을 넣으면 새 칸에도 2줄을 합친 셀 하나가
/// 생긴다. 같은 셀의 위·아래에 줄을 넣으면 새 줄에는 한 줄짜리 셀이 생긴다.
#[test]
fn a_column_beside_a_vertically_merged_cell_is_merged_the_same_way() {
    let merged_table = || {
        let (mut doc, at, before) = document_with_marked_table();
        doc.merge_table_cells_native(0, at.0, at.1, 0, 0, 1, 0)
            .expect("합치기");
        let merged = table_of(&doc, at).cell_at(0, 0).expect("합친 셀");
        assert_eq!((merged.row_span, merged.col_span), (2, 1));
        let height = merged.height;
        let look = colors(&doc, table_of(&doc, at), 0, 0);
        (doc, at, before, look, height)
    };
    for (right, made) in [(true, 1), (false, 0)] {
        let (mut doc, at, before, look, height) = merged_table();
        doc.insert_table_column_native(0, at.0, at.1, 0, right)
            .expect("칸 넣기");
        let table = table_of(&doc, at);
        assert_eq!((table.row_count, table.col_count), (3, 4));
        assert_eq!(table.cells.len(), 10);
        let cell = table.cell_at(0, made).expect("새 셀");
        assert_eq!((cell.row, cell.row_span, cell.col_span), (0, 2, 1));
        assert_eq!(cell.height, height);
        assert_cells(
            &doc,
            at,
            &[
                ((0, made), look),
                ((2, made), sides(before[6], [LEFT, RIGHT, TOP, BOTTOM])),
            ],
            "세로로 합친 셀 옆",
        );
    }
    for (row, below, made) in [(0, false, 0), (1, true, 2)] {
        let (mut doc, at, _, look, _) = merged_table();
        doc.insert_table_row_native(0, at.0, at.1, row, below)
            .expect("줄 넣기");
        let cell = table_of(&doc, at).cell_at(made, 0).expect("새 셀");
        assert_eq!((cell.row, cell.row_span, cell.col_span), (made, 1, 1));
        assert_cells(&doc, at, &[((made, 0), look)], "세로로 합친 셀 위·아래");
    }
}

#[test]
fn lines_inserted_in_a_nested_table_copy_the_picked_line() {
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
    for cell in 0..4 {
        doc.set_cell_properties_by_path_native(0, at.0, &path, cell, &look(20 + cell as u32))
            .expect("안쪽 셀 선");
    }
    let inner = path.last().expect("안쪽 표 경로").0;
    let before = [0, 1].map(|col| colors(&doc, nested_table(&doc, at, inner), 0, col));
    doc.insert_table_row_by_path_native(0, at.0, &path, 0, true)
        .expect("안쪽 줄 넣기");
    for col in 0..2u16 {
        assert_eq!(
            colors(&doc, nested_table(&doc, at, inner), 1, col),
            before[usize::from(col)],
            "안쪽 {col}"
        );
    }
}
