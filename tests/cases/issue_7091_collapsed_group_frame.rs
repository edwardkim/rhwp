//! 검사 유형 관계형·고정형. 묶음과 자식의 외곽, 확대·유지 개수와 50쪽 연결 장치 네 곳의 인쇄 경계를 검사한다.
//! 주석 갱신 2026-12-26T23:28:34+09:00.
//! 직전 파일 변경 2026-12-26T22:23:58+09:00 (`169dca8fc7911c4e7641ff8d23629dc0a5799c80`).
//! 2026-12-26 측정. 96 DPI, PDFium, 색상 경계 보정 전 2px 이웃 raw 실루엣 일치율.
//! 원본 `tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx`.
//! 독립 인쇄본 `pdf/integration_10838_10875_20261226/pr7091-sample11-candidate-hancom-2020.pdf`.
//! 50쪽 Native 100.00% / fresh WASM 100.00%.
//! 140쪽 Native 100.00% / fresh WASM 99.99%.
//! 전체 151쪽 최저 Native 98.33%(116쪽) / fresh WASM 98.31%(116쪽).
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/pr7091/native/silhouette.tsv`.
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/pr7091/wasm/silhouette.tsv`.
//!
//! 커서 좌표나 저장된 도형을 바꾸지 않고 최상위 벡터 묶음의 인쇄 외곽을 확인한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn verify_groups(node: &RenderNode, nested: bool, counts: &mut (usize, usize)) {
    let group = matches!(&node.node_type, RenderNodeType::Group(_));
    if let RenderNodeType::Group(frame) = &node.node_type {
        if nested {
            assert!(frame.paint_transform.is_none(), "안쪽 묶음까지 다시 늘어남");
        } else {
            let b = node.bbox;
            let right = node
                .children
                .iter()
                .map(|n| n.bbox.x + n.bbox.width)
                .fold(b.x, f64::max);
            let bottom = node
                .children
                .iter()
                .map(|n| n.bbox.y + n.bbox.height)
                .fold(b.y, f64::max);
            if let Some([sx, bx, by, sy, dx, dy]) = frame.paint_transform {
                assert!(sx >= 1.0 && sy >= 1.0 && (sx > 1.0 || sy > 1.0));
                assert_eq!((bx, by), (0.0, 0.0));
                assert!((sx * b.x + dx - b.x).abs() < 0.001);
                assert!((sy * b.y + dy - b.y).abs() < 0.001);
                assert!((sx * right + dx - b.x - b.width).abs() < 0.1);
                assert!((sy * bottom + dy - b.y - b.height).abs() < 0.1);
                counts.0 += 1;
            } else {
                assert!((right - b.x - b.width).abs() < 0.1);
                assert!((bottom - b.y - b.height).abs() < 0.1);
                counts.1 += 1;
            }
        }
    }
    for child in &node.children {
        verify_groups(child, nested || group, counts);
    }
}

#[test]
fn zero_current_size_vector_groups_fill_the_print_frame_once() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    // 50쪽의 연결 장치 네 개는 이미 원본 크기에 맞아 배율이 필요 없다.
    for (page, expected) in [(50, (4, 4)), (140, (6, 0))] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let mut counts = (0, 0);
        verify_groups(&tree.root, false, &mut counts);
        assert_eq!(counts, expected, "{page}쪽의 확대·유지한 묶음");
    }
}

fn connector_background(layer: &rhwp::paint::LayerNode) -> Option<[f64; 4]> {
    use rhwp::paint::{LayerNodeKind, PaintOp};
    match &layer.kind {
        LayerNodeKind::Group { children, .. } => children.iter().find_map(connector_background),
        LayerNodeKind::ClipRect { clip, child, .. } => {
            if let LayerNodeKind::Leaf { ops } = &child.kind {
                // 한컴 2020 PDF의 Im6288..Im6291. 첫 띠는 저장된 끝 색 #785430이다.
                let centers = ops
                    .iter()
                    .filter_map(|op| match op {
                        PaintOp::Path { bbox, path }
                            if child.source_node_id.is_none()
                                && path.style.fill_color == Some(0x305478)
                                && path.style.stroke_color.is_none() =>
                        {
                            Some((bbox.x + bbox.width * 0.5).round() as i32)
                        }
                        _ => None,
                    })
                    .collect::<std::collections::BTreeSet<_>>();
                if !centers.is_empty() {
                    assert_eq!(centers.len(), 4, "연결 장치별 사각 채움 중심");
                    return Some([clip.x, clip.y, clip.x + clip.width, clip.y + clip.height]);
                }
            }
            connector_background(child)
        }
        LayerNodeKind::ClipPath { child, .. } => connector_background(child),
        LayerNodeKind::Leaf { .. } => None,
    }
}

#[test]
fn square_fill_is_clipped_to_the_following_hft_raster_in_2020_print_only() {
    use rhwp::paint::RenderProfile;
    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ));
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    core.set_hangul2024_compat(false);
    let print = core
        .build_page_layer_tree_with_profile(49, RenderProfile::Print)
        .unwrap();
    let edges = connector_background(&print.root).expect("연결선 문자 이미지의 사각 채움");
    for (edge, expected) in edges.into_iter().zip([175.43, 748.94, 439.12, 765.88]) {
        assert!(
            (edge - expected).abs() < 1.0,
            "인쇄 경계 {edge}, 한컴 PDF {expected}"
        );
    }
    let screen = core
        .build_page_layer_tree_with_profile(49, RenderProfile::Screen)
        .unwrap();
    assert!(connector_background(&screen.root).is_none());
    core.set_hangul2024_compat(true);
    let modern = core
        .build_page_layer_tree_with_profile(49, RenderProfile::Print)
        .unwrap();
    assert!(connector_background(&modern.root).is_none());
}
