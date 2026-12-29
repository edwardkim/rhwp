//! 관계형·고정형(전체 쪽수). 칸의 저장 사다리와 쌓인 그림, 빈 줄이 품은 개체의 자리(#11099~#11104).
//! 주석 갱신: 2026-12-30 04:23 KST (새 파일)
//! 측정: 2026-12-30, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `cell-ladder-gap.hwpx`(#11099, 전체 4쪽) 전쪽 최저 99.88 / 99.33,
//!   대표 3쪽 99.88 / 99.33 (수정 전 Native 46.11)
//! - `nested-table-in-long-cell.hwpx`(#11099, 전체 3쪽) 전쪽 최저 99.95 / 99.99,
//!   대표 2쪽 99.95 / 99.99 (수정 전 Native 37.11)
//! - `centered-cell-with-blank-tail.hwpx`(#11099, 전체 3쪽) 전쪽 최저 100.00 / 99.99,
//!   대표 2쪽 100.00 / 99.99 (수정 전 Native 33.97)
//! - `picture-below-carried-blank.hwpx`(#11099, 전체 4쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 4쪽 100.00 / 100.00 (수정 전 Native 16.72)
//! - `cell-line-between-neighbours.hwpx`(#11100, 전체 3쪽) 전쪽 최저 98.45 / 99.95,
//!   대표 3쪽 98.45 / 99.95 (수정 전 Native 34.34)
//! - `pictures-stacked-in-cell.hwpx`(#11101, 전체 2쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 2쪽 100.00 / 100.00 (수정 전 Native 46.63)
//! - `picture-stack-above-text.hwpx`(#11101, 전체 2쪽) 전쪽 최저 99.50 / 99.49,
//!   대표 2쪽 99.50 / 99.49 (수정 전 Native 70.73)
//! - `pictures-stacked-over-pages.hwp`(#11101, 전체 3쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 3쪽 100.00 / 100.00 (수정 전 Native 52.40)
//! - `line-below-picture-in-centered-cell.hwp`(#11101, 전체 2쪽) 전쪽 최저 99.76 / 99.76,
//!   대표 2쪽 99.76 / 99.76 (수정 전 Native 94.94)
//! - `picture-above-caption-in-page-cell.hwpx`(#11101, 전체 2쪽) 전쪽 최저 99.88 / 99.92,
//!   대표 1쪽 99.95 / 99.98 (수정 전 Native 32.80)
//! - `footer-shape-above-line.hwpx`(#11102, 전체 2쪽) 전쪽 최저 99.88 / 100.00,
//!   대표 2쪽 99.88 / 100.00 (수정 전 Native 99.88)
//! - `raised-group-in-body.hwp`(#11102, 전체 2쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 2쪽 100.00 / 100.00 (수정 전 Native 44.18)
//! - `blank-line-below-float.hwpx`(#11103, 전체 4쪽) 전쪽 최저 100.00 / 99.72,
//!   대표 3쪽 100.00 / 99.72 (수정 전 Native 58.38)
//! - `blank-line-and-inline-table.hwp`(#11103, 전체 2쪽) 전쪽 최저 100.00 / 99.99,
//!   대표 2쪽 100.00 / 99.99 (수정 전 Native 82.88)
//! - `overlay-on-blank-line.hwpx`(#11103, 전체 2쪽) 전쪽 최저 98.00 / 98.89,
//!   대표 2쪽 98.00 / 98.89 (수정 전 Native 43.81)
//! - `square-object-beside-line.hwp`(#11103, 전체 1쪽) 전쪽 최저 99.23 / 99.22,
//!   대표 1쪽 99.23 / 99.22 (수정 전 Native 39.59)
//! - `row-cut-at-page-frame.hwpx`(#11104, 전체 6쪽) 전쪽 최저 99.18 / 99.21,
//!   대표 5쪽 100.00 / 100.00 (수정 전 Native 66.20)
//!
//! 증거: `mydocs/pr/assets/issue_11055/{native,wasm,base}/`.
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다.
//! 저장 줄과 개체 속성은 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::Cell;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

fn open(name: &str, pages: u32) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11099")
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

/// 본문 문단 `para`의 표에서 `(row, col)` 칸.
fn cell(tree: &Value, para: usize, row: usize, col: usize) -> &Value {
    let table = within(tree, "Table")
        .into_iter()
        .find(|table| table["pi"] == para && table["ci"] == 0)
        .unwrap_or_else(|| panic!("문단 {para}의 표"));
    children(table)
        .find(|cell| cell["row"] == row && cell["col"] == col)
        .unwrap_or_else(|| panic!("문단 {para}의 칸 {row},{col}"))
}

/// 본문 문단 `para`의 첫 글줄.
fn line(tree: &Value, para: usize) -> &Value {
    within(tree, "TextLine")
        .into_iter()
        .find(|line| line["pi"] == para)
        .unwrap_or_else(|| panic!("문단 {para}의 글줄"))
}

/// 본문 문단 `para`의 저장 첫 줄 위치.
fn stored(doc: &HwpDocument, para: usize) -> f64 {
    px(doc.document().sections[0].paragraphs[para].line_segs[0].vertical_pos)
}

fn source_cell(doc: &HwpDocument, para: usize, row: u16, col: u16) -> &Cell {
    doc.document().sections[0].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .and_then(|table| {
            table
                .cells
                .iter()
                .find(|cell| cell.row == row && cell.col == col)
        })
        .unwrap_or_else(|| panic!("문단 {para}의 원본 칸 {row},{col}"))
}

/// 칸 바로 아래 글줄을 (문단 번호, 위끝)으로 모은다.
fn cell_lines(cell: &Value) -> Vec<(usize, f64)> {
    children(cell)
        .filter(|node| node["type"] == "TextLine")
        .map(|line| {
            (
                line["pi"].as_u64().expect("칸 문단 번호") as usize,
                top(line),
            )
        })
        .collect()
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "{what}: {actual:.1} != {expected:.1}"
    );
}

/// 이 쪽에 모든 줄이 놓인 칸 문단 `paras`가 빠짐없이 한 번씩, 저장된 간격대로 이어지는가.
fn assert_ladder(source: &Cell, cell: &Value, paras: std::ops::Range<usize>, name: &str) {
    let lines = cell_lines(cell);
    let mut origin = None;
    for para in paras {
        let segs = &source.paragraphs[para].line_segs;
        let tops: Vec<f64> = lines
            .iter()
            .filter(|(owner, _)| *owner == para)
            .map(|(_, top)| *top)
            .collect();
        // 표만 품은 문단과 접힌 빈 문단에는 그려진 줄이 없다.
        if tops.is_empty() && source.paragraphs[para].text.trim().is_empty() {
            continue;
        }
        assert_eq!(tops.len(), segs.len(), "{name}: 칸 문단 {para}의 줄 수");
        for (top, seg) in tops.iter().zip(segs) {
            let start = top - px(seg.vertical_pos);
            close(
                start,
                *origin.get_or_insert(start),
                &format!("{name}: 칸 문단 {para}의 저장 간격"),
            );
        }
    }
}

/// #11099. 문단 사이의 빈 줄과 간격이 저장 사다리에 있으면 이어진 칸도 그 간격으로 놓인다.
#[test]
fn long_cells_follow_their_stored_ladder() {
    for (name, pages, frames) in [
        (
            "cell-ladder-gap.hwpx",
            4,
            &[(2, 8, 0..18), (3, 8, 22..51), (4, 8, 53..70)][..],
        ),
        ("nested-table-in-long-cell.hwpx", 3, &[(2, 1, 2..17)][..]),
        (
            "centered-cell-with-blank-tail.hwpx",
            3,
            &[(2, 1, 0..22), (3, 1, 23..44)][..],
        ),
        (
            "picture-below-carried-blank.hwpx",
            4,
            &[(2, 1, 2..8), (3, 1, 8..15), (4, 1, 17..23)][..],
        ),
    ] {
        let doc = open(name, pages);
        for (number, para, paras) in frames {
            let tree = page(&doc, *number);
            assert_ladder(
                source_cell(&doc, *para, 0, 0),
                cell(&tree, *para, 0, 0),
                paras.clone(),
                &format!("{name} {number}쪽"),
            );
        }
    }
}

/// #11100. 앞뒤 저장 줄이 한 줄만 남긴 문단은 한 줄이고, 뒤 문단은 저장 자리를 지킨다.
#[test]
fn paragraph_between_stored_neighbours_keeps_one_line() {
    let doc = open("cell-line-between-neighbours.hwpx", 3);
    let tree = page(&doc, 2);
    let (source, rendered) = (source_cell(&doc, 7, 0, 0), cell(&tree, 7, 0, 0));
    let lines = cell_lines(rendered)
        .iter()
        .filter(|(para, _)| *para == 3)
        .count();
    assert_eq!(lines, 1, "저장 줄이 한 줄만 남긴 칸 문단 3");
    assert_ladder(source, rendered, 4..16, "그 뒤 문단");
    let tree = page(&doc, 3);
    assert_ladder(source, cell(&tree, 7, 0, 0), 16..37, "이어진 칸");
}

/// `found`에 그림을 `count`개 넘게 바로 아래에 둔 노드를 모은다.
fn picture_stacks<'a>(node: &'a Value, count: usize, found: &mut Vec<&'a Value>) {
    if children(node)
        .filter(|child| child["type"] == "Image")
        .count()
        >= count
    {
        found.push(node);
    }
    children(node).for_each(|child| picture_stacks(child, count, found));
}

fn images(node: &Value) -> Vec<&Value> {
    children(node)
        .filter(|child| child["type"] == "Image")
        .collect()
}

/// #11101. 칸 문단에 쌓인 그림은 앞 그림의 바닥에서 시작하고 칸 안에서 끝난다.
#[test]
fn pictures_stack_in_stored_order_inside_their_cell() {
    let doc = open("pictures-stacked-in-cell.hwpx", 2);
    let tree = page(&doc, 2);
    let host = cell(&tree, 1, 0, 0);
    let stack = images(host);
    assert_eq!(stack.len(), 2, "쌓인 그림 수");
    close(top(stack[1]), bottom(stack[0]), "둘째 그림의 시작");
    assert!(
        bottom(stack[1]) <= bottom(host) + 0.5,
        "칸이 두 그림을 담는다"
    );

    let doc = open("picture-stack-above-text.hwpx", 2);
    let tree = page(&doc, 2);
    let mut hosts = Vec::new();
    picture_stacks(&tree, 3, &mut hosts);
    assert_eq!(hosts.len(), 1, "그림 셋을 쌓은 칸");
    let stack = images(hosts[0]);
    for pair in stack.windows(2) {
        close(top(pair[1]), bottom(pair[0]), "다음 그림의 시작");
    }
    assert!(
        bottom(stack[2]) <= bottom(hosts[0]) + 0.5,
        "칸이 쌓인 그림을 담는다"
    );

    let doc = open("pictures-stacked-over-pages.hwp", 3);
    for (number, para) in [(2, 5), (3, 10)] {
        let tree = page(&doc, number);
        let host = cell(&tree, para, 0, 0);
        let picture = images(host)[0];
        assert!(
            top(picture) >= top(host) - 0.5 && bottom(picture) <= bottom(host) + 0.5,
            "{number}쪽 문단 {para}: 칸이 그림을 담는다"
        );
    }
}

/// #11101. 자기 그림 아래로 밀린 줄은 그림 바닥에 있고, 올라간 형제 그림은 문단 위끝에서 멈춘다.
#[test]
fn line_pushed_by_its_own_picture_starts_at_the_picture_bottom() {
    let doc = open("line-below-picture-in-centered-cell.hwp", 2);
    let tree = page(&doc, 2);
    let host = cell(&tree, 5, 0, 0);
    let pictures = images(host);
    let (raised, own) = (pictures[pictures.len() - 2], pictures[pictures.len() - 1]);
    let pushed = cell_lines(host)
        .into_iter()
        .find(|(para, _)| *para == 1)
        .expect("그림 아래 줄")
        .1;
    close(pushed, bottom(own), "줄의 시작");
    close(top(raised), top(own), "형제 그림의 위끝");
}

/// #11101. 쪽을 넘는 칸에서 자기 그림 아래로 밀린 제목 줄은 그림과 한 번만 높이를 차지해
/// 그림과 같은 쪽에서 그림 바로 아래에 놓이고, 다음 문단이 다음 쪽을 연다.
#[test]
fn caption_below_its_own_picture_stays_on_the_picture_page() {
    let doc = open("picture-above-caption-in-page-cell.hwpx", 2);
    let first = page(&doc, 1);
    let host = cell(&first, 1, 0, 0);
    let pictures = images(host);
    assert_eq!(pictures.len(), 1, "칸 그림");
    let lines = cell_lines(host);
    let at = |para: usize| {
        lines
            .iter()
            .find(|(owner, _)| *owner == para)
            .expect("칸 줄")
            .1
    };
    close(at(13), bottom(pictures[0]), "제목 줄의 위끝");
    let source = &source_cell(&doc, 1, 0, 0).paragraphs;
    let step = source[14].line_segs[0].vertical_pos - source[13].line_segs[0].vertical_pos;
    close(at(14), at(13) + px(step), "제목 뒤 빈 줄의 위끝");
    assert_eq!(
        lines.last().expect("칸 줄").0,
        14,
        "첫 쪽은 빈 줄에서 끝난다"
    );
    let next = page(&doc, 2);
    let opening = cell_lines(cell(&next, 1, 0, 0))[0].0;
    assert_eq!(opening, 15, "다음 문단이 다음 쪽을 연다");
}

/// #11102. 음수 오프셋의 자리차지 도형은 문단 위로 올라가지 않는다.
#[test]
fn raised_shapes_stop_at_their_paragraph() {
    let doc = open("footer-shape-above-line.hwpx", 2);
    let tree = page(&doc, 2);
    let footer = within(&tree, "Footer")[0];
    let shape = children(footer)
        .find(|node| node["type"] == "Rect")
        .expect("꼬리말 도형");
    assert!(
        top(shape) >= bottom(within(&tree, "Body")[0]) - 0.5,
        "꼬리말 도형은 본문 아래에 있다"
    );

    let doc = open("raised-group-in-body.hwp", 2);
    let tree = page(&doc, 2);
    let group = within(&tree, "Group")[0];
    let table = within(&tree, "Table")
        .into_iter()
        .find(|table| table["pi"] == 8)
        .expect("앞 문단의 표");
    assert!(
        top(group) >= bottom(table) - 0.5,
        "묶음은 앞 문단의 표 아래에 있다"
    );
}

/// #11103. 빈 줄이나 공백 줄이 품은 개체 뒤의 문단은 저장된 줄에서 시작한다.
#[test]
fn paragraphs_after_objects_on_blank_lines_start_at_stored_lines() {
    let doc = open("blank-line-below-float.hwpx", 4);
    let tree = page(&doc, 3);
    let table = within(&tree, "Table")
        .into_iter()
        .find(|table| table["pi"] == 11)
        .expect("단을 여는 표");
    assert!(
        top(line(&tree, 11)) >= bottom(table) - 0.5,
        "표를 품은 빈 줄은 표 아래에 있다"
    );

    let doc = open("blank-line-and-inline-table.hwp", 2);
    let tree = page(&doc, 2);
    let body = top(within(&tree, "Body")[0]);
    close(top(line(&tree, 6)), body + stored(&doc, 6), "표 뒤 문단");

    let doc = open("overlay-on-blank-line.hwpx", 2);
    let tree = page(&doc, 2);
    let body = top(within(&tree, "Body")[0]);
    let table = within(&tree, "Table")
        .into_iter()
        .find(|table| table["pi"] == 2)
        .expect("빈 줄 뒤의 표");
    let host = &doc.document().sections[0].paragraphs[2];
    let margin = host
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(px(i32::from(table.outer_margin_top))),
            _ => None,
        })
        .expect("원본 표");
    close(top(table), body + stored(&doc, 2) + margin, "빈 줄 뒤의 표");

    let doc = open("square-object-beside-line.hwp", 1);
    let tree = page(&doc, 1);
    let body = top(within(&tree, "Body")[0]);
    for para in 1..=24 {
        close(
            top(line(&tree, para)),
            body + stored(&doc, para),
            &format!("어울림 그림 뒤 문단 {para}"),
        );
    }
}

/// #11104. 저장된 쪽 되감김에서 잘린 여러 열 행은 쪽 끝까지 이어지고 옆 칸은 그 가운데에 놓인다.
#[test]
fn row_cut_at_the_stored_page_frame_fills_the_page() {
    let doc = open("row-cut-at-page-frame.hwpx", 6);
    let tree = page(&doc, 5);
    let frame = within(&tree, "Body")[0];
    let side = cell(&tree, 10, 3, 0);
    // 표의 아래 바깥 여백과 괘선 두께만 남는다.
    assert!(
        (0.0..=5.0).contains(&(bottom(frame) - bottom(side))),
        "행 상자의 아래끝 {:.1}, 본문 아래끝 {:.1}",
        bottom(side),
        bottom(frame)
    );
    let label: Vec<&Value> = children(side)
        .filter(|node| node["type"] == "TextLine")
        .collect();
    let center = (top(label[0]) + bottom(label[label.len() - 1])) / 2.0;
    close(center, (top(side) + bottom(side)) / 2.0, "옆 칸의 가운데");
}
