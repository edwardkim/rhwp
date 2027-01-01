//! 관계형·고정형. 문서 #736의 첫 줄 표 뒤 본문 위치와, 나뉜 표의 끝 조각 뒤에 오는 표의 위치를 검사한다.
//! 주석 갱신 2027-01-01T15:31:29+09:00
//! 관계형은 표와 뒤 글·제목과 표의 순서이고, 고정형은 한글 2020 인쇄본의 글·괘선 자리(±2px)와 쪽수다.
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 기준 pdf/docs736/government-organization-law-study-2020.pdf(한글 2020 11.0.0.9172 Print), 전체 7쪽.
//!   Native / fresh WASM: 1쪽 99.68 / 99.71, 6쪽 99.98 / 100.00.
//!   전쪽 최저 Native 99.68, fresh WASM 99.71.
//! 입력은 114쪽 정부조직법제 연구보고서의 3·67~72쪽 문단을 잘라 한글 2020으로 저장한 HWP다.
//! 증거: mydocs/pr/assets/issue_736_table_followers/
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
        .join("samples/docs736/government-organization-law-study.hwp");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 7, "한글 2020 인쇄본의 쪽수");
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

/// 쪽 첫머리 빈 문단의 표가 빈 줄 전진보다 짧으면, 다음 글은 저장된 줄 위치에서 시작한다.
#[test]
fn docs_736_text_after_the_opening_table_keeps_the_stored_advance() {
    let core = open();
    with_line(&core, 1, "요약문", |_, line, _| {
        near("1쪽 `요약문` 위끝", line.bbox.y, 211.6);
    });
}

/// 나뉜 표의 끝 조각 뒤에서 문단 뒤 간격을 두 번 더하지 않아 다음 표가 제자리에 온다.
#[test]
fn docs_736_the_table_after_a_split_tail_keeps_its_place() {
    let core = open();
    with_line(&core, 6, "납입자본금", |_, _, cell| {
        near("6쪽 표 위끝", cell.expect("머리 칸").bbox.y, 821.5);
    });
}
