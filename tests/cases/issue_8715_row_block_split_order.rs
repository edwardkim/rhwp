//! [#8715] 관계형·고정형 회귀 — 행 걸침 블록이 쪽 경계에서 나뉠 때 행 순서·칸 안 문단 순서·나뉜 행의
//! 선언 높이를 한/글처럼 지킨다.
//!
//! 주석 갱신: 2026-11-30 13:59 KST, 새 파일.
//!
//! 입력: `samples/issue8715/20579561_sangju_ltc_designation_criteria.hwp` — 공개 자치법규 별표
//! 「상주시 장기요양기관 지정 심사 기준」(원본 그대로). 구역 0 문단 6 의 16×3 표(쪽 나눔 RowBreak)가
//! 5~8쪽에 걸친다. 0열 걸침 칸이 행 7–8, 9–11 을 묶고, 1열 칸마다 글 위아래 중첩 표가 있다.
//!
//! 독립 기준: `pdf/issue8715/20579561_sangju_ltc_designation_criteria-2020.pdf` — 원격 한/글 2020
//! 11.0.0.9172 Print → Hancom PDF(`hancom2020_pdf_driver_one_up`), 8쪽.
//! - 7쪽은 행 10(4-2) 머리에서 끝나고 행 11(4-3) 전체는 8쪽에서 시작한다.
//! - 행 7(3-1) 칸은 문단 1 줄(저장 vpos 1596) 뒤 문단 2 「장기요양기관이 정상적으로…」(vpos 3028)를
//!   먼저 두고, 문단 1 기준 세로 오프셋 2726HU 의 중첩 표(위끝 4322HU)를 그 아래에 둔다.
//! - 나뉜 행의 두 조각 합은 칸 선언 높이다: 행 7 6쪽 132.0 + 7쪽 124.7 = 256.7px(선언 19284HU =
//!   257.1px), 행 10 7쪽 308.3 + 8쪽 136.0 = 444.3px(선언 33362HU = 444.8px). 머리 조각은 닫는 선까지.
//! - 1쪽 구역 0 문단 1(18×3 표의 호스트, 번호 문단 수준 0 `^1.`)은 「1. 요양시설·공생 …」으로 번호를 단다.
//! - 5쪽 16×3 표는 행 3(1-3) 머리에서 끝난다. 0열 걸침 칸(행 1–3)이 컷 행에서 끝나 다음 행으로 넘는 걸침
//!   칸이 없고, 행 3 은 선언 192.8px 중 컷 내용 106.4px 뒤로 닫는 선(본문 아래 − 바깥 아래 여백 141HU −
//!   100HU)까지 긋는다. 나뉜 칸 1-3 의 첫 줄은 행 위 괘선 바로 아래(위 붙임)다.
//! - 문단 기준 어울림 표의 위 괘선 = 호스트 위끝 + 세로 오프셋 + 바깥 위 여백 141HU: 1쪽(글자 있는
//!   호스트, 오프셋 1859HU) 163.5px, 5쪽(빈 호스트, 오프셋 98HU) 140px. 5~8쪽 단 기준 표의 왼 괘선은
//!   본문 왼끝 + 바깥 왼 여백 141HU(77.5px).
//! - 7×3 중첩 표가 7·8쪽 경계에서 행 단위로 나뉘는 행 10(가운데 정렬) 칸은 각 조각에 그린 내용이
//!   조각 상자 가운데에 놓인다(7쪽 머리 내용 위·아래 여백 ≈ 4px).
//!
//! 측정: 2026-11-30, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source b65e58196b, 전체 8쪽.
//! - Native 1~8쪽: 99.82 99.97 99.94 99.98 99.97 99.96 99.90 99.79 (최저 99.79, 8쪽)
//! - fresh WASM 1~8쪽: 99.99 99.99 99.97 99.99 99.97 99.98 99.99 100.00 (최저 99.97, 3·5쪽)
//! - 증거: `mydocs/pr/assets/issue_8715/sangju/` 의 native·wasm TSV 와 review·overlay PNG.
//!
//! 검사: 쪽수 = 한/글 8쪽(고정형). 행 11 은 8쪽에만 있고 행 10 꼬리 아래(관계형). 행 7 칸의 문단 2 는
//! 6쪽에서 문단 1 과 같은 조각, 중첩 표 위에 있고 7쪽에 다시 나오지 않는다(관계형). 나뉜 행 7·10 의
//! 두 조각 상자 합 = 칸 선언 높이(±1px, 원본 칸 속성과의 관계형). 1쪽 번호 「1.」 은 같은 줄 본문 앞(관계형).
//! 5쪽 행 3 머리 아래끝 = 닫는 선 = 표 조각 아래끝(±1px, 본문 영역·표 바깥 여백과의 관계형), 나뉜 칸의 위
//! 여백 + 5px < 아래 여백(위 붙임, 관계형). 1·5쪽 표 위끝 = 호스트 저장 위끝 + 오프셋 + 바깥 위 여백
//! (±1px, 저장 줄·표 속성과의 관계형). 7·8쪽 행 10 조각 내용의 위·아래 여백 차 ≤ 1px, 7쪽 조각은 행 10
//! 에서 끝난다(관계형).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue8715/20579561_sangju_ltc_designation_criteria.hwp";
/// 16×3 표를 담은 본문 문단(구역 0).
const HOST: usize = 6;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn page(core: &DocumentCore, index: u32) -> RenderNode {
    core.build_page_render_tree(index)
        .unwrap_or_else(|e| panic!("{}쪽: {e:?}", index + 1))
        .root
}

fn outer_table(node: &RenderNode) -> Option<&RenderNode> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.row_count == 16 && table.col_count == 3 && table.para_index == Some(HOST) {
            return Some(node);
        }
    }
    node.children.iter().find_map(outer_table)
}

/// 바깥 표의 (행, 열) 칸 조각.
fn cell(root: &RenderNode, row: u16, col: u16) -> Option<&RenderNode> {
    outer_table(root)?.children.iter().find(|child| {
        matches!(&child.node_type, RenderNodeType::TableCell(tc) if tc.row == row && tc.col == col)
    })
}

fn text_runs<'a>(node: &'a RenderNode, out: &mut Vec<(&'a str, BoundingBox)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if !run.text.is_empty() {
            out.push((&run.text, node.bbox));
        }
    }
    for child in &node.children {
        text_runs(child, out);
    }
}

fn cell_text(node: &RenderNode) -> String {
    let mut runs = Vec::new();
    text_runs(node, &mut runs);
    runs.iter().map(|(text, _)| *text).collect()
}

/// 칸 안에서 `needle` 첫 글자를 담은 글자 조각의 위끝.
fn text_top(node: &RenderNode, needle: &str) -> Option<f64> {
    let mut runs = Vec::new();
    text_runs(node, &mut runs);
    let first = needle.chars().next()?;
    let joined: String = runs.iter().map(|(text, _)| *text).collect();
    let at = joined.find(needle)?;
    let mut offset = 0;
    for (text, bbox) in &runs {
        if (offset..offset + text.len()).contains(&at) && text.contains(first) {
            return Some(bbox.y);
        }
        offset += text.len();
    }
    None
}

fn nested_table_top(node: &RenderNode, rows: u16, cols: u16) -> Option<f64> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.row_count == rows && table.col_count == cols {
            return Some(node.bbox.y);
        }
    }
    node.children
        .iter()
        .find_map(|child| nested_table_top(child, rows, cols))
}

fn declared_cell_height_px(core: &DocumentCore, row: u16, col: u16) -> f64 {
    let para = &core.document().sections[0].paragraphs[HOST];
    let table = para
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) if table.row_count == 16 && table.col_count == 3 => Some(table),
            _ => None,
        })
        .expect("문단 6 의 16×3 표");
    let cell = table
        .cells
        .iter()
        .find(|cell| cell.row == row && cell.col == col)
        .expect("선언 칸");
    f64::from(cell.height) * 96.0 / 7200.0
}

#[test]
fn row_below_a_cut_row_starts_on_the_next_page() {
    let core = load();
    assert_eq!(core.page_count(), 8, "쪽수 = 한/글 8쪽");
    let (page7, page8) = (page(&core, 6), page(&core, 7));
    let heading = "복지용구 관리에 관한 사항";
    assert!(
        cell(&page7, 11, 1).is_none_or(|node| !cell_text(node).contains(heading)),
        "7쪽은 행 10(4-2) 머리에서 끝나고 행 11(4-3) 을 담지 않는다"
    );
    let row11 = cell(&page8, 11, 1).expect("8쪽 행 11 칸");
    assert!(
        cell_text(row11).contains(heading),
        "행 11(4-3) 의 제목과 내용은 8쪽에 있다"
    );
    let row10 = cell(&page8, 10, 1).expect("8쪽 행 10 꼬리 칸");
    assert!(
        row11.bbox.y >= row10.bbox.y + row10.bbox.height - 0.5,
        "행 11 {:.1} 은 행 10 꼬리 아래끝 {:.1} 아래",
        row11.bbox.y,
        row10.bbox.y + row10.bbox.height
    );
}

#[test]
fn paragraph_stored_above_the_nested_float_stays_before_it() {
    let core = load();
    let (page6, page7) = (page(&core, 5), page(&core, 6));
    let host = cell(&page6, 7, 1).expect("6쪽 행 7(3-1) 칸");
    let first = text_top(host, "사업계획에 따른").expect("6쪽 문단 1 줄");
    let second = text_top(host, "장기요양기관이 정상적으로").expect("6쪽 문단 2 줄");
    let table_top = nested_table_top(host, 6, 3).expect("6쪽 6×3 중첩 표");
    assert!(
        first < second && second < table_top,
        "문단 1 {first:.1} < 문단 2 {second:.1} < 중첩 표 위끝 {table_top:.1}"
    );
    assert!(
        cell(&page7, 7, 1)
            .is_none_or(|node| !cell_text(node).contains("장기요양기관이 정상적으로")),
        "문단 2 는 7쪽 꼬리 조각에 다시 나오지 않는다"
    );
}

#[test]
fn split_row_fragments_sum_to_the_declared_cell_height() {
    let core = load();
    for (row, head_page, tail_page) in [(7u16, 5u32, 6u32), (10, 6, 7)] {
        let head = page(&core, head_page);
        let tail = page(&core, tail_page);
        let head_box = cell(&head, row, 1).expect("머리 조각 칸").bbox.height;
        let tail_box = cell(&tail, row, 1).expect("꼬리 조각 칸").bbox.height;
        let declared = declared_cell_height_px(&core, row, 1);
        assert!(
            (head_box + tail_box - declared).abs() <= 1.0,
            "행 {row}: 머리 {head_box:.1} + 꼬리 {tail_box:.1} = 칸 선언 {declared:.1}"
        );
    }
}

fn body_bottom(node: &RenderNode) -> Option<f64> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox.y + node.bbox.height);
    }
    node.children.iter().find_map(body_bottom)
}

#[test]
fn table_host_line_keeps_its_paragraph_number() {
    let core = load();
    let page1 = page(&core, 0);
    let mut runs = Vec::new();
    text_runs(&page1, &mut runs);
    let (_, body) = runs
        .iter()
        .find(|(text, _)| text.starts_with("요양시설"))
        .expect("1쪽 표 호스트 문단 줄 「요양시설」");
    let number = runs
        .iter()
        .find(|(text, bbox)| text.trim() == "1." && (bbox.y - body.y).abs() < 0.5)
        .expect("같은 줄의 문단 번호 「1.」");
    assert!(
        number.1.x + number.1.width <= body.x + 0.5,
        "번호 끝 {:.1} 은 본문 시작 {:.1} 앞",
        number.1.x + number.1.width,
        body.x
    );
}

#[test]
fn single_split_row_head_reaches_the_closing_line_with_top_anchored_text() {
    let core = load();
    let page5 = page(&core, 4);
    let head = cell(&page5, 3, 1).expect("5쪽 행 3(1-3) 머리 조각 칸");
    let table = outer_table(&page5).expect("5쪽 16×3 표");
    let para = &core.document().sections[0].paragraphs[HOST];
    let outer_bottom_hu = para
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) if table.row_count == 16 => Some(table.outer_margin_bottom),
            _ => None,
        })
        .expect("16×3 표 바깥 여백");
    let closing = body_bottom(&page5).expect("5쪽 본문")
        - f64::from(i32::from(outer_bottom_hu) + 100) * 96.0 / 7200.0;
    let head_bottom = head.bbox.y + head.bbox.height;
    assert!(
        (head_bottom - closing).abs() <= 1.0
            && (table.bbox.y + table.bbox.height - head_bottom).abs() <= 1.0,
        "행 3 머리 아래끝 {head_bottom:.1} = 닫는 선 {closing:.1} = 표 조각 아래끝"
    );
    let mut runs = Vec::new();
    text_runs(head, &mut runs);
    let first = runs.iter().map(|(_, b)| b.y).fold(f64::INFINITY, f64::min);
    let last = runs
        .iter()
        .map(|(_, b)| b.y + b.height)
        .fold(f64::NEG_INFINITY, f64::max);
    let (top_gap, bottom_gap) = (first - head.bbox.y, head_bottom - last);
    assert!(
        top_gap + 5.0 < bottom_gap,
        "나뉜 칸은 위에 붙는다: 위 여백 {top_gap:.1}, 아래 여백 {bottom_gap:.1}"
    );
}

fn table_of(node: &RenderNode, para: usize, rows: u16) -> Option<&RenderNode> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.row_count == rows && table.para_index == Some(para) {
            return Some(node);
        }
    }
    node.children
        .iter()
        .find_map(|child| table_of(child, para, rows))
}

fn body_top(node: &RenderNode) -> Option<f64> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox.y);
    }
    node.children.iter().find_map(body_top)
}

#[test]
fn para_relative_float_table_top_opens_its_outer_top_margin() {
    let core = load();
    // (쪽, 호스트 문단, 행 수): 1쪽은 글자 있는 호스트(오프셋 1859HU), 5쪽은 빈 호스트(오프셋 98HU).
    for (page_index, host, rows) in [(0u32, 1usize, 18u16), (4, HOST, 16)] {
        let root = page(&core, page_index);
        let para = &core.document().sections[0].paragraphs[host];
        let table = para
            .controls
            .iter()
            .find_map(|control| match control {
                Control::Table(table) if table.row_count == rows => Some(table),
                _ => None,
            })
            .expect("호스트 문단의 표");
        let host_vpos = para.line_segs.first().expect("호스트 저장 줄").vertical_pos;
        let expected = body_top(&root).expect("본문")
            + f64::from(
                host_vpos + table.common.vertical_offset as i32 + i32::from(table.outer_margin_top),
            ) * 96.0
                / 7200.0;
        let top = table_of(&root, host, rows).expect("표 첫 조각").bbox.y;
        assert!(
            (top - expected).abs() <= 1.0,
            "{}쪽 표 위끝 {top:.1} = 호스트 위끝 + 오프셋 + 바깥 위 여백 {expected:.1}",
            page_index + 1
        );
    }
}

/// 칸 조각에 그린 내용(글 줄·중첩 표)의 (위끝, 아래끝).
fn drawn_extent(cell: &RenderNode) -> (f64, f64) {
    let frame = cell.bbox;
    cell.children
        .iter()
        .filter(|child| {
            child.visible
                && !((child.bbox.y - frame.y).abs() < 0.1
                    && child.bbox.height >= frame.height - 0.1)
        })
        .fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(top, bottom), child| {
                (
                    top.min(child.bbox.y),
                    bottom.max(child.bbox.y + child.bbox.height),
                )
            },
        )
}

#[test]
fn nested_table_cut_fragment_keeps_the_cell_center_alignment() {
    let core = load();
    // 행 10(4-2) 칸은 가운데 정렬이고 7×3 중첩 표가 7·8쪽 경계에서 행 단위로 나뉜다.
    for page_index in [6u32, 7] {
        let root = page(&core, page_index);
        let fragment = cell(&root, 10, 1).expect("행 10 칸 조각");
        assert!(
            nested_table_top(fragment, 7, 3).is_some(),
            "{}쪽 행 10 조각에 7×3 중첩 표의 일부가 있다(표가 두 쪽에 나뉜다)",
            page_index + 1
        );
        if page_index == 6 {
            assert!(
                cell(&root, 11, 1).is_none(),
                "7쪽 표 조각은 행 10 머리에서 끝난다 — 행 10 상자가 조각 끝(닫는 선)까지다"
            );
        }
        let (top, bottom) = drawn_extent(fragment);
        let pad = 141.0 * 96.0 / 7200.0;
        let above = top - (fragment.bbox.y + pad);
        let below = fragment.bbox.y + fragment.bbox.height - pad - bottom;
        assert!(
            (above - below).abs() <= 1.0,
            "{}쪽 행 10 조각: 내용 위 여백 {above:.1} = 아래 여백 {below:.1}",
            page_index + 1
        );
    }
}
