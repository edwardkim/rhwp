//! 관계형·고정형(전체 쪽수). 이어진 표 뒤의 줄, 자리차지 표에 밀린 저장 줄, 칸 안의 떠 있는 표 자리(#11076~#11081).
//! 주석 갱신: 2026-12-30 11:42 KST (새 파일)
//! 측정: 2026-12-30, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `host-line-after-table-tail.hwp`(#11076, 전체 10쪽) 전쪽 최저 99.10 / 99.00,
//!   대표 3쪽 100.00 / 99.91 (수정 전 Native 70.30)
//! - `host-line-after-column-split-table.hwp`(#11076, 전체 24쪽) 전쪽 최저 99.81 / 99.77,
//!   대표 24쪽 99.85 / 99.77 (수정 전 Native 81.49)
//! - `body-below-stacked-floats.hwp`(#11079, 전체 6쪽) 전쪽 최저 99.96 / 99.58,
//!   대표 1쪽 100.00 / 99.93 (수정 전 Native 50.65)
//! - `title-table-under-raised-float.hwp`(#11079, 전체 2쪽) 전쪽 최저 99.28 / 99.94,
//!   대표 1쪽 99.28 / 99.94 (수정 전 Native 52.36)
//! - `body-table-below-title-table.hwp`(#11079, 전체 5쪽) 전쪽 최저 98.56 / 98.56,
//!   대표 5쪽 99.06 / 98.80 (수정 전 Native 42.15)
//! - `cell-tables-on-zero-width-lines.hwp`(#11080, 전체 6쪽) 전쪽 최저 99.73 / 99.59,
//!   대표 6쪽 100.00 / 100.00 (수정 전 Native 39.83)
//! - `cell-table-above-stored-line.hwp`(#11080, 전체 4쪽) 전쪽 최저 99.95 / 99.63,
//!   대표 4쪽 100.00 / 99.63 (수정 전 Native 74.78)
//! - `square-table-in-row-height.hwp`(#11080, 전체 20쪽) 전쪽 최저 98.82 / 98.77,
//!   대표 19쪽 100.00 / 100.00 (수정 전 Native 28.32)
//! - `bullet-shape-opening-page.hwp`(#11081, 전체 6쪽) 전쪽 최저 98.51 / 98.46,
//!   대표 2쪽 99.91 / 99.89 (수정 전 Native 29.14)
//! - `blank-lines-after-table-tail.hwp`(#11081, 전체 4쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 3쪽 100.00 / 100.00 (수정 전 Native 54.37)
//! - `square-table-on-second-line.hwp`(#11081, 전체 6쪽) 전쪽 최저 99.69 / 99.69,
//!   대표 3쪽 99.98 / 99.98 (수정 전 Native 60.53)
//!
//! 증거: `mydocs/pr/assets/issue_11055/{native,wasm,base}/`.
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다.
//! 저장 줄과 개체 속성은 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

fn open(name: &str, pages: u32) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11076")
        .join(name);
    let doc = HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    assert_eq!(
        doc.page_count(),
        pages,
        "{name}: 한/글 2020 Print 전체 쪽수"
    );
    doc
}

fn px(hwpunit: i32) -> f64 {
    f64::from(hwpunit) / 75.0
}

/// 본문 문단의 저장 줄 위치.
fn stored(doc: &HwpDocument, para: usize, line: usize) -> f64 {
    px(doc.document().sections[0].paragraphs[para].line_segs[line].vertical_pos)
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

fn page(doc: &HwpDocument, page: u32) -> Value {
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    serde_json::from_str(&tree).expect("JSON")
}

/// `kind` 자손. 표 안으로는 들어가지 않는다.
fn within<'a>(node: &'a Value, kind: &str) -> Vec<&'a Value> {
    children(node)
        .flat_map(|child| {
            if child["type"] == kind {
                vec![child]
            } else if child["type"] == "Table" {
                Vec::new()
            } else {
                within(child, kind)
            }
        })
        .collect()
}

/// 본문 문단 `para`의 첫 글줄.
fn line(tree: &Value, para: usize) -> &Value {
    within(tree, "TextLine")
        .into_iter()
        .find(|line| line["pi"] == para)
        .unwrap_or_else(|| panic!("문단 {para}의 글줄"))
}

/// 본문 문단 `para`의 `control`번 표.
fn table(tree: &Value, para: usize, control: usize) -> &Value {
    within(tree, "Table")
        .into_iter()
        .find(|table| table["pi"] == para && table["ci"] == control)
        .unwrap_or_else(|| panic!("문단 {para}의 표 {control}"))
}

/// 안쪽 표를 가진 칸.
fn hosting_cells(table: &Value) -> Vec<&Value> {
    children(table)
        .filter(|cell| cell["type"] == "Cell" && !within(cell, "Table").is_empty())
        .collect()
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "{what}: {actual:.1} != {expected:.1}"
    );
}

/// #11076. 이어진 표의 끝 조각 뒤 문단은 빈 호스트 줄이 끝난 자리에서 시작한다.
#[test]
fn body_starts_after_blank_host_line_of_table_tail() {
    for (name, pages, number, host) in [
        ("host-line-after-table-tail.hwp", 10, 3, 25),
        ("host-line-after-column-split-table.hwp", 24, 24, 283),
    ] {
        let doc = open(name, pages);
        let tree = page(&doc, number);
        let tail = bottom(table(&tree, host, 0));
        let seg = &doc.document().sections[0].paragraphs[host].line_segs[0];
        let next = top(line(&tree, host + 1));
        assert!(
            next >= tail + px(seg.line_height),
            "{name}: 표 끝 {tail:.1} 뒤에 빈 줄이 없이 {next:.1}에서 시작"
        );
        close(
            top(line(&tree, host + 2)) - next,
            stored(&doc, host + 2, 0) - stored(&doc, host + 1, 0),
            name,
        );
    }
}

/// #11079. 자리차지 표들 아래의 공백 줄은 줄 높이도 차지한다.
#[test]
fn blank_line_below_stacked_floats_keeps_its_height() {
    let doc = open("body-below-stacked-floats.hwp", 6);
    let tree = page(&doc, 1);
    let host = top(line(&tree, 0));
    assert!(host >= bottom(table(&tree, 0, 5)), "표들 아래의 호스트 줄");
    for para in [1, 2, 4, 5] {
        close(
            top(line(&tree, para)) - host,
            stored(&doc, para, 0) - stored(&doc, 0, 0),
            "호스트 줄 뒤의 문단",
        );
    }
    let table = table(&tree, 3, 0);
    assert!(
        top(table) >= bottom(line(&tree, 2)) && bottom(table) <= top(line(&tree, 4)),
        "표는 앞뒤 문단 사이에 놓인다"
    );
}

/// #11079. 자리차지 표 바로 아래의 제목 표에는 문단 앞 간격을 더하지 않고, 줄간격은 남긴다.
#[test]
fn title_table_starts_right_below_raised_float() {
    let doc = open("title-table-under-raised-float.hwp", 2);
    let tree = page(&doc, 1);
    let float = bottom(table(&tree, 0, 3));
    let title = table(&tree, 0, 4);
    assert!(
        (0.0..=8.0).contains(&(top(title) - float)),
        "떠 있는 표 끝 {float:.1}, 제목 표 {:.1}",
        top(title)
    );
    let seg = &doc.document().sections[0].paragraphs[0].line_segs[0];
    let gap = stored(&doc, 1, 0) - stored(&doc, 0, 0) - px(seg.line_height);
    assert!(
        gap > px(seg.line_spacing) && top(line(&tree, 1)) - bottom(title) >= gap - 1.0,
        "제목 표 뒤에 줄간격과 다음 문단 앞 간격이 남는다"
    );
}

/// #11079. 음수 오프셋의 본문 표는 앞줄의 제목 표 아래에서 시작한다.
#[test]
fn body_table_starts_below_title_table() {
    let doc = open("body-table-below-title-table.hwp", 5);
    let tree = page(&doc, 5);
    assert!(
        top(table(&tree, 37, 1)) >= bottom(table(&tree, 37, 0)),
        "제목 표와 겹치지 않는다"
    );
}

/// #11080. 폭 0 앵커 줄의 표들은 칸 안에 차례로 놓인다.
#[test]
fn tables_on_zero_width_lines_stay_inside_cell() {
    let doc = open("cell-tables-on-zero-width-lines.hwp", 6);
    let tree = page(&doc, 6);
    let cells = hosting_cells(table(&tree, 5, 0));
    let tables = within(cells[0], "Table");
    assert_eq!(tables.len(), 3, "칸 안의 표");
    for pair in tables.windows(2) {
        assert!(bottom(pair[0]) <= top(pair[1]), "표끼리 겹치지 않는다");
    }
    assert!(
        bottom(tables[2]) <= bottom(cells[0]),
        "마지막 표가 칸 안에서 끝난다"
    );
}

/// #11080. 저장 줄 위의 안쪽 표는 앞 문단 아래에 놓인다.
#[test]
fn cell_table_does_not_cover_text_above() {
    let doc = open("cell-table-above-stored-line.hwp", 4);
    let tree = page(&doc, 4);
    let cells = hosting_cells(table(&tree, 15, 0));
    assert_eq!(cells.len(), 2, "안쪽 표를 가진 두 칸");
    for cell in cells {
        let child = within(cell, "Table")[0];
        let above = within(cell, "TextLine")
            .into_iter()
            .filter(|line| line["pi"].as_u64() < child["pi"].as_u64())
            .map(bottom)
            .fold(0.0, f64::max);
        assert!(
            above > 0.0 && top(child) >= above,
            "앞 문단과 겹치지 않는다"
        );
    }
}

/// #11080. 어울림 안쪽 표를 가진 행이 그 표의 높이를 갖는다.
#[test]
fn row_holds_square_table_height() {
    let doc = open("square-table-in-row-height.hwp", 20);
    let tree = page(&doc, 19);
    let cells = hosting_cells(table(&tree, 123, 0));
    let child = within(cells[0], "Table")[0];
    let Control::Table(outer) = &doc.document().sections[2].paragraphs[123].controls[0] else {
        panic!("바깥 표");
    };
    let declared = outer
        .cells
        .iter()
        .filter(|cell| cell.row == 2)
        .flat_map(|cell| &cell.paragraphs)
        .flat_map(|para| &para.controls)
        .find_map(|control| match control {
            Control::Table(table) => Some(px(table.common.height as i32)),
            _ => None,
        })
        .expect("어울림 안쪽 표");
    assert!(
        bottom(child) - top(child) >= declared - 1.0,
        "안쪽 표 높이 {:.1}, 선언 {declared:.1}",
        bottom(child) - top(child)
    );
    assert!(bottom(child) <= bottom(cells[0]), "칸 안에서 끝난다");
}

/// #11081. 글머리 도형이 든 여러 줄 문단이 쪽을 열어도 뒤 문단은 저장 간격을 지킨다.
#[test]
fn body_keeps_stored_gaps_after_bullet_shape_opens_page() {
    let doc = open("bullet-shape-opening-page.hwp", 6);
    let tree = page(&doc, 2);
    for para in 5..13 {
        close(
            top(line(&tree, para)) - top(line(&tree, 4)),
            stored(&doc, para, 0) - stored(&doc, 4, 0),
            "쪽 첫 문단부터의 거리",
        );
    }
}

/// #11081. 이어진 표가 끝난 뒤의 빈 줄 열 개가 같은 쪽에 남는다.
#[test]
fn blank_lines_stay_after_table_tail() {
    let doc = open("blank-lines-after-table-tail.hwp", 4);
    let tree = page(&doc, 2);
    assert!(
        top(line(&tree, 4)) >= bottom(table(&tree, 3, 0)),
        "빈 줄은 표 뒤에 온다"
    );
    for para in 5..14 {
        close(
            top(line(&tree, para)) - top(line(&tree, para - 1)),
            stored(&doc, para, 0) - stored(&doc, para - 1, 0),
            "빈 줄 사이의 거리",
        );
    }
}

/// #11081. 둘째 줄에 딸린 어울림 표는 그 줄에서 오프셋을 잰다.
#[test]
fn square_table_is_placed_from_its_anchor_line() {
    let doc = open("square-table-on-second-line.hwp", 6);
    let tree = page(&doc, 3);
    let text = within(&tree, "TextLine")
        .into_iter()
        .filter(|line| line["pi"] == 7)
        .map(bottom)
        .fold(0.0, f64::max);
    assert!(
        text > 0.0 && top(table(&tree, 7, 0)) >= text,
        "표가 두 줄의 글을 덮지 않는다"
    );
}
