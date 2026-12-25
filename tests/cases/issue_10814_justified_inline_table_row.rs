//! 검사 유형: 관계형. 글자처럼 취급한 표가 든 줄도 양쪽 맞춤으로 본문 폭을 채우는지 본다.
//! 주석 갱신 2026-12-25T12:00:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 기대값은 줄 끝과 본문 끝의 거리, 한 줄 안 띄어쓰기
//! 폭의 관계이고, 같은 형태의 문단을 한글 2024로 인쇄한 PDF에서도 표 바깥 폭을 뺀 여유를
//! 표 앞뒤의 띄어쓰기에 똑같이 나눈다. 문단의 마지막 줄과 왼쪽 정렬은 늘리지 않는다.

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

/// 빈 문서의 왼쪽 여백 30mm와 본문 폭 42520HU.
const BODY_LEFT: f64 = 30.0 / 25.4 * 96.0;
const BODY_RIGHT: f64 = BODY_LEFT + 42520.0 / 75.0;
/// 표의 기본 바깥 여백 283HU.
const MARGIN: f64 = 283.0 / 75.0;

/// 한 줄에 놓인 글과 표.
struct Row {
    left: f64,
    right: f64,
    /// 줄 끝에 매달린 것을 뺀 띄어쓰기의 폭.
    spaces: Vec<f64>,
    tables: usize,
}

/// 편집한 문서와, 그것을 HWPX·HWP로 저장해 다시 연 문서.
fn saved_forms(words: usize, tables: &[(usize, u32)], alignment: &str) -> Vec<HwpDocument> {
    let text = "긴글입니다 ".repeat(words).trim_end().to_string();
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text(0, 0, 0, &text).unwrap();
    for (at, column) in tables {
        doc.create_table_ex(&format!(
            r#"{{"sectionIdx":0,"paraIdx":0,"charOffset":{at},"rowCount":1,"colCount":1,"treatAsChar":true,"colWidths":[{column}],"rowHeights":[1500]}}"#
        ))
        .unwrap();
    }
    doc.apply_para_format(0, 0, &format!(r#"{{"alignment":"{alignment}"}}"#))
        .unwrap();
    let hwpx = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let hwp = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
    vec![doc, hwpx, hwp]
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn rows(doc: &HwpDocument) -> Vec<Row> {
    let text: Value = serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    let controls: Value =
        serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
    // (위, 줄에 있는 글자들의 (문자, 왼쪽, 오른쪽))
    let mut lines: Vec<(f64, Vec<(char, f64, f64)>)> = Vec::new();
    for run in text["runs"].as_array().unwrap() {
        // 표 칸의 빈 글은 줄의 글이 아니다.
        if run["text"] == "" {
            continue;
        }
        let (x, y) = (number(run, "x"), number(run, "y"));
        if lines.last().is_none_or(|(top, _)| (top - y).abs() > 1.0) {
            lines.push((y, Vec::new()));
        }
        let edges = run["charX"].as_array().unwrap();
        for (index, ch) in run["text"].as_str().unwrap().chars().enumerate() {
            let edge = |at: usize| x + edges[at].as_f64().unwrap();
            lines
                .last_mut()
                .unwrap()
                .1
                .push((ch, edge(index), edge(index + 1)));
        }
    }
    lines
        .into_iter()
        .map(|(top, chars)| {
            let tables: Vec<(f64, f64)> = controls["controls"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|control| {
                    let y = number(control, "y");
                    control["type"] == "table"
                        && y - 1.0 < top + 14.0
                        && top < y + number(control, "h")
                })
                .map(|table| {
                    let left = number(table, "x");
                    (left - MARGIN, left + number(table, "w") + MARGIN)
                })
                .collect();
            let inked = chars
                .iter()
                .filter(|(ch, _, _)| *ch != ' ')
                .map(|(_, left, right)| (*left, *right));
            let (left, right) = inked
                .chain(tables.iter().copied())
                .fold((f64::MAX, f64::MIN), |(low, high), (left, right)| {
                    (low.min(left), high.max(right))
                });
            Row {
                left,
                right,
                spaces: chars
                    .iter()
                    .filter(|(ch, from, _)| *ch == ' ' && *from < right - 0.5)
                    .map(|(_, from, to)| to - from)
                    .collect(),
                tables: tables.len(),
            }
        })
        .collect()
}

fn near(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{label}: {actual:.1}px, 기대 {expected:.1}px"
    );
}

/// 마지막 줄이 아닌 줄은 본문 폭을 채우고, 한 줄 안의 띄어쓰기 폭은 모두 같다.
fn assert_filled(words: usize, tables: &[(usize, u32)], in_first_row: usize, label: &str) {
    for (form, doc) in saved_forms(words, tables, "justify").iter().enumerate() {
        let rows = rows(doc);
        assert_eq!(rows[0].tables, in_first_row, "{label}: 첫 줄의 표 수");
        for (index, row) in rows[..rows.len() - 1].iter().enumerate() {
            let label = format!("{label} 형식 {form} {index}번째 줄");
            near(row.left, BODY_LEFT, &label);
            near(row.right, BODY_RIGHT, &label);
            for space in &row.spaces {
                near(*space, row.spaces[0], &label);
            }
        }
    }
}

#[test]
fn a_row_with_a_table_in_the_middle_fills_the_body() {
    assert_filled(22, &[(20, 6000)], 1, "글 가운데");
}

#[test]
fn a_space_after_a_table_that_opens_the_row_is_shared_too() {
    assert_filled(22, &[(0, 6000)], 1, "줄머리");
    // 표 바로 뒤가 띄어쓰기인 줄. 줄머리 공백이 아니라 표와 글 사이의 띄어쓰기다.
    assert_filled(22, &[(5, 6000)], 1, "띄어쓰기 앞");
}

#[test]
fn a_row_with_a_table_near_its_end_fills_the_body() {
    assert_filled(22, &[(36, 6000)], 1, "줄 뒤쪽");
}

/// 표 옆에 띄어쓰기 없이 두 글자만 드는 줄. 한글 2024는 두 글자 사이를 벌려 본문 끝에 맞춘다.
#[test]
fn a_row_without_spaces_spreads_its_letters() {
    assert_filled(20, &[(0, 39600)], 1, "두 글자");
}

/// 줄 나눔이 한글 2024 인쇄와 같은 합성 문서. 한 줄에 표가 둘인 문단이 들어 있다.
#[test]
fn a_row_with_two_tables_fills_the_body() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/justified-inline-table-row/justified-inline-table-row.hwpx"
    ))
    .unwrap();
    let rows = rows(&HwpDocument::new(&bytes).unwrap());
    let shared: Vec<&Row> = rows.iter().filter(|row| row.tables == 2).collect();
    assert_eq!(shared.len(), 1, "표가 둘인 줄");
    near(shared[0].left, BODY_LEFT, "왼쪽");
    near(shared[0].right, BODY_RIGHT, "오른쪽");
    for space in &shared[0].spaces {
        near(*space, shared[0].spaces[0], "띄어쓰기");
    }
}

#[test]
fn last_rows_and_left_aligned_rows_keep_their_natural_spaces() {
    let natural = rows(&saved_forms(3, &[], "left")[0])[0].spaces[0];
    for doc in saved_forms(14, &[(60, 6000)], "justify") {
        let rows = rows(&doc);
        let last = rows.last().unwrap();
        assert_eq!(last.tables, 1, "마지막 줄의 표 수");
        near(last.spaces[0], natural, "마지막 줄");
    }
    for doc in saved_forms(22, &[(20, 6000)], "left") {
        near(rows(&doc)[0].spaces[0], natural, "왼쪽 정렬");
    }
}
