//! 고정형 — [#6805] 음수 세로 오프셋을 쪽 안에 제한한 그림의 페이지 소속과 좌표.
//! 주석 갱신 2026-12-18 00:45 KST(새 파일). 코드 4fb8ca16d9, 96 DPI.
//! 기준: `pdf/issue6805/repro_floating_pic-2020.pdf`, 한컴 2020 Hancom PDF Print 6쪽.
//! Native/fresh WASM 대상 1·2·5쪽 모두 raw 100.00%, 전쪽 최저는 양쪽 99.96%(4쪽).
//! 전체 점수와 확대 비교: `mydocs/pr/assets/issue6805/`.
//! 그림 원점과 끝 좌표는 독립 PDF의 이미지 bbox를 96 DPI로 환산했으며 ±1px로 검사한다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

fn collect_images(node: &RenderNode, boxes: &mut Vec<BoundingBox>) {
    if matches!(node.node_type, RenderNodeType::Image(_)) {
        boxes.push(node.bbox.clone());
    }
    for child in &node.children {
        collect_images(child, boxes);
    }
}

#[test]
fn page_limited_negative_offset_keeps_pictures_on_their_hancom_pages() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue6805/repro_floating_pic.hwpx"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 6);
    let expected: [&[[f64; 4]]; 6] = [
        &[],
        &[
            [113.379, 132.175, 452.556, 369.995],
            [113.379, 369.995, 448.239, 636.264],
        ],
        &[],
        &[],
        &[
            [159.915, 132.175, 499.092, 369.995],
            [159.915, 381.981, 494.775, 648.251],
        ],
        &[],
    ];
    for (page, expected_boxes) in expected.into_iter().enumerate() {
        let tree = core.build_page_render_tree(page as u32).unwrap();
        let mut actual = Vec::new();
        collect_images(&tree.root, &mut actual);
        actual.sort_by(|a, b| a.y.total_cmp(&b.y));
        assert_eq!(actual.len(), expected_boxes.len(), "{}쪽 그림 수", page + 1);
        for (bbox, expected) in actual.iter().zip(expected_boxes) {
            let coordinates = [bbox.x, bbox.y, bbox.x + bbox.width, bbox.y + bbox.height];
            for (actual, expected) in coordinates.into_iter().zip(expected) {
                assert!(
                    (actual - expected).abs() <= 1.0,
                    "{}쪽 그림 좌표 {actual:.3} vs {expected:.3}",
                    page + 1
                );
            }
        }
    }
}
