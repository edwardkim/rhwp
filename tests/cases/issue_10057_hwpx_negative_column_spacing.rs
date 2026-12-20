//! 고정형. 구역 단 간격의 정수값과 두 번 저장한 뒤의 값을 검사한다.
//! 주석 갱신: 2026-12-08T03:28:00+09:00 (Asia/Seoul). 새 파일.
//! OWPML ParaList XML schema의 secPr@spaceColumns는 xs:integer(기본 0)이고 HWP5 필드는 HWPUNIT16이다.
//! 기준판 13aec302fc에서 2단→1단→2단 표본에 -125를 설정하면 첫 HWPX XML은 -125,
//! 다시 열면 0이었다. 같은 편집의 HWP5 저장 경로 두 곳은 두 번째 열기까지 -125를 보존했다.
//! 근거 경로: mydocs/manual/OWPML SCHEMA/ParaList XML schema.xml(secPr@spaceColumns).
//! 저장 값만 검사한다. 음수 간격의 배치는 기존 HWP5 경로와 같으며 PR의 시각 증적이 다룬다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::parser::hwpx::section::parse_hwpx_section;
use rhwp::wasm_api::HwpDocument;

const INPUT: &[u8] = include_bytes!("../../samples/issue7794/multicol-heading-behind.hwpx");

fn check_two_saves(export: impl Fn(&HwpDocument) -> Vec<u8>) {
    for spacing in [i16::MIN, -125, -1, 0, 1134, i16::MAX] {
        let mut doc = HwpDocument::from_bytes(INPUT).unwrap();
        doc.set_section_def(0, &format!(r#"{{"columnSpacing":{spacing}}}"#))
            .unwrap();
        assert_eq!(
            doc.document().sections[0].section_def.column_spacing,
            spacing
        );
        for save in 1..=2 {
            doc = HwpDocument::from_bytes(&export(&doc)).unwrap();
            assert_eq!(
                doc.document().sections[0].section_def.column_spacing,
                spacing,
                "구역 단 간격 {spacing}, {save}회 저장 후"
            );
        }
    }
}

#[test]
fn hwpx_preserves_edited_spacing() {
    check_two_saves(|doc| doc.export_hwpx().unwrap());
}

#[test]
fn hwp_adapter_preserves_edited_spacing() {
    check_two_saves(|doc| doc.export_hwp().unwrap());
}

#[test]
fn hwp_native_preserves_edited_spacing() {
    check_two_saves(|doc| doc.export_hwp_native().unwrap());
}

#[test]
fn existing_xml_boundaries_keep_their_values() {
    for (attribute, expected) in [
        ("", 0),
        (r#"spaceColumns="""#, 0),
        (r#"spaceColumns="bad""#, 0),
        (r#"spaceColumns="-1.25""#, 0),
        (r#"spaceColumns="-32769""#, 0),
        (r#"spaceColumns="32767""#, i16::MAX),
        (r#"spaceColumns="32768""#, i16::MIN),
        (r#"spaceColumns="65535""#, -1),
        (r#"spaceColumns="65536""#, 0),
        (r#"spaceColumns="4294967295""#, -1),
        (r#"spaceColumns="4294967296""#, 0),
    ] {
        let xml = format!(
            "<hs:sec><hp:p><hp:run><hp:secPr {attribute}></hp:secPr></hp:run></hp:p></hs:sec>"
        );
        let section = parse_hwpx_section(&xml).unwrap();
        assert_eq!(section.section_def.column_spacing, expected, "{attribute}");
    }
}
