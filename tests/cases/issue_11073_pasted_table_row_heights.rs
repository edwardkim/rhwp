//! 검사 유형: 고정형과 관계형. 표를 복사해 붙인 뒤에도 뒤에 있는 표의 높이가 그대로인지 쪽수로 본다.
//! 주석 갱신 2026-12-28T19:30:00+09:00. 새 파일.
//! 고정한 쪽수는 붙인 뒤 저장한 파일을 한글 2024로 인쇄한 값이다.

use rhwp::wasm_api::HwpDocument;

/// 같은 자리에 표를 둘 만든다. 하나는 새로 넣고, 하나는 그 표를 복사해 붙이거나 새로 넣는다.
fn with_two_tables(name: &str, para: usize, paste: bool) -> HwpDocument {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let created: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, para, 2, 2, 2).unwrap()).unwrap();
    let index = |key: &str| created[key].as_u64().unwrap() as usize;
    if paste {
        doc.copy_control_native(0, index("paraIdx"), &[], index("controlIdx"))
            .unwrap();
        doc.paste_control_native(0, para, 1).unwrap();
    } else {
        doc.create_table_native(0, para, 1, 2, 2).unwrap();
    }
    doc
}

#[test]
fn pasted_table_does_not_stretch_the_tables_below() {
    for (name, para) in [
        ("kps-ai.hwp", 16),
        ("issue5699/37787_regulatory_impact.hwp", 12),
    ] {
        assert_eq!(
            with_two_tables(name, para, true).page_count(),
            with_two_tables(name, para, false).page_count(),
            "{name}"
        );
    }
}

#[test]
fn pasted_table_keeps_the_page_count_after_save() {
    let doc = with_two_tables("kps-ai.hwp", 16, true);
    assert_eq!(doc.page_count(), 78, "편집 화면");
    let saved = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    assert_eq!(saved.page_count(), 78, "다시 열기");
}
