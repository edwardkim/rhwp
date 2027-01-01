//! 관계형·고정형. 문서 #1193·#606·#783에서 쪽에 걸친 표 조각이 닫는 선과 여는 자리, 나뉜 행에서 넘어온 글 앞 그림의 자리, 꼬리말 묶음의 폭과 기호 전진을 검사한다. 전체 쪽수는 한글 2020 인쇄본의 고정형이고, 좌표는 원본의 저장 높이·여백에서 계산한다.
//! 주석 갱신 2027-01-02T02:16:00+09:00 (새 파일, #606 16쪽 추가).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #1193 broadcast-info-system-rfp.hwp: 전체 76쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 15쪽 100.00 / 100.00, 16쪽 100.00 / 100.00, 69쪽 99.96 / 99.97, 70쪽 99.97 / 99.97.
//!   전쪽 최저: Native 98.58(44쪽), fresh WASM 98.57(44쪽).
//! #606 hs-commentary-interim-report.hwp: 전체 41쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 16쪽 100.00 / 99.96, 22쪽 100.00 / 100.00, 24쪽 100.00 / 100.00, 33쪽 99.97 / 99.82.
//!   전쪽 최저: Native 99.78(2쪽), fresh WASM 99.82(33쪽).
//! #783 sejong-green-growth-plan.hwp: 전체 185쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 5쪽 99.79 / 99.79, 23쪽 100.00 / 100.00, 33쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.26(35쪽), fresh WASM 98.56(69쪽).
//! 증거: mydocs/pr/assets/issue_1193_split_row_close_line/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const BROADCAST: &str = "samples/docs1193/broadcast-info-system-rfp.hwp";
const COMMENTARY: &str = "samples/docs606/hs-commentary-interim-report.hwp";
const SEJONG: &str = "samples/docs783/sejong-green-growth-plan.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn page(name: &str, pages: u32, number: u32) -> RenderNode {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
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

/// 본문 문단 `para` 의 표. 한 쪽에 하나만 있어야 한다.
fn table(root: &RenderNode, para: usize) -> &RenderNode {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if let RenderNodeType::Table(table) = &node.node_type {
            if table.cell_context.is_none() && table.para_index == Some(para) {
                found.push(node);
            }
        }
    });
    assert_eq!(found.len(), 1, "table {para}");
    found[0]
}

/// 표 조각에서 가장 아래에 닿는 칸의 아래끝.
fn cells_bottom(table: &RenderNode) -> f64 {
    table
        .children
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TableCell(_)))
        .map(|node| node.bbox.y + node.bbox.height)
        .fold(0.0, f64::max)
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{what}: {actual} / {expected}"
    );
}

/// 나뉜 행의 조각은 `본문 아래 − 바깥 아래 여백 141 − 100HU` 에서 닫히고, 다음 조각은 바깥 위
/// 여백 141HU 아래에서 열린다. 넘어온 칸의 인라인 중첩 표는 다음 조각에 온전히 남는다.
#[test]
fn docs_1193_split_row_closes_above_the_outer_margin() {
    let root = page(BROADCAST, 76, 15);
    let area = body(&root);
    let line = area.y + area.height - f64::from(141 + 100) * HU;
    close(cells_bottom(table(&root, 223)), line, "first fragment");

    let root = page(BROADCAST, 76, 16);
    let next = table(&root, 223);
    close(next.bbox.y, area.y + 141.0 * HU, "next fragment");
    close(cells_bottom(next), line, "next fragment bottom");
    let mut nested = Vec::new();
    walk(next, &mut |node| {
        if let RenderNodeType::Table(table) = &node.node_type {
            if table.cell_context.is_some() {
                nested.push((table.row_count, node.bbox));
            }
        }
    });
    assert_eq!(nested.len(), 1);
    assert_eq!(nested[0].0, 3);
    assert!(nested[0].1.y > next.bbox.y && nested[0].1.y + nested[0].1.height < line);
}

/// 글 앞 표의 저장 높이 58514HU 는 첫 조각의 높이다. 다음 행을 통째로 넘기고 남은 띠는
/// 마지막 온전한 행(17)이 차지하고, 이어진 조각은 본문이 있어도 바깥 위 여백 아래에서 열린다.
#[test]
fn docs_1193_last_whole_row_takes_the_rest_of_the_stored_frame() {
    let root = page(BROADCAST, 76, 69);
    let first = table(&root, 757);
    // 빈 host 줄의 저장 자리 14046HU 에 바깥 위 여백 141HU 를 연다.
    close(
        first.bbox.y,
        body(&root).y + f64::from(14046 + 141) * HU,
        "first fragment top",
    );
    close(first.bbox.height, 58514.0 * HU, "stored frame");
    let last = first
        .children
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TableCell(cell) => Some((cell.row, node.bbox)),
            _ => None,
        })
        .max_by_key(|(row, _)| *row)
        .expect("last row");
    assert_eq!(last.0, 17);
    // 선언 3049HU 보다 크다.
    assert!(last.1.height > 3049.0 * HU + 5.0);

    let root = page(BROADCAST, 76, 70);
    let next = table(&root, 757);
    close(next.bbox.y, body(&root).y + 141.0 * HU, "next fragment");
}

/// 꼬리말의 묶음은 너비를 문단의 100% 로 적어 선언 값이 10000 이다. 줄에서 차지하는 폭은
/// 현재 너비 45356HU 이므로 오른쪽 정렬 줄에서도 본문 왼쪽에서 시작한다.
#[test]
fn docs_783_footer_group_with_relative_width_fills_the_line() {
    let root = page(SEJONG, 185, 5);
    let area = body(&root);
    let mut groups = Vec::new();
    walk(&root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::Group(_)) && node.bbox.y > area.y + area.height
        {
            groups.push(node.bbox);
        }
    });
    assert_eq!(groups.len(), 1);
    close(groups[0].x, area.x, "group left");
    close(groups[0].width, 45356.0 * HU, "group width");
}

/// HY헤드라인M 에 없는 `⦁` 는 한컴바탕이 공급하고 1em 전진한다. 한글 2020 인쇄본에서 앞 글자
/// `내` 와 같은 폭을 나아간다.
#[test]
fn docs_783_missing_bullet_operator_advances_one_em() {
    let root = page(SEJONG, 185, 33);
    let mut runs = Vec::new();
    walk(&root, &mut |node| {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            runs.push((run.text.clone(), node.bbox));
        }
    });
    let at = runs
        .iter()
        .position(|(text, _)| text == "국내")
        .expect("heading");
    assert_eq!(runs[at + 1].0, "⦁");
    assert!(runs[at + 2].0.starts_with('외'));
    let syllable = runs[at].1.width / 2.0;
    close(
        runs[at + 2].1.x - runs[at + 1].1.x,
        syllable,
        "bullet advance",
    );
}

/// 한 칸과 그 칸에 놓인 그림들의 상자.
fn cell_pictures(table: &RenderNode) -> Vec<(u16, u16, BoundingBox, Vec<BoundingBox>)> {
    table
        .children
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TableCell(cell) => {
                let mut pictures = Vec::new();
                walk(node, &mut |child| {
                    if matches!(child.node_type, RenderNodeType::Image(_)) {
                        pictures.push(child.bbox);
                    }
                });
                Some((cell.row, cell.col, node.bbox, pictures))
            }
            _ => None,
        })
        .collect()
}

/// 가로 별표 쪽의 행은 쪽 끝에서 나뉜다. 글 앞 그림은 첫 조각에 남든 다음 조각으로 넘어가든
/// 자기 칸 안에 온전히 놓이고, 넘어온 그림은 칸 상자의 가운데에 놓인다.
#[test]
fn docs_606_cell_pictures_stay_inside_the_split_rows() {
    let mut pictures = 0;
    for number in 24..=27 {
        let root = page(COMMENTARY, 41, number);
        for (row, col, cell, images) in cell_pictures(table(&root, 1)) {
            for image in images {
                pictures += 1;
                assert!(
                    image.y > cell.y - 1.0 && image.y + image.height < cell.y + cell.height + 1.0,
                    "page {number} cell ({row}, {col}): {image:?} / {cell:?}"
                );
            }
        }
    }
    assert!(pictures >= 24, "{pictures}");

    // 24쪽의 첫 본문 행(3)은 앞 쪽에서 넘어온 조각이다.
    let root = page(COMMENTARY, 41, 24);
    let carried: Vec<_> = cell_pictures(table(&root, 1))
        .into_iter()
        .filter(|(row, _, _, images)| *row == 3 && !images.is_empty())
        .collect();
    assert_eq!(carried.len(), 3);
    for (_, col, cell, images) in carried {
        close(
            images[0].y + images[0].height / 2.0,
            cell.y + cell.height / 2.0,
            &format!("carried picture in column {col}"),
        );
    }
}

/// 표 아래에서 문단을 닫는 공백뿐인 기준 줄은 표 아래끝에 바로 붙는다.
/// 문단 아래 간격은 그 줄 뒤에 한 번만 둔다(저장 줄 19237 + 1400 + 100 + 800 = 21537HU).
#[test]
fn docs_606_blank_host_line_touches_the_table_end() {
    let root = page(COMMENTARY, 41, 16);
    let end = cells_bottom(table(&root, 63));
    let mut lines = Vec::new();
    walk(&root, &mut |node| {
        if let RenderNodeType::TextLine(line) = &node.node_type {
            if line.para_index == Some(63) {
                lines.push(node.bbox);
            }
        }
    });
    assert_eq!(lines.len(), 1, "host line");
    close(lines[0].y, end, "host line under the table");
}
