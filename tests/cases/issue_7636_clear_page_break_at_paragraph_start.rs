//! #7636: clearing an explicit paragraph page break preserves other break axes.

use rhwp::document_core::DocumentCore;
use rhwp::model::paragraph::ColumnBreakType;
use rhwp::wasm_api::HwpDocument;

const ORIGINAL: &[u8] = include_bytes!("../../samples/issue7218/outline_headings.hwpx");
const MARKED: &[u8] =
    include_bytes!("../../samples/issue7218/outline_headings_pagebreak_after_fix.hwpx");
const HEADING: usize = 3;

#[test]
fn clear_page_break_restores_the_original_page_without_merging_paragraphs() {
    let original = DocumentCore::from_bytes(ORIGINAL).unwrap();
    let mut doc = HwpDocument::new(MARKED).unwrap();
    assert_eq!(doc.page_count(), 2);
    assert!(doc
        .clear_page_break_at_paragraph_start(0, HEADING as u32)
        .unwrap());
    assert_eq!(doc.page_count(), original.page_count());
    assert!(!doc
        .clear_page_break_at_paragraph_start(0, HEADING as u32)
        .unwrap());

    for bytes in [
        doc.export_hwp_native().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.page_count(), 1);
        let before = &original.document().sections[0].paragraphs;
        let after = &reopened.document().sections[0].paragraphs;
        assert_eq!(before.len(), after.len());
        for (before, after) in before.iter().zip(after) {
            assert_eq!(before.text, after.text);
            assert_eq!(before.para_shape_id, after.para_shape_id);
        }
        assert_eq!(after[HEADING].raw_break_type & 0x04, 0);
    }
}

#[test]
fn clear_page_break_preserves_column_break_in_both_save_formats() {
    let mut core = DocumentCore::from_bytes(ORIGINAL).unwrap();
    core.mark_column_break_at_paragraph_start_native(0, HEADING)
        .unwrap();
    core.mark_page_break_at_paragraph_start_native(0, HEADING)
        .unwrap();
    assert!(core
        .clear_page_break_at_paragraph_start_native(0, HEADING)
        .unwrap());

    for bytes in [
        core.export_hwp_with_adapter().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let para = &reopened.document().sections[0].paragraphs[HEADING];
        assert_eq!(para.raw_break_type & 0x0c, 0x08);
        assert_eq!(para.column_type, ColumnBreakType::Column);
        assert_eq!(para.text, "Second");
    }
}

#[test]
fn clear_page_break_keeps_section_and_multicolumn_bits_and_legacy_flags() {
    for (raw, expected) in [
        (0x07, ColumnBreakType::Section),
        (0x06, ColumnBreakType::MultiColumn),
        (0x14, ColumnBreakType::None),
        (0x00, ColumnBreakType::None),
    ] {
        let mut core = DocumentCore::from_bytes(ORIGINAL).unwrap();
        let para = &mut core.document_mut().sections[0].paragraphs[0];
        para.raw_break_type = raw;
        para.column_type = ColumnBreakType::Page;
        para.page_break_synthesized = false;
        assert!(core
            .clear_page_break_at_paragraph_start_native(0, 0)
            .unwrap());
        let para = &core.document().sections[0].paragraphs[0];
        assert_eq!(para.raw_break_type, raw & !0x04);
        assert_eq!(para.column_type, expected);
    }
}

#[test]
fn no_explicit_page_break_is_a_no_op_including_derived_page_ownership() {
    let mut core = DocumentCore::from_bytes(ORIGINAL).unwrap();
    let para = &mut core.document_mut().sections[0].paragraphs[HEADING];
    para.raw_break_type = 0;
    para.column_type = ColumnBreakType::Page;
    para.page_break_synthesized = true;
    assert!(!core
        .clear_page_break_at_paragraph_start_native(0, HEADING)
        .unwrap());
    let para = &core.document().sections[0].paragraphs[HEADING];
    assert_eq!(para.column_type, ColumnBreakType::Page);
    assert!(para.page_break_synthesized);
    assert!(core
        .clear_page_break_at_paragraph_start_native(999, 0)
        .is_err());
    assert!(core
        .clear_page_break_at_paragraph_start_native(0, 999)
        .is_err());
}
