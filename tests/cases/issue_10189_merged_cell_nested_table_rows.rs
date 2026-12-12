//! [#10189] 관계형·고정형 회귀 — 병합 칸 안의 중첩 표는 저장 개체 프레임이 닫는 행 경계에서
//! 다음 쪽으로 이어지고, 쪽을 넘는 일반 행의 마지막 조각은 선언 높이의 남은 몫을 차지한다.
//!
//! 주석 갱신: 2026-12-12 KST, 새 파일.
//!
//! 입력: `samples/issue10187/pps_design_eval_guideline_comparison.hwp` — 공개 문서 「조달청
//! 건축설계용역 평가지침」 개정 신·구조문 대비표(HWP 5.0.2.5, 원본 그대로).
//! - 바깥 표(문단 1, 17×3) 행 2~13 의 열 0·1 은 12행 병합 칸(521595HU, 문단 13개)이다. 문단 5·11·12 는
//!   자리차지 중첩 표(쪽나눔 «행 단위», 제목 행 반복)이고 저장 개체 높이는 첫 쪽 조각의 높이다.
//!   - 열 1 문단 5: 개체 42363HU < 행 0~10 합 43421HU → 행 10 안에서 16997HU 로 닫힌다.
//!   - 문단 12(두 열): 개체 42924HU < 표 전체(43971/44071HU) → 마지막 행 안에서 닫힌다.
//! - 행 1 칸의 선언 높이 647216HU = 1쪽 543.64px + 2~14쪽 579.88px × 13 + 15쪽 547.47px.
//!
//! 독립 기준: `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf` — 한/글 2024
//! 13.0.0.564 Print → Hancom PDF 1.3.0.404, 39쪽. 아래 쪽별 첫 글자는 이 PDF 의 글자 좌표에서
//! 두 열 영역의 첫 줄을 뽑은 값이고, 두 열이 같다. 15쪽 괘선은 96DPI 에서 행 1 끝 680px,
//! 본문 끝 712px(행 2 조각 32.4px)이다.
//!
//! 측정: 2026-12-12, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), 전체 39쪽 = PDF 39쪽.
//! - Native 검사 쪽 15~27: 15=99.04 16=97.50 17=99.97 18=99.98 19=99.99 20=99.95 21=99.98
//!   22=97.37 23=99.97 24=99.98 25=99.57 26=99.97 27=99.99. 전쪽 최저 78.90(37쪽).
//! - fresh WASM 검사 쪽 15~27: PR 본문의 TSV 로 기록한다(이 주석 작성 시점에는 Native 만 쟀다).
//! - 수정 전(이 PR 의 #10187 커밋) Native: 15=89.78 16=56.52 18=75.23 23=28.33 27=47.52, 27쪽
//!   마지막 조각이 용지 아래로 507px 넘쳤다.
//! - 1쪽(89.67)·37쪽(78.90)은 90% 선행 조건 밖이라 검사하지 않는다. 전체 쪽수도 고정하지 않는다.
//! - 증거: `mydocs/pr/assets/issue_10187/` (Native·fresh WASM TSV, 대표 review·overlay).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10187/pps_design_eval_guideline_comparison.hwp";
const MERGED_ROW: u16 = 2;

/// 한/글 2024 Print 16~27쪽에서 병합 칸 두 열이 여는 글자(공백 제외).
const PAGE_OPENINGS: [(u32, &str); 12] = [
    (16, "사업명:"),
    (17, "1.지적사항조치"),
    (18, "2.책임건축사역량"),
    (19, "3.일정준수"),
    (20, "4.비용준수"),
    (21, "5.지침준수"),
    (22, "【별표2】실시설계평가표"),
    (23, "붙임:평가항목별세부평가내용(근거서류)"),
    (24, "2.책임건축사역량"),
    (25, "3.일정준수"),
    (26, "4.비용준수"),
    (27, "5.성과품의완성도"),
];

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn compact(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

/// 쪽 `page`(1부터)에서 바깥 표 칸 `(row, col)` 이 그린 글자를 그린 순서대로 모은다.
/// 쪽의 첫 표 노드가 바깥 표이고, 그 직계 자식만 바깥 칸이다(중첩 칸과 구분).
fn cell_text(core: &DocumentCore, page: u32, row: u16, col: u16) -> Option<String> {
    let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let table = nodes
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
        .unwrap_or_else(|| panic!("{page}쪽 바깥 표"));
    let cell = table.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(cell)
            if cell.row == row && cell.col == col)
    })?;
    let mut inner = Vec::new();
    walk(cell, &mut inner);
    Some(compact(
        &inner
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            })
            .collect::<String>(),
    ))
}

/// 16~27쪽: 병합 칸의 두 열이 한/글과 같은 내용으로 쪽을 연다. 중첩 표는 행 경계에서 잇는다.
#[test]
fn merged_cell_columns_open_each_page_like_hancom() {
    let core = core();
    for (page, expected) in PAGE_OPENINGS {
        for col in 0..2 {
            let text = cell_text(&core, page, MERGED_ROW, col)
                .unwrap_or_else(|| panic!("{page}쪽 병합 칸 열 {col}"));
            assert!(
                text.starts_with(expected),
                "{page}쪽 열 {col} 은 {expected:?} 로 시작해야 한다: {:?}",
                text.chars().take(24).collect::<String>()
            );
        }
    }
}

/// 15쪽: 행 1 의 마지막 조각이 선언 높이의 남은 몫을 차지해, 병합 칸은 첫 문단 한 줄만 싣는다.
#[test]
fn span_row_tail_leaves_one_line_of_merged_cell_on_page_15() {
    let core = core();
    for col in 0..2 {
        let text = cell_text(&core, 15, MERGED_ROW, col)
            .unwrap_or_else(|| panic!("15쪽 병합 칸 열 {col}"));
        assert_eq!(text, "【별표1】중간설계평가표", "15쪽 열 {col}");
    }
}

/// 23쪽: 두 열이 같은 문단 범위를 싣는다(끝 문단까지 같다).
#[test]
fn page_23_columns_carry_the_same_paragraphs() {
    let core = core();
    let left = cell_text(&core, 23, MERGED_ROW, 0).expect("23쪽 열 0");
    let right = cell_text(&core, 23, MERGED_ROW, 1).expect("23쪽 열 1");
    for text in [&left, &right] {
        assert!(
            text.contains("1.지적사항조치") && !text.contains("2.책임건축사역량"),
            "23쪽은 붙임 제목과 «1. 지적사항 조치» 표까지만 싣는다: {:?}",
            text.chars().take(40).collect::<String>()
        );
    }
}

/// 27쪽: 마지막 조각의 글자가 모두 용지 안에 있고, 표의 끝 문단까지 이 쪽에 있다.
#[test]
fn page_27_last_fragment_stays_inside_the_page() {
    let core = core();
    let tree = core.build_page_render_tree(26).expect("렌더 트리");
    let page_bottom = tree.root.bbox.y + tree.root.bbox.height;
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let mut runs = 0;
    for node in &nodes {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            runs += 1;
            assert!(
                node.bbox.y + node.bbox.height <= page_bottom,
                "27쪽 글자 {:?} 가 용지 아래로 넘친다(y={:.1}, 높이={:.1})",
                run.text,
                node.bbox.y,
                node.bbox.height
            );
        }
    }
    assert!(runs > 0, "27쪽 글자 런");
    // 열 0(현행)의 끝 주석은 한/글 2024 Print 27쪽 왼쪽 열의 마지막 줄이다. 열 1(개정안)은 원문이
    // 달라 같은 문구로 끝나지 않으므로 조각의 유무만 본다.
    let left = cell_text(&core, 27, MERGED_ROW, 0).expect("27쪽 병합 칸 열 0");
    assert!(
        left.ends_with("‘해당사항없음’기재"),
        "27쪽 열 0 은 표의 끝 주석까지 싣는다: {:?}",
        left.chars().rev().take(24).collect::<String>()
    );
    assert!(
        cell_text(&core, 27, MERGED_ROW, 1).is_some_and(|text| !text.is_empty()),
        "27쪽 병합 칸 열 1"
    );
    // 병합 칸은 27쪽에서 끝난다 — 28쪽에는 행 2 칸이 없다.
    assert!(
        cell_text(&core, 28, MERGED_ROW, 0).is_none(),
        "28쪽에 병합 칸 조각이 남았다"
    );
}
