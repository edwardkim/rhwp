//! 고정형 — 한글·영문 슬롯이 서로 다른 TrueType 글꼴인 글자 모양에서 한/글은 ASCII 구두점을 영문
//! 슬롯 글꼴로 찍는다(영문 글꼴에 한글이 있어도). 제목 줄의 시작 x 와 줄 폭을 한/글 Print 값에 고정한다.
//! 주석 갱신: 2026-12-02T12:36:09+09:00 (처음 작성)
//!
//! 입력: `samples/issue8684/bookmark_led_wide_table.hwpx` 2쪽 제목 「물 품 검 사 (수) 내 역 서」.
//! 글자 모양 29: 24pt, 한글 HY헤드라인M, 영문 HY견고딕(둘 다 TTF), 자간 0, 장평 100.
//! 기준: `pdf/issue8684/bookmark_led_wide_table-2020.pdf` — 한/글 2020 11.0.0.9172 Hancom PDF Print, 2쪽.
//! PDF 글자 원점(pypdfium2 `FPDFText_GetCharOrigin`, 96 DPI 환산): 「물」 199.89px, 「(」 391.79px,
//! 「수」 406.50px, 「)」 438.48px, 「서」 564.97px. 괄호는 H2gtrE(HY견고딕)로 찍혀 14.71px(0.46em)씩
//! 전진한다. HY헤드라인M 의 괄호 전진은 0.291em(9.31px)이라 수정 전 rhwp 는 제목을 10.4px 좁게 잡아
//! 가운데 정렬한 줄 시작이 5.5px 오른쪽이었다.
//!
//! 측정: 2026-12-02, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent, 96 DPI,
//! compat 2022, 전체 2쪽 = 한/글 2쪽. 측정 소스는 `b6c5524603` 위의 이 변경(커밋 전 작업 트리).
//! - Native: 2쪽 100.00 (전 2쪽 최저 100.00). 수정 전 2쪽 94.19.
//! - fresh WASM: 2쪽 100.00 (전 2쪽 최저 99.97, 1쪽).
//! - 2쪽 제목·표 괘선·글줄은 한/글 Print 와 겹친다(같은 배율로 확대 판독).
//! - 정식 증거: `mydocs/pr/assets/issue_8684/{native,wasm}/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue8684/bookmark_led_wide_table.hwpx";
const HANCOM_PAGES: u32 = 2;
/// 한/글 Print 의 「물」 원점 x.
const HANCOM_TITLE_LEFT_PX: f64 = 199.89;
/// 한/글 Print 의 「물」 원점 ~ 「서」 원점 + 1em(32px).
const HANCOM_TITLE_WIDTH_PX: f64 = 564.97 + 32.0 - 199.89;

fn collect_runs<'a>(node: &'a RenderNode, out: &mut Vec<(&'a RenderNode, &'a str)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push((node, run.text.as_str()));
    }
    for child in &node.children {
        collect_runs(child, out);
    }
}

fn title_line(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let mut runs = Vec::new();
        collect_runs(node, &mut runs);
        let text: String = runs.iter().map(|(_, text)| *text).collect();
        return text.contains("내 역 서").then_some(node);
    }
    node.children.iter().find_map(title_line)
}

#[test]
fn ascii_punctuation_between_distinct_truetype_slots_uses_the_latin_face_advance() {
    let bytes = std::fs::read(FIXTURE).expect("fixture");
    let mut core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    let tree = core.build_page_render_tree(1).expect("2쪽");
    let line = title_line(&tree.root).expect("2쪽 제목 줄");
    let mut runs = Vec::new();
    collect_runs(line, &mut runs);
    let visible: Vec<_> = runs
        .iter()
        .filter(|(_, text)| !text.trim().is_empty())
        .collect();
    let text: String = runs.iter().map(|(_, text)| *text).collect();
    assert_eq!(text.trim_end(), "물 품 검 사 (수) 내 역 서", "제목 글");
    let left = visible.first().expect("제목 글자").0.bbox.x;
    let last = visible.last().expect("제목 글자").0;
    let width = last.bbox.x + last.bbox.width - left;
    assert!(
        (left - HANCOM_TITLE_LEFT_PX).abs() <= 2.0,
        "제목 시작 x {left:.2}px = 한/글 {HANCOM_TITLE_LEFT_PX:.2}px (±2)"
    );
    assert!(
        (width - HANCOM_TITLE_WIDTH_PX).abs() <= 2.0,
        "제목 폭 {width:.2}px = 한/글 {HANCOM_TITLE_WIDTH_PX:.2}px (±2), 괄호는 영문 슬롯 전진"
    );
}
