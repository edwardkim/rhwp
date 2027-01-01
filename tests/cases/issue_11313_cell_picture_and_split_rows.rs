//! 관계형(저장 줄·선언 크기와 표·그림·각주의 자리, 글자 폭의 비율).
//! 주석 갱신: 2027-01-01 22:55 KST
//!
//! 측정일 2027-01-01, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 Print 다.
//! 수정 전은 devel 43babb2e50 Native 다. 값은 수정 전 / Native / fresh WASM.
//!
//! - `samples/issue11313/food_poisoning_safety_evaluation.hwp`
//!   ↔ `pdf/issue11313/food_poisoning_safety_evaluation-2020.pdf`(365쪽):
//!   17쪽 97.83/100.00/100.00, 123쪽 97.43/100.00/100.00, 144쪽 92.26/99.70/99.71, 169쪽 97.68/100.00/100.00,
//!   206쪽 97.94/99.66/99.68, 250쪽 97.14/99.89/99.90, 261쪽 65.02/100.00/100.00, 262쪽 16.18/99.22/99.91,
//!   266쪽 87.28/99.19/99.95, 277쪽 90.38/99.94/99.94, 352쪽 97.33/99.84/99.93,
//!   전쪽 최저 16.18/98.76/98.70.
//! - `samples/issue5966/1130000-202100008_franchise_review_report.hwp`
//!   ↔ `pdf/pr_6088_6144/hancom2020/pr_6088_6144_issue5966_franchise_review_report_1130000-202100008_franchise_review_report-2020.pdf`(142쪽, 기존 기준):
//!   34쪽 100.00/100.00/100.00, 35쪽 98.08/100.00/100.00, 전쪽 최저 93.82/93.82/93.85.
//!
//! 증거: `mydocs/pr/assets/issue_11313/{base,native,wasm}/<문서>_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use std::sync::OnceLock;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/issue11313/food_poisoning_safety_evaluation.hwp";
const FRANCHISE: &str = "samples/issue5966/1130000-202100008_franchise_review_report.hwp";

fn bytes() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    BYTES.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    })
}

fn open() -> DocumentCore {
    let core = DocumentCore::from_bytes(bytes()).expect("open");
    assert_eq!(core.page_count(), 365, "한컴 2020 Print 365쪽");
    core
}

fn page(core: &DocumentCore, number: u32) -> RenderNode {
    core.build_page_render_tree(number - 1)
        .unwrap_or_else(|e| panic!("{number}쪽: {e}"))
        .root
}

fn px(hwpunit: i32) -> f64 {
    f64::from(hwpunit) / 75.0
}

fn near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{what}: {actual} != {expected}"
    );
}

fn bottom(bbox: BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn collect<'a>(
    node: &'a RenderNode,
    matches: &dyn Fn(&RenderNode) -> bool,
    into_tables: bool,
    out: &mut Vec<&'a RenderNode>,
) {
    if matches(node) {
        out.push(node);
        return;
    }
    // 칸 안의 줄과 표는 따로 센 문단 번호를 쓴다.
    if !into_tables && matches!(node.node_type, RenderNodeType::Table(_)) {
        return;
    }
    for child in &node.children {
        collect(child, matches, into_tables, out);
    }
}

fn all<'a>(node: &'a RenderNode, matches: &dyn Fn(&RenderNode) -> bool) -> Vec<&'a RenderNode> {
    let mut out = Vec::new();
    collect(node, matches, true, &mut out);
    out
}

fn body(root: &RenderNode) -> &RenderNode {
    root.children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("본문")
}

fn lines(root: &RenderNode, para: usize) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    collect(
        body(root),
        &|node| matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(para)),
        false,
        &mut out,
    );
    assert!(!out.is_empty(), "문단 {para} 줄");
    out
}

fn table(root: &RenderNode, para: usize) -> &RenderNode {
    let mut out = Vec::new();
    collect(
        body(root),
        &|node| matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para)),
        false,
        &mut out,
    );
    assert_eq!(out.len(), 1, "문단 {para} 표");
    out[0]
}

fn cells(table: &RenderNode, row: u16) -> Vec<&RenderNode> {
    table
        .children
        .iter()
        .filter(
            |node| matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == row),
        )
        .collect()
}

fn images(node: &RenderNode) -> Vec<BoundingBox> {
    all(node, &|node| {
        matches!(node.node_type, RenderNodeType::Image(_))
    })
    .iter()
    .map(|node| node.bbox)
    .collect()
}

fn run_text(node: &RenderNode) -> &str {
    match &node.node_type {
        RenderNodeType::TextRun(run) => &run.text,
        _ => "",
    }
}

fn runs(node: &RenderNode) -> Vec<&RenderNode> {
    all(node, &|node| {
        matches!(node.node_type, RenderNodeType::TextRun(_))
    })
}

fn paragraphs(core: &DocumentCore, section: usize) -> &[Paragraph] {
    &core.document().sections[section].paragraphs
}

fn stored(core: &DocumentCore, section: usize, para: usize, line: usize) -> i32 {
    paragraphs(core, section)[para].line_segs[line].vertical_pos
}

fn host_table(core: &DocumentCore, section: usize, para: usize) -> &rhwp::model::table::Table {
    paragraphs(core, section)[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("표")
}

/// 17쪽: `쪽 번호` 스타일이 없는 HWP 5 문서의 쪽번호도 한컴 2020 Print는 Haansoft Batang으로 쓴다.
#[test]
fn implicit_page_number_uses_the_print_default_program() {
    let core = open();
    assert!(core
        .document()
        .doc_info
        .styles
        .iter()
        .all(|style| style.local_name != "쪽 번호"
            && !style.english_name.eq_ignore_ascii_case("Page Number")));
    let root = page(&core, 17);
    let numbers: Vec<_> = runs(&root)
        .into_iter()
        .filter(|node| run_text(node) == "- xi -")
        .collect();
    assert_eq!(numbers.len(), 1, "쪽번호는 하나다");
    let RenderNodeType::TextRun(run) = &numbers[0].node_type else {
        unreachable!()
    };
    assert_eq!(run.style.font_family, "Haansoft Batang");
}

/// 123쪽: 본문 문단의 글자처럼 취급한 표 칸에 단 각주도 그 쪽의 각주다.
#[test]
fn inline_table_cell_note_reaches_the_page_foot() {
    let core = open();
    let noted = host_table(&core, 1, 1321).cells.iter().any(|cell| {
        cell.paragraphs.iter().any(|para| {
            para.controls
                .iter()
                .any(|control| matches!(control, Control::Footnote(_)))
        })
    });
    assert!(
        noted && host_table(&core, 1, 1321).common.treat_as_char,
        "전제: 글자처럼 취급한 표의 칸 각주"
    );
    let root = page(&core, 123);
    let area = all(&root, &|node| {
        matches!(node.node_type, RenderNodeType::FootnoteArea)
    });
    assert_eq!(area.len(), 1, "각주 영역");
    let text: String = runs(area[0]).into_iter().map(run_text).collect();
    let (cell_note, body_note) = (
        text.find("병성감정 및 가축전염병 통계"),
        text.find("www.index.go.kr"),
    );
    assert!(
        cell_note.is_some() && cell_note < body_note,
        "칸 각주가 다음 각주보다 먼저 나온다: {text}"
    );
}

/// 144쪽: 병합 블록의 첫 행 안에서 쪽이 끝나면 그 행의 모든 칸이 쪽 끝까지 닫힌다. 걸침 없는
/// 칸도 걸침 칸과 같은 상자에서 가운데 정렬하므로 첫 줄의 높이가 같다.
#[test]
fn split_block_row_closes_at_the_page_end() {
    let core = open();
    let root = page(&core, 144);
    let split = table(&root, 1);
    let row = cells(split, 13);
    assert!(row.len() >= 6, "13행 칸 {}", row.len());
    // 바깥 아래 여백 283, 쪽 끝 조각의 안쪽 거리 100 HWPUNIT.
    let end = bottom(body(&root).bbox) - px(283 + 100);
    for cell in &row {
        near(bottom(cell.bbox), end, "나뉜 행의 끝");
    }
    let first_line = |col: u16| {
        let cell = row
            .iter()
            .find(
                |node| matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.col == col),
            )
            .unwrap_or_else(|| panic!("{col}열"));
        all(cell, &|node| {
            matches!(node.node_type, RenderNodeType::TextLine(_))
        })[0]
            .bbox
            .y
    };
    for col in [3, 4, 5, 6] {
        near(first_line(col), first_line(2), "이웃 칸의 첫 줄");
    }
}

/// 206쪽: 저장한 첫 조각 높이로 닫은 나뉜 행은 자기 선언 높이만 차지한다. 쪽 끝 띠를 다시 더하지 않는다.
#[test]
fn stored_opening_fragment_keeps_the_declared_last_row() {
    let core = open();
    let host = host_table(&core, 3, 812);
    let declared = host
        .cells
        .iter()
        .filter(|cell| cell.row == 5 && cell.row_span == 1)
        .map(|cell| cell.height as i32)
        .max()
        .expect("5행");
    let root = page(&core, 206);
    let opening = table(&root, 812);
    for cell in cells(opening, 5) {
        near(cell.bbox.height, px(declared), "나뉜 마지막 행");
    }
}

/// 169·352쪽: 한양신명조의 U+3000은 반각이고, 휴먼명조의 U+00AD는 가운뎃점과 비슷한 좁은 폭이다.
#[test]
fn narrow_symbols_keep_the_print_advance() {
    let core = open();
    let root = page(&core, 169);
    let wide: Vec<_> = lines(&root, 324)
        .into_iter()
        .flat_map(runs)
        .filter(|node| run_text(node) == "\u{3000}")
        .collect();
    assert_eq!(wide.len(), 1);
    near(
        wide[0].bbox.width,
        wide[0].bbox.height / 2.0,
        "한양신명조 U+3000",
    );

    let root = page(&core, 352);
    // 「도축-도계장」과 「도축·도계장」은 글자모양이 같고 사이 기호만 다르다.
    let width = |para: usize, head: &str| -> f64 {
        let line = lines(&root, para)[0];
        let RenderNodeType::TextRun(run) = &runs(line)
            .into_iter()
            .find(|node| run_text(node).starts_with(head))
            .expect(head)
            .node_type
        else {
            unreachable!()
        };
        EmbeddedTextMeasurer.estimate_text_width(head, &run.style)
    };
    let hyphen = width(291, "도축\u{ad}") - width(291, "도축");
    assert!(
        hyphen > 0.0 && hyphen < 20.0 * 0.45,
        "휴먼명조 U+00AD 폭 {hyphen}"
    );
}

/// 250·277쪽: 글 아래 그림 띠는 문단 앞 간격을 담은 마지막 줄에서 재고, 그 끝이 다음 문단의 저장
/// 줄과 같으면 앞 간격을 다시 더하지 않는다.
#[test]
fn picture_band_below_text_ends_at_the_next_stored_line() {
    let core = open();
    for (number, section, host, followers) in
        [(250, 4, 175, [176, 177, 178]), (277, 6, 133, [134; 3])]
    {
        let root = page(&core, number);
        let top = body(&root).bbox.y;
        let next = px(stored(&core, section, host + 1, 0));
        let mut pictures = Vec::new();
        collect(
            body(&root),
            &|node| matches!(node.node_type, RenderNodeType::Image(_)),
            false,
            &mut pictures,
        );
        assert!(
            pictures
                .iter()
                .any(|node| (bottom(node.bbox) - top - next).abs() < 1.0),
            "{number}쪽 그림 끝 {next}"
        );
        for para in followers {
            near(
                lines(&root, para)[0].bbox.y - top,
                px(stored(&core, section, para, 0)),
                "그림 아래 문단",
            );
        }
    }
}

/// 261·262쪽: 본문에 남지 않아 다음 쪽으로 넘긴 그림은 그 쪽을 혼자 쓴다. 저장 줄이 쪽 처음으로
/// 되돌아간 다음 문단은 그 다음 쪽을 연다.
#[test]
fn stored_restart_after_an_overflow_picture_opens_a_page() {
    let core = open();
    assert!(
        stored(&core, 6, 24, 0) < stored(&core, 6, 21, 0),
        "전제: 저장 줄 되감김"
    );
    let root = page(&core, 261);
    assert_eq!(images(body(&root)).len(), 1, "넘긴 그림");
    let text: String = runs(body(&root)).into_iter().map(run_text).collect();
    assert!(text.trim().is_empty(), "그림 쪽의 글: {text}");

    let root = page(&core, 262);
    let first = table(&root, 24).bbox;
    near(
        first.y - body(&root).bbox.y,
        px(stored(&core, 6, 24, 0) + i32::from(host_table(&core, 6, 24).outer_margin_top)),
        "다음 쪽 첫 문단",
    );
}

/// 262·266쪽: 칸의 마지막 문단에 단 자리차지 그림은 자기 문단 시작에서 세로 오프셋만큼 내려간다.
/// 음수 오프셋은 문단 시작보다 위로 올라가지 않는다. 글과 그림은 한 덩어리로 칸 가운데에 놓인다.
#[test]
fn cell_picture_below_text_is_centered_with_its_text() {
    let core = open();
    for (number, para) in [(262, 30), (266, 59)] {
        let host = host_table(&core, 6, para);
        let (index, tail) = host.cells[0]
            .paragraphs
            .iter()
            .enumerate()
            .next_back()
            .expect("칸 문단");
        let Some(Control::Picture(picture)) = tail.controls.first() else {
            panic!("{number}쪽 칸 그림")
        };
        assert!(index > 0 && !picture.common.treat_as_char);
        let offset = (picture.common.vertical_offset as i32).max(0);

        let root = page(&core, number);
        let frame = table(&root, para);
        let cell = cells(frame, 0)[0];
        let line = all(cell, &|node| {
            matches!(node.node_type, RenderNodeType::TextLine(_))
        })[0]
            .bbox;
        let pictures = images(cell);
        assert_eq!(pictures.len(), 1, "{number}쪽 그림");
        near(
            pictures[0].y - line.y,
            px(tail.line_segs[0].vertical_pos + offset),
            "문단 시작과 그림",
        );
        near(
            line.y - cell.bbox.y,
            bottom(cell.bbox) - bottom(pictures[0]),
            "위·아래 남는 자리",
        );
    }
}

/// 가맹사업 보고서 34·35쪽: 표가 든 줄과 각주 영역이 겹치면 칸 각주 21번은 본문 각주처럼 다음 쪽
/// 각주 영역의 맨 앞에 놓인다. 두 쪽을 통틀어 한 번만 나온다.
#[test]
fn inline_table_cell_note_moves_on_when_it_would_cover_the_line() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FRANCHISE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    let notes = |number: u32| -> String {
        let root = page(&core, number);
        let area = all(&root, &|node| {
            matches!(node.node_type, RenderNodeType::FootnoteArea)
        });
        assert_eq!(area.len(), 1, "{number}쪽 각주 영역");
        runs(area[0]).into_iter().map(run_text).collect()
    };
    let (table_page, next_page) = (notes(34), notes(35));
    assert!(
        table_page.contains("가맹사업, 이른바 프랜차이즈"),
        "{table_page}"
    );
    assert!(!table_page.contains("앞의 글, 18-27면"), "{table_page}");
    let (moved, own) = (
        next_page.find("앞의 글, 18-27면"),
        next_page.find("2015헌마149"),
    );
    assert!(
        moved.is_some() && moved < own,
        "넘긴 각주가 먼저 나온다: {next_page}"
    );
}
