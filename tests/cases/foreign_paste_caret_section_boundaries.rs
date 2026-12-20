//! #9868·#9869 외부 붙여넣기의 논리 캐럿과 구역 경계를 검증한다.
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::ColumnBreakType;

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
fn issue_9868_foreign_paste_same_logical_caret() {
    for two in [false, true] {
        let mut target = text_document("ABCD");
        target.insert_footnote_native(0, 0, 1).unwrap();
        let mut source = text_document("Z");
        if two {
            source.split_paragraph_native(0, 0, 1, None).unwrap();
            source.insert_text_native(0, 1, 0, "Y").unwrap();
        }
        target
            .paste_foreign_document_native(0, 0, 3, source.document().clone())
            .unwrap();
        let expected = if two {
            vec!["ABZ", "YCD"]
        } else {
            vec!["ABZCD"]
        };
        for state in std::iter::once(&target).chain(forms(&target).iter()) {
            let values: Vec<_> = state.document().sections[0]
                .paragraphs
                .iter()
                .map(|p| p.text.as_str())
                .collect();
            println!("two={two} paras={values:?}");
            assert_eq!(values, expected);
            let first = &state.document().sections[0].paragraphs[0];
            let notes: Vec<_> = first
                .controls
                .iter()
                .zip(first.control_text_positions())
                .filter_map(|(control, position)| {
                    matches!(control, Control::Footnote(_)).then_some(position)
                })
                .collect();
            assert_eq!(notes, [1]);
        }
    }
}

#[test]
fn issue_9869_foreign_paste_sections() {
    let mut source = text_document("ABCD");
    source.split_section_native(0, 0, 2).unwrap();
    source.insert_page_break_native(0, 0, 1).unwrap();
    source.insert_page_break_native(1, 0, 1).unwrap();
    let mut target = text_document("xy");
    target
        .paste_foreign_document_native(0, 0, 1, source.document().clone())
        .unwrap();
    for state in std::iter::once(&target).chain(forms(&target).iter()) {
        println!(
            "pages={} paragraphs={:?}",
            state.page_count(),
            state.document().sections[0]
                .paragraphs
                .iter()
                .map(|p| (&p.text, p.column_type))
                .collect::<Vec<_>>()
        );
        assert_eq!(state.page_count(), 4);
        assert_eq!(state.document().sections.len(), 1);
        let paragraphs = &state.document().sections[0].paragraphs;
        assert_eq!(
            paragraphs
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>(),
            ["xA", "B", "C", "Dy"]
        );
        assert!(paragraphs[1..]
            .iter()
            .all(|p| p.column_type == ColumnBreakType::Page));
    }
}
