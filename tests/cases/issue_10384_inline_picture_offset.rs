//! #10384 관계형. 저장 줄 없는 1×1 표의 둘째 문단에 글자처럼 취급한 자리차지 그림이 있다.
//! 주석 갱신: 2026-12-25T08:07:00+09:00.
//! 독립 근거: pdf/issue10384/inline-offset-2020.pdf, 한컴 2020 Print 1쪽 그림 왼쪽 90.191pt.
//! 96dpi에서 120.25px다. 문단 기준 18969 HU를 다시 더하면 그림이 252.92px 밀린다.

use rhwp::{model::control::Control, DocumentCore};
use serde_json::Value;

#[test]
fn inline_picture_ignores_paragraph_offset_in_a_cell_without_saved_lines() {
    let input = include_bytes!("../../samples/issue10384/inline-offset.hwpx");
    let doc = DocumentCore::from_bytes(input).unwrap();
    for bytes in [
        input.to_vec(),
        doc.export_hwpx_native().unwrap(),
        doc.export_hwp_native().unwrap(),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.page_count(), doc.page_count());
        let table = reopened.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|para| &para.controls)
            .find_map(|control| match control {
                Control::Table(table) => Some(table),
                _ => None,
            })
            .unwrap();
        let cell = &table.cells[0];
        let padding = cell.effective_padding(&table.padding);
        let layout: Value =
            serde_json::from_str(&reopened.get_page_control_layout_native(0).unwrap()).unwrap();
        let controls = layout["controls"].as_array().unwrap();
        let table_area = controls
            .iter()
            .find(|item| item["type"] == "table")
            .unwrap();
        let pictures: Vec<_> = controls
            .iter()
            .filter(|item| item["type"] == "image")
            .collect();
        assert_eq!(pictures.len(), 1);
        let x = pictures[0]["x"].as_f64().unwrap();
        let content_left = table_area["x"].as_f64().unwrap() + f64::from(padding.left) / 75.0;
        assert!(
            (x - content_left).abs() < 0.2,
            "칸 내용 왼쪽 {content_left}, 그림 왼쪽 {x}"
        );
    }
}
