//! 관계형(표 행 높이와 저장 개체 높이의 일치, 로고 그림의 행 소속) — 같은 저장 위치에 겹친 그림 줄(#11167).
//! 주석 갱신: 2026-12-30 07:59 KST
//!
//! 측정일 2026-12-30, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2024 13.0.0.4225 Print 다.
//! 수정 전은 devel 8929f26835 의 Native 다. 쪽수는 한컴과 같은 2쪽이다.
//!
//! - `samples/issue11167/coast_guard_press_release.hwp`(2쪽, 공개 보도자료)
//!   ↔ `pdf/issue11167/coast_guard_press_release-2024.pdf`:
//!   1·2쪽 수정 전 100.00 / 77.72,
//!   수정 후 Native 100.00 / 99.99, fresh WASM 100.00 / 99.99.
//!   전쪽 최저는 Native 99.99(2쪽), fresh WASM 99.99(2쪽)
//!
//! 증거: `mydocs/pr/assets/issue_11167/{devel,native,wasm}/*_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::table::{Cell, Table};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

/// 「담당 부서」 표(3행 6열)가 있는 문단. 2쪽에 놓인다.
const TABLE_PARA: usize = 11;
/// 로고 그림 셋을 두 줄에 담은 끝 행.
const LOGO_ROW: u16 = 2;

fn press_release() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11167/coast_guard_press_release.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn contact_table(document: &mut Document) -> &mut Table {
    document.sections[0].paragraphs[TABLE_PARA]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Table(table) => Some(&mut **table),
            _ => None,
        })
        .expect("담당 부서 표")
}

fn with_logo_cell(edit: impl FnOnce(&mut Cell)) -> DocumentCore {
    let mut document = press_release().document().clone();
    let cell = contact_table(&mut document)
        .cells
        .iter_mut()
        .find(|cell| cell.row == LOGO_ROW)
        .expect("로고 칸");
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

fn pictures(node: &RenderNode, found: &mut Vec<BoundingBox>) {
    if matches!(node.node_type, RenderNodeType::Image(_)) {
        found.push(node.bbox);
    }
    for child in &node.children {
        pictures(child, found);
    }
}

/// `(표 상자, 첫 열 칸의 행별 상자, 로고 그림 상자)`.
fn layout(core: &DocumentCore) -> (BoundingBox, Vec<BoundingBox>, Vec<BoundingBox>) {
    let tree = core.build_page_render_tree(1).expect("렌더 트리");
    let table = table_node(&tree.root).expect("2쪽의 표");
    let mut rows = Vec::new();
    let mut logos = Vec::new();
    for child in &table.children {
        if let RenderNodeType::TableCell(cell) = &child.node_type {
            if cell.col == 0 {
                rows.push(child.bbox);
            }
            if cell.row == LOGO_ROW {
                pictures(child, &mut logos);
            }
        }
    }
    (table.bbox, rows, logos)
}

fn px(hwpunit: u32) -> f64 {
    f64::from(hwpunit) * 96.0 / 7200.0
}

/// 겹친 그림 줄이 끝 행만큼만 차지하므로 앞 두 행은 저장된 칸 높이를 지킨다.
#[test]
fn rows_above_the_overlapped_logos_keep_their_stored_height() {
    let core = press_release();
    let (table, rows, _) = layout(&core);
    let mut document = core.document().clone();
    let stored = contact_table(&mut document);
    for (row, bbox) in rows.iter().enumerate().take(usize::from(LOGO_ROW)) {
        let declared = stored
            .cells
            .iter()
            .find(|cell| usize::from(cell.row) == row)
            .map(|cell| px(cell.height))
            .expect("저장된 칸 높이");
        assert!(
            (bbox.height - declared).abs() < 0.5,
            "{row}행: {} / 저장 {declared}",
            bbox.height
        );
    }
    assert!((table.height - px(stored.common.height)).abs() < 0.5);
}

/// 로고 셋은 모두 끝 행 안에 있고, 두 줄의 그림이 세로로 겹친다.
#[test]
fn the_logos_share_the_last_row() {
    let (_, rows, logos) = layout(&press_release());
    let row = rows[usize::from(LOGO_ROW)];
    assert_eq!(logos.len(), 3);
    for logo in &logos {
        assert!(logo.y >= row.y - 0.5, "{logo:?} / {row:?}");
        assert!(
            logo.y + logo.height <= row.y + row.height + 0.5,
            "{logo:?} / {row:?}"
        );
    }
    let lowest_top = logos.iter().map(|logo| logo.y).fold(f64::MIN, f64::max);
    let highest_bottom = logos
        .iter()
        .map(|logo| logo.y + logo.height)
        .fold(f64::MAX, f64::min);
    assert!(lowest_top < highest_bottom);
}

/// 반례: 줄간격이 음수가 아니면 같은 저장 위치는 겹침의 기록이 아니므로 줄을 합치지 않는다.
#[test]
fn lines_without_negative_spacing_are_still_stacked() {
    let core = with_logo_cell(|cell| {
        for line in &mut cell.paragraphs[0].line_segs {
            line.line_spacing = 0;
        }
    });
    let mut document = core.document().clone();
    let stacked: i32 = contact_table(&mut document)
        .cells
        .iter()
        .find(|cell| cell.row == LOGO_ROW)
        .expect("로고 칸")
        .paragraphs[0]
        .line_segs
        .iter()
        .map(|line| line.line_height)
        .sum();
    let (_, rows, _) = layout(&core);
    let height = rows[usize::from(LOGO_ROW)].height;
    assert!(height + 0.5 >= px(stacked as u32), "{height}");
}
