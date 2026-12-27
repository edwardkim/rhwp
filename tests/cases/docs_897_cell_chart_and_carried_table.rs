//! 고정형·관계형. 문서 #897의 겹친 이월 표, 칸 안 차트 이월, 캡션 있는 쪽 첫 그림을 검사한다.
//! 주석 갱신 2026-12-27T17:35:47+09:00 (새 파일).
//! 고정형은 전체 쪽수와 10·30·31쪽 글줄 기준선의 한글 2020 인쇄본 좌표(±2px)이고, 쪽 소속과 순서는 관계형이다.
//! 측정 2026-12-27, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! self-evaluation-index.hwp: 전체 103쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 10쪽 100.00 / 100.00, 30쪽 99.96 / 99.99, 31쪽 99.92 / 99.92, 61쪽 99.98 / 99.97, 72쪽 99.98 / 99.98, 97쪽 99.74 / 99.74, 98쪽 99.88 / 99.88.
//!   원 PR 전쪽 최저: Native 96.54(103쪽), fresh WASM 96.48(103쪽).
//!   통합 조판 후보 aed2453208 전쪽 최저: Native 99.62, fresh WASM 99.34.
//!   103쪽 99.97 / 99.92. mydocs/pr/assets/integration_10947_10960_20261227/
//! 증거: mydocs/pr/assets/issue_897_cell_chart/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;

const INDEX: &str = "samples/docs897/self-evaluation-index.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(INDEX);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

/// 공백을 뺀 쪽 글.
fn page_text(core: &DocumentCore, page: u32) -> String {
    core.extract_page_text_native(page)
        .expect("text")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// 앞 표의 바깥 상자 아래에서 다시 시작하는 빈 호스트는 자기 표가 있어도 앞 표와 같은 쪽에 놓인다.
/// 그 표는 남은 자리에 들지 않으므로 그다음 쪽으로 가고, 앞 표와 겹치지 않는다.
#[test]
fn docs_897_carried_tables_take_separate_pages() {
    let core = open();
    assert_eq!(core.page_count(), 103);
    let (first, second) = (page_text(&core, 96), page_text(&core, 97));
    assert!(first.contains("첫마을") && !first.contains("자치단체설립"));
    assert!(second.contains("전략목표4") && second.contains("자치단체설립"));
}

/// 글 앞으로 놓은 라벨 표는 흐름을 밀지 않는다. 차트 뒤 글과 다음 쪽으로 넘어간 차트 뒤 글이 제 쪽에 남는다.
#[test]
fn docs_897_cell_chart_keeps_following_text_on_its_page() {
    let core = open();
    for page in [29, 60, 71] {
        let (opening, tail) = (page_text(&core, page), page_text(&core, page + 1));
        let last = "상승후하강국면일경우";
        assert!(opening.contains(last), "{}쪽 끝 글", page + 1);
        assert!(!tail.contains(last), "{}쪽 중복", page + 2);
        for text in [
            "목표치가2년간만",
            "신규사업등최근실적치",
            "국제평가지수를활용하여",
        ] {
            assert!(tail.contains(text), "{}쪽: {text}", page + 2);
            assert!(!opening.contains(text), "{}쪽: {text}", page + 1);
        }
    }
}

/// `glyph`로 시작하는 첫 글줄의 기준선.
fn baseline(core: &DocumentCore, page: u32, glyph: &str) -> f64 {
    let svg = core.render_page_svg_native(page).expect("render");
    let tag = svg
        .match_indices("<text x=\"")
        .map(|(at, _)| &svg[at..])
        .find(|tag| {
            tag.split_once('>')
                .is_some_and(|(_, text)| text.starts_with(glyph))
        })
        .unwrap_or_else(|| panic!("{}쪽: {glyph}", page + 1));
    let y = tag.split_once(" y=\"").expect("y").1;
    y.split_once('"').expect("y").0.parse().expect("number")
}

/// 캡션이 있는 쪽 첫 그림 뒤 글은 그림의 앞 간격까지 내려오고(10쪽), 이월된 차트 앞뒤 조각은
/// 자기 상자 안에서 세로 가운데에 놓인다(30·31쪽).
#[test]
fn docs_897_text_follows_the_opening_picture_and_the_carried_chart() {
    let core = open();
    for (page, glyph, hancom) in [(9, "3", 828.48), (29, "&lt;", 160.96), (30, "②", 309.12)] {
        let y = baseline(&core, page, glyph);
        assert!(
            (y - hancom).abs() <= 2.0,
            "{}쪽 {glyph}: {y:.2}, 한글 {hancom:.2}",
            page + 1
        );
    }
}

/// 2020 인쇄본 103쪽. 앞의 '∙ '는 두 반각이고 뒤 한글 한 칸과 같은 폭이다.
#[test]
fn docs_897_separated_round_marker_and_space_share_one_cell() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    fn visit(node: &RenderNode, labels: &mut Vec<(String, f64)>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            for pair in node.children.windows(2) {
                let (RenderNodeType::TextRun(mark), RenderNodeType::TextRun(body)) =
                    (&pair[0].node_type, &pair[1].node_type)
                else {
                    continue;
                };
                if mark.text.trim_start() != "∙ " || !body.text.starts_with("발행") {
                    continue;
                }
                if mark.text == "∙ " {
                    let span = pair[1].bbox.x - pair[0].bbox.x;
                    // 발행일과 그 뒤의 반각 공백 두 개는 네 칸이다.
                    assert_eq!(body.text, "발행일  ");
                    let cell = pair[1].bbox.width / 4.0;
                    assert!((span - cell).abs() < 0.5, "{span} != {cell}");
                }
                labels.push((
                    body.text.split_whitespace().next().unwrap().to_owned(),
                    pair[1].bbox.x,
                ));
            }
        }
        for child in &node.children {
            visit(child, labels);
        }
    }
    let tree = open().build_page_render_tree(102).expect("103쪽");
    let mut labels = Vec::new();
    visit(&tree.root, &mut labels);
    assert_eq!(labels.len(), 2);
    assert_eq!(
        (labels[0].0.as_str(), labels[1].0.as_str()),
        ("발행일", "발행인")
    );
    assert!((labels[0].1 - labels[1].1).abs() < 0.5);
}
