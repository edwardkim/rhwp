//! 관계형 — [#10224] 본문에 들어가는 쪽 아래 빈 줄은 저장 reset 앞이어도 점유하고, reset 뒤 표는 다음 쪽에서 시작.
//! 주석 갱신: 2026-12-12 12:15 KST (새 파일, 직전 파일 변경 커밋 없음)
//! 측정: 2026-12-12, `scripts/visual_sweep.py --silhouette-only` raw 실루엣(`silhouette_raw_match_percent`), 96 DPI.
//! 대상 쪽 Native / fresh WASM: 8쪽 99.99 / 99.98, 9쪽 99.87 / 99.85, 10쪽 99.53 / 99.57, 11쪽 99.92 / 99.89
//! (수정 전 Native 84.49·34.54·43.98·37.19).
//! 전체 14쪽(독립 Print 14쪽과 같음), 전쪽 최저 Native 99.18 · fresh WASM 99.18 (12쪽).
//! 증거: `mydocs/pr/assets/issue_10224/` 의 Native·fresh WASM TSV 와 대표 review·overlay PNG.
//!
//! 원본 `samples/issue10224/industrial_safety_education_guide.hwp`(HWP 5.0, 한/글 2010 저장, 14쪽)와
//! 같은 원본의 한/글 2020 Print `pdf/issue10224/industrial_safety_education_guide-hancom2020.pdf`.
//! 기대값은 저장 사다리(HWPUNIT)와 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   인쇄 8쪽 (본문 높이 914.7px = 68602 HU)
//!   pi 91 「※ 교육방법 …」 vpos 52943
//!   pi 92~94 빈 문단 vpos 55523 · 58103 · 60683 (간격 2580 HU = 34.4px, 검사 대상)
//!   pi 95 빈 문단 vpos 62763, 끝 65163 HU = 868.8px  → 빈 줄 네 개 모두 본문 안
//!   pi 96 「참고2」 TAC 표 vpos 0 (선 높이 3580 HU = 47.7px, 868.8 + 47.7 > 914.7)
//!         → 한/글은 표와 뒤 제목 pi 98 을 다음 쪽 맨 위에 둔다
//! ```
//! 수정 전에는 빈 줄 네 개가 0 높이로 숨겨져 같은 y 에 겹치고, 「참고2」 표·제목이 8쪽에 남았다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10224/industrial_safety_education_guide.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 14;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(34px)보다 작다.
const TOLERANCE_PX: f64 = 0.5;
/// 「※ 교육방법」 줄과 빈 줄이 있는 인쇄 8쪽.
const TAIL_PAGE: u32 = 7;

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

fn body_line(root: &RenderNode, para: usize) -> Option<BoundingBox> {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.caption_owner.is_none()
                    && line.para_index == Some(para)
                    && line.line_index == Some(0))
        })
        .map(|node| node.bbox.clone())
}

fn table(root: &RenderNode, para: usize) -> Option<BoundingBox> {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.para_index == Some(para))
        })
        .map(|node| node.bbox.clone())
}

#[test]
fn fitting_empty_tail_lines_keep_their_stored_advance() {
    let root = document()
        .build_page_render_tree(TAIL_PAGE)
        .expect("8쪽")
        .root;
    // 빈 줄도 저장 줄 상자를 갖는다. 줄 사이 간격은 저장 vpos 차이와 같다.
    // reset 바로 앞 pi 95 는 잉크 없는 마지막 꼬리 줄이라 기존 경로가 줄 상자를 그리지 않는다.
    for (para, vpos, next_vpos) in [
        (91_usize, 52943_i32, 55523_i32),
        (92, 55523, 58103),
        (93, 58103, 60683),
    ] {
        let line = body_line(&root, para)
            .unwrap_or_else(|| panic!("8쪽 문단 {para} 줄 상자 없음(0 높이로 숨겨짐)"));
        let next = body_line(&root, para + 1)
            .unwrap_or_else(|| panic!("8쪽 문단 {} 줄 상자 없음(0 높이로 숨겨짐)", para + 1));
        let expected = f64::from(next_vpos - vpos) * PX_PER_HU;
        let actual = next.y - line.y;
        assert!(
            (actual - expected).abs() <= TOLERANCE_PX,
            "8쪽 문단 {} 줄이 문단 {para} 줄에서 {actual:.2}px 아래 (저장 간격 {expected:.2}px)",
            para + 1
        );
    }
    // reset 뒤 「참고2」 표와 제목은 이 쪽에 남지 않는다.
    assert!(table(&root, 96).is_none(), "「참고2」 표가 8쪽에 남음");
    assert!(
        body_line(&root, 98).is_none(),
        "「□「산업안전보건법…」 제목이 8쪽에 남음"
    );
}

#[test]
fn table_after_reset_opens_the_next_page() {
    let root = document()
        .build_page_render_tree(TAIL_PAGE + 1)
        .expect("9쪽")
        .root;
    let title_table = table(&root, 96).expect("9쪽에 「참고2」 표 없음(앞 쪽에 남음)");
    let heading = body_line(&root, 98).expect("9쪽 제목 줄");
    // 앞 쪽 꼬리의 줄은 이 쪽에 없고, 표가 제목보다 먼저 온다.
    for para in 88..=95 {
        assert!(
            body_line(&root, para).is_none(),
            "9쪽에 앞 쪽 문단 {para} 줄"
        );
    }
    assert!(
        title_table.y + title_table.height <= heading.y,
        "「참고2」 표 바닥 {:.2} 이 제목 줄 {:.2} 아래",
        title_table.y + title_table.height,
        heading.y
    );
    // 「참고2」 표가 이 쪽의 첫 본문이다(뒤 문단의 줄은 모두 표 위끝 아래).
    let first_body = nodes(&root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line)
                if line.caption_owner.is_none()
                    && line.para_index.is_some_and(|p| (96..200).contains(&p)) =>
            {
                Some(node.bbox.y)
            }
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    assert!(
        title_table.y <= first_body,
        "「참고2」 표 위 {:.2} 가 이 쪽 첫 본문 줄 {:.2} 보다 아래",
        title_table.y,
        first_body
    );
}
