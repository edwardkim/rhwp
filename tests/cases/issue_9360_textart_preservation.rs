//! #9360: preserve the original HWPX textart subtree during unrelated paragraph edits.
use rhwp::model::control::Control;
use rhwp::parser::hwpx::parse_hwpx;
use rhwp::wasm_api::HwpDocument;

fn text_art(bytes: &[u8]) -> Vec<String> {
    let doc = parse_hwpx(bytes).unwrap();
    doc.sections[0]
        .paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.controls)
        .filter_map(|control| match control {
            Control::Unknown(unknown) => {
                let json = serde_json::to_value(unknown).unwrap();
                assert_eq!(
                    json["text_art_xml"].as_str(),
                    unknown.text_art_xml.as_deref()
                );
                unknown.text_art_xml.clone()
            }
            _ => None,
        })
        .collect()
}

#[test]
fn textart_survives_open_save_other_paragraph_edit_and_repeated_save() {
    let source = include_bytes!("../fixtures/issue9360/wordart-input.hwpx");
    let original = text_art(source);
    assert_eq!(original.len(), 1);
    assert!(original[0].contains("Synthetic WordArt"));
    let mut doc = HwpDocument::new(source).unwrap();
    assert_eq!(text_art(&doc.export_hwpx().unwrap()), original);
    doc.insert_text(0, 1, 0, "Edited: ").unwrap();
    let saved = doc.export_hwpx().unwrap();
    assert_eq!(text_art(&saved), original);
    let reopened = HwpDocument::new(&saved).unwrap();
    assert_eq!(
        reopened.get_text_range(0, 1, 0, 30).unwrap(),
        "Edited: Independent paragraph."
    );
    assert_eq!(text_art(&reopened.export_hwpx().unwrap()), original);
}
