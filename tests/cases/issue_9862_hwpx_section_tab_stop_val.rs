//! 검사 유형: 관계형(`tabStop` = 2 × `tabStopVal`)·고정형(저장 XML 속성값); 조판 비해당, 저장·되읽기 값 검사.
//! 주석 갱신: 2026-12-04T18:55:14+09:00(KST). 새 파일.
//! 시각 측정 없음: rhwp 렌더러는 `tabStop`만 읽으므로 이 변경은 rhwp 조판 경로를 바꾸지 않는다.
//!
//! HWPX `secPr`는 구역 기본 탭 간격을 두 번 적는다. `tabStop`은 HWPUNIT의 2배 단위이고
//! `tabStopVal`(`tabStopUnit="HWPUNIT"`)은 같은 간격을 HWPUNIT으로 적는다(한컴 저장본
//! 8000/4000 = 40pt). 구역 값을 치환할 때 `tabStop`만 바꾸고 템플릿의 `tabStopVal="4000"`을
//! 남기면 두 속성이 서로 다른 간격을 가리킨다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};
use std::path::Path;

use rhwp::document_core::DocumentCore;

/// 구역 기본 탭 간격 16000(80pt)인 HWP5 시험 문서(`section_default_tab_spacing.rs`와 같은 입력).
const SAMPLE: &str = "tests/fixtures/section_default_tab_spacing/tab-spacing-16000.hwp";

fn sample() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    DocumentCore::from_bytes(&std::fs::read(path).expect("read sample")).expect("open sample")
}

/// 첫 구역 `<hp:secPr ...>` 의 (`tabStop`, `tabStopVal`, `tabStopUnit`).
fn sec_pr_tab_attrs(hwpx: &[u8]) -> (String, String, String) {
    let mut archive = zip::ZipArchive::new(Cursor::new(hwpx)).expect("HWPX ZIP");
    let mut xml = String::new();
    archive
        .by_name("Contents/section0.xml")
        .expect("section0")
        .read_to_string(&mut xml)
        .unwrap();
    let start = xml.find("<hp:secPr ").expect("secPr");
    let tag = &xml[start..start + xml[start..].find('>').expect("secPr 끝")];
    let attr = |name: &str| {
        let key = format!(" {name}=\"");
        let at = tag
            .find(&key)
            .unwrap_or_else(|| panic!("{name} 없음: {tag}"))
            + key.len();
        tag[at..at + tag[at..].find('"').unwrap()].to_string()
    };
    (attr("tabStop"), attr("tabStopVal"), attr("tabStopUnit"))
}

fn attrs(tab_stop: &str, tab_stop_val: &str) -> (String, String, String) {
    (tab_stop.into(), tab_stop_val.into(), "HWPUNIT".into())
}

#[test]
fn hwp5_default_tab_spacing_writes_matching_tab_stop_val() {
    let core = sample();
    assert_eq!(
        core.document().sections[0].section_def.default_tab_spacing,
        16000,
        "전제: 시험 문서의 구역 기본 탭 간격"
    );
    let hwpx = core.export_hwpx_native().expect("HWPX 저장");
    assert_eq!(sec_pr_tab_attrs(&hwpx), attrs("16000", "8000"));

    // 다시 열기 → 재저장 → 다시 열기에서도 같은 값과 같은 속성 쌍을 유지한다.
    let reopened = DocumentCore::from_bytes(&hwpx).expect("HWPX 다시 열기");
    assert_eq!(
        reopened.document().sections[0]
            .section_def
            .default_tab_spacing,
        16000
    );
    let resaved = reopened.export_hwpx_native().expect("HWPX 재저장");
    assert_eq!(sec_pr_tab_attrs(&resaved), attrs("16000", "8000"));
    let reopened_again = DocumentCore::from_bytes(&resaved).expect("HWPX 다시 열기 2");
    assert_eq!(
        reopened_again.document().sections[0]
            .section_def
            .default_tab_spacing,
        16000
    );
}

#[test]
fn edited_default_tab_spacing_updates_both_attributes() {
    for (spacing, tab_stop, tab_stop_val) in [
        (8000, "8000", "4000"),
        (24000, "24000", "12000"),
        (4000, "4000", "2000"),
    ] {
        let mut core = sample();
        core.set_section_def_native(0, &format!(r#"{{"defaultTabSpacing":{spacing}}}"#))
            .expect("set section def");
        let hwpx = core.export_hwpx_native().expect("HWPX 저장");
        assert_eq!(
            sec_pr_tab_attrs(&hwpx),
            attrs(tab_stop, tab_stop_val),
            "defaultTabSpacing {spacing}"
        );
    }
}

#[test]
fn unset_default_tab_spacing_keeps_template_pair() {
    // 반례: 파싱을 거치지 않은 새 문서는 0이고, 두 속성 모두 템플릿 기본값을 유지한다.
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("blank");
    let hwpx = core.export_hwpx_native().expect("HWPX 저장");
    assert_eq!(sec_pr_tab_attrs(&hwpx), attrs("8000", "4000"));
}
