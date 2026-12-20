//! 관계형·고정형 — [#10235] RowBreak 표의 쪽 끝 행 내용 수용, 이어받은 병합 칸 행 높이, 저장 되감김 칸 첫 조각 정렬. 쪽수는 고정형.
//! 주석 갱신: 2026-12-12 16:17 KST (새 파일)
//! 측정: 2026-12-12, `scripts/visual_sweep.py --silhouette-only` raw(`silhouette_raw_match_percent`), 96 DPI,
//!   한/글 2024 Print 30쪽 대 rhwp 30쪽(Native·fresh WASM 모두 쪽수 일치).
//!   대상 쪽 Native / fresh WASM: 19쪽 100.00 / 100.00 · 24쪽 99.99 / 99.99 · 25쪽 100.00 / 100.00.
//!   전쪽 최저 Native 96.77 · fresh WASM 96.81(둘 다 3쪽, 휴먼명조 판 차이로 인한 글꼴 예외 — 인쇄 PC 의
//!   휴먼명조 폭이 공급 HMKMM.TTF 1.20 과 다름, 배치 동일). 3쪽 밖 전쪽 98% 이상.
//!   증거: `mydocs/pr/assets/issue_10235/{native,wasm}/lips_small_business_loan_notice_silhouette.tsv`.
//!   좌표 대신 관계(칸 소속·행 순서·가운데 정렬의 위·아래 여백 대칭·선언 행 높이)를 검사한다.
//!
//! 원본 `samples/issue10235/lips_small_business_loan_notice.hwp`(HWP 5.0, 한/글 2024 13.0.0.2760 저장, 30쪽,
//! 기업마당 공개 공고문)와 같은 원본의 한/글 2024 Print `pdf/issue10235/lips_small_business_loan_notice-hancom2024.pdf`.
//! 기대값은 저장값(HWPUNIT)과 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   19쪽 「대출제한사항」 16×2 표(pi 319, RowBreak): 남은 띠 146.0px
//!     행 8 선언 12173 HU = 162.3px, 내용 칸 마지막 줄 끝 10526 HU + 칸 안 여백 141+141 HU = 144.1px
//!     → 한/글은 행 8 을 19쪽에 두고 20쪽을 행 9 로 시작한다(30쪽).
//!   24쪽 11×3 표(pi 343) 행 2~3 병합 칸(1,1 열, valign=Center): 저장 줄이 문단 10 에서 vpos 0 으로 되감김,
//!     되감김 앞 내용 13564 HU = 180.9px → 한/글은 첫 조각 띠 안에서 이 내용을 가운데 정렬한다.
//!   25쪽 같은 표 행 10(「❽ 기타」) 선언 4482 HU = 59.8px → 한/글 59px. 행 3~10 병합 칸(48490 HU)의
//!     요구는 이어받은 내용으로 커진 행 3 이 채운다.
//! ```
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10235/lips_small_business_loan_notice.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 30;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(7px 이상)보다 작다.
const TOLERANCE_PX: f64 = 1.0;
const LOAN_LIMIT_TABLE: usize = 319;
const DOCUMENT_TABLE: usize = 343;

fn document() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("원문 읽기")).expect("원문 열기");
    assert_eq!(
        core.page_count(),
        PRINT_PAGE_COUNT,
        "독립 Print 의 전체 쪽수"
    );
    core
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn table(root: &RenderNode, para: usize) -> Option<&RenderNode> {
    nodes(root).into_iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::Table(table)
            if table.para_index == Some(para) && table.cell_context.is_none())
    })
}

fn cell(table: &RenderNode, row: u16, col: u16) -> Option<&RenderNode> {
    table.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(cell)
            if cell.row == row && cell.col == col)
    })
}

fn cell_rows(table: &RenderNode) -> Vec<u16> {
    table
        .children
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TableCell(cell) => Some(cell.row),
            _ => None,
        })
        .collect()
}

fn text(node: &RenderNode) -> String {
    nodes(node)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect()
}

fn text_lines(node: &RenderNode) -> Vec<BoundingBox> {
    nodes(node)
        .into_iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
        .map(|node| node.bbox.clone())
        .collect()
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

#[test]
fn declared_overflow_row_content_closes_page_nineteen() {
    let core = document();
    let page19 = core.build_page_render_tree(18).expect("19쪽").root;
    let table19 = table(&page19, LOAN_LIMIT_TABLE).expect("19쪽 「대출제한사항」 표");
    let row8 = cell(table19, 8, 1).expect("19쪽에 행 8(부채비율 700% 초과) 없음(다음 쪽으로 밀림)");
    assert!(
        text(cell(table19, 8, 0).expect("행 8 제목 칸")).contains("부채비율 700%"),
        "19쪽 행 8 제목 칸 글자"
    );
    // 행 8 의 내용 줄은 모두 그 칸 상자 안에 그려진다(잘리지 않음).
    let lines = text_lines(row8);
    assert!(!lines.is_empty(), "19쪽 행 8 내용 줄");
    for line in &lines {
        assert!(
            bottom(line) <= bottom(&row8.bbox) + TOLERANCE_PX,
            "19쪽 행 8 줄 바닥 {:.2} 이 칸 바닥 {:.2} 아래",
            bottom(line),
            bottom(&row8.bbox)
        );
    }
    // 이 행이 19쪽의 마지막 행이다.
    assert!(
        cell_rows(table19).iter().all(|&row| row <= 8),
        "19쪽에 행 8 뒤 행: {:?}",
        cell_rows(table19)
    );

    let page20 = core.build_page_render_tree(19).expect("20쪽").root;
    let table20 = table(&page20, LOAN_LIMIT_TABLE).expect("20쪽 「대출제한사항」 표");
    let rows20 = cell_rows(table20);
    // 반복 제목행(0) 뒤 첫 행은 행 9 이고, 행 8 은 다시 오지 않는다.
    assert!(!rows20.contains(&8), "20쪽에 행 8 이 다시 옴: {rows20:?}");
    assert_eq!(
        rows20.iter().copied().filter(|&row| row > 0).min(),
        Some(9),
        "20쪽 첫 본문 행"
    );
    assert!(
        text(cell(table20, 9, 0).expect("20쪽 행 9 제목 칸")).contains("매출액 초과 차입금"),
        "20쪽 행 9 제목 칸 글자"
    );
}

#[test]
fn rewind_split_span_centers_opening_fragment() {
    let page24 = document().build_page_render_tree(23).expect("24쪽").root;
    let table24 = table(&page24, DOCUMENT_TABLE).expect("24쪽 제출서류 표");
    let span = cell(table24, 2, 1).expect("24쪽 행 2~3 병합 칸");
    let lines = text_lines(span);
    let first = lines
        .iter()
        .map(|line| line.y)
        .fold(f64::INFINITY, f64::min);
    // 되감김 앞 저장 내용(13564 HU)이 첫 조각 띠 안에서 위·아래 여백이 같다(안 여백 위·아래 283 HU 동일).
    let content = 13564.0 * PX_PER_HU;
    let top_gap = first - span.bbox.y;
    let bottom_gap = bottom(&span.bbox) - (first + content);
    assert!(
        (top_gap - bottom_gap).abs() <= TOLERANCE_PX,
        "24쪽 병합 칸 첫 조각 내용 위 여백 {top_gap:.2} · 아래 여백 {bottom_gap:.2} (가운데 정렬)"
    );
}

#[test]
fn carried_span_row_leaves_closing_row_declared() {
    let page25 = document().build_page_render_tree(24).expect("25쪽").root;
    let table25 = table(&page25, DOCUMENT_TABLE).expect("25쪽 제출서류 표");
    let row10 = cell(table25, 10, 1).expect("25쪽 행 10(❽ 기타)");
    let declared = 4482.0 * PX_PER_HU;
    assert!(
        (row10.bbox.height - declared).abs() <= TOLERANCE_PX,
        "25쪽 행 10 높이 {:.2} (선언 {declared:.2})",
        row10.bbox.height
    );
    // 표 바닥은 행 10 바닥이다 — 병합 칸 부족분이 행 10 뒤에 덧붙지 않는다.
    assert!(
        (bottom(&table25.bbox) - bottom(&row10.bbox)).abs() <= TOLERANCE_PX,
        "25쪽 표 바닥 {:.2} · 행 10 바닥 {:.2}",
        bottom(&table25.bbox),
        bottom(&row10.bbox)
    );
}
