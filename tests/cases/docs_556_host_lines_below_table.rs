//! 관계형·고정형. 문서 #556의 쪽을 넘긴 통째 표 앞뒤 글의 소속과, 표가 든 각주의 쪽 나눔을 검사한다.
//! 주석 갱신 2027-01-01T20:47:00+09:00
//! 관계형은 표·글줄·각주 조각의 쪽 소속과 순서이고, 고정형은 한글 2020 인쇄본의 괘선 자리(±2px)와 쪽수다.
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 기준 pdf/docs556/disabled-livelihood-eligibility-2020.pdf(한글 2020 11.0.0.9172 Print), 전체 4쪽.
//!   Native / fresh WASM: 1쪽 99.99 / 99.99, 2쪽 99.99 / 100.00, 3쪽 99.94 / 99.94.
//!   전쪽 최저 Native 99.94, fresh WASM 99.94.
//! 입력은 163쪽 장애인 기초생활보장 연구보고서의 116~118쪽 문단을 잘라 한글 2020으로 저장한 HWP다.
//! 증거: mydocs/pr/assets/issue_556_host_lines_below_table/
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

/// 글줄과 그 글줄을 직접 담은 칸.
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

fn bottom(node: &RenderNode) -> f64 {
    node.bbox.y + node.bbox.height
}

fn near(name: &str, actual: f64, print: f64) {
    assert!(
        (actual - print).abs() <= 2.0,
        "{name} {actual:.2}, 한글 {print:.2}"
    );
}

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/docs556/disabled-livelihood-eligibility.hwp");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 4, "한글 2020 인쇄본의 쪽수");
    core
}

/// `page` 쪽(1부터)에서 `needle`이 든 글줄의 (글, 줄, 칸)을 `check`에 넘긴다.
fn with_line(
    core: &DocumentCore,
    page: u32,
    needle: &str,
    check: impl FnOnce(&str, &RenderNode, Option<&RenderNode>),
) {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let mut found = Vec::new();
    lines(&tree.root, None, &mut found);
    let (text, line, cell) = found
        .iter()
        .find(|(text, ..)| text.contains(needle))
        .unwrap_or_else(|| panic!("{page}쪽에 {needle:?} 줄이 없다"));
    check(text, line, *cell);
}

fn page_text(core: &DocumentCore, page: u32) -> String {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let mut found = Vec::new();
    lines(&tree.root, None, &mut found);
    found.iter().map(|(text, ..)| text.as_str()).collect()
}

/// 나누지 않는 표가 다음 쪽으로 가면 문단의 앞 줄은 앞 쪽에 남고, 되감긴 줄은 표 아래에서 이어진다.
#[test]
fn docs_556_host_lines_fill_the_page_before_a_whole_table() {
    let core = open();
    let first = page_text(&core, 1);
    assert!(!first.contains("제출(증빙)서류"), "1쪽에 표가 있다");
    with_line(&core, 1, "은 이의를 제기하는", |_, line, _| {
        near("1쪽 마지막 글줄 위끝", line.bbox.y, 920.7);
    });
    let mut table_top = 0.0;
    with_line(&core, 2, "대상자", |_, _, cell| {
        table_top = cell.expect("머리 칸").bbox.y;
        near("2쪽 표 위끝", table_top, 209.9);
    });
    with_line(&core, 2, "이 참여 여부를", |_, line, _| {
        assert!(line.bbox.y > table_top);
        near("2쪽 표 아래 첫 글줄 위끝", line.bbox.y, 746.6);
    });
}

/// 각주의 둘째 문단이 저장 줄 0에서 다시 시작하면 첫 문단만 표시가 있는 쪽에 남는다.
#[test]
fn docs_556_a_note_restarting_after_its_first_line_continues_on_the_next_page() {
    let core = open();
    let (second, third) = (page_text(&core, 2), page_text(&core, 3));
    assert!(
        second.contains("가구별 최저생계비("),
        "2쪽에 각주 첫 줄이 없다"
    );
    assert!(
        !third.contains("가구별 최저생계비("),
        "각주 첫 줄이 3쪽에도 있다"
    );
    assert!(!second.contains("가구규모"), "각주의 표가 2쪽에 있다");
    with_line(&core, 3, "가구규모", |_, _, cell| {
        near("3쪽 각주 표 위끝", cell.expect("머리 칸").bbox.y, 839.9);
    });
    with_line(&core, 3, "인이상 가구", |_, line, cell| {
        assert!(cell.is_none());
        near("3쪽 각주 마지막 줄 위끝", line.bbox.y, 923.5);
    });
}
