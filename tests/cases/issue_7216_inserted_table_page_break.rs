//! 검사 유형: 관계형. 편집으로 넣은 떠 있는 표가 쪽 경계에서 나뉘는지 본다(이슈 #7216의 표 삽입 쪽).
//! 주석 갱신: 2026-12-23T21:00:00+09:00; 새 파일이라 직전 변경은 없다. 입력은 테스트가 만드는 합성 문서다.
//!
//! 본문 표 만들기는 공통 IR에 「나누지 않음 · 제목 줄 반복 없음 · 가로 문단 기준」을 두면서 HWP5 TABLE
//! 레코드(0x06)와 `table.attr`(0x082A2210)에는 「나눔 · 반복 · 가로 단 기준」을 적었다. 그래서 새 표의 칸에
//! 글을 계속 넣으면 쪽 밖까지 그리고, HWPX와 HWP로 저장한 값도 서로 달랐다.
//! 기대값은 한글 2022의 「표 만들기」가 저장한 HWPX이다: `pageBreak="CELL" repeatHeader="1"`,
//! `vertRelTo="PARA" horzRelTo="COLUMN"`, 모든 칸 `header="0"`. 칸 안 표 만들기는 이미 이 값을 쓴다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{HorzRelTo, VertRelTo};
use rhwp::model::table::{Table, TablePageBreak};
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

fn table_at(core: &DocumentCore) -> (usize, usize, &Table) {
    core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(para, host)| {
            host.controls
                .iter()
                .enumerate()
                .find_map(|(index, control)| match control {
                    Control::Table(table) => Some((para, index, &**table)),
                    _ => None,
                })
        })
        .expect("표")
}

/// 떠 있는 표를 만드는 두 진입점.
fn documents(rows: u16) -> [(&'static str, HwpDocument); 2] {
    let blank = || {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document().unwrap();
        doc
    };
    let mut native = blank();
    native.create_table_native(0, 0, 0, rows, 1).unwrap();
    let mut ex = blank();
    ex.create_table_ex(&format!(
        r#"{{"sectionIdx":0,"paraIdx":0,"charOffset":0,"rowCount":{rows},"colCount":1,"treatAsChar":false}}"#
    ))
    .unwrap();
    [("create_table_native", native), ("create_table_ex", ex)]
}

/// 가운데 칸에 빈 문단을 `count`개 더한다.
fn press_enter(doc: &mut HwpDocument, count: usize) {
    let (para, control, _) = table_at(doc);
    for index in 0..count {
        doc.split_paragraph_in_cell_native(0, para, control, 1, index, 0, None)
            .unwrap();
    }
}

/// 표를 그린 쪽(0부터)과 조각의 아래 끝(px).
fn fragments(core: &DocumentCore) -> Vec<(u32, f64)> {
    fn walk(node: &Value, page: u32, out: &mut Vec<(u32, f64)>) {
        if node["type"] == "Table" {
            let side = |key: &str| node["bbox"][key].as_f64().unwrap();
            out.push((page, side("y") + side("h")));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, page, out);
        }
    }
    let mut out = Vec::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).unwrap().root.to_json();
        walk(&serde_json::from_str(&tree).unwrap(), page, &mut out);
    }
    out
}

#[test]
fn inserted_table_keeps_the_new_table_values_of_hangul_after_saving() {
    for (name, doc) in documents(3) {
        let made = table_at(&doc).2;
        assert_eq!(
            made.raw_table_record_attr, 0x06,
            "{name}: HWP5 TABLE 레코드"
        );
        let raw = u32::from_le_bytes(made.raw_ctrl_data[..4].try_into().unwrap());
        assert_eq!(raw, made.common.attr, "{name}: 개체 공통 속성");
        assert_eq!(
            (raw >> 8) & 3,
            (made.attr >> 8) & 3,
            "{name}: 가로 기준 비트"
        );
        let saved = [
            ("편집 중", None),
            ("HWP5", Some(doc.export_hwp_native().unwrap())),
            ("HWPX", Some(doc.export_hwpx_native().unwrap())),
        ];
        for (state, bytes) in saved {
            let reopened = bytes.map(|bytes| DocumentCore::from_bytes(&bytes).unwrap());
            let table = table_at(reopened.as_ref().unwrap_or(&doc)).2;
            assert_eq!(
                table.page_break,
                TablePageBreak::RowBreak,
                "{name}, {state}"
            );
            assert!(table.repeat_header, "{name}, {state}");
            assert_eq!(table.common.vert_rel_to, VertRelTo::Para, "{name}, {state}");
            assert_eq!(
                table.common.horz_rel_to,
                HorzRelTo::Column,
                "{name}, {state}"
            );
            assert!(
                table.cells.iter().all(|cell| !cell.is_header),
                "{name}, {state}: 제목 셀은 청한 때에만 켠다"
            );
        }
    }
}

#[test]
fn text_added_to_an_inserted_table_continues_on_the_next_page() {
    for (name, mut doc) in documents(3) {
        press_enter(&mut doc, 60);
        let saved = [
            ("편집 중", None),
            ("HWP5 재열기", Some(doc.export_hwp_native().unwrap())),
            ("HWPX 재열기", Some(doc.export_hwpx_native().unwrap())),
        ];
        for (state, bytes) in saved {
            let reopened = bytes.map(|bytes| DocumentCore::from_bytes(&bytes).unwrap());
            let core: &DocumentCore = reopened.as_ref().unwrap_or(&doc);
            let pieces = fragments(core);
            let pages: Vec<u32> = pieces.iter().map(|(page, _)| *page).collect();
            assert_eq!(pages, [0, 1], "{name}, {state}: {pieces:?}");
            assert!(
                pieces.iter().all(|(_, bottom)| *bottom < 1122.5),
                "{name}, {state}: 표가 쪽 밖으로 나감 {pieces:?}"
            );
        }
    }
}

#[test]
fn short_inserted_table_stays_whole_on_its_page() {
    for (name, mut doc) in documents(3) {
        press_enter(&mut doc, 10);
        let pages: Vec<u32> = fragments(&doc).iter().map(|(page, _)| *page).collect();
        assert_eq!((doc.page_count(), pages), (1, vec![0]), "{name}");
    }
}
