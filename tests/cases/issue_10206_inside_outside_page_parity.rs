//! 관계형 — [Issue #10206] 쪽 기준 안쪽·바깥쪽(Inside/Outside) 가로 정렬의 쪽 홀짝 반영.
//! 주석 갱신: 2026-12-13 19:40 KST(+09:00). 새 파일이다.
//!
//! 검사는 모두 관계형이다. 도형 상자와 본문 영역의 좌우 변 사이 거리를 원본 `HorzOffset`
//! 저장값과 비교하고, 홀수 쪽과 짝수 쪽의 좌우가 서로 뒤집히는지를 본다. 절대 px 좌표와
//! 쪽수는 고정하지 않는다.
//!
//! 측정일: 2026-12-13. 측정 방법: `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣)를 쓴다.
//! 기준 PDF는 `pdf/issue_9031/aligns-2024.pdf`(한컴 2024 Print, 16쪽)이다.
//!
//! - `samples/hml/aligns.hml`(16쪽) 7·8·9·10쪽: Native 100.00/100.00/100.00/100.00,
//!   fresh WASM 100.00/100.00/100.00/100.00.
//!   수정 전 devel `4782f3f6ab`은 Native 8·10쪽이 0.00이다(짝수 쪽 안쪽·바깥쪽이 반대편).
//! - 전쪽 최저: Native 99.81(4쪽), fresh WASM 99.81(4쪽). 4쪽(99.81)과 14쪽(Native 99.84, WASM 99.83)은
//!   수정 전 devel도 같은 값이며, 측정 기계에 문서 글꼴(바탕·굴림)이 없어 생기는 글자 차이다.
//!   #9031 측정(글꼴 공급 환경)에서는 두 쪽 모두 100.00이었다.
//! - 확대 판독: 8쪽 도형은 본문 오른쪽 변에서 10mm 안쪽, 10쪽 도형은 본문 왼쪽 변에서
//!   10mm 안쪽에 놓여 기준 PDF와 겹친다.
//!
//! 증거 경로: `mydocs/pr/assets/issue_10206/{native,wasm}/aligns_silhouette.tsv`,
//! `mydocs/pr/assets/issue_10206/base-native/aligns_silhouette.tsv`, `mydocs/pr/assets/issue_10206/png/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::shape::HorzAlign;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/hml/aligns.hml";
/// 원본 `HorzOffset="2835"`(10mm)의 96 DPI 값.
const OFFSET_PX: f64 = 2835.0 * 96.0 / 7200.0;
/// 좌표 반올림 허용치.
const EPSILON: f64 = 0.5;

fn open() -> DocumentCore {
    let bytes = std::fs::read(SAMPLE).expect("aligns.hml 읽기");
    DocumentCore::from_bytes(&bytes).expect("aligns.hml 열기")
}

fn find<'a>(node: &'a RenderNode, pick: &dyn Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pick(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, pick))
}

/// 쪽의 본문 영역과 도형 상자. 각 쪽에는 사각형 도형이 하나씩 있다.
fn body_and_shape(core: &DocumentCore, page_number: u32) -> (BoundingBox, BoundingBox) {
    let tree = core
        .build_page_render_tree(page_number - 1)
        .expect("렌더 트리");
    let body = find(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .expect("본문 영역");
    let shape = find(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Rectangle(_))
    })
    .expect("사각형 도형");
    (body.bbox, shape.bbox)
}

/// 도형 왼쪽 변과 본문 왼쪽 변 사이 거리.
fn left_gap(core: &DocumentCore, page_number: u32) -> f64 {
    let (body, shape) = body_and_shape(core, page_number);
    shape.x - body.x
}

/// 본문 오른쪽 변과 도형 오른쪽 변 사이 거리.
fn right_gap(core: &DocumentCore, page_number: u32) -> f64 {
    let (body, shape) = body_and_shape(core, page_number);
    (body.x + body.width) - (shape.x + shape.width)
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= EPSILON,
        "{what}: {actual:.2} != {expected:.2}"
    );
}

/// 홀수 쪽의 안쪽은 왼쪽, 바깥쪽은 오른쪽이다. 수정 전에도 통과하는 대조군이다.
#[test]
fn odd_pages_keep_inside_on_the_left_and_outside_on_the_right() {
    let core = open();
    assert_near(left_gap(&core, 7), 0.0, "7쪽 안쪽 0의 왼쪽 간격");
    assert_near(right_gap(&core, 9), 0.0, "9쪽 바깥쪽 0의 오른쪽 간격");
}

/// 짝수 쪽의 안쪽은 오른쪽, 바깥쪽은 왼쪽이며 저장 오프셋만큼 안으로 들어온다.
/// 수정 전에는 8쪽 도형이 왼쪽, 10쪽 도형이 오른쪽에 놓였다.
#[test]
fn even_pages_mirror_inside_and_outside() {
    let core = open();
    assert_near(
        right_gap(&core, 8),
        OFFSET_PX,
        "8쪽 안쪽 10mm의 오른쪽 간격",
    );
    assert_near(
        left_gap(&core, 10),
        OFFSET_PX,
        "10쪽 바깥쪽 10mm의 왼쪽 간격",
    );
}

/// 왼쪽·오른쪽 정렬은 짝수 쪽에서도 뒤집히지 않는다(반례).
#[test]
fn left_and_right_alignment_ignore_page_parity() {
    let core = open();
    assert_near(left_gap(&core, 1), 0.0, "1쪽 왼쪽 0");
    assert_near(left_gap(&core, 2), OFFSET_PX, "2쪽 왼쪽 10mm");
    assert_near(right_gap(&core, 5), 0.0, "5쪽 오른쪽 0");
    assert_near(right_gap(&core, 6), OFFSET_PX, "6쪽 오른쪽 10mm");
}

/// 쪽 번호가 정해지지 않은 조판 단계(0)는 홀수 쪽과 같게 푼다.
#[test]
fn unknown_page_number_resolves_like_an_odd_page() {
    for page_number in [0, 1, 3] {
        assert_eq!(HorzAlign::Inside.on_page(page_number), HorzAlign::Left);
        assert_eq!(HorzAlign::Outside.on_page(page_number), HorzAlign::Right);
    }
    for page_number in [2, 4] {
        assert_eq!(HorzAlign::Inside.on_page(page_number), HorzAlign::Right);
        assert_eq!(HorzAlign::Outside.on_page(page_number), HorzAlign::Left);
        assert_eq!(HorzAlign::Left.on_page(page_number), HorzAlign::Left);
        assert_eq!(HorzAlign::Center.on_page(page_number), HorzAlign::Center);
        assert_eq!(HorzAlign::Right.on_page(page_number), HorzAlign::Right);
    }
}
