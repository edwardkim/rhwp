//! #10790 관계형. 글자처럼 취급한 도형과 첫 글자는 각각 독립된 줄 채움 단위다.
//! 주석 갱신: 2026-12-25T13:46:25+09:00. 직전 변경: 29f95a59bd114c15d4f4f183825c37807e52ce99 2026-12-25T08:48:05+09:00.
//! 독립 근거: pdf/issue10790/wide-inline-shape-before-2024.pdf 한컴 2024 Print 1쪽.
//! 본문 폭 42520 HU, 도형 폭 41800·42300 HU에는 첫 글자가 들어가지 않고 41000 HU에는 한 글자가 들어간다.
//! 편집 직후 저장 줄의 시작과 높이를 HWP와 HWPX 재열기 후에도 보존한다.

use rhwp::DocumentCore;
use serde_json::Value;

fn check(core: &DocumentCore, expected: usize) {
    let controls: Value =
        serde_json::from_str(&core.get_page_control_layout_native(0).unwrap()).unwrap();
    let shape = controls["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["type"] == "shape")
        .unwrap();
    let top = shape["y"].as_f64().unwrap();
    let bottom = top + shape["h"].as_f64().unwrap();
    let right = shape["x"].as_f64().unwrap() + 42520.0 / 75.0;
    let layout: Value =
        serde_json::from_str(&core.get_page_text_layout_native(0).unwrap()).unwrap();
    let mut count = 0;
    let mut text = String::new();
    for run in layout["runs"].as_array().unwrap() {
        let s = run["text"].as_str().unwrap();
        if s.is_empty() {
            continue;
        }
        if run["y"].as_f64().unwrap() < bottom {
            count += s.trim_end().chars().count();
            let end = run["x"].as_f64().unwrap()
                + run["charX"][s.trim_end().chars().count()].as_f64().unwrap();
            assert!(end <= right + 0.1, "본문 오른쪽 {right}, 글 끝 {end}");
        }
        text.push_str(s);
    }
    assert_eq!(count, expected);
    assert_eq!(
        text.split_whitespace().collect::<String>(),
        "긴글입니다".repeat(14)
    );
}

#[test]
fn issue_10790_a_wide_shape_following_text_starts_its_own_line() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10790/wide-inline-shape-before.hwpx"
    ))
    .unwrap();
    let controls: Value =
        serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
    let layout: Value = serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    let mut shapes: Vec<_> = controls["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["type"] == "shape")
        .collect();
    shapes.sort_by(|a, b| {
        a["y"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["y"].as_f64().unwrap())
    });
    assert_eq!(shapes.len(), 4);
    for (shape, expected) in shapes.iter().zip([0, 0, 1, 25]) {
        let top = shape["y"].as_f64().unwrap();
        let bottom = top + shape["h"].as_f64().unwrap();
        let count: usize = layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|run| (top..bottom).contains(&run["y"].as_f64().unwrap()))
            .map(|run| run["text"].as_str().unwrap().trim_end().chars().count())
            .sum();
        assert_eq!(count, expected, "{shape}");
    }
}

#[test]
fn a_leading_inline_shape_does_not_carry_an_overflowing_character() {
    for (width, expected) in [(41800, 0), (42300, 0), (41000, 1)] {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "긴글입니다 ".repeat(14).trim())
            .unwrap();
        core.create_shape_control_native(
            0,
            0,
            0,
            width,
            2000,
            0,
            0,
            true,
            "InFrontOfText",
            "rectangle",
            false,
            false,
            &[],
        )
        .unwrap();
        check(&core, expected);
        let row_boundaries = |doc: &DocumentCore| {
            doc.document().sections[0].paragraphs[0]
                .line_segs
                .iter()
                .map(|line| (line.text_start, line.line_height))
                .collect::<Vec<_>>()
        };
        let edited = row_boundaries(&core);
        assert!(!edited.is_empty());
        for bytes in [
            core.export_hwp_native().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            let reopened = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(row_boundaries(&reopened), edited, "도형 폭 {width}");
            check(&reopened, expected);
        }
    }
}
