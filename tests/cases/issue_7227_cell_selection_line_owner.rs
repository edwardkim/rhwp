//! 관계형 — #7227 셀 선택 사각형이 현재 렌더된 같은 글줄의 실제 양끝을 덮는다.
//! 주석 갱신: 2026-12-18T09:28:00+09:00 (새 파일).
//! 원본은 보호 편람 HWPX 물리 68쪽이며 글꼴과 OS에 따라 달라질 수 있는 좌표는
//! 같은 입력에서 얻은 TextRun 경계와 대조한다. 선택 음영은 인쇄 PDF에 없는 편집 질의다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

#[test]
fn multiline_cell_selection_uses_the_rendered_line_ends() {
    let input = std::fs::read("samples/2025 행정업무운영 편람(최종).hwpx").unwrap();
    let doc = HwpDocument::from_bytes(&input).unwrap();
    let layout: Value =
        serde_json::from_str(&doc.get_page_text_layout_native(67).unwrap()).unwrap();
    let runs = layout["runs"].as_array().unwrap();
    for (parent, path) in [
        (
            457,
            json!([{"controlIndex":0,"cellIndex":4,"cellParaIndex":3}]),
        ),
        (
            459,
            json!([{"controlIndex":0,"cellIndex":4,"cellParaIndex":0}]),
        ),
        (
            462,
            json!([{"controlIndex":0,"cellIndex":4,"cellParaIndex":0}]),
        ),
        (
            462,
            json!([{"controlIndex":0,"cellIndex":4,"cellParaIndex":3},
                     {"controlIndex":0,"cellIndex":0,"cellParaIndex":0}]),
        ),
    ] {
        let selected: Vec<_> = runs
            .iter()
            .filter(|r| {
                r["secIdx"] == 2
                    && r["parentParaIdx"] == parent
                    && r["cellPath"] == path
                    && r["charStart"].is_u64()
                    && r["charX"].as_array().is_some_and(|x| !x.is_empty())
            })
            .collect();
        let first = selected.first().expect("첫 실제 글줄");
        let y = first["y"].as_f64().unwrap();
        let line: Vec<_> = selected
            .iter()
            .copied()
            .filter(|r| (r["y"].as_f64().unwrap() - y).abs() < 0.2)
            .collect();
        assert!(selected.len() > line.len(), "여러 줄 원본 {parent}, {path}");
        let x = first["x"].as_f64().unwrap();
        let right = line
            .iter()
            .map(|r| {
                r["x"].as_f64().unwrap()
                    + r["charX"]
                        .as_array()
                        .unwrap()
                        .last()
                        .unwrap()
                        .as_f64()
                        .unwrap()
            })
            .fold(x, f64::max);
        let p = path.as_array().unwrap().last().unwrap()["cellParaIndex"]
            .as_u64()
            .unwrap() as u32;
        let length = doc
            .get_cell_paragraph_length_by_path(2, parent, &path.to_string())
            .unwrap();
        let rects: Value = serde_json::from_str(
            &doc.get_selection_rects_in_cell_by_path(2, parent, &path.to_string(), p, 0, p, length)
                .unwrap(),
        )
        .unwrap();
        let rect = rects.as_array().unwrap().first().expect("첫 선택 사각형");
        assert_eq!(rect["pageIndex"], 67);
        assert!(
            (rect["x"].as_f64().unwrap() - x).abs() <= 0.2,
            "{parent} {path}: {rect:?}"
        );
        assert!(
            (rect["x"].as_f64().unwrap() + rect["width"].as_f64().unwrap() - right).abs() <= 0.3,
            "{parent} {path}: {rect:?}, 기대 오른쪽 {right:.1}"
        );
    }
}
