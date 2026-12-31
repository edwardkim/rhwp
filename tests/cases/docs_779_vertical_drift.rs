//! 관계형. 문서 #779·#634의 어울림 표 이어받기 여백, 걸침 칸이 있는 나뉜 행의 끝, 쪽을 옮긴 표 뒤 흐름, 표 밑줄, 나뉜 칸의 첫 조각을 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T15:09:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #779 women-development-oda-plan.hwp: 전체 71쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 15쪽 100.00 / 99.09, 21쪽 100.00 / 100.00, 23쪽 100.00 / 100.00, 38쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.52(66쪽), fresh WASM 99.09(15쪽).
//! #634 mine-cleanup-final-report.hwp: 전체 144쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 44쪽 99.99 / 99.99.
//!   전쪽 최저: Native 99.73(122쪽), fresh WASM 99.75(122쪽).
//! 증거: mydocs/pr/assets/issue_779_vertical_drift/{women,mine}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const WOMEN: &str = "samples/docs779/women-development-oda-plan.hwp";
const MINE: &str = "samples/docs779/mine-cleanup-final-report.hwp";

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

fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, shown(node)))
    })
}

fn line_at(lines: &[(BoundingBox, String)], start: &str) -> BoundingBox {
    let found: Vec<_> = lines
        .iter()
        .filter(|(_, text)| text.trim_start().starts_with(start))
        .collect();
    assert_eq!(found.len(), 1, "{start}: {found:?}");
    found[0].0
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

/// 본문 단에 바로 놓인 `para` 문단의 표.
fn table_of(root: &RenderNode, para: usize) -> &RenderNode {
    let found = pick(root, |node| match &node.node_type {
        RenderNodeType::Table(table) if table.para_index == Some(para) => Some(node),
        _ => None,
    });
    assert!(!found.is_empty(), "{para}");
    found[0]
}

/// 글꼴에 없는 U+F020 은 빈칸이 아니라 한 글자 폭으로 전진한다.
#[test]
fn docs_779_private_space_advances_a_full_em() {
    let core = open(WOMEN, 71);
    let tree = page(&core, 15);
    let marks = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.text == "\u{f09f}\u{f020}" => {
            Some((run.style.font_size, node.bbox.width))
        }
        _ => None,
    });
    assert_eq!(marks.len(), 3, "{marks:?}");
    for (size, width) in marks {
        // 앞의 글머리표도 전진하므로 한 글자보다 넓다.
        assert!(width > size * 1.2 && width < size * 2.0, "{size} {width}");
    }
}

/// 제목 줄이 있는 어울림 표는 이어받은 쪽에서도 위 바깥 여백을 연다.
#[test]
fn docs_779_continued_square_table_keeps_its_top_margin() {
    let core = open(WOMEN, 71);
    let tree = page(&core, 21);
    let area = body(&tree.root);
    let table = table_of(&tree.root, 189);
    assert!(
        (table.bbox.y - area.y - px(140)).abs() < 0.5,
        "{:?}",
        table.bbox
    );
    let source = line_at(&lines(&tree.root), "출처: OECD DAC 홈페이지");
    assert!(source.y >= bottom(&table.bbox), "{source:?}");
}

/// 걸침 칸의 선언 높이를 앞 행이 다 썼으면 나뉜 행은 마지막 줄에서 닫힌다.
#[test]
fn docs_779_exhausted_span_closes_the_split_row_at_its_text() {
    let core = open(WOMEN, 71);
    let tree = page(&core, 33);
    let area = body(&tree.root);
    let table = table_of(&tree.root, 283);
    let last = lines(table)
        .iter()
        .map(|(line, _)| bottom(line))
        .fold(0.0, f64::max);
    let end = bottom(&table.bbox);
    assert!(end - last >= px(141) - 0.5, "{end} {last}");
    // 줄 간격 한 번보다 좁은 틈만 남고 본문 끝까지 늘어나지 않는다.
    assert!(
        end - last < 5.0 && end < bottom(&area) - 5.0,
        "{end} {last} {area:?}"
    );
}

/// 새 쪽으로 통째로 옮긴 어울림 표 뒤의 문단은 저장된 자리에서 이어진다.
#[test]
fn docs_779_relocated_square_table_hands_over_the_stored_line() {
    let core = open(WOMEN, 71);
    let tree = page(&core, 38);
    let area = body(&tree.root);
    let table = table_of(&tree.root, 314);
    assert!(
        (table.bbox.y - area.y - px(140)).abs() < 0.5,
        "{:?}",
        table.bbox
    );
    let text = lines(&tree.root);
    let source = text
        .iter()
        .find(|(_, line)| line.starts_with("출처: OECD CRS"))
        .expect("출처")
        .0;
    assert!((source.y - area.y - px(14_700)).abs() < 0.5, "{source:?}");
    // 옮긴 표가 남긴 줄 간격을 다음 표가 다시 열지 않는다.
    let next = table_of(&tree.root, 320);
    let top = area.y + px(31_660 + 508 + 140);
    assert!((next.bbox.y - top).abs() < 0.5, "{:?} {top}", next.bbox);
}

/// 표만 담은 줄의 글자 모양이 밑줄이면 표 폭만큼 표 아래에 밑줄을 긋는다.
#[test]
fn docs_634_table_only_line_draws_its_underline() {
    let core = open(MINE, 144);
    let tree = page(&core, 39);
    let table = table_of(&tree.root, 421);
    let below = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::Line(_))
            && node.bbox.width > table.bbox.width * 0.9
            && node.bbox.y > bottom(&table.bbox) - 1.0)
            .then_some(node.bbox)
    });
    assert_eq!(below.len(), 1, "{below:?}");
    assert!((below[0].width - table.bbox.width).abs() < 0.5, "{below:?}");
    assert!(below[0].y < bottom(&table.bbox) + 3.0, "{below:?}");
}

/// 한 칸 표가 쪽 끝에서 나뉘면 빈 첫 줄만 남기고 본문은 다음 쪽 처음에서 시작한다.
#[test]
fn docs_634_split_cell_opens_the_next_page_with_its_text() {
    let core = open(MINE, 144);
    let (before, after) = (page(&core, 43), page(&core, 44));
    let first = table_of(&before.root, 458);
    assert_eq!(shown(first).trim(), "");
    assert!(bottom(&first.bbox) <= bottom(&body(&before.root)) + 0.5);
    let title = "제4조(등록사항의 변경신고)";
    assert!(!shown(&before.root).contains(title));
    let rest = table_of(&after.root, 458);
    let line = line_at(&lines(rest), title);
    assert!(
        line.y - rest.bbox.y < line.height,
        "{line:?} {:?}",
        rest.bbox
    );
}
