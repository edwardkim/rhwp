//! 관계형·고정형: 합성 HWPX 누름틀의 공개 API 및 재열기 계약. 화면 픽셀 측정 대상 아님.
//! 주석 갱신: 2026-12-21T21:30:00+09:00.
//! 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10192/analysis.md.
use rhwp::DocumentCore;

#[test]
fn issue10192_caption_public_setters_survive_reopen() {
    let data = include_bytes!("../../samples/issue10192/caption-fields.hwpx");
    let mut core = DocumentCore::from_bytes(data).unwrap();
    let (fields, lists) = core.collect_fields_and_lists();
    let names: Vec<_> = fields
        .iter()
        .map(|field| field.field.field_name().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "TABLE_CAP0",
            "CELL1",
            "CELL2",
            "PIC_CAP3",
            "TABLE_CAP4",
            "CELL5"
        ]
    );
    for field in &fields {
        let list = lists
            .iter()
            .find(|entry| entry.list_id == field.list_id)
            .unwrap();
        if field.field.field_name().unwrap().contains("CAP") {
            assert!(!list.is_cell);
            assert!(list.cell_index == 0 || list.cell_index == 65534);
        } else {
            assert!(list.is_cell);
        }
    }
    let captions: Vec<String> = fields
        .iter()
        .filter_map(|field| field.field.field_name())
        .filter(|name| name.starts_with("TABLE_CAP") || name.starts_with("PIC_CAP"))
        .map(str::to_owned)
        .collect();
    assert_eq!(captions.len(), 3);
    assert_eq!(fields.len(), 6);
    for name in &captions {
        core.set_field_value_by_name_at(name, 0, "Updated").unwrap();
    }
    for data in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&data).unwrap();
        let fields = reopened.collect_all_fields();
        for name in &captions {
            let field = fields
                .iter()
                .find(|field| field.field.field_name() == Some(name.as_str()))
                .unwrap();
            assert_eq!(field.value, "Updated");
        }
        assert_eq!(
            fields
                .iter()
                .filter(|field| field
                    .field
                    .field_name()
                    .is_some_and(|name| name.starts_with("CELL")))
                .count(),
            3
        );
    }
}
