//! 관계형·고정형 — [#10242] 음수로 저장된 개체 요소 현재 높이(세로 뒤집힘)와 부동 도형의 표시 높이. 쪽수는 고정형.
//! 주석 갱신: 측정값 TBD
//!
//! 원본 `samples/issue10242/ulsan_edu_service_charter.hwp`(HWP 5.0, 한/글 2022 12.0.0.3650 저장, 39쪽,
//! 울산광역시교육청 공개 문서)와 같은 원본의 한/글 2020 Print `pdf/issue10242/ulsan_edu_service_charter-hancom2020.pdf`.
//! 기대값은 저장값(HWPUNIT)과 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   9쪽 문단 161: 빈 문단, 저장 줄 vpos 34563 · lh 27435 · bl 23320
//!     글자처럼 취급한 둥근 사각형(글 앞으로) 프레임 25318HU, 개체 요소 초기 높이 9159,
//!     렌더링 행렬 세로 배율 -2.995 → 현재 높이 저장값 0xFFFF94D6 = -27434HU
//!     → 한/글은 크기 27434HU 로 기준선 정렬해 상자 위끝 = 줄 위끝(본문 위 + 34563HU)
//!   1쪽 문단 2: 부동 둥근 사각형(글 앞으로) 프레임 63302HU · 현재 63854HU → 한/글은 63854HU 로 그린다
//! ```
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10242/ulsan_edu_service_charter.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 39;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(7px 이상)보다 작다.
const TOLERANCE_PX: f64 = 1.0;

fn document() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("원문 읽기")).expect("원문 열기");
    assert_eq!(
        core.page_count(),
        PRINT_PAGE_COUNT,
        "독립 Print 의 전체 쪽수"
    );
    core
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn body(root: &RenderNode) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .map(|node| node.bbox.clone())
        .expect("본문 영역")
}

fn rectangle(root: &RenderNode, para: usize) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Rectangle(rect)
                if rect.para_index == Some(para) && rect.control_index == Some(0))
        })
        .map(|node| node.bbox.clone())
        .unwrap_or_else(|| panic!("문단 {para} 사각형"))
}

#[test]
fn flipped_inline_shape_sits_on_its_stored_line_top() {
    let root = document().build_page_render_tree(8).expect("9쪽").root;
    let body = body(&root);
    let rect = rectangle(&root, 161);
    // 상자 위끝은 저장 줄 위끝이다(줄 높이 27435 ≈ 현재 높이 크기 27434 이므로 기준선 정렬 여분 0).
    let line_top = body.y + 34563.0 * PX_PER_HU;
    assert!(
        (rect.y - line_top).abs() <= TOLERANCE_PX,
        "9쪽 글상자 위끝 {:.2} · 저장 줄 위끝 {line_top:.2}",
        rect.y
    );
    // 표시 높이는 음수 현재 높이의 크기다(프레임 25318HU 가 아니다).
    let flipped = 27434.0 * PX_PER_HU;
    assert!(
        (rect.height - flipped).abs() <= TOLERANCE_PX,
        "9쪽 글상자 높이 {:.2} (현재 높이 크기 {flipped:.2})",
        rect.height
    );
}

#[test]
fn floating_shape_draws_its_current_height() {
    let root = document().build_page_render_tree(0).expect("1쪽").root;
    let rect = rectangle(&root, 2);
    let current = 63854.0 * PX_PER_HU;
    assert!(
        (rect.height - current).abs() <= TOLERANCE_PX,
        "1쪽 둥근 사각형 높이 {:.2} (현재 높이 {current:.2}, 프레임 {:.2})",
        rect.height,
        63302.0 * PX_PER_HU
    );
}
