//! 검사 유형: 관계형. 떠 있는 개체가 함께 있어도 글자처럼 취급한 표의 폭만큼 줄이 짧아지는지 본다.
//! 주석 갱신 2026-12-27T00:00:00+09:00. 새 파일.
//! 기대값은 떠 있는 개체가 없는 같은 문단이다. 「글 앞으로」·「글 뒤로」·「자리 차지」 개체는 글줄의
//! 폭을 차지하지 않으므로 줄이 나뉘는 자리가 같아야 한다. 한글 2024도 같은 자리에서 나눈다.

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

fn insert_float(doc: &mut HwpDocument, kind: &str, wrap: &str) {
    if kind == "표" {
        let table = insert_table(doc, 10, 5000);
        let properties = serde_json::json!({
            "treatAsChar": false, "textWrap": wrap, "vertRelTo": "Para", "horzRelTo": "Para",
            "horzOffset": 36000,
        });
        doc.set_table_properties(0, 0, table, &properties.to_string())
            .unwrap();
    } else {
        let options = serde_json::json!({
            "sectionIdx": 0, "paraIdx": 0, "charOffset": 3, "width": 2000, "height": 1000,
            "shapeType": "rectangle", "treatAsChar": false, "textWrap": wrap,
            "horzOffset": 30000, "vertOffset": 9000,
        });
        doc.create_shape_control(&options.to_string()).unwrap();
    }
}

/// 마지막 줄에 그린 글. 줄이 나뉘는 자리를 나타낸다.
///
/// 자리차지 표가 있는 문단은 첫 줄의 글이 그려지지 않는 다른 결함(#10916)이 있어 첫 줄은 보지 않는다.
fn last_line(doc: &HwpDocument) -> String {
    let layout = doc.get_page_text_layout_native(0).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    let runs: Vec<(f64, &str)> = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| (run["y"].as_f64().unwrap(), run["text"].as_str().unwrap()))
        .filter(|run| !run.1.trim().is_empty())
        .collect();
    let last = runs.iter().map(|run| run.0).fold(0.0, f64::max);
    let line: String = runs
        .iter()
        .filter(|run| last - run.0 < 5.0)
        .map(|run| run.1)
        .collect();
    line.trim().to_owned()
}

#[test]
fn floating_objects_do_not_change_where_lines_break() {
    let mut alone = document();
    insert_table(&mut alone, 5, 6000);
    let expected = last_line(&alone);
    assert_ne!(
        expected,
        last_line(&document()),
        "표 폭만큼 줄이 일찍 나뉘어야 한다"
    );

    for kind in ["표", "사각형"] {
        for wrap in ["InFrontOfText", "BehindText", "TopAndBottom"] {
            let mut doc = document();
            insert_float(&mut doc, kind, wrap);
            insert_table(&mut doc, 5, 6000);
            let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
            let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
            for (name, doc) in [("편집", &doc), ("HWP", &hwp), ("HWPX", &hwpx)] {
                assert_eq!(last_line(doc), expected, "{kind} {wrap} {name}");
            }
        }
    }
}

/// 글 속 표가 둘이어도 둘의 폭이 모두 줄에 든다. 기대값은 같은 편집을 저장해 한글 2024로 인쇄한
/// PDF에서 둘째 줄이 시작하는 자리다.
#[test]
fn every_inline_table_beside_a_float_takes_its_width() {
    let mut doc = document();
    insert_float(&mut doc, "표", "InFrontOfText");
    insert_table(&mut doc, 13, 3000);
    insert_table(&mut doc, 5, 6000);
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (name, doc) in [("편집", &doc), ("HWP", &hwp), ("HWPX", &hwpx)] {
        assert_eq!(
            last_line(doc),
            "노도로 모보소 오조초코 토포호 구누두루 무부수 우주추쿠 투푸후",
            "{name}"
        );
    }
}

/// 줄을 혼자 채우는 표나 저장 줄에 표가 둘인 문단, 개체 자리 글자가 든 HWP3 문단은 기존 줄 나눔을 지킨다.
/// 기대 쪽수는 같은 편집을 하고 그 문단의 줄 기록을 지운 파일을 한글 2024로 인쇄한 값이다.
#[test]
fn paragraphs_whose_table_fills_the_line_keep_their_page_count() {
    let open = |path: &str| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
    };
    let options = |para: usize| {
        serde_json::json!({
            "sectionIdx": 0, "paraIdx": para, "charOffset": 1, "rowCount": 1, "colCount": 1,
            "treatAsChar": true, "colWidths": [3000], "rowHeights": [1000],
        })
        .to_string()
    };

    let mut form = open("samples/복학원서.hwp");
    form.create_table_ex(&options(16)).unwrap();
    assert_eq!(form.page_count(), 2);

    let mut decorated = open("samples/issue9698/tac_table_after_decoration.hwp");
    decorated.create_table_ex(&options(7)).unwrap();
    assert_eq!(decorated.page_count(), 4);

    let mut drawing = open("samples/issue1892_hwp3_drawing_group_roundtrip.hwp");
    drawing.insert_text_native(0, 2, 1, "가").unwrap();
    assert_eq!(drawing.page_count(), 2);
}
