//! 관계형·고정형. 저장 줄이 알려 주는 표·그림·글줄의 자리(#11019~#11025).
//! 주석 갱신: 2026-12-29 12:00 KST (새 파일)
//! 측정: 2026-12-29, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `row-split-in-empty-band.hwp`(#11019, 전체 5쪽) 최저 100.00 / 99.64 (수정 전 Native 81.71):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 3쪽 100.00 / 99.64, 4쪽 100.00 / 100.00, 5쪽 100.00 / 100.00
//! - `row-ending-above-thin-band.hwp`(#11019, 전체 3쪽) 최저 99.84 / 99.52 (수정 전 Native 80.76):
//!   1쪽 100.00 / 100.00, 2쪽 99.86 / 99.67, 3쪽 99.84 / 99.52
//! - `nested-rows-over-page.hwp`(#11020, 전체 3쪽) 최저 99.98 / 99.90 (수정 전 Native 66.83):
//!   1쪽 100.00 / 100.00, 2쪽 99.98 / 99.90, 3쪽 99.98 / 99.99
//! - `text-after-continued-table.hwp`(#11021, 전체 3쪽) 최저 99.71 / 99.70 (수정 전 Native 67.02):
//!   1쪽 100.00 / 100.00, 2쪽 99.71 / 99.70, 3쪽 99.96 / 99.98
//! - `text-between-picture-bands.hwp`(#11021, 전체 9쪽) 최저 99.25 / 99.26 (수정 전 Native 96.08):
//!   1쪽 100.00 / 100.00, 2쪽 99.99 / 100.00, 3쪽 99.25 / 99.26, 4쪽 100.00 / 100.00, 5쪽 100.00 / 99.98, 6쪽 100.00 / 100.00, 7쪽 100.00 / 100.00, 8쪽 99.99 / 99.98, 9쪽 100.00 / 100.00
//! - `rows-with-unequal-widths.hwp`(#11022, 전체 3쪽) 최저 99.98 / 99.94 (수정 전 Native 95.53):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 3쪽 99.98 / 99.94
//! - `picture-raised-in-cell.hwp`(#11022, 전체 2쪽) 최저 100.00 / 99.99 (수정 전 Native 96.39):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 99.99
//! - `contents-and-stacked-tables.hwp`(#11023, 전체 4쪽) 최저 98.91 / 98.90 (수정 전 Native 66.60):
//!   1쪽 98.98 / 98.90, 2쪽 98.91 / 98.96, 3쪽 99.99 / 99.67, 4쪽 99.55 / 99.56
//! - `one-dot-leaders.hwp`(#11024, 전체 6쪽) 최저 98.71 / 98.74 (수정 전 Native 91.46):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 99.98, 3쪽 100.00 / 99.99, 4쪽 98.71 / 98.74, 5쪽 100.00 / 99.97, 6쪽 100.00 / 100.00
//! - `bar-on-top-aligned-line.hwp`(#11024, 전체 2쪽) 최저 100.00 / 99.98 (수정 전 Native 94.25):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 99.98
//! - `float-below-inline-table.hwpx`(#11025, 전체 4쪽) 최저 100.00 / 98.70 (수정 전 Native 77.08):
//!   1쪽 100.00 / 99.87, 2쪽 100.00 / 100.00, 3쪽 100.00 / 100.00, 4쪽 100.00 / 98.70
//!
//! 증거: `mydocs/pr/assets/issue_11019/{native,wasm,base}/`.
//!
//! 견본은 공공 자료(6540000-202500260, 1073500-202100024, 64770, 1480000-201300260,
//! 6500000-202100029, 156067089, 1490000-201400004, 36370692)에서 문제가 난 문단만 남기고 글을
//! 중립 문자로, 그림을 단색으로 바꾼 것이다. 저장 줄과 개체 속성은 그대로다.
//! 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

/// 내용이 끝난 행의 빈 띠에서 쪽이 갈리는 네 행 표.
const EMPTY_BAND: &str = "row-split-in-empty-band.hwp";
/// 두 칸에 나란히 든 안쪽 표가 같은 행에서 쪽을 넘는 표.
const NESTED: &str = "nested-rows-over-page.hwp";
/// 이어진 표가 끝난 자리에 다음 문단의 저장 줄이 맞닿는 문서.
const CONTINUED: &str = "text-after-continued-table.hwp";
/// 행마다 칸 폭의 합이 다른 안쪽 표.
const UNEQUAL: &str = "rows-with-unequal-widths.hwp";
/// 남은 띠가 다음 글줄보다 얇은 자리에서 끝나는 행 조각.
const THIN_BAND: &str = "row-ending-above-thin-band.hwp";
/// 세로 오프셋이 음수인 그림이 첫 줄을 미는 칸.
const RAISED: &str = "picture-raised-in-cell.hwp";
/// 자리차지 그림 띠 아래에 글줄과 표가 이어지는 문서.
const BANDS: &str = "text-between-picture-bands.hwp";
/// 저장 폭이 줄 끝보다 앞에서 끝나는 차례와 표 사이에 놓인 주석.
const CONTENTS: &str = "contents-and-stacked-tables.hwp";
/// HFT 기호 슬롯의 한점 리더.
const LEADERS: &str = "one-dot-leaders.hwp";
/// 위쪽 정렬 줄에 글과 함께 놓인 막대.
const BAR: &str = "bar-on-top-aligned-line.hwp";
/// 줄 정보가 빠진 문단과 자리차지 표가 섞인 구역.
const FLOAT: &str = "float-below-inline-table.hwpx";

fn edited(name: &str, change: impl FnOnce(&mut Document)) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11019")
        .join(name);
    let mut doc =
        HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

fn open(name: &str) -> HwpDocument {
    edited(name, |_| {})
}

fn px(hwpunit: i32) -> f64 {
    f64::from(hwpunit) / 75.0
}

fn stored_top(doc: &HwpDocument, para: usize) -> f64 {
    px(doc.document().sections[0].paragraphs[para].line_segs[0].vertical_pos)
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node["children"].as_array().into_iter().flatten()
}

fn top(node: &Value) -> f64 {
    node["bbox"]["y"].as_f64().expect("위끝")
}

fn bottom(node: &Value) -> f64 {
    top(node) + node["bbox"]["h"].as_f64().expect("높이")
}

fn left(node: &Value) -> f64 {
    node["bbox"]["x"].as_f64().expect("왼끝")
}

/// 본문 노드. 머리말과 꼬리말은 뺀다.
fn body(doc: &HwpDocument, page: u32) -> Value {
    fn find(node: &Value) -> Option<Value> {
        if node["type"] == "Body" {
            return Some(node.clone());
        }
        children(node).find_map(find)
    }
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    find(&serde_json::from_str(&tree).expect("JSON")).expect("본문")
}

/// 조건에 맞는 자손. 조건에 맞은 노드 안으로는 들어가지 않는다.
fn within<'a>(node: &'a Value, wanted: &dyn Fn(&Value) -> bool) -> Vec<&'a Value> {
    children(node)
        .flat_map(|child| {
            if wanted(child) {
                vec![child]
            } else {
                within(child, wanted)
            }
        })
        .collect()
}

fn kind<'a>(node: &'a Value, kind: &'static str) -> Vec<&'a Value> {
    within(node, &move |child| child["type"] == kind)
}

/// 본문 문단 `para` 의 첫 글줄 위끝(본문 위끝 기준). 표와 글상자 안의 글은 보지 않는다.
fn line_top(body: &Value, para: usize) -> f64 {
    let lines = within(body, &|node| {
        matches!(
            node["type"].as_str(),
            Some("TextLine" | "Table" | "Rect" | "Group")
        )
    });
    let line = lines
        .into_iter()
        .find(|node| node["type"] == "TextLine" && node["pi"] == para)
        .unwrap_or_else(|| panic!("문단 {para}의 글줄"));
    top(line) - top(body)
}

fn cell<'a>(table: &'a Value, row: u64, col: u64) -> &'a Value {
    kind(table, "Cell")
        .into_iter()
        .find(|cell| cell["row"] == row && cell["col"] == col)
        .unwrap_or_else(|| panic!("칸 {row},{col}"))
}

/// 표와 그림 띠 뒤의 글은 한/글이 저장한 줄 자리에서 시작한다.
#[test]
fn text_after_tables_and_picture_bands_starts_at_its_stored_line() {
    let expected: [(&str, u32, &[(u32, std::ops::RangeInclusive<usize>)]); 4] = [
        (EMPTY_BAND, 5, &[(5, 38..=39)]),
        (NESTED, 3, &[(3, 13..=13)]),
        (CONTINUED, 3, &[(3, 7..=8), (3, 10..=10)]),
        (BANDS, 9, &[(2, 7..=13), (3, 19..=21), (5, 29..=31)]),
    ];
    for (name, pages, places) in expected {
        let doc = open(name);
        assert_eq!(
            doc.page_count(),
            pages,
            "{name}: 한/글 2020 Print 전체 쪽수"
        );
        for (page, paras) in places {
            let body = body(&doc, *page);
            for para in paras.clone() {
                let (painted, stored) = (line_top(&body, para), stored_top(&doc, para));
                assert!(
                    (painted - stored).abs() < 0.2,
                    "{name} {page}쪽 문단 {para}: {painted} {stored}"
                );
            }
        }
    }
}

/// 반례: 다음 저장 줄이 상자를 닫지 않으면 갈린 행은 빈 띠의 나머지를 소유하지 않는다.
#[test]
fn row_split_in_an_empty_band_needs_the_closing_stored_line() {
    let table_height = |shift: i32| {
        let doc = edited(EMPTY_BAND, |document| {
            for para in &mut document.sections[0].paragraphs[38..] {
                for line in &mut para.line_segs {
                    line.vertical_pos += shift;
                }
            }
        });
        let body = body(&doc, 5);
        let table = kind(&body, "Table")[0];
        bottom(table) - top(table)
    };
    let (stored, moved) = (table_height(0), table_height(600));
    assert!((stored - table_height(0)).abs() < 0.01);
    assert!((stored - moved).abs() > 1.0, "{stored} {moved}");
}

/// 두 칸의 안쪽 표는 같은 행에서 갈리고, 갈린 행부터 끝 행까지 다음 쪽에 이어진다.
#[test]
fn nested_tables_side_by_side_break_at_the_same_row() {
    let doc = open(NESTED);
    let pages: Vec<Value> = [2, 3].map(|page| body(&doc, page)).into();
    for col in [0, 1] {
        let rows = |page: &Value| -> Vec<u64> {
            within(page, &|node| node["type"] == "Table" && node["pi"] == 12)
                .into_iter()
                .flat_map(|table| kind(cell(table, 3, col), "Table"))
                .flat_map(|nested| kind(nested, "Cell"))
                .filter(|cell| cell["col"] == 0)
                .map(|cell| cell["row"].as_u64().expect("행"))
                .collect()
        };
        let (first, rest) = (rows(&pages[0]), rows(&pages[1]));
        // 둘째 행은 줄 사이에서 갈려 두 쪽에 걸친다.
        assert_eq!(first, [0, 1], "{col}번째 칸의 앞 조각");
        assert_eq!(rest, [1, 2, 3, 4], "{col}번째 칸의 뒤 조각");
    }
    let table = within(&pages[0], &|node| {
        node["type"] == "Table" && node["pi"] == 12
    })[0];
    let ends = [0, 1].map(|col| bottom(cell(table, 3, col)));
    assert!((ends[0] - ends[1]).abs() < 0.1, "{ends:?}");
}

/// 행마다 폭의 합이 달라도 열은 가장 넓은 칸의 선언 폭 그대로 놓인다.
#[test]
fn columns_keep_their_declared_widths_when_row_sums_differ() {
    let doc = open(UNEQUAL);
    let body = body(&doc, 3);
    let outer = kind(&body, "Table")[0];
    let nested = kind(outer, "Cell")
        .into_iter()
        .flat_map(|cell| kind(cell, "Table"))
        .find(|table| kind(table, "Cell").iter().any(|cell| cell["col"] == 3))
        .expect("안쪽 표");
    let source = doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .filter_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .flat_map(|table| &table.cells)
        .flat_map(|cell| &cell.paragraphs)
        .flat_map(|para| &para.controls)
        .find_map(|control| match control {
            Control::Table(table) if table.cells.iter().any(|cell| cell.col == 3) => Some(table),
            _ => None,
        })
        .expect("원본 안쪽 표");
    for col in 0..3u16 {
        let declared = source
            .cells
            .iter()
            .filter(|cell| cell.col == col && cell.col_span == 1)
            .map(|cell| cell.width)
            .max()
            .expect("원본 칸");
        let from = left(cell(nested, 0, u64::from(col)));
        let to = left(cell(nested, 0, u64::from(col) + 1));
        let width = px(declared as i32);
        assert!((to - from - width).abs() < 0.2, "{col}열 {from} {to}");
    }
}

/// 다음 글줄이 들어갈 수 없는 띠를 남긴 행 조각은 모든 칸이 같은 아래끝을 가진다.
#[test]
fn row_fragment_above_a_thin_band_closes_every_cell_together() {
    let doc = open(THIN_BAND);
    assert_eq!(doc.page_count(), 3, "한/글 2020 Print 전체 쪽수");
    let body = body(&doc, 2);
    let table = within(&body, &|node| node["type"] == "Table" && node["pi"] == 2)[0];
    let ends = [0, 1].map(|col| bottom(cell(table, 4, col)));
    assert!((ends[0] - ends[1]).abs() < 0.1, "{ends:?}");
    assert!((ends[0] - bottom(table)).abs() < 0.3);
    assert!(bottom(table) <= bottom(&body) + 0.1);
}

/// 음수 오프셋 그림은 문단 위끝에서 멈추고, 밀려난 줄 아래로 내려가지 않는다.
#[test]
fn picture_raised_above_its_paragraph_stops_at_the_paragraph_top() {
    let doc = open(RAISED);
    let body = body(&doc, 2);
    let host = kind(&body, "Table")
        .into_iter()
        .flat_map(|table| kind(table, "Cell"))
        .find(|cell| kind(cell, "Image").iter().any(|image| image["pi"].is_u64()))
        .expect("그림 칸");
    let picture = kind(host, "Image")[0];
    assert!(top(picture) >= top(host) - 0.1);
    let line = kind(host, "TextLine")[0];
    assert!(
        top(picture) <= top(line) + 0.1,
        "{} {}",
        top(picture),
        top(line)
    );
}

/// 그림만 든 칸의 행은 그림과 위아래 안 여백을 모두 담는다.
#[test]
fn row_holds_the_whole_picture_of_a_centered_cell() {
    let doc = open(BANDS);
    let body = body(&doc, 8);
    let table = within(&body, &|node| node["type"] == "Table" && node["pi"] == 42)[0];
    let host = cell(table, 0, 2);
    let picture = kind(host, "Image")[0];
    assert!(top(picture) >= top(host) - 0.1);
    assert!(
        bottom(picture) <= bottom(host) + 0.1,
        "{} {}",
        bottom(picture),
        bottom(host)
    );
}

/// 요약 상자 뒤의 주석과 표가 한 쪽에 남고 순서대로 놓인다.
#[test]
fn note_between_stacked_tables_keeps_the_page_whole() {
    let doc = open(CONTENTS);
    assert_eq!(doc.page_count(), 4, "한/글 2020 Print 전체 쪽수");
    let body = body(&doc, 4);
    let tables = kind(&body, "Table");
    assert!(tables.len() >= 5, "{}", tables.len());
    for pair in tables.windows(2) {
        assert!(bottom(pair[0]) <= top(pair[1]) + 0.1);
    }
    assert!(bottom(tables[tables.len() - 1]) <= bottom(&body) + 0.1);
}

/// 쪽의 글 조각.
struct Run {
    text: Vec<char>,
    at: Vec<f64>,
    size: f64,
    ratio: f64,
    spacing: f64,
}

fn runs(doc: &HwpDocument, page: u32) -> Vec<Run> {
    let layout = doc.get_page_text_layout(page - 1).expect("글 배치");
    let layout: Value = serde_json::from_str(&layout).expect("JSON");
    let number = |run: &Value, key: &str| run[key].as_f64().expect("글자 속성");
    layout["runs"]
        .as_array()
        .expect("글 조각")
        .iter()
        .map(|run| Run {
            text: run["text"].as_str().expect("글").chars().collect(),
            at: run["charX"]
                .as_array()
                .expect("글자 자리")
                .iter()
                .filter_map(Value::as_f64)
                .collect(),
            size: number(run, "fontSize"),
            ratio: number(run, "ratio"),
            spacing: number(run, "letterSpacing"),
        })
        .collect()
}

/// `symbol` 의 전진 폭을 글자 크기·장평·자간으로 나눈 em 비율.
fn advances(doc: &HwpDocument, page: u32, symbol: char) -> Vec<f64> {
    let mut found = Vec::new();
    for run in runs(doc, page) {
        for (index, ch) in run.text.iter().enumerate() {
            if *ch == symbol && index + 1 < run.at.len() {
                let advance = run.at[index + 1] - run.at[index] - run.spacing;
                found.push(advance / (run.size * run.ratio));
            }
        }
    }
    found
}

/// HFT 기호 슬롯의 한점 리더와 Times New Roman 에 없는 물결 연산자는 한글 한 글자만큼 나아간다.
#[test]
fn symbols_supplied_by_full_width_programs_advance_one_em() {
    for (name, page, symbol) in [(LEADERS, 5, '\u{2024}'), (BAR, 2, '\u{223C}')] {
        let found = advances(&open(name), page, symbol);
        assert!(!found.is_empty(), "{name}: {symbol}");
        for em in found {
            assert!((em - 1.0).abs() < 0.05, "{name}: {em}");
        }
    }
}

/// 위쪽 정렬 줄의 막대는 줄 위 끝에서 시작하고 글과 나란히 놓인다.
#[test]
fn bar_beside_top_aligned_text_starts_at_the_line_top() {
    let doc = open(BAR);
    let page = body(&doc, 2);
    let bar = kind(&page, "Rect")[0];
    let line = &doc.document().sections[0].paragraphs[1].line_segs[0];
    assert_eq!(line.baseline_distance, 0);
    let next = top(&page) + line_top(&page, 2);
    let line_start = next - px(line.line_height + line.line_spacing);
    assert!(
        (top(bar) - line_start).abs() < 0.5,
        "{} {line_start}",
        top(bar)
    );
    assert!(bottom(bar) <= next + 0.1);
}

/// 구역에 줄 정보 없는 문단이 섞여도 자리차지 표는 앞 글줄 끝에서 바깥 위 여백만큼 아래에 놓인다.
#[test]
fn floating_table_keeps_its_top_margin_in_a_partly_measured_section() {
    let doc = open(FLOAT);
    assert_eq!(doc.page_count(), 4, "한/글 2020 Print 전체 쪽수");
    let page = body(&doc, 4);
    let paras = &doc.document().sections[2].paragraphs;
    let line = &paras[18].line_segs[0];
    let line_end = top(&page) + line_top(&page, 18) + px(line.line_height + line.line_spacing);
    let margin = match &paras[19].controls[0] {
        Control::Table(table) => i32::from(table.outer_margin_top),
        _ => panic!("자리차지 표"),
    };
    assert!(margin > 0);
    let table = within(&page, &|node| node["type"] == "Table" && node["pi"] == 19)[0];
    assert!(
        (top(table) - line_end - px(margin)).abs() < 0.2,
        "{} {line_end}",
        top(table)
    );
}
