//! 관계형·고정형. 문서 #523·#285·#289·#134·#686·#28에서 저장 줄이 없는 문단의 그림과 표가 줄로 나뉘는지, 이어받은 표의 끝 행이 쪽 끝까지 닫히는지, 저장 높이가 첫 조각의 행 경계인 표를 줄이지 않는지, 쪽 첫 문단이 앞 간격만큼 내려오는지, 쪽 끝에 들지 않는 그림이 다음 쪽에서 그려지는지를 검사한다. 고정형은 한글 2020 인쇄본의 전체 쪽수와 98% 이상인 쪽의 괘선 자리(±2px)다.
//! 주석 갱신 2027-01-01T04:06:31+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #686 exceptional-landfill-report.hwp: 전체 138쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 17쪽 99.95 / 99.95, 19쪽 100.00 / 100.00, 20쪽 100.00 / 100.00, 55쪽 100.00 / 100.00, 123쪽 99.27 / 99.27.
//!   전쪽 최저: Native 99.27(123쪽), fresh WASM 99.27(123쪽).
//! #523 public-market-management-study.hwp: 전체 120쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 10쪽 100.00 / 100.00, 11쪽 100.00 / 100.00, 87쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.54(95쪽), fresh WASM 98.56(95쪽).
//! #134 summer-climate-press-release.hwpx: 전체 35쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 25쪽 100.00 / 99.93, 26쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.06(18쪽), fresh WASM 98.08(18쪽).
//! #285 integrity-survey-report.hwp: 전체 56쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 29쪽 99.97 / 99.97.
//!   전쪽 최저: Native 98.95(2쪽), fresh WASM 98.94(2쪽).
//! #289 industrial-activity-trends-august.hwp: 전체 88쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.98 / 100.00, 6쪽 99.82 / 99.78, 7쪽 99.51 / 99.61.
//!   전쪽 최저: Native 98.74(29쪽), fresh WASM 98.77(32쪽).
//! #28 onmap-symbol-guide.hwp: 전체 24쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 4쪽 99.91 / 99.91, 14쪽 99.97 / 99.97, 21쪽 99.96 / 99.96.
//!   전쪽 최저: Native 99.23(6쪽), fresh WASM 99.21(6쪽).
//! 증거: mydocs/pr/assets/issue_1193_split_row_close_line/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const MARKET: &str = "samples/docs523/public-market-management-study.hwp";
const SURVEY: &str = "samples/docs285/integrity-survey-report.hwp";
const TRENDS: &str = "samples/docs289/industrial-activity-trends-august.hwp";
const CLIMATE: &str = "samples/docs134/summer-climate-press-release.hwpx";
const SYMBOLS: &str = "samples/docs28/onmap-symbol-guide.hwp";
const LANDFILL: &str = "samples/docs686/exceptional-landfill-report.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages, "{name}");
    core
}

fn page(core: &DocumentCore, number: u32) -> RenderNode {
    core.build_page_render_tree(number - 1)
        .expect("render tree")
        .root
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

fn body(root: &RenderNode) -> BoundingBox {
    let mut found = None;
    walk(root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::Body { .. }) {
            found = Some(node.bbox);
        }
    });
    found.expect("body")
}

/// 본문 표들의 문단 번호와 노드.
fn tables(root: &RenderNode) -> Vec<(usize, &RenderNode)> {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if let RenderNodeType::Table(table) = &node.node_type {
            if let (true, Some(para)) = (table.cell_context.is_none(), table.para_index) {
                found.push((para, node));
            }
        }
    });
    found
}

fn table(root: &RenderNode, para: usize) -> &RenderNode {
    let found = tables(root);
    let mut found = found.iter().filter(|(at, _)| *at == para);
    let node = found.next().unwrap_or_else(|| panic!("table {para}")).1;
    assert!(found.next().is_none(), "table {para}");
    node
}

/// 표 조각에 보이는 행들의 아래끝을 행 번호 순서로 센다.
fn row_bottoms(table: &RenderNode) -> Vec<(u16, f64)> {
    let mut rows = std::collections::BTreeMap::new();
    for node in &table.children {
        if let RenderNodeType::TableCell(cell) = &node.node_type {
            if cell.row_span > 1 {
                continue;
            }
            let bottom = rows.entry(cell.row).or_insert(0.0_f64);
            *bottom = bottom.max(node.bbox.y + node.bbox.height);
        }
    }
    rows.into_iter().collect()
}

/// 표 밖 본문 문단 `para` 의 첫 글줄 위끝.
fn first_line(node: &RenderNode, para: usize) -> Option<f64> {
    match &node.node_type {
        RenderNodeType::Table(_) => None,
        RenderNodeType::TextLine(line) if line.para_index == Some(para) => Some(node.bbox.y),
        _ => node
            .children
            .iter()
            .find_map(|child| first_line(child, para)),
    }
}

fn near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: {actual} / {expected}"
    );
}

/// 문단 130 은 글자처럼 취급한 그림과 표를 담고 저장 줄이 없다. 그림이 줄 하나를 채우므로 표는
/// 다음 줄이고, 남은 자리에 들지 않아 다음 쪽 맨 위로 간다.
#[test]
fn docs_523_inline_objects_without_stored_lines_break_into_lines() {
    let core = open(MARKET, 120);
    let root = page(&core, 10);
    let mut pictures = Vec::new();
    walk(&root, &mut |node| {
        if matches!(&node.node_type, RenderNodeType::Image(image) if image.para_index == Some(130))
        {
            pictures.push(node.bbox);
        }
    });
    assert_eq!(pictures.len(), 1);
    assert!(tables(&root).iter().all(|(para, _)| *para != 130));

    let root = page(&core, 11);
    let area = body(&root);
    let carried = table(&root, 130).bbox;
    assert!(carried.y >= area.y - 2.0 && carried.y < area.y + 10.0);
    assert!(first_line(&root, 131).expect("paragraph 131") > carried.y + carried.height);
    // 뒤 문단은 저장된 자리를 지키므로 표 2-1 은 자기 제목과 단위 줄 아래에 놓인다.
    let unit = first_line(&root, 136).expect("paragraph 136");
    assert!(table(&root, 137).bbox.y > unit + 12.0);
}

/// 문단 986·987 은 글과 그림을 담고 저장 줄이 없다. 앞 문단의 아래 간격을 지키면 그 뒤 문단 988 이
/// 저장된 자리(62414HU)에 놓인다.
#[test]
fn docs_523_unstored_lines_keep_the_spacing_after_the_previous_paragraph() {
    let core = open(MARKET, 120);
    let root = page(&core, 92);
    let line = |para: usize| first_line(&root, para).unwrap_or_else(|| panic!("paragraph {para}"));
    near(line(986) - line(985), (2340.0 + 300.0) * HU, 0.5, "986");
    near(line(988), body(&root).y + 62414.0 * HU, 0.5, "988");
}

/// 세로 가운데 정렬한 한 칸 표의 가운데 조각은 선언 높이에서 앞 조각을 뺀 상자를 닫고, 글을 그
/// 가운데에 놓는다.
#[test]
fn docs_686_centered_cell_fragment_keeps_the_declared_height() {
    let core = open(LANDFILL, 138);
    let root = page(&core, 55);
    let fragment = table(&root, 102);
    near(fragment.bbox.height, 841.6, 2.0, "fragment height");
    let mut top = f64::MAX;
    walk(fragment, &mut |node| {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            top = top.min(node.bbox.y);
        }
    });
    assert!(top - fragment.bbox.y > 20.0, "{top}");
}

/// 이어받은 행 블록이 새로 연 끝 행도 쪽 끝의 닫는 선까지 내려간다.
#[test]
fn docs_523_continued_block_closes_at_the_page_end() {
    let core = open(MARKET, 120);
    let root = page(&core, 87);
    let rows = row_bottoms(table(&root, 959));
    let (last, bottom) = *rows.last().expect("rows");
    near(bottom, 1022.2, 2.0, "last row");
    let above = rows
        .iter()
        .rev()
        .find(|(row, _)| *row < last)
        .expect("row above");
    near(above.1, 919.5, 2.0, "row above");
}

/// 내용이 저장보다 높은 행이 있어도 저장 높이가 첫 조각의 행 경계와 맞으면 행을 줄이지 않는다.
/// 넘어간 행은 다음 쪽 맨 위에서 이어지고 뒤 문단은 그 아래에 놓인다.
#[test]
fn docs_134_stored_height_of_the_first_fragment_keeps_row_heights() {
    let core = open(CLIMATE, 35);
    let first = page(&core, 25);
    let rows = row_bottoms(table(&first, 176));
    near(rows.last().expect("rows").1, 1023.7, 2.0, "first fragment");
    let next = page(&core, 26);
    let carried = table(&next, 176);
    near(carried.bbox.y, 95.7, 2.0, "carried fragment");
    assert!(row_bottoms(carried)[0].0 < 37);
    let bottom = carried.bbox.y + carried.bbox.height;
    near(bottom, 156.5, 2.0, "carried bottom");
    assert!(first_line(&next, 177).expect("paragraph 177") >= bottom - 1.0);
    assert!(table(&next, 180).bbox.y > bottom);
}

/// 표 위 캡션의 첫 문단 앞 간격은 저장 줄 위치에 이미 들어 있어 다시 더하지 않는다.
#[test]
fn docs_285_caption_spacing_is_counted_once() {
    let core = open(SURVEY, 56);
    let root = page(&core, 29);
    let cells = table(&root, 385)
        .children
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TableCell(_)))
        .map(|node| node.bbox.y)
        .fold(f64::MAX, f64::min);
    near(cells, 355.4, 2.0, "table under its caption");
}

/// 칸 안에서 저장 줄보다 아래에 놓인 표와 개체 높이만 남은 저장 줄은 저장된 자리를 지킨다.
#[test]
fn docs_289_cover_rows_keep_the_stored_positions() {
    let core = open(TRENDS, 88);
    let root = page(&core, 1);
    let rows = row_bottoms(table(&root, 0));
    for expected in [155.2, 262.5, 419.9, 504.6] {
        assert!(
            rows.iter()
                .any(|(_, bottom)| (bottom - expected).abs() <= 2.0),
            "{expected}: {rows:?}"
        );
    }
}

/// 쪽 맨 위에서도 문단 앞 간격을 지킨다. 저장 첫 줄의 vpos 가 그 간격이다.
#[test]
fn docs_686_page_top_paragraph_keeps_its_leading_space() {
    let core = open(LANDFILL, 138);
    for (number, para, stored) in [(54, 94, 700.0), (122, 416, 500.0)] {
        let root = page(&core, number);
        let line = first_line(&root, para).unwrap_or_else(|| panic!("paragraph {para}"));
        near(line, body(&root).y + stored * HU, 0.5, "page top line");
    }
}

/// 저장 첫 조각은 이 칸에 298.9px 를 남겨 열네 줄에서 되감긴다. 지금은 앞 표의 꼬리가 앞 쪽에서
/// 끝나 309.3px 가 남고, 열다섯 줄(305.9px)이 든다. 되감긴 줄 번호가 쪽의 줄 수를 정하지 않는다.
#[test]
fn docs_686_wider_first_fragment_takes_the_line_that_fits() {
    let core = open(LANDFILL, 138);
    let lines = |number: u32| {
        let root = page(&core, number);
        let table = table(&root, 263);
        let cell = table
            .children
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == 2 && cell.col == 3)
            })
            .unwrap_or_else(|| panic!("page {number}: row 2"));
        let mut count = 0;
        walk(cell, &mut |node| {
            if matches!(node.node_type, RenderNodeType::TextLine(_)) {
                count += 1;
            }
        });
        count
    };
    assert_eq!((lines(17), lines(18), lines(19)), (15, 42, 5));
    // 마지막 행은 20쪽에서 끝나고 빈 쪽을 더 만들지 않는다.
    assert_eq!(
        row_bottoms(table(&page(&core, 20), 263))
            .last()
            .map(|r| r.0),
        Some(11)
    );
    assert!(tables(&page(&core, 21))
        .iter()
        .all(|(para, _)| *para != 263));
}

/// 어울림 표의 저장 첫 조각 상자가 이미 본문 끝까지 찼으면 바깥 위 여백 283HU 는 넓어진 자리가 아니다.
/// 셋째 줄은 저장 재시작대로 2쪽을 연다.
#[test]
fn docs_686_square_table_top_margin_is_not_extra_room() {
    let core = open("samples/issue6549/16418295_square_rowbreak_table.hwp", 2);
    let first_line = |number: u32| {
        let mut texts = Vec::new();
        walk(&page(&core, number), &mut |node| {
            if let RenderNodeType::TextRun(run) = &node.node_type {
                texts.push(run.text.clone());
            }
        });
        texts.concat()
    };
    assert!(!first_line(1).contains("업무를 수행하는 것이"));
    assert!(first_line(2).starts_with("업무를 수행하는 것이"));
}

/// 표 `para` 의 `row` 행에서 그림을 담은 칸의 `(글줄, 그림)` 상자.
fn row_picture(table: &RenderNode, row: u16) -> Option<(BoundingBox, BoundingBox)> {
    table
        .children
        .iter()
        .filter(
            |node| matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == row),
        )
        .find_map(|cell| {
            let (mut line, mut picture) = (None, None);
            walk(cell, &mut |node| match &node.node_type {
                RenderNodeType::TextLine(_) => line = line.or(Some(node.bbox)),
                RenderNodeType::Image(_) => picture = picture.or(Some(node.bbox)),
                _ => {}
            });
            line.zip(picture)
        })
}

/// 줄보다 낮은 그림은 나뉜 표의 칸에서도 저장 줄의 기준선 비율만큼 내려앉는다.
/// 저장 줄 1100HU(기준선 935HU), 그림 566HU.
#[test]
fn docs_28_low_picture_sits_on_the_stored_baseline_of_a_split_table() {
    let core = open(SYMBOLS, 24);
    let root = page(&core, 4);
    let (line, picture) = row_picture(table(&root, 2), 39).expect("row 39");
    let drop = 935.0 * (1.0 - 566.0 / 1100.0) * HU;
    near(picture.y - line.y, drop, 0.5, "picture drop");
}

/// 쪽 끝 행의 그림이 남은 자리에 들지 않으면 글줄만 앞 쪽에 남고 그림은 다음 쪽에서 한 번 그려진다.
/// 글줄이 남은 행은 쪽 끝까지 닫는다.
#[test]
fn docs_28_moved_picture_row_closes_at_the_page_end() {
    let core = open(SYMBOLS, 24);
    let first = page(&core, 14);
    let area = body(&first);
    let split = table(&first, 9);
    let (last, bottom) = *row_bottoms(split).last().expect("rows");
    assert_eq!(last, 24);
    near(bottom, area.y + area.height, 2.0, "last row");
    assert!(row_picture(split, 24).is_none());
    let next = page(&core, 15);
    let (_, picture) = row_picture(table(&next, 9), 24).expect("moved picture");
    assert!(picture.y >= body(&next).y);
}

/// 제목은 HY헤드라인M 34pt 아래첨자이고 자간이 -13% 이다. 음절은 0.64 로 줄인 글자 크기에 자간을
/// 적용하고, 빈칸은 본문 크기의 반각을 지킨다.
#[test]
fn docs_523_subscript_title_scales_its_letter_spacing() {
    let core = open(MARKET, 120);
    let mut widths = Vec::new();
    walk(&page(&core, 1), &mut |node| {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text == "춘천시 공영도매시장 운영 효율화 방안" {
                widths.push(node.bbox.width);
            }
        }
    });
    assert_eq!(widths.len(), 1);
    let size = 3400.0 * HU;
    near(
        widths[0],
        (16.0 * 0.64 + 4.0 * 0.5) * size * 0.87,
        1.0,
        "title width",
    );
}

/// `alpha  SUCC 0` 의 ≻ 는 수식 글꼴의 글리프로 그리고, 뒤 `0` 은 1em 과 관계 기호 여백(0.21em) 뒤에 놓인다.
#[test]
fn docs_523_succ_relation_uses_the_equation_face() {
    let svg = open(MARKET, 120)
        .render_page_svg_native(93)
        .expect("page svg");
    // 기울임 글자의 `x` 는 변환 행렬의 다섯째 값에 있다.
    let left = |tag: &str| -> f64 {
        let value = match tag.split_once("matrix(") {
            Some((_, matrix)) => matrix.split(' ').nth(4),
            None => tag
                .split_once("x=\"")
                .and_then(|(_, x)| x.split('"').next()),
        };
        value.expect("x").parse().expect("x")
    };
    let size = |tag: &str| -> f64 {
        let (_, value) = tag.split_once("font-size=\"").expect("font-size");
        value.split('"').next().unwrap().parse().expect("font-size")
    };
    let texts: Vec<_> = svg
        .split("<text ")
        .skip(1)
        .filter_map(|tag| tag.split_once("</text>").map(|(tag, _)| tag))
        .collect();
    let found: Vec<_> = texts
        .windows(2)
        .filter(|pair| pair[0].ends_with(">≻"))
        .collect();
    assert_eq!(found.len(), 5, "{found:?}");
    let mut measured = 0;
    for pair in found {
        assert!(pair[0].contains("HYhwpEQ"), "{pair:?}");
        let advance = left(pair[1]) - left(pair[0]);
        // 본문 크기 식 세 곳만 잰다. 분수 식은 ≻ 뒤에 좁은 빈칸을 더 둔다.
        if size(pair[0]) == 16.0 {
            near(advance, size(pair[0]) * 1.21, 1.0, pair[0]);
            measured += 1;
        }
    }
    assert_eq!(measured, 3);
}
