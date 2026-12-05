//! 관계형: 세로 병합 칸의 높이, 저장 줄의 단독·공유 소유권과 이어지는 그림의 쪽 원점을 비교한다.
//! 주석 갱신: 2026-12-05 18:33 (Asia/Seoul).
//! 2026-12-05 Native/fresh WASM 30쪽 raw 실루엣(96 DPI, 2px 이웃) 최저는 각각 98.49%다.
//! 두 출력 모두 8쪽 98.79%, 13쪽 99.99%, 18쪽 98.49%, 19쪽 100.00%, 20쪽 99.26%다.
//! 근거: `mydocs/pr/assets/pr9849_9888_9891_9892_20261205/donation-9095/`의 전쪽 TSV와 review·overlay.
use rhwp::{
    model::{
        control::{Control, Equation},
        shape::CommonObjAttr,
        table::{Cell, Table},
    },
    renderer::render_tree::RenderNodeType,
    DocumentCore,
};

const SAMPLE: &str = "samples/2025년 기부·답례품 실적 지자체 보고서_양식.hwpx";
/// 13쪽 「(11) 기부 접수창구별 …」 표(구역 0, 문단 117, 16줄 × 7칸).
/// (2,0) 칸은 2~4줄 3줄 병합, (5,0) 칸은 5~14줄 10줄 병합이다.
const TABLE_PARA: usize = 117;

fn load_sample() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    DocumentCore::from_bytes(&std::fs::read(path).expect("sample")).expect("parse")
}

fn sample_table(core: &DocumentCore) -> &Table {
    core.document().sections[0].paragraphs[TABLE_PARA]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("표 컨트롤")
}

/// (2,0) 병합 칸의 (row_span, height) 와 같은 줄 (2,1) 칸의 height.
fn row2(core: &DocumentCore) -> (u16, u32, u32) {
    let table = sample_table(core);
    let merged = table.cell_at(2, 0).expect("(2,0) 병합 칸");
    let neighbor = table.cell_at(2, 1).expect("(2,1) 칸");
    (merged.row_span, merged.height, neighbor.height)
}

fn assert_shrunk_table(core: &DocumentCore, want: (u16, u32, u32), origin: i32) {
    assert_eq!(row2(core), want);
    let table = sample_table(core);
    let line = &core.document().sections[0].paragraphs[TABLE_PARA].line_segs[0];
    let outer_height = i64::from(table.common.height)
        + i64::from(table.outer_margin_top)
        + i64::from(table.outer_margin_bottom);
    assert_eq!(line.vertical_pos, origin, "표가 소유한 줄의 위끝 보존");
    assert_eq!(
        i64::from(line.line_height),
        outer_height,
        "표가 소유한 줄의 외곽 높이"
    );
    assert_eq!(line.text_height, line.line_height);
}

fn make_table(rows: u16, cols: u16) -> Table {
    let mut cells = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            cells.push(Cell::new_empty(c, r, 3600, 1000, 1));
        }
    }
    let mut table = Table {
        row_count: rows,
        col_count: cols,
        row_sizes: vec![cols as i16; rows as usize],
        border_fill_id: 1,
        cells,
        ..Default::default()
    };
    table.rebuild_grid();
    table
}

#[test]
fn deleting_spanned_rows_shrinks_merged_cell_and_survives_resave() {
    let mut core = load_sample();
    let origin = core.document().sections[0].paragraphs[TABLE_PARA].line_segs[0].vertical_pos;
    let (span_before, merged_before, row_height) = row2(&core);
    assert_eq!(span_before, 3);
    assert_eq!(
        merged_before,
        row_height * 3,
        "병합 칸 높이는 덮는 줄 높이의 합이다"
    );

    for row in (3..=14).rev() {
        core.delete_table_row_native(0, TABLE_PARA, 0, row)
            .expect("줄 지우기");
    }

    let want = (1, row_height, row_height);
    assert_shrunk_table(&core, want, origin);

    // 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기
    let saved = core.export_hwpx_native().expect("HWPX 저장");
    let reopened = DocumentCore::from_bytes(&saved).expect("HWPX 다시 열기");
    assert_shrunk_table(&reopened, want, origin);
    // 한컴 Print에서 이전 쪽에 남은 표의 높이는 다음 쪽 첫 줄을 소유한 그림에 더하지 않는다.
    for (page, paragraph) in [(8, 57), (13, 111), (18, 149), (19, 158), (20, 164)] {
        let tree = reopened.build_page_render_tree(page - 1).expect("쪽 배치");
        let body = tree
            .root
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
            .expect("본문");
        let column = body
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Column(_)))
            .expect("본문 단");
        let picture = column
            .children
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::Image(image)
                if image.para_index == Some(paragraph) && image.control_index == Some(1))
            })
            .expect("이월된 그림");
        assert!(
            (picture.bbox.y - column.bbox.y).abs() <= 96.0 / 7200.0,
            "{page}쪽 그림 위끝 {} / 단 위끝 {}",
            picture.bbox.y,
            column.bbox.y
        );
    }
    let resaved = reopened.export_hwpx_native().expect("HWPX 재저장");
    assert_shrunk_table(
        &DocumentCore::from_bytes(&resaved).expect("HWPX 재저장본 열기"),
        want,
        origin,
    );

    let saved_hwp = core.export_hwp_native().expect("HWP 저장");
    let reopened_hwp = DocumentCore::from_bytes(&saved_hwp).expect("HWP 다시 열기");
    assert_shrunk_table(&reopened_hwp, want, origin);
    let resaved_hwp = reopened_hwp.export_hwp_native().expect("HWP 재저장");
    assert_shrunk_table(
        &DocumentCore::from_bytes(&resaved_hwp).expect("HWP 재저장본 열기"),
        want,
        origin,
    );
}

#[test]
fn deleting_rows_keeps_the_stored_line_shared_with_an_inline_equation() {
    let mut core = load_sample();
    let parent = &mut core.document_mut().sections[0].paragraphs[TABLE_PARA];
    let stored_height = parent.line_segs[0].line_height;
    let equation_height = 19_000;

    // 표와 뒤따르는 글자 취급 수식이 유일한 저장 줄을 공유한다.
    assert_eq!(parent.line_segs.len(), 1);
    parent.controls.push(Control::Equation(Box::new(Equation {
        common: CommonObjAttr {
            treat_as_char: true,
            width: 900,
            height: equation_height,
            ..Default::default()
        },
        script: "1 over 2".to_string(),
        font_size: 1000,
        ..Default::default()
    })));

    let (_, _, row_height) = row2(&core);
    for row in (3..=14).rev() {
        core.delete_table_row_native(0, TABLE_PARA, 0, row)
            .expect("줄 지우기");
    }

    assert_eq!(row2(&core), (1, row_height, row_height));
    assert!(sample_table(&core).common.height < equation_height);
    let line = &core.document().sections[0].paragraphs[TABLE_PARA].line_segs[0];
    assert_eq!(
        line.line_height, stored_height,
        "수식과 공유하는 줄 높이 보존"
    );
}

#[test]
fn deleting_anchor_row_shrinks_merged_cell_by_that_row() {
    let mut core = load_sample();
    let (_, merged_before, row_height) = row2(&core);

    // 병합 칸의 앵커 줄(2줄)을 지우면 칸은 다음 줄로 내려오고 2줄 병합이 된다.
    core.delete_table_row_native(0, TABLE_PARA, 0, 2)
        .expect("줄 지우기");

    let merged = sample_table(&core).cell_at(2, 0).expect("병합 칸");
    assert_eq!(merged.row_span, 2);
    assert_eq!(merged.height, merged_before - row_height);
}

#[test]
fn merged_cell_height_is_kept_when_deleted_row_height_is_unknown() {
    // 지운 줄에 row_span 1 칸이 없어 줄 높이를 알 수 없으면 병합 칸 높이를
    // 건드리지 않는다.
    let mut table = make_table(2, 2);
    for cell in &mut table.cells {
        if cell.row == 0 {
            cell.row_span = 2;
            cell.height = 2000;
        }
    }
    table.cells.retain(|c| c.row == 0);
    table.rebuild_grid();

    table.delete_row(1).unwrap();

    for cell in &table.cells {
        assert_eq!(cell.row_span, 1);
        assert_eq!(cell.height, 2000);
    }
}

#[test]
fn spanning_merged_cell_never_goes_below_remaining_rows() {
    let mut table = make_table(4, 2);
    table.cells[0].row_span = 3;
    table.cells[0].height = 3000;
    table
        .cells
        .retain(|c| !(c.col == 0 && (c.row == 1 || c.row == 2)));
    table.rebuild_grid();

    table.delete_row(2).unwrap();
    table.delete_row(1).unwrap();

    let merged = table.cell_at(0, 0).unwrap();
    assert_eq!(merged.row_span, 1);
    assert_eq!(merged.height, 1000);
    assert_eq!(table.get_row_heights(), vec![1000, 1000]);
}
