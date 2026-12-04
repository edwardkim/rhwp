//! #9784 — 동일한 줄 간격을 지정할 때 원본 본문의 줄 배치를 보존한다.

use rhwp::document_core::DocumentCore;
use serde_json::{json, Value};

const LATIN_SAMPLE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/samples/re-03-latin-only-hancom.hwp"
));

#[test]
fn unchanged_paragraph_line_spacing_preserves_page_layout_after_resaving() {
    let sample = DocumentCore::from_bytes(LATIN_SAMPLE).unwrap();
    let saves = [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ];
    for save in saves {
        let input = save(&sample).unwrap();
        for request in [
            r#"{"lineSpacing":160,"lineSpacingType":"Percent"}"#,
            r#"{"lineSpacing":160}"#,
            r#"{"lineSpacingType":"Percent"}"#,
        ] {
            let mut doc = DocumentCore::from_bytes(&input).unwrap();
            let before = doc.get_page_text_layout_native(0).unwrap();
            let svg = doc.render_page_svg_native(0).unwrap();
            let props: Value =
                serde_json::from_str(&doc.get_para_properties_at_native(0, 0).unwrap()).unwrap();
            assert_eq!(props["lineSpacing"].as_f64(), Some(160.0));
            assert_eq!(props["lineSpacingType"], "Percent");
            let unchanged_bytes = save(&doc).unwrap();
            doc.apply_para_format_native(0, 0, request).unwrap();
            let bytes = save(&doc).unwrap();
            assert!(bytes == unchanged_bytes, "저장 바이트가 바뀜: {request}");
            let saved = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(
                saved.get_page_text_layout_native(0).unwrap(),
                before,
                "{request}"
            );
            assert_eq!(saved.render_page_svg_native(0).unwrap(), svg, "{request}");
        }
    }
}

#[test]
fn changed_spacing_type_value_and_other_flow_properties_still_reflow() {
    for request in [
        json!({"lineSpacing": 210}),
        json!({"lineSpacingType": "Fixed"}),
        json!({"lineSpacing": 160, "lineSpacingType": "Percent", "marginLeft": 12000}),
    ] {
        let mut doc = DocumentCore::from_bytes(LATIN_SAMPLE).unwrap();
        let before = doc.get_page_text_layout_native(0).unwrap();
        doc.apply_para_format_native(0, 0, &request.to_string())
            .unwrap();
        assert_ne!(
            doc.get_page_text_layout_native(0).unwrap(),
            before,
            "{request}"
        );
    }
}

#[test]
fn unchanged_spacing_preserves_an_alignment_edit_without_rewrapping() {
    let mut alignment_only = DocumentCore::from_bytes(LATIN_SAMPLE).unwrap();
    let mut combined = DocumentCore::from_bytes(LATIN_SAMPLE).unwrap();
    let before = alignment_only.render_page_svg_native(0).unwrap();

    alignment_only
        .apply_para_format_native(0, 0, r#"{"alignment":"right"}"#)
        .unwrap();
    combined
        .apply_para_format_native(
            0,
            0,
            r#"{"alignment":"right","lineSpacing":160,"lineSpacingType":"Percent"}"#,
        )
        .unwrap();

    let aligned = alignment_only.render_page_svg_native(0).unwrap();
    assert_ne!(aligned, before);
    assert_eq!(combined.render_page_svg_native(0).unwrap(), aligned);
    assert_eq!(
        combined.get_page_text_layout_native(0).unwrap(),
        alignment_only.get_page_text_layout_native(0).unwrap()
    );
}
