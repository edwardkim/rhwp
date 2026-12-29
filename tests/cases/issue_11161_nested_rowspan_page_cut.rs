//! 관계형(병합 칸 글줄의 쪽 소속, 이웃 칸 보존, 저장 개체 높이와의 비율) — 쪽 끝에서 나뉘는 중첩 표의 병합 묶음(#11161).
//! 주석 갱신: 2026-12-30 05:06 KST
//!
//! 측정일 2026-12-30, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 95ea033f49 의 Native 다. 쪽수는 두 문서 모두 한컴과 같다.
//!
//! - `samples/issue11161/heritage_repair_reasons.hwp`(16쪽, 공개 입법예고 자료)
//!   ↔ `pdf/issue11161/heritage_repair_reasons-2020.pdf`:
//!   14·15·16쪽 수정 전 75.25 / 46.63 / 25.75,
//!   수정 후 Native 99.91 / 99.99 / 100.00, fresh WASM 99.92 / 99.99 / 100.00.
//!   전쪽 최저는 Native 99.77(12쪽), fresh WASM 99.84(11쪽)
//! - `samples/issue11161/ship_energy_efficiency.hwp`(3쪽, 공개 법령 별표)
//!   ↔ `pdf/issue11161/ship_energy_efficiency-2020.pdf`:
//!   1·2·3쪽 수정 전 55.70 / 55.65 / 43.92,
//!   수정 후 Native 99.93 / 99.95 / 100.00, fresh WASM 99.84 / 99.95 / 100.00.
//!   전쪽 최저는 Native 99.93(1쪽), fresh WASM 99.84(1쪽)
//!
//! 증거: `mydocs/pr/assets/issue_11161/{devel,native,wasm}/*_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 쪽 끝에서 나뉘는 병합 묶음 하나. 쪽은 0 기반이다.
struct Case {
    file: &'static str,
    /// 병합 칸이 있는 안쪽 표의 행 수.
    table_rows: u16,
    /// 원본 줄 재시작이 있는 병합 칸.
    cell: (u16, u16),
    opening_page: u32,
    opening: &'static [&'static str],
    closing: &'static [&'static str],
    /// 앞 쪽에서 모두 끝나는 이웃 칸의 첫 글줄.
    neighbours: &'static [(u16, u16, &'static str)],
}

const SHIP: Case = Case {
    file: "ship_energy_efficiency.hwp",
    table_rows: 30,
    cell: (16, 0),
    opening_page: 0,
    opening: &[
        "일반화물선(별표 20의",
        "2 제1호마목에 따른",
        "일반화물선을 말한다.",
        "이하 이 별표에서 같",
    ],
    closing: &["다)"],
    neighbours: &[
        (16, 1, "1만5천톤 이상"),
        (16, 2, "30"),
        (17, 1, "3천톤 이상 1만5천톤 미만"),
        (17, 2, "0 ∼ 30"),
    ],
};

const HERITAGE: Case = Case {
    file: "heritage_repair_reasons.hwp",
    table_rows: 18,
    cell: (4, 2),
    opening_page: 13,
    opening: &["보존처리공 1명과", "훈증공, 세척공,", "표구공 중 1명을"],
    closing: &["포함한 2명 이상"],
    neighbours: &[
        (4, 0, "보존과학업"),
        (4, 1, "보존과학기술자"),
        (4, 3, "법인"),
        (4, 5, "사무실"),
        (5, 3, "개인"),
    ],
};

fn open(case: &Case) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11161")
        .join(case.file);
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn inner_table(paragraphs: &mut [Paragraph], rows: u16) -> Option<&mut Table> {
    for para in paragraphs {
        for control in &mut para.controls {
            let Control::Table(table) = control else {
                continue;
            };
            if table.row_count == rows {
                return Some(table);
            }
            for cell in &mut table.cells {
                if let Some(found) = inner_table(&mut cell.paragraphs, rows) {
                    return Some(found);
                }
            }
        }
    }
    None
}

fn with_table(case: &Case, edit: impl FnOnce(&mut Table)) -> DocumentCore {
    let mut document: Document = open(case).document().clone();
    let table = document
        .sections
        .iter_mut()
        .find_map(|section| inner_table(&mut section.paragraphs, case.table_rows))
        .expect("안쪽 표");
    edit(table);
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    core
}

fn find_table(node: &RenderNode, rows: u16) -> Option<&RenderNode> {
    match &node.node_type {
        RenderNodeType::Table(table) if table.row_count == rows => Some(node),
        _ => node
            .children
            .iter()
            .find_map(|child| find_table(child, rows)),
    }
}

fn push_lines(node: &RenderNode, lines: &mut Vec<String>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let mut text = String::new();
        push_text(node, &mut text);
        if !text.trim().is_empty() {
            lines.push(text.trim().to_string());
        }
        return;
    }
    for child in &node.children {
        push_lines(child, lines);
    }
}

fn push_text(node: &RenderNode, text: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        text.push_str(&run.text);
    }
    for child in &node.children {
        push_text(child, text);
    }
}

/// 한 쪽에서 안쪽 표의 한 칸에 놓인 글줄. 그 쪽에 표나 칸이 없으면 빈 목록이다.
fn cell_lines(core: &DocumentCore, case: &Case, page: u32, cell: (u16, u16)) -> Vec<String> {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut lines = Vec::new();
    for child in find_table(&tree.root, case.table_rows)
        .map(|table| table.children.as_slice())
        .unwrap_or_default()
    {
        if matches!(&child.node_type, RenderNodeType::TableCell(node) if (node.row, node.col) == cell)
        {
            push_lines(child, &mut lines);
        }
    }
    lines
}

/// 병합 칸의 글줄을 `(앞 쪽, 뒤 쪽)` 으로 나누어 읽는다.
fn split_lines(core: &DocumentCore, case: &Case) -> (Vec<String>, Vec<String>) {
    (
        cell_lines(core, case, case.opening_page, case.cell),
        cell_lines(core, case, case.opening_page + 1, case.cell),
    )
}

fn assert_split_at_the_stored_restart(case: &Case) {
    let core = open(case);
    let (opening, closing) = split_lines(&core, case);
    assert_eq!(opening, case.opening, "{} 앞 조각", case.file);
    assert_eq!(closing, case.closing, "{} 뒤 조각", case.file);
    for &(row, col, text) in case.neighbours {
        let first = cell_lines(&core, case, case.opening_page, (row, col));
        assert_eq!(first.first().map(String::as_str), Some(text), "{row},{col}");
        let next = cell_lines(&core, case, case.opening_page + 1, (row, col));
        assert!(next.is_empty(), "{row},{col} 이웃 칸이 되풀이됨: {next:?}");
    }
}

fn assert_kept_together(core: &DocumentCore, case: &Case) {
    let (opening, closing) = split_lines(core, case);
    assert!(
        opening.is_empty() != closing.is_empty(),
        "병합 칸이 나뉨: {opening:?} / {closing:?}"
    );
    assert_eq!(
        opening.len() + closing.len(),
        case.opening.len() + case.closing.len()
    );
}

/// 병합 칸은 원본에서 줄이 새 쪽 위로 되감긴 자리에서 나뉘고, 이웃 칸은 앞 쪽에서 끝난다.
#[test]
fn ship_table_rowspan_is_split_at_the_stored_restart() {
    assert_split_at_the_stored_restart(&SHIP);
}

/// 글과 표가 한 칸에 섞인 바깥 행에서도 같은 자리에서 나뉜다.
#[test]
fn heritage_table_rowspan_is_split_at_the_stored_restart() {
    assert_split_at_the_stored_restart(&HERITAGE);
}

/// 앞 조각은 저장된 개체 높이만큼 그리고, 칸은 그 안에서 끝난다.
#[test]
fn the_opening_fragment_fills_the_stored_table_height() {
    for case in [&SHIP, &HERITAGE] {
        let mut stored = 0;
        with_table(case, |table| stored = table.common.height);
        let tree = open(case)
            .build_page_render_tree(case.opening_page)
            .expect("렌더 트리");
        let table = find_table(&tree.root, case.table_rows).expect("앞 조각");
        let expected = f64::from(stored) * 96.0 / 7200.0;
        assert!(
            (table.bbox.height - expected).abs() < 0.5,
            "{}: {} / 저장 {expected}",
            case.file,
            table.bbox.height
        );
        let bottom = table.bbox.y + table.bbox.height;
        for cell in &table.children {
            assert!(cell.bbox.y + cell.bbox.height <= bottom + 0.5);
        }
    }
}

/// 반례: 줄이 되감기지 않고 이어지면 한컴이 나눈 흔적이 없으므로 묶음을 나누지 않는다.
#[test]
fn a_rowspan_without_a_stored_restart_is_not_split() {
    for case in [&SHIP, &HERITAGE] {
        let core = with_table(case, |table| {
            let cell = table
                .cells
                .iter_mut()
                .find(|cell| (cell.row, cell.col) == case.cell)
                .expect("병합 칸");
            let lines = &mut cell.paragraphs[0].line_segs;
            for index in 1..lines.len() {
                let previous = &lines[index - 1];
                lines[index].vertical_pos =
                    previous.vertical_pos + previous.line_height + previous.line_spacing;
            }
        });
        assert_kept_together(&core, case);
    }
}

/// 반례: 저장된 개체 높이가 묶음 안에서 닫히지 않으면 앞 조각 높이를 알 수 없어 나누지 않는다.
#[test]
fn a_frame_that_does_not_close_inside_the_block_is_not_split() {
    for case in [&SHIP, &HERITAGE] {
        let core = with_table(case, |table| table.common.height *= 4);
        assert_kept_together(&core, case);
    }
}
