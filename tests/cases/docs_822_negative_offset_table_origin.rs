//! 관계형·고정형. 문서 #822의 쪽 첫머리에 있고 세로 오프셋이 음수인 표 다음에 본문이 시작하는 자리를 검사한다.
//! 주석 갱신 2027-01-01T01:08:27+09:00
//! 관계형은 표와 다음 줄의 순서·저장된 줄 간격이고, 고정형은 한글 2020 인쇄본의 첫 줄과 끝 줄 기준선(±2px)이다.
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 기준 pdf/docs822/farmer-allowance-satisfaction-2020.pdf(한글 2020 11.0.0.9172 Print), 전체 2쪽(원본과 같음).
//!   Native / fresh WASM: 1쪽 99.79 / 100.00, 2쪽 98.56 / 98.59.
//!   전쪽 최저 Native 98.56(2쪽), fresh WASM 98.59(2쪽).
//! 입력은 농어민 공익수당 보고서 65~66쪽의 문단을 저장 줄 정보까지 그대로 잘라 낸 HWPX다.
//! 증거: mydocs/pr/assets/issue_822_negative_offset_table/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 표 아래 빈 줄, 그 뒤 본문 첫 문단과 마지막 문단의 번호.
const BLANK: usize = 17;
const FIRST: usize = 18;
const LAST: usize = 24;

fn collect<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    node.children.iter().for_each(|child| collect(child, out));
}

#[test]
fn docs_822_text_after_a_negative_offset_table_keeps_its_stored_line() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/docs822/farmer-allowance-satisfaction.hwpx");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 2, "한글 2020 인쇄본의 쪽수");

    let tree = core.build_page_render_tree(1).expect("render tree");
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let table = nodes
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
        .expect("그림 표");
    let table_bottom = table.bbox.y + table.bbox.height;
    // 문단의 줄마다 (위끝, 기준선).
    let lines = |para: usize| -> Vec<(f64, f64)> {
        nodes
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextLine(line) if line.para_index == Some(para) => {
                    Some((node.bbox.y, node.bbox.y + line.baseline))
                }
                _ => None,
            })
            .collect()
    };

    let blank = lines(BLANK)[0].0;
    assert!(
        blank >= table_bottom,
        "표 아래 빈 줄 {blank:.2}이 표 끝 {table_bottom:.2}보다 위에 있다"
    );
    // 저장 줄 위치 20943과 23013HU(빈 줄과 본문 첫 줄).
    let first = lines(FIRST)[0];
    assert!((first.0 - blank - (23013.0 - 20943.0) / 75.0).abs() < 0.5);

    let last = *lines(LAST).last().expect("마지막 문단의 줄");
    for (name, actual, print) in [("첫 줄", first.1, 451.67), ("끝 줄", last.1, 944.41)] {
        assert!(
            (actual - print).abs() <= 2.0,
            "본문 {name} 기준선 {actual:.2}, 한글 {print:.2}"
        );
    }
}
