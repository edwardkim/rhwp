//! A hyperlink ID shared by two ranges in one paragraph cannot identify an edit target.

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

fn save(doc: &DocumentCore, hwpx: bool) -> Vec<u8> {
    if hwpx {
        doc.export_hwpx_native()
    } else {
        doc.export_hwp_with_adapter_snapshot()
    }
    .unwrap()
}

#[test]
fn duplicate_link_ids_reject_mutations_without_affecting_unique_links() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    let target = HyperlinkTarget::body(0, 0);
    doc.insert_text_native(0, 0, 0, "Old / Next / Third")
        .unwrap();
    let first = doc
        .insert_hyperlink_native(&target, 0, 3, "https://example.org/first")
        .unwrap();
    let second = doc
        .insert_hyperlink_native(&target, 6, 10, "https://example.org/second")
        .unwrap();
    let third = doc
        .insert_hyperlink_native(&target, 13, 18, "https://example.org/third")
        .unwrap();
    let controls = &mut doc.document_mut().sections[0].paragraphs[0].controls;
    let field = controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Field(field) if field.field_id == second => Some(field),
            _ => None,
        })
        .unwrap();
    field.field_id = first;

    for input_hwpx in [false, true] {
        let mut reopened = DocumentCore::from_bytes(&save(&doc, input_hwpx)).unwrap();
        let before = reopened.hyperlinks_native(&target).unwrap();
        let ids: Vec<_> = before.iter().map(|link| link.field_id).collect();
        assert_eq!(ids, [first, first, third]);
        let before_bytes = save(&reopened, false);

        for result in [
            reopened.update_hyperlink_native(&target, first, "https://example.org/wrong"),
            reopened.replace_hyperlink_text_native(&target, first, "Wrong"),
        ] {
            assert!(result.unwrap_err().to_string().contains("필드 ID가 중복"));
        }
        assert!(reopened
            .remove_hyperlink_native(&target, first)
            .unwrap_err()
            .to_string()
            .contains("필드 ID가 중복"));
        assert_eq!(reopened.hyperlinks_native(&target).unwrap(), before);
        assert_eq!(save(&reopened, false), before_bytes);

        reopened
            .update_hyperlink_native(&target, third, "https://example.org/updated")
            .unwrap();
        for output_hwpx in [false, true] {
            let first_open = DocumentCore::from_bytes(&save(&reopened, output_hwpx)).unwrap();
            let second_open = DocumentCore::from_bytes(&save(&first_open, output_hwpx)).unwrap();
            for candidate in [first_open, second_open] {
                let links = candidate.hyperlinks_native(&target).unwrap();
                assert_eq!(&links[..2], &before[..2]);
                assert_eq!(links[2].field_id, third);
                assert_eq!(links[2].text, "Third");
                assert_eq!(links[2].uri, "https://example.org/updated");
            }
        }
    }
}
