//! 관계형 검사. [#10837] 바탕쪽이 있는 문서는 HML 저장을 이유와 함께 거절한다(말없이 빼지 않는다).
//! 주석 갱신 2026-12-26 19:10 KST, 새 파일.
//!
//! HML 읽기·쓰기에는 바탕쪽을 옮기는 코드가 없다. 저장 전 검사(`validate_section`)는 구역의 `flags` 와
//! 제본 방향만 보았고, HML 로 연 문서에 바탕쪽을 만들어도 `flags` 는 0 이라 걸리지 않았다. 그래서
//! `exportHml()` 이 성공하면서 바탕쪽과 그 글이 저장본에서 빠졌다.
//!
//! 기대값은 HML 저장의 기존 계약에서 온다: 옮기지 못하는 내용이 있으면 이유를 알리고 거절한다
//! (`HML_UNSUPPORTED_IR`). 바탕쪽을 지우면 다시 저장되고, 바탕쪽을 옮길 수 있는 HWPX 로는 그대로 저장된다.
//!
//! 조판·렌더링을 바꾸지 않는 저장 전 검사라 시각 측정 대상이 아니다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;

/// 이슈가 확인한 저장소의 HML 네 개.
const SOURCES: [&str; 4] = [
    "aligns.hml",
    "exambank_math_equations_min.hml",
    "formatting_table.hml",
    "var_align_center.hml",
];

const MASTER_PAGE_TEXT: &str = "바탕글자";
const BLOCKER_PATH: &str = "/HWPML/BODY/SECTION[0]/P[0]/TEXT/SECDEF/MASTERPAGE";

fn open(name: &str) -> HwpDocument {
    let path = format!(
        "{}/fuzz/corpus/parse_hml/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    HwpDocument::from_bytes(&bytes).unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// 양 쪽 바탕쪽을 만들고 글을 넣는다. 바탕쪽의 `applyTo`(16 + 번호)를 돌려준다.
fn add_master_page(doc: &mut HwpDocument) -> u8 {
    let created: serde_json::Value = serde_json::from_str(
        &doc.create_master_page_native(0, r#"{"applyTo":0}"#)
            .expect("바탕쪽 만들기"),
    )
    .expect("바탕쪽 만들기 결과");
    let apply_to = u8::try_from(created["applyTo"].as_u64().expect("applyTo")).expect("applyTo");
    doc.insert_text_in_header_footer_native(0, true, apply_to, 0, 0, MASTER_PAGE_TEXT)
        .expect("바탕쪽에 글 넣기");
    let master_pages = &doc.document().sections[0].section_def.master_pages;
    assert_eq!(master_pages.len(), 1, "바탕쪽이 하나 생긴다");
    assert_eq!(master_pages[0].paragraphs[0].text, MASTER_PAGE_TEXT);
    apply_to
}

/// JS 쪽이 보는 저장 가능 상태(`getHmlSaveState()`).
fn save_state(doc: &HwpDocument) -> serde_json::Value {
    serde_json::from_str(&doc.get_hml_save_state()).expect("저장 상태 JSON")
}

fn body_texts(doc: &HwpDocument) -> Vec<String> {
    doc.document()
        .sections
        .iter()
        .flat_map(|section| &section.paragraphs)
        .map(|paragraph| paragraph.text.clone())
        .collect()
}

#[test]
fn issue_10837_master_page_blocks_hml_save_with_a_reason() {
    for name in SOURCES {
        let mut doc = open(name);
        doc.export_hml_native()
            .unwrap_or_else(|error| panic!("{name}: 원본은 그대로 저장된다: {error}"));
        let state = save_state(&doc);
        assert_eq!(state["hmlSavable"], true, "{name}: 원본의 저장 상태");
        assert_eq!(state["blockers"], serde_json::json!([]), "{name}");

        add_master_page(&mut doc);

        let error = match doc.export_hml_native() {
            Err(error) => error,
            Ok(bytes) => panic!(
                "{name}: 바탕쪽을 옮기지 못하므로 저장을 거절해야 한다(저장본에 바탕쪽 글이 {})",
                if String::from_utf8_lossy(&bytes).contains(MASTER_PAGE_TEXT) {
                    "있다"
                } else {
                    "없다"
                }
            ),
        };
        let blockers = error.blockers();
        assert_eq!(
            blockers.len(),
            1,
            "{name}: 막는 이유는 바탕쪽 하나다: {error}"
        );
        assert_eq!(blockers[0].code, "HML_UNSUPPORTED_IR", "{name}");
        assert_eq!(blockers[0].xml_path, BLOCKER_PATH, "{name}");
        assert!(
            blockers[0].message.contains("master pages"),
            "{name}: {}",
            blockers[0].message
        );
        assert_eq!(
            doc.hml_export_preflight(),
            Err(error.clone()),
            "{name}: 저장 전 검사와 저장이 같은 이유를 낸다"
        );

        let state = save_state(&doc);
        assert_eq!(state["hmlSavable"], false, "{name}: 저장 상태");
        assert_eq!(
            state["blockers"],
            serde_json::json!([{
                "code": "HML_UNSUPPORTED_IR",
                "xmlPath": BLOCKER_PATH,
                "message": blockers[0].message,
                "preserved": false,
            }]),
            "{name}"
        );
    }
}

/// 바탕쪽을 지우면 막을 이유가 없다. 저장본을 다시 열면 본문이 원본과 같다.
#[test]
fn issue_10837_deleting_the_master_page_allows_hml_save_again() {
    for name in SOURCES {
        let original = open(name);
        let mut doc = open(name);
        let apply_to = add_master_page(&mut doc);
        assert!(
            doc.export_hml_native().is_err(),
            "{name}: 바탕쪽이 있는 동안"
        );

        doc.delete_master_page_native(0, apply_to)
            .expect("바탕쪽 지우기");

        assert_eq!(save_state(&doc)["hmlSavable"], true, "{name}: 저장 상태");
        let saved = doc
            .export_hml_native()
            .unwrap_or_else(|error| panic!("{name}: 바탕쪽을 지운 뒤: {error}"));
        assert!(!String::from_utf8_lossy(&saved).contains(MASTER_PAGE_TEXT));
        let reopened = HwpDocument::from_bytes(&saved).expect("저장본 다시 열기");
        assert_eq!(body_texts(&reopened), body_texts(&original), "{name}: 본문");
    }
}

/// 바탕쪽을 옮길 수 있는 HWPX 저장은 막지 않고, 바탕쪽과 그 글이 저장본에 남는다.
#[test]
fn issue_10837_master_page_still_saves_to_hwpx() {
    for name in SOURCES {
        let mut doc = open(name);
        add_master_page(&mut doc);

        let saved = doc
            .export_hwpx_native()
            .unwrap_or_else(|error| panic!("{name}: HWPX 저장: {error}"));
        let reopened = HwpDocument::from_bytes(&saved).expect("HWPX 저장본 다시 열기");
        let master_pages = &reopened.document().sections[0].section_def.master_pages;
        assert_eq!(master_pages.len(), 1, "{name}: 바탕쪽 수");
        assert_eq!(
            master_pages[0].paragraphs[0].text, MASTER_PAGE_TEXT,
            "{name}"
        );
    }
}
