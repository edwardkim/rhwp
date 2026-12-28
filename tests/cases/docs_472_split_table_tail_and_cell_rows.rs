//! 관계형. 문서 #472·#137·#455의 나뉜 어울림 표 뒤 자리차지 표, 첫 문단부터 두 단인 칸, 개행 뒤 표 줄의 자리를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-29T15:00:27+09:00 (새 파일).
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #472 outdoor-advertising-penalty-table.hwp: 전체 6쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 5쪽 100.00 / 100.00, 6쪽 100.00 / 100.00.
//!   전쪽 최저: Native 100.00(1쪽), fresh WASM 100.00(1쪽).
//! #137 veterans-benefit-rule-amendment.hwpx: 전체 9쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 6쪽 99.98 / 99.98.
//!   전쪽 최저: Native 99.21(2쪽), fresh WASM 99.23(2쪽).
//! #455 food-waste-report-form.hwp: 전체 2쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 2쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.99(1쪽), fresh WASM 99.99(1쪽).
//! 증거: mydocs/pr/assets/{issue_472_split_table_tail,issue_137_cell_columns,issue_455_table_after_line_break}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const PENALTY: &str = "samples/docs472/outdoor-advertising-penalty-table.hwp";
const BENEFIT: &str = "samples/docs472/veterans-benefit-rule-amendment.hwpx";
const WASTE: &str = "samples/docs472/food-waste-report-form.hwp";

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

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

/// 어울림 표의 끝 조각 바로 아래에 자리차지 표가 붙고, 그 표의 마지막 줄까지 같은 쪽에 남는다.
#[test]
fn docs_472_note_table_follows_the_split_table_tail() {
    let core = open(PENALTY, 6);
    let tree = page(&core, 5);
    let tail = table_with(&tree.root, "그 밖의 유형의 광고물").bbox;
    let note = table_with(&tree.root, "이행강제금 부과금액의 계산방법");
    let gap = note.bbox.y - bottom(&tail);
    // 두 표의 바깥 여백만 있고 앵커 오프셋(17.3px)을 다시 더하지 않는다.
    assert!((0.0..8.0).contains(&gap), "{gap}: {tail:?} {:?}", note.bbox);
    let note_lines = lines(note);
    let last = line_at(&note_lines, "적용한다.");
    assert!(
        bottom(&last) <= bottom(&note.bbox),
        "{last:?} {:?}",
        note.bbox
    );
    let next = page(&core, 6);
    assert!(!shown(&next.root).contains("이행강제금 부과금액의 계산방법"));
    let first = lines(&next.root)
        .into_iter()
        .find(|(_, text)| !text.trim().is_empty())
        .expect("6쪽 첫 줄");
    assert!(!first.1.trim_start().starts_with("적용한다."), "{first:?}");
}

/// 첫 문단에서 두 단으로 시작하는 칸은 둘째 단이 첫 단과 같은 높이에서 시작하고 칸 안에 든다.
#[test]
fn docs_137_cell_starting_with_two_columns_fills_both() {
    let core = open(BENEFIT, 9);
    let tree = page(&core, 6);
    let cell = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::TableCell(_))
            && shown(node).contains("1. 주민등록표 등본")
            && shown(node).contains("31. 입금계좌"))
        .then_some(node)
    })
    .into_iter()
    .last()
    .expect("구비 서류 칸");
    let rows = lines(cell);
    assert_eq!(rows.len(), 31, "{rows:?}");
    let (left, right) = rows.split_at(16);
    for ((a, _), (b, text)) in left.iter().zip(right) {
        assert!((a.y - b.y).abs() < 0.5, "{text}: {a:?} {b:?}");
        assert!(b.x >= a.x + a.width, "{text}: {a:?} {b:?}");
    }
    for (index, (line, text)) in rows.iter().enumerate() {
        assert!(text.starts_with(&format!("{}. ", index + 1)), "{text}");
        assert!(
            line.y >= cell.bbox.y
                && bottom(line) <= bottom(&cell.bbox)
                && line.x + line.width <= cell.bbox.x + cell.bbox.width,
            "{text}: {line:?} {:?}",
            cell.bbox
        );
    }
}

/// 개행으로 끝난 글줄과 그 아래 표 사이에 빈 줄을 만들지 않고, 표는 글줄 옆이 아니라 다음 줄에서 시작한다.
#[test]
fn docs_455_table_row_after_a_line_break_is_not_duplicated() {
    let core = open(WASTE, 2);
    let tree = page(&core, 2);
    let all = lines(&tree.root);
    let before = line_at(&all, "2. 음식물류");
    let example = line_at(&all, "예시)");
    let after = line_at(&all, "3. 자가처리");
    let last = line_at(&all, "를 첨부하여");
    let table = table_with(&tree.root, "집단급식소").bbox;
    let step = last.y - line_at(&all, "8. 위탁재활용계획").y;
    assert!(
        (example.y - before.y - step).abs() < 0.5,
        "{before:?} {example:?}"
    );
    assert!(
        (table.y - example.y - step).abs() < 2.5,
        "{example:?} {table:?}"
    );
    // 표는 `예시)` 글자 뒤가 아니라 그 줄의 들여쓴 시작 자리에서 시작한다.
    let shown_end = pick(&tree.root, |node| {
        matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.trim() == "예시)")
            .then_some(node.bbox.x + node.bbox.width)
    })[0];
    assert!(table.x + 10.0 < shown_end, "{shown_end} {table:?}");
    assert!(after.y > bottom(&table), "{table:?} {after:?}");
    let cell = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::TableCell(_))
            && shown(node).contains("3. 자가처리"))
        .then_some(node.bbox)
    })
    .into_iter()
    .last()
    .expect("작성 방법 칸");
    assert!(bottom(&last) <= bottom(&cell), "{last:?} {cell:?}");
}
