//! #9661: a section-level page definition edit applies to all its source secd controls.
use rhwp::{model::control::Control, DocumentCore};

fn assert_page_settings(doc: &DocumentCore) {
    let section = &doc.document().sections[0];
    assert!(section.section_def.page_def.landscape);
    assert_eq!(section.section_def.page_def.margin_left, 7087);
    let definitions: Vec<_> = section
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .filter_map(|ctrl| {
            if let Control::SectionDef(def) = ctrl {
                Some(&def.page_def)
            } else {
                None
            }
        })
        .collect();
    assert!(!definitions.is_empty());
    for page in definitions {
        assert!(page.landscape);
        assert_eq!(page.margin_left, 7087);
    }
}

#[test]
fn all_source_section_definitions_keep_page_edits_after_reopening() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue-505-equations.hwp")).unwrap();
    let source_defs = doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .filter(|ctrl| matches!(ctrl, Control::SectionDef(_)))
        .count();
    assert_eq!(source_defs, 4);
    doc.set_page_def_native(0, r#"{"landscape":true,"marginLeft":7087}"#)
        .unwrap();
    assert_page_settings(&doc);
    for hwp in [true, false] {
        let mut bytes = if hwp {
            doc.export_hwp_native()
        } else {
            doc.export_hwpx_native()
        }
        .unwrap();
        for _ in 0..2 {
            let saved = DocumentCore::from_bytes(&bytes).unwrap();
            assert_page_settings(&saved);
            if hwp {
                assert_eq!(
                    saved.document().sections[0]
                        .paragraphs
                        .iter()
                        .flat_map(|p| &p.controls)
                        .filter(|ctrl| matches!(ctrl, Control::SectionDef(_)))
                        .count(),
                    source_defs
                );
            }
            bytes = if hwp {
                saved.export_hwp_native()
            } else {
                saved.export_hwpx_native()
            }
            .unwrap();
        }
    }
}
