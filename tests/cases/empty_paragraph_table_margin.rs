//! 관계형 검사. 빈 문단의 표 위 여백을 없앴을 때 원본 여백과 이동량 비교.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T11:37:01+09:00 (1a30550a26cba71f08c8b3d41dc9c60baa2cea89).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-13, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `school-software-table.hwpx` (`moe-school-software-brief-2025` 원본 6쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.73003% / fresh WASM 99.11034%.
//! 전 1쪽 최저 Native 99.73003% / fresh WASM 99.11034%.
//! 당시 근거 `1a30550a26c:mydocs/pr/assets/institution-098/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/school-software-table/`.
//! 시각 수치는 발췌본의 결과다. 위 여백을 없앤 대조본은 이동량 검사에만 쓴다.
//! 표의 위쪽 외부 여백만 바꿨을 때 빈 문단 줄 아래에서 본체가 이동하는 양을 검사한다.
use rhwp::{
    model::control::Control,
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn table_y(node: &RenderNode) -> Option<f64> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(1)
            && table.control_index == Some(0)
            && table.cell_context.is_none()
        {
            return Some(node.bbox.y);
        }
    }
    node.children.iter().find_map(table_y)
}

#[test]
fn empty_anchor_line_does_not_consume_the_table_outer_margin() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/institution-rendering/school-software-table.hwpx"
    ))
    .unwrap();
    let mut document = core.document().clone();
    let para = &mut document.sections[0].paragraphs[1];
    assert!(para.text.is_empty());
    let Control::Table(table) = &mut para.controls[0] else {
        panic!("expected a table on the empty anchor");
    };
    let inset = table.outer_margin_top;
    assert!(inset > 0);
    let original_y = table_y(&core.build_page_render_tree(0).unwrap().root).unwrap();
    table.outer_margin_top = 0;
    core.set_document(document);
    let flush_y = table_y(&core.build_page_render_tree(0).unwrap().root).unwrap();
    // HWPUNIT 한 인치는 7200이고 기본 출력 해상도는 96 DPI이다.
    let expected_shift = f64::from(inset) * 96.0 / 7200.0;
    assert!(
        (original_y - flush_y - expected_shift).abs() < 1.0 / 75.0,
        "original={original_y}, no margin={flush_y}, inset={inset}"
    );
}
