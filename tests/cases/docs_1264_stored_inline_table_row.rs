//! 관계형. 문서 #1264의 글과 한 저장 줄을 나눠 쓰는 표가 줄을 한 번만 전진하는지 검사한다.
//! 주석 갱신 2026-12-26T10:52:15+09:00.
//! 저장 줄 위치·쪽 소속·같은 줄 안의 좌우 관계를 보며, 화면의 절대 좌표는 고정하지 않는다.
//! 측정 2026-12-26, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! weekly_work_plan.hwpx: 전체 21쪽(한글 2020 인쇄본과 같음, 수정 전 rhwp 22쪽).
//!   4·5·9·10쪽 Native 100.00·99.98·100.00·100.00 / fresh WASM 100.00·99.94·99.97·100.00, 전쪽 최저 99.17 / 99.17(2쪽).
//! 증거: mydocs/pr/assets/issue_1264_stored_inline_table_row/
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;
use std::path::PathBuf;

const SAMPLE: &str = "samples/docs1264/weekly_work_plan.hwpx";

/// 글과 한 줄을 나눠 쓰는 「전북행복교육 핵심정책」 표가 있는 쪽(0부터).
const MIXED_ROW_PAGES: [u32; 4] = [3, 4, 8, 9];

fn load() -> DocumentCore {
    let bytes =
        std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).expect(SAMPLE);
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn collect<'a>(
    node: &'a RenderNode,
    pick: &dyn Fn(&RenderNode) -> bool,
    out: &mut Vec<&'a RenderNode>,
) {
    if pick(node) {
        out.push(node);
    }
    for child in &node.children {
        collect(child, pick, out);
    }
}

fn find<'a>(root: &'a RenderNode, pick: &dyn Fn(&RenderNode) -> bool) -> Vec<&'a RenderNode> {
    let mut out = Vec::new();
    collect(root, pick, &mut out);
    out
}

/// 본문 문단의 첫 줄 노드.
fn first_line(root: &RenderNode, para: usize) -> Option<&RenderNode> {
    find(root, &|node| {
        matches!(&node.node_type, RenderNodeType::TextLine(line)
            if line.section_index == Some(0)
                && line.para_index == Some(para)
                && line.line_index == Some(0))
    })
    .into_iter()
    .next()
}

fn body_table(root: &RenderNode, para: usize) -> Option<&RenderNode> {
    find(root, &|node| {
        matches!(&node.node_type, RenderNodeType::Table(table)
            if table.section_index == Some(0) && table.para_index == Some(para))
    })
    .into_iter()
    .next()
}

/// 표와 글이 저장 줄 하나를 나눠 쓰는 문단.
fn mixed_rows(core: &DocumentCore) -> Vec<usize> {
    core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .filter(|(_, paragraph)| {
            paragraph.line_segs.len() == 1
                && !paragraph.text.trim().is_empty()
                && paragraph.controls.iter().any(|control| {
                    matches!(control, Control::Table(table)
                        if table.common.treat_as_char && !table.common.flow_with_text)
                })
        })
        .map(|(index, _)| index)
        .collect()
}

/// 표와 글이 나눠 쓴 줄은 한 번만 전진해, 그 뒤 문단의 첫 줄이 저장 위치에 놓인다.
///
/// 관계: 같은 쪽에서 (줄 위끝 − 단 위끝) = 원본 저장 vpos. 기대값은 원본 저장값이고 구현의
/// 계산값이 아니다.
fn check_stored_positions(core: &DocumentCore, source: &str) {
    assert_eq!(core.page_count(), 21, "{source}: 한글 2020 인쇄본의 쪽수");
    let paragraphs = &core.document().sections[0].paragraphs;
    let rows = mixed_rows(core);
    for page in MIXED_ROW_PAGES {
        let tree = core.build_page_render_tree(page).expect("쪽");
        let column_top = find(&tree.root, &|node| {
            matches!(node.node_type, RenderNodeType::Column(_))
        })[0]
            .bbox
            .y;
        let first_row = rows
            .iter()
            .copied()
            .find(|&para| body_table(&tree.root, para).is_some())
            .expect("이 쪽의 혼합 줄");

        let mut checked = 0;
        for (index, paragraph) in paragraphs.iter().enumerate().skip(first_row + 1) {
            if paragraph.text.trim().is_empty() || !paragraph.controls.is_empty() {
                continue;
            }
            let Some(line) = first_line(&tree.root, index) else {
                break;
            };
            let expected = rhwp::renderer::hwpunit_to_px(paragraph.line_segs[0].vertical_pos, 96.0);
            let actual = line.bbox.y - column_top;
            assert!(
                (actual - expected).abs() <= 1.0,
                "{source} {}쪽 문단 {index}: actual={actual:.2}px expected={expected:.2}px",
                page + 1
            );
            checked += 1;
        }
        assert!(
            checked >= 3,
            "{source} {}쪽에서 검사한 문단: {checked}",
            page + 1
        );
    }
}

#[test]
fn paragraphs_after_a_mixed_table_row_start_at_their_stored_positions() {
    check_stored_positions(&load(), "원본");
}

/// HWPX 나 HWP 로 저장한 뒤 다시 열어도 같은 줄을 한 번만 전진한다.
#[test]
fn saved_copies_keep_the_mixed_rows_on_one_line() {
    let core = load();
    let hwpx = core.export_hwpx_native().expect("HWPX 저장");
    check_stored_positions(&DocumentCore::from_bytes(&hwpx).expect("HWPX"), "HWPX");
    let hwp = core.export_hwp_with_adapter_snapshot().expect("HWP 저장");
    check_stored_positions(&DocumentCore::from_bytes(&hwp).expect("HWP"), "HWP");
}

/// 표와 글은 같은 줄에 나란히 놓인다. 표는 줄 안에 있고 글을 가리지 않는다.
#[test]
fn a_mixed_row_keeps_the_table_and_its_text_on_one_line() {
    let core = load();
    let rows = mixed_rows(&core);
    let mut checked = 0;
    for page in MIXED_ROW_PAGES {
        let tree = core.build_page_render_tree(page).expect("쪽");
        for &para in &rows {
            let Some(table) = body_table(&tree.root, para) else {
                continue;
            };
            let runs = find(&tree.root, &|node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run)
                    if run.section_index == Some(0)
                        && run.para_index == Some(para)
                        && run.cell_context.is_none()
                        && !run.text.trim().is_empty())
            });
            assert!(!runs.is_empty(), "문단 {para} 의 글");
            // 이 줄의 글은 줄 노드 없이 글 조각으로 바로 그려지므로 조각마다 표와 같은 높이인지 본다.
            for run in runs {
                let overlap = (table.bbox.y + table.bbox.height).min(run.bbox.y + run.bbox.height)
                    - table.bbox.y.max(run.bbox.y);
                assert!(
                    overlap >= 0.8 * run.bbox.height,
                    "{}쪽 문단 {para}: 표와 글이 겹치는 높이 {overlap:.2}px, 글 {:.2}px",
                    page + 1,
                    run.bbox.height
                );
                assert!(
                    run.bbox.x + run.bbox.width <= table.bbox.x + 0.5
                        || run.bbox.x >= table.bbox.x + table.bbox.width - 0.5,
                    "{}쪽 문단 {para}: 글이 표를 가린다",
                    page + 1
                );
            }
            checked += 1;
        }
    }
    assert!(checked >= 6, "검사한 혼합 줄: {checked}");
}
