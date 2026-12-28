//! 관계형·고정형 회귀. 글상자의 세 로고가 문단 위끝에서 각자의 저장 크기를 유지하는지 검사한다.
//! 주석 갱신 2026-12-30 03:51 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! 156738583 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/11055/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/11055.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

#[test]
fn issue_11055_textbox_pictures_share_the_top_and_keep_their_own_sizes() {
    let bytes = std::fs::read("samples/issue11055/156738583.hwp").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(core.page_count(), 1);

    let host = &core.document().sections[0].paragraphs[15];
    let source = host
        .controls
        .iter()
        .find_map(|ctrl| {
            let Control::Shape(shape) = ctrl else {
                return None;
            };
            shape.drawing()?.text_box.as_ref()?.paragraphs.first()
        })
        .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    fn find_box(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(node.node_type, RenderNodeType::TextBox) {
            return Some(node);
        }
        node.children.iter().find_map(find_box)
    }
    let frame = find_box(&tree.root).unwrap();
    let images: Vec<_> = frame
        .children
        .iter()
        .filter_map(|node| {
            let RenderNodeType::Image(image) = &node.node_type else {
                return None;
            };
            Some((image, &node.bbox))
        })
        .collect();
    assert_eq!(images.len(), 3);
    assert_eq!(images.len(), source.controls.len());
    let mut previous_right = frame.bbox.x;
    for (index, ((image, bounds), control)) in images.iter().zip(&source.controls).enumerate() {
        let Control::Picture(pic) = control else {
            panic!("원본 그림 {index}")
        };
        assert_eq!(image.bin_data_id, pic.image_attr.bin_data_id);
        assert_eq!(image.para_index, Some(15));
        assert_eq!(image.control_index, Some(index));
        assert!((bounds.y - frame.bbox.y).abs() < 0.01);
        // 96 dpi에서 1px = 75 HU. 그림 하나가 줄을 밀어도 세 그림의 크기는 각각 유지된다.
        assert!((bounds.width * 75.0 - f64::from(pic.common.width)).abs() < 1.0);
        assert!((bounds.height * 75.0 - f64::from(pic.common.height)).abs() < 1.0);
        assert!(previous_right <= bounds.x);
        previous_right = bounds.x + bounds.width;
    }
    assert!(previous_right <= frame.bbox.x + frame.bbox.width);
}
