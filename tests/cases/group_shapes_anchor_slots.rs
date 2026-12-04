use rhwp::document_core::DocumentCore;
use rhwp::model::{control::Control, shape::ShapeObject};
use serde_json::Value;

fn shape_at(doc: &mut DocumentCore, offset: usize, kind: &str) -> usize {
    let result: Value = serde_json::from_str(
        &doc.create_shape_control_native(
            0,
            0,
            offset,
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
    result["controlIdx"].as_u64().unwrap() as usize
}

fn check_group_anchor(trailing_control: bool) {
    let mut source = DocumentCore::new_empty();
    source.create_blank_document_native().unwrap();
    let mut page: Value = serde_json::from_str(&source.get_page_def_native(0).unwrap()).unwrap();
    page["height"] = 9000.into();
    page["marginTop"] = 1000.into();
    page["marginBottom"] = 1000.into();
    source.set_page_def_native(0, &page.to_string()).unwrap();
    let paragraph = "가 나 다 라 마 바 사 아 자 차 카 타 파 하 ".repeat(100);
    source.insert_text_native(0, 0, 0, &paragraph).unwrap();
    let first = shape_at(&mut source, 1409, "rectangle");
    let second = shape_at(&mut source, 1411, "ellipse");
    let trailing = trailing_control.then(|| shape_at(&mut source, 2300, "rectangle"));

    for export in [
        DocumentCore::export_hwp_native,
        DocumentCore::export_hwpx_native,
    ] {
        let mut doc = DocumentCore::from_bytes(&export(&source).unwrap()).unwrap();
        let result: Value = serde_json::from_str(
            &doc.group_shapes_native(0, &[(0, second), (0, first)])
                .unwrap(),
        )
        .unwrap();
        assert_eq!(result["paraIdx"].as_u64(), Some(0));
        assert_eq!(result["controlIdx"].as_u64(), Some(first as u64));

        let check = |candidate: &DocumentCore| {
            let paragraphs = &candidate.document().sections[0].paragraphs;
            assert_eq!(paragraphs.len(), 1);
            let parsed = &paragraphs[0];
            assert_eq!(parsed.text, paragraph);
            let positions = parsed.control_text_positions();
            assert_eq!(positions[first], 1409, "그룹의 첫 앵커를 보존해야 한다");
            if let Some(index) = trailing {
                assert_eq!(
                    positions[index - 1],
                    2300,
                    "다른 도형의 앵커를 보존해야 한다"
                );
            }
            let Control::Shape(shape) = &parsed.controls[first] else {
                panic!("그룹 컨트롤이 없습니다");
            };
            let ShapeObject::Group(group) = shape.as_ref() else {
                panic!("묶은 개체가 없습니다");
            };
            assert!(matches!(
                group.children.as_slice(),
                [ShapeObject::Rectangle(_), ShapeObject::Ellipse(_)]
            ));
        };
        check(&doc);
        let reopened = DocumentCore::from_bytes(&export(&doc).unwrap()).unwrap();
        check(&reopened);
        check(&DocumentCore::from_bytes(&export(&reopened).unwrap()).unwrap());
    }
}

#[test]
fn group_reuses_the_first_slot_in_a_split_paragraph() {
    check_group_anchor(false);
}

#[test]
fn group_leaves_the_following_control_in_its_slot() {
    check_group_anchor(true);
}
