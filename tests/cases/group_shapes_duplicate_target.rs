//! 묶기 요청의 개체 주소가 중복되면 문서를 수정하지 않는다.

use rhwp::document_core::DocumentCore;
use serde_json::Value;

#[test]
fn group_shapes_rejects_duplicate_addresses_without_removing_neighbors() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Three shapes").unwrap();
    let mut add_shape = |character, kind| {
        let result = doc
            .create_shape_control_native(
                0,
                0,
                character,
                3000,
                2000,
                0,
                1500,
                true,
                "Square",
                kind,
                false,
                false,
                &[],
            )
            .unwrap();
        let result: Value = serde_json::from_str(&result).unwrap();
        (0, result["controlIdx"].as_u64().unwrap() as usize)
    };
    let first = add_shape(0, "rectangle");
    let second = add_shape(1, "line");
    let neighbor = add_shape(2, "ellipse");

    let before = doc.export_hwp_native().unwrap();
    let layout_before = doc.get_page_control_layout_native(0).unwrap();
    assert_ne!(first, second);
    assert_ne!(second, neighbor);
    for targets in [&[first, first][..], &[first, second, first][..]] {
        let error = doc.group_shapes_native(0, targets).unwrap_err();
        assert!(error.to_string().contains("중복"));
        assert_eq!(doc.export_hwp_native().unwrap(), before);
        assert_eq!(
            doc.get_page_control_layout_native(0).unwrap(),
            layout_before
        );
    }
}
