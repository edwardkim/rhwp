//! 관계형·고정형. 문서 #538의 꼬리말 띠 표와 쪽번호 줄, 쪽을 연 제목 뒤 표의 원점을 검사한다. 전체 쪽수는 한글 2020 인쇄본의 고정형이고, 좌표는 원본이 저장한 줄 자리와 여백에서 계산한다.
//! 주석 갱신 2027-01-01T04:06:22+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #538 training-institute-relocation-summary.hwp: 전체 33쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 8쪽 99.99 / 99.99, 9쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.43(1쪽), fresh WASM 99.43(1쪽).
//! 증거: mydocs/pr/assets/issue_1193_split_row_close_line/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const INSTITUTE: &str = "samples/docs538/training-institute-relocation-summary.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn page(name: &str, pages: u32, number: u32) -> RenderNode {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core.build_page_render_tree(number - 1)
        .expect("render tree")
        .root
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// 조건에 맞는 노드를 그려지는 순서대로 모은다.
fn all<'a>(root: &'a RenderNode, pick: impl Fn(&RenderNodeType) -> bool) -> Vec<&'a RenderNode> {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if pick(&node.node_type) {
            found.push(node);
        }
    });
    found
}

fn only(root: &RenderNode, pick: impl Fn(&RenderNodeType) -> bool) -> BoundingBox {
    let found = all(root, pick);
    assert_eq!(found.len(), 1);
    found[0].bbox
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{what}: {actual} / {expected}"
    );
}

/// 꼬리말의 띠 표는 음수 오프셋으로 목록 위끝에 닿는다. 다음 문단은 표 아래끝이 아니라 저장된 자리
/// (1600HU)에서, 쪽번호 문단은 그 600HU 아래에서 시작한다.
#[test]
fn docs_538_footer_paragraphs_start_at_their_stored_lines() {
    let root = page(INSTITUTE, 33, 9);
    let footers = all(&root, |kind| matches!(kind, RenderNodeType::Footer));
    assert_eq!(footers.len(), 1);
    let band = only(footers[0], |kind| matches!(kind, RenderNodeType::Table(_)));
    let lines = all(footers[0], |kind| {
        matches!(kind, RenderNodeType::TextLine(_))
    });
    let tops: Vec<_> = lines
        .iter()
        .map(|line| line.bbox.y)
        .filter(|top| *top > band.y + band.height)
        .collect();
    let [blank, number] = tops[..] else {
        panic!("{tops:?}");
    };
    // 띠 표는 목록 위끝에서 바깥 위 여백 141HU 아래에 놓인다.
    close(blank - band.y, f64::from(1600 - 141) * HU, "blank line");
    close(number - blank, 600.0 * HU, "page number line");
}

/// 명시적 쪽 나눔으로 쪽을 연 제목 뒤의 글자처럼 놓인 표는 저장 줄(3299HU)에서 위 여백 283HU 아래에 놓인다.
#[test]
fn docs_538_table_after_a_page_opening_title_keeps_its_stored_line() {
    let root = page(INSTITUTE, 33, 8);
    let area = only(&root, |kind| matches!(kind, RenderNodeType::Body { .. }));
    let table = only(&root, |kind| {
        matches!(kind, RenderNodeType::Table(table)
            if table.cell_context.is_none() && table.para_index == Some(72))
    });
    close(table.y, area.y + f64::from(3299 + 283) * HU, "table top");
}
