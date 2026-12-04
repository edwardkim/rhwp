//! #9784 — 표 셀에서 현재 줄 간격을 지정해도 저장된 줄 배치를 다시 쓰지 않는다.
use rhwp::document_core::DocumentCore;

const SAMPLE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/samples/inner-table-01.hwp"
));

#[test]
fn unchanged_cell_spacing_preserves_document_bytes_in_both_address_modes() {
    let sample = DocumentCore::from_bytes(SAMPLE).unwrap();
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let input = save(&sample).unwrap();
        let mut doc = DocumentCore::from_bytes(&input).unwrap();
        let unchanged = save(&doc).unwrap();
        doc.apply_para_format_in_cell_native(
            0,
            0,
            2,
            2,
            0,
            r#"{"lineSpacing":180,"lineSpacingType":"Percent"}"#,
        )
        .unwrap();
        assert!(
            save(&doc).unwrap() == unchanged,
            "직접 주소의 저장본이 바뀌었습니다"
        );
        doc.apply_para_format_in_cell_by_path(
            0,
            0,
            &[(2, 13, 4), (0, 0, 0)],
            r#"{"lineSpacing":130,"lineSpacingType":"Percent"}"#,
        )
        .unwrap();
        assert!(
            save(&doc).unwrap() == unchanged,
            "중첩 경로의 저장본이 바뀌었습니다"
        );
    }
}

#[test]
fn changed_cell_spacing_is_saved_in_both_address_modes() {
    let mut doc = DocumentCore::from_bytes(SAMPLE).unwrap();
    doc.apply_para_format_in_cell_native(0, 0, 2, 2, 0, r#"{"lineSpacing":195}"#)
        .unwrap();
    let nested = [(2, 13, 4), (0, 0, 0)];
    doc.apply_para_format_in_cell_by_path(0, 0, &nested, r#"{"lineSpacing":147}"#)
        .unwrap();
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let reopened = DocumentCore::from_bytes(&save(&doc).unwrap()).unwrap();
        let direct: serde_json::Value = serde_json::from_str(
            &reopened
                .get_cell_para_properties_at_native(0, 0, 2, 2, 0)
                .unwrap(),
        )
        .unwrap();
        let nested: serde_json::Value = serde_json::from_str(
            &reopened
                .get_cell_para_properties_at_by_path(0, 0, &nested)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(direct["lineSpacing"].as_f64(), Some(195.0));
        assert_eq!(nested["lineSpacing"].as_f64(), Some(147.0));
    }
}
