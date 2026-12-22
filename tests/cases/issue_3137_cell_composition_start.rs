//! 관계형. 주석 작성 2026-12-20T08:52:56+09:00.
//! 합성한 표의 같은 편집 상태에서 조합용 패치의 시작점과 일반 셀 조회를 대조한다.
//! 실제 원본이나 독립 인쇄본이 없으므로 절대 좌표 및 Native·WASM raw를 단언하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{model::control::Control, DocumentCore};

#[test]
fn issue3137_composition_start_matches_flat_cell_cursor_after_each_edit() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.create_table_native(0, 0, 0, 1, 1).unwrap();
    let control = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|item| matches!(item, Control::Table(_)))
        .unwrap();
    core.insert_text_in_cell_native(0, 0, control, 0, 0, 0, "가")
        .unwrap();
    core.hit_test_native(0, 0.0, 0.0).unwrap();
    for (step, text) in ["ㅎ", "하", "한"].into_iter().enumerate() {
        let result = if step == 0 {
            core.insert_text_in_cell_native_deferred_pagination(0, 0, control, 0, 0, 1, text)
        } else {
            core.replace_text_in_cell_native_deferred_pagination(0, 0, control, 0, 0, 1, 1, text)
        }
        .unwrap();
        let result: serde_json::Value = serde_json::from_str(&result).unwrap();
        let expected = core
            .get_cursor_rect_in_cell_native(0, 0, control, 0, 0, 1)
            .unwrap();
        let expected: serde_json::Value = serde_json::from_str(&expected).unwrap();
        let geometry = &result["focusedCursorGeometry"];
        assert_eq!(
            geometry["startRect"], expected,
            "조합 단계 {step}: {result}"
        );
        assert_eq!(geometry["sourceCharOffset"], if step == 0 { 1 } else { 2 });
    }
    let deletion = core
        .delete_text_in_cell_native_deferred_pagination(0, 0, control, 0, 0, 1, 1)
        .unwrap();
    let deletion: serde_json::Value = serde_json::from_str(&deletion).unwrap();
    assert!(deletion["focusedCursorGeometry"]["startRect"].is_null());
}
