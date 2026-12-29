//! 고정형·관계형. 문서 #848의 다음 쪽으로 넘긴 그림, 밑줄 공백이 붙은 그림 줄, 칸 안의 두 단 그림, 나뉜 어울림 표 뒤 흐름을 검사한다.
//! 주석 갱신: 2026-12-29T15:15:46+09:00, 직전 파일 커밋: 2026-12-29T14:26:21+09:00 (ad2ec3636e).
//! 전체 쪽수는 한글 2020 인쇄본의 고정형이고, 쪽 소속·순서·포함·정렬과 저장 줄 거리는 관계형이다.
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//!   대상 쪽 Native / fresh WASM: 8쪽 100.00 / 100.00, 18쪽 99.78 / 99.82, 46쪽 100.00 / 100.00, 51쪽 100.00 / 100.00, 52쪽 100.00 / 100.00, 64쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.84(7쪽), fresh WASM 98.85(7쪽).
//! 통합 검증 2026-12-29, 같은 인쇄본과 판정 방법으로 글상자 목록 7쪽 Native 98.84 / fresh WASM 98.86.
//! 표식과 첫 글자의 높이, 이어지는 줄의 들여쓰기를 본문 글자 위치와 비교한다.
//! 증거: mydocs/pr/assets/issue_848_cell_columns/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs848/hiv-cohort-review-report.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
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

/// 쪽의 글줄을 (상자, 글) 로 늘어놓는다.
fn text_lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| {
            let text = pick(node, |child| match &child.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            });
            (node.bbox, text.concat())
        })
    })
}

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

fn px(units: i32) -> f64 {
    f64::from(units) * 96.0 / 7200.0
}

fn images(root: &RenderNode) -> Vec<BoundingBox> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    })
}

fn tables(root: &RenderNode) -> Vec<BoundingBox> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node.bbox)
    })
}

fn line(root: &RenderNode, needle: &str) -> BoundingBox {
    text_lines(root)
        .into_iter()
        .find(|(_, text)| text.contains(needle))
        .unwrap_or_else(|| panic!("{needle}"))
        .0
}

/// 글상자의 일곱 목록 문단은 본문 앞에 표식을 두고, 이어지는 줄은 본문에 맞춘다.
#[test]
fn docs_848_textbox_keeps_bullets_and_hanging_indent() {
    let tree = page(&open(), 7);
    let runs = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run) => Some((node.bbox, run.text.as_str())),
        _ => None,
    });
    let bullets: Vec<_> = runs
        .iter()
        .filter(|(_, text)| *text == "\u{f09f}")
        .collect();
    assert_eq!(bullets.len(), 7);
    let first = runs
        .iter()
        .find(|(_, text)| text.starts_with("참여병원의 채혈"))
        .expect("첫 목록 본문")
        .0;
    let marker = bullets[0].0;
    assert!((marker.y - first.y).abs() <= 1.0);
    assert!(marker.x + marker.width <= first.x + 1.0);
    let continuation = runs
        .iter()
        .find(|(_, text)| text.starts_with("검체 수송 체계 운영"))
        .expect("둘째 항목의 이어지는 줄")
        .0;
    assert!((continuation.x - first.x).abs() <= 1.0);
}

/// 공백만 있는 글줄에 달린 그림도 앞 쪽에 들어가지 않으면 다음 쪽 맨 위에서 시작한다.
#[test]
fn docs_848_picture_of_a_blank_line_opens_the_next_page() {
    let core = open();
    assert_eq!(core.page_count(), 74);
    let tree = page(&core, 8);
    let body = body(&tree.root);
    let pictures = images(&tree.root);
    let caption = line(&tree.root, "그림 2.");
    assert!((pictures[0].y - body.y).abs() <= 1.0, "{pictures:?}");
    assert!(caption.y >= pictures[0].y + pictures[0].height);
    assert!(line(&tree.root, "데이터 센터 운영").y > caption.y + caption.height);
}

/// 마지막 그림에 붙은 밑줄 공백은 가운데 정렬 폭에 들지 않는다.
#[test]
fn docs_848_trailing_underlined_space_does_not_shift_centered_pictures() {
    let tree = page(&open(), 18);
    let body = body(&tree.root);
    let row = images(&tree.root);
    let (first, last) = (row[0], row[2]);
    assert!((first.y - last.y).abs() <= 0.1);
    let (left, right) = (first.x - body.x, body.x + body.width - last.x - last.width);
    assert!((left - right).abs() <= 0.5, "{left} {right}");
}

/// 캡션이 달린 자리차지 묶음 아래의 글은 같은 쪽에 남는다.
#[test]
fn docs_848_text_follows_the_captioned_group_on_the_same_page() {
    let tree = page(&open(), 46);
    let body = body(&tree.root);
    let caption = line(&tree.root, "그림 24.");
    let first = line(&tree.root, "12차 연구에서 한양대");
    let last = line(&tree.root, "마감 단계에 있다");
    assert!(images(&tree.root)
        .iter()
        .all(|image| image.y + image.height <= caption.y));
    assert!(caption.y + caption.height <= first.y);
    assert!(last.y + last.height <= body.y + body.height + 0.5);
}

/// 칸 안의 한 문단이 줄마다 다음 단으로 넘기는 그림 두 장은 나란히 놓인다.
#[test]
fn docs_848_cell_pictures_fill_two_columns() {
    let tree = page(&open(), 51);
    let pictures = images(&tree.root);
    assert_eq!(pictures.len(), 2);
    assert!((pictures[0].y - pictures[1].y).abs() <= 0.1, "{pictures:?}");
    assert!(pictures[1].x >= pictures[0].x + pictures[0].width);
    // 36행 표는 같은 쪽의 본문 아래에서 시작한다.
    let table = tables(&tree.root)[1];
    assert!(table.y > line(&tree.root, "하였다. 1~10차년도").y);
}

/// 나뉜 어울림 표가 끝난 뒤의 글줄은 한글이 저장한 자리에서 시작한다.
#[test]
fn docs_848_flow_after_a_split_square_table_keeps_the_saved_origin() {
    let core = open();
    // (쪽, 표 다음 글, 저장 줄 위치)
    for (number, needle, saved) in [
        (52, "3) 코호트 자료 이용한", 33806),
        (64, "나. 학술발표", 21754),
    ] {
        let tree = page(&core, number);
        let next = line(&tree.root, needle);
        let table = tables(&tree.root)[0];
        assert!(table.y + table.height < next.y, "{number}쪽");
        let top = next.y - body(&tree.root).y;
        assert!((top - px(saved)).abs() <= 1.0, "{number}쪽 {top}");
    }
}
