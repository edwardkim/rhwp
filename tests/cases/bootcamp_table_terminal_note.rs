//! 관계형·고정형 검사. 마지막 대학과 안내 문구의 순서·소속 및 전체 8쪽.
//! 주석 갱신 2026-12-13T04:28:14+09:00. 직전 파일 커밋 2026-12-12T18:13:52+09:00 (3f5ff97cd7a9cb0a9af9a674f42a6580bdddf614).
//! 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-12.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `moe-talent-bootcamp-2026.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 8쪽 Native 99.88266% / fresh WASM 99.28284%.
//! 전 8쪽 최저 Native 99.70145% / fresh WASM 99.14425%.
//! 근거 `mydocs/pr/assets/institution-081/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/moe-talent-bootcamp-2026/`.
//! 2027년 부트캠프 사업 개요 끝의 안내 문구는 마지막 대학과 같은 쪽에 있다.
//! 원본과 한컴 2020 Print의 대응은 institution-081 인쇄 영수증에 보관한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn visible_text(node: &RenderNode, text: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        text.extend(run.display_or_text().chars().filter(|c| !c.is_whitespace()));
    }
    for child in &node.children {
        visible_text(child, text);
    }
}

#[test]
fn trailing_blank_cell_keeps_bootcamp_note_with_last_entry() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/institution-rendering/moe-talent-bootcamp-2026.hwpx"
    ))
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), 8, "안내 행만 담은 아홉째 쪽이 생겼다");

    let tree = core.build_page_render_tree(7).unwrap();
    let table = tree.root.children.iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .flat_map(|body| &body.children)
        .flat_map(|column| &column.children)
        .find(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.row_count == 42 && t.col_count == 6))
        .expect("마지막 대학과 안내 문구를 담은 표");
    let mut text = String::new();
    visible_text(table, &mut text);
    let (entries, _) = text
        .split_once("※대학명,가나다순")
        .expect("마지막 안내 문구");
    assert!(
        entries.contains("한양여대"),
        "마지막 대학이 안내 문구에 앞서야 한다"
    );
    assert_eq!(text.matches("※대학명,가나다순").count(), 1);
}
