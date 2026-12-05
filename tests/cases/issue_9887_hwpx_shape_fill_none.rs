//! 관계형: 도형 채우기를 「없음」으로 바꾼 뒤 HWPX 저장본의 `<hc:fillBrush>` 와 다시 연 채우기를 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9887] 도형 속성 쓰기는 `fillType` 만 `None` 으로 바꾸고 `fill.solid` 를 남긴다.
//! HWPX 쓰기는 `None` 이어도 `solid` 가 있으면 원본의 빈 winBrush(#1172)로 보고 되살렸다.
//! 그래서 편집이 남긴 실제 색이 winBrush 로 쓰여, 다시 열면 단색으로 돌아왔다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::style::FillType;

/// COLORREF(0x00BBGGRR) 노랑. HWPX 에는 `#FFFF00` 으로 쓰인다.
const YELLOW: u32 = 0x0000_FFFF;

fn number(json: &str, key: &str) -> usize {
    let value: serde_json::Value = serde_json::from_str(json).expect("응답 JSON");
    value[key]
        .as_u64()
        .unwrap_or_else(|| panic!("{key}: {json}")) as usize
}

/// 빈 문서에 사각형 하나를 넣고 노랑 단색으로 칠한다
fn yellow_rect() -> (DocumentCore, usize, usize) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    let made = core
        .create_shape_control_native(
            0,
            0,
            0,
            9000,
            6000,
            0,
            2000,
            false,
            "InFrontOfText",
            "rectangle",
            false,
            false,
            &[],
        )
        .expect("사각형");
    let (para, control) = (number(&made, "paraIdx"), number(&made, "controlIdx"));
    set(
        &mut core,
        para,
        control,
        &format!(r#"{{"fillType":"solid","fillBgColor":{YELLOW}}}"#),
    );
    (core, para, control)
}

fn set(core: &mut DocumentCore, para: usize, control: usize, props: &str) {
    core.set_shape_properties_native(0, para, control, props)
        .unwrap_or_else(|e| panic!("{props}: {e:?}"));
}

/// HWPX 저장본의 첫 `<hp:rect>` 요소
fn saved_rect_xml(hwpx: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(hwpx)).expect("zip");
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .expect("section0.xml")
        .read_to_string(&mut xml)
        .expect("utf-8");
    let start = xml.find("<hp:rect").expect("저장본에 사각형");
    let end = start + xml[start..].find("</hp:rect>").expect("사각형 끝");
    xml[start..end].to_string()
}

/// 다시 연 도형의 모델 채우기 종류와 속성 조회의 `fillType`
fn reopened_fill(bytes: &[u8], para: usize, control: usize) -> (FillType, String) {
    let core = DocumentCore::from_bytes(bytes).expect("다시 열기");
    let props: serde_json::Value = serde_json::from_str(
        &core
            .get_shape_properties_native(0, para, control)
            .expect("속성 조회"),
    )
    .expect("속성 JSON");
    let fill_type = match &core.document().sections[0].paragraphs[para].controls[control] {
        Control::Shape(shape) => shape.drawing().expect("그리기 개체").fill.fill_type,
        other => panic!("도형이 아님: {other:?}"),
    };
    (
        fill_type,
        props["fillType"].as_str().expect("fillType").to_string(),
    )
}

#[test]
fn removed_fill_stays_removed_after_hwpx_save() {
    let (mut core, para, control) = yellow_rect();
    set(&mut core, para, control, r#"{"fillType":"none"}"#);

    let hwpx = core.export_hwpx_native().expect("HWPX 저장");
    let rect = saved_rect_xml(&hwpx);
    assert!(
        !rect.contains("fillBrush"),
        "채우기 없는 사각형에 붓이 남음: {rect}"
    );
    assert_eq!(
        reopened_fill(&hwpx, para, control),
        (FillType::None, "none".into())
    );
}

#[test]
fn removed_fill_sent_with_its_old_color_stays_removed() {
    // 속성 조회는 채우기가 없어도 `fillBgColor` 를 돌려준다. 읽은 값을 고쳐 되쓰는 호출이다.
    let (mut core, para, control) = yellow_rect();
    set(
        &mut core,
        para,
        control,
        &format!(
            r#"{{"fillType":"none","fillBgColor":{YELLOW},"fillPatColor":0,"fillPatType":-1}}"#
        ),
    );

    let hwpx = core.export_hwpx_native().expect("HWPX 저장");
    assert!(!saved_rect_xml(&hwpx).contains("fillBrush"));
    assert_eq!(
        reopened_fill(&hwpx, para, control),
        (FillType::None, "none".into())
    );
}

#[test]
fn solid_fill_still_round_trips_through_hwpx() {
    let (core, para, control) = yellow_rect();

    let hwpx = core.export_hwpx_native().expect("HWPX 저장");
    let rect = saved_rect_xml(&hwpx);
    assert!(rect.contains(r##"faceColor="#FFFF00""##), "{rect}");
    assert_eq!(
        reopened_fill(&hwpx, para, control),
        (FillType::Solid, "solid".into())
    );
}

#[test]
fn removed_fill_stays_removed_after_hwp_save() {
    let (mut core, para, control) = yellow_rect();
    set(&mut core, para, control, r#"{"fillType":"none"}"#);

    let hwp = core.export_hwp_native().expect("HWP 저장");
    assert_eq!(
        reopened_fill(&hwp, para, control),
        (FillType::None, "none".into())
    );
}
