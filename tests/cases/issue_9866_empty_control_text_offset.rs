//! #9866 빈 문단의 텍스트 위치와 편집 개체 위치를 구분한다.
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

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
fn issue_9866_empty_text_offsets() {
    let mut doc = text_document("");
    doc.insert_equation_native(0, 0, 0, "a", 1000, 0).unwrap();
    doc.insert_equation_native(0, 0, 0, "b", 1000, 0).unwrap();
    for state in std::iter::once(&doc).chain(forms(&doc).iter()) {
        let p = &state.document().sections[0].paragraphs[0];
        let offsets: Vec<_> = p
            .controls
            .iter()
            .zip(p.control_text_positions())
            .filter_map(|(c, p)| matches!(c, Control::Equation(_)).then_some(p))
            .collect();
        println!("text={:?} equations={offsets:?}", p.text);
        assert_eq!(offsets, [0, 0]);
    }
}
