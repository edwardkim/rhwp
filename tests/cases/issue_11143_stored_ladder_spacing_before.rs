//! 관계형(행·글줄의 쪽 소속, 내용 보존) — 첫 문단의 위 간격 아래에서 시작하는 저장 줄 사다리(#11143).
//! 주석 갱신: 2026-12-29 22:43 KST
//!
//! 측정일 2026-12-29, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 7acbe9e8bf 의 Native 다. 전체 7쪽으로 한컴과 같다.
//!
//! - `samples/issue11143/policy_research_review.hwp`(공개 행정 문서)
//!   ↔ `pdf/issue11143/policy_research_review-2020.pdf`:
//!   4쪽 수정 전 99.16, 5쪽 69.20, 6쪽 81.24, 7쪽 73.47,
//!   수정 후 네 쪽 모두 Native 100.00, fresh WASM 100.00
//! - 전쪽 최저는 Native 99.98(1쪽), fresh WASM 99.99(1쪽)이다.
//!
//! 증거: `mydocs/pr/assets/issue_11143/{devel,native,wasm}/policy_research_review_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 과제별 검토의견 표(33행 5열)의 문단.
const TABLE_PARA: usize = 26;
/// 4쪽 끝에 놓이는 행.
const LAST_ROW_OF_PAGE_4: usize = 16;

fn review_result() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11143/policy_research_review.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn review_table(core: &DocumentCore) -> &Table {
    core.document().sections[0].paragraphs[TABLE_PARA]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(&**table),
            _ => None,
        })
        .expect("검토의견 표")
}

fn table_node(node: &RenderNode) -> Option<&RenderNode> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(TABLE_PARA) {
            return Some(node);
        }
    }
    node.children.iter().find_map(table_node)
}

fn text(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.extend(run.text.chars().filter(|c| !c.is_whitespace()));
    }
    for child in &node.children {
        text(child, out);
    }
}

/// 한 쪽에 실제로 글이 놓인 의견 칸(3·4열)의 `(행, 열, 글)`. 되풀이된 제목 행은 뺀다.
fn opinions(core: &DocumentCore, page: u32) -> Vec<(usize, usize, String)> {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut found = Vec::new();
    for child in &table_node(&tree.root).expect("표 조각").children {
        let RenderNodeType::TableCell(cell) = &child.node_type else {
            continue;
        };
        if cell.row == 0 || cell.col < 3 {
            continue;
        }
        let mut content = String::new();
        text(child, &mut content);
        if !content.is_empty() {
            found.push((usize::from(cell.row), usize::from(cell.col), content));
        }
    }
    found.sort();
    found
}

/// 한컴처럼 4·5·6쪽 끝 행은 마지막 글줄까지 그 쪽에 놓이고, 다음 쪽은 그다음 행에서 시작한다.
#[test]
fn a_row_whose_last_line_fits_does_not_leave_a_line_for_the_next_page() {
    let core = review_result();
    let span = |page: u32| {
        let rows = opinions(&core, page);
        (rows[0].0, rows[rows.len() - 1].0)
    };
    assert_eq!(
        [span(3), span(4), span(5), span(6)],
        [(10, 16), (17, 23), (24, 28), (29, 32)]
    );
}

/// 표가 이어지는 3~7쪽을 차례로 읽으면 의견 칸의 글이 빠지거나 되풀이되지 않는다.
#[test]
fn every_opinion_is_kept_once_across_the_pages() {
    let core = review_result();
    let mut placed = std::collections::BTreeMap::<(usize, usize), String>::new();
    for page in 1..7 {
        for (row, col, content) in opinions(&core, page) {
            placed.entry((row, col)).or_default().push_str(&content);
        }
    }
    for cell in &review_table(&core).cells {
        let key = (usize::from(cell.row), usize::from(cell.col));
        if key.0 == 0 || key.1 < 3 {
            continue;
        }
        let source: String = cell
            .paragraphs
            .iter()
            .flat_map(|para| para.text.chars())
            .filter(|c| !c.is_whitespace())
            .collect();
        assert_eq!(placed.get(&key), Some(&source), "{key:?}");
    }
}

/// 반례: 첫 줄이 칸 위 끝에서도 첫 문단의 위 간격에서도 시작하지 않으면 저장 줄의 끝을 알 수 없다.
/// 그런 칸은 마지막 줄의 뒤 간격까지 자리가 있어야 하므로 한 줄을 다음 쪽으로 넘긴다.
#[test]
fn an_unexplained_first_line_origin_still_reserves_the_trailing_gap() {
    let mut document = review_result().document().clone();
    for control in &mut document.sections[0].paragraphs[TABLE_PARA].controls {
        let Control::Table(table) = control else {
            continue;
        };
        for cell in &mut table.cells {
            if usize::from(cell.row) == LAST_ROW_OF_PAGE_4 && cell.col >= 3 {
                for line in cell.paragraphs.iter_mut().flat_map(|p| &mut p.line_segs) {
                    line.vertical_pos += 150;
                }
            }
        }
    }
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    assert_eq!(opinions(&core, 4)[0].0, LAST_ROW_OF_PAGE_4);
}

/// 반례: 첫 줄이 위 간격 아래에서 시작해도 마지막 줄의 저장 위치가 되감기면 이어진 사다리가 아니다.
/// 마지막 줄은 다음 쪽으로 넘어가고, 두 조각을 이으면 원문의 글이 한 번씩만 나온다.
#[test]
fn a_reset_after_the_paragraph_spacing_keeps_the_last_line_on_the_next_page() {
    let mut document = review_result().document().clone();
    let table = document.sections[0].paragraphs[TABLE_PARA]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("검토의견 표");
    let cell = table
        .cells
        .iter_mut()
        .find(|cell| usize::from(cell.row) == LAST_ROW_OF_PAGE_4 && cell.col == 3)
        .expect("4쪽 끝 행의 의견 칸");
    let para = &mut cell.paragraphs[0];
    assert!(para.line_segs[0].vertical_pos > 0 && para.line_segs.len() > 2);
    para.line_segs.last_mut().expect("마지막 줄").vertical_pos = 0;
    let source: String = para.text.chars().filter(|c| !c.is_whitespace()).collect();

    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    let part = |page: u32| -> String {
        opinions(&core, page)
            .into_iter()
            .filter(|(row, col, _)| (*row, *col) == (LAST_ROW_OF_PAGE_4, 3))
            .map(|(_, _, content)| content)
            .collect()
    };
    let (first, last) = (part(3), part(4));
    assert!(!first.is_empty() && !last.is_empty(), "{first} / {last}");
    assert_eq!(first + &last, source);
}
