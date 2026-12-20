//! A moved page start must not be followed by its obsolete stored reset.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;

#[test]
fn formatting_growth_keeps_current_page_membership_after_save() {
    let mut doc =
        HwpDocument::from_bytes(include_bytes!("../../samples/issue8799/f17.hwp")).unwrap();
    let font = doc.find_or_create_font_id("Noto Sans KR");
    let props = serde_json::json!({"fontId":font,"fontSize":1500,"bold":true,"italic":true,"underline":true});
    doc.apply_char_format(0, 2, 0, 56, &props.to_string())
        .unwrap();
    let count = doc.page_count();
    assert_eq!(count, 3);
    for hwpx in [false, true] {
        let mut output = if hwpx {
            doc.export_hwpx().unwrap()
        } else {
            doc.export_hwp().unwrap()
        };
        for _ in 0..2 {
            let reopened = HwpDocument::from_bytes(&output).unwrap();
            assert_eq!(reopened.page_count(), count, "hwpx={hwpx}");
            let layout = reopened.get_page_text_layout_native(1).unwrap();
            assert!(layout.contains("서울창업허브 창동 센터장 귀하"));
            assert!(layout.contains("제품 소개서"));
            output = if hwpx {
                reopened.export_hwpx().unwrap()
            } else {
                reopened.export_hwp().unwrap()
            };
        }
    }
}
