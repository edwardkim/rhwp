//! A picture at the end of a cell paragraph must not absorb the previous text link.

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0,
    0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31, 0, 3, 3, 2, 0,
    239, 191, 151, 217, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

#[test]
fn cell_picture_insertion_keeps_existing_link_in_both_storage_formats() {
    let mut source = DocumentCore::new_empty();
    source.create_blank_document_native().unwrap();
    source.create_table_native(0, 0, 0, 1, 1).unwrap();
    let (parent, outer) = source.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(pi, paragraph)| {
            paragraph
                .controls
                .iter()
                .position(|control| matches!(control, Control::Table(_)))
                .map(|control| (pi, control))
        })
        .unwrap();
    let outer_path = [(outer, 0, 0)];
    source
        .create_table_in_cell_by_path_native(0, parent, &outer_path, 0, 1, 1, None, None, false)
        .unwrap();
    let target = HyperlinkTarget {
        section: 0,
        para: parent,
        cell_path: vec![outer_path[0], (0, 0, 0)],
    };
    let text = "앞링크 / 뒤링크 / 그림";
    source
        .insert_text_in_cell_by_path(0, parent, &target.cell_path, 0, text)
        .unwrap();
    source
        .insert_hyperlink_native(&target, 0, 3, "https://example.org/old")
        .unwrap();
    let before = source.hyperlinks_native(&target).unwrap();

    for offset in [9, text.chars().count()] {
        let mut doc = DocumentCore::from_bytes(&source.export_hwpx_native().unwrap()).unwrap();
        assert_eq!(doc.hyperlinks_native(&target).unwrap(), before);
        doc.insert_picture_in_cell_native(
            0,
            parent,
            offset,
            &target.cell_path,
            PNG,
            720,
            720,
            1,
            1,
            "png",
            "sample",
            None,
            None,
        )
        .unwrap();
        assert_eq!(doc.hyperlinks_native(&target).unwrap(), before);

        for hwpx in [false, true] {
            let save = |doc: &DocumentCore| {
                if hwpx {
                    doc.export_hwpx_native()
                } else {
                    doc.export_hwp_with_adapter_snapshot()
                }
                .unwrap()
            };
            let first = DocumentCore::from_bytes(&save(&doc)).unwrap();
            let again = DocumentCore::from_bytes(&save(&first)).unwrap();
            for reopened in [first, again] {
                assert_eq!(
                    reopened.hyperlinks_native(&target).unwrap(),
                    before,
                    "offset {offset}, HWPX {hwpx}"
                );
                assert_eq!(
                    reopened
                        .get_control_image_data_native(0, parent, &target.cell_path, 1)
                        .unwrap(),
                    PNG
                );
            }
        }
    }
}
