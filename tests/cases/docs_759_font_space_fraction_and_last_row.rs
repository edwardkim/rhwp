//! 관계형. 문서 #759의 글꼴 빈칸 폭, 옛 분수식의 저장 선언 폭, 표 뒤 문단의 저장 줄이 증언하는 마지막 조각 첫 행을 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-30T14:13:31+09:00 (새 파일).
//! 측정 2026-12-30, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #759 gstp-concession-effect-report.hwp: 전체 81쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 12쪽 99.80 / 99.75, 13쪽 99.74 / 99.73, 15쪽 98.63 / 98.66, 16쪽 99.19 / 99.14, 35쪽 99.61 / 99.49, 66쪽 99.96 / 99.97, 75쪽 97.86 / 97.89.
//!   전쪽 최저: Native 97.86(75쪽), fresh WASM 97.89(75쪽).
//! 증거: mydocs/pr/assets/issue_759_font_space/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{PageRenderTree, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs759/gstp-concession-effect-report.hwp";

/// 96 DPI 에서 HWPUNIT 을 px 로 바꾼다.
fn px(hu: i32) -> f64 {
    f64::from(hu) / 75.0
}

fn open(sample: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages, "{sample}");
    core
}

fn page(core: &DocumentCore, number: u32) -> PageRenderTree {
    core.build_page_render_tree(number - 1)
        .expect("render tree")
}

/// `keep` 이 고른 노드를 그리는 순서로 모은다.
fn pick<'a, T>(root: &'a RenderNode, keep: impl Fn(&'a RenderNode) -> Option<T>) -> Vec<T> {
    let (mut found, mut stack) = (Vec::new(), vec![root]);
    while let Some(node) = stack.pop() {
        found.extend(keep(node));
        stack.extend(node.children.iter().rev());
    }
    found
}

fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

/// `text` 를 담은 가장 안쪽 표.
fn table_with<'a>(root: &'a RenderNode, text: &str) -> &'a RenderNode {
    pick(root, |node| {
        (matches!(node.node_type, RenderNodeType::Table(_)) && shown(node).contains(text))
            .then_some(node)
    })
    .into_iter()
    .last()
    .unwrap_or_else(|| panic!("{text} 표"))
}

/// 글꼴에 맞춘 빈칸을 켠 원본 한양신명조 글자의 공백은 글자 크기의 0.36배다.
#[test]
fn docs_759_font_spaces_in_a_2005_save_are_narrow() {
    let core = open(REPORT, 81);
    let tree = page(&core, 13);
    let (size, width) = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.text.trim_end() == "개 산업으로 분류함." => {
            Some((run.style.font_size, node.bbox.width))
        }
        _ => None,
    })[0];
    // 음절 8자와 공백 2자를 뺀 폭은 마침표 하나다.
    let period = width - size * (8.0 + 2.0 * 0.36);
    assert!((0.0..size * 0.3).contains(&period), "{size} {width}");
}

/// 옛 분수식의 표시는 줄이 차지하는 저장 선언 폭을 채운다. 2020 과 2024 인쇄본의 폭이 같다.
#[test]
fn docs_759_legacy_fractions_fill_their_declared_width() {
    let mut core = open(REPORT, 81);
    for hangul2024 in [false, true] {
        core.set_hangul2024_compat(hangul2024);
        let widths = equation_widths(&page(&core, 35));
        assert_eq!(widths.len(), 5);
        for ((drawn, frame), declared) in widths
            .into_iter()
            .zip([31_635, 24_399, 25_947, 23_397, 25_797])
        {
            assert!((frame - px(declared)).abs() < 0.5, "{frame} {declared}");
            assert!((drawn - frame).abs() < 0.5, "{drawn} {frame}");
        }
    }
}

/// 늘인 괄호가 분수를 감싼 수식은 선언 폭이 좁아도 자연 폭으로 그린다.
/// 2020 과 2024 인쇄본 6쪽에서 이 수식의 12pt 한글은 한 글자에 12pt 씩 전진한다.
#[test]
fn docs_759_fractions_in_stretched_parentheses_keep_their_natural_width() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwp3-sample16-hwp5-2024.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).expect("read")).expect("open");
    for hangul2024 in [false, true] {
        core.set_hangul2024_compat(hangul2024);
        let widths = equation_widths(&page(&core, 6));
        assert_eq!(widths.len(), 2);
        for (natural, frame) in widths {
            assert!(natural > frame * 1.1, "{natural} {frame}");
        }
    }
}

/// 쪽의 수식마다 (그린 폭, 줄이 차지하는 폭).
fn equation_widths(tree: &PageRenderTree) -> Vec<(f64, f64)> {
    pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::Equation(equation) => Some((equation.layout_box.width, node.bbox.width)),
        _ => None,
    })
}

/// 이어받은 표의 끝 행이 닫는 선에 닿으면, 표 뒤 문단의 저장 줄이 적은 자리만큼 그 행부터 다음 쪽에 둔다.
#[test]
fn docs_759_last_fragment_starts_with_the_row_the_next_paragraph_records() {
    let core = open(REPORT, 81);
    let (before, last) = (page(&core, 65), page(&core, 66));
    let table = table_with(&last.root, "390320");
    assert!(shown(table).starts_with("390319"), "{}", shown(table));
    assert!(!shown(&before.root).contains("390319"));
}
