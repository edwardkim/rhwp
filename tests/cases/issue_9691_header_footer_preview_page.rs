use rhwp::renderer::svg::SvgRenderer;
use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

#[test]
fn later_section_preview_uses_the_global_page_for_hwp_and_hwpx() {
    let mut source = HwpDocument::create_empty();
    source.create_blank_document().unwrap();
    source.insert_text(0, 0, 0, "FIRST-BODY").unwrap();
    source.insert_page_break(0, 0, 10).unwrap();
    source.insert_text(0, 1, 0, "SECOND-BODY").unwrap();
    source.split_section(0, 1, 11).unwrap();
    source.insert_text(1, 0, 0, "THIRD-BODY").unwrap();
    source.create_header_footer(1, true, 2).unwrap();
    source
        .insert_text_in_header_footer(1, true, 2, 0, 0, "ODD-HEADER")
        .unwrap();
    source.create_header_footer(1, true, 1).unwrap();
    source
        .insert_text_in_header_footer(1, true, 1, 0, 0, "EVEN-HEADER")
        .unwrap();
    source.create_header_footer(1, false, 1).unwrap();
    source
        .insert_text_in_header_footer(1, false, 1, 0, 0, "EVEN-FOOTER")
        .unwrap();

    for bytes in [source.export_hwp().unwrap(), source.export_hwpx().unwrap()] {
        let doc = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(doc.page_count(), 3);
        for (section, expected_page) in [(0, 0), (1, 2)] {
            let preview: Value =
                serde_json::from_str(&doc.get_header_footer_preview_page(section).unwrap())
                    .unwrap();
            assert_eq!(
                preview,
                json!({"ok": true, "pageIndex": expected_page, "sectionIdx": section})
            );
        }
        let normal = doc.render_page_svg(2).unwrap();
        assert!(normal.contains("THIRD-BODY"));
        assert!(normal.contains("ODD-HEADER"));

        for (is_header, text) in [(true, "EVEN-HEADER"), (false, "EVEN-FOOTER")] {
            assert!(doc
                .build_header_footer_edit_preview_tree(0, 1, is_header, 1)
                .is_err());
            let preview = doc
                .build_header_footer_edit_preview_tree(2, 1, is_header, 1)
                .unwrap();
            let mut renderer = SvgRenderer::new();
            renderer.render_tree(&preview);
            let svg = renderer.output();
            assert!(svg.contains("THIRD-BODY"));
            assert!(svg.contains(text));
            assert!(!svg.contains("FIRST-BODY"));
        }
        assert_eq!(doc.render_page_svg(2).unwrap(), normal);
    }
}
