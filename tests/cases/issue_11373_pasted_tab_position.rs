//! 고정형: 한/글 클립보드 문서모델(hwpjson)의 탭 위치를 붙여넣은 문서가 그대로 갖는지 검사한다(#11373).
//! 주석 갱신: 2027-01-02 22:45 KST (+09:00). 새 파일이다.
//! 시각 측정: 비해당. 탭 위치 값만 검사한다.
//!
//! 클립보드의 `po` 는 HWP 바이너리와 같은 두 배 단위다. 값은 한/글이 HWPX 로 저장한 오른쪽 탭
//! (`hp:case` 38976, `hp:default` 77952)에서 옮겼다. 수정 전 devel 은 155904 였다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::hwpjson::hwpjson_to_hwpx_parts;
use rhwp::parser::hwpx::header::parse_hwpx_header;
use rhwp::wasm_api::HwpDocument;

const PASTED: u32 = 77952;

fn model() -> String {
    serde_json::json!({
        "ro": {"hp": "p0", "p0": {"id": 0, "ru": [{"cp": "", "pp": "", "ch": [{"t": "가"}]}]}},
        "tp": {"t0": {"id": 0, "al": false, "ar": false, "tp": [{"po": PASTED, "ty": 1, "le": 0}]}}
    })
    .to_string()
}

#[test]
fn clipboard_tab_position_is_already_in_double_units() {
    let parts = hwpjson_to_hwpx_parts(&model()).unwrap();
    let (info, _) = parse_hwpx_header(&parts.header_xml).unwrap();
    let tabs: Vec<u32> = info
        .tab_defs
        .iter()
        .flat_map(|def| &def.tabs)
        .map(|tab| tab.position)
        .collect();
    assert_eq!(tabs, [PASTED]);
}

#[test]
fn pasted_tab_position_survives_saving() {
    fn check(doc: &HwpDocument) {
        let right: Vec<u32> = doc
            .document()
            .doc_info
            .tab_defs
            .iter()
            .flat_map(|def| &def.tabs)
            .map(|tab| tab.position)
            .collect();
        assert_eq!(right, [PASTED]);
    }
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.paste_hwp_json_native(0, 0, 0, &model()).unwrap();
    check(&doc);
    for bytes in [doc.export_hwp().unwrap(), doc.export_hwpx().unwrap()] {
        check(&HwpDocument::new(&bytes).unwrap());
    }
}
