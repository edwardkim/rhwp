//! 관계형·고정형. 표 칸의 글줄에 놓인 표와 쪽 중간에서 어긋난 저장 줄(#10984, #10985, #10986).
//! 주석 갱신: 2026-12-28 07:37 KST (새 파일)
//! 측정: 2026-12-27, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `text-line-with-inline-table.hwpx`(전체 3쪽) 최저 100.00 / 100.00 (수정 전 Native 34.87):
//!   1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 3쪽 100.00 / 100.00
//! - `inline-table-line-ending-with-break.hwpx`(전체 2쪽) 최저 99.70 / 99.45 (수정 전 Native 21.20):
//!   1쪽 99.99 / 99.94, 2쪽 99.70 / 99.45
//! - `stored-ladder-restart-inside-page.hwp`(전체 8쪽) 최저 99.18 / 99.14 (수정 전 Native 25.86):
//!   1쪽 99.45 / 99.44, 2쪽 99.94 / 99.88, 3쪽 99.81 / 99.35, 4쪽 99.88 / 99.84, 5쪽 99.66 / 99.30, 6쪽 99.25 / 99.21, 7쪽 99.18 / 99.14, 8쪽 99.35 / 99.19
//!
//! 증거: `mydocs/pr/assets/issue_10984/{native,wasm,base}/`.
//!
//! 견본은 공공 자료(156573118, 78316, 1480000-201200180)의 글을 중립 문자로 바꾼 것이다. 첫째는
//! 문제가 난 쪽만 남겼다. 저장 줄과 개체 속성은 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로
//! Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

/// 칸의 첫 줄마다 작은 표와 글자가 함께 놓인 표. 여러 쪽에 걸친다.
const TEXT_LINE: &str = "text-line-with-inline-table.hwpx";
/// 작은 표와 글자가 함께 놓인 줄이 강제 줄바꿈으로 끝나는 칸.
const LINE_BREAK: &str = "inline-table-line-ending-with-break.hwpx";
/// 7쪽에서 저장 줄 위치가 65060 다음 25680 으로 되감기는 문서.
const LADDER: &str = "stored-ladder-restart-inside-page.hwp";
/// 75쪽 끝에서 감춘 빈 줄이 55490 에 멈췄다가 54662 로 되감기는 문서.
const HIDDEN_BLANKS: &str =
    "../task2070/1130000-201900011_D0150004-1-002_2017년기준 시장구조조사.hwp";

fn edited(name: &str, change: impl FnOnce(&mut Document)) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10984")
        .join(name);
    let mut doc =
        HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

fn page_tree(doc: &HwpDocument, page: u32) -> Value {
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    serde_json::from_str(&tree).expect("JSON")
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node["children"].as_array().into_iter().flatten()
}

fn top(node: &Value) -> f64 {
    node["bbox"]["y"].as_f64().expect("위끝")
}

/// 이 문단이 소유한 바깥 표 노드. 쪽마다 한 조각이다.
fn outer_table(node: &Value, para: usize) -> Option<Value> {
    if node["type"] == "Table" {
        return (node["pi"] == para).then(|| node.clone());
    }
    children(node).find_map(|child| outer_table(child, para))
}

/// 작은 표가 든 가장 큰 표와 그 문단 번호.
fn host(document: &Document) -> (usize, &Table) {
    let paragraphs = document.sections[0].paragraphs.iter().enumerate();
    paragraphs
        .flat_map(|(index, para)| para.controls.iter().map(move |control| (index, control)))
        .filter_map(|(index, control)| match control {
            Control::Table(table) => Some((index, &**table)),
            _ => None,
        })
        .max_by_key(|(_, table)| table.cells.len())
        .expect("바깥 표")
}

/// 칸마다 저장 줄 수만큼의 글줄과 원본에 든 만큼의 표가 한 쪽에 한 번씩 그려진다.
fn assert_every_cell_paints_its_stored_lines_once(doc: &HwpDocument) {
    let document = doc.document();
    let (para, table) = host(document);
    let mut painted = vec![0; table.cells.len()];
    for page in 1..=doc.page_count() {
        let Some(fragment) = outer_table(&page_tree(doc, page), para) else {
            continue;
        };
        for node in children(&fragment).filter(|node| node["type"] == "Cell") {
            let index = table
                .cells
                .iter()
                .position(|cell| node["row"] == cell.row && node["col"] == cell.col)
                .expect("원본 칸");
            let cell = &table.cells[index];
            let count = |kind: &str| children(node).filter(|child| child["type"] == kind).count();
            let lines: usize = cell.paragraphs.iter().map(|p| p.line_segs.len()).sum();
            let tables: usize = cell.paragraphs.iter().map(|p| p.controls.len()).sum();
            let at = (page, cell.row, cell.col);
            assert_eq!(count("TextLine"), lines, "글줄 수 {at:?}");
            assert_eq!(count("Table"), tables, "작은 표 수 {at:?}");
            painted[index] += 1;
        }
    }
    assert!(painted.iter().all(|&times| times == 1), "{painted:?}");
}

/// 저장 줄이 표의 바깥 상자를 품으므로 칸은 저장 줄 높이로 놓이고, 어느 행도 나뉘지 않는다.
#[test]
fn text_line_holding_an_inline_table_counts_the_table_once() {
    let doc = edited(TEXT_LINE, |_| {});
    assert_eq!(doc.page_count(), 3, "한/글 2020 Print 전체 쪽수");
    assert_every_cell_paints_its_stored_lines_once(&doc);
}

/// 줄 끝의 강제 줄바꿈은 그 저장 줄에 들어 있다. 뒤에 빈 줄을 만들지 않는다.
#[test]
fn break_ending_an_inline_table_line_adds_no_line() {
    let doc = edited(LINE_BREAK, |_| {});
    assert_eq!(doc.page_count(), 2, "한/글 2020 Print 전체 쪽수");
    assert_every_cell_paints_its_stored_lines_once(&doc);
}

/// 쪽마다 이 문단들이 소유한 글줄의 (문단, 위끝). 문서 순서다.
fn body_lines(doc: &HwpDocument, page: u32) -> Vec<(u64, f64)> {
    fn collect(node: &Value, found: &mut Vec<(u64, f64)>) {
        if node["type"] == "Table" {
            return;
        }
        if node["type"] == "TextLine" {
            if let Some(para) = node["pi"].as_u64() {
                found.push((para, top(node)));
            }
        }
        for child in children(node) {
            collect(child, found);
        }
    }
    let mut found = Vec::new();
    for node in children(&page_tree(doc, page)).filter(|node| node["type"] == "Body") {
        collect(node, &mut found);
    }
    found
}

/// 쪽 안에서 어긋난 저장 줄이 100HU 로 되감겨도, 흐름에 자리가 남으면 같은 쪽을 채운다.
#[test]
fn ladder_restarted_inside_a_page_does_not_own_the_next_break() {
    let doc = edited(LADDER, |_| {});
    assert_eq!(doc.page_count(), 8, "한/글 2020 Print 전체 쪽수");
    let (seventh, eighth) = (body_lines(&doc, 7), body_lines(&doc, 8));
    let ends = |lines: &[(u64, f64)]| (lines[0].0, lines[lines.len() - 1].0);
    assert_eq!(ends(&seventh), (103, 114), "한/글 7쪽");
    assert_eq!(ends(&eighth), (115, 130), "한/글 8쪽");
    for lines in [&seventh, &eighth] {
        assert!(lines.windows(2).all(|pair| pair[0].1 < pair[1].1));
    }
}

/// 같은 모양의 `빈 문단 → 제목` 간격은 어긋난 저장 줄 뒤에서도 같다.
#[test]
fn blank_line_after_the_restart_spends_its_spacing_once() {
    let doc = edited(LADDER, |_| {});
    let gap = |page, blank| {
        let lines = body_lines(&doc, page);
        let at = |para| lines.iter().find(|line| line.0 == para).expect("글줄").1;
        at(blank + 1) - at(blank)
    };
    assert!((gap(6, 98) - gap(7, 105)).abs() < 0.2);
}

/// 반례: 실제 흐름이 저장 줄이 가리키는 끝에 이르렀으면 뒤의 되감김은 새 쪽을 연다.
#[test]
fn ladder_reaching_its_stored_end_keeps_the_next_break() {
    let doc = edited(LADDER, |document| {
        for para in &mut document.sections[0].paragraphs[104..112] {
            for line in &mut para.line_segs {
                line.vertical_pos -= 25680;
            }
        }
    });
    assert_eq!(body_lines(&doc, 7).last().expect("7쪽 글줄").0, 111);
    assert_eq!(body_lines(&doc, 8)[0].0, 112);
}

/// 반례: 쪽 끝에 감춘 빈 줄 때문에 조금 되감긴 저장 줄은 어긋난 사다리가 아니다. 쪽의 앞부분이 이
/// 쪽에 있으므로 뒤의 되감김은 새 쪽을 연다.
#[test]
fn hidden_blank_lines_at_the_page_end_keep_the_next_break() {
    let doc = edited(HIDDEN_BLANKS, |document| {
        let lines = |index: usize| document.sections[0].paragraphs[index].line_segs[0].vertical_pos;
        assert_eq!([743, 744, 745].map(lines), [55490, 54662, 0]);
    });
    assert_eq!(body_lines(&doc, 75).last().expect("75쪽 글줄").0, 744);
    assert_eq!(body_lines(&doc, 76)[0].0, 745);
}
