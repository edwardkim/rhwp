//! [#8481] 관계형·고정형 회귀 — 쪽 머리 문단은 같은 쪽 뒤 문단이 품은 종이 기준 자리차지 개체의
//! 밴드 아래에서 시작하고, TAC 표 줄과 글앞 도형 host 는 저장 줄 사다리만큼 흐름을 전진한다.
//!
//! 주석 갱신: 2026-12-03 23:15 KST, 새 파일.
//!
//! 입력: `samples/issue8481/1490000-201900079_univ_career_infra_report.hwp` — 공개 연구보고서
//! 「대학 진로취업 인프라 지원사업 성과분석 및 중장기 운영방안 연구」(HWP 5.0.3.0 저장, 원본 그대로).
//! - 9쪽: 문단 111(〈표 3-4-36〉 목차 줄)이 쪽 머리, 저장 첫 줄 vpos 3668. 같은 쪽 뒤 문단 127
//!   (「그림 목차」)이 종이 기준 자리차지 묶음 개체(세로 오프셋 7654, 높이 4801, 바깥 아래 여백 2835)를
//!   품는다. 7654 + 4801 + 2835 − 본문 위끝 11625 = 3665HU 로 문단 111 의 저장 vpos 와 1px 안에서 같다.
//! - 43쪽: 문단 403 은 글앞 도형만 품은 빈 문단(앞 간격 200HU). 저장 사다리 문단 402 vpos 5978 →
//!   문단 404 vpos 9630.
//! - 169쪽(구역 3): 문단 1 은 음수 줄간격의 TAC 제목 표 줄(앞 간격 3000HU, vpos 3252, 표 바깥 위
//!   여백 141), 문단 2 는 TAC 안내 상자(vpos 5352, 바깥 위 여백 283).
//!
//! 독립 기준: `pdf/issue8481/1490000-201900079_univ_career_infra_report-2024.pdf` — 원격 한/글 2024
//! 13.0.0.4225 Print → Hancom PDF, 173쪽. (코퍼스의 기존 인쇄본은 `Creator: Hwp 2022` 라 다시 인쇄.)
//!
//! 측정: 2026-12-03, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source 25324c48be, 전체 173쪽 = PDF 173쪽.
//! - Native 9·43·169쪽: 100.00 98.21 99.93, 전쪽 최저 96.53(15쪽), 그다음 98.21(43쪽).
//! - fresh WASM 9·43·169쪽: 99.07 98.70 99.96, 전쪽 최저 96.75(15쪽), 그다음 98.59(105쪽).
//! - 15쪽은 장 번호 글꼴 Arial Black 이 측정 호스트에 없어 생긴 글꼴 차이만 남는다(줄 위치 일치).
//!   이 파일은 15쪽을 검사하지 않는다.
//! - 수정 전(devel d54705fe79) 같은 쪽 Native 42.38 97.80 83.69, fresh WASM 39.83 98.23 83.89.
//! - 쪽수 173 은 고정형, 나머지는 저장 속성 사이의 관계 검사다(절대 px 좌표 고정 없음).
//! - 증거: `mydocs/pr/assets/issue_8481/` (Native·fresh WASM 전쪽 TSV, base/head, 9·15·169쪽 review·overlay).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue8481/1490000-201900079_univ_career_infra_report.hwp";
const HANCOM_PAGES: u32 = 173;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

/// 본문 직속 노드만 모은다(표 칸·글상자·묶음 안쪽은 `nested` 로 구분).
fn walk<'a>(node: &'a RenderNode, nested: bool, out: &mut Vec<(&'a RenderNode, bool)>) {
    out.push((node, nested));
    let inner = nested
        || matches!(
            node.node_type,
            RenderNodeType::Table(_) | RenderNodeType::Group(_) | RenderNodeType::TextBox
        );
    for child in &node.children {
        walk(child, inner, out);
    }
}

/// 쪽 `page`(0-기준) 본문 문단 `para` 첫 줄의 위끝 y.
fn body_line_top(core: &DocumentCore, page: u32, para: usize) -> f64 {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, false, &mut nodes);
    nodes
        .iter()
        .filter(|(_, nested)| !nested)
        .find_map(|(node, _)| match &node.node_type {
            RenderNodeType::TextLine(line)
                if line.para_index == Some(para) && line.line_index.unwrap_or(0) == 0 =>
            {
                Some(node.bbox.y)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}쪽 본문 문단 pi={para} 첫 줄", page + 1))
}

/// 쪽 `page` 본문 문단 `para` 의 묶음 개체 상자(위, 아래).
fn body_group_box(core: &DocumentCore, page: u32, para: usize) -> (f64, f64) {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, false, &mut nodes);
    nodes
        .iter()
        .filter(|(_, nested)| !nested)
        .find_map(|(node, _)| match &node.node_type {
            RenderNodeType::Group(group) if group.para_index == Some(para) => {
                Some((node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}쪽 묶음 개체 pi={para}", page + 1))
}

/// 쪽 `page` 본문 문단 `para` 의 바깥 표 상자(위, 아래).
fn body_table_box(core: &DocumentCore, page: u32, para: usize) -> (f64, f64) {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, false, &mut nodes);
    nodes
        .iter()
        .filter(|(_, nested)| !nested)
        .find_map(|(node, _)| match &node.node_type {
            RenderNodeType::Table(table)
                if table.para_index == Some(para) && table.cell_context.is_none() =>
            {
                Some((node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}쪽 표 pi={para}", page + 1))
}

/// 쪽수가 한/글과 같고, 세 수정이 쪽 경계를 옮기지 않는다.
#[test]
fn page_count_and_boundaries_match_hancom() {
    let core = core();
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 2024 Print 쪽수");
    let page = |p: u32| core.extract_page_text_native(p).expect("쪽 글");
    let p9 = page(8);
    assert!(
        p9.contains("서비스 총 참여자 수(1~3차년도 참여대학)"),
        "9쪽은 〈표 3-4-36〉 목차 줄로 시작한다"
    );
    assert!(
        p9.contains("그림 목차"),
        "「그림 목차」 제목은 9쪽에 남는다"
    );
    assert!(
        p9.contains("진로교육 성과평가 모형(안)"),
        "그림 목차 끝 줄 〔그림 2-1-2〕도 9쪽에 남는다"
    );
}

/// 9쪽 머리 문단(pi=111)은 같은 쪽 뒤 문단(pi=127 「그림 목차」)이 품은 종이 기준 자리차지
/// 제목 상자의 바깥 아래끝(상자 아래 + 바깥 아래 여백 2835HU)에서 시작한다.
#[test]
fn page_top_paragraph_starts_below_a_later_hosts_paper_anchored_band() {
    let core = core();
    let (group_top, group_bottom) = body_group_box(&core, 8, 127);
    let first_line = body_line_top(&core, 8, 111);
    let host_line = body_line_top(&core, 8, 127);
    assert!(
        group_top < first_line && first_line < host_line,
        "제목 상자({group_top:.2})는 쪽 머리, 그 host 줄({host_line:.2})은 쪽 머리 글({first_line:.2}) 뒤"
    );
    let band_bottom = group_bottom + hu(2835.0);
    assert!(
        (first_line - band_bottom).abs() <= 1.0,
        "쪽 머리 첫 줄 {first_line:.2} = 제목 상자 바깥 아래끝 {band_bottom:.2}"
    );
}

/// 43쪽: 글앞 도형을 품은 빈 문단(pi=403, 앞 간격 200HU)도 제 앞 간격만큼 흐름을 전진한다.
/// 저장 줄 사다리 pi=402 vpos 5978 → pi=404 vpos 9630.
#[test]
fn textless_overlay_host_keeps_its_own_spacing_before() {
    let core = core();
    let before = body_line_top(&core, 42, 402);
    let after = body_line_top(&core, 42, 404);
    let expected = hu(9630.0 - 5978.0);
    assert!(
        (after - before - expected).abs() <= 0.5,
        "「제1절」 줄 − pi=402 줄 = {:.2}, 저장 사다리 {expected:.2}",
        after - before
    );
}

/// 169쪽: 음수 줄간격 TAC 표 줄(pi=1, 앞 간격 3000HU) 뒤의 TAC 표(pi=2)는 앞 표와 겹치지 않고
/// 저장 줄 사다리(3252 → 5352)와 두 표의 바깥 위 여백(141·283HU)이 정한 자리에 놓인다.
#[test]
fn negative_line_spacing_tac_table_row_advances_from_its_line_top() {
    let core = core();
    let (title_top, title_bottom) = body_table_box(&core, 168, 1);
    let (box_top, _) = body_table_box(&core, 168, 2);
    assert!(
        box_top >= title_bottom - 0.5,
        "안내 상자 위 {box_top:.2} 가 제목 표 아래 {title_bottom:.2} 와 겹친다"
    );
    let expected = hu((5352.0 + 283.0) - (3252.0 + 141.0));
    assert!(
        (box_top - title_top - expected).abs() <= 1.0,
        "두 표 위끝 차 {:.2}, 저장 사다리 {expected:.2}",
        box_top - title_top
    );
}
