//! 검사 유형: 관계형·고정형. 나뉜 행의 글이 어느 쪽에 놓이고 그림이 칸의 가운데에 서는지(관계형)와 전체 쪽수·조각 아래끝 ±1px(고정형)을 본다.
//! 주석 갱신 2027-01-02T11:10:00+09:00. 새 파일.
//!
//! 측정: 2027-01-02, 96 DPI, `silhouette_raw_match_percent`. 검증한 코드 `58c221f7fd`.
//!
//! 원본 1: `samples/issue11346/1170000-201700002_commercial_act_final_report.hwp`, 519쪽.
//! 기준 1: `pdf/issue11346/1170000-201700002_commercial_act_final_report-2020.pdf`(한/글 2020 Print, 519쪽).
//!
//! | 쪽 | Native | fresh WASM |
//! | --- | --- | --- |
//! | 257 | 99.99% | 100.00% |
//! | 258 | 100.00% | 100.00% |
//! | 403 | 99.99% | 99.99% |
//! | 404 | 99.99% | 100.00% |
//!
//! 전쪽 최저는 Native 98.14%(317쪽), fresh WASM 98.18%(317쪽)이다.
//!
//! 원본 2: `samples/issue8842/1351000-201800239_hpv_cohort_final_report.hwp`, 235쪽.
//! 기준 2: `pdf/issue8842/1351000-201800239_hpv_cohort_final_report-2020.pdf`(한/글 2020 Print, 235쪽).
//!
//! | 쪽 | Native | fresh WASM |
//! | --- | --- | --- |
//! | 31 | 100.00% | 100.00% |
//!
//! 전쪽 최저는 Native 95.42%(234쪽), fresh WASM 95.42%(234쪽)이다.
//! 전쪽 TSV와 비교 그림은 `mydocs/pr/assets/issue_11346/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const ACT: &str = "samples/issue11346/1170000-201700002_commercial_act_final_report.hwp";
const HPV: &str = "samples/issue8842/1351000-201800239_hpv_cohort_final_report.hwp";

struct Cell {
    para: usize,
    row: u16,
    col: u16,
    bbox: BoundingBox,
    text: String,
    images: Vec<BoundingBox>,
}

fn contents(node: &RenderNode, cell: &mut Cell) {
    match &node.node_type {
        RenderNodeType::TextRun(run) => cell
            .text
            .extend(run.text.chars().filter(|c| !c.is_whitespace())),
        RenderNodeType::Image(_) => cell.images.push(node.bbox),
        _ => {}
    }
    node.children.iter().for_each(|child| contents(child, cell));
}

/// 본문에 놓인 표의 칸.
fn cells(node: &RenderNode, found: &mut Vec<Cell>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        for child in &node.children {
            if let RenderNodeType::TableCell(cell) = &child.node_type {
                let mut cell = Cell {
                    para: table.para_index.expect("표의 문단"),
                    row: cell.row,
                    col: cell.col,
                    bbox: child.bbox,
                    text: String::new(),
                    images: Vec::new(),
                };
                contents(child, &mut cell);
                found.push(cell);
            }
        }
        return;
    }
    node.children.iter().for_each(|child| cells(child, found));
}

fn open(path: &str, pages: u32) -> DocumentCore {
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), pages, "한/글 2020 Print 쪽수");
    core
}

fn page(core: &DocumentCore, number: u32) -> Vec<Cell> {
    let mut found = Vec::new();
    cells(
        &core.build_page_render_tree(number - 1).expect("조판").root,
        &mut found,
    );
    found
}

fn cell(cells: &[Cell], para: usize, row: u16, col: u16) -> &Cell {
    cells
        .iter()
        .find(|cell| (cell.para, cell.row, cell.col) == (para, row, col))
        .unwrap_or_else(|| panic!("문단 {para} 표의 칸 ({row}, {col})"))
}

/// 두 문단이 같은 자리에 저장된 칸은 이웃 칸이 나뉘는 쪽 끝에서 함께 나뉜다.
#[test]
fn issue_11346_equal_origins_split_with_the_neighbouring_cells() {
    let core = open(ACT, 519);
    let (before, after) = (page(&core, 257), page(&core, 258));
    let (head, tail) = (cell(&before, 4, 508, 2), cell(&after, 4, 508, 2));
    assert!(head.text.contains("2441의하여"), "{}", head.text);
    assert!(!head.text.contains("804대하여는"), "{}", head.text);
    assert!(tail.text.contains("804대하여는"), "{}", tail.text);
    assert!(!tail.text.contains("2441의하여"), "{}", tail.text);
    // 이웃 칸도 같은 행에서 글이 나뉜다.
    assert!(cell(&before, 4, 508, 0).text.contains("제495조"));
    assert!(cell(&after, 4, 508, 0).text.contains("제481조부터"));
    // 257쪽 표의 아래 선: 기준 PDF 668.6px.
    let bottom = head.bbox.y + head.bbox.height;
    assert!((bottom - 668.6).abs() <= 1.0, "257쪽 아래끝 {bottom:.1}");
}

/// 앞뒤 쪽으로 모두 이어지는 행은 선언 높이가 이 쪽보다 많이 남았을 때만 쪽 끝에서 닫는다.
/// 선언 높이를 거의 쓴 다음 쪽 조각은 마지막 글줄에서 닫는다.
#[test]
fn issue_11346_middle_fragment_closes_at_the_page_end_while_declared_height_remains() {
    let core = open(ACT, 519);
    // 기준 PDF의 아래 선: 403쪽 675.0px, 404쪽 664.7px.
    for (number, expected) in [(403, 675.0), (404, 664.7)] {
        let cells = page(&core, number);
        for col in 0..3 {
            let bbox = cell(&cells, 10, 37, col).bbox;
            let bottom = bbox.y + bbox.height;
            assert!(
                (bottom - expected).abs() <= 1.0,
                "{number}쪽 {col}열 아래끝 {bottom:.1}, 기준 {expected}"
            );
        }
    }
}

/// 표의 저장 높이와 선언 높이가 맞는 마지막 행은 저장 상자 가운데에 그림을 놓는다.
#[test]
fn issue_11346_picture_row_is_centred_in_the_stored_box() {
    let core = open(HPV, 235);
    let cells = page(&core, 31);
    let last = cell(&cells, 388, 4, 0);
    assert!(!last.images.is_empty(), "마지막 행의 그림");
    let centre = last.bbox.y + last.bbox.height / 2.0;
    for image in &last.images {
        let middle = image.y + image.height / 2.0;
        assert!(
            (middle - centre).abs() <= 1.0,
            "그림 가운데 {middle:.1}, 칸 가운데 {centre:.1}"
        );
    }
}
