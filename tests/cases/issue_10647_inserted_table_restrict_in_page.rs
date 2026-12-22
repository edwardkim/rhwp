//! 검사 유형: 관계형. 편집으로 넣은 떠 있는 표가 본문 영역 안으로 제한되는지 본다(이슈 #10647).
//! 주석 갱신: 2026-12-22T13:41:14+09:00; 새 파일이라 직전 변경은 없다. 입력은 테스트가 만드는 합성 문서다.
//!
//! `create_table_native`는 `table.attr`(0x082A2210)의 bit 13(본문 영역으로 제한)을 켜면서
//! `common.flow_with_text`와 HWP5 raw 개체 공통 속성 flags에는 두지 않았다. 저장기는 뒤의 둘을 쓰므로
//! 한글이 쪽 끝에 넣은 표를 다음 쪽으로 보내지 않고 각주 위에 그렸다.
//! scaffold 표의 같은 결함은 #8520에서 고쳤고, 기대값의 근거(한글 문서의 표 통계)도 그 회귀에 있다.
//!
//! 이 값이 켜진 나누지 않는 표는 남은 자리에 들어가지 않으면 다음 쪽 맨 위로 넘어간다. 조판은 뒤 문단의
//! 글자처럼 취급하는 표를 놓을 때 새 쪽이 비었다고 보아, 넘어온 표 아래 쪽 밖에 놓았다. 한글은 들어가지
//! 않는 뒤 표를 그다음 쪽에 둔다(맥용 한글로 이 시험이 만든 HWPX를 열어 확인, 2026-12-22).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::table::{Table, TablePageBreak};
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const RESTRICT_IN_PAGE: u32 = 1 << 13;

fn only_table(doc: &Document) -> &Table {
    let mut tables = doc.sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .filter_map(|control| match control {
            Control::Table(table) => Some(&**table),
            _ => None,
        });
    let table = tables.next().expect("표");
    assert!(tables.next().is_none(), "표는 하나여야 한다");
    table
}

fn blank() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc
}

/// 떠 있는 표를 만드는 두 진입점.
fn documents() -> [(&'static str, HwpDocument); 2] {
    let mut native = blank();
    native.create_table_native(0, 0, 0, 2, 3).unwrap();
    let mut ex = blank();
    ex.create_table_ex(
        r#"{"sectionIdx":0,"paraIdx":0,"charOffset":0,"rowCount":2,"colCount":3,"treatAsChar":false}"#,
    )
    .unwrap();
    [("create_table_native", native), ("create_table_ex", ex)]
}

#[test]
fn inserted_table_has_one_value_in_attr_common_and_raw_flags() {
    for (name, doc) in documents() {
        let table = only_table(doc.document());
        let raw = u32::from_le_bytes(table.raw_ctrl_data[..4].try_into().unwrap());
        assert!(!table.common.treat_as_char, "{name}");
        assert_ne!(table.attr & RESTRICT_IN_PAGE, 0, "{name}: attr");
        assert!(table.common.flow_with_text, "{name}: common");
        assert_ne!(
            table.common.attr & RESTRICT_IN_PAGE,
            0,
            "{name}: common.attr"
        );
        assert_ne!(raw & RESTRICT_IN_PAGE, 0, "{name}: raw {raw:#x}");
    }
}

#[test]
fn inserted_table_stays_restricted_after_saving_twice() {
    for (name, mut doc) in documents() {
        let saved = [
            ("export_hwp", doc.export_hwp().unwrap()),
            ("export_hwp_native", doc.export_hwp_native().unwrap()),
            ("export_hwpx", doc.export_hwpx().unwrap()),
        ];
        for (save, bytes) in saved {
            let mut again = HwpDocument::from_bytes(&bytes).unwrap();
            assert!(
                only_table(again.document()).common.flow_with_text,
                "{name}, {save}"
            );
            let hwp = HwpDocument::from_bytes(&again.export_hwp().unwrap()).unwrap();
            let hwpx = HwpDocument::from_bytes(&again.export_hwpx().unwrap()).unwrap();
            for (second, doc) in [("export_hwp", hwp), ("export_hwpx", hwpx)] {
                assert!(
                    only_table(doc.document()).common.flow_with_text,
                    "{name}, {save} 뒤 {second}"
                );
            }
        }
    }
}

const MM: u32 = 283;
const LEAD: u32 = 150;

/// 문단마다 표 하나: 첫 쪽을 채우는 표(`LEAD`), 나누지 않는 제한 표(`carried`), 글자처럼 취급하는 표(`next`).
/// 표마다 높이(mm)가 달라 그린 상자를 높이로 알아본다.
fn document(carried: u32, next: u32) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    for index in 0..3 {
        doc.split_paragraph(0, index, 0, None).unwrap();
    }
    for (para, inline, height) in [(2, true, next), (1, false, carried), (0, true, LEAD)] {
        doc.create_table_ex(&format!(
            r#"{{"sectionIdx":0,"paraIdx":{para},"charOffset":0,"rowCount":1,"colCount":1,"treatAsChar":{inline},"colWidths":[30000],"rowHeights":[{}]}}"#,
            height * MM
        ))
        .unwrap();
    }
    let (para, control) = doc.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(para, host)| {
            host.controls
                .iter()
                .position(|control| {
                    matches!(control, Control::Table(table) if !table.common.treat_as_char)
                })
                .map(|control| (para as u32, control as u32))
        })
        .unwrap();
    doc.set_table_properties(0, para, control, r#"{"restrictInPage":true,"pageBreak":0}"#)
        .unwrap();
    doc
}

fn tables(node: &Value, out: &mut Vec<(f64, f64)>) {
    if node["type"] == "Table" {
        let side = |key: &str| node["bbox"][key].as_f64().unwrap();
        out.push((side("y"), side("h")));
    }
    for child in node["children"].as_array().into_iter().flatten() {
        tables(child, out);
    }
}

/// 높이가 `mm`인 표가 놓인 쪽(1부터)과 아래 끝(px).
fn place(core: &DocumentCore, mm: u32) -> (u32, f64) {
    let height = f64::from(mm * MM) / 75.0;
    let found: Vec<_> = (0..core.page_count())
        .flat_map(|page| {
            let tree = core.build_page_render_tree(page).unwrap().root.to_json();
            let mut boxes = Vec::new();
            tables(&serde_json::from_str(&tree).unwrap(), &mut boxes);
            boxes
                .into_iter()
                .filter(|(_, h)| (h - height).abs() < 2.0)
                .map(move |(y, h)| (page + 1, y + h))
        })
        .collect();
    assert_eq!(found.len(), 1, "{mm}mm 표는 한 번 그린다: {found:?}");
    found[0]
}

fn check(carried: u32, next: u32, next_page: u32) {
    let mut doc = document(carried, next);
    let saved = [
        ("편집 중", None),
        ("HWP5 재열기", Some(doc.export_hwp().unwrap())),
        ("HWPX 재열기", Some(doc.export_hwpx().unwrap())),
    ];
    for (state, bytes) in saved {
        let reopened = bytes.map(|bytes| DocumentCore::from_bytes(&bytes).unwrap());
        let core: &DocumentCore = reopened.as_ref().unwrap_or(&doc);
        let restricted = core.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|para| &para.controls)
            .any(|control| {
                matches!(control, Control::Table(table) if table.common.flow_with_text
                    && !table.common.treat_as_char
                    && table.page_break == TablePageBreak::None)
            });
        assert!(restricted, "{state}: 전제가 되는 표 속성");
        assert_eq!(place(core, LEAD).0, 1, "{state}");
        assert_eq!(place(core, carried).0, 2, "{state}: 넘어온 표");
        let (page, bottom) = place(core, next);
        assert_eq!(page, next_page, "{state}: 뒤 표의 쪽");
        assert!(bottom < 1122.5, "{state}: 뒤 표가 쪽 밖으로 나감({bottom})");
    }
}

#[test]
fn table_that_does_not_fit_below_a_carried_table_opens_the_next_page() {
    // 넘어온 표가 본문보다 길 때와, 본문 안에 들지만 뒤 표가 들어갈 자리가 없을 때.
    check(280, 110, 3);
    check(180, 111, 3);
}

#[test]
fn table_that_fits_below_a_carried_table_stays_on_its_page() {
    check(100, 110, 2);
}
