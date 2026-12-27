//! 한컴 2020 Print 1쪽의 마지막 표와 출처 문단을 같은 쪽에 순서대로 유지한다.
//! 고용노동부의 「2022년 전국노동조합 조직현황 분석」에서 마지막 표와 출처를
//! 발췌했다. 공공누리 제1유형, 국가정책연구포털 연구성과 1490000-202300069.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;

const SAMPLE: &[u8] = include_bytes!("../../tests/fixtures/kli-tail-pagination/extracted.hwp");
const LAST_SOURCE: &str = "OECD(공통) http://www.oecd.org/";

#[test]
fn saved_source_paragraph_stays_after_the_last_table_on_the_same_page() {
    let doc = DocumentCore::from_bytes(SAMPLE).expect("발췌 HWP 열기");
    assert_source_follows_table(&doc);

    let hwpx = doc.export_hwpx_native().expect("편집 없이 HWPX로 저장");
    let reopened = DocumentCore::from_bytes(&hwpx).expect("저장한 HWPX 다시 열기");
    assert!(reopened.document().layout_profile().hwp5_origin_hwpx());
    assert_source_follows_table(&reopened);
}

fn assert_source_follows_table(doc: &DocumentCore) {
    assert_eq!(doc.page_count(), 1, "한컴 Print와 같은 1쪽");

    let paragraphs = &doc.document().sections[0].paragraphs;
    let source_index = paragraphs
        .iter()
        .position(|para| para.text.contains(LAST_SOURCE))
        .expect("마지막 출처를 포함한 원본 문단");

    let pages = doc.dump_page_items_json(Some(0));
    let items = pages[0]["columns"][0]["items"]
        .as_array()
        .expect("첫 쪽 본문 조판 항목");
    let [.., table, source] = items.as_slice() else {
        panic!("마지막 표와 출처 문단이 첫 쪽에 있어야 한다");
    };
    assert_eq!(table["kind"], "table");
    assert_eq!(table["table"]["rowCount"], 36);
    assert_eq!(table["table"]["colCount"], 8);
    assert_eq!(source["kind"], "fullParagraph");
    assert_eq!(source["paraIndex"].as_u64(), Some(source_index as u64));
    assert!(doc
        .extract_page_text_native(0)
        .expect("첫 쪽에 렌더된 글")
        .contains(LAST_SOURCE));
}
