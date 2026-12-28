//! 관계형·고정형. 쪽을 여는 그림·표·글상자의 자리(#10999, #11000, #11001, #11002, #11003).
//! 주석 갱신: 2026-12-28 07:37 KST (새 파일)
//! 측정: 2026-12-28, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `picture-line-after-floating-picture.hwp`(전체 4쪽) 최저 100.00 / 100.00 (수정 전 Native 0.61):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 3쪽 100.00 / 100.00, 4쪽 100.00 / 100.00
//! - `table-with-first-fragment-height.hwpx`(전체 3쪽) 최저 99.91 / 99.91 (수정 전 Native 3.50):
//!   1쪽 99.92 / 99.92, 2쪽 100.00 / 100.00, 3쪽 99.91 / 99.91
//! - `table-line-with-negative-spacing.hwp`(전체 1쪽) 최저 99.24 / 98.76 (수정 전 Native 73.46):
//!   1쪽 99.24 / 98.76
//! - `float-box-after-inline-table-line.hwpx`(전체 3쪽) 최저 99.94 / 99.63 (수정 전 Native 38.00):
//!   1쪽 100.00 / 100.00, 2쪽 99.94 / 99.63, 3쪽 100.00 / 99.98
//! - `one-cell-table-with-restarted-lines.hwp`(전체 8쪽) 최저 100.00 / 99.93 (수정 전 Native 12.31):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 3쪽 100.00 / 99.96, 4쪽 100.00 / 99.93, 5쪽 100.00 / 99.98, 6쪽 100.00 / 100.00, 7쪽 100.00 / 100.00, 8쪽 100.00 / 100.00
//!
//! 증거: `mydocs/pr/assets/issue_10999/{native,wasm,base}/`.
//!
//! 견본은 공공 자료(1490000-200900125, 70453, 148717763, 156711523, 1371000-201000056)에서 문제가
//! 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다. 저장 줄과 개체 속성은
//! 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

/// 빈 문단 하나에 자리차지 그림과 글자처럼 취급한 그림이 함께 있다.
const PICTURES: &str = "picture-line-after-floating-picture.hwp";
/// 저장된 개체 높이가 앞 네 행의 합인 여섯 행 표.
const FIRST_FRAGMENT: &str = "table-with-first-fragment-height.hwpx";
/// 줄 간격이 -1200HU 인 표 줄.
const NEGATIVE_SPACING: &str = "table-line-with-negative-spacing.hwp";
/// `표 줄 · 자리차지 글상자 · 새 쪽을 여는 표 줄`이 든 빈 문단.
const BOX_BETWEEN: &str = "float-box-after-inline-table-line.hwpx";
/// 칸 안의 저장 줄이 쪽 중간 자리로 되감기는 한 칸짜리 표.
const RESTARTED: &str = "one-cell-table-with-restarted-lines.hwp";

fn edited(name: &str, change: impl FnOnce(&mut Document)) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10999")
        .join(name);
    let mut doc =
        HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

fn px(hwpunit: i32) -> f64 {
    f64::from(hwpunit) / 75.0
}

fn paragraphs(doc: &HwpDocument) -> &[Paragraph] {
    &doc.document().sections[0].paragraphs
}

fn table_mut(document: &mut Document, para: usize, control: usize) -> &mut Table {
    match &mut document.sections[0].paragraphs[para].controls[control] {
        Control::Table(table) => table,
        _ => panic!("문단 {para} 개체 {control}은 표가 아니다"),
    }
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

/// 이 문단이 소유한 종류별 노드. 표와 글상자 안의 글은 보지 않는다.
fn owned(body: &Value, kind: &str, para: usize) -> Vec<Value> {
    fn collect(node: &Value, kind: &str, para: usize, found: &mut Vec<Value>) {
        if node["type"] == kind && (kind == "Rect" || node["pi"] == para) {
            found.push(node.clone());
        }
        if node["type"] != "Table" && node["type"] != "Rect" {
            children(node).for_each(|child| collect(child, kind, para, found));
        }
    }
    let mut found = Vec::new();
    collect(body, kind, para, &mut found);
    found
}

fn first(body: &Value, kind: &str, para: usize) -> Value {
    let found = owned(body, kind, para);
    found
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("문단 {para}의 {kind}"))
}

/// 떠 있는 그림과 밀려난 그림 줄은 각각 한 쪽에 들고, 뒤 글은 그다음 쪽에서 시작한다.
#[test]
fn picture_line_pushed_past_the_page_opens_the_next_page() {
    let doc = edited(PICTURES, |_| {});
    assert_eq!(doc.page_count(), 4, "한/글 2020 Print 전체 쪽수");
    let pictures = |page| owned(&body(&doc, page), "Image", 1);
    let (floating, inline) = (pictures(2), pictures(3));
    assert_eq!((floating.len(), inline.len()), (1, 1));
    assert_ne!(floating[0]["ci"], inline[0]["ci"], "서로 다른 그림");
    for (page, picture) in [(2, &floating[0]), (3, &inline[0])] {
        let page = body(&doc, page);
        assert!(top(picture) >= top(&page) - 0.1 && bottom(picture) <= bottom(&page) + 0.1);
    }
    let text = body(&doc, 4);
    assert!((top(&first(&text, "TextLine", 2)) - top(&text)).abs() < 0.1);
}

/// 반례: 밀려난 그림 줄이 남은 자리에 들어가면 두 그림은 한 쪽에 있다.
#[test]
fn picture_line_that_fits_below_the_float_stays_on_its_page() {
    let doc = edited(PICTURES, |document| {
        let para = &mut document.sections[0].paragraphs[1];
        for control in &mut para.controls {
            if let Control::Picture(picture) = control {
                if picture.common.treat_as_char {
                    picture.common.height = 2000;
                    picture.shape_attr.current_height = 2000;
                }
            }
        }
        let line = &mut para.line_segs[0];
        (line.line_height, line.text_height, line.baseline_distance) = (2000, 2000, 1700);
    });
    let per_page: Vec<usize> = (1..=doc.page_count())
        .map(|page| owned(&body(&doc, page), "Image", 1).len())
        .collect();
    assert_eq!(per_page.iter().max(), Some(&2), "{per_page:?}");
    assert_eq!(per_page.iter().sum::<usize>(), 2);
}

/// 쪽마다 놓인 표 행. 문서 순서다.
fn rows_by_page(doc: &HwpDocument, para: usize) -> Vec<(u32, u64)> {
    let mut found = Vec::new();
    for page in 1..=doc.page_count() {
        for table in owned(&body(doc, page), "Table", para) {
            for cell in children(&table).filter(|node| node["type"] == "Cell") {
                let row = (page, cell["row"].as_u64().expect("행"));
                if cell["col"] == 0 {
                    found.push(row);
                }
            }
        }
    }
    found
}

/// 저장 높이가 앞 네 행의 합이고 표 전체는 본문을 넘으므로 다섯째 행부터 다음 쪽에 놓인다.
#[test]
fn height_of_the_first_fragment_does_not_stand_for_the_whole_table() {
    let doc = edited(FIRST_FRAGMENT, |_| {});
    assert_eq!(doc.page_count(), 3, "한/글 2020 Print 전체 쪽수");
    let expected = [(1, 0), (1, 1), (1, 2), (1, 3), (2, 4), (2, 5)];
    assert_eq!(rows_by_page(&doc, 2), expected);
    let page = body(&doc, 1);
    assert!(bottom(&first(&page, "Table", 2)) <= bottom(&page) + 0.1);
}

/// 표 줄의 음수 줄 간격만큼 다음 문단이 표 아래끝보다 위에서 시작한다.
#[test]
fn text_after_a_table_line_keeps_its_negative_spacing() {
    let doc = edited(NEGATIVE_SPACING, |_| {});
    assert_eq!(doc.page_count(), 1, "한/글 2020 Print 전체 쪽수");
    let page = body(&doc, 1);
    let host = &paragraphs(&doc)[0];
    let line = host.line_segs.last().expect("표 줄");
    assert!(line.line_spacing < 0);
    let margin = host.controls.iter().find_map(|control| match control {
        Control::Table(table) => Some(i32::from(table.outer_margin_top)),
        _ => None,
    });
    let table = first(&page, "Table", 0);
    let next = top(&first(&page, "TextLine", 1));
    let line_end = top(&table) + px(line.line_height + line.line_spacing - margin.expect("표"));
    assert!((next - line_end).abs() < 0.1, "{next} {line_end}");
    assert!(next < bottom(&table));
}

/// 반례: 줄 간격이 음수가 아니면 다음 문단은 표 아래에서 시작한다.
#[test]
fn text_after_a_table_line_without_negative_spacing_starts_below_it() {
    let doc = edited(NEGATIVE_SPACING, |document| {
        let paras = &mut document.sections[0].paragraphs;
        let spacing =
            std::mem::take(&mut paras[0].line_segs.last_mut().expect("표 줄").line_spacing);
        for line in paras[1..].iter_mut().flat_map(|para| &mut para.line_segs) {
            line.vertical_pos -= spacing;
        }
    });
    let page = body(&doc, 1);
    assert!(top(&first(&page, "TextLine", 1)) >= bottom(&first(&page, "Table", 0)) - 0.1);
}

/// 새 쪽을 연 표 줄도 제 줄 간격을 차지한다.
#[test]
fn table_line_opening_a_page_spends_its_line_spacing() {
    let doc = edited(BOX_BETWEEN, |_| {});
    assert_eq!(doc.page_count(), 3, "한/글 2020 Print 전체 쪽수");
    let page = body(&doc, 3);
    assert_eq!(owned(&page, "Table", 36).len(), 1);
    let line = &paragraphs(&doc)[36].line_segs[1];
    let advance = px(line.line_height + line.line_spacing);
    let next = top(&first(&page, "TextLine", 37));
    assert!((next - top(&page) - advance).abs() < 0.1, "{next}");
}

/// 앞 쪽에 남은 글상자는 앞 표 줄의 끝에서 제 세로 오프셋만큼 아래에 놓인다.
#[test]
fn box_left_on_the_page_starts_below_the_preceding_table_line() {
    let at = |offset: Option<u32>| {
        let doc = edited(BOX_BETWEEN, |document| {
            let para = &mut document.sections[0].paragraphs[36];
            if let (Some(offset), Control::Shape(shape)) = (offset, &mut para.controls[1]) {
                shape.common_mut().vertical_offset = offset;
            }
        });
        let page = body(&doc, 2);
        let table = first(&page, "Table", 36);
        let gap = top(&first(&page, "Rect", 36)) - bottom(&table);
        let line = &paragraphs(&doc)[36].line_segs[0];
        let margin = match &paragraphs(&doc)[36].controls[0] {
            Control::Table(table) => i32::from(table.outer_margin_bottom),
            _ => panic!("앞 표"),
        };
        (gap, px(line.line_spacing + margin))
    };
    for (stored, offset) in [(None, 262), (Some(0), 0)] {
        let (gap, line_end) = at(stored);
        assert!((gap - line_end - px(offset)).abs() < 0.1, "{offset}: {gap}");
    }
}

/// 한 칸짜리 표의 쪽마다 놓인 칸 안 문단 번호.
fn cell_lines(doc: &HwpDocument, page: u32, para: usize) -> Vec<u64> {
    owned(&body(doc, page), "Table", para)
        .iter()
        .flat_map(|table| children(table).filter(|node| node["type"] == "Cell"))
        .flat_map(|cell| children(cell).filter(|node| node["type"] == "TextLine"))
        .filter_map(|line| line["pi"].as_u64())
        .collect()
}

/// 칸 안 저장 줄이 쪽 맨 위가 아닌 자리로 되감기면 그 되감김들은 쪽을 나누지 않는다.
#[test]
fn cell_lines_restarted_inside_a_page_keep_filling_it() {
    let doc = edited(RESTARTED, |_| {});
    assert_eq!(doc.page_count(), 8, "한/글 2020 Print 전체 쪽수");
    let stored: Vec<u64> = match &paragraphs(&doc)[21].controls[0] {
        Control::Table(table) => table.cells[0].paragraphs.iter().enumerate(),
        _ => panic!("한 칸짜리 표"),
    }
    .flat_map(|(index, para)| std::iter::repeat_n(index as u64, para.line_segs.len()))
    .collect();
    let (third, fourth) = (cell_lines(&doc, 3, 21), cell_lines(&doc, 4, 21));
    assert_eq!((third[0], fourth[0]), (1, 18), "한/글 3쪽과 4쪽의 첫 문단");
    assert_eq!(fourth.last(), Some(&21), "두 되감김 모두 4쪽 안이다");
    let mut painted = cell_lines(&doc, 2, 21);
    painted.extend(third.into_iter().chain(fourth));
    assert_eq!(painted, stored, "저장 줄마다 한 번씩, 문서 순서로");
}

/// 반례: 저장 줄이 쪽 맨 위로 되감기면 그 줄이 다음 쪽을 연다.
#[test]
fn cell_line_restarted_at_the_page_top_opens_a_page() {
    let doc = edited(RESTARTED, |document| {
        for para in &mut table_mut(document, 21, 0).cells[0].paragraphs[19..21] {
            for line in &mut para.line_segs {
                line.vertical_pos -= 54400;
            }
        }
    });
    assert_eq!(cell_lines(&doc, 3, 21).last(), Some(&18));
    assert_eq!(cell_lines(&doc, 4, 21).first(), Some(&19));
}

/// 저장 때 새 쪽을 연 표가 쪽 중간에 놓여도 바깥 위 여백을 차지한다.
#[test]
fn table_that_opened_a_stored_page_keeps_its_top_margin_inside_a_page() {
    let doc = edited(RESTARTED, |_| {});
    let page = body(&doc, 7);
    let line = &paragraphs(&doc)[37].line_segs[0];
    let line_end = top(&first(&page, "TextLine", 37)) + px(line.line_height + line.line_spacing);
    let margin = match &paragraphs(&doc)[38].controls[0] {
        Control::Table(table) => i32::from(table.outer_margin_top),
        _ => panic!("표"),
    };
    assert!(margin > 0);
    assert!((top(&first(&page, "Table", 38)) - line_end - px(margin)).abs() < 0.1);
}
