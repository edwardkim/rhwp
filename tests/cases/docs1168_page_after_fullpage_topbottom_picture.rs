//! 고정형·관계형 조판 회귀. 한 쪽 크기 자리차지 그림을 품은 문단 뒤에서 저장 줄 위치가 0으로 돌아간 문단이
//! 다음 쪽 첫머리에 놓이는지 검사한다.
//! 주석 갱신 2026-12-27 02:47 KST. 전체 쪽수는 한글 2020 인쇄본과 비교하고, 나머지는 쪽 소속과 내용 순서의 관계다.
//! 측정 2026-12-26, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020
//! Print PDF `pdf/docs1168/156074223_ssec1508-2020.pdf`와 전쪽 대조(Native / fresh WASM):
//! - 5쪽 100.00% / 100.00%, 6쪽 99.34% / 99.69%, 7쪽 98.32% / 99.60%, 8쪽 99.94% / 99.93%, 9쪽 99.99% / 99.99%
//! - 전체 33쪽(PDF 33쪽), 전쪽 최저 7쪽 98.32% / 3쪽 99.28%
//!
//! 증거는 `mydocs/pr/assets/docs1168/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/docs1168/156074223_ssec1508.hwp";
const TITLE: &str = "2015년8월고용동향(요약)";

fn open() -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap()
}

/// 공백을 뺀 한 쪽의 글.
fn text(core: &DocumentCore, page: u32) -> String {
    fn walk(node: &RenderNode, out: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            out.extend(run.text.chars().filter(|c| !c.is_whitespace()));
        }
        node.children.iter().for_each(|child| walk(child, out));
    }
    let mut out = String::new();
    walk(&core.build_page_render_tree(page).unwrap().root, &mut out);
    out
}

/// 공백을 뺀 글이 `start`로 시작하는 줄의 위끝.
fn line_top(core: &DocumentCore, page: u32, start: &str) -> f64 {
    fn walk(node: &RenderNode, start: &str) -> Option<f64> {
        fn text(node: &RenderNode) -> String {
            match &node.node_type {
                RenderNodeType::TextRun(run) => {
                    run.text.chars().filter(|c| !c.is_whitespace()).collect()
                }
                _ => node.children.iter().map(text).collect(),
            }
        }
        if matches!(node.node_type, RenderNodeType::TextLine(_)) && text(node).starts_with(start) {
            return Some(node.bbox.y);
        }
        node.children.iter().find_map(|child| walk(child, start))
    }
    walk(&core.build_page_render_tree(page).unwrap().root, start).expect(start)
}

/// 5쪽에는 그림만 있고, 제목부터는 6쪽이다. 뒤 쪽의 시작 내용도 인쇄본과 같다.
#[test]
fn docs1168_title_after_a_fullpage_picture_starts_the_next_page() {
    let core = open();
    assert_eq!(core.page_count(), 33);
    assert_eq!(text(&core, 4), "");
    let title = line_top(&core, 5, TITLE);
    let body = line_top(&core, 5, "□취업자는2,614만1천명");
    assert!(title < body, "{title} {body}");
    assert!(!text(&core, 6).contains("보험업"));
    assert!(text(&core, 6).contains("종사상지위별로는"));
    assert!(text(&core, 7).contains("<취업자및취업자증감률>"));
    // 쪽 번호는 제목이 있는 쪽부터 1이다.
    assert!(text(&core, 5).contains("-1-"));
    assert!(text(&core, 8).contains("-4-"));
}

/// 저장된 줄이 쪽 맨 위가 아니면 새 쪽의 첫 줄이 아니므로 이 근거로 쪽을 나누지 않는다.
#[test]
fn docs1168_line_stored_below_the_host_line_is_not_a_page_restart() {
    let mut core = open();
    let mut document = core.document().clone();
    let paragraphs = &mut document.sections[0].paragraphs;
    let host = paragraphs[45].line_segs.last().unwrap();
    let below = host.vertical_pos + host.line_height;
    assert_eq!(paragraphs[46].line_segs[0].vertical_pos, 0);
    for line in &mut paragraphs[46].line_segs {
        line.vertical_pos += below;
    }
    core.set_document(document);
    assert!(text(&core, 4).contains(TITLE));
}
