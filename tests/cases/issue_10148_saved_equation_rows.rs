//! 고정형: 한컴 2024 Print와 원본·독립 재저장본의 수식 행 높이·간격 계약.
//! 주석 갱신: 2026-12-21T22:07:00+09:00.
//! 실제 Native 12쪽 전부 100.00% 확인. fresh WASM 결과 최종 증적 참조.
//! 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10148/analysis.md 및 10153/analysis.md.
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn equation_bounds(node: &RenderNode, out: &mut Vec<(f64, f64)>) {
    if matches!(node.node_type, RenderNodeType::Equation(_)) {
        out.push((node.bbox.y, node.bbox.height));
    }
    for child in &node.children {
        equation_bounds(child, out);
    }
}

#[test]
fn declared_pipe_rows_keep_hancom_saved_vertical_advance() {
    for data in [
        include_bytes!("../../samples/issue10148/repro_inline_pipe_vert.hwpx").as_slice(),
        include_bytes!("../../samples/issue10148/repro_inline_pipe_vert-resaved-2024.hwp")
            .as_slice(),
    ] {
        let mut core = DocumentCore::from_bytes(data).unwrap();
        core.set_hangul2024_compat(true);
        let mut bounds = Vec::new();
        equation_bounds(&core.build_page_render_tree(0).unwrap().root, &mut bounds);
        assert_eq!(bounds.len(), 4);
        // 독립 저장본의 앞뒤 라벨 행 간격 3546 HU, 출력 DPI 96.
        for pair in bounds.windows(2) {
            assert!(
                (pair[1].0 - pair[0].0 - 3546.0 / 75.0).abs() <= 1.0,
                "{bounds:?}"
            );
        }
    }
}

#[test]
fn bordered_text_rows_keep_small_equation_vertical_advance() {
    for data in [
        include_bytes!("../../samples/issue10153/spacing-probes.hwpx").as_slice(),
        include_bytes!("../../samples/issue10153/spacing-probes-resaved-2024.hwp").as_slice(),
    ] {
        let mut core = DocumentCore::from_bytes(data).unwrap();
        core.set_hangul2024_compat(true);
        assert_eq!(core.page_count(), 5);
        let mut bounds = Vec::new();
        equation_bounds(&core.build_page_render_tree(0).unwrap().root, &mut bounds);
        assert!(bounds.len() >= 8);
        // 작은 수식 앞에 같은 상하 테두리를 가진 10pt 라벨의 한컴 저장 행 간격.
        for pair in bounds[..8].windows(2) {
            assert!(
                (pair[1].0 - pair[0].0 - 1706.0 / 75.0).abs() <= 1.0,
                "{bounds:?}"
            );
        }
    }
}
