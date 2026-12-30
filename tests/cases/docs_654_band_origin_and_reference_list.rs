//! 관계형. 문서 #654에서 종이 기준 띠 아래 첫 문단과 참고문헌 목록의 저장 간격, 네모 막대·붙임표의 글자 폭, 칸 안 글자처럼 취급 표의 왼쪽 끝을 검사한다. 간격은 원본의 저장 줄에서 계산하고, 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T04:20:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #654 evidence-based-policy-evaluation.hwp: 전체 209쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 2쪽 100.00 / 100.00, 4쪽 100.00 / 100.00, 36쪽 99.99 / 100.00, 47쪽 99.96 / 99.95, 113쪽 99.70 / 99.70.
//!   전쪽 최저: Native 98.83(12쪽), fresh WASM 98.27(12쪽).
//! 증거: mydocs/pr/assets/issue_727_page_number/study/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const STUDY: &str = "samples/docs654/evidence-based-policy-evaluation.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(STUDY);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 209);
    core
}

fn visit<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        visit(child, out);
    }
}

fn with_page<T>(core: &DocumentCore, number: u32, read: impl Fn(&[&RenderNode]) -> T) -> T {
    let tree = core
        .build_page_render_tree(number - 1)
        .expect("render tree");
    let mut nodes = Vec::new();
    visit(&tree.root, &mut nodes);
    read(&nodes)
}

/// 표를 뺀 본문에서 문단마다 첫 줄의 상자를 모은다.
fn first_lines(node: &RenderNode, out: &mut Vec<(usize, BoundingBox)>) {
    match &node.node_type {
        RenderNodeType::Table(_) => return,
        RenderNodeType::TextLine(line) if line.line_index == Some(0) => {
            if let Some(owner) = line.para_index {
                out.push((owner, node.bbox));
            }
        }
        _ => {}
    }
    for child in &node.children {
        first_lines(child, out);
    }
}

fn runs(nodes: &[&RenderNode]) -> Vec<(String, BoundingBox)> {
    nodes
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) => Some((run.text.clone(), node.bbox)),
            _ => None,
        })
        .collect()
}

/// 앞 간격이 종이 기준 띠를 덮는 제목은 띠 높이를 다시 더하지 않고 저장된 첫 줄 자리에 선다.
#[test]
fn docs_654_title_spacing_already_clears_the_paper_band() {
    let core = open();
    let stored = core.document().sections[0].paragraphs[12].line_segs[0].vertical_pos;
    assert_eq!(stored, 13000);
    with_page(&core, 2, |nodes| {
        let column = nodes
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Column(_)))
            .expect("column");
        let mut lines = Vec::new();
        first_lines(column, &mut lines);
        let title = lines.iter().find(|line| line.0 == 12).expect("title").1;
        let drop = title.y - column.bbox.y;
        assert!((drop - f64::from(stored) * HU).abs() < 0.5, "{drop}");
        // 제목 문단의 띠 표는 제목보다 위에 있다.
        let band = nodes
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
            .expect("band");
        assert!(band.bbox.y + band.bbox.height <= title.y);
    });
}

/// 띠 아래에서 시작한 참고문헌 목록은 문단 사이의 저장 간격을 끝까지 지킨다.
#[test]
fn docs_654_reference_list_keeps_the_stored_paragraph_pitch() {
    let core = open();
    for (page, section, first, last) in [(47, 1, 70, 77), (208, 3, 1752, 1763)] {
        let paragraphs = &core.document().sections[section].paragraphs;
        let stored = |index: usize| paragraphs[index].line_segs[0].vertical_pos;
        let tree = core.build_page_render_tree(page - 1).expect("render tree");
        let mut lines = Vec::new();
        first_lines(&tree.root, &mut lines);
        let y = |index: usize| {
            let own: Vec<_> = lines.iter().filter(|line| line.0 == index).collect();
            assert_eq!(own.len(), 1, "{page}: {index}");
            own[0].1.y
        };
        for index in first + 1..=last {
            let gap = y(index) - y(first);
            let expected = f64::from(stored(index) - stored(first)) * HU;
            assert!(
                (gap - expected).abs() < 0.5,
                "{page}: {index} {gap} {expected}"
            );
        }
    }
}

/// 원 글꼴에 없는 네모 막대는 전각, 원본 영문 글꼴이 정한 붙임표는 반각보다 좁다.
#[test]
fn docs_654_block_bar_and_hyphen_use_their_own_widths() {
    let core = open();
    with_page(&core, 4, |nodes| {
        let runs = runs(nodes);
        let at = runs.iter().position(|run| run.0 == "▌").expect("bar");
        let (bar, space) = (&runs[at].1, &runs[at + 1]);
        assert_eq!(space.0, " ");
        assert!(
            (bar.width - 2.0 * space.1.width).abs() < 0.5,
            "{} {}",
            bar.width,
            space.1.width
        );
    });
    with_page(&core, 36, |nodes| {
        let runs = runs(nodes);
        let at = runs
            .iter()
            .position(|run| run.0 == "설계 의뢰")
            .expect("label");
        let (label, hyphen) = (&runs[at].1, &runs[at + 1]);
        assert_eq!(hyphen.0, "-");
        // 한글 네 자와 반각 빈칸 하나가 든 앞 글의 아홉 반각 가운데 하나보다 좁다.
        assert!(hyphen.1.width < label.width / 9.0, "{}", hyphen.1.width);
    });
}

/// 칸 안의 글자처럼 취급 표는 같은 칸 글줄과 같은 문단 왼쪽 여백에서 시작한다.
#[test]
fn docs_654_nested_inline_table_starts_at_the_paragraph_margin() {
    let core = open();
    with_page(&core, 113, |nodes| {
        let outer = nodes
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(563))
            })
            .expect("outer table");
        let cell = &outer.children[0];
        let nested = cell
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
            .expect("nested table");
        let line = cell
            .children
            .iter()
            .rfind(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
            .expect("last line");
        assert!(
            (nested.bbox.x - line.bbox.x).abs() < 0.5,
            "{} {}",
            nested.bbox.x,
            line.bbox.x
        );
    });
}
