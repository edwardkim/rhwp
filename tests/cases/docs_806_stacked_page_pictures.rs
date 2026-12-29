//! 관계형. 문서 #806의 한 문단에 겹쳐 앉은 자리차지 그림의 순서와, 문서 #850의 쪽 기준 어울림 표가 시작하고 끝나는 자리를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-29T15:34:22+09:00. 직전 변경 2026-12-29T14:32:42+09:00, 9e4dc2a0eaf25c1b83adde9953606695870e6208.
//! 그림 세 개의 순서 반례는 2026-12-29 한글 2024 인쇄본과 96 DPI에서 대조했다.
//! silhouette_raw_match_percent(색상 경계 보정 전 2px) 47쪽 Native / fresh WASM은
//! 보정 전 21.78 / 21.78%, 보정 후 99.98 / 99.98%. 전체 47쪽의 최저는 41쪽 95.10 / 95.02%.
//! 증거는 mydocs/pr/assets/layout5-20261229/three-rust/ 및 pdf/layout5-20261229/three-rust-2024.pdf.
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! creative-economy-report.hwp: 전체 65쪽, infection-newsletter-proposal.hwp: 전체 25쪽(모두 한글 2020 인쇄본과 같음).
//!   creative-economy-report 대상 쪽 Native / fresh WASM: 47쪽 100.00 / 100.00, 64쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.92(22쪽), fresh WASM 99.93(22쪽).
//!   infection-newsletter-proposal 대상 쪽 Native / fresh WASM: 5쪽 100.00 / 100.00, 6쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.37(21쪽), fresh WASM 98.59(21쪽).
//! 증거: mydocs/pr/assets/issue_806_stacked_pictures/, mydocs/pr/assets/issue_850_page_square_table/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const PICTURES: &str = "samples/docs806/creative-economy-report.hwp";
const PROPOSAL: &str = "samples/docs850/infection-newsletter-proposal.hwp";

fn open(name: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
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

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

fn bottom(area: &BoundingBox) -> f64 {
    area.y + area.height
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

/// 먼저 배치한 그림 사이에 다음 그림이 들어가면 아래로 밀지 않는다.
/// 같은 문단의 저장 순서가 화면의 위아래 순서와 다른 경우다.
#[test]
fn docs_806_disjoint_pictures_leave_room_for_a_later_picture() {
    use rhwp::model::control::Control;

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PICTURES);
    let mut doc = rhwp::parser::parse_document(&std::fs::read(path).unwrap()).unwrap();
    let host = doc
        .sections
        .iter_mut()
        .flat_map(|section| &mut section.paragraphs)
        .find(|para| {
            para.controls
                .iter()
                .filter(|ctrl| matches!(ctrl, Control::Picture(_)))
                .count()
                == 37
        })
        .expect("원본의 그림 37개가 있는 문단");
    let mut offsets = [0, 26_000, 13_000].into_iter();
    host.controls.retain_mut(|ctrl| {
        let Control::Picture(pic) = ctrl else {
            return true;
        };
        let Some(offset) = offsets.next() else {
            return false;
        };
        pic.common.vertical_offset = offset;
        pic.common.height = 7_500;
        pic.common.allow_overlap = false;
        true
    });
    let bytes = rhwp::serializer::hwpx::serialize_hwpx(&doc).unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let tree = page(&core, 47);
    let pictures = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    });
    let [first, second, third] = pictures.as_slice() else {
        panic!("47쪽 그림 누락 또는 중복: {pictures:?}");
    };
    assert!(
        bottom(first) < third.y && bottom(third) < second.y,
        "{pictures:?}"
    );
    assert!(bottom(second) <= bottom(&body(&tree.root)));
}

/// 한 빈 문단에 든 자리차지 그림들은 같은 자리에 겹치지 않고 위에서 아래로 쌓인다.
#[test]
fn docs_806_pictures_of_one_paragraph_stack_down_the_page() {
    let core = open(PICTURES);
    assert_eq!(core.page_count(), 65);
    let mut stacked = 0;
    for number in 47..=64 {
        let tree = page(&core, number);
        let body = body(&tree.root);
        let pictures = pick(&tree.root, |node| {
            matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
        });
        assert!(!pictures.is_empty(), "{number}쪽 그림 없음");
        for pair in pictures.windows(2) {
            assert!(
                pair[1].y >= bottom(&pair[0]) - 0.5,
                "{number}쪽 그림이 겹친다: {pair:?}"
            );
            stacked += 1;
        }
        let last = pictures.last().expect("마지막 그림");
        assert!(
            bottom(last) <= bottom(&body) + 1.0,
            "{number}쪽 그림이 본문을 넘는다: {last:?}"
        );
    }
    assert!(stacked >= 18, "쌓인 그림 쌍 {stacked}");
}

/// 쪽 기준 어울림 표는 흐름이 더 위에 있어도 저장 오프셋 자리에서 첫 조각을 연다.
#[test]
fn docs_850_page_anchored_table_opens_at_its_offset() {
    let core = open(PROPOSAL);
    assert_eq!(core.page_count(), 25);
    let tree = page(&core, 5);
    let body = body(&tree.root);
    let table = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node)
    })
    .pop()
    .expect("5쪽 표");
    // 저장 세로 오프셋 53720HU.
    let offset = 53720.0 * 96.0 / 7200.0;
    assert!((table.bbox.y - body.y - offset).abs() < 1.0);
    assert!(bottom(&table.bbox) <= bottom(&body) + 0.5);
    let lines = text_lines(table);
    assert!(lines.iter().any(|(_, text)| text.contains("발송현황")));
    let above = text_lines(&tree.root)
        .into_iter()
        .filter(|(_, text)| text.contains("수신확인이 되는 숫자"))
        .count();
    assert_eq!(above, 1, "표 앞 본문");
}

/// 이어받은 끝 조각 뒤의 빈 문단은 캡션 바로 아래에서 한 줄을 차지한다.
#[test]
fn docs_850_blank_line_follows_the_caption_of_the_last_fragment() {
    let core = open(PROPOSAL);
    let tree = page(&core, 6);
    let lines = text_lines(&tree.root);
    let table = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node.bbox)
    })[0];
    let caption = lines
        .iter()
        .find(|(line, text)| line.y >= bottom(&table) - 0.5 && !text.trim().is_empty())
        .expect("캡션");
    let next = lines
        .iter()
        .find(|(_, text)| text.contains("제한적인 만족도 조사"))
        .expect("6쪽 표 뒤 본문");
    // 빈 문단의 저장 줄은 1200HU 높이에 720HU 간격이다.
    let blank = 1920.0 * 96.0 / 7200.0;
    let gap = next.0.y - bottom(&caption.0);
    assert!((gap - blank).abs() < 1.0, "{gap}");
}
