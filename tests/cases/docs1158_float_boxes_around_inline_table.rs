//! 고정형·관계형 조판 회귀. 자리차지 표, 글자처럼 취급한 표, 자리차지 표가 차례로 놓인 HWPX 첫 쪽의
//! 표 위치와 뒤 본문의 순서를 검사한다.
//! 주석 갱신 2026-12-25 21:52 KST. 고정 좌표는 한글 2020 인쇄본의 표 괘선이고, 나머지는 원본 저장 줄 위치다.
//! 측정 2026-12-25, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020
//! Print PDF `pdf/docs1158/156752799-2020.pdf`와 전쪽 대조(Native / fresh WASM):
//! - 1쪽 100.00% / 100.00%, 전체 6쪽(PDF 6쪽), 전쪽 최저 4쪽 98.72% / 98.72%
//!
//! 증거는 `mydocs/pr/assets/docs1158/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/docs1158/156752799.hwpx";
/// 한글 2020 인쇄본 1쪽의 표 위·아래 괘선(96 DPI px): 머리 상자, 제목 상자.
const PRINTED: [(usize, f64, f64); 2] = [(0, 98.13, 137.93), (2, 224.71, 426.41)];

fn open() -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap()
}

/// 첫 쪽 본문 표의 (문단, 위끝, 아래끝).
fn tables(core: &DocumentCore) -> Vec<(usize, f64, f64)> {
    fn walk(node: &RenderNode, out: &mut Vec<(usize, f64, f64)>) {
        if let RenderNodeType::Table(table) = &node.node_type {
            if let (Some(pi), None) = (table.para_index, &table.cell_context) {
                out.push((pi, node.bbox.y, node.bbox.y + node.bbox.height));
            }
            return;
        }
        node.children.iter().for_each(|child| walk(child, out));
    }
    let mut out = Vec::new();
    walk(&core.build_page_render_tree(0).unwrap().root, &mut out);
    out
}

/// 첫 쪽에서 본문 문단 `pi`의 첫 글줄 위끝.
fn line_top(core: &DocumentCore, pi: usize) -> f64 {
    fn walk(node: &RenderNode, pi: usize) -> Option<f64> {
        match &node.node_type {
            RenderNodeType::Table(_) => None,
            RenderNodeType::TextLine(line) if line.para_index == Some(pi) => Some(node.bbox.y),
            _ => node.children.iter().find_map(|child| walk(child, pi)),
        }
    }
    walk(&core.build_page_render_tree(0).unwrap().root, pi).expect("본문 글줄")
}

fn table_at(core: &DocumentCore, pi: usize) -> (f64, f64) {
    let found = tables(core).into_iter().find(|table| table.0 == pi);
    let (_, top, bottom) = found.unwrap_or_else(|| panic!("문단 {pi} 표"));
    (top, bottom)
}

/// 머리 상자의 빈 앵커 줄이 바로 뒤 글자처럼 취급한 표를 밀어내고, 제목 상자는 바깥 위 여백만큼
/// 내려 그린다. 표 셋과 뒤 본문은 겹치지 않고 원본 순서대로 놓인다.
#[test]
fn docs1158_first_page_boxes_match_the_print() {
    let core = open();
    assert_eq!(core.page_count(), 6);
    for (pi, top, bottom) in PRINTED {
        let actual = table_at(&core, pi);
        assert!(
            (actual.0 - top).abs() <= 2.0 && (actual.1 - bottom).abs() <= 2.0,
            "문단 {pi}: {actual:?}, 인쇄 {top}~{bottom}"
        );
    }
    let boxes = tables(&core);
    assert_eq!(boxes.iter().map(|b| b.0).collect::<Vec<_>>(), [0, 1, 2]);
    assert!(boxes.windows(2).all(|pair| pair[0].2 <= pair[1].1));
    assert!(boxes[2].2 <= line_top(&core, 3));
}

/// 본문 첫 줄들은 원본에 저장된 줄 위치와 같은 간격으로 놓인다.
#[test]
fn docs1158_body_lines_keep_the_stored_distance_from_the_first_box() {
    let core = open();
    let paragraphs = &core.document().sections[0].paragraphs;
    let Control::Table(first) = paragraphs[0]
        .controls
        .iter()
        .find(|control| matches!(control, Control::Table(_)))
        .unwrap()
    else {
        unreachable!()
    };
    // 첫 상자의 위 괘선은 본문 위끝에서 바깥 위 여백만큼 아래다.
    let body = table_at(&core, 0).0 - f64::from(first.outer_margin_top) / 75.0;
    for pi in 3..=8 {
        let stored = body + f64::from(paragraphs[pi].line_segs[0].vertical_pos) / 75.0;
        let actual = line_top(&core, pi);
        assert!(
            (actual - stored).abs() <= 1.0,
            "문단 {pi}: {actual} / {stored}"
        );
    }
}

/// 다른 문단을 편집해도 앞에 있는 상자는 움직이지 않는다.
#[test]
fn docs1158_editing_later_text_does_not_move_the_boxes() {
    let mut core = open();
    let before = tables(&core);
    core.insert_text_native(0, 8, 0, "덧붙임 ").unwrap();
    for (old, new) in before.iter().zip(tables(&core)) {
        assert_eq!(old.0, new.0);
        assert!((old.1 - new.1).abs() <= 0.1, "{old:?} -> {new:?}");
    }
}
