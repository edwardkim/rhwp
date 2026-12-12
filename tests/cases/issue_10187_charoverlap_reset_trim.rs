//! [#10187] 관계형 회귀 — 글자 겹침(tcps)이 있는 셀 문단도 저장 쪽 경계의 끝 줄간격을
//! 회수해, 걸친 행의 열마다 저장 되감김(vpos 0) 줄에서 다음 쪽을 시작한다.
//!
//! 주석 갱신: 2026-12-11 10:30 KST, 새 파일.
//!
//! 입력: `samples/issue10187/pps_design_eval_guideline_comparison.hwp` — 공개 문서 「조달청
//! 건축설계용역 평가지침」 개정 신·구조문 대비표(HWP 5.0.2.5, 원본 그대로, 1k 오라클 #0771).
//! - 바깥 표(문단 1, 17×3) 행 1 은 2~15쪽에 걸친다. 세 칸의 저장 줄은 쪽마다 vpos 0 으로
//!   되감긴다(열 0·1: 줄 20·41·62…292, 열 2: 19·40·61…291). 이 파일은 2~14쪽(되감김 13개)만 검사한다.
//!   줄 피치 2080HU(줄 1300 + 줄간격 780).
//! - 열 0 문단 23 첫 줄(vpos 41600)은 원문자 ① 글자 겹침 컨트롤을 가진 문단의 쪽 끝 줄이다.
//!   끝 줄간격 10.40px 를 빼야 576.12px 예산에 든다(571.9px). 수정 전에는 회수하지 않아(582.4px)
//!   쪽마다 한 줄씩 밀려 41쪽이 됐다.
//!
//! 독립 기준: `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf` — 한/글 2024
//! 13.0.0.564 Print → Hancom PDF 1.3.0.404, 39쪽. 2~15쪽 각 열의 첫 줄이 저장 되감김 줄과 같다.
//!
//! 측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source = 이 파일을 추가한 커밋의
//! 부모 작업트리, 전체 39쪽 = PDF 39쪽.
//! - Native: 검사 쪽 2~14 최저 91.53(14쪽) — 2=97.88 3=96.70 4=96.86 5=95.79 6=94.55 7=96.86
//!   8=96.59 9=96.74 10=98.65 11=99.17 12=92.93 13=96.88 14=91.53. 전쪽 최저 29.26(23쪽).
//! - fresh WASM: 검사 쪽 2~14 최저 91.58(14쪽) — 2=97.84 3=96.73 4=96.89 5=95.77 6=94.58 7=96.89
//!   8=96.64 9=96.75 10=98.63 11=99.18 12=92.88 13=96.90 14=91.58. 전쪽 최저 29.33(23쪽).
//! - 수정 전(devel a2b3f55d36) Native 41쪽 ≠ PDF 39쪽.
//! - 2~14쪽의 98% 미만은 한/글 2024 가 저장 줄을 다시 접는 줄(#10137 계열)과 원문자 표시 차이,
//!   15~27쪽 90% 미만은 행 2~13 병합 칸 중첩 표 분할(#10189)이다. 15쪽(88.42/88.55)과 전체 쪽수는
//!   90% 선행 조건을 채우지 못해 검사하지 않는다(쪽수 39=39 는 PR 본문의 sweep 으로만 기록).
//! - 2026-12-12 갱신: 15~27쪽은 #10189 수정 뒤 `issue_10189_merged_cell_nested_table_rows.rs` 가
//!   검사한다(직전 파일 커밋 30d8cb620a, 2026-12-11). 이 파일의 검사 범위와 수치는 그대로다.
//! - 증거: `mydocs/pr/assets/issue_10187/` (Native·fresh WASM TSV, 대표 review·overlay).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10187/pps_design_eval_guideline_comparison.hwp";
const TABLE_PARA: usize = 1;
const SPAN_ROW: u16 = 1;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn compact(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

/// 행 1 칸 `col` 의 저장 되감김 줄(첫 줄 제외, vpos 0)이 여는 글자들. 원본 저장값만 읽는다.
fn stored_page_openings(core: &DocumentCore, col: u16) -> Vec<String> {
    let table = core.document().sections[0].paragraphs[TABLE_PARA]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("문단 1 의 표");
    let cell = table
        .cells
        .iter()
        .find(|cell| cell.row == SPAN_ROW && cell.col == col)
        .expect("행 1 칸");
    let mut openings = Vec::new();
    let mut first = true;
    for para in &cell.paragraphs {
        for (index, line) in para.line_segs.iter().enumerate() {
            if !first && line.vertical_pos == 0 {
                let start = para.utf16_pos_to_char_idx(line.text_start);
                let end = para
                    .line_segs
                    .get(index + 1)
                    .map_or(para.text.chars().count(), |next| {
                        para.utf16_pos_to_char_idx(next.text_start)
                    });
                let text: String = para.text.chars().skip(start).take(end - start).collect();
                openings.push(compact(&text).chars().take(8).collect());
            }
            first = false;
        }
    }
    openings
}

/// 쪽 `page` 에서 행 1 칸 `col` 의 첫 글줄 글자.
fn first_line_text(core: &DocumentCore, page: u32, col: u16) -> String {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let cell = nodes
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TableCell(cell)
                if cell.row == SPAN_ROW && cell.col == col)
        })
        .unwrap_or_else(|| panic!("{}쪽 행 1 칸 열 {col}", page + 1));
    let mut inner = Vec::new();
    walk(cell, &mut inner);
    let line = inner
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
        .unwrap_or_else(|| panic!("{}쪽 열 {col} 첫 글줄", page + 1));
    let mut runs = Vec::new();
    walk(line, &mut runs);
    compact(
        &runs
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            })
            .collect::<String>(),
    )
}

/// 2~14쪽: 세 열 모두 저장 되감김 줄에서 쪽을 시작한다(글자 겹침 문단의 쪽 끝 줄 포함).
#[test]
fn every_column_opens_each_page_at_its_stored_reset_line() {
    let core = core();
    for col in 0..3 {
        let openings = stored_page_openings(&core, col);
        assert_eq!(openings.len(), 14, "열 {col} 저장 되감김 수");
        // 마지막 되감김(15쪽)은 90% 선행 조건 밖이다.
        for (offset, expected) in openings.iter().take(13).enumerate() {
            let page = offset as u32 + 1;
            let actual = first_line_text(&core, page, col);
            assert!(
                actual.contains(expected.as_str()) && actual.find(expected.as_str()) <= Some(6),
                "{}쪽 열 {col} 첫 줄 {actual:?} 는 저장 되감김 줄 {expected:?} 로 시작해야 한다",
                page + 1
            );
        }
    }
}
