//! #7587: final-mode ViewText excludes fully deleted body sections.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

const SOURCE: &[u8] = include_bytes!("../../samples/issue7587/track_change_deleted_sections.hwp");

#[test]
fn a_deleted_section_has_no_page_and_retained_tables_keep_their_frames() {
    let core = DocumentCore::from_bytes(SOURCE).unwrap();
    assert_eq!(
        core.document().sections.len(),
        3,
        "review source sections remain addressable"
    );
    assert_eq!(
        core.page_count(),
        2,
        "independent Hancom Print has two surviving forms"
    );
    for (para, page) in [(0, 0), (3, 0), (4, 0), (5, 1), (9, 1)] {
        let location: serde_json::Value =
            serde_json::from_str(&core.get_page_of_position_native(2, para).unwrap()).unwrap();
        assert_eq!(location["page"], page, "visible paragraph {para}");
    }
    // Hancom 2020 Print retains the note below the final table on page 1.
    // Independent PDF text bounds at 96 dpi: top 1026.03, bottom 1039.28.
    let layout: serde_json::Value =
        serde_json::from_str(&core.get_page_text_layout_native(0).unwrap()).unwrap();
    let note = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"] == "(지면이 부족할 경우 별지를 사용하십시오)")
        .expect("saved table tail note");
    let top = note["y"].as_f64().unwrap();
    let bottom = top + note["h"].as_f64().unwrap();
    assert!((top - 1026.03).abs() <= 1.0, "note top: {top}");
    assert!((bottom - 1039.28).abs() <= 1.0, "note bottom: {bottom}");

    for para in [3, 9] {
        let paragraph = &core.document().sections[2].paragraphs[para];
        assert!(paragraph
            .controls
            .iter()
            .any(|c| matches!(c, Control::Table(_))));
        assert!(
            !paragraph.line_segs.is_empty(),
            "stored table host row {para}"
        );
    }
}

#[test]
fn repeated_hwp_save_preserves_deleted_section_history_without_new_pages() {
    let mut bytes = SOURCE.to_vec();
    let original = rhwp::parser::parse_document(SOURCE).unwrap();
    for _ in 0..2 {
        let core = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(core.page_count(), 2);
        for (before, after) in original.sections.iter().zip(&core.document().sections) {
            assert_eq!(
                before.raw_stream, after.raw_stream,
                "review history must survive"
            );
        }
        bytes = rhwp::serializer::serialize_document(core.document()).unwrap();
    }
}
