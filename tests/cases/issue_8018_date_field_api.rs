//! 한컴 2020의 실제 DATE/SUMMERY 생성·한컴 2024의 재열기 Print (#8018).
use chrono::{Datelike, Local};
use rhwp::document_core::DocumentCore;
use rhwp::model::control::{Control, FieldType};
use serde_json::Value;

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn stale_current_date_is_refreshed_at_open_and_saved_as_a_real_field() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8018/date-fields-stale.hwpx"
    ))
    .unwrap();
    let now = Local::now();
    let expected = format!("{}년 {}월 {}일", now.year(), now.month(), now.day());
    for current in [
        &doc,
        &DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap(),
        &DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap(),
    ] {
        let fields = current.collect_all_fields();
        let date = fields
            .iter()
            .find(|f| f.field.field_type == FieldType::Date)
            .unwrap();
        assert_eq!(date.field.command, ":1년 2월 3일");
        assert_eq!(date.value, expected);
    }
}

#[test]
fn date_and_created_date_insert_in_body_table_and_header() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.set_document_summary_json(r#"{"createdAt":"2020-01-02T03:04:05Z"}"#)
        .unwrap();
    let date = json(
        &doc.insert_date_field_native(0, 0, 0, r#"{"kind":"date","format":"1/2/3"}"#)
            .unwrap(),
    );
    let offset = date["charOffset"].as_u64().unwrap() as usize;
    let created = json(
        &doc.insert_date_field_native(0, 0, offset, r#"{"kind":"docDate"}"#)
            .unwrap(),
    );
    assert_ne!(date["fieldId"], created["fieldId"]);
    let table = json(
        &doc.create_table_native(0, 0, created["charOffset"].as_u64().unwrap() as usize, 1, 1)
            .unwrap(),
    );
    let para = table["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = table["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_date_field_by_path_native(0, para, &[(ctrl, 0, 0)], 0, r#"{"kind":"date"}"#)
        .unwrap();
    doc.create_header_footer_native(0, true, 0).unwrap();
    doc.insert_field_in_hf_native(0, true, 0, 0, 0, 4).unwrap();
    let now = Local::now();
    let expected = format!("{}/{}/{}", now.year(), now.month(), now.day());
    for bytes in [
        doc.export_hwp_native().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        let fields = reopened.collect_all_fields();
        assert!(fields
            .iter()
            .any(|f| f.value == expected && f.field.command == ":1/2/3"));
        assert!(fields
            .iter()
            .any(|f| f.field.field_type == FieldType::Summary
                && f.field.command == "$createtime"
                && f.value.starts_with("2020년 1월 2일")));
        assert!(fields
            .iter()
            .any(|f| f.field.field_type == FieldType::Date && !f.location.nested_path.is_empty()));
        assert!(reopened.document().sections[0].paragraphs.iter().flat_map(|p| &p.controls).any(|c| matches!(c, Control::Header(h) if h.paragraphs.iter().any(|p| p.controls.iter().any(|c| matches!(c, Control::Field(f) if f.field_type == FieldType::Date))))));
    }
}
