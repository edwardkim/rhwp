//! 고정형·관계형: HWP 를 HWPX 로 저장할 때 DocInfo `HWPTAG_DOC_DATA` 의 인쇄 설정이 한글 2022 가 같은
//! HWP 를 HWPX 로 저장해 적은 `settings.xml` 의 `PrintInfo` 와 같은 항목·값·순서로 들어가는지(고정형),
//! 저장한 HWPX 를 다시 열어 저장해도 그대로인지와 인쇄 설정 기록이 없거나 재단선만 있는 문서의
//! 종전 출력이 바뀌지 않는지(관계형) 검사한다.
//! 주석 갱신: 2026-12-18 18:31 KST (+09:00). 새 파일이다.
//! 시각 측정: 비해당. 렌더러·조판 코드를 바꾸지 않고 저장한 `settings.xml` 의 문자열만 검사하며,
//! 화면 좌표는 고정하지 않는다.
//!
//! 입력: `tests/fixtures/issue_10423/print_info.hwp` — 한글 2022 로 만든 합성 문서(가짜 글, 작성자 정보
//! 지움). DOC_DATA 는 PrintMethod 4(모아 찍기)·OverlapSize 500·PrintCropMark 1·BinderHoleType 2·
//! ZoomX 90·ZoomY 80·PrintAutoFootNote 1·PrintAutoHeadNote 0 과 `PrintInfo` 에 적지 않는 키 두 개
//! (`0x0001_021c`, `0x0207_8000`)다.
//!
//! 고정형 기대값: 2026-12-16 같은 문서(작성자 정보만 다른 원본)와 OverlapSize 키가 없는 모아 찍기
//! 변형을 한글 2022 가 직접 HWPX 로 저장한 `settings.xml` 의 `PrintInfo` 원문이다. 같은 날 그 HWPX 를
//! 한글 2022 로 열어 PDF 로 낸 결과는 2쪽 841×595pt(가로)이고, devel 이 저장한 HWPX 는 4쪽
//! 595×841pt(세로)였다(#10423).
#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;

use rhwp::document_core::DocumentCore;
use rhwp::parser::tags::HWPTAG_DOC_DATA;

/// 한글 2022 가 `print_info.hwp` 를 HWPX 로 저장해 적은 `PrintInfo`.
const HANCOM_PRINT_INFO: &str = concat!(
    r#"<config:config-item-set name="PrintInfo">"#,
    r#"<config:config-item name="PrintAutoFootNote" type="boolean">true</config:config-item>"#,
    r#"<config:config-item name="PrintAutoHeadNote" type="boolean">false</config:config-item>"#,
    r#"<config:config-item name="PrintMethod" type="short">4</config:config-item>"#,
    r#"<config:config-item name="OverlapSize" type="short">500</config:config-item>"#,
    r#"<config:config-item name="PrintCropMark" type="short">1</config:config-item>"#,
    r#"<config:config-item name="BinderHoleType" type="short">2</config:config-item>"#,
    r#"<config:config-item name="ZoomX" type="short">90</config:config-item>"#,
    r#"<config:config-item name="ZoomY" type="short">80</config:config-item>"#,
    r#"</config:config-item-set>"#,
);

/// OverlapSize 키가 없는 모아 찍기 변형의 DOC_DATA (한글 2022 저장 HWP 의 키 순서 그대로).
const NUP4_DOC_DATA: [(u32, u32); 9] = [
    (0x0001_021c, 34_013_184),
    (0x0207_8000, 7),
    (0x0006_4006, 4),
    (0x0006_400e, 0),
    (0x0006_400a, 0),
    (0x0007_401f, 100),
    (0x0006_401d, 0),
    (0x0006_401a, 0),
    (0x0007_4020, 100),
];

/// 한글 2022 가 위 변형을 HWPX 로 저장해 적은 `PrintInfo` — DOC_DATA 에 없는 OverlapSize 는 적지 않는다.
const HANCOM_NUP4_PRINT_INFO: &str = concat!(
    r#"<config:config-item-set name="PrintInfo">"#,
    r#"<config:config-item name="PrintAutoFootNote" type="boolean">false</config:config-item>"#,
    r#"<config:config-item name="PrintAutoHeadNote" type="boolean">false</config:config-item>"#,
    r#"<config:config-item name="PrintMethod" type="short">4</config:config-item>"#,
    r#"<config:config-item name="PrintCropMark" type="short">0</config:config-item>"#,
    r#"<config:config-item name="BinderHoleType" type="short">0</config:config-item>"#,
    r#"<config:config-item name="ZoomX" type="short">100</config:config-item>"#,
    r#"<config:config-item name="ZoomY" type="short">100</config:config-item>"#,
    r#"</config:config-item-set>"#,
);

/// 이 수정 전 devel 이 재단선만 켠 문서에 쓰던 `settings.xml`.
const CROP_ONLY_SETTINGS_XML: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>"#,
    r#"<ha:HWPApplicationSetting xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0">"#,
    r#"<ha:CaretPosition listIDRef="0" paraIDRef="0" pos="16"/>"#,
    r#"<config:config-item-set name="PrintInfo"><config:config-item name="PrintCropMark" type="short">1</config:config-item></config:config-item-set>"#,
    "</ha:HWPApplicationSetting>",
);

fn open_fixture() -> DocumentCore {
    let path = format!(
        "{}/tests/fixtures/issue_10423/print_info.hwp",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("open fixture")
}

fn settings_xml(hwpx: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(hwpx)).expect("hwpx zip");
    let mut xml = String::new();
    archive
        .by_name("settings.xml")
        .expect("settings.xml")
        .read_to_string(&mut xml)
        .expect("read settings.xml");
    xml
}

fn saved_settings(core: &DocumentCore) -> String {
    settings_xml(&core.export_hwpx_native().expect("export hwpx"))
}

/// DOC_DATA 레코드의 내용을 `pairs` 로 바꾼다. `None` 이면 레코드를 지운다.
fn set_doc_data(core: &mut DocumentCore, pairs: Option<&[(u32, u32)]>) {
    let records = &mut core.document_mut().doc_info.extra_records;
    let at = records
        .iter()
        .position(|r| r.tag_id == HWPTAG_DOC_DATA)
        .expect("fixture has DOC_DATA");
    match pairs {
        Some(pairs) => {
            records[at].data = pairs
                .iter()
                .flat_map(|(k, v)| k.to_le_bytes().into_iter().chain(v.to_le_bytes()))
                .collect();
        }
        None => {
            records.remove(at);
        }
    }
}

#[test]
fn hwp_print_settings_are_saved_like_hancom_2022() {
    let settings = saved_settings(&open_fixture());
    assert!(
        settings.contains(HANCOM_PRINT_INFO),
        "PrintInfo 가 한글 2022 저장본과 같아야 한다: {settings}"
    );
    assert_eq!(settings.matches("PrintInfo").count(), 1, "{settings}");
}

#[test]
fn missing_doc_data_keys_are_not_written() {
    let mut core = open_fixture();
    set_doc_data(&mut core, Some(&NUP4_DOC_DATA));
    let settings = saved_settings(&core);
    assert!(
        settings.contains(HANCOM_NUP4_PRINT_INFO),
        "OverlapSize 키가 없으면 그 항목도 적지 않는다: {settings}"
    );
}

#[test]
fn saved_print_settings_survive_reopen_and_resave() {
    let first = open_fixture().export_hwpx_native().expect("export hwpx");
    let reopened = DocumentCore::from_bytes(&first).expect("reopen hwpx");
    assert_eq!(reopened.document().doc_info.print_method, Some(4));
    let again = reopened.export_hwpx_native().expect("re-export hwpx");
    assert_eq!(settings_xml(&again), settings_xml(&first));
    assert!(settings_xml(&again).contains(HANCOM_PRINT_INFO));
}

#[test]
fn hwp_without_doc_data_writes_no_print_info() {
    let mut core = open_fixture();
    set_doc_data(&mut core, None);
    let settings = saved_settings(&core);
    assert!(!settings.contains("PrintInfo"), "{settings}");
}

#[test]
fn crop_mark_only_output_is_unchanged() {
    let mut core = open_fixture();
    set_doc_data(&mut core, Some(&[(0x0006_401a, 1)]));
    assert_eq!(saved_settings(&core), CROP_ONLY_SETTINGS_XML);
}
