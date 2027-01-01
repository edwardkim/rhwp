//! 관계형·고정형. 문서 #615의 쪽을 넘는 병합 칸이 두 쪽에서 차지하는 행 높이를 검사한다.
//! 주석 갱신 2027-01-02T05:25:08+09:00
//! 관계형은 칸의 쪽 소속과 표 뒤 문단의 순서이고, 고정형은 한글 2020 인쇄본의 괘선 자리(±2px)와 쪽수다.
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 기준 pdf/docs615/foreign-language-rowspan-tables-2020.pdf(한글 2020 11.0.0.9172 Print), 전체 17쪽.
//!   Native / fresh WASM: 2쪽 100.00 / 99.99, 7쪽 100.00 / 99.99, 11쪽 100.00 / 100.00, 12쪽 100.00 / 100.00, 13쪽 99.73 / 100.00, 14쪽 99.76 / 100.00, 15쪽 100.00 / 99.99, 16쪽 100.00 / 100.00.
//!   전쪽 최저 Native 99.73, fresh WASM 99.97.
//! 입력은 132쪽 고등학교 외국어계열 평가기준에서 병합 칸이 쪽을 넘는 표 일곱 개와 그 앞뒤 문단을 잘라
//! 한글 2020으로 저장한 HWP다.
//! 증거: mydocs/pr/assets/issue_615_rowspan_fragment_rows/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn line_text(node: &RenderNode) -> Option<String> {
    matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| {
        node.children
            .iter()
            .filter_map(|child| match &child.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            })
            .collect()
    })
}

/// 글줄과 그 글줄을 담은 칸.
fn lines<'a>(
    node: &'a RenderNode,
    cell: Option<&'a RenderNode>,
    out: &mut Vec<(String, &'a RenderNode, Option<&'a RenderNode>)>,
) {
    if let Some(text) = line_text(node) {
        out.push((text, node, cell));
    }
    let cell = match node.node_type {
        RenderNodeType::TableCell(_) => Some(node),
        _ => cell,
    };
    node.children
        .iter()
        .for_each(|child| lines(child, cell, out));
}

fn near(name: &str, actual: f64, print: f64) {
    assert!(
        (actual - print).abs() <= 2.0,
        "{name} {actual:.2}, 한글 {print:.2}"
    );
}

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/docs615/foreign-language-rowspan-tables.hwp");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 17, "한글 2020 인쇄본의 쪽수");
    core
}

/// `page` 쪽(1부터)에서 글이 `text`인 마지막 글줄의 (위끝, 담은 칸의 위끝과 아래끝)을 구한다.
fn last(core: &DocumentCore, page: u32, text: &str) -> (f64, Option<(f64, f64)>) {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let mut found = Vec::new();
    lines(&tree.root, None, &mut found);
    let (_, line, cell) = found
        .iter()
        .rfind(|(line, ..)| line.trim() == text)
        .unwrap_or_else(|| panic!("{page}쪽에 {text:?} 줄이 없다"));
    let cell = cell.map(|cell| (cell.bbox.y, cell.bbox.y + cell.bbox.height));
    (line.bbox.y, cell)
}

fn row(core: &DocumentCore, page: u32, text: &str, print: (f64, f64)) {
    let (top, bottom) = last(core, page, text).1.expect("표 안의 칸");
    near(&format!("{page}쪽 마지막 {text:?} 행 위끝"), top, print.0);
    near(
        &format!("{page}쪽 마지막 {text:?} 행 아래끝"),
        bottom,
        print.1,
    );
}

/// 표의 선언 높이가 행의 아래끝을 조금 지나면 첫 조각의 마지막 행이 그 자리까지 커진다.
#[test]
fn docs_615_the_first_fragment_closes_at_the_declared_table_height() {
    let core = open();
    row(&core, 11, "상", (807.6, 876.8));
    row(&core, 15, "상", (818.1, 876.8));
    row(&core, 16, "상", (816.5, 876.8));
}

/// 앞 쪽 마지막 행이 먼저 쓴 높이는 걸침 칸이 끝나는 행에 다시 더하지 않는다.
#[test]
fn docs_615_the_closing_row_gives_back_what_the_first_fragment_used() {
    let core = open();
    row(&core, 12, "하", (589.2, 628.2));
}

/// 걸침 칸의 저장 높이가 행의 합보다 커서 끝 행에 얹은 몫은 앞 쪽 마지막 행이 먼저 쓴 만큼 준다.
#[test]
fn docs_615_the_span_surplus_used_by_the_closing_row_is_not_repeated() {
    let core = open();
    row(&core, 13, "중", (822.4, 876.8));
    let tree = core.build_page_render_tree(13).expect("render tree");
    let mut found = Vec::new();
    lines(&tree.root, None, &mut found);
    let cells: Vec<_> = found
        .iter()
        .filter(|(text, ..)| ["상", "중", "하"].contains(&text.trim()))
        .map(|(_, _, cell)| cell.expect("표 안의 칸").bbox)
        .collect();
    let print = [176.3, 233.3, 303.5, 358.0, 397.0, 451.5, 490.4, 529.2];
    assert_eq!(cells.len(), print.len() - 1, "14쪽 등급 행의 수");
    for (cell, edges) in cells.iter().zip(print.windows(2)) {
        near("14쪽 행 위끝", cell.y, edges[0]);
        near("14쪽 행 아래끝", cell.y + cell.height, edges[1]);
    }
}

/// 걸침 칸이 넘긴 몫은 다음 쪽의 종료 행이 갖고, 뒤 문단은 그 아래에서 시작한다.
#[test]
fn docs_615_the_paragraph_after_the_table_follows_the_carried_row() {
    let core = open();
    row(&core, 2, "하", (215.7, 258.8));
    let (line, cell) = last(&core, 2, "- 프랑스어 회화Ⅱ");
    assert!(cell.is_none());
    near("2쪽 표 뒤 문단의 위끝", line, 286.4);
}

/// 다음 행이 첫 줄 하나만 앞 쪽에 남기고 나뉘면 남은 띠는 그 행의 첫 조각이다.
#[test]
fn docs_615_a_split_row_keeps_its_first_line_on_the_previous_page() {
    let core = open();
    row(&core, 7, "상", (787.6, 845.8));
    row(&core, 7, "중", (845.8, 876.8));
}
