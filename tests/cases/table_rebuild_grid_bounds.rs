//! `Table::rebuild_grid()` 의 span 반복 상한과 그리드 크기 경계 회귀 검사.
//!
//! [#2722]·[#4264] 이후에도 큰 `row_span`/`col_span` 을 가진 셀은 격자 밖 좌표를
//! 순회했고, `MAX_TABLE_GRID_CELLS` 이하의 빈·희소 표는 trailing `None` 슬롯을
//! 모두 예약했다. 아래 검사는 모델 공개 API로 다음 계약을 고정한다.
//! - 큰 span 을 가진 셀이 작은 표에서 격자 범위로 잘려 O(grid) 안에 매핑되는지
//! - `col_span` 초과나 `col >= col_count` 가 다음 행 슬롯을 덮어쓰지 않는지
//! - 0 행/열, span 0, `u16::MAX` 포화, `MAX_TABLE_GRID_CELLS` 경계 부분 행을 안전하게 처리하는지
//! - 빈·희소 표는 실제 셀이 가리키는 범위까지만 예약하고 정상 표는 종전과 동일한지

#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::table::{Cell, Table, MAX_TABLE_GRID_CELLS};

fn cell(row: u16, col: u16, row_span: u16, col_span: u16) -> Cell {
    Cell {
        row,
        col,
        row_span,
        col_span,
        ..Default::default()
    }
}

#[test]
fn rebuild_grid_clamps_oversized_spans_on_small_grid() {
    let mut table = Table {
        row_count: 3,
        col_count: 4,
        cells: vec![
            cell(0, 0, u16::MAX, u16::MAX),
            cell(1, 2, u16::MAX, u16::MAX),
        ],
        ..Default::default()
    };

    table.rebuild_grid();

    assert_eq!(table.cell_grid.len(), 3 * 4);
    for r in 0..3u16 {
        for c in 0..4u16 {
            let expected = if r >= 1 && c >= 2 { Some(1) } else { Some(0) };
            assert_eq!(table.cell_index_at(r, c), expected, "({r}, {c})");
        }
    }
}

#[test]
fn rebuild_grid_does_not_wrap_col_span_into_next_row() {
    let mut table = Table {
        row_count: 3,
        col_count: 2,
        cells: vec![cell(0, 0, 1, 5), cell(0, 2, 1, 1)],
        ..Default::default()
    };

    table.rebuild_grid();

    assert_eq!(table.cell_grid, vec![Some(0), Some(0)]);
    assert_eq!(table.cell_index_at(0, 0), Some(0));
    assert_eq!(table.cell_index_at(0, 1), Some(0));
    assert_eq!(table.cell_index_at(1, 0), None);
    assert_eq!(table.cell_index_at(2, 0), None);
}

#[test]
fn rebuild_grid_handles_zero_dimensions_and_zero_spans() {
    for (row_count, col_count) in [(0, 4), (4, 0), (0, 0)] {
        let mut table = Table {
            row_count,
            col_count,
            cells: vec![cell(0, 0, 2, 2)],
            ..Default::default()
        };
        table.rebuild_grid();
        assert!(
            table.cell_grid.is_empty(),
            "{row_count}x{col_count} 표는 빈 그리드여야 함"
        );
    }

    let mut zero_span_only = Table {
        row_count: 3,
        col_count: 3,
        cells: vec![cell(0, 0, 0, 2), cell(1, 1, 2, 0), cell(2, 2, 0, 0)],
        ..Default::default()
    };
    zero_span_only.rebuild_grid();
    assert!(zero_span_only.cell_grid.is_empty());

    let mut mixed = Table {
        row_count: 3,
        col_count: 3,
        cells: vec![cell(0, 0, 1, 1), cell(2, 2, 0, 1), cell(2, 2, 1, 0)],
        ..Default::default()
    };
    mixed.rebuild_grid();
    assert_eq!(mixed.cell_grid, vec![Some(0)]);
}

#[test]
fn rebuild_grid_handles_u16_max_row_col_saturation() {
    let mut last_row_table = Table {
        row_count: u16::MAX,
        col_count: 1,
        cells: vec![cell(u16::MAX - 1, 0, u16::MAX, u16::MAX)],
        ..Default::default()
    };
    last_row_table.rebuild_grid();
    assert_eq!(last_row_table.cell_grid.len(), usize::from(u16::MAX));
    assert_eq!(last_row_table.cell_index_at(u16::MAX - 1, 0), Some(0));
    assert_eq!(last_row_table.cell_index_at(0, 0), None);

    let mut out_of_row_bounds = Table {
        row_count: u16::MAX,
        col_count: 1,
        cells: vec![cell(u16::MAX, 0, 1, 1)],
        ..Default::default()
    };
    out_of_row_bounds.rebuild_grid();
    assert!(out_of_row_bounds.cell_grid.is_empty());

    let mut last_col_table = Table {
        row_count: 1,
        col_count: u16::MAX,
        cells: vec![cell(0, u16::MAX - 1, u16::MAX, u16::MAX)],
        ..Default::default()
    };
    last_col_table.rebuild_grid();
    assert_eq!(last_col_table.cell_grid.len(), usize::from(u16::MAX));
    assert_eq!(last_col_table.cell_index_at(0, u16::MAX - 1), Some(0));
    assert_eq!(last_col_table.cell_index_at(0, 0), None);
}

#[test]
fn rebuild_grid_tightens_allocation_for_empty_and_sparse_tables_below_cap() {
    let mut empty = Table {
        row_count: 2000,
        col_count: 2000,
        ..Default::default()
    };
    assert_eq!(
        usize::from(empty.row_count) * usize::from(empty.col_count),
        MAX_TABLE_GRID_CELLS
    );
    empty.rebuild_grid();
    assert!(empty.cell_grid.is_empty());
    assert_eq!(empty.row_count, 2000);
    assert_eq!(empty.col_count, 2000);

    let mut sparse = Table {
        row_count: 2000,
        col_count: 2000,
        cells: vec![cell(0, 0, 1, 1)],
        ..Default::default()
    };
    sparse.rebuild_grid();
    assert_eq!(sparse.cell_grid, vec![Some(0)]);
    assert_eq!(sparse.cell_index_at(0, 0), Some(0));
    assert_eq!(sparse.cell_index_at(1999, 1999), None);

    let mut single_wide_row = Table {
        row_count: 2000,
        col_count: 2000,
        cells: vec![cell(0, 0, 1, u16::MAX)],
        ..Default::default()
    };
    single_wide_row.rebuild_grid();
    assert_eq!(single_wide_row.cell_grid.len(), 2000);
    assert_eq!(single_wide_row.cell_index_at(0, 0), Some(0));
    assert_eq!(single_wide_row.cell_index_at(0, 1999), Some(0));
    assert_eq!(single_wide_row.cell_index_at(1, 0), None);
}

#[test]
fn rebuild_grid_clamps_partial_last_row_at_max_table_grid_cells() {
    // 1904 * 2100 + 1599 = 3_999_999 (MAX_TABLE_GRID_CELLS - 1)
    let mut table = Table {
        row_count: 2100,
        col_count: 2100,
        cells: vec![cell(1904, 1599, 2, 2)],
        ..Default::default()
    };

    table.rebuild_grid();

    assert_eq!(table.cell_grid.len(), MAX_TABLE_GRID_CELLS);
    assert_eq!(table.cell_index_at(1904, 1599), Some(0));
    assert_eq!(table.cell_index_at(1904, 1600), None);
    assert_eq!(table.cell_index_at(1905, 1599), None);
}

#[test]
fn rebuild_grid_preserves_normal_complete_and_merged_tables() {
    let mut table = Table {
        row_count: 3,
        col_count: 4,
        cells: vec![
            cell(0, 0, 2, 2),
            cell(0, 2, 1, 1),
            cell(0, 3, 1, 1),
            cell(1, 2, 1, 2),
            cell(2, 0, 1, 1),
            cell(2, 1, 1, 1),
            cell(2, 2, 1, 1),
            cell(2, 3, 1, 1),
        ],
        ..Default::default()
    };

    table.rebuild_grid();

    assert_eq!(table.cell_grid.len(), 12);
    let expected = [[0, 0, 1, 2], [0, 0, 3, 3], [4, 5, 6, 7]];
    for (r, row) in expected.iter().enumerate() {
        for (c, &idx) in row.iter().enumerate() {
            assert_eq!(table.cell_index_at(r as u16, c as u16), Some(idx));
            assert!(std::ptr::eq(
                table.cell_at(r as u16, c as u16).unwrap(),
                &table.cells[idx]
            ));
        }
    }
}
