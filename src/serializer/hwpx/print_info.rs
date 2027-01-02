//! [Issue #10423] HWP 에서 연 문서의 인쇄 설정을 `settings.xml` 의 `PrintInfo` 로 적는다.
//!
//! 「모아 찍기」(`PrintMethod` 4) 같은 인쇄 설정은 HWP 에서는 DocInfo 의 `HWPTAG_DOC_DATA`
//! (`(u32 key, u32 value)` 쌍 목록), HWPX 에서는 `settings.xml` 의
//! `<config:config-item-set name="PrintInfo">` 에 있다. 원본 `settings.xml` 이 없는 문서를 HWPX 로
//! 저장할 때 이 값을 옮기지 않으면, 한글이 다시 열어 인쇄할 때 쪽 수·용지 방향이 원본과 달라진다.

use super::static_assets::SETTINGS_XML;
use crate::model::document::{
    Document, HWP5_DOC_DATA_KEY_PRINT_METHOD, HWP5_DOC_DATA_KEY_ZOOM_X, HWP5_DOC_DATA_KEY_ZOOM_Y,
};
use crate::parser::doc_info::doc_data_value;
use crate::parser::tags::HWPTAG_DOC_DATA;

/// `(PrintInfo 항목 이름, DOC_DATA 키, boolean 인가)`.
///
/// 순서는 한글 2022 가 HWP 를 HWPX 로 저장할 때 적는 순서다. 키와 이름의 짝은 값을 모두 다르게 둔
/// 견본을 한글 2022 로 HWPX 저장해 확인했다. 목록에 없는 DOC_DATA 키는 한글도 `PrintInfo` 에
/// 적지 않는다.
const PRINT_INFO_ITEMS: [(&str, u32, bool); 8] = [
    ("PrintAutoFootNote", 0x0006_400a, true),
    ("PrintAutoHeadNote", 0x0006_400e, true),
    ("PrintMethod", HWP5_DOC_DATA_KEY_PRINT_METHOD, false),
    ("OverlapSize", 0x0007_4010, false),
    ("PrintCropMark", 0x0006_401a, false),
    ("BinderHoleType", 0x0006_401d, false),
    ("ZoomX", HWP5_DOC_DATA_KEY_ZOOM_X, false),
    ("ZoomY", HWP5_DOC_DATA_KEY_ZOOM_Y, false),
];

/// DOC_DATA 의 인쇄 설정을 `PrintInfo` 로 넣은 `settings.xml`.
///
/// DOC_DATA 가 없거나 위 키가 하나도 없으면 `None` 이다. 한글 2022 도 이때는 `PrintInfo` 를 적지
/// 않는다.
pub(super) fn settings_xml_with_print_info(doc: &Document) -> Option<String> {
    let data = &doc
        .doc_info
        .extra_records
        .iter()
        .find(|record| record.tag_id == HWPTAG_DOC_DATA)?
        .data;
    let items: String = PRINT_INFO_ITEMS
        .iter()
        .filter_map(|&(name, key, is_boolean)| {
            let value = doc_data_value(data, key)?;
            let (kind, text) = if is_boolean {
                ("boolean", (value != 0).to_string())
            } else {
                ("short", (value as i16).to_string())
            };
            Some(format!(
                r#"<config:config-item name="{name}" type="{kind}">{text}</config:config-item>"#
            ))
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    let close = "</ha:HWPApplicationSetting>";
    Some(SETTINGS_XML.replace(
        close,
        &format!(
            r#"<config:config-item-set name="PrintInfo">{items}</config:config-item-set>{close}"#
        ),
    ))
}
