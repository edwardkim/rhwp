//! #9404: supplied timestamps and UTC FILETIME survive HWP/HWPX round trips.
use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn dates(core: &DocumentCore) -> Vec<String> {
    serde_json::from_str::<Value>(&core.get_memo_list_json())
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|memo| memo["date"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn imported_memo_and_reply_keep_the_original_instant() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "text").unwrap();
    let root: Value = serde_json::from_str(
        &core
            .insert_memo_json_native(
                0,
                0,
                0,
                1,
                r#"{"author":"A","text":"Root","date":"2025-01-01T00:05:17.123+09:00"}"#,
            )
            .unwrap(),
    )
    .unwrap();
    core.insert_memo_reply_json_native(
        root["id"].as_u64().unwrap() as u32,
        r#"{"author":"B","text":"Reply","date":"2025-01-02T00:05:17.456+09:00"}"#,
    )
    .unwrap();
    let expected = ["2024-12-31T15:05:17.123Z", "2025-01-01T15:05:17.456Z"];
    assert_eq!(dates(&core), expected);
    for hwp in [true, false] {
        let mut source = if hwp {
            core.export_hwp_native().unwrap()
        } else {
            core.export_hwpx_native().unwrap()
        };
        for _ in 0..2 {
            let reopened = DocumentCore::from_bytes(&source).unwrap();
            assert_eq!(dates(&reopened), expected);
            source = if hwp {
                reopened.export_hwp_native().unwrap()
            } else {
                reopened.export_hwpx_native().unwrap()
            };
        }
    }
    assert!(core
        .insert_memo_reply_json_native(
            root["id"].as_u64().unwrap() as u32,
            r#"{"author":"B","text":"Invalid","date":"not a date"}"#
        )
        .is_err());
    assert_eq!(dates(&core), expected);
}
