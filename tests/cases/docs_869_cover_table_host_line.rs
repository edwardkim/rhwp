//! 관계형. 문서 #869의 표지 표 아래에 들어가지 않는 글줄의 쪽 소속과 그 줄에 매인 쪽 제어를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-29T07:41:27+09:00 (새 파일).
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! notice-to-mariners.hwp: 전체 19쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.35 / 99.30, 2쪽 99.99 / 99.98, 8쪽 99.99 / 99.99, 19쪽 99.70 / 99.72.
//!   전쪽 최저: Native 98.84(17쪽), fresh WASM 98.84(17쪽).
//! 증거: mydocs/pr/assets/issue_869_cover_table/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const NOTICE: &str = "samples/docs869/notice-to-mariners.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(NOTICE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn shown(node: &RenderNode) -> String {
    let own = match &node.node_type {
        RenderNodeType::TextRun(run) => run.display_text.as_deref().unwrap_or(run.text.as_str()),
        _ => "",
    };
    node.children
        .iter()
        .fold(own.to_string(), |text, child| text + &shown(child))
}

/// 쪽에 찍히는 글줄을 공백 없이 모은다.
fn lines(node: &RenderNode, out: &mut Vec<(BoundingBox, String)>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let text: String = shown(node).split_whitespace().collect();
        if !text.is_empty() {
            out.push((node.bbox, text));
        }
    }
    for child in &node.children {
        lines(child, out);
    }
}

fn page_lines(core: &DocumentCore, number: u32) -> Vec<(BoundingBox, String)> {
    let tree = core
        .build_page_render_tree(number - 1)
        .expect("render tree");
    let mut found = Vec::new();
    lines(&tree.root, &mut found);
    found
}

/// 표지 표가 쪽을 채우면 그 문단의 글줄은 다음 쪽 첫 줄이 된다.
#[test]
fn docs_869_line_below_full_cover_table_opens_next_page() {
    let core = open();
    assert_eq!(core.page_count(), 19);
    let count = |lines: &[(BoundingBox, String)], needle: &str| {
        lines.iter().filter(|(_, text)| text == needle).count()
    };
    let cover = page_lines(&core, 1);
    assert_eq!(count(&cover, "국립해양조사원"), 1, "{cover:?}");
    assert_eq!(count(&cover, "제Ⅰ부"), 0, "{cover:?}");

    let contents = page_lines(&core, 2);
    let at = |needle: &str| {
        contents
            .iter()
            .position(|(_, text)| text == needle)
            .unwrap_or_else(|| panic!("{needle}: {contents:?}"))
    };
    let (part, title) = (at("제Ⅰ부"), at("지역별목차"));
    assert_eq!(count(&contents, "제Ⅰ부"), 1);
    let (part, title) = (contents[part].0, contents[title].0);
    // 두 줄 사이에는 빈 문단 하나(글자 16pt, 줄 간격 160%)가 있다.
    assert!(title.y > part.y + part.height * 2.0, "{part:?} {title:?}");
    for (line, text) in &contents {
        assert!(line.y >= part.y, "첫 줄 위에 놓인 글 {text}: {line:?}");
    }
}

/// 표 칸의 감추기는 표가 놓인 1쪽에, 문단의 감추기는 글줄이 놓인 2쪽에 적용한다.
#[test]
fn docs_869_page_hide_follows_its_line() {
    let core = open();
    let has = |number: u32, needle: &str| {
        page_lines(&core, number)
            .iter()
            .any(|(_, text)| text == needle)
    };
    assert!(!has(1, "-1-"), "표지는 쪽 번호를 감춘다");
    assert!(has(2, "-2-"), "2쪽은 쪽 번호를 찍는다");
    assert!(!has(2, "Ⅰ"), "2쪽은 머리말을 감춘다");
}
