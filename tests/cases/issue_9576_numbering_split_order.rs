//! #9576: list marker width is resolved before split and batched text reflow.
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

fn line_info(doc: &HwpDocument) -> Value {
    let length = doc.get_paragraph_length(0, 1).unwrap();
    serde_json::from_str(&doc.get_line_info(0, 1, length).unwrap()).unwrap()
}

#[test]
fn split_numbering_and_batch_edit_use_the_same_line_width() {
    let mut original = HwpDocument::create_empty();
    original.create_blank_document_native().unwrap();
    let text: String = "ab 가나 ".repeat(40).chars().take(58).collect();
    original.insert_text_native(0, 0, 0, &text).unwrap();
    let id = original
        .create_numbering(r#"{"levelFormats":["^1)"],"numberFormats":[2],"startNumber":1}"#);
    original
        .apply_para_format_native(
            0,
            0,
            &format!(r#"{{"headType":"Number","numberingId":{id},"paraLevel":0}}"#),
        )
        .unwrap();
    let bytes = original.export_hwp().unwrap();
    let mut a = HwpDocument::new(&bytes).unwrap();
    a.split_paragraph_native(0, 0, 1, None).unwrap();
    a.insert_text_native(0, 1, 6, "시집가").unwrap();
    let mut b = HwpDocument::new(&bytes).unwrap();
    b.insert_text_native(0, 0, 7, "시집가").unwrap();
    b.split_paragraph_native(0, 0, 1, None).unwrap();
    let mut c = HwpDocument::new(&bytes).unwrap();
    c.begin_batch_native().unwrap();
    c.split_paragraph_native(0, 0, 1, None).unwrap();
    c.insert_text_native(0, 1, 6, "시집가").unwrap();
    c.end_batch_native().unwrap();
    let expected = line_info(&a);
    assert_eq!(expected["lineCount"], 2);
    assert_eq!(expected["charStart"], 59);
    for doc in [a, b, c] {
        assert_eq!(line_info(&doc), expected);
        let saved = doc.export_hwp().unwrap();
        assert_eq!(line_info(&HwpDocument::new(&saved).unwrap()), expected);
    }
}
