//! 검사 유형 관계형·고정형. 어울림 표와 다음 행의 순서, 전체 쪽수와 인쇄본의 문단·표·행 좌표를 검사한다.
//! 주석 갱신 2026-12-26T23:28:34+09:00.
//! 직전 파일 변경 2026-12-26T19:20:32+09:00 (`525025bf70e11dea8e56ce5425d04d2297a2d745`).
//! 2026-12-26 측정. 96 DPI, PDFium, 색상 경계 보정 전 2px 이웃 raw 실루엣 일치율.
//! 원본 `samples/issue-6271-rowbreak-float-tail-line.hwp`.
//! 독립 인쇄본 `pdf/integration_10838_10875_20261226/issue-6271-rowbreak-float-tail-line-2024.pdf`.
//! 1쪽 Native 99.50% / fresh WASM 99.51%.
//! 전체 1쪽 최저 Native 99.50%(1쪽) / fresh WASM 99.51%(1쪽).
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/tail/native/silhouette.tsv`.
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/tail/wasm/silhouette.tsv`.
//!
#![cfg(not(target_arch = "wasm32"))]

//! [#6271] RowBreak 자리차지 표의 꼬리 줄 vpos snap 이 표 배치를 깨뜨리던 결함의
//! 회귀 시험.
//!
//! 표본(`issue-6271-rowbreak-float-tail-line.hwp`, 실문서에서 텍스트·이미지를 전부
//! 더미로 치환한 합성본)은 문단 하나에 자리차지(TopAndBottom)·vert=Para·RowBreak
//! 3행 표(선언 1041.6px, 본문 가용 1099.9px 이내)와 표 아래 꼬리 줄·글자취급 그림이
//! 함께 앵커돼 있고, host 문단의 단일 lineseg vpos 는 표 **아래** 꼬리 줄 위치다.
//!
//! 종전에는 그 vpos 로 표 배치 **전에** 흐름을 snap 해 페이지가 소진됐고
//! (whole-fit 실패 → 머리 행 조각만 1쪽, 본체는 2쪽), 꼬리 줄에 형제 예약 높이가
//! 이중 가산돼 tac 그림이 쪽 밖(y≈2113px > 단 하단 1115px)에 그려져 소실됐다.
//! 한글 기대: 1쪽 + 그림은 쪽 하단(y≈1064px).

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue-6271-rowbreak-float-tail-line.hwp";

fn image_ys(node: &RenderNode, out: &mut Vec<f64>) {
    if let RenderNodeType::Image(_) = &node.node_type {
        out.push(node.bbox.y);
    }
    for child in &node.children {
        image_ys(child, out);
    }
}

#[test]
fn rowbreak_float_with_tail_line_stays_on_one_page() {
    let bytes = std::fs::read(SAMPLE).expect("read sample");
    let core = DocumentCore::from_bytes(&bytes).expect("parse");
    assert_eq!(
        core.page_count(),
        1,
        "선언높이가 본문에 들어가는 RowBreak 자리차지 표는 1쪽에 통째로 배치돼야 한다"
    );
}

#[test]
fn tail_tac_picture_stays_inside_page_body() {
    let bytes = std::fs::read(SAMPLE).expect("read sample");
    let core = DocumentCore::from_bytes(&bytes).expect("parse");
    let tree = core.build_page_render_tree(0).expect("render page 1");
    let mut ys = Vec::new();
    image_ys(&tree.root, &mut ys);
    assert!(!ys.is_empty(), "꼬리 tac 그림이 렌더 트리에 있어야 한다");
    for y in ys {
        assert!(
            y < 1115.0,
            "tac 그림은 본문 하단(1115px) 안에 있어야 한다 — 실측 y={y:.1}"
        );
    }
}

#[test]
fn square_nested_table_respects_paragraph_margins_and_reserves_its_bottom() {
    fn find(node: &RenderNode, pred: fn(&RenderNodeType) -> bool) -> Option<&RenderNode> {
        if pred(&node.node_type) {
            return Some(node);
        }
        node.children.iter().find_map(|child| find(child, pred))
    }

    let core = DocumentCore::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let root = &tree.root;
    let title = find(
        root,
        |n| matches!(n, RenderNodeType::TextRun(t) if t.text.starts_with("뫼뮅")),
    )
    .unwrap();
    let inline = find(
        root,
        |n| matches!(n, RenderNodeType::Table(t) if t.row_count == 6 && t.col_count == 3),
    )
    .unwrap();
    let square = find(
        root,
        |n| matches!(n, RenderNodeType::Table(t) if t.row_count == 2 && t.col_count == 4),
    )
    .unwrap();
    let next = find(root, |n| {
        matches!(n, RenderNodeType::TableCell(c) if c.row == 2 && c.col == 1 && c.col_span == 2)
    })
    .unwrap();

    // 한컴 2024 인쇄본의 96dpi 좌표. 같은 칸의 글자처럼 취급하는 표는 그대로 둔다.
    for (label, actual, expected) in [
        ("문단 시작", title.bbox.x, 55.2),
        ("인라인 표", inline.bbox.x, 52.3),
        ("어울림 표", square.bbox.x, 58.2),
        ("다음 행", next.bbox.y, 566.9),
    ] {
        assert!(
            (actual - expected).abs() <= 2.0,
            "{label}: {actual} != {expected}"
        );
    }
    assert!(square.bbox.y + square.bbox.height < next.bbox.y);
}
