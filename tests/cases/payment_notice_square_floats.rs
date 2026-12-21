//! 관계형·고정형 회귀. 한컴 2022 Print 기준 1쪽, 어울림 표와 그림 순서 및 기관명 배치 보존.
//! 주석 갱신 2026-12-19T14:00:37+09:00
//! 2026-12-19, 64e93833c9, 96 DPI Visual Sweep silhouette_raw_match_percent.
//! 전체 1쪽 중 1쪽 및 전쪽 최저 Native 99.99%, fresh WASM 99.99%. 위치 보정 없음.
//! samples/payment-notice/notice.hwp, pdf/payment-notice/notice.pdf
//! mydocs/pr/assets/payment-notice/{native,wasm}.{tsv,png}
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn collect<'a>(n: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(n);
    for child in &n.children {
        collect(child, nodes);
    }
}

#[test]
fn payment_notice_keeps_all_owners_on_the_form_and_paints_the_picture_last() {
    let core = DocumentCore::from_bytes(include_bytes!("../../samples/payment-notice/notice.hwp"))
        .unwrap();
    assert_eq!(core.page_count(), 1, "한컴 인쇄본과 같은 한 쪽");
    let tree = core.build_page_render_tree(0).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let images: Vec<_> = nodes
        .iter()
        .filter(|n| matches!(&n.node_type, RenderNodeType::Image(_)))
        .collect();
    assert_eq!(images.len(), 1);
    let form = images[0].bbox;
    let mut labels = Vec::new();
    for node in &nodes {
        if let RenderNodeType::Table(owner) = &node.node_type {
            let mut children = Vec::new();
            collect(node, &mut children);
            let text: String = children
                .iter()
                .filter_map(|n| match &n.node_type {
                    RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(text.trim(), "동작구시설관리공단");
            let r = node.bbox;
            assert!(r.x >= form.x && r.x + r.width <= form.x + form.width);
            assert!(r.y >= form.y && r.y + r.height <= form.y + form.height);
            labels.push((owner.para_index.unwrap(), owner.control_index.unwrap(), r));
        }
    }
    labels.sort_by_key(|(p, c, _)| (*p, *c));
    assert_eq!(
        labels.iter().map(|&(p, c, _)| (p, c)).collect::<Vec<_>>(),
        [(3, 0), (3, 1), (21, 0), (22, 0)]
    );
    for pair in labels.chunks_exact(2) {
        let (right, left) = (pair[0].2, pair[1].2);
        assert!(left.x + left.width < right.x && right.y + right.height < left.y);
    }
    assert!(labels[3].2.y + labels[3].2.height < labels[0].2.y);
    let svg = core.render_page_svg_native(0).unwrap();
    let (before, after) = svg.split_once("<image ").unwrap();
    assert_eq!(before.matches('동').count(), 4);
    assert!(
        !after.contains('동'),
        "그림 위에 기관명이 다시 그려지지 않아야 한다"
    );
}
