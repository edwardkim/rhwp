//! [#10157] 관계형·고정형 회귀 — 문단 세로 정렬(HWP 5.0 표 44)이 위·가운데·아래쪽인 글자 줄의 저장
//! 기준선은 정렬점이다. 글자 기준선은 위쪽 = 정렬점 + 글꼴 어센트, 가운데 = 정렬점 + 0.35em,
//! 아래쪽 = 정렬점 − 글꼴 디센트에 놓는다.
//!
//! 주석 갱신: 2026-12-10 13:10 KST, 새 파일.
//!
//! 입력 1: `samples/issue10157/kids_cover_viii.hwpx` — 공공 보고서 「2022년 어린이집 이용자 만족도
//! 조사 결과보고서」(HWP, 315쪽)의 289쪽(Ⅷ 장 표지) 축소본. `rhwp extract-pages` 발췌를 HWPX 로
//! 저장한 뒤 그 장 표지 구역 하나만 남기고, 글 뒤 배경 무늬 그림(비트맵 표본화 차이, 이 수정과 무관)을
//! 지웠다. 제목 표: 0행 「Ⅷ」 KoPub바탕체 Bold 80px, 아래쪽 정렬, 저장 줄 th=bl=6000;
//! 1행 「정책적 시사점」 KoPub돋움체 Bold 34.67px, 가운데 정렬, 저장 줄 th=2600·bl=1300.
//!
//! 입력 2·3: 입력 1 에서 문단 모양의 세로 정렬과 글꼴 이름만 바꾼 변형(저장 줄은 그대로).
//! - `kids_cover_viii_kopub_top.hwpx`: 0행만 위쪽 정렬.
//! - `kids_cover_viii_hcr_top_bottom.hwpx`: KoPub Bold 두 face 를 함초롬바탕·함초롬돋움으로 바꾸고
//!   0행 위쪽·1행 아래쪽 정렬.
//!
//! 독립 기준: MCP engine 2020(Hwp 2020 11.0.0.9172) Hancom PDF Print — 같은 이름의
//! `pdf/issue10157/*-hancom2020.pdf`(각 1쪽, 498×725pt). 글자 원점(96dpi):
//! 원본 「Ⅷ」 176.80·「정」 255.77, KoPub 위쪽 「Ⅷ」 264.73, 함초롬 위쪽 「Ⅷ」 282.31·아래쪽 「정」 235.63.
//! 수정 전 rhwp 는 정렬과 글꼴에 관계없이 「Ⅷ」 184.83·「정」 254.15 였다.
//!
//! 측정: 2026-12-10, `scripts/visual_sweep.py --silhouette-only --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source = 이 파일을 추가한 커밋.
//! - 세 입력 모두 1쪽(= PDF 1쪽): Native 100.00, fresh WASM 100.00 (전쪽 최저 동일).
//! - 증거: `mydocs/pr/assets/issue_10157/` (Native·fresh WASM TSV, review·overlay PNG).
//! - 세 쪽 모두 Native·fresh WASM raw 98% 이상·직접 판독 완료라 기준선을 독립 PDF 글자 원점 ±2px 로
//!   고정한다. 정렬을 바꾼 두 변형과의 차이는 글꼴 어센트·디센트·0.35em 의 관계로 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const ORIGINAL: &str = "samples/issue10157/kids_cover_viii.hwpx";
const KOPUB_TOP: &str = "samples/issue10157/kids_cover_viii_kopub_top.hwpx";
const HCR_TOP_BOTTOM: &str = "samples/issue10157/kids_cover_viii_hcr_top_bottom.hwpx";
const COVER_PAGE: u32 = 0;

/// 장 표지 쪽의 「Ⅷ」(0행)과 「정책적 시사점」(1행) 글자 기준선.
fn cover_baselines(sample: &str) -> (f64, f64) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {sample}: {e:?}"));
    assert_eq!(core.page_count(), 1, "{sample} 쪽수 = 한컴 Print 1쪽");
    let tree = core
        .build_page_render_tree(COVER_PAGE)
        .expect("장 표지 렌더 트리");
    fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
        out.push(node);
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut all = Vec::new();
    walk(&tree.root, &mut all);
    let baseline_of = |prefix: &str| {
        all.iter()
            .find_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) if run.text.starts_with(prefix) => {
                    Some(node.bbox.y + run.baseline)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{sample}: 「{prefix}」 글 조각"))
    };
    // 위쪽 정렬 변형은 한컴에서도 「Ⅷ」이 1행 제목보다 아래에 놓인다. 위치 관계는 각 검사가 본다.
    (baseline_of("V"), baseline_of("정책적"))
}

fn assert_near(label: &str, actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{label}: rhwp {actual:.2}, 기대 {expected:.2} (±{tolerance})"
    );
}

/// 원본: 아래쪽 정렬 「Ⅷ」은 정렬점(글자 높이)에서 KoPub 디센트 0.25em 위,
/// 가운데 정렬 「정책적 시사점」은 정렬점(글자 높이/2)에서 0.35em 아래.
#[test]
fn original_cover_bottom_and_center_match_hancom_print() {
    let (numeral, title) = cover_baselines(ORIGINAL);
    assert_near("원본 「Ⅷ」(아래쪽)", numeral, 176.80, 2.0);
    assert_near("원본 「정책적」(가운데)", title, 255.77, 2.0);
}

/// 같은 저장 줄에서 정렬만 아래쪽 → 위쪽으로 바꾸면 글자 기준선은 글꼴의 어센트+디센트
/// (KoPub 0.85+0.25em = 88px)만큼 내려가고 다른 행은 그대로다.
#[test]
fn kopub_top_alignment_moves_by_font_height() {
    let (bottom_numeral, center_title) = cover_baselines(ORIGINAL);
    let (top_numeral, same_title) = cover_baselines(KOPUB_TOP);
    assert_near("KoPub 위쪽 「Ⅷ」", top_numeral, 264.73, 2.0);
    assert_near(
        "위쪽 − 아래쪽 = (0.85+0.25)×80",
        top_numeral - bottom_numeral,
        1.10 * 80.0,
        0.5,
    );
    assert_near("가운데 행은 불변", same_title, center_title, 0.01);
}

/// 함초롬 글꼴은 자기 어센트(1.07em)·디센트(0.23em)를 쓴다. 가운데 정렬점 보정 0.35em 은
/// 글꼴과 무관하므로 가운데 → 아래쪽 차이는 (0.35+0.23)em 이다.
#[test]
fn hcr_top_and_bottom_use_font_ascent_and_descent() {
    let (_, center_title) = cover_baselines(ORIGINAL);
    let (top_numeral, bottom_title) = cover_baselines(HCR_TOP_BOTTOM);
    assert_near("함초롬 위쪽 「Ⅷ」", top_numeral, 282.31, 2.0);
    assert_near("함초롬 아래쪽 「정책적」", bottom_title, 235.63, 2.0);
    let size = 2600.0 / 75.0;
    assert_near(
        "가운데 − 아래쪽 = (0.35+0.23)×34.67",
        center_title - bottom_title,
        0.58 * size,
        0.5,
    );
}
