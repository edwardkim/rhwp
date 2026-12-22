//! 관계형 검사. 분할한 표와 이월할 형제 표 사이에서 앵커 줄과 제목의 순서를 보존한다.
//! 주석 갱신 2026-12-22T20:27:21+09:00 (신규 파일).
//! 2026-12-22, cbea598193, scripts/visual_sweep.py --silhouette-only, 96 DPI, 색상 경계 보정 전 2px.
//! samples/pr-1674.hwp, pdf/pr-1674-hwp-2020.pdf. 35쪽 최저 Native 98.40%, fresh WASM 98.53%.
//! samples/hwpx/pr-1674.hwpx, pdf/hwpx/pr-1674-hwpx-2020.pdf. 35쪽 최저 Native 98.52%, fresh WASM 98.35%.
//! 두 형식의 2~4쪽은 Native 99.66/99.69/99.73%, fresh WASM 99.66/99.70/99.99%.
//! mydocs/report/assets/issue7153/ 아래 bullet-{native,wasm}.tsv, bulletx-{native,wasm}.tsv, table-*-003.png 참조.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

#[derive(Default)]
struct Flow {
    tables: Vec<(u32, usize, usize)>,
    fragment_bottom: Option<f64>,
    title: Vec<(u32, f64, f64)>,
    following_top: Option<f64>,
}

impl Flow {
    fn collect(&mut self, page: u32, node: &RenderNode) {
        match &node.node_type {
            RenderNodeType::Table(table) => {
                if let (Some(pi @ (27 | 29)), Some(ci)) = (table.para_index, table.control_index) {
                    self.tables.push((page, pi, ci));
                    if page == 3 && (pi, ci) == (27, 0) {
                        self.fragment_bottom = Some(node.bbox.y + node.bbox.height);
                    }
                    if (pi, ci) == (29, 0) {
                        self.following_top = Some(node.bbox.y);
                    }
                }
                return;
            }
            RenderNodeType::TextRun(run)
                if run.para_index == Some(28) && run.text.starts_with("다.") =>
            {
                self.title.push((page, node.bbox.y, node.bbox.height));
            }
            _ => {}
        }
        for child in &node.children {
            self.collect(page, child);
        }
    }
}

fn title_gap(input: &[u8]) -> f64 {
    let core = DocumentCore::from_bytes(input).unwrap();
    let mut flow = Flow::default();
    for page in 2..=4 {
        flow.collect(page, &core.build_page_render_tree(page - 1).unwrap().root);
    }
    assert_eq!(
        flow.tables,
        [(2, 27, 0), (3, 27, 0), (3, 29, 0), (4, 27, 1)]
    );
    let [(3, top, height)] = flow.title.as_slice() else {
        panic!("이어진 표와 다음 표 사이에 제목이 한 번만 있어야 한다");
    };
    assert!(top + height <= flow.following_top.unwrap());
    let gap = top - flow.fragment_bottom.unwrap();
    assert!(
        gap > *height,
        "독립된 한 줄이 사라졌다. 간격 {gap}, 제목 높이 {height}"
    );
    gap
}

#[test]
fn deferred_sibling_keeps_anchor_line_after_split_in_both_formats() {
    let hwp = title_gap(include_bytes!("../../samples/pr-1674.hwp"));
    let hwpx = title_gap(include_bytes!("../../samples/hwpx/pr-1674.hwpx"));
    assert!((hwp - hwpx).abs() < 0.01, "HWP {hwp}, HWPX {hwpx}");
}
