//! 고정형 — 한양중고딕(HFT) 글자모양의 글머리표 「⦁」(U+2981)는 전각으로 전진한다. 쪽수 검사도 고정형이다.
//! 주석 갱신: 2026-12-02T07:10:00+09:00 (처음 작성)
//!
//! 입력: `samples/issue7198/156403546_negative_spacing_host_after_table.hwp` (기존 fixture, 21쪽).
//! 문단 22의 1×1 표 칸 문단 4 「⦁ 내부자료에 의하면, …」 — 「⦁ 」는 한양중고딕 13pt·자간 −5%.
//! 기준: `samples/issue7198/156403546_negative_spacing_host_after_table-2020.pdf` — 한/글 2020
//! 11.0.0.9172 Hancom PDF Print, 21쪽. 3쪽 글줄에서 「⦁」 원점 102.50px, 빈칸 원점 118.98px,
//! 「내」 원점 127.45px(96 DPI) — 「⦁」 전진 16.47px = 17.33 × 0.95(전각 × 자간), 「⦁」에서 「내」까지 24.95px.
//! 수정 전: 폭 표에 없는 기호라 반각(8.67px)으로 재어 「내」가 17.6px 뒤에서 시작했고 줄 전체가 어긋났다
//! (3쪽 Native 99.10).
//!
//! 측정: 2026-12-02, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent, 96 DPI,
//! compat 2022. 측정 소스는 `2b842312f6` 위의 이 변경(커밋 전 작업 트리).
//! - Native: 3쪽 99.86 (전 21쪽 최저 99.37, 7쪽).
//! - fresh WASM: 3쪽 99.97 (전 21쪽 최저 99.46, 7쪽).
//! - 3쪽의 독립 좌표는 두 경로 모두 98% 이상이고 한/글 Print 와 같은 배율로 확대 판독해 ±2px 로 고정한다.
//! - 정식 증거: `mydocs/pr/assets/issue_9479/followup/split_host_tail/{native,wasm}/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue7198/156403546_negative_spacing_host_after_table.hwp";
const HANCOM_PAGES: u32 = 21;
/// 한/글 Print 3쪽: 「⦁」 원점에서 「내」 원점까지(px, 96 DPI).
const HANCOM_BULLET_TO_TEXT_PX: f64 = 24.95;

fn runs<'a>(node: &'a RenderNode, out: &mut Vec<(&'a str, f64, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push((run.text.as_str(), node.bbox.x, node.bbox.y));
    }
    for child in &node.children {
        runs(child, out);
    }
}

#[test]
fn hft_symbol_bullet_advances_a_full_em() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).expect("fixture");
    let mut core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    let tree = core.build_page_render_tree(2).expect("3쪽 render tree");
    let mut all = Vec::new();
    runs(&tree.root, &mut all);
    let (_, text_x, text_y) = *all
        .iter()
        .find(|(text, _, _)| text.starts_with("내부자료에 의하면"))
        .expect("글머리표 뒤 글");
    let (_, bullet_x, _) = *all
        .iter()
        .find(|(text, _, y)| text.starts_with('\u{2981}') && (y - text_y).abs() < 0.5)
        .expect("같은 줄의 글머리표");
    assert!(
        ((text_x - bullet_x) - HANCOM_BULLET_TO_TEXT_PX).abs() <= 2.0,
        "「⦁」에서 「내」까지 {:.2}px 는 한/글 Print {HANCOM_BULLET_TO_TEXT_PX:.2}px (±2)",
        text_x - bullet_x
    );
}
