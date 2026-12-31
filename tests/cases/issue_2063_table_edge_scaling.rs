//! 관계형·고정형. #2063 표를 편집한 뒤 시작 행별 칸 수와 격자, 경계 이동 범위를 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:24:54+09:00 (a66aa66bf7de8c53322f72908a00a95baca7147b).
//! 합성 표에서 열 삭제 뒤 행별 칸 수와 양방향 이동 뒤 병합 격자·칸 대응을 고정한다.
//! 폭 5,000HU의 완전한 행에 허용폭 50HU와 51HU 초과분을 넣어 칸 순서를 뒤집어도 같은 행만 검출하는지 본다.
//! 두 칸을 함께 줄이면 먼저 내용 높이에 이르는 칸에서 멈추는지 단일 칸 이동 결과와 비교한다.
//! 입력은 메모리에서 만든 표다. 격자와 선언 단위의 편집 결과를 비교하므로 독립 인쇄본의 쪽별 실루엣 판정은 비해당이다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10958_review.md.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::{Cell, CellSizeAxis, Table};

fn table_with_cells(rows: u16, cols: u16, width: u32) -> Table {
    let mut table = Table {
        row_count: rows,
        col_count: cols,
        row_sizes: vec![cols as i16; usize::from(rows)],
        cells: (0..rows)
            .flat_map(|row| (0..cols).map(move |col| Cell::new_empty(col, row, width, 1_000, 1)))
            .collect(),
        ..Default::default()
    };
    table.rebuild_grid();
    table
}

#[test]
fn row_sizes_count_cell_starts_in_any_order() {
    let mut table = table_with_cells(4, 3, 3_600);
    table.cells[1].row_span = 2;
    table.cells[3].row = 4;
    table.cells[4].row = 0;
    table.cells.reverse();
    table.rebuild_grid();

    // 열 삭제는 남은 칸을 정렬하기 전에 시작 행별 칸 수를 다시 센다.
    table.delete_column(2).unwrap();
    assert_eq!(table.row_sizes, [3, 0, 2, 2]);

    table.row_count = 0;
    table.delete_column(1).unwrap();
    assert!(table.row_sizes.is_empty());
}

#[test]
fn declared_width_checks_only_complete_rows_in_both_cell_orders() {
    // 표 폭 5,000의 허용 오차는 1%인 50이다. 0행은 51, 1행은 50만큼 넘는다.
    let mut table = table_with_cells(5, 2, 2_500);
    table.common.width = 5_000;
    table.cells[0].width += 51;
    table.cells[2].width += 50;
    table.cells[4].width += 100;
    table.cells[5].row_span = 2;
    table.cells[6].width += 100;
    table.cells[7].col = 0;
    table.cells[8].width = 5_100;
    table.cells[8].col_span = 2;
    table.cells[9].row = 5;
    table.cells[9].col = 0;
    table.cells[9].col_span = 2;
    table.cells[9].width = 5_100;

    for _ in 0..2 {
        assert_eq!(
            table.invalid_declared_width_rows(),
            [0, 4].into_iter().collect()
        );
        table.cells.reverse();
    }
}

#[test]
fn partial_row_move_updates_grid_and_tracks_cells_in_both_directions() {
    for (edge, mapping, grid) in [
        (5_700, [0, 1, 2, 3], [0, 1, 2, 1, 2, 3]),
        (6_300, [0, 1, 3, 2], [0, 1, 0, 2, 3, 2]),
    ] {
        let mut table = Table {
            row_count: 2,
            col_count: 2,
            row_sizes: vec![2, 2],
            cells: (0..4)
                .map(|i| Cell::new_empty(i % 2, i / 2, 5_000, 6_000, i + 1))
                .collect(),
            ..Default::default()
        };
        table.rebuild_grid();
        let edges = [(0, edge), (0, 6_000), (edge, 12_000), (6_000, 12_000)];
        let moved = table
            .regrid_rows_from_heights(&edges, &[true, false, true, false], &[0, 6_000, 12_000])
            .unwrap();

        assert_eq!(moved, mapping);
        assert_eq!(table.row_count, 3);
        assert_eq!(table.row_sizes, [2, 1, 1]);
        assert_eq!(table.cell_grid, grid.map(Some));
        for (old, new) in moved.into_iter().enumerate() {
            let cell = &table.cells[new];
            assert_eq!(usize::from(cell.border_fill_id), old + 1);
            assert_eq!(i64::from(cell.height), edges[old].1 - edges[old].0);
        }
    }
}

#[test]
fn edge_move_stops_at_the_first_shrinking_cell_to_reach_its_content_height() {
    let mut table = table_with_cells(2, 2, 5_000);
    for cell in &mut table.cells {
        cell.border_fill_id = 0;
        cell.paragraphs.push(Paragraph::new_empty());
    }
    table.update_ctrl_dimensions();
    let mut host = Paragraph::new_empty();
    host.controls.push(Control::Table(Box::new(table)));
    let mut section = Section::default();
    section.paragraphs.push(host);
    let mut doc = Document::default();
    doc.sections.push(section);
    let mut core = DocumentCore::new_empty();
    core.set_document(doc);
    let mut doc = core.document().clone();
    let Control::Table(table) = &mut doc.sections[0].paragraphs[0].controls[0] else {
        unreachable!()
    };
    for cell in &mut table.cells {
        cell.height = 6_000;
    }
    // 위로 옮기면 위쪽 오른칸, 아래로 옮기면 아래쪽 왼칸이 먼저 한계에 닿는다.
    for (index, padding) in [(1, 1_300), (2, 700)] {
        table.cells[index].set_apply_inner_margin(true);
        table.cells[index].padding.top = padding;
    }
    table.update_ctrl_dimensions();

    let top_height = |first: u16, last, delta| {
        let mut core = DocumentCore::new_empty();
        core.set_document(doc.clone());
        core.move_table_cell_edge_native(
            0,
            0,
            0,
            usize::from(first),
            (first, last),
            CellSizeAxis::Height,
            delta,
        )
        .unwrap();
        let Control::Table(table) = &core.document().sections[0].paragraphs[0].controls[0] else {
            unreachable!()
        };
        table.cells[usize::from(first)].height
    };

    let up = top_height(0, 1, -10_000);
    assert!(top_height(0, 0, -10_000) < up && up < 6_000);
    assert_eq!(up, top_height(1, 1, -10_000));
    let down = top_height(0, 1, 10_000);
    assert!(6_000 < down && down < top_height(1, 1, 10_000));
    assert_eq!(down, top_height(0, 0, 10_000));
    assert_eq!(top_height(0, 1, 0), 6_000);
}
