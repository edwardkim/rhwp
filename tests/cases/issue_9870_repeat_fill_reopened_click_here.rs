//! #9870 HWP/HWPX 재열기 뒤 누름틀 반복 채우기 계약.
use rhwp::document_core::{DocumentCore, TemplateOperation};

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
fn issue_9870_reopen_then_repeat_and_fill() {
    let mut doc = text_document("");
    doc.split_paragraph_native(0, 0, 0, None).unwrap();
    doc.insert_text_native(0, 1, 0, "ABCD").unwrap();
    doc.insert_click_here_field_at(0, 1, 2, "안내", "", "n", true)
        .unwrap();
    let request = TemplateOperation::from_json(r#"{
      "action": "repeat_and_fill_paragraph_block",
      "request": {"block": {"sectionIndex":0,"sourceStart":1,"sourceEnd":2,"insertBefore":2,"count":2},
        "bindings":[{"key":"n","target":{"kind":"field","path":[{"kind":"paragraph","index":0}],"fieldRangeIndex":0}}],
        "records":[{"n":"값1"},{"n":"값2"}]}
    }"#).unwrap();
    let mut states = forms(&doc);
    states.insert(0, doc);
    for mut state in states {
        let preview = state.preview_template_operation_native(&request);
        println!("preview={preview:?}");
        let preview = preview.unwrap();
        assert_eq!(
            preview,
            state.execute_template_operation_native(&request).unwrap()
        );
        let values: Vec<_> = state.document().sections[0]
            .paragraphs
            .iter()
            .map(|p| p.text.as_str())
            .collect();
        assert!(
            values.contains(&"AB값1CD") && values.contains(&"AB값2CD"),
            "{values:?}"
        );
    }
}
