//! 검사 유형: 관계형·고정형(쪽 소속·행 범위·후속 문단은 고정형, 상자 높이=저장 개체 높이는 관계형).
//! 주석 작성: 2026-12-19 02:40 KST.
//! 측정: 2026-12-19, source d9c11f1032(base devel 11078aa600), scripts/visual_sweep.py --silhouette-only
//! --dpi 96, silhouette_raw_match_percent(4열), 기준 한/글 2020 Print PDF, 글꼴 KoPub·사용자 글꼴 폴더 공급.
//! - 1312000-201400067 원본(227쪽, pdf/issue10520/1312000-201400067_restriction_overseas_study-2020.pdf):
//!   119쪽 Native 99.90% / fresh WASM 99.91%, 120쪽 99.98% / 100.00%, 121쪽 99.97% / 100.00%,
//!   122쪽 99.97% / 100.00%, 55쪽 99.94% / 99.99%(수정 전 Native 119쪽 85.78%, 121쪽 35.40%).
//!   전227쪽 최저 Native 51.05% / fresh WASM 51.74%(207쪽 차트, 수정 전과 같은 값; 98% 미만 19쪽은
//!   모두 수정 전과 같다).
//! - 1480000-201900510 원본(241쪽, pdf/issue8891/1480000-201900510_facility_pollution_study-2020.pdf):
//!   57쪽 Native 99.52% / fresh WASM 99.52%, 58쪽 99.98% / 99.98%(수정 전 Native 93.72%, 60.36%).
//!   전241쪽 최저 Native 54.32% / fresh WASM 54.41%(80쪽, 수정 전과 같은 값).
//!
//! 근거: mydocs/pr/assets/issue_10520/{native,wasm}/*_silhouette.tsv, mydocs/pr/assets/issue_10520/*.png.
//!
//! 칸 안 각주가 있는 RowBreak 자리차지 표의 저장 첫 조각 상자 (#10520).
//!
//! 한/글은 각주 영역을 예약한 본문에서 표를 나눈 뒤 첫 조각 높이를 표 개체 높이
//! (`common.height`)로 저장한다. 칸 안 각주는 이 저장 상자를 무효로 만들지 않는다.
//! 수정 전 rhwp 는 각주가 있는 표에서 저장 상자를 버리고 쪽 끝까지 다시 셈했다.
//!
//! - `samples/issue10520/…행위제한제도…hwp` 0구역 문단 1218: 8행×3열 표, 오른쪽 칸(1행부터 7행 병합)
//!   안에 각주 169번. 한/글 2020 Print 는 119쪽 첫 조각을 저장 상자 13066HU 로 채워 병합 칸 글을
//!   저장 줄 `ls[7]`(세로 위치 되감김) 앞까지 넣고, 120쪽에서 표를 마친다. 121쪽은
//!   `(5) 2007년…` 문단으로 시작한다. 수정 전 rhwp 는 병합 칸을 한 줄 덜 넣고, 표를 마친 뒤
//!   남은 병합 칸 선언 높이로 121쪽 맨 위에 머리 행·빈 행 조각을 만들었다.
//! - `samples/issue8891/1480000-201900510_facility_pollution_study.hwp` 0구역 문단 588: 11행×2열
//!   표, 칸 안 각주. 한/글 2020 Print 57쪽 첫 조각은 저장 상자 높이다. 수정 전 rhwp 는 약 14px 짧게
//!   잘라 58쪽 조각을 그만큼 늘렸다.
//!
//! 기대 관계:
//! - 문단 1218 표 조각은 두 개(119·120쪽)이고 둘째 조각이 표를 마친다. 121쪽에는 표 조각이 없다.
//! - 120쪽 병합 칸의 첫 글줄은 그 칸 저장 줄의 세로 위치 되감김 줄에서 시작한다.
//! - 두 문서 모두 첫 조각 표 상자 높이는 저장 개체 높이와 같다(±1px).

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const LOBBY: &str = "samples/issue10520/1312000-201400067_restriction_overseas_study.hwp";
const FACILITY: &str = "samples/issue8891/1480000-201900510_facility_pollution_study.hwp";

fn core(sample: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    DocumentCore::from_bytes(&std::fs::read(&path).expect("read sample")).expect("parse sample")
}

fn table(core: &DocumentCore, para: usize) -> &Table {
    core.document().sections[0].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("table control")
}

/// (쪽, 시작 행, 끝 행, 끝 컷) — 0구역 `para` 의 표 조각.
fn fragments(core: &DocumentCore, para: u64) -> Vec<(usize, u64, u64, Vec<u64>)> {
    let pages = core.dump_page_items_json(None);
    let mut out = Vec::new();
    for (page, value) in pages.as_array().unwrap().iter().enumerate() {
        for column in value["columns"].as_array().unwrap() {
            for item in column["items"].as_array().unwrap() {
                if item["paraIndex"].as_u64() == Some(para) && item["kind"] == "partialTable" {
                    let end_cut = item["endCut"]
                        .as_array()
                        .map(|cut| cut.iter().filter_map(|v| v.as_u64()).collect())
                        .unwrap_or_default();
                    out.push((
                        page,
                        item["startRow"].as_u64().unwrap(),
                        item["endRow"].as_u64().unwrap(),
                        end_cut,
                    ));
                }
            }
        }
    }
    out
}

fn first_item_para(core: &DocumentCore, page: u32) -> (String, u64) {
    let pages = core.dump_page_items_json(Some(page));
    let item = &pages[0]["columns"][0]["items"][0];
    (
        item["kind"].as_str().unwrap().to_string(),
        item["paraIndex"].as_u64().unwrap(),
    )
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

/// 쪽의 최상위 표(`para`) 상자 높이.
fn table_box_height(core: &DocumentCore, page: u32, para: usize) -> f64 {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    nodes
        .into_iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::Table(t) if t.para_index == Some(para) && t.cell_context.is_none() => {
                Some(node.bbox.height)
            }
            _ => None,
        })
        .expect("table node on page")
}

/// 쪽의 최상위 표(`para`) 안 (row, col) 칸의 첫 글줄 텍스트.
fn first_cell_text(core: &DocumentCore, page: u32, para: usize, row: u16, col: u16) -> String {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let table = nodes
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(t)
                if t.para_index == Some(para) && t.cell_context.is_none())
        })
        .expect("table node on page");
    let cell = table
        .children
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TableCell(c) if c.row == row && c.col == col)
        })
        .expect("cell node");
    let mut inner = Vec::new();
    walk(cell, &mut inner);
    inner
        .into_iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => Some(run.text.clone()),
            _ => None,
        })
        .expect("text in cell")
}

fn hu_to_px(hu: u32) -> f64 {
    f64::from(hu) * 96.0 / 7200.0
}

#[test]
fn footnote_table_keeps_stored_first_fragment_and_ends_without_blank_fragment() {
    let core = core(LOBBY);
    let frags = fragments(&core, 1218);
    assert_eq!(frags.len(), 2, "표 조각은 119·120쪽 두 개: {frags:?}");
    assert_eq!((frags[0].0, frags[1].0), (118, 119), "{frags:?}");
    let rows = table(&core, 1218).row_count as u64;
    assert_eq!(frags[1].2, rows, "둘째 조각이 마지막 행까지: {frags:?}");
    assert!(
        frags[1].3.is_empty(),
        "둘째 조각이 표를 마친다(끝 컷 없음): {frags:?}"
    );
    assert_eq!(
        first_item_para(&core, 120),
        ("fullParagraph".to_string(), 1219),
        "121쪽은 표 뒤 문단으로 시작한다"
    );

    let t = table(&core, 1218);
    let stored = hu_to_px(t.common.height);
    let first = table_box_height(&core, 118, 1218);
    assert!(
        (first - stored).abs() <= 1.0,
        "첫 조각 상자 {first:.2}px = 저장 개체 높이 {stored:.2}px"
    );
}

#[test]
fn footnote_table_continuation_starts_at_stored_cell_line_reset() {
    let core = core(LOBBY);
    let t = table(&core, 1218);
    let cell = t
        .cells
        .iter()
        .find(|cell| cell.row_span == 7)
        .expect("7행 병합 칸");
    // 칸 저장 줄에서 세로 위치가 되감기는 첫 줄 = 한/글이 다음 쪽으로 넘긴 첫 줄.
    let (para, line) = cell
        .paragraphs
        .iter()
        .enumerate()
        .flat_map(|(p, para)| para.line_segs.iter().map(move |line| (p, line)))
        .collect::<Vec<_>>()
        .windows(2)
        .find(|pair| pair[1].1.vertical_pos < pair[0].1.vertical_pos)
        .map(|pair| pair[1])
        .expect("저장 줄 되감김");
    let units: Vec<u16> = cell.paragraphs[para]
        .text
        .encode_utf16()
        .skip(line.text_start as usize)
        .take(8)
        .collect();
    let text = String::from_utf16_lossy(&units);
    let shown = first_cell_text(&core, 119, 1218, cell.row, cell.col);
    let expected = text.trim_start();
    assert!(
        // 글자 모양마다 TextRun 이 나뉘므로 첫 run 이 저장 줄 머리와 겹치는지 본다.
        shown.trim().chars().count() >= 2 && expected.starts_with(shown.trim()),
        "120쪽 병합 칸 첫 줄 {shown:?} 은 저장 되감김 줄 {expected:?} 에서 시작"
    );
}

#[test]
fn facility_footnote_table_first_fragment_is_stored_frame() {
    let core = core(FACILITY);
    let frags = fragments(&core, 588);
    assert_eq!(
        frags.iter().map(|f| f.0).collect::<Vec<_>>(),
        vec![56, 57],
        "{frags:?}"
    );
    let t = table(&core, 588);
    let stored = hu_to_px(t.common.height);
    let first = table_box_height(&core, 56, 588);
    assert!(
        (first - stored).abs() <= 1.0,
        "첫 조각 상자 {first:.2}px = 저장 개체 높이 {stored:.2}px"
    );
}
