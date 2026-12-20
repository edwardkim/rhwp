//! 관계형 검사. 머리 표와 보도 일시 행 및 제목의 순서와 겹침 여부.
//! 주석 갱신 2026-12-13T04:37:17+09:00. 직전 파일 커밋 2026-12-12T18:14:13+09:00 (a9b79d81adef7682c7de40526007bec13cde5e05).
//! 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `moe-grading-standards-2026.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.98485% / fresh WASM 99.98353%.
//! 전 5쪽 최저 Native 99.61550% / fresh WASM 99.18543%.
//! 근거 `mydocs/pr/assets/institution-091/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/moe-grading-standards-2026/`.
//! 같은 문단에 있는 두 표와 다음 제목 표는 보도 일시의 행을 가리지 않아야 한다.
//! 한컴 인쇄본의 표 테두리와 실제 HWPX 개체의 상대 배치를 대조한다.
use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

fn bounds(node: &RenderNode, paragraph: usize, index: usize) -> Option<&BoundingBox> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(paragraph)
            && table.control_index == Some(index)
            && table.cell_context.is_none()
        {
            return Some(&node.bbox);
        }
    }
    node.children
        .iter()
        .find_map(|child| bounds(child, paragraph, index))
}

#[test]
fn release_schedule_clears_the_float_and_precedes_the_title() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/institution-rendering/moe-grading-standards-2026.hwpx"
    ))
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let header = bounds(&tree.root, 1, 0).unwrap();
    let schedule = bounds(&tree.root, 1, 1).unwrap();
    let title = bounds(&tree.root, 2, 0).unwrap();
    assert!(
        schedule.y >= header.y + header.height,
        "{schedule:?} overlaps {header:?}"
    );
    assert!(
        title.y >= schedule.y + schedule.height,
        "{title:?} overlaps {schedule:?}"
    );
}
