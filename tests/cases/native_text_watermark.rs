//! Screen/print placement and HWP/HWPX persistence of native text watermarks.

use rhwp::paint::{
    paint_op_replay_plane_with_layer, LayerNode, LayerNodeKind, PaintOp, PaintReplayPlane,
    RenderProfile,
};
use rhwp::renderer::render_tree::{BoundingBox, RenderLayerInfo};
use rhwp::DocumentCore;

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core
}

fn find_run(
    node: &LayerNode,
    inherited: Option<RenderLayerInfo>,
    text: &str,
) -> Option<(BoundingBox, PaintReplayPlane)> {
    let layer = node.layer.or(inherited);
    match &node.kind {
        LayerNodeKind::ClipPath { child, .. } | LayerNodeKind::ClipRect { child, .. } => {
            find_run(child, layer, text)
        }
        LayerNodeKind::Group { children, .. } => children
            .iter()
            .find_map(|child| find_run(child, layer, text)),
        LayerNodeKind::Leaf { ops } => ops.iter().find_map(|op| match op {
            PaintOp::TextRun { run, bbox, .. } if run.text == text => {
                Some((*bbox, paint_op_replay_plane_with_layer(op, layer)))
            }
            _ => None,
        }),
    }
}

#[test]
fn watermark_repeats_behind_body_and_roundtrips() {
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "BODY").unwrap();
    core.insert_page_break_native(0, 0, 4).unwrap();
    core.insert_text_native(0, 1, 0, "PAGE TWO").unwrap();
    assert!(core.set_text_watermark(0, "DRAFT").unwrap());
    assert!(!core.set_text_watermark(0, "DRAFT").unwrap());
    for page in 0..2 {
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            let layer = core
                .build_page_layer_tree_with_profile(page, profile)
                .unwrap();
            let (bounds, plane) =
                find_run(&layer.root, None, "DRAFT").expect("watermark paint run");
            assert_eq!(plane, PaintReplayPlane::BehindText);
            let center = bounds.x + bounds.width / 2.0;
            assert!(
                (center - layer.page_width / 2.0).abs() < 5.0,
                "ink was centered at {center}, bounds {bounds:?}"
            );
        }
    }
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let mut reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.text_watermark(0).unwrap(), "DRAFT");
        let layer = reopened
            .build_page_layer_tree_with_profile(1, RenderProfile::Print)
            .unwrap();
        assert!(find_run(&layer.root, None, "DRAFT").is_some());
        assert!(reopened.set_text_watermark(0, "검토용").unwrap());
        assert_eq!(reopened.text_watermark(0).unwrap(), "검토용");
        assert!(reopened.set_text_watermark(0, "").unwrap());
        assert!(reopened.document().sections[0]
            .section_def
            .master_pages
            .is_empty());
        assert!(!reopened.set_text_watermark(0, "").unwrap());
        let layer = reopened
            .build_page_layer_tree_with_profile(0, RenderProfile::Print)
            .unwrap();
        assert!(find_run(&layer.root, None, "검토용").is_none());
        assert!(find_run(&layer.root, None, "BODY").is_some());
    }
}

#[test]
fn watermark_preserves_existing_hwp_master_content() {
    let mut core = blank();
    core.create_master_page_native(0, r#"{"applyTo":0}"#)
        .unwrap();
    core.insert_text_in_header_footer_native(
        0,
        true,
        rhwp::document_core::MASTER_PAGE_APPLY_BASE,
        0,
        0,
        "Existing label",
    )
    .unwrap();
    let mut core = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    assert!(core.set_text_watermark(0, "DRAFT").unwrap());
    let mut reopened = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    let master = &reopened.document().sections[0].section_def.master_pages[0];
    assert_eq!(master.paragraphs.len(), 2);
    assert_eq!(master.paragraphs[0].text, "Existing label");
    assert_eq!(reopened.text_watermark(0).unwrap(), "DRAFT");
    reopened.set_text_watermark(0, "").unwrap();
    let masters = &reopened.document().sections[0].section_def.master_pages;
    assert_eq!(masters.len(), 1);
    assert_eq!(masters[0].paragraphs.len(), 1);
    assert_eq!(masters[0].paragraphs[0].text, "Existing label");
}

#[test]
fn watermark_rejects_cross_section_and_invalid_changes_atomically() {
    let mut core = blank();
    core.split_section_native(0, 0, 0).unwrap();
    core.create_master_page_native(1, r#"{"applyTo":0}"#)
        .unwrap();
    core.set_text_watermark(0, "KEEP").unwrap();
    assert!(core.set_text_watermark(0, "invalid\nsecond line").is_err());
    assert_eq!(core.text_watermark(0).unwrap(), "KEEP");
    core.delete_master_page_native(1, rhwp::document_core::MASTER_PAGE_APPLY_BASE)
        .unwrap();
    assert!(core.set_text_watermark(0, "CHANGED").is_err());
    assert_eq!(core.text_watermark(0).unwrap(), "KEEP");
    assert!(core.set_text_watermark(1, "OTHER").is_err());
    assert!(core.text_watermark(1).is_err());
}
