//! #10788·#10789 관계형. 칸의 어울림 그림을 피해 글을 배치하고 글자처럼 바꾸면 줄을 다시 채운다.
//! 주석 갱신: 2026-12-25T07:48:00+09:00.
//! 독립 근거: pdf/issue10788/cell-square-picture-2024.pdf 및
//! pdf/issue10789/cell-inline-picture-before-2024.pdf. 한컴 2024 Print 1쪽에서
//! 그림 옆 글은 그림과 겹치지 않고 다음 줄도 칸 너비 이내다.

use rhwp::DocumentCore;
use serde_json::Value;

fn runs(core: &DocumentCore, key: &str) -> Vec<Value> {
    let layout = if key == "controls" {
        core.get_page_control_layout_native(0).unwrap()
    } else {
        core.get_page_text_layout_native(0).unwrap()
    };
    let value: Value = serde_json::from_str(&layout).unwrap();
    value[key].as_array().unwrap().to_vec()
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn check_cell(core: &DocumentCore) {
    assert_eq!(core.page_count(), 1);
    let controls = runs(core, "controls");
    let table = controls
        .iter()
        .find(|item| item["type"] == "table")
        .unwrap();
    let picture = controls
        .iter()
        .find(|item| item["type"] == "image")
        .unwrap();
    let table_top = number(table, "y");
    let table_end = table_top + number(table, "h");
    let picture_top = number(picture, "y");
    let picture_right = number(picture, "x") + number(picture, "w");
    assert!(picture_top >= table_top && picture_top + number(picture, "h") <= table_end);
    let mut text = String::new();
    let mut beside = false;
    for row in runs(core, "runs") {
        let s = row["text"].as_str().unwrap();
        if s.trim().is_empty() {
            continue;
        }
        let x = number(&row, "x");
        let y = number(&row, "y");
        let width = row["charX"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .as_f64()
            .unwrap();
        assert!(
            x + width <= number(table, "x") + number(table, "w") / 2.0 + 0.1,
            "{row}"
        );
        assert!(y >= table_top && y < table_end, "{row}");
        if y < picture_top + number(picture, "h") && y >= picture_top - 1.0 {
            assert!(x >= picture_right - 0.1, "{row}");
            beside = true;
        }
        text.push_str(s);
    }
    assert!(beside);
    assert_eq!(
        text.split_whitespace().collect::<String>(),
        "긴글입니다".repeat(14)
    );
}

#[test]
fn issue_10789_saved_inline_pictures_stay_inside_their_cells() {
    let input = include_bytes!("../../samples/issue10789/cell-inline-picture-before.hwp");
    let original = DocumentCore::from_bytes(input).unwrap();
    for bytes in [
        input.to_vec(),
        original.export_hwp_native().unwrap(),
        original.export_hwpx_native().unwrap(),
    ] {
        let doc = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(doc.page_count(), 1);
        let controls = runs(&doc, "controls");
        let tables: Vec<_> = controls.iter().filter(|c| c["type"] == "table").collect();
        let pictures: Vec<_> = controls.iter().filter(|c| c["type"] == "image").collect();
        assert_eq!(tables.len(), 5);
        assert_eq!(pictures.len(), tables.len());
        for (table, image) in tables.iter().zip(pictures) {
            let top = number(table, "y");
            let end = top + number(table, "h");
            let right = number(table, "x") + number(table, "w") / 2.0;
            assert!(number(image, "y") >= top - 0.1, "{image}");
            assert!(
                number(image, "y") + number(image, "h") <= end + 0.1,
                "{image}"
            );
            assert!(
                number(image, "x") + number(image, "w") <= right + 0.1,
                "{image}"
            );
        }
    }
}

#[test]
fn picture_in_a_text_cell_reflows_before_and_after_inline_conversion() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let info: Value = serde_json::from_str(
        &core
            .create_table_ex_native(0, 0, 0, 1, 2, true, Some(&[20000, 20000]), Some(&[1500]))
            .unwrap(),
    )
    .unwrap();
    let para = info["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = info["controlIdx"].as_u64().unwrap() as usize;
    core.insert_text_in_cell_native(0, para, ctrl, 0, 0, 0, "긴글입니다 ".repeat(14).trim())
        .unwrap();
    let path = [(ctrl, 0, 0)];
    let png = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4,
        0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 100, 248, 15, 0, 1, 5,
        1, 1, 39, 24, 227, 102, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    core.insert_picture_in_cell_native(
        0, para, 0, &path, &png, 8000, 3000, 1, 1, "png", "", None, None,
    )
    .unwrap();
    let path_json = format!(r#"[{{"controlIndex":{ctrl},"cellIndex":0,"cellParaIndex":0}}]"#);
    for props in [
        None,
        Some(r#"{"treatAsChar":true}"#),
        Some(r#"{"width":10000,"height":3600}"#),
    ] {
        if let Some(props) = props {
            core.set_cell_picture_properties_by_path_native(0, para, &path_json, 0, props)
                .unwrap();
        }
        check_cell(&core);
        for bytes in [
            core.export_hwp_native().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            check_cell(&DocumentCore::from_bytes(&bytes).unwrap());
        }
    }
}
