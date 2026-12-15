//! 관계형. 사전 검사에서 실제 기록 실패와 주석 누락을 구분한다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::hyperlinks::{PdfLink, PdfNamedDestination};
use rhwp::renderer::pdf::{
    layer_trees_to_pdf_with_annotations, preflight_direct_pdf, preflight_direct_pdf_resources,
    DirectPdfFailureStage,
};
use rhwp::renderer::render_tree::{BoundingBox, ImageNode};

fn page(data: Option<Vec<u8>>) -> PageLayerTree {
    let bounds = BoundingBox::new(0.0, 0.0, 120.0, 96.0);
    let ops = data
        .map(|bytes| PaintOp::image(bounds, ImageNode::new(1, Some(bytes)), None))
        .into_iter()
        .collect();
    PageLayerTree::with_profile(
        120.0,
        96.0,
        LayerNode::leaf(bounds, None, ops),
        RenderProfile::Print,
    )
}

#[test]
fn static_image_signature_does_not_replace_full_recording() {
    let pages = [page(None), page(Some(b"\x89PNG\r\n\x1a\n".to_vec()))];
    let options = Default::default();
    assert!(preflight_direct_pdf(&pages, &options, Default::default()).is_admitted());
    let failure =
        preflight_direct_pdf_resources(&pages, &[vec![], vec![]], &[], &options).unwrap_err();
    assert_eq!(failure.stage, DirectPdfFailureStage::Decode);
    assert_eq!(failure.selection_index, Some(1));
}

#[test]
fn recording_checks_report_omissions_without_changing_normal_exports() {
    let pages = [page(None)];
    let options = Default::default();
    let links = [vec![PdfLink {
        rect: BoundingBox::new(10.0, 10.0, 40.0, 12.0),
        uri: "#제목".into(),
    }]];
    let anchor = PdfNamedDestination {
        name: "제목".into(),
        x: 12.0,
        y: 36.0,
    };
    let valid = [vec![anchor.clone()]];
    preflight_direct_pdf_resources(&pages, &links, &valid, &options).unwrap();
    for destinations in [vec![], vec![vec![anchor.clone(), anchor]]] {
        let failure =
            preflight_direct_pdf_resources(&pages, &links, &destinations, &options).unwrap_err();
        assert_eq!(failure.stage, DirectPdfFailureStage::Input);
        assert_eq!(failure.selection_index, Some(0));
        layer_trees_to_pdf_with_annotations(&pages, &links, &destinations, &options).unwrap();
    }
    let failure = preflight_direct_pdf_resources(&pages, &[], &valid, &options).unwrap_err();
    assert_eq!(failure.stage, DirectPdfFailureStage::Input);
    assert_eq!(failure.selection_index, None);
}
