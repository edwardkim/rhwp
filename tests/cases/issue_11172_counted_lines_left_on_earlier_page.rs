//! 관계형(쪽별 첫 글줄의 소속, 줄의 순서와 보존) — 앞 쪽에 놓인 줄까지 센 저장 위치(#11172).
//! 주석 갱신: 2026-12-30 17:15 KST
//!
//! 측정일 2026-12-30, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 4eecc36cee 의 Native 다. 쪽수는 한컴과 같은 14쪽이다.
//!
//! - `samples/issue11172/drone_roadmap_briefing.hwp`(14쪽, 공개 보도자료 속기록)
//!   ↔ `pdf/issue11172/drone_roadmap_briefing-2020.pdf`:
//!   7~14쪽 수정 전 90.44 42.96 43.16 47.82 54.36 56.97 54.49 52.11,
//!   수정 후 Native 99.83 99.81 99.71 99.82 99.87 99.87 99.86 98.93,
//!   fresh WASM 99.82 99.81 99.83 99.82 99.86 99.86 99.85 98.84.
//!   전쪽 최저는 Native 98.93, fresh WASM 98.84
//!
//! 증거: `mydocs/pr/assets/issue_11172/{devel,native,wasm}/*_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 한컴 인쇄본의 7~14쪽 첫 글줄(공백 제외).
const PRINTED_FIRST_LINES: [(u32, &str); 8] = [
    (7, "효과를기대하고있습니다."),
    (8, "에드론전기충전시설설치근거에관한내용입니다."),
    (9, "그다음에참고7은16페이지는관련법령,"),
    (10, "설법에전파법의차단근거를마련하는내용입니다."),
    (11, "그래서그런내용과그다음에말씀드린대로"),
    (12, "대해서할수있는서포트차원의어떤그런것에서"),
    (13, "에서는아무래도안전이더중요하니까는"),
    (14, "본계획을마련했기때문에그런자료를통해서"),
];

/// 세 줄이 60000, 62400, 64800 에 저장된 문단. 끝 줄만 7쪽으로 넘어간다.
const SPLIT_PARA: usize = 81;
/// 저장 위치가 0 으로 되감기는 문단.
const RESTART_PARA: usize = 95;

fn briefing() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11172/drone_roadmap_briefing.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn line_text(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.extend(run.text.chars().filter(|c| !c.is_whitespace()));
    }
    for child in &node.children {
        line_text(child, out);
    }
}

/// 본문 단의 글줄 `(문단, 글)` 을 놓인 차례로 모은다.
fn body_lines(node: &RenderNode, in_body: bool, out: &mut Vec<(usize, f64, f64, String)>) {
    let in_body = in_body || matches!(node.node_type, RenderNodeType::Body { .. });
    if let (true, RenderNodeType::TextLine(line)) = (in_body, &node.node_type) {
        let mut text = String::new();
        line_text(node, &mut text);
        out.push((
            line.para_index.expect("본문 문단"),
            node.bbox.y,
            node.bbox.y + node.bbox.height,
            text,
        ));
        return;
    }
    for child in &node.children {
        body_lines(child, in_body, out);
    }
}

fn page_lines(core: &DocumentCore, page: u32) -> Vec<(usize, f64, f64, String)> {
    let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
    let mut lines = Vec::new();
    body_lines(&tree.root, false, &mut lines);
    lines
}

/// 각 쪽은 한컴 인쇄본과 같은 글줄에서 시작한다.
#[test]
fn pages_after_the_split_paragraph_start_where_hancom_starts_them() {
    let core = briefing();
    assert_eq!(core.page_count(), 14);
    for (page, expected) in PRINTED_FIRST_LINES {
        let lines = page_lines(&core, page);
        let first = lines
            .iter()
            .map(|(_, _, _, text)| text)
            .find(|text| !text.is_empty())
            .expect("글줄");
        assert!(first.starts_with(expected), "{page}쪽: {first}");
    }
}

/// 쪽 경계를 옮겨도 본문의 글은 원본 차례대로 한 번씩 놓이고 본문 아래로 넘치지 않는다.
#[test]
fn every_line_is_placed_once_inside_the_body() {
    let core = briefing();
    let mut placed = String::new();
    for page in 1..=core.page_count() {
        let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
        let body = tree
            .root
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
            .expect("본문")
            .bbox;
        let lines = page_lines(&core, page);
        for pair in lines.windows(2) {
            assert!(pair[0].1 <= pair[1].1, "{page}쪽 줄 차례: {pair:?}");
        }
        for (para, _, bottom, text) in &lines {
            assert!(
                *bottom <= body.y + body.height + 0.5,
                "{page}쪽 문단 {para}: {bottom} / {}",
                body.y + body.height
            );
            placed.push_str(text);
        }
    }
    let source: String = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| para.text.chars())
        .filter(|c| !c.is_whitespace() && !c.is_control() && *c != '\u{fffc}')
        .collect();
    assert_eq!(placed, source);
}

/// 반례: 되감긴 사다리가 이 쪽에 놓인 줄만 세면 그 끝의 되감김은 쪽 경계로 남는다.
#[test]
fn a_ladder_counting_only_the_lines_on_the_page_keeps_its_boundary() {
    let mut document = briefing().document().clone();
    let paragraphs = &mut document.sections[0].paragraphs;
    // 앞 쪽에 놓인 두 줄 몫을 덜어 7쪽의 저장 좌표를 실제 흐름에 맞춘다.
    let on_earlier_page: i32 = paragraphs[SPLIT_PARA].line_segs[..2]
        .iter()
        .map(|line| line.line_height + line.line_spacing)
        .sum();
    for para in &mut paragraphs[SPLIT_PARA + 1..RESTART_PARA] {
        for line in &mut para.line_segs {
            line.vertical_pos -= on_earlier_page;
        }
    }
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    assert!(page_lines(&core, 7)
        .iter()
        .all(|(para, ..)| *para < RESTART_PARA));
    assert_eq!(page_lines(&core, 8)[0].0, RESTART_PARA);
}
