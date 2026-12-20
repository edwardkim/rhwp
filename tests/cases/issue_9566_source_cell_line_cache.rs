//! #9566: rewriting a Hancom section must not transfer its cell metrics to rhwp.
use rhwp::{diagnostics::render_geom_diff::diff_render_geometry, DocumentCore};

fn assert_same_layout(before: &DocumentCore, after: &DocumentCore, label: &str) {
    let diff = diff_render_geometry(before, after).unwrap();
    assert!(!diff.page_count_mismatch(), "{label}: page count");
    assert!(!diff.any_structure_mismatch(), "{label}: tree structure");
    assert!(diff.max_disp < 1e-6, "{label}: {}px", diff.max_disp);
}

#[test]
fn editing_body_text_keeps_unedited_cell_geometry_for_two_saves() {
    let mut edited =
        DocumentCore::from_bytes(include_bytes!("../../samples/multi-table-001.hwp")).unwrap();
    edited.insert_text_native(0, 15, 0, "가").unwrap();
    let first = DocumentCore::from_bytes(&edited.export_hwp_native().unwrap()).unwrap();
    let second = DocumentCore::from_bytes(&first.export_hwp_native().unwrap()).unwrap();
    assert_same_layout(&edited, &first, "first save");
    assert_same_layout(&first, &second, "second save");
    assert!(
        first
            .document()
            .extra_streams
            .iter()
            .any(|(name, _)| name == "/RhwpLineSegTags"),
        "tag marker remains for generated lines"
    );
    assert!(
        first
            .document()
            .extra_streams
            .iter()
            .any(|(name, _)| name == "/RhwpPreservedLineCache"),
        "source cell metrics have separate provenance"
    );
}

#[test]
fn rebuilding_section_wire_keeps_source_owned_lines() {
    for input in [
        "samples/mel-001.hwp",
        "samples/multi-table-002.hwp",
        "samples/tac-img-02.hwp",
        "samples/synam-001.hwp",
        "samples/hwp3-sample16-hwp5.hwp",
        "samples/hwp3-sample16-hwp5-2010.hwp",
    ] {
        let bytes = std::fs::read(input).unwrap();
        let original = DocumentCore::from_bytes(&bytes).unwrap();
        let mut rebuilt = original.document().clone();
        for section in &mut rebuilt.sections {
            section.raw_stream = None;
        }
        let saved = rhwp::serializer::serialize_document(&rebuilt).unwrap();
        let first = DocumentCore::from_bytes(&saved).unwrap();
        let second = DocumentCore::from_bytes(&first.export_hwp_native().unwrap()).unwrap();
        assert_same_layout(&original, &first, input);
        assert_same_layout(&first, &second, input);
    }
}
