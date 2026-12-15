//! [#10189] 관계형·고정형 회귀 — 병합 칸 안의 중첩 표는 저장 개체 프레임이 닫는 행 경계에서
//! 다음 쪽으로 이어지고, 쪽을 넘는 일반 행의 마지막 조각은 선언 높이의 남은 몫을 차지한다.
//!
//! 주석 갱신: 2026-12-12 23:55 KST, 새 파일.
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
//! - 행 14 칸(두 열)의 중첩 표 두 개(11×4, 쪽나눔 «행 단위», 바깥여백 141HU)는 행 경계에서
//!   29~31쪽·34~36쪽으로 나뉜다. 한/글 2024 Print 의 비끝 조각은 칸 안쪽 아래 − 아래 바깥여백 −
//!   100HU(96DPI 707.62px, 바깥 괘선 712.74px)에서 닫히고 그 선을 넘는 끝 행의 빈 띠를 버린다.
//!   34·35쪽 괘선: 행 5 17005→16719HU, 같은 병합 칸(행 5–6, 42695HU)의 행 6 25690→25954HU,
//!   행 7 17135→16851HU, 행 8 은 선언 16698HU 그대로(행 7–8 칸 33550HU < 행 합).
//!
//! 측정: 2026-12-12, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), 전체 39쪽 = PDF 39쪽.
//! - Native 15~38쪽: 15=99.78 16=99.80 17=99.97 18=99.98 19=99.99 20=99.95 21=99.98 22=99.92
//!   23=99.97 24=99.98 25=99.99 26=99.97 27=99.99 28=99.93 29=99.97 30=99.97 31=99.84 32=99.95
//!   33=99.90 34=99.79 35=99.96 36=99.79 37=99.95 38=99.96. 전쪽 최저 98.23(39쪽).
//! - fresh WASM 15~38쪽: 15=99.86 16=99.70 17=99.99 18=99.99 19=100.00 20=99.97 21=100.00
//!   22=99.78 23=99.99 24=99.98 25=100.00 26=99.97 27=99.99 28=99.92 29=99.99 30=99.97 31=99.87
//!   32=99.94 33=99.90 34=99.82 35=99.97 36=99.77 37=99.91 38=99.95. 전쪽 최저 98.27(39쪽).
//! - 수정 전(이 PR 의 #10187 커밋) Native: 15=89.78 16=56.52 18=75.23 23=28.33 27=47.52, 27쪽
//!   마지막 조각이 용지 아래로 507px 넘쳤다. 중첩 표 쪽 프레임 수정 전(c50831cb3a) Native:
//!   29=98.83 30=97.55 34=98.50 35=97.22.
//! - 전체 쪽수는 고정하지 않는다.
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

fn outer_table<'a>(nodes: &[&'a RenderNode], page: u32) -> &'a RenderNode {
    nodes
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
        .copied()
        .unwrap_or_else(|| panic!("{page}쪽 바깥 표"))
}

fn outer_cell<'a>(table: &'a RenderNode, row: u16, col: u16) -> Option<&'a RenderNode> {
    table.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(cell)
            if cell.row == row && cell.col == col)
    })
}

/// 28~38쪽: 행 14~16 블록의 조각은 행 1 의 중간 쪽(2쪽)과 같은 원본 쪽 프레임 끝에서 닫힌다.
#[test]
fn span_block_fragments_close_at_the_page_frame_of_ordinary_row_pages() {
    let core = core();
    let bottom = |page: u32| {
        let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
        let mut nodes = Vec::new();
        walk(&tree.root, &mut nodes);
        let table = outer_table(&nodes, page);
        table.bbox.y + table.bbox.height
    };
    // 2쪽은 행 1 이 저장 되감김으로 쪽 프레임 한 장을 차지하는 쪽이다(#10187 검사 대상).
    let frame_bottom = bottom(2);
    for page in 28..=38 {
        let actual = bottom(page);
        assert!(
            (actual - frame_bottom).abs() <= 0.5,
            "{page}쪽 표 조각 끝 {actual:.2} 은 쪽 프레임 끝 {frame_bottom:.2} 과 같아야 한다"
        );
    }
}

/// 37쪽: 36쪽에서 내용을 다 쓴 행 14–15 병합 칸은 행 15 에 위·아래 안여백 띠만 남기고,
/// 행 16 칸은 그 띠 아래에서, 행 15–16 병합 칸은 조각 머리에서 시작한다.
#[test]
fn exhausted_span_cell_keeps_its_padding_band_before_the_next_row() {
    let core = core();
    let table_model = core.document().sections[0].paragraphs[1]
        .controls
        .iter()
        .find_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("문단 1 의 표");
    let source = table_model
        .cells
        .iter()
        .find(|cell| cell.row == 14 && cell.col == 0)
        .expect("행 14 열 0 칸");
    assert_eq!(source.row_span, 2, "행 14–15 병합 칸");
    // 띠 높이는 저장 칸 높이에서 온다: 행 15–16 칸 − 행 16 칸 = 282HU(이 표의 위·아래 안여백 합).
    let stored = |row: u16, col: u16| {
        table_model
            .cells
            .iter()
            .find(|cell| cell.row == row && cell.col == col)
            .map(|cell| cell.height as i32)
            .expect("저장 칸")
    };
    let band_hu = stored(15, 1) - stored(16, 0);
    assert_eq!(
        band_hu,
        i32::from(table_model.padding.top) + i32::from(table_model.padding.bottom),
        "저장 높이 차 = 표 안여백 띠"
    );
    let band = f64::from(band_hu) * 96.0 / 7200.0;

    let tree = core.build_page_render_tree(36).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let table = outer_table(&nodes, 37);
    let tail = outer_cell(table, 14, 0).expect("37쪽 행 14–15 병합 칸 조각");
    let next = outer_cell(table, 16, 0).expect("37쪽 행 16 칸");
    let right = outer_cell(table, 15, 1).expect("37쪽 행 15–16 병합 칸");
    assert!(
        (tail.bbox.height - band).abs() <= 0.5,
        "병합 칸 조각 높이 {:.2} 는 안여백 띠 {band:.2} 여야 한다",
        tail.bbox.height
    );
    assert!(
        (tail.bbox.y - right.bbox.y).abs() <= 0.5,
        "띠와 오른쪽 병합 칸은 조각 머리에서 함께 시작한다"
    );
    assert!(
        (next.bbox.y - (tail.bbox.y + tail.bbox.height)).abs() <= 0.5,
        "행 16 칸 {:.2} 은 띠 끝 {:.2} 에서 시작해야 한다",
        next.bbox.y,
        tail.bbox.y + tail.bbox.height
    );
    let mut tail_nodes = Vec::new();
    walk(tail, &mut tail_nodes);
    assert!(
        !tail_nodes
            .iter()
            .any(|node| matches!(node.node_type, RenderNodeType::TextRun(_))),
        "띠에는 글자가 없다"
    );
}

const HU_PX: f64 = 96.0 / 7200.0;
/// 행 14 칸의 중첩 표 두 개(문단 순서): 0 = 29~31쪽, 1 = 34~36쪽.
const NESTED_PAGES: [(usize, u32); 2] = [(0, 29), (1, 34)];

fn outer_model(core: &DocumentCore) -> &rhwp::model::table::Table {
    core.document().sections[0].paragraphs[1]
        .controls
        .iter()
        .find_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("문단 1 의 표")
}

/// 바깥 행 14 열 `col` 칸의 `nth` 번째 중첩 표.
fn nested_model(core: &DocumentCore, col: u16, nth: usize) -> &rhwp::model::table::Table {
    outer_model(core)
        .cells
        .iter()
        .find(|cell| cell.row == 14 && cell.col == col)
        .expect("행 14 칸")
        .paragraphs
        .iter()
        .flat_map(|para| para.controls.iter())
        .filter_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .nth(nth)
        .expect("행 14 칸의 중첩 표")
}

/// 쪽 `page` 의 바깥 행 14 열 `col` 칸 상자 `(위, 아래)` 와 그 안 중첩 표의 행 상자들.
fn nested_fragment(
    core: &DocumentCore,
    page: u32,
    col: u16,
) -> ((f64, f64), (f64, f64), Vec<(u16, f64, f64)>) {
    let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let table = outer_table(&nodes, page);
    let cell = outer_cell(table, 14, col).unwrap_or_else(|| panic!("{page}쪽 행 14 열 {col}"));
    let mut inner = Vec::new();
    walk(cell, &mut inner);
    let nested = inner
        .iter()
        .skip(1)
        .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
        .unwrap_or_else(|| panic!("{page}쪽 열 {col} 중첩 표"));
    let rows = nested
        .children
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TableCell(cell) if cell.row_span == 1 => {
                Some((cell.row, node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .collect();
    (
        (cell.bbox.y, cell.bbox.y + cell.bbox.height),
        (nested.bbox.y, nested.bbox.y + nested.bbox.height),
        rows,
    )
}

fn row_box(rows: &[(u16, f64, f64)], row: u16) -> (f64, f64) {
    rows.iter()
        .filter(|(r, _, _)| *r == row)
        .fold((f64::MAX, f64::MIN), |(top, bottom), (_, y0, y1)| {
            (top.min(*y0), bottom.max(*y1))
        })
}

/// 29·30·34·35쪽: 행 경계에서 다음 쪽으로 이어지는 중첩 표 조각은 부모 칸 안쪽 아래에서
/// 표 아래 바깥여백과 조각 inset(100HU)을 뺀 자리에서 닫힌다(한/글 2024 Print 707.62px,
/// 바깥 괘선 712.74px). 끝 행의 빈 띠는 그 선에서 잘린다.
#[test]
fn nested_row_fragment_closes_at_the_page_frame_inside_the_parent_cell() {
    let core = core();
    let pad_bottom = f64::from(outer_model(&core).padding.bottom) * HU_PX;
    for (nth, first_page) in NESTED_PAGES {
        for page in [first_page, first_page + 1] {
            for col in 0..2 {
                let child = nested_model(&core, col, nth);
                let (cell, nested, rows) = nested_fragment(&core, page, col);
                let expected =
                    cell.1 - pad_bottom - (f64::from(child.outer_margin_bottom) + 100.0) * HU_PX;
                assert!(
                    (nested.1 - expected).abs() <= 0.5,
                    "{page}쪽 열 {col} 중첩 표 조각 끝 {:.2} 은 쪽 프레임 {expected:.2} 이어야 한다",
                    nested.1
                );
                let last = rows.iter().map(|(row, _, _)| *row).max().expect("중첩 행");
                assert!(
                    row_box(&rows, last).1 <= expected + 0.5,
                    "{page}쪽 열 {col} 끝 행 {last} 은 쪽 프레임 안에서 닫힌다"
                );
            }
        }
    }
}

/// 병합 칸은 쪽을 넘어도 선언 높이를 지킨다. 앞 쪽이 쪽 프레임에서 줄인 행 5 의 몫은
/// 같은 병합 칸의 행 6 이 이어받고(한/글 2024 Print: 행 5 17005→16719HU, 행 6 25690→25954HU),
/// 행 합이 이미 선언 높이를 넘는 행 7–8 병합 칸의 행 8 은 선언 높이 그대로다.
#[test]
fn nested_span_cell_keeps_its_declared_height_across_the_page_frame() {
    let core = core();
    for (nth, first_page) in NESTED_PAGES {
        for col in 0..2 {
            let child = nested_model(&core, col, nth);
            let declared = |row: u16, span: u16| {
                child
                    .cells
                    .iter()
                    .filter(|cell| cell.row == row && cell.row_span == span)
                    .map(|cell| f64::from(cell.height) * HU_PX)
                    .fold(0.0f64, f64::max)
            };
            let box_height = |page: u32, row: u16| {
                let (_, _, rows) = nested_fragment(&core, page, col);
                let (top, bottom) = row_box(&rows, row);
                assert!(bottom > top, "{page}쪽 열 {col} 중첩 행 {row}");
                bottom - top
            };
            let (row5, row6) = (box_height(first_page, 5), box_height(first_page + 1, 6));
            assert!(
                row5 + 2.0 < declared(5, 1),
                "{first_page}쪽 열 {col} 행 5 상자 {row5:.2} 는 선언 {:.2} 보다 작게 닫힌다",
                declared(5, 1)
            );
            assert!(
                (row5 + row6 - declared(5, 2)).abs() <= 0.5,
                "열 {col} 행 5–6 병합 칸 조각 합 {:.2} 은 선언 {:.2} 이다",
                row5 + row6,
                declared(5, 2)
            );
            let (row7, row8) = (box_height(first_page + 1, 7), box_height(first_page + 2, 8));
            assert!(
                row7 + row8 + 0.5 >= declared(7, 2),
                "열 {col} 행 7–8 병합 칸 조각 합 {:.2} 은 선언 {:.2} 이상이다",
                row7 + row8,
                declared(7, 2)
            );
            assert!(
                (row8 - declared(8, 1)).abs() <= 0.5,
                "열 {col} 행 8 상자 {row8:.2} 는 선언 {:.2} 그대로다",
                declared(8, 1)
            );
        }
    }
}
