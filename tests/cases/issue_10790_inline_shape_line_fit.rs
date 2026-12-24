//! #10790 관계형. 글자처럼 취급한 도형과 첫 글자는 각각 독립된 줄 채움 단위다.
//! 주석 갱신: 2026-12-25T07:49:00+09:00.
//! 독립 근거: pdf/issue10790/wide-inline-shape-before-2024.pdf 한컴 2024 Print 1쪽.
//! 본문 폭 42520 HU, 도형 폭 41800·42300 HU에는 첫 글자가 들어가지 않고 41000 HU에는 한 글자가 들어간다.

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
        for bytes in [
            core.export_hwp_native().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            check(&DocumentCore::from_bytes(&bytes).unwrap(), expected);
        }
    }
}
