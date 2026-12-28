//! 검사 유형: 관계형. 떠 있는 표와 글자처럼 취급한 표가 한 문단에 있을 때 글과 표가 모두 한 번씩 그려지는지 본다.
//! 주석 갱신 2026-12-27T00:00:00+09:00. 새 파일.
//! 기대값은 문단에 넣은 글이다. 표를 넣은 차례와 떠 있는 표의 배치, 저장 형식이 달라도 글자는
//! 한 번씩 그려져야 한다.

use rhwp::wasm_api::HwpDocument;

const ONE_LINE: &str = "가나다라 마바사 아자차카 타파하";
const TWO_LINES: &str =
    "가나다라 마바사 아자차카 타파하 거너더러 머버서 어저처커 터퍼허 고노도로 모보소 오조초코 토포호 구누두루";

fn insert_table(doc: &mut HwpDocument, offset: usize, width: u32) -> usize {
    let options = serde_json::json!({
        "sectionIdx": 0, "paraIdx": 0, "charOffset": offset, "rowCount": 1, "colCount": 1,
        "treatAsChar": true, "colWidths": [width], "rowHeights": [1000],
    });
    let result = doc.create_table_ex(&options.to_string()).unwrap();
    let result: serde_json::Value = serde_json::from_str(&result).unwrap();
    result["controlIdx"].as_u64().unwrap() as usize
}

fn insert_floating_table(doc: &mut HwpDocument, wrap: &str) {
    let control = insert_table(doc, 10, 6000);
    let properties = serde_json::json!({
        "treatAsChar": false, "textWrap": wrap, "vertRelTo": "Para", "horzRelTo": "Para",
        "horzOffset": 20000,
    });
    doc.set_table_properties(0, 0, control as u32, &properties.to_string())
        .unwrap();
}

fn drawn_text(doc: &HwpDocument) -> String {
    let mut runs = Vec::new();
    for page in 0..doc.page_count() {
        let layout = doc.get_page_text_layout_native(page).unwrap();
        let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
        for run in layout["runs"].as_array().unwrap() {
            runs.push((
                run["charStart"].as_u64().unwrap_or_default(),
                run["text"].as_str().unwrap().to_owned(),
            ));
        }
    }
    runs.sort_by_key(|run| run.0);
    runs.into_iter()
        .flat_map(|run| run.1.chars().collect::<Vec<_>>())
        .filter(|ch| !ch.is_whitespace())
        .collect()
}

/// 그린 표의 컨트롤 번호. 한 표를 두 번 그리면 번호가 되풀이된다.
fn drawn_tables(doc: &HwpDocument) -> Vec<u64> {
    let mut tables = Vec::new();
    for page in 0..doc.page_count() {
        let layout = doc.get_page_control_layout_native(page).unwrap();
        let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
        for control in layout["controls"].as_array().unwrap() {
            if control["type"] == "table" {
                tables.push(control["controlIdx"].as_u64().unwrap());
            }
        }
    }
    tables.sort_unstable();
    tables
}

/// 자리차지 표가 쪽 아래에 남고 글은 다음 쪽으로 넘어가도 글 속 표는 글과 함께 한 번만 그린다.
#[test]
fn a_table_is_drawn_once_across_a_page_break() {
    for lines_above in 28..46 {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document_native().unwrap();
        doc.insert_text_native(0, 0, 0, TWO_LINES).unwrap();
        insert_floating_table(&mut doc, "TopAndBottom");
        insert_table(&mut doc, 5, 3000);
        for _ in 0..lines_above {
            doc.split_paragraph_native(0, 0, 0, None).unwrap();
        }
        let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
        for (name, doc) in [("편집", &doc), ("HWP", &hwp)] {
            assert_eq!(drawn_tables(doc).len(), 2, "앞 {lines_above}줄, {name}");
            assert_eq!(
                drawn_text(doc).chars().count(),
                TWO_LINES.chars().filter(|ch| !ch.is_whitespace()).count(),
                "앞 {lines_above}줄, {name}"
            );
        }
    }
}

#[test]
fn every_character_is_drawn_once() {
    for text in [ONE_LINE, TWO_LINES] {
        let expected: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
        for wrap in ["TopAndBottom", "Square", "InFrontOfText", "BehindText"] {
            for inline_first in [true, false] {
                let mut doc = HwpDocument::create_empty();
                doc.create_blank_document_native().unwrap();
                doc.insert_text_native(0, 0, 0, text).unwrap();
                if inline_first {
                    insert_table(&mut doc, 5, 3000);
                    insert_floating_table(&mut doc, wrap);
                } else {
                    insert_floating_table(&mut doc, wrap);
                    insert_table(&mut doc, 5, 3000);
                }
                let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
                let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
                let again = HwpDocument::from_bytes(&hwpx.export_hwpx_native().unwrap()).unwrap();
                for (name, doc) in [
                    ("편집", &doc),
                    ("HWP", &hwp),
                    ("HWPX", &hwpx),
                    ("HWPX 두 번", &again),
                ] {
                    assert_eq!(
                        drawn_text(doc),
                        expected,
                        "{wrap}, 글 속 표 먼저 {inline_first}, {name}"
                    );
                    let tables = drawn_tables(doc);
                    assert!(
                        tables.len() == 2 && tables[0] != tables[1],
                        "{wrap}, 글 속 표 먼저 {inline_first}, {name}: {tables:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn inserting_an_inline_table_keeps_the_text_of_a_public_document() {
    let bytes = std::fs::read(format!(
        "{}/samples/task2279/36455850_gyeoljae.hwpx",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
    let count = |doc: &HwpDocument| drawn_text(doc).chars().count();
    let expected = count(&doc);
    insert_table(&mut doc, 1, 3000);
    assert_eq!(count(&doc), expected, "편집");
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    assert_eq!(count(&hwp), expected, "HWP");
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    assert_eq!(count(&hwpx), expected, "HWPX");
}
