//! 관계형·고정형. #2063 합성 표의 선언 높이, 문단별 줄 수와 분할 가능한 행을 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:24:54+09:00 (a66aa66bf7de8c53322f72908a00a95baca7147b).
//! 72·96 DPI에서 선언한 HWPUNIT을 환산해 측정한 행 높이와 대조한다. 크기 보호와 칸 순서를 바꾼다.
//! 같은 폭의 단일 칸과 병합 칸에서 저장 줄이 없는 문단의 줄별 높이와 줄 수를 비교한다.
//! 6행 표의 분할 가능 여부를 행별로 고정하고 칸 순서를 뒤집어도 조각 경계가 유지되는지 본다.
//! 코드에서 표와 문단을 만든다. 환산값은 측정 모듈의 입력 단위에서 구하며 실문서의 쪽 좌표나 쪽수를 고정하지 않는다.
//! 따라서 이 합성 검사 자체에는 독립 PDF를 사용한 전쪽 Native·fresh WASM 점수가 없다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10958_review.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::page::PageDef;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::{Cell, Table, TablePageBreak};
use rhwp::renderer::composer::compose_paragraph;
use rhwp::renderer::height_measurer::{HeightMeasurer, MeasuredCell, MeasuredTable};
use rhwp::renderer::pagination::PageItem;
use rhwp::renderer::style_resolver::ResolvedStyleSet;
use rhwp::renderer::typeset::TypesetEngine;

fn host(table: Table) -> Paragraph {
    let mut paragraph = Paragraph::new_empty();
    paragraph.controls.push(Control::Table(Box::new(table)));
    paragraph
}

fn measure(
    measurer: &HeightMeasurer,
    paragraph: &Paragraph,
    styles: &ResolvedStyleSet,
) -> MeasuredTable {
    let mut section = measurer.measure_section(
        std::slice::from_ref(paragraph),
        &[compose_paragraph(paragraph)],
        styles,
        None,
    );
    assert_eq!(section.tables.len(), 1);
    section.tables.pop().unwrap()
}

#[test]
fn declared_row_passes_match_individual_row_scans() {
    let cell = |row, row_span, height| Cell {
        row,
        row_span,
        height,
        width: 6000,
        col_span: 1,
        ..Default::default()
    };
    let mut table = Table {
        row_count: 5,
        col_count: 2,
        cells: vec![
            cell(3, 1, 200),
            cell(0, 1, 300),
            cell(1, 1, 500),
            cell(2, 2, 900),
            cell(3, 1, 600),
            cell(1, 1, u32::MAX),
            cell(4, 1, 700),
            cell(0, 1, 100),
            cell(5, 1, 800),
        ],
        ..Default::default()
    };
    for i in [0, 3, 5, 7] {
        table.cells[i].col = 1;
    }
    // 선언보다 긴 본문이 있어야 크기 보호가 실제 행 높이에 미치는 차이를 볼 수 있다.
    table.cells[1].paragraphs = vec![Paragraph::new_empty(); 2];
    let styles = ResolvedStyleSet::default();
    let at_72 = HeightMeasurer::new(72.0);
    let free = measure(&at_72, &host(table.clone()), &styles);
    // 72 dpi에서 100 HU는 1 px이다. 세로 병합, 음수로 읽히는 높이, 범위 밖 행은 제외한다.
    assert_eq!(
        free.baseline_declared_row_heights,
        [3.0, 5.0, 0.0, 6.0, 7.0]
    );
    assert!(free.row_heights[0] > 3.0);
    table.common.size_protect = true;
    let fixed = measure(&at_72, &host(table.clone()), &styles);
    assert_eq!(
        fixed.baseline_declared_row_heights,
        free.baseline_declared_row_heights
    );
    // 선언이 없는 2행은 병합 칸에서 배분받은 높이를 그대로 유지한다.
    assert_eq!(fixed.row_heights, [3.0, 5.0, free.row_heights[2], 6.0, 7.0]);
    table.cells.reverse();
    let scaled = measure(&HeightMeasurer::new(96.0), &host(table), &styles);
    assert_eq!(
        scaled.baseline_declared_row_heights,
        [4.0, 20.0 / 3.0, 0.0, 8.0, 28.0 / 3.0]
    );
}

#[test]
fn unstored_text_cut_heights_follow_detail_width_and_paragraph_boundaries() {
    let mut styles = ResolvedStyleSet::default();
    styles.char_styles.push(Default::default());
    styles.para_styles.push(Default::default());
    styles.para_styles[0].spacing_before = 2.5;
    let mut table = Table {
        row_count: 4,
        col_count: 2,
        page_break: TablePageBreak::CellBreak,
        ..Default::default()
    };
    table.padding.left = 4000;
    table.padding.right = 4000;
    let text = |row, value: &str| {
        let mut cell = Cell::new_empty(0, row, 10000, 3000, 1);
        cell.set_apply_inner_margin(true);
        let count = value.chars().count() as u32;
        cell.paragraphs[0] = Paragraph {
            text: value.to_owned(),
            char_count: count + 1,
            char_shapes: vec![Default::default()],
            char_offsets: (0..count).collect(),
            ..Default::default()
        };
        cell
    };

    // 오른쪽 병합 칸은 같은 폭의 상세 측정 결과를 독립적으로 제공한다.
    for row in [0, 2] {
        let mut plain = text(row, "가 나 다 라 마");
        if row == 2 {
            // 음수 여백은 상세 측정에서 표 기본 여백을 사용해 줄이 늘어난다.
            plain.padding.left = -1;
            plain.padding.right = -1;
        }
        let mut merged = plain.clone();
        merged.col = 1;
        merged.row_span = 2;
        merged.height *= 2;
        table.cells.extend([plain, merged]);
        let mut other = text(row + 1, "가");
        other.paragraphs.push(other.paragraphs[0].clone());
        table.cells.push(other);
    }

    let measured = measure(
        &HeightMeasurer::with_default_dpi().with_native_hwp5(true),
        &host(table),
        &styles,
    );
    assert_eq!(measured.cells.len(), 6);
    assert_eq!(measured.cells[0].para_line_counts, [1]);
    assert!(measured.cells[3].line_heights.len() > 1);
    for group in measured.cells.chunks_exact(3) {
        assert_eq!(group[0].line_heights, group[1].line_heights);
        assert_eq!(group[0].para_line_counts, group[1].para_line_counts);
        assert_eq!(group[0].total_content_height, group[1].total_content_height);
        assert_eq!(group[2].para_line_counts, [1, 1]);
    }
}

#[test]
fn split_flags_preserve_each_kind_of_single_row_owner() {
    let mut table = Table {
        row_count: 6,
        col_count: 1,
        row_sizes: vec![1; 6],
        page_break: TablePageBreak::RowBreak,
        cells: (0..6)
            .map(|row| Cell::new_empty(0, row, 6000, 3600, 1))
            .collect(),
        ..Default::default()
    };
    table.rebuild_grid();
    table.update_ctrl_dimensions();
    let paragraph = host(table);
    let styles = ResolvedStyleSet::default();
    let mut measured = measure(&HeightMeasurer::with_default_dpi(), &paragraph, &styles);
    let owner = |row, row_span, lines, nested, defer| MeasuredCell {
        row,
        col: 0,
        row_span,
        padding_top: 0.0,
        padding_bottom: 0.0,
        content_width: 12.0,
        line_heights: vec![12.0; lines],
        total_content_height: lines as f64 * 12.0,
        para_line_counts: vec![lines],
        has_nested_table: nested > 0,
        nested_split_row_count: nested,
        deferrable_top_and_bottom_picture: defer,
    };
    measured.cells = vec![
        owner(3, 1, 1, 0, true),
        owner(0, 1, 1, 0, false),
        owner(1, 1, 2, 0, false),
        owner(1, 1, 0, 0, false),
        owner(4, 2, 4, 3, true),
        owner(2, 1, 1, 2, false),
        owner(2, 0, 0, 0, false),
        owner(usize::MAX, 1, 3, 0, true),
    ];

    // 행별 공개 판정과 함께, 모든 조각의 분할 가능 행을 한꺼번에 만드는 쪽 나누기도 실행한다.
    let page = PageDef {
        width: 30000,
        height: 9000,
        margin_left: 0,
        margin_right: 0,
        margin_top: 0,
        margin_bottom: 0,
        margin_header: 0,
        margin_footer: 0,
        margin_gutter: 0,
        ..Default::default()
    };
    let fragments = |mt: &MeasuredTable| {
        let result = TypesetEngine::with_default_dpi().typeset_section(
            std::slice::from_ref(&paragraph),
            &[compose_paragraph(&paragraph)],
            &styles,
            &page,
            &Default::default(),
            0,
            std::slice::from_ref(mt),
            false,
            &Default::default(),
        );
        let mut ranges = Vec::new();
        for item in result
            .pages
            .iter()
            .flat_map(|p| &p.column_contents)
            .flat_map(|col| &col.items)
        {
            if let PageItem::PartialTable {
                start_row, end_row, ..
            } = item
            {
                ranges.push((*start_row, *end_row));
            }
        }
        assert!(ranges.len() > 1);
        assert_eq!(ranges.first().unwrap().0, 0);
        assert_eq!(ranges.last().unwrap().1, 6);
        ranges
    };
    let flags = |mt: &MeasuredTable| {
        (0..6)
            .map(|row| mt.is_row_splittable(row))
            .collect::<Vec<_>>()
    };
    assert_eq!(flags(&measured), [false, true, true, true, false, false]);
    let forward = fragments(&measured);
    measured.cells.reverse();
    assert_eq!(flags(&measured), [false, true, true, true, false, false]);
    assert_eq!(fragments(&measured), forward);
    measured.cells.clear();
    assert_eq!(flags(&measured), [false; 6]);
    fragments(&measured);
}
