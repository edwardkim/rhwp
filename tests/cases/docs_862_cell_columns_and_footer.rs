//! 관계형. 문서 #862의 표 칸 안 2단 글과 꼬리말의 굵은 선·쪽 번호 자리를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-29T07:41:27+09:00 (새 파일).
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! refugee-adjustment-program-manual.hwp: 전체 134쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 35쪽 100.00 / 100.00, 58쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.79(8쪽), fresh WASM 99.79(8쪽).
//! 증거: mydocs/pr/assets/issue_862_cell_columns/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const MANUAL: &str = "samples/docs862/refugee-adjustment-program-manual.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(MANUAL);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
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

/// 화면에 찍히는 글(필드는 표시값).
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
    .into_iter()
    .filter(|(_, text)| !text.trim().is_empty())
    .collect()
}

fn right(bbox: &BoundingBox) -> f64 {
    bbox.x + bbox.width
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

/// 칸 안에서 1단 → 2단으로 바뀌는 글은 둘째 단이 첫 단과 같은 높이에서 다시 시작한다.
#[test]
fn docs_862_cell_text_flows_in_two_columns() {
    let core = open();
    assert_eq!(core.page_count(), 134);
    let tree = page(&core, 96);
    let (table, lines) = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::Table(_)) && shown(node).contains("[WS 8-2]"))
            .then(|| (node.bbox, lines(node)))
    })
    .into_iter()
    .last()
    .expect("노래가사 표");
    let at = |needle: &str| {
        let found: Vec<_> = lines
            .iter()
            .filter(|(_, text)| text.contains(needle))
            .map(|(bbox, _)| *bbox)
            .collect();
        assert_eq!(found.len(), 1, "{needle}: {lines:?}");
        found[0]
    };
    let title = at("[WS 8-2]");
    // (첫 단 줄, 같은 높이의 둘째 단 줄)
    for (left, second) in [
        ("못 믿을 사람", "기다리다 지쳤어요"),
        ("철없는 사람", "너무너무 추워요"),
        ("괜찮은 사람", "당신은 날 울리는 땡벌!"),
        ("이제 지쳤어요", "너무너무 사랑해"),
    ] {
        let Some((second, _)) = lines.iter().find(|(_, text)| text.contains(second)) else {
            panic!("둘째 단 줄 {second}: {lines:?}");
        };
        let left = at(left);
        assert!(left.y > bottom(&title), "{left:?} {title:?}");
        assert!((left.y - second.y).abs() < 0.5, "{left:?} {second:?}");
        assert!(second.x >= right(&left), "{left:?} {second:?}");
        assert!(second.x > table.x + table.width / 2.0, "{second:?}");
    }
    for (line, text) in &lines {
        assert!(
            line.y >= table.y && bottom(line) <= bottom(&table),
            "{text}: {line:?} {table:?}"
        );
    }
}

/// 꼬리말의 굵은 선은 문단 원점 위로 올라가지 않고 글줄 바로 위에 놓인다.
#[test]
fn docs_862_footer_rule_sits_right_above_its_text() {
    let core = open();
    for number in [5, 33, 107] {
        let tree = page(&core, number);
        let footer = pick(&tree.root, |node| {
            matches!(node.node_type, RenderNodeType::Footer).then_some(node)
        })[0];
        let rule = pick(footer, |node| {
            matches!(node.node_type, RenderNodeType::Rectangle(_)).then_some(node.bbox)
        })[0];
        let (text, _) = lines(footer)
            .into_iter()
            .find(|(_, text)| text.contains("통일부"))
            .expect("꼬리말 글");
        let gap = text.y - bottom(&rule);
        assert!(gap.abs() < rule.height, "{number}쪽: {rule:?} {text:?}");
    }
}

/// 오른쪽 탭 뒤 쪽 번호는 자릿수와 관계없이 단의 오른쪽 끝에 맞고,
/// 자동 쪽 번호와 같은 자리에 겹친다.
#[test]
fn docs_862_footer_page_numbers_end_at_the_right_edge() {
    let core = open();
    for (number, shown_number) in [(5, "2"), (33, "30"), (107, "104")] {
        let tree = page(&core, number);
        let footer = pick(&tree.root, |node| {
            matches!(node.node_type, RenderNodeType::Footer).then_some(node)
        })[0];
        let numbers = pick(footer, |node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run.display_text.as_deref().unwrap_or(&run.text) == shown_number =>
            {
                Some((node.bbox, node.bbox.y + run.baseline))
            }
            _ => None,
        });
        assert_eq!(numbers.len(), 2, "{number}쪽: {numbers:?}");
        let edge = right(&footer.bbox);
        for (bbox, _) in &numbers {
            assert!((right(bbox) - edge).abs() < 0.5, "{number}쪽: {bbox:?}");
        }
        assert!(
            (numbers[0].1 - numbers[1].1).abs() < 1.0,
            "{number}쪽 기준선: {numbers:?}"
        );
    }
}

/// 저장 줄 끝과 위아래 안 여백의 합이 표 높이인 한 칸 표는 그 여백만큼 글과 테두리가 떨어진다.
#[test]
fn docs_862_inline_box_keeps_its_vertical_padding() {
    let core = open();
    // 안 여백 141 HWPUNIT = 1.88px
    let padding = 141.0 / 75.0;
    for number in [35, 58] {
        let tree = page(&core, number);
        let boxes = pick(&tree.root, |node| {
            (matches!(node.node_type, RenderNodeType::Table(_)) && shown(node).contains("지시문"))
                .then(|| (node.bbox, lines(node)))
        });
        assert!(!boxes.is_empty(), "{number}쪽");
        for (table, lines) in boxes {
            let first = lines.first().expect("첫 줄").0;
            let last = lines.last().expect("끝 줄").0;
            assert!(
                first.y - table.y > padding - 0.1,
                "{number}쪽: {table:?} {first:?}"
            );
            assert!(
                bottom(&table) - bottom(&last) > padding - 0.1,
                "{number}쪽: {table:?} {last:?}"
            );
        }
    }
}
