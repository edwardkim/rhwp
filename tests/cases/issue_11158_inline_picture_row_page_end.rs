//! 관계형(표 행의 쪽 소속, 내용 보존) — 그림 줄이 쪽 끝에 들어가지 못하는 표 행(#11158).
//! 주석 갱신: 2026-12-30 01:59 KST
//!
//! 측정일 2026-12-30, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 7acbe9e8bf 의 Native 다. 전체 9쪽으로 한컴과 같다.
//!
//! - `samples/issue11158/trademark_list.hwp`(공개 보도자료)
//!   ↔ `pdf/issue11158/trademark_list-2020.pdf`:
//!   7쪽 수정 전 94.35, 8쪽 41.68, 9쪽 56.35,
//!   수정 후 세 쪽 모두 Native 100.00, fresh WASM 100.00
//! - 전쪽 최저는 Native 99.82(1쪽), fresh WASM 99.82(1쪽)이다.
//!
//! 증거: `mydocs/pr/assets/issue_11158/{devel,native,wasm}/trademark_list_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::table::{Cell, Table};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 상표 목록 표(30행 5열)의 문단. 5~9쪽에 이어진다.
const TABLE_PARA: usize = 38;
const PICTURE_COL: u16 = 2;
/// 7쪽 끝에 걸린 행.
const ROW_AT_PAGE_END: u16 = 18;

fn trademark_list() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11158/trademark_list.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn list_table(document: &mut Document) -> &mut Table {
    document.sections[0].paragraphs[TABLE_PARA]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Table(table) => Some(&mut **table),
            _ => None,
        })
        .expect("상표 목록 표")
}

fn with_cell(col: u16, edit: impl FnOnce(&mut Cell)) -> DocumentCore {
    let mut document = trademark_list().document().clone();
    let cell = list_table(&mut document)
        .cells
        .iter_mut()
        .find(|cell| cell.row == ROW_AT_PAGE_END && cell.col == col)
        .expect("고칠 칸");
    edit(cell);
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    core
}

fn table_node(node: &RenderNode) -> Option<&RenderNode> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(TABLE_PARA) {
            return Some(node);
        }
    }
    node.children.iter().find_map(table_node)
}

fn has(node: &RenderNode, wanted: &impl Fn(&RenderNodeType) -> bool) -> bool {
    wanted(&node.node_type) || node.children.iter().any(|child| has(child, wanted))
}

/// 한 쪽의 표 조각에서 글이나 그림이 실제로 놓인 `(행, 열)`. 되풀이된 제목 행은 뺀다.
fn filled_cells(core: &DocumentCore, page: u32) -> Vec<(u16, u16)> {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut cells: Vec<_> = table_node(&tree.root)
        .expect("표 조각")
        .children
        .iter()
        .filter_map(|child| match &child.node_type {
            RenderNodeType::TableCell(cell)
                if cell.row > 0
                    && has(child, &|node| match node {
                        RenderNodeType::TextRun(run) => !run.text.trim().is_empty(),
                        RenderNodeType::Image(_) => true,
                        _ => false,
                    }) =>
            {
                Some((cell.row, cell.col))
            }
            _ => None,
        })
        .collect();
    cells.sort_unstable();
    cells.dedup();
    cells
}

fn rows(core: &DocumentCore, page: u32) -> Vec<u16> {
    let mut rows: Vec<_> = filled_cells(core, page).iter().map(|cell| cell.0).collect();
    rows.dedup();
    rows
}

/// 그림 줄이 남은 자리에 들어가지 못하는 행은 글 칸까지 함께 다음 쪽에서 시작한다.
#[test]
fn a_row_whose_picture_does_not_fit_starts_on_the_next_page() {
    let core = trademark_list();
    assert_eq!(rows(&core, 6), (12..=17).collect::<Vec<_>>());
    assert_eq!(rows(&core, 7), (18..=24).collect::<Vec<_>>());
    assert_eq!(rows(&core, 8), (25..=29).collect::<Vec<_>>());
}

/// 다섯 쪽을 합치면 모든 행의 그림 칸이 한 번씩만 나온다.
#[test]
fn every_picture_cell_appears_once() {
    let core = trademark_list();
    let mut pictures: Vec<u16> = (4..9)
        .flat_map(|page| filled_cells(&core, page))
        .filter(|cell| cell.1 == PICTURE_COL)
        .map(|cell| cell.0)
        .collect();
    pictures.sort_unstable();
    assert_eq!(pictures, (1..30).collect::<Vec<_>>());
}

/// 반례: 그림이 없는 행은 지금처럼 들어가는 글줄을 앞 쪽에 남기고 나뉜다.
#[test]
fn a_text_row_is_still_split_at_the_page_end() {
    let core = with_cell(PICTURE_COL, |cell| {
        let para = &mut cell.paragraphs[0];
        para.controls.clear();
        for line in &mut para.line_segs {
            line.line_height = 1000;
            line.text_height = 1000;
            line.baseline_distance = 850;
        }
    });
    assert!(rows(&core, 6).contains(&ROW_AT_PAGE_END));
    assert!(rows(&core, 7).contains(&ROW_AT_PAGE_END));
}

/// 반례: 저장된 줄이 행 안에서 쪽 위로 되감기면 한컴이 그 자리에서 나눈 행이므로 그대로 나눈다.
#[test]
fn a_row_with_a_stored_page_break_is_still_split_there() {
    let core = with_cell(3, |cell| {
        let lines = &mut cell.paragraphs[0].line_segs;
        let restart = lines[3].vertical_pos;
        for line in &mut lines[3..] {
            line.vertical_pos -= restart;
        }
    });
    assert!(rows(&core, 6).contains(&ROW_AT_PAGE_END));
    assert!(rows(&core, 7).contains(&ROW_AT_PAGE_END));
}
