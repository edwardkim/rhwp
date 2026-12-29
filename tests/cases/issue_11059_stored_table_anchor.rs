//! 관계형·고정형. 표의 저장 앵커가 본문의 다음 표와 칸 안의 중첩 표에 주는 영향(#11059).
//! 주석 갱신 2026-12-30 03:51 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! 19439119 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 20099207 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 20261189 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 3184241 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/11059/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/11059.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn first_page(path: &str) -> RenderNode {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let doc =
        DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기");
    assert_eq!(doc.page_count(), 1);
    doc.build_page_render_tree(0).expect("첫 쪽 배치").root
}

fn find(node: &RenderNode, test: impl Fn(&RenderNodeType) -> bool + Copy) -> Option<&RenderNode> {
    if test(&node.node_type) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, test))
}

fn table(page: &RenderNode, pi: usize, ci: usize) -> &RenderNode {
    find(page, |node| {
        matches!(node, RenderNodeType::Table(t)
            if t.para_index == Some(pi) && t.control_index == Some(ci))
    })
    .expect("표 배치")
}

fn near(y: f64, expected: f64) {
    assert!(
        (y - expected).abs() <= 2.0,
        "실제 {y:.2} px, 한컴 {expected:.2} px"
    );
}

#[test]
fn zero_width_anchor_sits_beside_the_square_table() {
    let page = first_page("samples/issue11059/20261189.hwp");
    let right = &table(&page, 10, 7).bbox;
    let left = &table(&page, 11, 0).bbox;
    assert!(left.x + left.width < right.x);
    near(left.y, 400.4);
    near(right.y, 400.8);
}

#[test]
fn paper_overlay_keeps_the_line_after_the_table() {
    let page = first_page("samples/issue11059/20099207.hwp");
    let form = &table(&page, 5, 0).bbox;
    let confirmation = find(&page, |node| {
        matches!(node, RenderNodeType::TextRun(t) if t.para_index == Some(6) && t.text.contains("상기"))
    })
    .expect("확인 문장");
    near(form.y + form.height, 876.2);
    // 저장된 확인 문단 시작 62,465 HU에 본문 원점 75.6 px를 더한다.
    near(confirmation.bbox.y, 75.6 + 62465.0 / 75.0);
}

#[test]
fn absorbed_anchor_does_not_expand_its_row() {
    let page = first_page("samples/issue11059/19439119.hwpx");
    let form = table(&page, 1, 0);
    for (row, y, end) in [(5, 273.8, 320.9), (9, 429.9, 478.0)] {
        let cell = find(
            form,
            |node| matches!(node, RenderNodeType::TableCell(c) if c.row == row && c.col == 3),
        )
        .expect("주민등록번호 칸");
        near(cell.bbox.y, y);
        near(cell.bbox.y + cell.bbox.height, end);
        let inner = &table(cell, 0, 0).bbox;
        assert!(inner.y >= cell.bbox.y && inner.y + inner.height <= cell.bbox.y + cell.bbox.height);
    }
}

#[test]
fn negative_offset_preserves_the_line_between_nested_tables() {
    let page = first_page("samples/issue5712/3184241_medical_exam_equipment.hwpx");
    let upper = &table(&page, 0, 0).bbox;
    let equipment = table(&page, 0, 1);
    // 소제목은 두 번째 표의 선 없는 첫 행에 놓인다. 처음 보이는 선은 다음 행의 위끝이다.
    let header = find(
        equipment,
        |node| matches!(node, RenderNodeType::TableCell(cell) if cell.row == 1 && cell.col == 0),
    )
    .expect("두 번째 표의 열 제목 행");
    near(upper.y + upper.height, 648.4);
    near(header.bbox.y, 699.6);
    let title = find(
        equipment,
        |node| matches!(node, RenderNodeType::TextRun(t) if t.text.contains("소모성")),
    )
    .expect("두 표 사이 소제목");
    assert!(upper.y + upper.height <= title.bbox.y);
    assert!(title.bbox.y + title.bbox.height <= header.bbox.y);
}
