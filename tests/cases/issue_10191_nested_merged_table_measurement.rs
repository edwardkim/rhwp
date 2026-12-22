//! [고정형] 여러 행을 걸치는 셀에 중첩된 자리차지 표가 있는 긴 표의
//! 반복 측정 개선에서 전체 쪽수와 끝 조각의 텍스트 보존을 확인한다.
//! 실제 142쪽 SVG 동일성 및 단계별 성능은 issue 10191 검증 자료에 기록한다.

use rhwp::document_core::DocumentCore;

#[test]
fn repeated_row_frame_measurement_preserves_long_table_pages() {
    let bytes = include_bytes!("../../samples/issue10191/nested-merged-clean.hwpx");
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    assert_eq!(doc.page_count(), 142);
    let first = doc.get_page_text_layout_native(0).unwrap();
    let last = doc.get_page_text_layout_native(141).unwrap();
    assert!(!first.is_empty());
    assert!(!last.is_empty());
    assert_ne!(first, last);
}
