//! 고정형·관계형. 문서 #885의 각주 쪽 다음 표, 이어진 구역의 쪽 번호, WMF 그림 높이, 대체 공급 기호의 폭을 검사한다.
//! 주석 갱신 2026-12-27T23:04:42+09:00 (새 파일).
//! 고정형은 전체 쪽수·쪽 번호, 88·144쪽 표 윗변의 한글 2020 인쇄본 좌표(±2px), 원 글꼴의 기호 전진이고, 쪽 소속과 포함은 관계형이다.
//! 측정 2026-12-27, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! enterprise-budget-report.hwp: 전체 228쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 88쪽 99.99 / 99.99, 89쪽 99.99 / 99.99, 144쪽 99.96 / 99.97.
//!   전쪽 최저: Native 99.06(184쪽), fresh WASM 98.73(11쪽).
//! 증거: mydocs/pr/assets/issue_888_table_offset/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::renderer::TextStyle;

const REPORT: &str = "samples/docs885/enterprise-budget-report.hwp";

fn text(node: &RenderNode) -> String {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        return run.text.split_whitespace().collect();
    }
    node.children.iter().map(text).collect()
}

struct Page {
    body: BoundingBox,
    table: BoundingBox,
    rows: String,
    footer: String,
}

/// 쪽의 본문 상자, 본문의 첫 표, 꼬리말 글.
fn page(core: &DocumentCore, index: u32) -> Page {
    let tree = core.build_page_render_tree(index).expect("render tree");
    let find = |body: bool| {
        tree.root
            .children
            .iter()
            .find(|node| match node.node_type {
                RenderNodeType::Body { .. } => body,
                RenderNodeType::Footer => !body,
                _ => false,
            })
            .expect("영역")
    };
    let mut stack = vec![find(true)];
    let table = loop {
        let node = stack.pop().expect("본문 표");
        if matches!(node.node_type, RenderNodeType::Table(_)) {
            break node;
        }
        stack.extend(node.children.iter().rev());
    };
    Page {
        body: find(true).bbox,
        table: table.bbox,
        rows: text(table),
        footer: text(find(false)),
    }
}

/// 새 쪽으로 넘어간 표는 앞쪽 각주 높이를 예산에 더하지 않는다. 각 조각이 본문 안에 있고 행이 순서대로 이어진다.
/// 새 번호로 시작하지 않은 구역은 앞 구역의 번호를 잇는다.
#[test]
fn docs_885_table_after_a_footnote_page_stays_inside_the_body() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 228);
    let rows = ["서울특별시상수도", "울산광역시상수도", "춘천시상수도"];
    let pages = [87, 88, 89].map(|index| page(&core, index));
    for (at, (part, number)) in pages.iter().zip(["-82-", "-83-", "-84-"]).enumerate() {
        assert_eq!(part.footer, number);
        let (table, body) = (part.table, part.body);
        assert!(
            table.y >= body.y - 0.5 && table.y + table.height <= body.y + body.height + 0.5,
            "{}쪽 표 {table:?}, 본문 {body:?}",
            at + 88
        );
        for (owner, row) in rows.iter().enumerate() {
            assert_eq!(part.rows.contains(row), owner == at, "{}쪽 {row}", at + 88);
        }
    }
    for (part, hancom) in [(&pages[0], 246.0), (&page(&core, 143), 628.0)] {
        let y = part.table.y;
        assert!(
            (y - hancom).abs() <= 2.0,
            "{}: {y:.1}, 한글 {hancom}",
            part.footer
        );
    }
}

/// 본문 글꼴에 없는 기호는 실제로 그린 글꼴의 전진을 쓴다. en dash 는 기호 슬롯에
/// 한컴바탕을 선언한 환경에서만 그 프로그램의 폭을 쓰고, 선언이 없으면 쓰지 않는다.
#[test]
fn docs_885_supplied_symbols_use_their_program_advance() {
    let mut style = TextStyle {
        font_family: "한양신명조".into(),
        original_glyph_metric_family: Some(std::sync::Arc::new("한양신명조".into())),
        source_font_is_hft: true,
        font_size: 20.0,
        ..Default::default()
    };
    let measure = |text: &str, style: &TextStyle| {
        EmbeddedTextMeasurer.compute_char_positions(text, style)[1] / style.font_size
    };
    let near = |got: f64, em: f64| assert!((got - em).abs() < 0.002, "{got} / {em}");
    near(measure("\u{10A50}", &style), 0.226);
    near(measure("\u{10A52}", &style), 0.683);
    let supplied = 441.0 / 1024.0;
    assert!((measure("–", &style) - supplied).abs() > 0.05);
    style.font_family = "한양신명조,Haansoft Batang".into();
    style.glyph_fallback_advance_explicit = true;
    near(measure("–", &style), supplied);
}
