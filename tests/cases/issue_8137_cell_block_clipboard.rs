//! Selection of a rectangular cell block copies cells into the normal clipboard.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::Value;

#[test]
fn cell_block_clipboard_preserves_format_and_roundtrips() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let created: Value =
        serde_json::from_str(&core.create_table_native(0, 0, 0, 3, 3).unwrap()).unwrap();
    let para = created["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = created["controlIdx"].as_u64().unwrap() as usize;
    for cell in 0..9 {
        core.insert_text_in_cell_native(0, para, ctrl, cell, 0, 0, &format!("Cell{cell}"))
            .unwrap();
    }
    core.apply_char_format_in_cell_native(0, para, ctrl, 4, 0, 0, 5, r#"{"bold":true}"#)
        .unwrap();
    let path = [(ctrl, 0, 0)];
    let original = core.export_hwp_native().unwrap();
    core.copy_table_cell_range_native(0, para, &path, [1, 1, 2, 2])
        .unwrap();
    assert_eq!(
        core.get_clipboard_text_native(),
        "Cell4\tCell5\nCell7\tCell8"
    );
    let html = core.get_clipboard_html_native();
    assert!(html.contains("<table"));
    assert!(html.contains("Cell4"));
    assert!(!html.contains("Cell0"));
    assert_eq!(core.export_hwp_native().unwrap(), original);
    core.insert_paragraph_native(0, para + 1).unwrap();
    core.paste_control_native(0, para + 1, 0).unwrap();
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let tables: Vec<_> = reopened.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|p| &p.controls)
            .filter_map(|control| {
                if let Control::Table(table) = control {
                    Some(table)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(tables.len(), 2);
        let pasted = tables[1];
        assert_eq!((pasted.row_count, pasted.col_count), (2, 2));
        let contents: Vec<_> = pasted
            .cells
            .iter()
            .map(|c| c.paragraphs[0].text.as_str())
            .collect();
        assert_eq!(contents, ["Cell4", "Cell5", "Cell7", "Cell8"]);
        let p = &pasted.cells[0].paragraphs[0];
        let char_shape_id = p.char_shape_id_at(0).unwrap() as usize;
        assert!(reopened.document().doc_info.char_shapes[char_shape_id].bold);
    }
}
