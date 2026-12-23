//! 관계형·고정형 검사. 문서 이슈 #1094 중첩 표의 셀 안에서 쪽을 넘기는 문구의 순서와 소속.
//! 주석 갱신 2026-12-23 19:10 KST.
//! 직전 변경 1423b68e13af415aff292f8f8424175ffb91c325 (2026-12-18 22:37:13 KST).
//! 2026-12-16 측정, 2026-12-18 재측정 동일. 한컴 2020 Print PDF와 96 DPI, 경계 보정 전 2px 실루엣 일치율.
//! Native / fresh WASM 순서. 출처와 전쪽 TSV는 pdf/docs1094/README.md 참조.
//! 73498.hwp 전체 56쪽 최저 99.12 / 99.15%. 32·37·38쪽 각 100.00 / 100.00%,
//! 33쪽 99.90 / 99.90%. 82846.hwpx 전체 20쪽 최저 98.80 / 98.80%.
//! 4쪽 98.80 / 98.80%, 5·8쪽 각 100.00 / 100.00%, 9쪽 99.21 / 99.14%,
//! 10쪽 99.84 / 99.84%, 11쪽 99.93 / 99.93%.
//! 2026-12-23 칸 문단 줄 구성의 재사용 전후 두 문서의 전쪽 SVG가 바이트까지 같아 위 측정값을 유지한다.

use rhwp::diagnostics::perf_counters::{
    thread_cell_paragraph_compositions, thread_table_row_height_solves,
};
use rhwp::document_core::DocumentCore;
use rhwp::renderer::{
    font_environment::FontEnvironment,
    render_tree::{RenderNode, RenderNodeType},
};
use std::{fs, path::Path};

fn open(file: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/docs1094");
    let mut doc = DocumentCore::from_bytes(&fs::read(path.join(file)).unwrap()).unwrap();
    // 별도 프로그램을 선택하지 않은 최초 조판에서도 표 머리글만 남은 쪽이 없어야 한다.
    assert_eq!(doc.page_count(), pages, "{file} 기본 조판");
    let (id, _) = file.split_once('.').unwrap();
    let profile = fs::read_to_string(path.join(format!("{id}-poppy.json"))).unwrap();
    doc.set_font_environment(Some(FontEnvironment::from_json(&profile).unwrap()))
        .unwrap();
    assert_eq!(doc.page_count(), pages, "{file} 인쇄 글꼴 설정");
    doc
}

#[derive(Default)]
struct Cell {
    text: String,
    centers: Vec<(f64, f64)>,
}

// 중첩 셀의 문구는 가장 안쪽 셀에서 한 번만 센다.
fn collect<'a>(
    node: &'a RenderNode,
    owner: &mut Cell,
    cells: &mut Vec<(u16, Cell, &'a RenderNode)>,
) {
    if let RenderNodeType::TableCell(info) = &node.node_type {
        let mut cell = Cell::default();
        for child in &node.children {
            collect(child, &mut cell, cells);
        }
        cells.push((info.col, cell, node));
        return;
    }
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if !run.text.trim().is_empty() {
            owner.text.extend(run.text.split_whitespace());
            let b = &node.bbox;
            owner
                .centers
                .push((b.x + b.width / 2., b.y + b.height / 2.));
        }
    }
    for child in &node.children {
        collect(child, owner, cells);
    }
}

fn check_cut(doc: &DocumentCore, page: u32, col: u16, end: &str, start: &str, count: usize) {
    for (number, first, phrase) in [(page, false, end), (page + 1, true, start)] {
        let tree = doc.build_page_render_tree(number - 1).unwrap();
        let mut cells = Vec::new();
        collect(&tree.root, &mut Cell::default(), &mut cells);
        let mut spans = Vec::new();
        for (column, cell, node) in cells {
            let found = if first {
                cell.text.starts_with(phrase)
            } else {
                cell.text.ends_with(phrase)
            };
            if !found {
                continue;
            }
            assert_eq!(column, col, "{number}쪽 {phrase}");
            let b = &node.bbox;
            let &(x, y) = if first {
                cell.centers.first()
            } else {
                cell.centers.last()
            }
            .unwrap();
            assert!(
                (b.x..=b.x + b.width).contains(&x) && (b.y..=b.y + b.height).contains(&y),
                "{number}쪽 {phrase} 셀 밖 ({x},{y}) {b:?}"
            );
            spans.push((b.x, b.x + b.width));
        }
        assert_eq!(spans.len(), count, "{number}쪽 {phrase}");
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(
            spans.windows(2).all(|pair| pair[0].1 <= pair[1].0),
            "{number}쪽 현행과 개정안이 겹침"
        );
    }
}

#[test]
fn gas_rules_finish_the_last_line_before_the_next_fragment() {
    let doc = open("73498.hwp", 56);
    check_cut(
        &doc,
        32,
        0,
        "나.기술기준1)∼2)(생략)",
        "3)충전작업은「항만법」제33조",
        1,
    );
    check_cut(&doc, 37, 0, "한국가스공사,한국천", "연가스수소차량협회", 1);
}

#[test]
fn forest_rules_continue_in_each_owning_cell() {
    let doc = open("82846.hwpx", 20);
    check_cut(&doc, 4, 2, "산림공학교육과정을이", "수한사람", 1);
    check_cut(&doc, 8, 0, "1개월이내에", "해당인력을충원해야한다.", 2);
    check_cut(
        &doc,
        10,
        3,
        "해당업무실무경력이2년이상인기능2급이",
        "상산림경영기술자(국유림만해당한다)",
        2,
    );
}

fn count_tables(paragraphs: &[rhwp::model::paragraph::Paragraph]) -> usize {
    paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .map(|control| match control {
            rhwp::model::control::Control::Table(table) => {
                1 + table
                    .cells
                    .iter()
                    .map(|cell| count_tables(&cell.paragraphs))
                    .sum::<usize>()
            }
            _ => 0,
        })
        .sum()
}

// 쪽 나누기 두 번(기본 조판, 인쇄 글꼴 설정)의 준비 범위와 스캔 범위가 표마다 행 높이를
// 한 번씩 푼다. 컷 후보마다 다시 풀던 때는 73498이 714회, 82846이 1,042회였다.
#[test]
fn a_nested_table_is_not_solved_again_for_every_cut_candidate() {
    for (file, pages) in [("73498.hwp", 56), ("82846.hwpx", 20)] {
        let before = thread_table_row_height_solves();
        let doc = open(file, pages);
        let solves = thread_table_row_height_solves() - before;
        let tables: usize = doc
            .document()
            .sections
            .iter()
            .map(|section| count_tables(&section.paragraphs))
            .sum();
        assert!(tables > 0, "{file}");
        assert!(
            solves <= 4 * tables as u64,
            "{file} 표 {tables}개의 행 높이를 {solves}회 풀었다"
        );
    }
}

fn count_cell_paragraphs(paragraphs: &[rhwp::model::paragraph::Paragraph]) -> usize {
    paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .map(|control| match control {
            rhwp::model::control::Control::Table(table) => table
                .cells
                .iter()
                .map(|cell| cell.paragraphs.len() + count_cell_paragraphs(&cell.paragraphs))
                .sum(),
            _ => 0,
        })
        .sum()
}

// 위와 같은 두 범위에서 칸 문단의 줄을 한 번씩 구성한다. 행 높이 측정과 줄 유닛이
// 따로 구성하던 때는 8,282회로 이 상한(5,696회)을 넘었다.
#[test]
fn a_cell_paragraph_is_not_composed_again_for_every_cut_candidate() {
    let before = thread_cell_paragraph_compositions();
    let doc = open("82846.hwpx", 20);
    let composed = thread_cell_paragraph_compositions() - before;
    let paragraphs: usize = doc
        .document()
        .sections
        .iter()
        .map(|section| count_cell_paragraphs(&section.paragraphs))
        .sum();
    assert!(paragraphs > 0);
    assert!(
        composed <= 4 * paragraphs as u64,
        "칸 문단 {paragraphs}개의 줄을 {composed}회 구성했다"
    );
}
