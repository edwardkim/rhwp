//! 고정형·관계형: 칸 나누기(`split_table_cell_into[_by_path]_native`)로 칸을 가로로 나눌 때, 한/글 2022 처럼
//! 자르는 자리마다 표 격자에 열 경계를 끼우고 모든 칸을 그 자리의 경계 번호로 다시 매기는지 검사한다.
//! 나눈 뒤의 줄·칸·합침·칸 너비와 표 폭이 한/글 2022 저장본과 같고(고정형), HWP·HWPX 로 저장했다 다시
//! 열어도 같은 표인지(관계형) 본다.
//! 주석 갱신: 2026-12-18 19:25 KST (+09:00). 새 파일이다.
//! 시각 측정: 비해당. 표 모델의 칸 주소·합침·너비 선언만 검사하며 화면 좌표는 고정하지 않는다.
//!
//! 입력: `tests/fixtures/issue_10462/*.hwpx` — rhwp 로 만든 합성 견본(칸 이름뿐인 가짜 글, 작성자 정보
//! 없음). `approval_form.hwpx` 는 결재 칸이 든 공문 모양 표(11줄 8열), 나머지는 작은 표다.
//! `offset_N.hwpx` 는 첫 줄 첫 칸만 6000+N HU 이고 둘째 줄은 한 칸으로 합친 2줄 4열 표다.
//!
//! 고정형 기대값: 2026-12-17 같은 견본을 한/글 2022 에서 열어 같은 칸을 [칸 나누기](줄 수·칸 수, 높이 같게
//! 끔, 합친 뒤 나누기 끔)로 나누고 저장한 표를 `(줄, 칸, 줄 합침, 칸 합침, 너비)` 로 적은 것이다.
//! 수정 전 devel 은 열을 개수로 늘려(나눌 칸 수 − 칸 합침 수) 다른 줄 칸의 합침과 격자 경계가 어긋났다
//! (#10462).
//!
//! 단언하지 않는 차이: `offset_1`·`offset_2`·`offset_3` 은 한/글 2022 가 표 폭을 12099·12098·12097 로
//! 저장한다(칸 너비 합은 12000). 칸 구조는 같으므로 이 세 견본은 칸만 비교한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::{Table, TableZone};

/// (줄, 칸, 줄 합침, 칸 합침, 너비 HWPUNIT)
type CellRow = (u16, u16, u16, u16, u32);

fn open(name: &str) -> DocumentCore {
    let path = format!(
        "{}/tests/fixtures/issue_10462/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// 첫 구역에서 처음 나오는 표의 (문단, 컨트롤) 번호.
fn first_table(core: &DocumentCore) -> (usize, usize) {
    for (para_idx, para) in core.document().sections[0].paragraphs.iter().enumerate() {
        for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
            if matches!(ctrl, Control::Table(_)) {
                return (para_idx, ctrl_idx);
            }
        }
    }
    panic!("표가 없다");
}

fn table_at(core: &DocumentCore, para: usize, ctrl: usize) -> &Table {
    match &core.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Table(table) => table,
        _ => panic!("표가 아니다"),
    }
}

/// 바깥 표 첫 칸에 든 안쪽 표까지의 경로.
fn nested_path(core: &DocumentCore, para: usize, ctrl: usize) -> Vec<(usize, usize, usize)> {
    let outer = table_at(core, para, ctrl);
    for (cell_para, p) in outer.cells[0].paragraphs.iter().enumerate() {
        for (inner_ctrl, c) in p.controls.iter().enumerate() {
            if matches!(c, Control::Table(_)) {
                return vec![(ctrl, 0, cell_para), (inner_ctrl, 0, 0)];
            }
        }
    }
    panic!("안쪽 표가 없다");
}

fn inner_table<'a>(
    core: &'a DocumentCore,
    para: usize,
    path: &[(usize, usize, usize)],
) -> &'a Table {
    let (ctrl, cell, cell_para) = path[0];
    let outer = table_at(core, para, ctrl);
    match &outer.cells[cell].paragraphs[cell_para].controls[path[1].0] {
        Control::Table(table) => table,
        _ => panic!("안쪽 표가 아니다"),
    }
}

fn cells(table: &Table) -> Vec<CellRow> {
    let mut out: Vec<CellRow> = table
        .cells
        .iter()
        .map(|c| (c.row, c.col, c.row_span, c.col_span, c.width))
        .collect();
    out.sort();
    out
}

fn shape(table: &Table) -> (u16, u16, Vec<CellRow>) {
    (table.row_count, table.col_count, cells(table))
}

/// HWP·HWPX 로 저장해 다시 연 첫 표(또는 안쪽 표)가 저장 전과 같은지.
fn survives_save(core: &DocumentCore, nested: bool, case: &str) {
    let pick = |c: &DocumentCore| {
        let (para, ctrl) = first_table(c);
        let table = if nested {
            let path = nested_path(c, para, ctrl);
            inner_table(c, para, &path)
        } else {
            table_at(c, para, ctrl)
        };
        (shape(table), table.common.width)
    };
    let want = pick(core);
    let hwp = core.export_hwp_native().expect("hwp 저장");
    assert_eq!(
        pick(&DocumentCore::from_bytes(&hwp).expect("hwp 다시 열기")),
        want,
        "{case}: HWP"
    );
    let hwpx = core.export_hwpx_native().expect("hwpx 저장");
    assert_eq!(
        pick(&DocumentCore::from_bytes(&hwpx).expect("hwpx 다시 열기")),
        want,
        "{case}: HWPX"
    );
}

#[test]
fn approval_row_splits_like_hancom_2022() {
    let mut core = open("approval_form.hwpx");
    let (para, ctrl) = first_table(&core);
    assert_eq!(
        table_at(&core, para, ctrl).col_count,
        8,
        "처음 표는 8열이다"
    );

    // ① 결재 줄 담당 칸, ② 가운데 원장 칸, ③ 마지막 원장 칸을 차례로 1줄 3칸으로 나눈다.
    let steps: [(u16, u16, u32, &[CellRow]); 3] = [
        (
            0,
            10,
            41939,
            &[
                (0, 0, 1, 2, 7401),
                (0, 2, 1, 8, 34538),
                (1, 0, 1, 2, 7401),
                (1, 2, 1, 8, 34538),
                (2, 0, 1, 2, 7401),
                (2, 2, 1, 8, 34538),
                (3, 0, 1, 10, 41939),
                (4, 0, 1, 10, 41939),
                (5, 0, 1, 10, 41939),
                (6, 0, 1, 1, 4934),
                (6, 1, 1, 2, 4934),
                (6, 3, 1, 1, 4934),
                (6, 4, 1, 4, 12335),
                (6, 8, 1, 2, 14802),
                (7, 0, 1, 2, 7401),
                (7, 2, 1, 8, 34538),
                (8, 0, 1, 2, 7401),
                (8, 2, 1, 5, 14802),
                (8, 7, 1, 3, 19736),
                (9, 0, 1, 5, 17269),
                (9, 5, 1, 5, 24670),
                (10, 0, 1, 2, 7401),
                (10, 2, 1, 4, 12335),
                (10, 6, 1, 3, 12335),
                (10, 9, 1, 1, 9868),
            ],
        ),
        (
            4,
            12,
            41939,
            &[
                (0, 0, 1, 2, 7401),
                (0, 2, 1, 10, 34538),
                (1, 0, 1, 2, 7401),
                (1, 2, 1, 10, 34538),
                (2, 0, 1, 2, 7401),
                (2, 2, 1, 10, 34538),
                (3, 0, 1, 12, 41939),
                (4, 0, 1, 12, 41939),
                (5, 0, 1, 12, 41939),
                (6, 0, 1, 1, 4934),
                (6, 1, 1, 2, 4934),
                (6, 3, 1, 1, 4934),
                (6, 4, 1, 2, 4111),
                (6, 6, 1, 3, 4111),
                (6, 9, 1, 1, 4113),
                (6, 10, 1, 2, 14802),
                (7, 0, 1, 2, 7401),
                (7, 2, 1, 10, 34538),
                (8, 0, 1, 2, 7401),
                (8, 2, 1, 6, 14802),
                (8, 8, 1, 4, 19736),
                (9, 0, 1, 5, 17269),
                (9, 5, 1, 7, 24670),
                (10, 0, 1, 2, 7401),
                (10, 2, 1, 5, 12335),
                (10, 7, 1, 4, 12335),
                (10, 11, 1, 1, 9868),
            ],
        ),
        (
            10,
            13,
            41939,
            &[
                (0, 0, 1, 2, 7401),
                (0, 2, 1, 11, 34538),
                (1, 0, 1, 2, 7401),
                (1, 2, 1, 11, 34538),
                (2, 0, 1, 2, 7401),
                (2, 2, 1, 11, 34538),
                (3, 0, 1, 13, 41939),
                (4, 0, 1, 13, 41939),
                (5, 0, 1, 13, 41939),
                (6, 0, 1, 1, 4934),
                (6, 1, 1, 2, 4934),
                (6, 3, 1, 1, 4934),
                (6, 4, 1, 2, 4111),
                (6, 6, 1, 3, 4111),
                (6, 9, 1, 1, 4113),
                (6, 10, 1, 1, 4934),
                (6, 11, 1, 1, 4934),
                (6, 12, 1, 1, 4934),
                (7, 0, 1, 2, 7401),
                (7, 2, 1, 11, 34538),
                (8, 0, 1, 2, 7401),
                (8, 2, 1, 6, 14802),
                (8, 8, 1, 5, 19736),
                (9, 0, 1, 5, 17269),
                (9, 5, 1, 8, 24670),
                (10, 0, 1, 2, 7401),
                (10, 2, 1, 5, 12335),
                (10, 7, 1, 4, 12335),
                (10, 11, 1, 2, 9868),
            ],
        ),
    ];
    for (i, (col, cols, width, want)) in steps.into_iter().enumerate() {
        core.split_table_cell_into_native(0, para, ctrl, 6, col, 1, 3, false, false)
            .unwrap_or_else(|e| panic!("나누기 {}: {e}", i + 1));
        let table = table_at(&core, para, ctrl);
        assert_eq!(table.row_count, 11, "나누기 {}: 줄 수", i + 1);
        assert_eq!(table.col_count, cols, "나누기 {}: 열 수", i + 1);
        assert_eq!(table.common.width, width, "나누기 {}: 표 폭", i + 1);
        assert_eq!(cells(table), want.to_vec(), "나누기 {}: 칸", i + 1);
        survives_save(&core, false, &format!("나누기 {}", i + 1));
    }
}

/// (견본, 줄, 칸, 나눌 줄 수, 나눌 칸 수, 열 수, 한/글 2022 표 폭(단언할 때만), 칸)
type SmallCase = (
    &'static str,
    u16,
    u16,
    u16,
    u16,
    u16,
    Option<u32>,
    &'static [CellRow],
);

const SMALL_CASES: &[SmallCase] = &[
    (
        "grid_3x3.hwpx",
        1,
        1,
        1,
        3,
        5,
        Some(41952),
        &[
            (0, 0, 1, 1, 13984),
            (0, 1, 1, 3, 13984),
            (0, 4, 1, 1, 13984),
            (1, 0, 1, 1, 13984),
            (1, 1, 1, 1, 4661),
            (1, 2, 1, 1, 4661),
            (1, 3, 1, 1, 4662),
            (1, 4, 1, 1, 13984),
            (2, 0, 1, 1, 13984),
            (2, 1, 1, 3, 13984),
            (2, 4, 1, 1, 13984),
        ],
    ),
    (
        "merged_2x3.hwpx",
        1,
        0,
        1,
        2,
        4,
        Some(21001),
        &[
            (0, 0, 1, 1, 6000),
            (0, 1, 1, 2, 10001),
            (0, 3, 1, 1, 5000),
            (1, 0, 1, 2, 8000),
            (1, 2, 1, 1, 8001),
            (1, 3, 1, 1, 5000),
        ],
    ),
    (
        "merged_2x3.hwpx",
        1,
        0,
        1,
        3,
        5,
        Some(21001),
        &[
            (0, 0, 1, 2, 6000),
            (0, 2, 1, 2, 10001),
            (0, 4, 1, 1, 5000),
            (1, 0, 1, 1, 5333),
            (1, 1, 1, 2, 5333),
            (1, 3, 1, 1, 5335),
            (1, 4, 1, 1, 5000),
        ],
    ),
    (
        "merged_2x3.hwpx",
        1,
        0,
        2,
        3,
        5,
        Some(21001),
        &[
            (0, 0, 1, 2, 6000),
            (0, 2, 1, 2, 10001),
            (0, 4, 1, 1, 5000),
            (1, 0, 1, 1, 5333),
            (1, 1, 1, 2, 5333),
            (1, 3, 1, 1, 5335),
            (1, 4, 2, 1, 5000),
            (2, 0, 1, 1, 5333),
            (2, 1, 1, 2, 5333),
            (2, 3, 1, 1, 5335),
        ],
    ),
    (
        "offset_0.hwpx",
        1,
        0,
        1,
        2,
        4,
        Some(12000),
        &[
            (0, 0, 1, 1, 6000),
            (0, 1, 1, 1, 2000),
            (0, 2, 1, 1, 2000),
            (0, 3, 1, 1, 2000),
            (1, 0, 1, 1, 6000),
            (1, 1, 1, 3, 6000),
        ],
    ),
    (
        "offset_1.hwpx",
        1,
        0,
        1,
        2,
        5,
        None,
        &[
            (0, 0, 1, 2, 6001),
            (0, 2, 1, 1, 1999),
            (0, 3, 1, 1, 2000),
            (0, 4, 1, 1, 2000),
            (1, 0, 1, 1, 6000),
            (1, 1, 1, 4, 6000),
        ],
    ),
    (
        "offset_2.hwpx",
        1,
        0,
        1,
        2,
        5,
        None,
        &[
            (0, 0, 1, 2, 6002),
            (0, 2, 1, 1, 1998),
            (0, 3, 1, 1, 2000),
            (0, 4, 1, 1, 2000),
            (1, 0, 1, 1, 6000),
            (1, 1, 1, 4, 6000),
        ],
    ),
    (
        "offset_3.hwpx",
        1,
        0,
        1,
        2,
        5,
        None,
        &[
            (0, 0, 1, 2, 6003),
            (0, 2, 1, 1, 1997),
            (0, 3, 1, 1, 2000),
            (0, 4, 1, 1, 2000),
            (1, 0, 1, 1, 6000),
            (1, 1, 1, 4, 6000),
        ],
    ),
    (
        "offset_5.hwpx",
        1,
        0,
        1,
        2,
        5,
        Some(12000),
        &[
            (0, 0, 1, 2, 6005),
            (0, 2, 1, 1, 1995),
            (0, 3, 1, 1, 2000),
            (0, 4, 1, 1, 2000),
            (1, 0, 1, 1, 6000),
            (1, 1, 1, 4, 6000),
        ],
    ),
];

#[test]
fn small_tables_split_like_hancom_2022() {
    for &(name, row, col, n_rows, m_cols, cols, width, want) in SMALL_CASES {
        let case = format!("{name} ({row},{col}) {n_rows}x{m_cols}");
        let mut core = open(name);
        let (para, ctrl) = first_table(&core);
        core.split_table_cell_into_native(0, para, ctrl, row, col, n_rows, m_cols, false, false)
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        let table = table_at(&core, para, ctrl);
        assert_eq!(table.col_count, cols, "{case}: 열 수");
        if let Some(width) = width {
            assert_eq!(table.common.width, width, "{case}: 표 폭");
        }
        assert_eq!(cells(table), want.to_vec(), "{case}: 칸");
        survives_save(&core, false, &case);
    }
}

#[test]
fn nested_table_splits_like_hancom_2022() {
    let mut core = open("nested_merged_2x3.hwpx");
    let (para, ctrl) = first_table(&core);
    let outer_before = shape(table_at(&core, para, ctrl));
    let path = nested_path(&core, para, ctrl);
    core.split_table_cell_into_by_path_native(0, para, &path, 1, 0, 1, 3, false, false)
        .expect("안쪽 표 나누기");
    assert_eq!(
        shape(table_at(&core, para, ctrl)),
        outer_before,
        "바깥 표는 그대로다"
    );
    let inner = inner_table(&core, para, &path);
    assert_eq!(inner.col_count, 5, "안쪽 표 열 수");
    assert_eq!(inner.common.width, 21001, "안쪽 표 폭");
    assert_eq!(
        cells(inner),
        vec![
            (0, 0, 1, 2, 6000),
            (0, 2, 1, 2, 10001),
            (0, 4, 1, 1, 5000),
            (1, 0, 1, 1, 5333),
            (1, 1, 1, 2, 5333),
            (1, 3, 1, 1, 5335),
            (1, 4, 1, 1, 5000),
        ],
        "안쪽 표 칸"
    );
    survives_save(&core, true, "안쪽 표");
}


#[test]
fn position_split_keeps_zone_on_original_columns() {
    let core = open("grid_3x3.hwpx");
    let (para, ctrl) = first_table(&core);
    let mut table = table_at(&core, para, ctrl).clone();
    table.zones = vec![
        TableZone {
            start_col: 1,
            end_col: 1,
            start_row: 0,
            end_row: 2,
            border_fill_id: 2,
        },
        TableZone {
            start_col: 2,
            end_col: 2,
            start_row: 0,
            end_row: 2,
            border_fill_id: 3,
        },
    ];
    let old_width = table.common.width;
    table.split_cells_in_range(1, 1, 1, 1, 1, 3, false).unwrap();
    assert_eq!(table.col_count, 5);
    assert_eq!(table.common.width, old_width);
    assert_eq!((table.zones[0].start_col, table.zones[0].end_col), (1, 3));
    assert_eq!((table.zones[1].start_col, table.zones[1].end_col), (4, 4));
    assert_eq!(table.zones[0].border_fill_id, 2);
    assert_eq!(table.zones[1].border_fill_id, 3);
}

#[test]
fn position_split_rejects_unreachable_overflowing_cell_before_mutation() {
    let core = open("grid_3x3.hwpx");
    let (para, ctrl) = first_table(&core);
    let mut table = table_at(&core, para, ctrl).clone();
    let mut malformed = table.cells[0].clone();
    malformed.row = table.row_count;
    malformed.col = u16::MAX;
    table.cells.push(malformed);
    let before = shape(&table);
    assert!(table.split_cell_into(1, 1, 1, 3, false, false).is_err());
    assert_eq!(shape(&table), before);
}
