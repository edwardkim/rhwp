//! #9439: a full original WMF crop is lowered into the HWP picture frame.
use rhwp::{
    model::{control::Control, image::Picture, paragraph::Paragraph},
    DocumentCore,
};

fn collect_pictures<'a>(paragraphs: &'a [Paragraph], pictures: &mut Vec<&'a Picture>) {
    for paragraph in paragraphs {
        for control in &paragraph.controls {
            match control {
                Control::Picture(picture) => pictures.push(picture),
                Control::Table(table) => {
                    for cell in &table.cells {
                        collect_pictures(&cell.paragraphs, pictures);
                    }
                }
                _ => {}
            }
        }
    }
}

fn pictures(doc: &rhwp::model::document::Document) -> Vec<&Picture> {
    let mut pictures = Vec::new();
    for section in &doc.sections {
        collect_pictures(&section.paragraphs, &mut pictures);
    }
    pictures
}

#[test]
fn full_wmf_crop_preserves_frame_and_partial_crop_keeps_original_coordinates() {
    let source = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9419/kaf_appendix_2020.hwpx"
    ))
    .unwrap();
    let before = pictures(source.document());
    let snapshot = source.prepare_hwp_export_snapshot();
    let projected = pictures(snapshot.document());
    assert_eq!(before.len(), projected.len());
    for width in [41071, 45318] {
        let initial = before.iter().find(|pic| pic.common.width == width).unwrap();
        let converted = projected
            .iter()
            .find(|pic| pic.common.width == width)
            .unwrap();
        assert_ne!(initial.crop.right, width as i32);
        assert_eq!(converted.crop.right, width as i32);
        assert_eq!(converted.crop.bottom, converted.common.height as i32);
        assert_eq!(converted.img_dim, (0, 0));
        assert_eq!(
            converted.crop_reference_size(),
            Some((converted.common.width, converted.common.height))
        );
    }
    let partial_before = before.iter().find(|pic| pic.common.width == 47985).unwrap();
    let partial_after = projected
        .iter()
        .find(|pic| pic.common.width == 47985)
        .unwrap();
    assert_eq!(
        partial_before.render_crop_rect(),
        partial_after.render_crop_rect()
    );
    let reopened = DocumentCore::from_bytes(&snapshot.serialize().unwrap()).unwrap();
    assert_eq!(source.page_count(), 54);
    assert_eq!(reopened.page_count(), 54);
    for width in [41071, 45318] {
        let actual = pictures(reopened.document())
            .into_iter()
            .find(|pic| pic.common.width == width)
            .unwrap();
        assert_eq!(
            actual.crop_reference_size(),
            Some((actual.common.width, actual.common.height))
        );
    }
}
