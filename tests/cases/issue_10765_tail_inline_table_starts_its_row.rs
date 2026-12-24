//! 검사 유형: 관계형. 새 줄을 여는 글자처럼 취급한 표가 그 줄의 처음에 놓이는지 본다.
//! 주석 갱신 2026-12-24T13:20:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 기대값은 같은 문단의 글줄 시작, 본문 양 끝과 표 바깥 여백의
//! 관계이고, 같은 편집을 저장해 한글 2024로 인쇄한 PDF의 표 위치와 같다.
//!
//! #9177 부터 표의 세로 위치는 저장 줄에서 얻지만 가로 위치는 앞 줄 글자 끝을 이어 써서,
//! #4370 이 막았던 용지 밖 배치가 글 끝의 표에서 다시 생겼다.

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

/// 빈 문서의 왼쪽 여백 30mm와 본문 폭 42520HU.
const BODY_LEFT: f64 = 30.0 / 25.4 * 96.0;
const BODY_RIGHT: f64 = BODY_LEFT + 42520.0 / 75.0;
/// 표의 기본 바깥 여백 283HU.
const MARGIN: f64 = 283.0 / 75.0;

struct Boxed {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

fn long_text() -> String {
    "긴글입니다 ".repeat(20).trim_end().to_string()
}

fn doc_with(text: &str, tables: &[(usize, u32)], para_format: &str) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text(0, 0, 0, text).unwrap();
    for (at, column) in tables {
        doc.create_table_ex(&format!(
            r#"{{"sectionIdx":0,"paraIdx":0,"charOffset":{at},"rowCount":3,"colCount":2,"treatAsChar":true,"colWidths":[{column},{column}],"rowHeights":[1500,1500,1500]}}"#
        ))
        .unwrap();
    }
    if !para_format.is_empty() {
        doc.apply_para_format(0, 0, para_format).unwrap();
    }
    doc
}

/// 편집한 문서와, 그것을 HWPX·HWP로 저장해 다시 연 문서.
fn saved_forms(mut doc: HwpDocument) -> Vec<(&'static str, HwpDocument)> {
    let hwpx = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let hwp = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
    vec![("편집", doc), ("HWPX", hwpx), ("HWP", hwp)]
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn tables(doc: &HwpDocument) -> Vec<Boxed> {
    let layout: Value =
        serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
    layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|control| control["type"] == "table")
        .map(|table| Boxed {
            left: number(table, "x"),
            right: number(table, "x") + number(table, "w"),
            top: number(table, "y"),
            bottom: number(table, "y") + number(table, "h"),
        })
        .collect()
}

/// 글 조각의 (왼쪽, 보이는 오른쪽 끝, 위).
fn text_runs(doc: &HwpDocument) -> Vec<(f64, f64, f64)> {
    let layout: Value = serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|run| {
            let visible = run["text"].as_str().unwrap().trim_end().chars().count();
            (visible > 0).then(|| {
                let left = number(run, "x");
                let end = run["charX"][visible].as_f64().unwrap();
                (left, left + end, number(run, "y"))
            })
        })
        .collect()
}

fn near(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{label}: {actual:.1}px, 기대 {expected:.1}px"
    );
}

#[test]
fn a_table_that_opens_the_last_row_starts_at_the_line_start() {
    let text = long_text();
    for column in [10600, 17000] {
        for (form, doc) in saved_forms(doc_with(&text, &[(text.chars().count(), column)], "")) {
            let table = &tables(&doc)[0];
            let label = format!("{form} 열 {column}");
            near(table.left, BODY_LEFT + MARGIN, &label);
            let last_text_top = text_runs(&doc).iter().map(|run| run.2).fold(0.0, f64::max);
            assert!(table.top > last_text_top + 10.0, "{label}: 글과 다른 줄");
        }
    }
}

#[test]
fn the_row_start_follows_the_hanging_indent() {
    let text = long_text();
    let format = r#"{"indent":-3000,"marginLeft":2000}"#;
    for (form, doc) in saved_forms(doc_with(&text, &[(text.chars().count(), 10600)], format)) {
        // 내어쓴 문단에서 둘째 줄부터의 글은 모두 같은 자리에서 시작한다.
        let rest = text_runs(&doc).last().unwrap().0;
        assert!(rest > BODY_LEFT + 1.0, "{form}: 내어쓰기 {rest:.1}px");
        near(tables(&doc)[0].left, rest + MARGIN, form);
    }
}

#[test]
fn alignment_places_the_table_row_inside_the_body() {
    let text = long_text();
    for alignment in ["center", "right"] {
        let format = format!(r#"{{"alignment":"{alignment}"}}"#);
        for (form, doc) in saved_forms(doc_with(&text, &[(text.chars().count(), 10600)], &format)) {
            let table = &tables(&doc)[0];
            let (before, after) = (table.left - BODY_LEFT, BODY_RIGHT - table.right);
            let label = format!("{form} {alignment}");
            if alignment == "center" {
                near(before, after, &label);
            } else {
                near(after, MARGIN, &label);
            }
        }
    }
}

#[test]
fn a_second_table_continues_on_the_same_row() {
    let text = long_text();
    let end = text.chars().count();
    for (form, doc) in saved_forms(doc_with(&text, &[(end, 10600), (end, 9000)], "")) {
        let row = tables(&doc);
        assert_eq!(row.len(), 2, "{form}");
        near(row[0].left, BODY_LEFT + MARGIN, form);
        near(row[1].left, row[0].right + 2.0 * MARGIN, form);
        near(row[1].top, row[0].top, form);
    }
}

#[test]
fn text_after_the_table_continues_beside_it() {
    let lead = "긴글입니다 ".repeat(6);
    let text = format!("{lead}표 옆 글");
    let at = lead.chars().count();
    for (form, doc) in saved_forms(doc_with(&text, &[(at, 14000)], "")) {
        let table = &tables(&doc)[0];
        near(table.left, BODY_LEFT + MARGIN, form);
        let beside: Vec<_> = text_runs(&doc)
            .into_iter()
            .filter(|run| run.2 > table.top - 2.0 * MARGIN && run.2 < table.bottom)
            .collect();
        assert!(!beside.is_empty(), "{form}: 표 줄의 글");
        near(beside[0].0, table.right + MARGIN, form);
        assert!(beside.iter().all(|run| run.1 <= BODY_RIGHT + 1.0), "{form}");
    }
}

#[test]
fn a_table_that_fits_after_the_text_stays_beside_it() {
    let text = "짧은 글";
    for (form, doc) in saved_forms(doc_with(text, &[(4, 10600)], "")) {
        let end = text_runs(&doc)[0].1;
        near(tables(&doc)[0].left, end + MARGIN, form);
    }
}
