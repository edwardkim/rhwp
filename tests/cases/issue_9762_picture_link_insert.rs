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
    assert_eq!(para.text, TEXT);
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
