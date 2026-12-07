//! 관계형·고정형. [#9960] HWPX TAC 표의 세로 가운데 정렬 칸은 저장 흐름의 마지막 줄 끝으로 정렬한다.
//! 주석 갱신: 2026-12-07 09:23 KST (Asia/Seoul)
//!
//! 입력: `samples/issue9960/education_cost_support_plan.hwpx` — 공개 교육청 첨부
//! 「2026학년도 초중고 학생 교육비 지원 계획」(HWPX, 12쪽). 기준 PDF:
//! `pdf/issue9960/education_cost_support_plan-2020.pdf`(한/글 2020 11.0.0.9172 Print, 12쪽).
//! - 9쪽 맨 위 `< 학교장 추천 교육비 지원 제도 개요 >` 상자(문단 87, 3×3 TAC 표)의 아래 칸(r2 c0)은
//!   세로 가운데 정렬이다. 칸 안 중첩 표 줄(vpos 30800, lh 4426, ls −2826)이 마지막 빈 줄
//!   (vpos 32700, lh 1200)과 겹쳐 그 아래로 뻗는다. 저장 줄 `vpos+lh` 최댓값은 35226HU,
//!   흐름의 마지막 줄 끝은 33900HU다. 한/글 Print 는 후자로 정렬한다 — 첫 줄 윗변 =
//!   칸 안 윗변 + (칸 안 높이 − 33900HU)/2 + 첫 줄 vpos 300HU.
//!   수정 전 rhwp 는 최댓값으로 정렬해 칸 내용 전체를 (35226 − 33900)/2 = 663HU(8.8px) 위에 그렸다.
//! - 반례 범위: 음수 줄간격 줄이 없으면 마지막 줄 끝이 곧 최댓값이라 정렬이 바뀌지 않는다.
//!   vpos 가 되감긴 사다리는 마지막 줄이 흐름 끝이 아니라 종전 최댓값을 쓴다.
//! - 전체 쪽수: 한/글 12쪽, rhwp 12쪽(수정 전후 같음).
//!
//! 측정(2026-12-07, source b6779ba79f): `scripts/visual_sweep.py --silhouette-only --dpi 96
//! --compat 2022`, `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 고정형은 쪽수(12)뿐이며, 정렬 검사는 칸 상자·저장 줄 메트릭으로 계산한 관계다.
//! - 교육비 지원 계획(12쪽, 한/글 2020 Print 12쪽): 대상 9쪽 Native 99.83 / fresh WASM 99.81
//!   (수정 전 65.81). 전쪽 최저 Native 99.46(4쪽) / WASM 99.38(4쪽), 98% 미만 0쪽.
//!   증거: `mydocs/pr/assets/issue_9960/{native,wasm}/education_cost_support_plan_silhouette.tsv`.
//! - 반례 kps-ai(`samples/kps-ai.hwp`, 77쪽, 기준 `pdf/issue9960/kps-ai-2020.pdf` 한/글 2020
//!   11.0.0.9172 Print 77쪽): 60쪽 Native 100.00 / fresh WASM 100.00(수정 전후 같음).
//!   증거: `mydocs/pr/assets/issue_9960/{native,wasm}/kps-ai_p60_silhouette.tsv`.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::{Table, VerticalAlign};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

const PLAN: &str = "samples/issue9960/education_cost_support_plan.hwpx";
const BOX_PARA: usize = 87;
const PX_PER_HU: f64 = 96.0 / 7200.0;
const TOLERANCE_PX: f64 = 0.5;
const KPS: &str = "samples/kps-ai.hwp";
const KPS_FORM_PARA: usize = 567;

fn open(path: &str) -> DocumentCore {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let bytes = std::fs::read(&full).unwrap_or_else(|e| panic!("fixture 누락 {path}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("문서 열기")
}

fn px(hu: i32) -> f64 {
    f64::from(hu) * PX_PER_HU
}

/// 대상 표의 칸 상자, 그 칸 안 글줄·그림 상자, 칸 안 중첩 표 상자.
#[derive(Default)]
struct BoxCell {
    cell: Option<BoundingBox>,
    lines: Vec<BoundingBox>,
    images: Vec<BoundingBox>,
    nested: Vec<BoundingBox>,
}

/// 찾을 표(구역 0 의 문단 번호)와 칸(행, 열).
#[derive(Clone, Copy)]
struct Target {
    para: usize,
    row: u16,
    col: u16,
}

fn walk(node: &RenderNode, target: Target, in_box: bool, in_cell: bool, out: &mut BoxCell) {
    let mut in_box = in_box;
    let mut in_cell = in_cell;
    match &node.node_type {
        // 칸 안 중첩 표는 상자만 기록한다. 그 안 글줄은 칸 흐름의 줄이 아니다.
        RenderNodeType::Table(_) if in_cell => {
            out.nested.push(node.bbox);
            return;
        }
        RenderNodeType::Table(table) if !in_box => {
            in_box = table.section_index == Some(0) && table.para_index == Some(target.para);
        }
        RenderNodeType::TableCell(cell)
            if in_box && !in_cell && cell.row == target.row && cell.col == target.col =>
        {
            out.cell = Some(node.bbox);
            in_cell = true;
        }
        RenderNodeType::TextLine(_) if in_cell => out.lines.push(node.bbox),
        RenderNodeType::Image(_) if in_cell => out.images.push(node.bbox),
        _ => {}
    }
    for child in &node.children {
        walk(child, target, in_box, in_cell, out);
    }
}

fn para_table(core: &DocumentCore, para: usize) -> &Table {
    core.document().sections[0].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("문단의 표")
}

fn cell_on_page(core: &DocumentCore, target: Target) -> BoxCell {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("쪽 render tree");
            let mut out = BoxCell::default();
            walk(&tree.root, target, false, false, &mut out);
            out
        })
        .find(|found| found.cell.is_some())
        .expect("대상 칸이 있는 쪽")
}

#[test]
fn plan_page_count_matches_hancom_print() {
    assert_eq!(open(PLAN).page_count(), 12, "한/글 2020 Print 는 12쪽");
}

#[test]
fn centered_cell_aligns_stored_flow_end_not_overhanging_nested_line() {
    let core = open(PLAN);
    let table = para_table(&core, BOX_PARA);
    let cell = table
        .cells
        .iter()
        .find(|cell| cell.row == 2 && cell.col == 0)
        .expect("r2 c0 칸");
    assert_eq!(
        cell.vertical_align,
        VerticalAlign::Center,
        "세로 가운데 정렬 칸"
    );

    let segs: Vec<_> = cell
        .paragraphs
        .iter()
        .flat_map(|p| p.line_segs.iter())
        .collect();
    let first_vpos = segs.first().expect("첫 저장 줄").vertical_pos;
    let last = segs.last().expect("마지막 저장 줄");
    let flow_end = last.vertical_pos + last.line_height;
    let overhang_end = segs
        .iter()
        .map(|seg| seg.vertical_pos + seg.line_height)
        .max()
        .expect("저장 줄");
    // 입력 형상: 앞 줄(중첩 표 줄)이 마지막 줄 끝보다 아래로 뻗고, vpos 는 단조 증가한다.
    assert!(
        overhang_end > flow_end,
        "중첩 표 줄이 마지막 줄 끝 아래로 뻗는 형상"
    );
    assert!(
        segs.windows(2)
            .all(|w| w[1].vertical_pos >= w[0].vertical_pos),
        "되감김 없는 저장 사다리"
    );

    let found = cell_on_page(
        &core,
        Target {
            para: BOX_PARA,
            row: 2,
            col: 0,
        },
    );
    let cell_box = found.cell.expect("칸 상자");
    let inner_top = cell_box.y + px(i32::from(cell.padding.top));
    let inner_h =
        cell_box.height - px(i32::from(cell.padding.top) + i32::from(cell.padding.bottom));
    let first_top = found
        .lines
        .iter()
        .map(|line| line.y)
        .fold(f64::INFINITY, f64::min);
    let expected = inner_top + (inner_h - px(flow_end)) / 2.0 + px(first_vpos);
    let overhang_aligned = inner_top + (inner_h - px(overhang_end)) / 2.0 + px(first_vpos);
    assert!(
        (first_top - expected).abs() <= TOLERANCE_PX,
        "첫 줄 윗변 {first_top:.2} ≠ 흐름 끝 정렬 {expected:.2} (최댓값 정렬이면 {overhang_aligned:.2})"
    );

    // 중첩 표는 칸 안에 남고, 칸 흐름의 마지막 글줄은 중첩 표 위에서 시작한다.
    let nested = found.nested.first().expect("칸 안 중첩 표");
    assert!(nested.y >= first_top, "중첩 표가 첫 줄 아래");
    assert!(
        nested.y + nested.height <= cell_box.y + cell_box.height + TOLERANCE_PX,
        "중첩 표 아래끝이 칸 안"
    );
}

/// 반례: 칸 끝 빈 줄에 붙은 저장 그림 프레임은 줄이 아니라 개체 점유다. 정렬 높이는
/// 마지막 줄 끝이 아니라 그림 아래끝까지이며, 수정 전과 같다(kps-ai 60쪽 base 100.00%).
#[test]
fn centered_cell_keeps_saved_picture_frame_in_alignment_height() {
    let core = open(KPS);
    let table = para_table(&core, KPS_FORM_PARA);
    let cell = table
        .cells
        .iter()
        .find(|cell| cell.row == 0 && cell.col == 0)
        .expect("r0 c0 칸");
    assert_eq!(
        cell.vertical_align,
        VerticalAlign::Center,
        "세로 가운데 정렬 칸"
    );

    let segs: Vec<_> = cell
        .paragraphs
        .iter()
        .flat_map(|p| p.line_segs.iter())
        .collect();
    let last = segs.last().expect("마지막 저장 줄");
    let flow_end = last.vertical_pos + last.line_height;
    let anchor = cell.paragraphs.last().expect("마지막 문단");
    let picture = anchor
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Picture(picture) => Some(picture),
            _ => None,
        })
        .expect("마지막 빈 줄의 그림");
    let picture_top = anchor.line_segs[0].vertical_pos + picture.common.vertical_offset as i32;
    let picture_end = picture_top + picture.common.height as i32;
    // 입력 형상: 그림 아래끝이 마지막 줄 끝보다 아래, 줄은 되감김 없이 단조 증가한다.
    assert!(
        picture_end > flow_end,
        "그림이 마지막 줄 끝 아래로 뻗는 형상"
    );
    assert!(
        segs.windows(2)
            .all(|w| w[1].vertical_pos >= w[0].vertical_pos),
        "되감김 없는 저장 사다리"
    );

    let found = cell_on_page(
        &core,
        Target {
            para: KPS_FORM_PARA,
            row: 0,
            col: 0,
        },
    );
    let cell_box = found.cell.expect("칸 상자");
    let inner_top = cell_box.y + px(i32::from(cell.padding.top));
    let inner_h =
        cell_box.height - px(i32::from(cell.padding.top) + i32::from(cell.padding.bottom));
    let image = found.images.first().expect("칸 안 그림");
    let offset = (inner_h - px(picture_end)) / 2.0;
    let expected = inner_top + offset + px(picture_top);
    let flow_end_aligned = inner_top + (inner_h - px(flow_end)) / 2.0 + px(picture_top);
    assert!(
        (image.y - expected).abs() <= TOLERANCE_PX,
        "그림 윗변 {:.2} ≠ 그림 끝 정렬 {expected:.2} (마지막 줄 끝 정렬이면 {flow_end_aligned:.2})",
        image.y
    );
    assert!(
        image.y + image.height <= cell_box.y + cell_box.height + TOLERANCE_PX,
        "그림 아래끝이 칸 안"
    );
}
