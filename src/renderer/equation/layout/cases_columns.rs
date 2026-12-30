//! CASES의 `&`는 고정 공백이 아니라 모든 행이 공유하는 칸 맞춤 경계다.
//! 한컴 2020 정상화·Print의 11pt/22pt 대조: 첫 경계 0.2em,
//! 연속 경계 사이의 빈 칸 0.5em. 두 번째 이후 경계는 0.7em을 전진한다.
//! 독립 Print job: 41e23654-131c-4973-bc92-71b8b8db1bef.

use super::{EqLayout, EqNode, LayoutBox, LayoutKind, SpaceKind};

fn items(row: &EqNode) -> &[EqNode] {
    match row.ungrouped() {
        EqNode::Row(items) => items,
        _ => std::slice::from_ref(row),
    }
}

fn is_boundary(node: &EqNode) -> bool {
    matches!(node, EqNode::Space(SpaceKind::Tab))
}

impl EqLayout {
    pub(super) fn layout_cases_rows(&self, rows: &[EqNode], fs: f64) -> Vec<LayoutBox> {
        // 이 묶음의 직접적인 행 경계만 맞춘다. 중첩 EQALIGN 등의 경계는
        // 자식 배치가 소비하며 바깥 CASES의 열에 섞지 않는다.
        if !rows.iter().any(|row| items(row).iter().any(is_boundary)) {
            return rows
                .iter()
                .map(|row| self.matrix_row_box(self.layout_node(row, fs), fs))
                .collect();
        }

        let mut cells: Vec<Vec<LayoutBox>> = rows
            .iter()
            .map(|row| {
                items(row)
                    .split(is_boundary)
                    .map(|column| self.layout_row(column, fs))
                    .collect()
            })
            .collect();
        let column_count = cells.iter().map(Vec::len).max().unwrap_or(0);
        let mut widths = vec![0.0_f64; column_count];
        for row in &cells {
            for (column, cell) in row.iter().enumerate() {
                widths[column] = widths[column].max(cell.width);
            }
        }
        // `&&`의 가운데 칸도 칸 맞춤 구조에 참여한다. 앞 식의 너비와
        // 관계없이 모든 행이 같은 빈 칸 및 다음 열의 원점을 소비한다.
        for width in &mut widths {
            if *width == 0.0 {
                *width = fs * 0.5;
            }
        }
        let gap = fs * 0.2;
        let mut origins = Vec::with_capacity(column_count);
        let mut x = 0.0;
        for width in widths {
            origins.push(x);
            x += width + gap;
        }

        let center_cells = self.hancom_math_face && !self.legacy_hft_metrics && !self.legacy_ole;
        cells
            .iter_mut()
            .map(|row| {
                let frames: Vec<_> = row
                    .iter()
                    .map(|cell| self.matrix_cell_frame(cell, fs))
                    .collect();
                let ascent = frames
                    .iter()
                    .map(|(_, baseline)| *baseline)
                    .fold(0.0_f64, f64::max);
                let descent = frames
                    .iter()
                    .map(|(height, baseline)| height - baseline)
                    .fold(0.0_f64, f64::max);
                let height = ascent + descent;
                let mut width = 0.0_f64;
                for (column, cell) in row.iter_mut().enumerate() {
                    cell.x = origins[column];
                    cell.y = if center_cells {
                        // 한컴 Print는 일반 행렬처럼 칸의 논리 상자 가운데를 맞춘다.
                        // 한 칸의 위첨자가 옆 조건식의 기준선까지 아래로 밀지 않는다.
                        let (cell_height, cell_baseline) = frames[column];
                        (height - cell_height) / 2.0 + cell_baseline - cell.baseline
                    } else {
                        ascent - cell.baseline
                    };
                    width = width.max(cell.x + cell.width);
                }
                LayoutBox {
                    font_size: fs,
                    x: 0.0,
                    y: 0.0,
                    width,
                    height,
                    baseline: ascent,
                    kind: LayoutKind::Row(std::mem::take(row)),
                }
            })
            .collect()
    }
}

#[test]
fn cases_center_cells_with_different_script_heights() {
    use crate::model::control::Equation;
    use crate::renderer::equation::parser::parse;

    let equation = Equation {
        font_name: "HYhwpEQ".into(),
        version_info: "Equation Version 60".into(),
        font_size: 1100,
        ..Default::default()
    };
    let layout = EqLayout::for_equation(&equation, 96.0);
    let ast = parse("cases{x ^{3} -ax+bx&(x LEQ 1)#x&x}");
    let EqNode::Cases { rows } = ast.ungrouped() else {
        panic!("CASES");
    };
    let rows = layout.layout_cases_rows(rows, layout.font_size);
    assert_eq!(rows.len(), 2);
    let baseline = |cell: &LayoutBox| cell.y + cell.baseline;
    // pdf/issue-505-equations-2022.pdf 3~4쪽의 첫 행 x와 조건식 x는
    // 각각 y=147.20, 145.92px에 인쇄된다. 같은 높이의 두 칸은 일치한다.
    for (row, expected) in rows.iter().zip([1.28, 0.0]) {
        let LayoutKind::Row(cells) = &row.kind else {
            panic!("CASES row");
        };
        let delta = baseline(&cells[0]) - baseline(&cells[1]);
        assert!((delta - expected).abs() < 0.2, "{delta} vs {expected}");
    }
}
