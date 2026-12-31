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
    // 이 편집본을 한글 2024로 인쇄하면 4쪽이다. 앞 쪽 끝 줄이 2쪽으로 넘어오면 2쪽 끝의 빈 문단
    // 두 개가 3쪽으로 밀리고, 3쪽의 마지막 줄 「서울창업허브 창동 센터장 귀하」가 4쪽으로 간다.
    assert_eq!(count, 4);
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
            let last = reopened.get_page_text_layout_native(3).unwrap();
            assert!(last.contains("서울창업허브 창동 센터장 귀하"));
            output = if hwpx {
                reopened.export_hwpx().unwrap()
            } else {
                reopened.export_hwp().unwrap()
            };
        }
    }
}
