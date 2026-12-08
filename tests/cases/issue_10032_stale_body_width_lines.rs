//! 관계형·고정형 — [#10032] 여백을 바꾸기 전 본문 폭으로 저장된 문단 줄은 현재 문단 상자 폭으로
//! 다시 나누고 옛 쪽 경계를 따르지 않는다. 문단의 쪽 소속·첫 줄 나눔 관계와 독립 Print 쪽수(고정형)를 검사한다.
//! 주석 갱신: 2026-12-07 22:30 KST(+0900) (새 파일)
//!
//! 입력: `samples/issue10032/stale_body_width_lines.hwp` — 공개 문서 「진도보고서 2」(지식재산처,
//! HWP 5.0.0.6, 마지막 저장 프로그램 5.7.6.3030) 원본 그대로. 용지 210mm·좌우 여백 20mm 라 본문 폭은
//! 48188HU 이고, 문단 0~50 의 저장 줄 폭도 48188HU 다. 문단 51~141(개체 없는 글 문단 91개)은 모든
//! 저장 줄 폭이 42520HU(좌우 여백 30mm 일 때의 본문 폭)이며 문단 53 의 다섯째 줄에 그 폭 배치의
//! 쪽 경계(vpos 0)가 있다. 구역에 글 옆 개체(비-TAC 어울림·Tight·Through)는 없다.
//!
//! 기준: `pdf/issue10032/stale_body_width_lines-2020.pdf` — 위 입력의 한/글 2020(11.0.0.9172)
//! Hancom PDF Print, 14쪽. 같은 입력의 한/글 2024(13.0.0.4225) Print 도 14쪽이다. 6쪽은 「(2) 개선안」
//! (문단 51)부터 「바. 국제특허분쟁 전문 변리사 확보」(문단 56)와 「(1) 의의」(문단 57)까지 담고,
//! 문단 53 첫 줄은 「… 자체적으로 분쟁에」까지다(저장 둘째 줄은 38번째 글자 「자체적으」 뒤에서 시작).
//!
//! 측정: 2026-12-07, `scripts/visual_sweep.py --silhouette-only --dpi 96`(색상 경계 보정 전 2px 이웃 raw
//! 실루엣), 글꼴 `~/Library/Fonts`. 전체 14쪽(한/글 2020 Print 14쪽과 같음).
//! - Native(head `75394bc79c`): 전쪽 최저 99.08%(11쪽), 6쪽 100.00%
//! - fresh WASM(같은 head): 전쪽 최저 99.17%(11쪽), 6쪽 100.00%
//! - 수정 전 Native(base `19e2784cb0`): 15쪽 — 전체 쪽수 불일치, 6쪽 47.29%
//!
//! 증거: `mydocs/pr/assets/issue_10032/{native,wasm}/stale_body_width_lines_silhouette.tsv` 와 같은
//! 폴더의 6쪽 review·overlay PNG, `mydocs/pr/assets/issue_10032/base-native/` 의 수정 전 6쪽 review PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use std::collections::BTreeMap;

const FIXTURE: &str = "samples/issue10032/stale_body_width_lines.hwp";
/// 한/글 2020·2024 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 14;

fn core() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("fixture 를 연다")
}

fn collect_lines(node: &RenderNode, page: u32, out: &mut BTreeMap<usize, Vec<(u32, u32)>>) {
    if let RenderNodeType::TextLine(line) = &node.node_type {
        if let (Some(0), Some(para), Some(index)) =
            (line.section_index, line.para_index, line.line_index)
        {
            out.entry(para).or_default().push((page, index));
        }
    }
    for child in &node.children {
        collect_lines(child, page, out);
    }
}

/// 문단별로 그려진 (쪽, 줄 번호) 목록.
fn painted_lines(core: &DocumentCore) -> BTreeMap<usize, Vec<(u32, u32)>> {
    let mut out = BTreeMap::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
        collect_lines(&tree.root, page, &mut out);
    }
    for lines in out.values_mut() {
        lines.sort_unstable();
        lines.dedup();
    }
    out
}

fn pages_of(lines: &BTreeMap<usize, Vec<(u32, u32)>>, para: usize) -> Vec<u32> {
    let mut pages: Vec<u32> = lines
        .get(&para)
        .unwrap_or_else(|| panic!("문단 {para} 가 그려지지 않았다"))
        .iter()
        .map(|(page, _)| *page)
        .collect();
    pages.dedup();
    pages
}

/// 원본에 저장된 문단 50 의 줄 수(`rhwp dump` ls[0..3], 폭 48188HU = 현재 본문 폭).
const STORED_LINES_OF_PARAGRAPH_50: usize = 4;
/// 원본에 저장된 문단 53 둘째 줄의 시작 글자 위치(`rhwp dump` ls[1] ts=38, 폭 42520HU).
const STORED_SECOND_LINE_START_OF_PARAGRAPH_53: usize = 38;

fn collect_first_line(node: &RenderNode, para: usize, out: &mut Vec<String>) {
    if let RenderNodeType::TextLine(line) = &node.node_type {
        if line.section_index == Some(0)
            && line.para_index == Some(para)
            && line.line_index == Some(0)
        {
            for child in &node.children {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    out.push(run.text.clone());
                }
            }
        }
    }
    for child in &node.children {
        collect_first_line(child, para, out);
    }
}

/// 문단 `para` 의 첫 줄에 그린 글자.
fn first_line_text(core: &DocumentCore, para: usize) -> String {
    let mut out = Vec::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
        collect_first_line(&tree.root, para, &mut out);
        if !out.is_empty() {
            break;
        }
    }
    assert!(!out.is_empty(), "문단 {para} 첫 줄이 그려지지 않았다");
    out.concat()
}

#[test]
fn page_count_matches_independent_print() {
    assert_eq!(core().page_count(), PRINT_PAGE_COUNT);
}

#[test]
fn stale_width_paragraphs_do_not_follow_the_old_page_break() {
    let core = core();
    let lines = painted_lines(&core);
    let heading = pages_of(&lines, 51);
    assert_eq!(heading.len(), 1, "「(2) 개선안」은 한 쪽에 있다");
    // 옛 폭 배치의 쪽 경계(문단 53 다섯째 줄)를 따르지 않는다.
    for para in 52..=57 {
        assert_eq!(
            pages_of(&lines, para),
            heading,
            "문단 {para} 는 「(2) 개선안」과 같은 쪽에 있다(한/글 Print 6쪽)"
        );
    }
    assert!(
        pages_of(&lines, 58)[0] > heading[0],
        "「(1) 의의」 뒤 문단은 다음 쪽에서 시작한다"
    );
}

#[test]
fn stale_width_lines_rewrap_at_the_current_box() {
    // 문단 53 의 저장 둘째 줄은 옛 폭(42520HU)에서 38번째 글자(「자체적으」 뒤)에서 시작한다.
    // 한/글 Print 는 넓은 현재 상자(48188HU)에서 첫 줄을 「… 자체적으로 분쟁에」까지 담는다.
    let core = core();
    let first_line = first_line_text(&core, 53);
    let chars = first_line.chars().filter(|c| !c.is_control()).count();
    assert!(
        chars > STORED_SECOND_LINE_START_OF_PARAGRAPH_53,
        "문단 53 첫 줄은 옛 폭의 줄 나눔(글자 {STORED_SECOND_LINE_START_OF_PARAGRAPH_53})보다 \
         많이 담는다: {chars}자 「{first_line}」"
    );
    assert!(first_line.contains("자체적으로"), "「{first_line}」");
}

#[test]
fn lines_stored_at_the_current_width_are_kept() {
    // 반례: 저장 줄 폭이 현재 본문 폭(48188HU)과 같은 문단(50)은 저장 줄 나눔을 그대로 쓴다.
    let core = core();
    let lines = painted_lines(&core);
    assert_eq!(lines[&50].len(), STORED_LINES_OF_PARAGRAPH_50);
}
