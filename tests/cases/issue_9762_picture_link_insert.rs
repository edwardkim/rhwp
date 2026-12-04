//! A text hyperlink beside a picture must preserve existing fields and the picture slot.

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;

const TEXT: &str = "😀 Older Middle Newer End";
const OLD: &str = "https://example.org/old";
const NEW: &str = "https://example.org/new;a";
const NEW_RANGE: (usize, usize) = (15, 20);
const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0,
    0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31, 0, 3, 3, 2, 0,
    239, 191, 151, 217, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

fn target_paragraph<'a>(doc: &'a DocumentCore, target: &HyperlinkTarget) -> &'a Paragraph {
    let owner = &doc.document().sections[target.section].paragraphs[target.para];
    if let Some(&(control, cell, paragraph)) = target.cell_path.last() {
        let Control::Table(table) = &owner.controls[control] else {
            panic!("missing fixture table");
        };
        &table.cells[cell].paragraphs[paragraph]
    } else {
        owner
    }
}

fn picture_positions(doc: &DocumentCore, target: &HyperlinkTarget) -> Vec<usize> {
    let para = target_paragraph(doc, target);
    let positions = para.control_text_positions();
    para.controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            if !matches!(control, Control::Picture(_)) {
                return None;
            }
            assert_eq!(
                doc.get_control_image_data_native(
                    target.section,
                    target.para,
                    &target.cell_path,
                    index
                )
                .unwrap(),
                PNG
            );
            Some(positions[index])
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LinkOperation<'a> {
    Update,
    Replace(&'a str),
    Remove,
}

fn check_reopened_link_operation(operation: LinkOperation<'_>) {
    for with_cell in [false, true] {
        for anchors in [
            &[][..],
            &[23],
            &[NEW_RANGE.0],
            &[NEW_RANGE.1],
            &[NEW_RANGE.0, NEW_RANGE.1],
        ] {
            let (mut doc, target) = source(with_cell, anchors);
            let original_link = doc.hyperlinks_native(&target).unwrap().remove(0);
            doc.insert_hyperlink_native(&target, NEW_RANGE.0, NEW_RANGE.1, NEW)
                .unwrap();
            for input_hwpx in [false, true] {
                let mut reopened = DocumentCore::from_bytes(&save(&doc, input_hwpx)).unwrap();
                let new_link = reopened.hyperlinks_native(&target).unwrap().remove(1);
                let updated_url = "https://example.org/updated";
                let label = match operation {
                    LinkOperation::Replace(text) => text,
                    _ => "Newer",
                };
                let label_len = label.chars().count();
                let result = match operation {
                    LinkOperation::Update => reopened
                        .update_hyperlink_native(&target, new_link.field_id, updated_url)
                        .map(|_| ()),
                    LinkOperation::Replace(_) => reopened
                        .replace_hyperlink_text_native(&target, new_link.field_id, label)
                        .map(|_| ()),
                    LinkOperation::Remove => {
                        reopened.remove_hyperlink_native(&target, new_link.field_id)
                    }
                };
                assert!(result.is_ok(), "{operation:?}, cell={with_cell}, hwpx={input_hwpx}, anchors={anchors:?}: {result:?}");

                for output_hwpx in [false, true] {
                    let saved = DocumentCore::from_bytes(&save(&reopened, output_hwpx)).unwrap();
                    let expected_anchors: Vec<_> = anchors
                        .iter()
                        .map(|&anchor| {
                            if anchor >= NEW_RANGE.1 {
                                anchor - (NEW_RANGE.1 - NEW_RANGE.0) + label_len
                            } else {
                                anchor
                            }
                        })
                        .collect();
                    assert_eq!(picture_positions(&saved, &target), expected_anchors);
                    let para = target_paragraph(&saved, &target);
                    assert!(para
                        .field_ranges
                        .iter()
                        .all(|range| range.inner_slot_count == 0));
                    let links = saved.hyperlinks_native(&target).unwrap();
                    assert_eq!(links[0], original_link);
                    assert_eq!(para.text, TEXT.replace("Newer", label));
                    if operation == LinkOperation::Remove {
                        assert_eq!(links.len(), 1);
                    } else {
                        assert_eq!(links.len(), 2);
                        let link = &links[1];
                        assert_eq!(link.field_id, new_link.field_id);
                        assert_eq!(link.start, NEW_RANGE.0);
                        assert_eq!(link.end, NEW_RANGE.0 + label_len);
                        assert_eq!(link.text, label);
                        assert_eq!(
                            link.uri,
                            if operation == LinkOperation::Update {
                                updated_url
                            } else {
                                NEW
                            }
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn updates_reopened_text_links_beside_pictures() {
    check_reopened_link_operation(LinkOperation::Update);
}

#[test]
fn replaces_reopened_text_links_beside_pictures() {
    for label in ["😀 Updated", "새😀"] {
        check_reopened_link_operation(LinkOperation::Replace(label));
    }
}

#[test]
fn removes_reopened_text_links_beside_pictures() {
    check_reopened_link_operation(LinkOperation::Remove);
}

fn source(with_cell: bool, anchors: &[usize]) -> (DocumentCore, HyperlinkTarget) {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    let mut target = HyperlinkTarget::body(0, 0);
    if with_cell {
        doc.create_table_native(0, 0, 0, 1, 1).unwrap();
        let (paragraph, control) = doc.document().sections[0]
            .paragraphs
            .iter()
            .enumerate()
            .find_map(|(paragraph, p)| {
                p.controls
                    .iter()
                    .position(|c| matches!(c, Control::Table(_)))
                    .map(|control| (paragraph, control))
            })
            .unwrap();
        target.para = paragraph;
        target.cell_path.push((control, 0, 0));
        doc.insert_text_in_cell_native(0, paragraph, control, 0, 0, 0, TEXT)
            .unwrap();
    } else {
        doc.insert_text_native(0, 0, 0, TEXT).unwrap();
    }
    doc.insert_hyperlink_native(&target, 2, 7, OLD).unwrap();
    for &anchor in anchors {
        if with_cell {
            doc.insert_picture_in_cell_native(
                0,
                target.para,
                anchor,
                &target.cell_path,
                PNG,
                3000,
                3000,
                1,
                1,
                "png",
                "fixture",
                None,
                None,
            )
            .unwrap();
        } else {
            doc.insert_picture_native(
                0,
                target.para,
                anchor,
                &[],
                PNG,
                3000,
                3000,
                1,
                1,
                "png",
                "fixture",
                None,
                None,
            )
            .unwrap();
        }
    }
    (doc, target)
}

fn save(doc: &DocumentCore, hwpx: bool) -> Vec<u8> {
    if hwpx {
        doc.export_hwpx_native()
    } else {
        doc.export_hwp_with_adapter_snapshot()
    }
    .unwrap()
}

fn check_cross_format_roundtrips(anchor_cases: &[&[usize]]) {
    for with_cell in [false, true] {
        for &anchors in anchor_cases {
            let (source, target) = source(with_cell, anchors);
            for input_hwpx in [false, true] {
                let mut doc = DocumentCore::from_bytes(&save(&source, input_hwpx)).unwrap();
                assert_eq!(picture_positions(&doc, &target), anchors);
                let links = doc.hyperlinks_native(&target).unwrap();
                doc.insert_hyperlink_native(&target, NEW_RANGE.0, NEW_RANGE.1, NEW)
                    .expect("insert a text link away from the picture slots");
                let verify = |doc: &DocumentCore| {
                    assert_eq!(picture_positions(doc, &target), anchors);
                    assert_eq!(target_paragraph(doc, &target).text, TEXT);
                    assert!(
                        target_paragraph(doc, &target)
                            .field_ranges
                            .iter()
                            .all(|field| field.inner_slot_count == 0),
                        "a boundary picture must remain outside the text hyperlink"
                    );
                    let after = doc.hyperlinks_native(&target).unwrap();
                    assert_eq!(after.len(), 2);
                    assert_eq!(after[0], links[0]);
                    assert_eq!(
                        (
                            after[1].start,
                            after[1].end,
                            after[1].text.as_str(),
                            after[1].uri.as_str()
                        ),
                        (NEW_RANGE.0, NEW_RANGE.1, "Newer", NEW)
                    );
                };
                verify(&doc);
                for output_hwpx in [false, true] {
                    let reopened = DocumentCore::from_bytes(&save(&doc, output_hwpx)).unwrap();
                    verify(&reopened);
                    verify(&DocumentCore::from_bytes(&save(&reopened, output_hwpx)).unwrap());
                }
            }
        }
    }
}

#[test]
fn inserts_text_link_separated_from_pictures_and_keeps_cross_format_roundtrips() {
    check_cross_format_roundtrips(&[&[1], &[10], &[23], &[1, 10, 23]]);
}

#[test]
fn preserves_pictures_at_both_hyperlink_boundaries_in_roundtrips() {
    check_cross_format_roundtrips(&[&[NEW_RANGE.0], &[NEW_RANGE.1], &[NEW_RANGE.0, NEW_RANGE.1]]);
}

#[test]
fn refuses_a_picture_inside_the_new_link_and_preserves_the_document() {
    for in_cell in [false, true] {
        let (mut doc, target) = source(in_cell, &[17]);
        let before = save(&doc, false);
        assert!(doc
            .insert_hyperlink_native(&target, NEW_RANGE.0, NEW_RANGE.1, NEW)
            .is_err());
        assert_eq!(save(&doc, false), before);
        assert_eq!(picture_positions(&doc, &target), [17]);
    }
}

#[test]
fn reopened_editing_refuses_a_link_that_contains_a_picture() {
    for with_cell in [false, true] {
        let (source, target) = source(with_cell, &[4]);
        for hwpx in [false, true] {
            let mut doc = DocumentCore::from_bytes(&save(&source, hwpx)).unwrap();
            let link = doc.hyperlinks_native(&target).unwrap().remove(0);
            assert_eq!((link.start, link.end), (2, 7));
            assert_eq!(picture_positions(&doc, &target), [4]);
            let before = save(&doc, hwpx);
            assert!(doc
                .update_hyperlink_native(&target, link.field_id, NEW)
                .is_err());
            assert!(doc
                .replace_hyperlink_text_native(&target, link.field_id, "Changed")
                .is_err());
            assert!(doc.remove_hyperlink_native(&target, link.field_id).is_err());
            assert_eq!(save(&doc, hwpx), before);
        }
    }
}
