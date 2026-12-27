//! 검사 유형: 관계형. 글자처럼 취급한 표의 속성을 바꾸면 줄도 다시 나뉘는지 본다.
//! 주석 갱신 2026-12-27T00:00:00+09:00. 새 파일.
//! 기대값은 같은 모양을 처음부터 만든 문단이다. 떠 있는 표는 글줄의 폭을 차지하지 않으므로 표가
//! 없을 때와, 다시 글자처럼 취급한 표는 처음 넣었을 때와 같은 자리에서 줄이 나뉘어야 한다.

use rhwp::wasm_api::HwpDocument;

const TEXT: &str = "가나다라 마바사 아자차카 타파하 거너더러 머버서 어저처커 터퍼허 고노도로 모보소 오조초코 토포호 구누두루 무부수 우주추쿠 투푸후";

fn document() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, TEXT).unwrap();
    doc
}

fn insert_table(doc: &mut HwpDocument, offset: usize, width: u32) -> u32 {
    let options = serde_json::json!({
        "sectionIdx": 0, "paraIdx": 0, "charOffset": offset, "rowCount": 1, "colCount": 1,
        "treatAsChar": true, "colWidths": [width], "rowHeights": [1000],
    });
    let result = doc.create_table_ex(&options.to_string()).unwrap();
    let result: serde_json::Value = serde_json::from_str(&result).unwrap();
    result["controlIdx"].as_u64().unwrap() as u32
}

/// 첫 줄에 그린 글.
fn first_line(doc: &HwpDocument) -> String {
    let layout = doc.get_page_text_layout_native(0).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    let runs: Vec<(f64, &str)> = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| (run["y"].as_f64().unwrap(), run["text"].as_str().unwrap()))
        .filter(|run| !run.1.trim().is_empty())
        .collect();
    let line: String = runs
        .iter()
        .filter(|run| run.0 - runs[0].0 < 5.0)
        .map(|run| run.1)
        .collect();
    line.trim().to_owned()
}

fn set(doc: &mut HwpDocument, table: u32, properties: serde_json::Value) {
    doc.set_table_properties(0, 0, table, &properties.to_string())
        .unwrap();
}

fn check(doc: &HwpDocument, expected: &str, step: &str) {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (name, doc) in [("편집", doc), ("HWP", &hwp), ("HWPX", &hwpx)] {
        assert_eq!(first_line(doc), expected, "{step} {name}");
    }
}

#[test]
fn lines_break_again_when_a_table_leaves_or_joins_them() {
    let without = first_line(&document());
    for wrap in ["InFrontOfText", "BehindText", "TopAndBottom"] {
        let mut doc = document();
        let table = insert_table(&mut doc, 10, 5000);
        let inline = first_line(&doc);
        assert_ne!(inline, without, "표 폭만큼 줄이 짧아져야 한다");
        set(
            &mut doc,
            table,
            serde_json::json!({
                "treatAsChar": false, "textWrap": wrap, "vertRelTo": "Para",
                "horzRelTo": "Para", "horzOffset": 36000,
            }),
        );
        check(&doc, &without, wrap);
        set(&mut doc, table, serde_json::json!({ "treatAsChar": true }));
        check(&doc, &inline, "다시 글자처럼 취급");
    }
}

#[test]
fn lines_break_again_when_outer_margins_change() {
    let mut wide = document();
    insert_table(&mut wide, 10, 11000);
    let mut doc = document();
    let table = insert_table(&mut doc, 10, 5000);
    let before = first_line(&doc);
    set(
        &mut doc,
        table,
        serde_json::json!({ "outerLeft": 3283, "outerRight": 3283 }),
    );
    assert_ne!(first_line(&doc), before);
    check(&doc, &first_line(&wide), "바깥 여백");
}

/// 칸 안 줄은 화면과 HWP만 본다. HWPX는 이 칸의 줄 기록을 싣지 않아, 열 때 줄을 따로 나눈다.
fn check_cell(doc: &HwpDocument, expected: &str, step: &str) {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    for (name, doc) in [("편집", doc), ("HWP", &hwp)] {
        assert_eq!(first_line(doc), expected, "{step} {name}");
    }
}

/// 1×1 표를 만들고 (바깥 문단, 칸 주소)를 준다.
fn document_with_cell() -> (HwpDocument, u32, serde_json::Value) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    let outer: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 1, 1).unwrap()).unwrap();
    let cell = serde_json::json!([{
        "controlIndex": outer["controlIdx"], "cellIndex": 0, "cellParaIndex": 0,
    }]);
    (doc, outer["paraIdx"].as_u64().unwrap() as u32, cell)
}

#[test]
fn lines_in_a_cell_break_again_when_a_nested_table_leaves_or_joins_them() {
    let (mut plain, host, cell) = document_with_cell();
    plain
        .insert_text_in_cell_by_path_api(0, host, &cell.to_string(), 0, TEXT)
        .unwrap();
    let without = first_line(&plain);

    let (mut doc, host, mut cell) = document_with_cell();
    let options = r#"{"rowCount":1,"colCount":1,"colWidths":[9000],"rowHeights":[1000]}"#;
    let inner = doc
        .create_table_in_cell_by_path(0, host, &cell.to_string(), 0, options)
        .unwrap();
    let inner: serde_json::Value = serde_json::from_str(&inner).unwrap();
    // 칸 안 표는 새 문단에 홀로 놓인다. 그 표 뒤에 글을 이어 써 한 줄에 함께 둔다.
    cell[0]["cellParaIndex"] = inner["cellPath"][0]["cellParaIndex"].clone();
    doc.insert_text_in_cell_by_path_api(0, host, &cell.to_string(), 1, TEXT)
        .unwrap();
    let path = inner["cellPath"].to_string();
    let inline = first_line(&doc);
    for wrap in ["InFrontOfText", "TopAndBottom"] {
        let floating = serde_json::json!({
            "treatAsChar": false, "textWrap": wrap, "vertRelTo": "Para",
            "horzRelTo": "Para", "horzOffset": 30000,
        });
        doc.set_table_properties_by_path(0, host, &path, &floating.to_string())
            .unwrap();
        check_cell(&doc, &without, &format!("칸 안 {wrap}"));
        doc.set_table_properties_by_path(0, host, &path, r#"{"treatAsChar":true}"#)
            .unwrap();
        check_cell(&doc, &inline, "칸 안 다시 글자처럼 취급");
    }
}
