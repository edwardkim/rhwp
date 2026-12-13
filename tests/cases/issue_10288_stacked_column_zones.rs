//! 관계형 — [#10288] 다단 나누기로 쌓인 다단 구역의 간격과 앞 단에서 이어진 단의 글자처럼 취급 표 위치. 쪽수는 고정형.
//! 주석 갱신: 2026-12-14 06:20 KST. 측정: 2026-12-14 04:16 KST, 코드 head 8c900a3428(devel d7767f6940 위, 이 주석 갱신 커밋은 주석·증적만 바뀜), `scripts/visual_sweep.py`
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣) 96 DPI, Native(release-test·native-skia)와 fresh WASM.
//!   교육지원카드 안내문 2쪽(Print 2쪽): 2쪽 Native 98.87 / WASM 98.87(수정 전 Native 44.63), 1쪽 99.40 / 99.40,
//!   전쪽 최저 Native 98.87 / WASM 98.87. 편람 HWPX 383쪽 gate(Native) 최저 99.97, rc 0.
//!   증거: `mydocs/pr/assets/issue_10288/{native,wasm}/*_silhouette.tsv` 와 같은 폴더의 review·overlay PNG.
//!
//! 원본 `samples/issue10288/daegu_edu_card_notice.hwp`(HWP 5.0, 2쪽, 공개 안내문)와 같은 원본의
//! 한/글 2020 Print `pdf/issue10288/daegu_edu_card_notice-hancom2020.pdf`.
//! 기대값은 저장값(HWPUNIT)과 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   2쪽(구역 1) 위 구역: 2단, 빈 문단 0~2(왼쪽 단, 마지막 줄 vpos 5400 · lh 800)
//!                        빈 문단 3~5(오른쪽 단, 마지막 줄 vpos 4500 · lh 800)
//!   문단 6: [다단 나누기] 2단, 첫 줄 vpos 0. 구역 정의 단 사이 간격 spaceColumns 1134
//!   → 한/글 2020 Print: 아래 구역 첫 줄 위끝 = 본문 위 + (5400 + 800) + 1134 HU
//!     (HWPX 변형 실험: spaceColumns 1134→4134 이면 +3000 HU, 문단 앞 간격 변경은 단 끝 변화만 반영)
//!   문단 22: 왼쪽 단 끝에서 오른쪽 단으로 이어진다(둘째 줄 vpos 0, 문단 앞 간격 600)
//!   문단 35: 오른쪽 단 「신청문의」 줄 vpos 47484 · lh 1300 · ls 584
//!   문단 36: 글자처럼 취급 표(9행×6열, 바깥 위 여백 140) 저장 줄 vpos 49368 = 47484 + 1300 + 584
//! ```
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10288/daegu_edu_card_notice.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 2;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(9px 이상)보다 작다.
const TOLERANCE_PX: f64 = 1.0;
/// 구역 정의(구역 1)의 단 사이 간격.
const SPACE_COLUMNS_HU: f64 = 1134.0;

fn page_two() -> RenderNode {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("원문 읽기")).expect("원문 열기");
    assert_eq!(
        core.page_count(),
        PRINT_PAGE_COUNT,
        "독립 Print 의 전체 쪽수"
    );
    core.build_page_render_tree(1).expect("2쪽").root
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

/// 구역 1 문단의 본문 줄(표 칸 안 줄 제외).
fn lines(root: &RenderNode, para: usize) -> Vec<BoundingBox> {
    fn collect(node: &RenderNode, para: usize, in_table: bool, out: &mut Vec<BoundingBox>) {
        let in_table = in_table || matches!(node.node_type, RenderNodeType::Table(_));
        if let RenderNodeType::TextLine(line) = &node.node_type {
            if !in_table && line.section_index == Some(1) && line.para_index == Some(para) {
                out.push(node.bbox.clone());
            }
        }
        for child in &node.children {
            collect(child, para, in_table, out);
        }
    }
    let mut out = Vec::new();
    collect(root, para, false, &mut out);
    assert!(!out.is_empty(), "문단 {para} 본문 줄");
    out
}

fn table(root: &RenderNode, para: usize) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.section_index == Some(1)
                    && table.para_index == Some(para)
                    && table.control_index == Some(0))
        })
        .map(|node| node.bbox.clone())
        .unwrap_or_else(|| panic!("문단 {para} 표"))
}

/// 아래 구역은 위 구역 단들의 마지막 줄 끝 중 가장 낮은 곳에서 단 사이 간격만큼 띄운다.
#[test]
fn stacked_column_zone_starts_one_column_spacing_below_lowest_line() {
    let root = page_two();
    let body = body(&root);
    let left_end = lines(&root, 2)[0].y + lines(&root, 2)[0].height;
    let right_end = lines(&root, 5)[0].y + lines(&root, 5)[0].height;
    // 위 구역의 두 단은 저장 줄 위치에 놓인다(왼쪽 단이 더 낮다).
    assert!(
        (left_end - (body.y + 6200.0 * PX_PER_HU)).abs() <= TOLERANCE_PX
            && (right_end - (body.y + 5300.0 * PX_PER_HU)).abs() <= TOLERANCE_PX,
        "위 구역 줄 끝 왼쪽 {left_end:.2} · 오른쪽 {right_end:.2}"
    );
    let next_top = lines(&root, 6)[0].y;
    let gap = next_top - left_end.max(right_end);
    assert!(
        (gap - SPACE_COLUMNS_HU * PX_PER_HU).abs() <= TOLERANCE_PX,
        "아래 구역 첫 줄 위끝 {next_top:.2} · 위 구역 최저 줄 끝과의 간격 {gap:.2} \
         (단 사이 간격 {:.2})",
        SPACE_COLUMNS_HU * PX_PER_HU
    );
}

/// 앞 단에서 이어진 문단 조각으로 시작한 단에서도 글자처럼 취급 표는 앞 줄의 저장 사다리를
/// 따라 놓이고 앞 글줄과 겹치지 않는다.
#[test]
fn inline_table_after_continued_column_follows_preceding_line() {
    let root = page_two();
    let notice = lines(&root, 35);
    let notice = notice.last().expect("문단 35 줄");
    let table = table(&root, 36);
    // 같은 오른쪽 단에 있다.
    assert!(
        table.x < notice.x + notice.width && notice.x < table.x + table.width,
        "표 x {:.2}..{:.2} · 「신청문의」 줄 x {:.2}..{:.2}",
        table.x,
        table.x + table.width,
        notice.x,
        notice.x + notice.width
    );
    // 앞 줄 끝 아래에 놓이며, 위끝은 앞 줄 위끝에서 줄 높이 + 줄 간격(1300 + 584) 아래
    // 저장 줄 위끝에 표 바깥 위 여백(140)을 더한 곳이다.
    let notice_end = notice.y + notice.height;
    assert!(
        table.y + TOLERANCE_PX >= notice_end,
        "표 위끝 {:.2} 이 「신청문의」 줄 끝 {notice_end:.2} 위로 겹친다",
        table.y
    );
    let expected = notice.y + (1300.0 + 584.0 + 140.0) * PX_PER_HU;
    assert!(
        (table.y - expected).abs() <= TOLERANCE_PX,
        "표 위끝 {:.2} · 저장 사다리 위치 {expected:.2}",
        table.y
    );
    // 이어진 단 첫 줄(문단 22 둘째 줄)은 오른쪽 단 맨 위에 놓인다(앞 간격 600 이 붙지 않는다).
    let continued = lines(&root, 22);
    let continued = continued
        .iter()
        .filter(|line| line.x > notice.x - 1.0)
        .map(|line| line.y)
        .fold(f64::INFINITY, f64::min);
    let first_left = lines(&root, 6)[0].y;
    assert!(
        (continued - first_left).abs() <= TOLERANCE_PX,
        "오른쪽 단 첫 줄 {continued:.2} · 왼쪽 단 첫 줄 {first_left:.2}"
    );
}
