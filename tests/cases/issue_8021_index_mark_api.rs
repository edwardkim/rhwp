//! 관계형 회귀. 색인 표시의 키·주소·쪽 소속과 HWP/HWPX 저장 후 재열기 계약.
use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn marks(core: &DocumentCore) -> Vec<Value> {
    serde_json::from_str(&core.get_index_marks_native().unwrap()).unwrap()
}

#[test]
fn body_and_table_index_marks_survive_saving_and_removal() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "한글😀 색인").unwrap();
    core.add_bookmark_native(0, 0, 1, "기존 책갈피").unwrap();
    core.insert_index_mark_native(0, 0, 2, "첫째", "둘째😀")
        .unwrap();
    assert!(core.insert_index_mark_native(0, 0, 99, "범위", "").is_err());
    assert!(core.insert_index_mark_native(0, 0, 2, "", "").is_err());
    let table: Value =
        serde_json::from_str(&core.create_table_native(0, 0, 6, 1, 1).unwrap()).unwrap();
    let para = table["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = table["controlIdx"].as_u64().unwrap() as usize;
    let cell_path = [(ctrl, 0, 0)];
    core.insert_text_in_cell_native(0, para, ctrl, 0, 0, 0, "표 색인")
        .unwrap();
    core.insert_index_mark_by_path_native(0, para, &cell_path, 1, "표", "")
        .unwrap();
    let first = marks(&core);
    assert_eq!(first.len(), 2);
    assert_eq!(first[0]["firstKey"], "첫째");
    assert_eq!(first[0]["secondKey"], "둘째😀");
    assert_eq!(first[0]["offset"], 2);
    assert_eq!(first[0]["page"], 0);
    assert_eq!(first[1]["firstKey"], "표");
    assert_eq!(first[1]["offset"], 1);
    assert_eq!(first[1]["page"], 0);
    assert_eq!(
        first[1]["place"]["cellPath"],
        serde_json::json!([[ctrl, 0, 0]])
    );
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let mut reopened = DocumentCore::from_bytes(&save(&core).unwrap()).unwrap();
        assert_eq!(marks(&reopened), first);
        assert_eq!(
            reopened.get_text_range_native(0, 0, 0, 6).unwrap(),
            "한글😀 색인"
        );
        reopened.remove_index_mark_native(0, 0, 2).unwrap();
        // The table is in a different paragraph since create_table_native separates its host.
        reopened
            .remove_index_mark_by_path_native(0, para, &cell_path, 1)
            .unwrap();
        assert!(marks(&reopened).is_empty());
        let again = DocumentCore::from_bytes(&save(&reopened).unwrap()).unwrap();
        assert!(marks(&again).is_empty());
        assert_eq!(
            again.get_text_range_native(0, 0, 0, 6).unwrap(),
            "한글😀 색인"
        );
        assert!(again
            .get_bookmarks_native()
            .unwrap()
            .contains("기존 책갈피"));
    }
}

#[test]
fn stored_mark_is_reported_without_mutation() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue8684/indexmark_only_wide_table.hwpx"
    ))
    .unwrap();
    assert!(!marks(&core).is_empty());
}
