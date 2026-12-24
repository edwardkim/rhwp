//! 검사 유형: 관계형. 글자처럼 취급한 표가 있는 문단의 모든 줄이 문단 정렬을 따르는지 본다.
//! 주석 갱신 2026-12-24T18:10:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 기대값은 줄의 양 끝과 본문 양 끝의 거리 관계이고,
//! 같은 형태의 문단을 한글 2024로 인쇄한 PDF에서도 글과 표를 한 줄로 묶어 정렬한다.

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

/// 줄의 양 끝이 정렬대로 본문 안에 놓였는지 본다.
fn assert_aligned(alignment: &str, left: f64, right: f64, label: &str) {
    if alignment == "center" {
        near(left - BODY_LEFT, BODY_RIGHT - right, label);
    } else {
        near(right, BODY_RIGHT, label);
    }
    assert!(left > BODY_LEFT - 0.5, "{label}: 왼쪽 {left:.1}px");
}

const ALIGNMENTS: [&str; 2] = ["center", "right"];

fn format_of(alignment: &str) -> String {
    format!(r#"{{"alignment":"{alignment}"}}"#)
}

#[test]
fn every_text_row_above_the_table_follows_the_alignment() {
    let text = long_text();
    let tables = [(text.chars().count(), 10600)];
    for alignment in ALIGNMENTS {
        for (form, doc) in saved_forms(doc_with(&text, &tables, &format_of(alignment))) {
            let rows = text_runs(&doc);
            assert_eq!(rows.len(), 3, "{form}: 글 줄 수");
            for (index, (left, right, _)) in rows.into_iter().enumerate() {
                let label = format!("{form} {alignment} {index}번째 줄");
                assert_aligned(alignment, left, right, &label);
            }
        }
    }
}

#[test]
fn a_row_shared_with_a_table_is_aligned_as_one_unit() {
    let text = "긴글입니다 ".repeat(17).trim_end().to_string();
    let at = text.chars().count();
    for alignment in ALIGNMENTS {
        for (form, doc) in saved_forms(doc_with(&text, &[(at, 8000)], &format_of(alignment))) {
            let last = *text_runs(&doc).last().unwrap();
            let table = &tables(&doc)[0];
            let label = format!("{form} {alignment}");
            near(table.left, last.1 + MARGIN, &label);
            assert_aligned(alignment, last.0, table.right + MARGIN, &label);
        }
    }
}

#[test]
fn text_on_later_rows_does_not_shift_the_first_row() {
    let text = format!("짧은 글\n{}", "긴글입니다 ".repeat(12).trim_end());
    for alignment in ALIGNMENTS {
        for (form, doc) in saved_forms(doc_with(&text, &[(4, 8000)], &format_of(alignment))) {
            let runs = text_runs(&doc);
            let table = &tables(&doc)[0];
            let label = format!("{form} {alignment}");
            near(table.left, runs[0].1 + MARGIN, &label);
            assert_aligned(alignment, runs[0].0, table.right + MARGIN, &label);
            let last = runs.last().unwrap();
            assert_aligned(alignment, last.0, last.1, &label);
        }
    }
}

#[test]
fn hanging_rows_are_aligned_inside_the_indented_width() {
    let text = "긴글입니다 ".repeat(17).trim_end().to_string();
    let at = text.chars().count();
    // 둘째 줄부터의 왼쪽 끝: 왼쪽 여백과 내어쓰기.
    let justified = doc_with(
        &text,
        &[(at, 8000)],
        r#"{"indent":-3000,"marginLeft":2000}"#,
    );
    let rest_left = text_runs(&justified).last().unwrap().0;
    let format = r#"{"alignment":"center","indent":-3000,"marginLeft":2000}"#;
    for (form, doc) in saved_forms(doc_with(&text, &[(at, 8000)], format)) {
        let last = *text_runs(&doc).last().unwrap();
        let right = tables(&doc)[0].right + MARGIN;
        near(last.0 - rest_left, BODY_RIGHT - right, form);
    }
}

#[test]
fn a_footnote_number_counts_toward_the_row_width() {
    let text = "긴글입니다 ".repeat(17).trim_end().to_string();
    let at = text.chars().count();
    let mut doc = doc_with(&text, &[(at, 8000)], &format_of("right"));
    doc.insert_footnote(0, 0, at as u32 - 2).unwrap();
    for (form, doc) in saved_forms(doc) {
        near(tables(&doc)[0].right + MARGIN, BODY_RIGHT, form);
    }
}

#[test]
fn left_and_justified_rows_still_start_at_the_line_start() {
    let text = long_text();
    let tables = [(text.chars().count(), 10600)];
    for alignment in ["left", "justify"] {
        for (form, doc) in saved_forms(doc_with(&text, &tables, &format_of(alignment))) {
            for (left, _, _) in text_runs(&doc) {
                near(left, BODY_LEFT, &format!("{form} {alignment}"));
            }
        }
    }
}
