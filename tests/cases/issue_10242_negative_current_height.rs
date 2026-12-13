//! 관계형·고정형 — [#10242] 음수로 저장된 개체 요소 현재 높이(세로 뒤집힘)와 부동 도형의 표시 높이. 쪽수는 고정형.
//! 주석 갱신: 2026-12-13 23:40 KST. 측정: 2026-12-13 22:28~23:20 KST, 코드 head df0aed7fce(devel dfeda63443 위, 이 주석 갱신 커밋은 주석만 바뀜, 직전 b42e051cd9·95b39cc1a6 측정과 TSV 동일), `scripts/visual_sweep.py`
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣) 96 DPI, Native(release-test·native-skia)와 fresh WASM.
//!   울산 39쪽(Print 39쪽): 1쪽 Native 100.00 / WASM 100.00, 9쪽 100.00 / 100.00, 전쪽 최저 Native 99.88 / WASM 99.91.
//!   30098 15쪽(Print 15쪽, 회전 반례): 6쪽 99.99 / 99.99, 전쪽 최저 Native 99.72 / WASM 99.87.
//!   편람 HWPX 8쪽(글상자 반례): 100.00 / 100.00.
//!   편람 HWPX 383쪽 gate(Native) 최저 99.97, rc 0.
//!   증거: `mydocs/pr/assets/issue_10242/{native,wasm}/*_silhouette.tsv` 와 같은 폴더의 review·overlay PNG.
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

/// 반례: 저장 글줄과 안 여백이 프레임을 채우면 현재 높이가 더 커도 프레임으로 그린다.
/// 편람 HWPX 8쪽 문단 96 글상자(글 앞으로): 프레임 3908HU = 글줄 끝(1358 + 850) + 안 여백 850·850,
/// 현재 높이 5265HU(초기 7581 × 세로 배율 0.695). 한/글 2020 Print 는 프레임 높이로 두 줄을 그린다.
#[test]
fn textbox_whose_lines_fill_the_frame_keeps_the_frame() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/2025 행정업무운영 편람(최종).hwpx");
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("편람 읽기")).expect("편람 열기");
    let root = core.build_page_render_tree(7).expect("8쪽").root;
    let rect = rectangle(&root, 96);
    let frame = 3908.0 * PX_PER_HU;
    assert!(
        (rect.height - frame).abs() <= TOLERANCE_PX,
        "편람 8쪽 글상자 높이 {:.2} (프레임 {frame:.2}, 현재 {:.2})",
        rect.height,
        5265.0 * PX_PER_HU
    );
}

/// 반례: 회전한 개체의 현재 크기는 회전 전 틀이므로 흐름 높이가 아니다.
/// `samples/issue4690/30098_indent_over_stored_cs.hwp` 6쪽, 표(문단 103) 칸 문단 6의 글자처럼 취급한
/// 묶음(화살표): 270° 회전·세로 뒤집힘, 현재 크기 1939 × 0xFFFFF825(-2011)HU, 공통 크기(회전 뒤 외곽)
/// 2011 × 1939HU, 저장 줄 vpos 16216 · lh 1939. 한/글은 줄 높이 1939 를 외곽 높이로 써서 묶음 위끝이
/// 저장 줄 위끝과 같다. 현재 높이 크기 2011 을 흐름 높이로 쓰면 묶음이 줄 위로 약 0.8px 올라간다.
#[test]
fn rotated_inline_group_keeps_its_rotated_frame_in_the_line() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue4690/30098_indent_over_stored_cs.hwp");
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("30098 읽기")).expect("30098 열기");
    let root = core.build_page_render_tree(5).expect("6쪽").root;
    let all = nodes(&root);
    let group = all
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Group(group)
                if group.para_index == Some(103) && group.control_index == Some(0))
        })
        .map(|node| node.bbox.clone())
        .expect("6쪽 문단 103 묶음");
    let line = all
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.para_index == Some(6) && line.vpos == Some(16216))
        })
        .map(|node| node.bbox.clone())
        .expect("칸 문단 6 저장 줄");
    // 결함 크기(약 0.8px)보다 작고 부동소수 오차보다 크다.
    let tolerance = 0.4;
    assert!(
        (group.y - line.y).abs() <= tolerance,
        "6쪽 묶음 위끝 {:.3} · 저장 줄 위끝 {:.3}",
        group.y,
        line.y
    );
    assert!(
        (group.height - 1939.0 * PX_PER_HU).abs() <= tolerance,
        "6쪽 묶음 높이 {:.3} (회전 뒤 외곽 {:.3}, 회전 전 현재 {:.3})",
        group.height,
        1939.0 * PX_PER_HU,
        2011.0 * PX_PER_HU
    );
}
