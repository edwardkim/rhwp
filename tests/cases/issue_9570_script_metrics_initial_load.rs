//! #9570: initial load and subsequent style resolution use the same script metrics.
use rhwp::{diagnostics::render_geom_diff::diff_render_geometry, DocumentCore};

#[test]
fn reapplying_the_same_char_shape_preserves_unedited_page_geometry() {
    let bytes = include_bytes!("../../samples/mel-001.hwp");
    let before = DocumentCore::from_bytes(bytes).unwrap();
    let mut after = DocumentCore::from_bytes(bytes).unwrap();
    let id = after.document().sections[0].paragraphs[15]
        .char_shape_id_at(0)
        .unwrap();
    after.set_char_shape_id_native(0, 15, 0, 1, id).unwrap();

    let difference = diff_render_geometry(&before, &after).unwrap();
    assert!(!difference.page_count_mismatch());
    for page in difference.pages.iter().skip(2) {
        assert!(!page.structure_mismatch, "page {}", page.page);
        assert!(
            page.max_disp < 1e-6,
            "page {}: {}px",
            page.page,
            page.max_disp
        );
    }
}

#[test]
fn same_text_edit_wraps_identically_before_and_after_style_resolution() {
    let bytes = include_bytes!("../../samples/mel-001.hwp");
    let mut before = DocumentCore::from_bytes(bytes).unwrap();
    let mut after = DocumentCore::from_bytes(bytes).unwrap();
    let id = after.document().sections[0].paragraphs[15]
        .char_shape_id_at(0)
        .unwrap();
    after.set_char_shape_id_native(0, 15, 0, 1, id).unwrap();
    for document in [&mut before, &mut after] {
        document
            .insert_text_native(0, 63, 0, "가나다라마바사아자차카타파하")
            .unwrap();
    }
    let line_starts = |document: &DocumentCore| {
        document.document().sections[0].paragraphs[63]
            .line_segs
            .iter()
            .map(|line| line.text_start)
            .collect::<Vec<_>>()
    };
    assert_eq!(line_starts(&before), line_starts(&after));
}
