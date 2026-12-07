//! HWPX 변환 후 종이 기준 어울림 도형이 앵커 쪽에 남는지 확인한다.
use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn add_shape(doc: &mut DocumentCore, position: usize, kind: &str) -> usize {
    let shape: Value = serde_json::from_str(
        &doc.create_shape_control_native(
            0,
            0,
            position,
            2000,
            1600,
            0,
            0,
            false,
            "Square",
            kind,
            false,
            false,
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    shape["controlIdx"].as_u64().unwrap() as usize
}

#[test]
fn floating_shapes_stay_on_the_anchor_page_after_hwp_to_hwpx() {
    let mut source = DocumentCore::new_empty();
    source.create_blank_document_native().unwrap();
    source
        .set_page_def_native(0, r#"{"height":9000,"marginTop":1000,"marginBottom":1000}"#)
        .unwrap();
    source
        .insert_text_native(
            0,
            0,
            0,
            &"가 나 다 라 마 바 사 아 자 차 카 타 파 하 ".repeat(24),
        )
        .unwrap();
    let ids = [
        add_shape(&mut source, 310, "rectangle"),
        add_shape(&mut source, 312, "ellipse"),
    ];
    let hwp = DocumentCore::from_bytes(&source.export_hwp_native().unwrap()).unwrap();
    let hwpx = DocumentCore::from_bytes(&hwp.export_hwpx_native().unwrap()).unwrap();
    let mut actual = Vec::new();
    for doc in [&hwp, &hwpx] {
        let anchors = doc.document().sections[0].paragraphs[0].control_text_positions();
        let pages: Vec<Value> = (0..doc.page_count())
            .map(|page| {
                serde_json::from_str(&doc.get_page_control_layout_native(page).unwrap()).unwrap()
            })
            .collect();
        for (&id, anchor) in ids.iter().zip([310, 312]) {
            assert_eq!(anchors[id], anchor);
            let cursor: Value =
                serde_json::from_str(&doc.get_cursor_rect_native(0, 0, anchor).unwrap()).unwrap();
            let shape_pages: Vec<_> = pages
                .iter()
                .enumerate()
                .filter_map(|(i, page)| {
                    page["controls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|shape| {
                            shape["secIdx"] == 0
                                && shape["paraIdx"] == 0
                                && shape["controlIdx"] == id
                        })
                        .then_some(i as u64 + 1)
                })
                .collect();
            actual.push((
                doc.page_count(),
                anchor,
                cursor["pageIndex"].as_u64().unwrap() + 1,
                shape_pages,
            ));
        }
    }
    eprintln!("{actual:?}");
    for (_, _, cursor_page, shape_pages) in actual {
        assert_eq!(shape_pages, [cursor_page]);
    }
}
