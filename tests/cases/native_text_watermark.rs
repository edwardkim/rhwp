//! 관계형. 본문 뒤 워터마크의 배치와 문서 편집 및 저장 전후의 내용을 비교한다.
//! 주석 갱신 2026-12-28T15:17:44+09:00. 직전 파일 변경 2026-12-27T17:15:43+09:00 a0cdfac5585eb404cf559719e36a0f92624348c2.
//! 2026-12-28 KST 한컴 Print 대조. 96 dpi, 반경 2px, 실루엣 raw. 측정 코드 f25b2d1a3c7e79cbfd01bd6ef90e5d6c369f788a.
//! 98-100-draft.hwpx 2쪽. BODY와 PAGE TWO 뒤에 DRAFT를 넣고 저장해 다시 열었다.
//! 1·2쪽과 전쪽 최저 모두 Native 100.00000%, fresh WASM 100.00000%.
//! 한컴 인쇄본은 Print 출력에 대응한다. Screen과 구역 경계의 검사는 별도 관계를 확인한다.
//! 전쪽 수치와 입력·인쇄본 및 빌드 식별자는 measurements.tsv, inputs.tsv, builds.tsv 참조.
//! https://github.com/seo-rii/rhwp/tree/9cef117da4cffe64c9e9c0b91c00ab56416c556c/mydocs/pr/assets/issue_536/review-20261228-followup/print12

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

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_reapplying_the_same_text_repairs_partial_master_coverage_once() {
    use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
    use rhwp::native_host::commands::NativeEditCommand;
    use rhwp::native_host::editor::NativeEditor;
    use rhwp::native_host::NativeDocumentSession;

    let mut core = blank();
    core.set_text_watermark(0, "DRAFT").unwrap();
    core.create_master_page_native(0, r#"{"applyTo":2}"#)
        .unwrap();
    let visible = |core: &DocumentCore| {
        let page = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Print)
            .unwrap();
        find_run(&page.root, None, "DRAFT").is_some()
    };
    assert_eq!(core.text_watermark(0).unwrap(), "DRAFT");
    assert!(!visible(&core));
    let caret = NativeTextPosition {
        section: 0,
        paragraph: 0,
        inline_affinity: 0,
        scalar_offset: 0,
        cell_path: vec![],
    };
    let mut editor = NativeEditor::new(
        NativeDocumentSession::from_core(core),
        NativeTextSelection {
            anchor: caret.clone(),
            focus: caret,
        },
    )
    .unwrap();
    let apply = || NativeEditCommand::SetWatermark {
        section: 0,
        text: "DRAFT".to_owned(),
    };
    let first = editor.execute_command(0, apply()).unwrap().outcome;
    assert!(first.document_changed && first.history_changed);
    assert!(visible(editor.session().document()));
    let query = editor.session().watermark(first.revision, 0).unwrap();
    let query = serde_json::to_value(query).unwrap();
    assert_eq!(query["text"], "DRAFT");
    assert_eq!(query["section"], 0);
    let again = editor
        .execute_command(first.revision, apply())
        .unwrap()
        .outcome;
    assert!(!again.document_changed && !again.history_changed);
    assert_eq!(first.revision, again.revision);
    let undo = editor.undo(again.revision).unwrap();
    assert!(!visible(editor.session().document()));
    assert!(
        editor
            .execute_command(undo.revision, apply())
            .unwrap()
            .outcome
            .document_changed
    );
}

#[test]
fn clearing_a_generated_master_does_not_reveal_the_previous_sections_watermark() {
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "AB").unwrap();
    core.split_section_native(0, 0, 1).unwrap();
    core.set_text_watermark(1, "SECOND").unwrap();
    core.set_text_watermark(0, "FIRST").unwrap();
    assert!(core.set_text_watermark(1, "").unwrap());
    assert_eq!(core.text_watermark(0).unwrap(), "FIRST");
    assert_eq!(core.text_watermark(1).unwrap(), "");
    assert!(!core.set_text_watermark(1, "").unwrap());
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.text_watermark(0).unwrap(), "FIRST");
        assert_eq!(reopened.text_watermark(1).unwrap(), "");
        for profile in [RenderProfile::Screen, RenderProfile::Print] {
            let first = reopened
                .build_page_layer_tree_with_profile(0, profile)
                .unwrap();
            let second = reopened
                .build_page_layer_tree_with_profile(1, profile)
                .unwrap();
            assert!(find_run(&first.root, None, "FIRST").is_some());
            assert!(find_run(&second.root, None, "FIRST").is_none());
            assert!(find_run(&second.root, None, "SECOND").is_none());
        }
    }
}
