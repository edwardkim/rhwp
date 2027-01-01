//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). 표의 바깥 여백, 저장 탭 폭, 걸침 칸 조각을 검사한다
//! (#11225).
//! 주석 갱신: 2026-12-31 14:43 KST (새 파일)
//! 측정: 2026-12-31, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `single-cell-table-over-pages.hwpx`(문서 #78, 전체 4쪽) 전쪽 최저 99.89 / 99.96,
//!   대표 4쪽 99.96 / 99.96 (수정 전 Native 82.08)
//! - `table-outer-left-margin.hwp`(문서 #795, 전체 3쪽) 전쪽 최저 100.00 / 99.82,
//!   대표 2쪽 100.00 / 99.99 (수정 전 Native 97.48)
//! - `inline-table-after-tab.hwp`(문서 #755, 전체 2쪽) 전쪽 최저 99.71 / 99.73,
//!   대표 2쪽 99.71 / 99.73 (수정 전 Native 59.83)
//! - `spanning-cell-opening-fragment.hwp`(문서 #816, 전체 3쪽) 전쪽 최저 99.99 / 100.00,
//!   대표 2쪽 100.00 / 100.00 (수정 전 Native 62.38)
//!
//! 증거: `mydocs/pr/assets/issue_11225/`
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다.
//! 저장 줄과 개체 속성은 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
//! 고정 좌표는 그 PDF의 괘선과 글자 원점에서 읽었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const DIR: &str = "samples/issue11225";

fn open(name: &str, pages: u32) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(DIR)
        .join(name);
    let core = HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("파싱");
    assert_eq!(
        core.page_count(),
        pages,
        "{name}: 한/글 2020 Print 전체 쪽수"
    );
    core
}

fn near(actual: f64, printed: f64, what: &str) {
    assert!(
        (actual - printed).abs() <= 2.0,
        "{what}: {actual} (인쇄본 {printed})"
    );
}

/// 쪽의 글자를 (기준선, 왼쪽, 글자)로 읽어 위에서 아래, 왼쪽에서 오른쪽으로 늘어놓는다.
fn glyphs(core: &HwpDocument, page: u32) -> Vec<(f64, f64, String)> {
    let svg = core.render_page_svg_native(page - 1).expect("SVG");
    let doc = roxmltree::Document::parse(&svg).expect("XML");
    let number = |text: &str| text.parse::<f64>().expect("좌표");
    let mut out: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| {
            let text = node.text()?.trim();
            let (x, y) = match (node.attribute("x"), node.attribute("y")) {
                (Some(x), Some(y)) => (number(x), number(y)),
                _ => {
                    let moved = node.attribute("transform")?.strip_prefix("translate(")?;
                    let (x, y) = moved.split_once(')')?.0.split_once(',')?;
                    (number(x), number(y))
                }
            };
            (!text.is_empty()).then(|| (y, x, text.to_owned()))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    out
}

/// 인쇄본의 기준선에 놓인 글줄.
fn line(glyphs: &[(f64, f64, String)], baseline: f64) -> Vec<(f64, &str)> {
    glyphs
        .iter()
        .filter(|glyph| (glyph.0 - baseline).abs() <= 2.0)
        .map(|glyph| (glyph.1, glyph.2.as_str()))
        .collect()
}

fn walk<'a>(node: &'a Value, kind: &str, out: &mut Vec<&'a Value>) {
    for child in node["children"].as_array().into_iter().flatten() {
        if child["type"] == kind {
            out.push(child);
        }
        walk(child, kind, out);
    }
}

/// 상자의 (왼쪽, 위, 오른쪽, 아래).
fn frame(node: &Value) -> [f64; 4] {
    let value = |key: &str| node["bbox"][key].as_f64().expect("상자");
    let (x, y) = (value("x"), value("y"));
    [x, y, x + value("w"), y + value("h")]
}

/// 문단 `para`의 본문 표와 그 칸 상자.
fn table(core: &HwpDocument, page: u32, para: u64) -> ([f64; 4], Vec<(u64, u64, [f64; 4])>) {
    let tree: Value =
        serde_json::from_str(&core.get_page_render_tree(page - 1).expect("렌더 트리"))
            .expect("JSON");
    let mut tables = Vec::new();
    walk(&tree, "Table", &mut tables);
    let table = tables
        .into_iter()
        .find(|table| table["pi"] == para)
        .expect("본문 표");
    let mut cells = Vec::new();
    walk(table, "Cell", &mut cells);
    let cells = cells
        .into_iter()
        .map(|cell| {
            let index = |key: &str| cell[key].as_u64().expect("칸 자리");
            (index("row"), index("col"), frame(cell))
        })
        .collect();
    (frame(table), cells)
}

#[test]
fn issue_11225_continued_single_cell_table_opens_below_its_outer_margin() {
    let core = open("single-cell-table-over-pages.hwpx", 4);
    let tops: Vec<f64> = [3, 4]
        .into_iter()
        .map(|page| table(&core, page, 7).0[1])
        .collect();
    assert!((tops[0] - tops[1]).abs() < 0.1, "두 조각의 위끝 {tops:?}");
    near(tops[1], 96.2, "4쪽 위 괘선");
    near(table(&core, 4, 7).0[3], 887.7, "4쪽 아래 괘선");
    let text = glyphs(&core, 4);
    assert_eq!(line(&text, 150.7).len(), 17, "4쪽 첫 글줄");
    near(text[0].0, 150.7, "4쪽 첫 글줄 기준선");
}

#[test]
fn issue_11225_paragraph_table_keeps_its_left_outer_margin() {
    let mut core = open("table-outer-left-margin.hwp", 3);
    let left = table(&core, 2, 4).0[0];
    near(left, 191.9, "표 왼쪽 괘선");
    let mut document = core.document().clone();
    let table_of = document.sections[0].paragraphs[4]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("본문 표");
    let margin = f64::from(table_of.outer_margin_left) / 75.0;
    assert!(margin > 1.0, "저장된 바깥 왼쪽 여백 {margin}");
    table_of.outer_margin_left = 0;
    core.set_document(document);
    let flush = table(&core, 2, 4).0[0];
    assert!(
        (left - flush - margin).abs() < 0.1,
        "{left} - {flush} / 여백 {margin}"
    );
}

#[test]
fn issue_11225_inline_table_follows_the_stored_tab_advance() {
    let core = open("inline-table-after-tab.hwp", 2);
    let (frame, _) = table(&core, 2, 2);
    near(frame[0], 137.8, "표 왼쪽 괘선");
    near(frame[2], 678.8, "표 오른쪽 괘선");
}

#[test]
fn issue_11225_opening_fragment_keeps_the_declared_first_row() {
    let core = open("spanning-cell-opening-fragment.hwp", 3);
    let (_, cells) = table(&core, 2, 7);
    let first = cells
        .iter()
        .find(|cell| (cell.0, cell.1) == (0, 0))
        .expect("첫 칸");
    near(first.2[1], 330.0, "첫 행 위 괘선");
    near(first.2[3], 387.9, "첫 행 아래 괘선");
    // 앞 조각의 마지막 글줄은 뒤 줄 간격 없이 본문 바닥에 놓인다.
    let text = glyphs(&core, 2);
    assert_eq!(line(&text, 985.5).len(), 11, "2쪽 마지막 글줄");
}
