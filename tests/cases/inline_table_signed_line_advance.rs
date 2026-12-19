//! 관계형·고정형 검사. 저장 줄의 음수 간격과 연속 표의 상대 위치 및 전체 1쪽.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T08:39:34+09:00 (70330784e177b5dbdbfdbf8647633544c71c3b06).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `apec-title.hwpx` (`moe-asia-pacific-2026` 원본 1쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.96673% / fresh WASM 99.96658%.
//! 전 1쪽 최저 Native 99.96673% / fresh WASM 99.96658%.
//! 당시 근거 `70330784e17:mydocs/pr/assets/institution-082/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/apec-title/`.
//! 연속된 표의 소유 문단과 원본에 저장된 마지막 줄에서 다음 줄까지의 거리.
//! 독립 한컴 2020 Print에서 APEC 제목 표는 직전 표 바로 아래에 놓인다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::RenderNodeType;
use rhwp::renderer::{px_to_hwpunit, DEFAULT_DPI};
use rhwp::DocumentCore;

#[test]
fn next_title_table_preserves_signed_advance_of_previous_table_line() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/institution-rendering/apec-title.hwpx"
    ))
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), 1);
    let tree = core.build_page_render_tree(0).unwrap();
    let tables: Vec<_> = tree
        .root
        .children
        .iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .flat_map(|body| &body.children)
        .flat_map(|column| &column.children)
        .filter_map(|n| match &n.node_type {
            RenderNodeType::Table(t) => Some((t.para_index, t.control_index, n.bbox.y)),
            _ => None,
        })
        .collect();
    let [(Some(2), Some(0), first), (Some(2), Some(1), previous), (Some(3), Some(0), title)] =
        tables.as_slice()
    else {
        panic!("연속된 표 두 개와 다음 문단의 제목 표가 필요하다")
    };
    assert!(first < previous && previous < title);

    let paragraphs = &core.document().sections[0].paragraphs;
    let last = paragraphs[2].line_segs.last().unwrap();
    let next = paragraphs[3].line_segs.first().unwrap();
    let advance = last.line_height + last.line_spacing;
    assert!(last.line_spacing < 0);
    assert_eq!(next.vertical_pos - last.vertical_pos, advance);
    // 두 표의 위 바깥 여백이 같아 윗변 사이 거리는 원본 줄 전진과 같다.
    assert!(
        (px_to_hwpunit(*title - *previous, DEFAULT_DPI) - advance).abs() <= 1,
        "직전 표의 바닥까지 전진하면 음수 줄 간격이 사라진다"
    );
}
