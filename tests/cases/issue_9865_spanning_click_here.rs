use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn text_document(text: &str) -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, text).unwrap();
    doc
}

fn forms(doc: &DocumentCore) -> Vec<DocumentCore> {
    vec![
        DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap(),
        DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap(),
    ]
}

#[test]
fn issue_9865_split_click_here() {
    let mut doc = text_document("ABCD");
    doc.insert_click_here_field_at(0, 0, 2, "안내", "메모", "f1", true)
        .unwrap();
    doc.set_field_value_by_name("f1", "값값").unwrap();
    doc.split_paragraph_native(0, 0, 3, None).unwrap();
    for state in std::iter::once(&doc).chain(forms(&doc).iter()) {
        let list: Value = serde_json::from_str(&state.get_field_list_json()).unwrap();
        let paragraphs = &state.document().sections[0].paragraphs;
        assert_eq!(paragraphs[0].text, "AB값");
        assert_eq!(paragraphs[1].text, "값CD");
        assert!(paragraphs[0].field_ranges.is_empty());
        assert_eq!(paragraphs[1].orphan_field_ends.len(), 1);
        assert_eq!(paragraphs[1].orphan_field_ends[0].char_idx, 1);
        assert_eq!(list.as_array().unwrap().len(), 1);
        assert_eq!(list[0]["value"], "값값");
    }
}

#[test]
fn replace_spanning_value_preserves_neighbors_and_the_end_marker() {
    let mut doc = text_document("ABCD");
    doc.insert_click_here_field_at(0, 0, 2, "안내", "메모", "f1", true)
        .unwrap();
    doc.set_field_value_by_name("f1", "값값").unwrap();
    doc.split_paragraph_native(0, 0, 3, None).unwrap();
    doc.set_field_value_by_name("f1", "신규").unwrap();
    for state in std::iter::once(&doc).chain(forms(&doc).iter()) {
        let paragraphs = &state.document().sections[0].paragraphs;
        assert_eq!(paragraphs[0].text, "AB신규");
        assert_eq!(paragraphs[1].text, "CD");
        let value: Value =
            serde_json::from_str(&state.get_field_value_by_name("f1").unwrap()).unwrap();
        assert_eq!(value["value"], "신규");
    }
}
