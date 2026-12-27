//! 관계형. 한 칸짜리 표 안에 이어진 한 행 표들의 쪽 경계(#10914)와 하이퍼링크 앞 공백(#10915).
//! 주석 갱신: 2026-12-27 09:40 KST (새 파일)
//! 측정: 2026-12-27, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 10쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: 98.60 / 98.58 (수정 전 Native 29.14)
//! - 1쪽 100.00 / 100.00, 2쪽 99.80 / 99.78, 3쪽 98.60 / 98.58
//! - 4쪽 100.00 / 100.00, 5쪽 100.00 / 100.00, 6쪽 100.00 / 100.00
//! - 7쪽 100.00 / 99.96, 8쪽 100.00 / 100.00, 9쪽 99.37 / 99.26
//! - 10쪽 99.57 / 99.52
//!
//! 증거: `mydocs/pr/assets/issue_10914/{native,wasm,base}/`.
//!
//! 견본은 공공 연구용역 문서(1160100-202000018)의 앞부분만 남기고 글·링크 주소를 전진 폭이 같은
//! 중립 글자로, 그림을 단색으로 바꾼 것이다. 저장 줄과 문단 속성은 그대로다. 기준 PDF는
//! 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10914/one-cell-row-list-table.hwp";
/// 여러 쪽에 걸친 한 칸짜리 표의 문단.
const HOST: usize = 123;
/// 안쪽 줄이 되감겨 7·8쪽에 나뉘는 행과 9·10쪽에 나뉘는 행.
const SPLIT_ROW: usize = 41;
const LAST_SPLIT_ROW: usize = 79;
/// 표 뒤에 책갈피와 공백 줄이 있는 행. 뒤쪽은 공백 줄을 앞쪽에 남기고 표만 넘어왔다.
const BLANK_LINE_ROW: usize = 11;
const MOVED_BLANK_LINE_ROW: usize = 60;

struct Row {
    para: usize,
    top: f64,
    bottom: f64,
    lines: usize,
}

fn load() -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱")
}

fn find_table(para: &mut Paragraph) -> Option<&mut Table> {
    para.controls.iter_mut().find_map(|control| match control {
        Control::Table(table) => Some(table.as_mut()),
        _ => None,
    })
}

fn table_of(para: &mut Paragraph) -> &mut Table {
    find_table(para).expect("표 문단")
}

fn host(document: &mut Document) -> &mut Table {
    table_of(&mut document.sections[0].paragraphs[HOST])
}

fn row(document: &mut Document, index: usize) -> &mut Table {
    table_of(&mut host(document).cells[0].paragraphs[index])
}

fn edited(change: impl FnOnce(&mut Document)) -> HwpDocument {
    let mut doc = load();
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node["children"].as_array().into_iter().flatten()
}

fn span(node: &Value) -> (f64, f64) {
    let top = node["bbox"]["y"].as_f64().expect("위끝");
    (top, top + node["bbox"]["h"].as_f64().expect("높이"))
}

fn descendants<'a>(node: &'a Value, kind: &str, out: &mut Vec<&'a Value>) {
    for child in children(node) {
        if child["type"] == kind {
            out.push(child);
        }
        descendants(child, kind, out);
    }
}

/// 쪽(1부터)에 있는 바깥 표 조각. 없으면 `Null`.
fn outer(doc: &HwpDocument, page: u32) -> Value {
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    let tree: Value = serde_json::from_str(&tree).expect("JSON");
    let mut tables = Vec::new();
    descendants(&tree, "Table", &mut tables);
    let found = tables.into_iter().find(|table| table["pi"] == HOST);
    found.cloned().unwrap_or(Value::Null)
}

/// 그 쪽 바깥 표의 셀에 바로 놓인 안쪽 표들.
fn rows(doc: &HwpDocument, page: u32) -> Vec<Row> {
    let outer = outer(doc, page);
    let cells = children(&outer).flat_map(children);
    cells
        .filter(|node| node["type"] == "Table")
        .map(|node| {
            let mut lines = Vec::new();
            descendants(node, "TextLine", &mut lines);
            let (top, bottom) = span(node);
            Row {
                para: node["pi"].as_u64().expect("문단") as usize,
                top,
                bottom,
                lines: lines.len(),
            }
        })
        .collect()
}

fn find(rows: &[Row], para: usize) -> Option<&Row> {
    rows.iter().find(|row| row.para == para)
}

/// ` 00.0 nn` 줄의 앞 공백과 낱말 사이 공백 폭.
fn blank_widths(doc: &HwpDocument) -> (f64, f64) {
    let layout = doc.get_page_text_layout(6).expect("글 배치");
    let layout: Value = serde_json::from_str(&layout).expect("JSON");
    // 스타일 경계에서 나뉜 런도 같은 줄이면 이어 읽는다.
    let mut lines: Vec<(f64, String, Vec<f64>)> = Vec::new();
    for run in layout["runs"].as_array().expect("런") {
        let number = |value: &Value| value.as_f64().expect("좌표");
        let (x, y) = (number(&run["x"]), number(&run["y"]));
        let text = run["text"].as_str().expect("글");
        let edges = run["charX"].as_array().expect("글자 위치");
        let starts = edges.iter().take(text.chars().count());
        let starts: Vec<f64> = starts.map(|edge| x + number(edge)).collect();
        match lines.last_mut() {
            Some((top, line, xs)) if *top == y && !text.starts_with(' ') && line == " " => {
                line.push_str(text);
                xs.extend(starts);
            }
            _ => lines.push((y, text.to_string(), starts)),
        }
    }
    let (_, _, x) = lines
        .iter()
        .find(|(_, text, _)| text.starts_with(" 00.0 ") && text.trim().len() == 7)
        .expect("공백으로 시작하는 링크 줄");
    (x[1] - x[0], x[6] - x[5])
}

/// 한/글 2020 Print 와 같은 쪽에 같은 행이 놓인다. 저장 줄이 되감긴 두 행만 두 쪽에 나뉜다.
#[test]
fn each_row_stays_on_the_page_hancom_prints_it() {
    let doc = load();
    assert_eq!(doc.page_count(), 10, "한/글 2020 Print 전체 쪽수");
    let expected = [
        (5, 2..=2),
        (6, 3..=20),
        (7, 21..=SPLIT_ROW),
        (8, SPLIT_ROW..=59),
        (9, 60..=LAST_SPLIT_ROW),
        (10, LAST_SPLIT_ROW..=86),
    ];
    for (page, range) in expected {
        let paras: Vec<usize> = rows(&doc, page).iter().map(|row| row.para).collect();
        assert_eq!(paras, range.collect::<Vec<_>>(), "{page}쪽");
    }
}

/// 나뉜 행은 앞쪽에 칸마다 첫 줄을, 뒤쪽에 나머지 줄을 둔다. 뒤 행은 조각 아래에서 시작한다.
#[test]
fn a_row_with_rewound_lines_is_split_between_its_lines() {
    let doc = load();
    let (before, after) = (rows(&doc, 7), rows(&doc, 8));
    assert_eq!(find(&before, SPLIT_ROW).expect("앞 조각").lines, 3);
    let rest = find(&after, SPLIT_ROW).expect("뒤 조각");
    assert_eq!(rest.lines, 3);
    assert!(find(&after, SPLIT_ROW + 1).expect("뒤 행").top >= rest.bottom);
}

/// 반례: 줄이 되감기지 않은 행은 나누지 않고 통째로 다음 쪽에서 시작한다.
#[test]
fn a_row_without_rewound_lines_moves_as_a_whole() {
    let doc = edited(|document| {
        let mut changed = 0;
        for cell in &mut row(document, SPLIT_ROW).cells {
            for para in &mut table_of(&mut cell.paragraphs[0]).cells[0].paragraphs {
                for index in 1..para.line_segs.len() {
                    let previous = &para.line_segs[index - 1];
                    let end = previous.vertical_pos + previous.line_height + previous.line_spacing;
                    changed += usize::from(para.line_segs[index].vertical_pos != end);
                    para.line_segs[index].vertical_pos = end;
                }
            }
        }
        assert!(changed > 0, "되감긴 줄");
    });
    assert!(find(&rows(&doc, 7), SPLIT_ROW).is_none());
    assert_eq!(find(&rows(&doc, 8), SPLIT_ROW).expect("통째 행").lines, 6);
}

/// 책갈피는 자리를 차지하지 않는다. 표 뒤 공백 줄(1600HU)만큼 아래에서 다음 행이 시작한다.
#[test]
fn blank_line_after_a_bookmarked_table_keeps_its_height() {
    let rows = rows(&load(), 6);
    let host = find(&rows, BLANK_LINE_ROW).expect("공백 줄이 있는 행");
    let next = find(&rows, BLANK_LINE_ROW + 1).expect("다음 행");
    let gap = next.top - host.bottom;
    assert!(gap >= 1600.0 / 75.0, "공백 줄 {gap:.1}");
}

/// 반례: 공백 줄이 앞쪽 끝에 남고 표만 넘어온 행 뒤에는 그 줄 높이가 없다.
#[test]
fn blank_line_left_on_the_previous_page_adds_no_height() {
    let rows = rows(&load(), 9);
    let host = find(&rows, MOVED_BLANK_LINE_ROW).expect("넘어온 행");
    let next = find(&rows, MOVED_BLANK_LINE_ROW + 1).expect("다음 행");
    let gap = next.top - host.bottom;
    assert!((0.0..1000.0 / 75.0).contains(&gap), "행 사이 {gap:.1}");
}

/// 표 뒤에 글자처럼 놓인 그림은 표 아래의 제 줄에 있고 바깥 표 조각이 그 줄까지 담는다.
#[test]
fn inline_picture_after_the_table_sits_below_it() {
    let doc = load();
    let outer = outer(&doc, 5);
    let mut images = Vec::new();
    descendants(&outer, "Image", &mut images);
    let (top, bottom) = span(images.last().expect("가로줄 그림"));
    let table = rows(&doc, 5).pop().expect("머리 행");
    assert!(top >= table.bottom, "{top:.1} / {:.1}", table.bottom);
    let cell = children(&outer).next().expect("바깥 칸");
    assert!(
        bottom <= span(cell).1 + 0.1,
        "{bottom:.1} / {:?}",
        span(cell)
    );
}

/// 하이퍼링크 시작 뒤의 공백은 낱말 사이 공백과 같은 폭으로 늘어난다.
#[test]
fn blank_after_a_hyperlink_start_shares_the_justified_space() {
    let (lead, inner) = blank_widths(&load());
    assert!((lead - inner).abs() <= 0.2, "{lead:.1} / {inner:.1}");
}

/// 반례: 필드가 없으면 같은 공백은 줄 머리 들여쓰기라 늘어나지 않는다.
#[test]
fn leading_blank_without_a_field_keeps_its_natural_width() {
    let doc = edited(|document| {
        let mut changed = 0;
        for paragraph in &mut host(document).cells[0].paragraphs {
            for control in &mut paragraph.controls {
                let Control::Table(row) = control else {
                    continue;
                };
                for cell in &mut row.cells {
                    let inner = find_table(&mut cell.paragraphs[0]);
                    for para in inner.into_iter().flat_map(|t| &mut t.cells[0].paragraphs) {
                        changed += para.field_ranges.len();
                        para.field_ranges.clear();
                        para.controls.retain(|c| !matches!(c, Control::Field(_)));
                    }
                }
            }
        }
        assert!(changed > 0, "하이퍼링크");
    });
    let (lead, inner) = blank_widths(&doc);
    assert!(lead + 5.0 < inner, "{lead:.1} / {inner:.1}");
}
