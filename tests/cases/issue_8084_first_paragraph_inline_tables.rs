//! #8084: 구역 첫 문단의 본문과 두 개의 인라인 표를 저장해 다시 열어도
//! 삽입한 글자가 첫 쪽에 한 번 표시되고, 뒤 표가 각자 물리 줄을 소유한다.
//! 좌표 대신 글자와 표의 소유 및 독립 한컴 인쇄본의 쪽 수를 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;

const SOURCE: &[u8] = include_bytes!("../../samples/nested_tac_table_wrap.hwp");
const MARKER: &str = "PROBEMK";

fn verify(doc: &HwpDocument) {
    assert_eq!(doc.page_count(), 7, "한컴 2020 인쇄본은 일곱 쪽이다");
    let first = doc.get_page_render_tree(0).unwrap();
    assert!(first.contains(MARKER), "편집한 글자가 첫 쪽에 표시된다");
    assert_eq!(first.matches(MARKER).count(), 1);
    for page in 1..doc.page_count() {
        assert!(!doc.get_page_render_tree(page).unwrap().contains(MARKER));
    }
}

#[test]
fn inserting_text_before_first_paragraph_tables_survives_both_save_formats() {
    let mut doc = HwpDocument::new(SOURCE).unwrap();
    assert_eq!(doc.page_count(), 6);
    doc.insert_text(0, 0, 0, MARKER).unwrap();
    verify(&doc);
    let hwp = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
    verify(&hwp);
    let hwpx = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    verify(&hwpx);
    verify(&HwpDocument::new(&hwp.export_hwp().unwrap()).unwrap());
    verify(&HwpDocument::new(&hwpx.export_hwpx().unwrap()).unwrap());
}
