//! 관계형·고정형. 문서 #765: 쪽 위의 짧은 제목 뒤에 쪽 처음(0)으로 저장된 그림 줄이 제목과 같은 쪽에 겹쳐 놓이지 않고 다음 쪽을 여는지 검사한다. 쪽 소속과 순서는 관계형, 전체 쪽수는 고정형이다.
//! 주석 갱신 2027-01-02 06:28 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! unfair-trade-study.hwp: 전체 237쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 233쪽 100.00% / 100.00%, 234쪽 100.00% / 100.00%, 235쪽 100.00% / 100.00%
//!   전쪽 최저: Native 98.47% (75쪽) / fresh WASM 98.53% (75쪽)
//! 증거: mydocs/pr/assets/issue_765_636_page_opening_and_unlined_body/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs765/unfair-trade-study.hwp";
/// 한글 2020 인쇄본의 쪽수.
const PRINTED_PAGES: u32 = 237;

/// 본문에 놓인 줄의 문단 번호를 위에서부터 모은다.
fn body_paragraphs(core: &DocumentCore, page: u32) -> Vec<usize> {
    fn walk(node: &RenderNode, out: &mut Vec<(f64, usize)>) {
        match &node.node_type {
            RenderNodeType::Header | RenderNodeType::Footer | RenderNodeType::FootnoteArea => {}
            RenderNodeType::TextLine(line) => {
                out.extend(line.para_index.map(|para| (node.bbox.y, para)))
            }
            _ => node.children.iter().for_each(|child| walk(child, out)),
        }
    }
    let tree = core.build_page_render_tree(page).expect("page");
    let mut lines = Vec::new();
    walk(&tree.root, &mut lines);
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut paragraphs: Vec<usize> = lines.into_iter().map(|(_, para)| para).collect();
    paragraphs.dedup();
    paragraphs
}

#[test]
fn docs_765_a_line_stored_at_the_page_top_opens_the_page_after_a_short_title() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), PRINTED_PAGES, "{SAMPLE}");

    // 제목(1991)은 홀로 한 쪽이고, 본문을 거의 채우는 그림 줄은 저마다 다음 쪽의 첫 줄이다.
    let expected: [&[usize]; 5] = [
        &[1991],
        &[1992],
        &[1993, 1994, 1995],
        &[1996, 1997, 1998],
        &[1999, 2000, 2001],
    ];
    for (page, paragraphs) in (232..).zip(expected) {
        assert_eq!(body_paragraphs(&core, page), paragraphs, "{}쪽", page + 1);
    }
}
