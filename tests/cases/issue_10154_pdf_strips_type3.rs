//! 관계형·고정형: 합성 PDF의 이미지 샘플과 활성 문자 페인트 계약. 화면 px 고정 없음.
//! 주석 갱신: 2026-12-21T21:30:00+09:00.
//! 독립 합성 PDF 1쪽 직접 비교 Native 99.95%, fresh WASM 99.94%.
//! 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10154/analysis.md.
#![cfg(feature = "pdf-import")]
use rhwp::{
    model::{control::Control, shape::ShapeObject},
    DocumentCore,
};
#[test]
fn issue10154_indexed_strips_and_mixed_type3_keep_source_content() {
    let input = include_bytes!("../../pdf/issue10154/synthetic-strips-type3.pdf");
    let pdf =
        pdf_oxide::PdfDocument::from_bytes_with_limits(input.to_vec(), Default::default()).unwrap();
    let spans = pdf.extract_ordered_painted_spans_with_fonts(0).unwrap();
    let font = spans
        .iter()
        .find_map(|span| span.font.as_ref().filter(|font| font.subtype == "Type3"))
        .expect("Type3 resource provenance");
    assert_eq!(font.type3_empty_unicode, vec!['B', 'C']);
    let core = DocumentCore::from_pdf_bytes(input, &Default::default()).unwrap();
    let contract = |core: &DocumentCore| {
        let doc = core.document();
        let mut pictures = 0;
        let mut visible = String::new();
        let mut invisible = String::new();
        for ctrl in doc
            .sections
            .iter()
            .flat_map(|s| &s.paragraphs)
            .flat_map(|p| &p.controls)
        {
            match ctrl {
                Control::Picture(_) => pictures += 1,
                Control::Shape(shape) => {
                    let ShapeObject::Rectangle(rect) = shape.as_ref() else {
                        continue;
                    };
                    let Some(tb) = &rect.drawing.text_box else {
                        continue;
                    };
                    for p in &tb.paragraphs {
                        for (ch, &offset) in p.text.chars().zip(&p.char_offsets) {
                            let run = p
                                .char_shapes
                                .iter()
                                .rev()
                                .find(|run| run.start_pos <= offset)
                                .unwrap();
                            let cs = &doc.doc_info.char_shapes[run.char_shape_id as usize];
                            if cs
                                .text_paint
                                .is_some_and(|paint| !paint.fill && paint.width_mpt == 0)
                            {
                                invisible.push(ch);
                            } else {
                                visible.push(ch);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        assert_eq!(
            pictures, 1,
            "the three contiguous strips remain one editable image"
        );
        assert_eq!(visible, "A");
        assert_eq!(invisible, "BC");
        let image = image::load_from_memory(&doc.bin_data_content[0].data.load())
            .unwrap()
            .to_rgb8();
        assert_eq!(image.dimensions(), (32, 48));
        for y in 0..48 {
            assert_eq!(
                image.get_pixel(0, y).0,
                [((y / 16) * 60 + (y % 16) * 2) as u8; 3]
            );
        }
    };
    contract(&core);
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        contract(&DocumentCore::from_bytes(&bytes).unwrap());
    }
}
