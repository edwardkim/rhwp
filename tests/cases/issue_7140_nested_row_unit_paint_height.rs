//! 관계형 검사. [#7140] 중첩 행의 점유 높이와 반복 머리행의 끝선을 대조한다.
//! 주석 갱신 2026-12-27 02:37 KST. 직전 파일 변경 2026-10-13T20:21:44+09:00 4a5f9feb066f01f0367eaec3377a2d41583cfef4.
//! 2026-12-27 한컴 2024 Hancom PDF와 96 DPI Visual Sweep으로 비교했다.
//! 기준은 색상 경계 보정 전 2px 이웃 silhouette_raw_match_percent, Native / fresh WASM 순서다.
//! 원본 table_giant_cell_overfill.hwp의 전체 48쪽 중 최저 39쪽 98.25% / 98.25%.
//! 19쪽 100.00% / 100.00%, 44쪽 99.82% / 99.80%.
//! 증거 mydocs/pr/assets/integration_10879_10902_20261227/controls.tsv의 giant 행.
//!
//! HWPX 원본의 쪽수·행 점유 검사는 #7445 하위 이슈 #7812로 이관했다.
//! 원문은 mydocs/pr/assets/issue7445/giant-regression-scope-20261011/에 보존한다.
//! 별도 HWP 저장본의 기존 검사는 계속 실행한다.

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::diagnostics::layout_anomaly::{scan_page, AnomalyOptions};
use rhwp::document_core::DocumentCore;

/// 이관된 HWPX와 구분한 별도 HWP 원본.
const SAMPLES: [&str; 1] = ["samples/task1718/table_giant_cell_overfill.hwp"];

/// `pi324` 가 조각으로 놓이는 쪽(0 기준).
const NESTED_TABLE_PAGE: u32 = 18;

fn open(rel: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("open {rel}: {e:?}"))
}

#[test]
fn nested_row_units_reserve_painted_height() {
    for rel in SAMPLES {
        let core = open(rel);
        let page_count = core.page_count();
        assert!(
            page_count > NESTED_TABLE_PAGE,
            "{rel}: {page_count}쪽 — 시험 대상 쪽이 없다"
        );
        let tree = core
            .build_page_render_tree(NESTED_TABLE_PAGE)
            .unwrap_or_else(|e| panic!("{rel}: render tree: {e:?}"));
        let opts = AnomalyOptions::default();
        let page = scan_page(NESTED_TABLE_PAGE, &tree.root, page_count, &opts);

        assert!(
            page.empty_page.is_none(),
            "{rel}: {}쪽이 비었다 — 시험 설정 오류",
            NESTED_TABLE_PAGE + 1
        );
        let over: Vec<String> = page
            .overflow
            .iter()
            .filter(|o| o.over_bottom > opts.overflow_tolerance_px)
            .map(|o| format!("{} +{:.2}px", o.path, o.over_bottom))
            .collect();
        assert!(
            over.is_empty(),
            "{rel}: {}쪽 표 조각이 본문 바닥을 넘는다 {over:?} — #7140 회귀. 중첩 표 행 \
             유닛이 내용 높이만 세면 선언까지 늘어난 마지막 행(29.8→54.1px)이 예산에서 \
             빠져 수정 전처럼 +3.95px 넘친다.",
            NESTED_TABLE_PAGE + 1
        );
    }
}

#[test]
fn repeated_header_fragment_keeps_the_closing_line_advance() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn fragment(node: &RenderNode, parent: Option<f64>) -> Option<(f64, f64)> {
        let mut enclosing = parent;
        if let RenderNodeType::Table(t) = &node.node_type {
            let bottom = node.bbox.y + node.bbox.height;
            if t.row_count == 26 && t.col_count == 9 {
                return Some((bottom, parent?));
            }
            enclosing = Some(bottom);
        }
        node.children.iter().find_map(|c| fragment(c, enclosing))
    }

    let core = open(SAMPLES[0]);
    let tree = core.build_page_render_tree(43).expect("44쪽 렌더 트리");
    let (inner, outer) = fragment(&tree.root, None).expect("반복 머리행이 있는 중첩 표");
    // 같은 조각의 안쪽 괘선과 이를 감싼 한 칸 표의 끝을 대조한다.
    // 저장된 마지막 줄 간격을 버리면 두 선 사이에 빈 띠가 생긴다.
    assert!((outer - inner).abs() <= 1.0, "내부 {inner}, 외부 {outer}");
}
