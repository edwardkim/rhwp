//! 고정형 — #7195의 #552 지문 박스 위 간격 복구 검사.
//! 주석 갱신: 2026-12-18T10:51:04+09:00 (기존 제외 계약 재검증).
//! `pdf/issue7642-exam-print/exam-01-21_언어_기출_편집가능본-hwp-print-2020.pdf`의
//! 2쪽 독립 한컴 2020 Print에서 175.362976−168.887985pt = 8.63332px(96dpi).
//! 동일 원본 Native 99.90%, fresh WASM 99.80%; 실제 render tree 간격 양쪽 9.2px.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn nodes<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        nodes(child, out);
    }
}

#[test]
fn passage_box_preserves_the_print_gap_below_question_header() {
    let bytes = std::fs::read("samples/21_언어_기출_편집가능본.hwp").expect("시험지 원본");
    let doc = DocumentCore::from_bytes(&bytes).expect("원본 열기");
    let tree = doc.build_page_render_tree(1).expect("물리 2쪽");
    let mut all = Vec::new();
    nodes(&tree.root, &mut all);
    let header = all
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run)
            if run.para_index == Some(44) && run.text == "[")
        })
        .expect("[4~6] 지문 머리글");
    let header_bottom = header.bbox.y + header.bbox.height;
    let top = all
        .iter()
        .filter(|node| {
            matches!(&node.node_type, RenderNodeType::Line(line) if (line.y1-line.y2).abs() < 0.1)
                && (node.bbox.x - header.bbox.x).abs() < 1.0
                && node.bbox.width > 300.0
                && node.bbox.y > header.bbox.y
        })
        .min_by(|a, b| a.bbox.y.total_cmp(&b.bbox.y))
        .expect("지문 박스 위 가로선");
    let gap = top.bbox.y - header_bottom;
    assert!(
        (gap - 8.63332).abs() <= 1.0,
        "한컴 인쇄 간격 8.63332px ±1px, 실제 {gap:.3}px"
    );
}
