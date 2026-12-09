//! [#10125] 관계형·고정형 회귀 — 앞 간격이 있는 빈 앵커 자리차지 표 스택에서 저장 사다리가 뒤 문단
//! 첫 줄을 앞 표 바깥 상자 아래끝에 두면, 뒤 표는 host 줄간격 없이 그 아래끝에서 시작한다.
//!
//! 주석 갱신: 2026-12-09 13:10 KST, 새 파일.
//!
//! 입력: `samples/issue10125/41161219_school_mental_health_letter.hwp` — 공개 학교 가정통신문
//! 「학생 마음건강관리 강화 안내」(HWP 5.1.0.0, 한컴오피스 2024 저장, 원본 그대로).
//! - 구역 0 문단 0: 글자 없는 빈 앵커, 앞 간격 200HU, 저장 줄 vpos 200·줄간격 720HU. 문단 기준
//!   세로 오프셋 0 의 2×3 자리차지 표(높이 7500, 바깥 위·아래 여백 141).
//! - 문단 1: 빈 앵커, 앞 간격 200HU, 저장 첫 줄 vpos 7782 = 0 + 141 + 7500 + 141(앞 표 바깥
//!   상자 아래끝). 세로 오프셋 0 의 2×3 자리차지 표(바깥 위 여백 141).
//! - 저장 vpos 는 문단 윗변 + 앞 간격이므로 뒤 문단 윗변은 7582 이다. 오프셋 0 의 뒤 표 바깥
//!   상자가 그 자리에 놓이면 앞 상자와 200HU 겹친다. 자리차지 개체는 서로 겹치지 않는다.
//!
//! 독립 기준: `pdf/issue10125/41161219_school_mental_health_letter-2024.pdf` — 한/글 2024
//! 13.0.0.564 Print → Hancom PDF 1.3.0.404, 1쪽.
//! - 96dpi 표 괘선 행: 앞 표 위 114~115 · 아래 214~215px, 뒤 표 위 218~219 · 머리 아래 256~257 ·
//!   아래 986~987px. 뒤 표 위 괘선 = 앞 표 아래 괘선 + 아래 여백 141 + 위 여백 141(3.76px).
//!
//! 측정: 2026-12-09, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source = 이 파일을 추가한 커밋의
//! 부모 작업트리(base 6907a7264d + 수정), 전체 1쪽 = PDF 1쪽.
//! - Native 1쪽 99.85 (전쪽 최저 99.85), fresh WASM 1쪽 99.86 (전쪽 최저 99.86).
//! - 수정 전(devel 6907a7264d) Native 1쪽 57.95: 뒤 표가 host 줄간격 720HU 만큼 아래(226px).
//! - 증거: `mydocs/pr/assets/issue_10125/` (Native·fresh WASM·base TSV, 1쪽 review·overlay).
//! - 1쪽 양쪽 raw 98% 이상·직접 판독 완료라 뒤 표 위끝을 독립 PDF 좌표 ±2px 로 함께 고정한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10125/41161219_school_mental_health_letter.hwp";
const HANCOM_PAGES: u32 = 1;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

/// 쪽 `page` 의 본문 표 상자(위, 아래) — 구역 0 문단 `para` 의 바깥 표.
fn table_box(core: &DocumentCore, page: u32, para: usize) -> (f64, f64) {
    fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
        out.push(node);
        for child in &node.children {
            walk(child, out);
        }
    }
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    nodes
        .iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::Table(table)
                if table.para_index == Some(para) && table.cell_context.is_none() =>
            {
                Some((node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}쪽 표 pi={para}", page + 1))
}

/// 쪽수와 내용 보존: 두 표와 본문 끝 「대구고등학교장」이 한 쪽에 순서대로 남는다.
#[test]
fn stack_keeps_hancom_page_count_and_content_order() {
    let core = core();
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 2024 Print 쪽수");
    let text = core.extract_page_text_native(0).expect("쪽 글");
    let order = [
        "대구고등학교 가정통신문",
        "학생 마음건강관리 강화 안내",
        "존경하는 학부모님께",
        "대구고등학교장",
    ];
    let mut at = 0;
    for needle in order {
        let found = text[at..]
            .find(needle)
            .unwrap_or_else(|| panic!("1쪽에 「{needle}」가 순서대로 있어야 한다"));
        at += found + needle.len();
    }
}

/// 뒤 표 위끝 = 앞 표 아래끝 + 앞 표 아래 여백 + 뒤 표 위 여백. 뒤 문단 앞 간격만큼 앞 상자와
/// 겹치지도, host 줄간격(720HU)만큼 내려가지도 않는다. 값은 원본 저장 속성이다.
#[test]
fn next_table_starts_at_the_previous_outer_box_bottom() {
    let core = core();
    let (_, first_bottom) = table_box(&core, 0, 0);
    let (second_top, second_bottom) = table_box(&core, 0, 1);
    let expected = first_bottom + hu(141.0) + hu(141.0);
    assert!(
        (second_top - expected).abs() <= 1.0,
        "뒤 표 위끝 {second_top:.2} ≠ 앞 표 아래끝 {first_bottom:.2} + 282HU = {expected:.2}"
    );
    assert!(second_top > first_bottom, "뒤 표는 앞 표와 겹치지 않는다");
    assert!(second_bottom > second_top, "뒤 표 상자");
}

/// 1쪽 Native·fresh WASM raw 98% 이상·직접 판독 완료 쪽의 독립 PDF 좌표(96dpi 괘선 행 218,
/// 아래 괘선 986, ±2px).
#[test]
fn next_table_rules_match_hancom_print() {
    let core = core();
    let (second_top, second_bottom) = table_box(&core, 0, 1);
    assert!(
        (second_top - 218.5).abs() <= 2.0,
        "뒤 표 위 괘선 {second_top:.2}, PDF 218~219px"
    );
    assert!(
        (second_bottom - 987.0).abs() <= 2.0,
        "뒤 표 아래 괘선 {second_bottom:.2}, PDF 986~987px"
    );
}
