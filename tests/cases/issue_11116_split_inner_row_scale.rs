//! 관계형(행 높이와 저장 선언·글줄의 쪽 소속) — 마지막 앞 행에서 쪽이 나뉜 표는 행을 줄이지 않는다(#11116).
//! 주석 갱신: 2026-12-29 09:37 KST
//!
//! 측정일 2026-12-29, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 3142bedbc2 의 Native 다. 전체 11쪽으로 한컴과 같다.
//!
//! - `samples/issue11116/postal_rule_amendment.hwpx`(공개 법령안)
//!   ↔ `pdf/issue11116/postal_rule_amendment-2020.pdf`:
//!   6·7쪽 수정 전 53.80·99.63, 수정 후 Native 99.79·99.99, fresh WASM 99.78·99.95
//! - 전쪽 최저는 Native 99.79, fresh WASM 99.78 이다(둘 다 6쪽).
//!
//! 증거: `mydocs/pr/assets/issue_11116/{devel,native,wasm}/postal_rule_amendment_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::page::ColumnDef;
use rhwp::model::table::{Cell, Table};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const HU_PER_PX: f64 = 7200.0 / 96.0;
/// 21행 서식 표가 시작하는 쪽(0부터).
const PAGE: u32 = 5;
/// 저장 줄이 되감긴 행 — 마지막 행(20)의 앞 행이다.
const SPLIT_ROW: u16 = 19;

fn load() -> DocumentCore {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/issue11116/postal_rule_amendment.hwpx"
    ))
    .expect("원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 열기")
}

/// 21행 11열 서식 표의 (구역, 문단).
fn form_position(core: &DocumentCore) -> (usize, usize) {
    let sections = &core.document().sections;
    for (section, body) in sections.iter().enumerate() {
        for (para, paragraph) in body.paragraphs.iter().enumerate() {
            if paragraph.controls.iter().any(|control| {
                matches!(control, Control::Table(t) if t.row_count == 21 && t.col_count == 11)
            }) {
                return (section, para);
            }
        }
    }
    panic!("21행 서식 표");
}

fn form(core: &DocumentCore) -> &Table {
    let (section, para) = form_position(core);
    core.document().sections[section].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("서식 표")
}

/// 서식 표의 나뉜 칸을 바꾼 문서.
fn with_split_cell(edit: impl Fn(&mut Cell)) -> DocumentCore {
    let core = load();
    let (section, para) = form_position(&core);
    let mut document = core.document().clone();
    for control in &mut document.sections[section].paragraphs[para].controls {
        if let Control::Table(table) = control {
            for cell in table.cells.iter_mut().filter(|cell| cell.row == SPLIT_ROW) {
                edit(cell);
            }
        }
    }
    let mut edited = DocumentCore::new_empty();
    edited.set_document(document);
    edited
}

/// 그려진 (행, 칸 높이) — 한 행짜리 칸만 모은다.
fn drawn_rows(core: &DocumentCore, page: u32) -> Vec<(u16, f64)> {
    fn collect(node: &RenderNode, found: &mut Vec<(u16, f64)>) {
        if let RenderNodeType::TableCell(cell) = &node.node_type {
            if cell.row_span == 1 {
                found.push((cell.row, node.bbox.height));
            }
        }
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

fn page_text(core: &DocumentCore, page: u32) -> String {
    fn collect(node: &RenderNode, text: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            text.extend(run.text.chars().filter(|ch| !ch.is_whitespace()));
        }
        for child in &node.children {
            collect(child, text);
        }
    }
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut text = String::new();
    collect(&tree.root, &mut text);
    text
}

/// 나뉜 행보다 앞에 있는 행 가운데 저장 선언보다 낮게 그려진 행.
fn shrunk_rows(core: &DocumentCore) -> Vec<(u16, f64, f64)> {
    let table = form(core);
    let mut shrunk = Vec::new();
    let drawn = drawn_rows(core, PAGE);
    assert!(drawn.len() >= 10, "서식 표의 칸: {drawn:?}");
    for (row, height) in drawn {
        let declared = table
            .cells
            .iter()
            .filter(|cell| cell.row == row && cell.row_span == 1)
            .map(|cell| f64::from(cell.height) / HU_PER_PX)
            .fold(0.0, f64::max);
        if row < SPLIT_ROW && height < declared - 0.1 {
            shrunk.push((row, height, declared));
        }
    }
    shrunk
}

/// 마지막 앞 행의 칸 안에서 쪽이 나뉜 표는 앞 행을 저장 선언 높이로 그리고, 되감긴 줄부터
/// 다음 쪽에 이어 놓는다.
#[test]
fn rows_keep_their_declared_height_when_an_inner_row_was_split() {
    let core = load();
    let shrunk = shrunk_rows(&core);
    assert!(shrunk.is_empty(), "선언보다 낮은 행: {shrunk:?}");

    let (first, second) = (page_text(&core, PAGE), page_text(&core, PAGE + 1));
    let tail = "신용(체크)카드로수수료를";
    assert!(!first.contains(tail), "되감긴 줄은 앞 쪽에 없다");
    assert_eq!(
        second.matches(tail).count(),
        1,
        "되감긴 줄은 다음 쪽에 한 번"
    );
}

/// 반례: 되감김이 없거나 여러 단으로 흐르는 칸의 되감김이면 쪽 나눔의 증거가 아니다.
/// 개체 높이가 표 전체의 높이이므로 종전처럼 비례로 줄인다.
#[test]
fn rows_still_shrink_without_evidence_of_a_page_split() {
    let descending = with_split_cell(|cell| {
        let mut next = 0;
        for line in cell.paragraphs.iter_mut().flat_map(|p| &mut p.line_segs) {
            line.vertical_pos = next;
            next += line.line_height + line.line_spacing;
        }
    });
    assert!(!shrunk_rows(&descending).is_empty(), "되감기지 않은 칸");

    let columns = with_split_cell(|cell| {
        cell.paragraphs[0]
            .controls
            .push(Control::ColumnDef(ColumnDef {
                column_count: 2,
                same_width: true,
                ..Default::default()
            }));
    });
    assert!(!shrunk_rows(&columns).is_empty(), "여러 단으로 흐르는 칸");
}

/// 한 단만 선언한 칸은 글이 단 사이로 흐르지 않으므로 되감김이 그대로 쪽 나눔의 증거다.
#[test]
fn a_single_column_definition_keeps_the_split_evidence() {
    let single = with_split_cell(|cell| {
        cell.paragraphs[0]
            .controls
            .push(Control::ColumnDef(ColumnDef {
                column_count: 1,
                same_width: true,
                ..Default::default()
            }));
    });
    assert!(shrunk_rows(&single).is_empty());
}
