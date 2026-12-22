//! 관계형 회귀. 각주·미주 조회의 JSON을 파싱하면 원문 제어 문자를 복원한다.
use rhwp::document_core::DocumentCore;
use serde_json::Value;

#[test]
fn reported_endnote_json_is_valid() {
    let core = DocumentCore::from_bytes(include_bytes!("../../samples/3-09월_교육_통합_2023.hwp"))
        .unwrap();
    let info: Value =
        serde_json::from_str(&core.get_footnote_info_native(0, 11, 0).unwrap()).unwrap();
    assert!(info["texts"]
        .as_array()
        .unwrap()
        .iter()
        .any(|text| text.as_str().unwrap().contains('\t')));
}

#[test]
fn note_text_json_preserves_control_characters() {
    for endnote in [false, true] {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        let inserted = if endnote {
            core.insert_endnote_native(0, 0, 0)
        } else {
            core.insert_footnote_native(0, 0, 0)
        }
        .unwrap();
        let note: Value = serde_json::from_str(&inserted).unwrap();
        let para = note["paraIdx"].as_u64().unwrap() as usize;
        let ctrl = note["controlIdx"].as_u64().unwrap() as usize;
        let text = "A\tB\nC\"\\D";
        core.insert_text_in_footnote_native(0, para, ctrl, 0, 2, text)
            .unwrap();
        let info: Value =
            serde_json::from_str(&core.get_footnote_info_native(0, para, ctrl).unwrap()).unwrap();
        assert!(info["texts"][0].as_str().unwrap().ends_with(text));
        for save in [
            DocumentCore::export_hwp_with_adapter_snapshot,
            DocumentCore::export_hwpx_native,
        ] {
            let mut reopened = DocumentCore::from_bytes(&save(&core).unwrap()).unwrap();
            let read: Value =
                serde_json::from_str(&reopened.get_footnote_info_native(0, para, ctrl).unwrap())
                    .unwrap();
            assert_eq!(read["texts"], info["texts"]);
            let again = DocumentCore::from_bytes(&save(&reopened).unwrap()).unwrap();
            let read: Value =
                serde_json::from_str(&again.get_footnote_info_native(0, para, ctrl).unwrap())
                    .unwrap();
            assert_eq!(read["texts"], info["texts"]);
        }
    }
}
