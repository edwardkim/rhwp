//! 관계형·고정형 렌더링 회귀. 글자처럼 취급한 연락처 표의 다음 줄에 달린 글상자가 그 줄 자리에서 시작하는지 검사한다.
//! 주석 갱신 2026-12-28 16:19 KST. 로고 위끝은 한글 2020 인쇄본의 그림 상자에서 읽었고, 나머지는 원본 저장 줄과의 관계다.
//! 측정 2026-12-28, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020 Print PDF와
//! 전쪽 대조(Native / fresh WASM):
//! - `pdf/docs144/price_meeting_0418-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 2쪽(PDF 2쪽), 전쪽 최저 100.00% / 99.99%
//! - `pdf/docs144/price_meeting_0515-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 2쪽(PDF 2쪽), 전쪽 최저 100.00% / 100.00%
//! - `pdf/docs144/nuclear_safety_225-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 2쪽(PDF 2쪽), 전쪽 최저 99.99% / 100.00%
//! - `pdf/docs144/bio_aviation_fuel-2020.pdf`: 1쪽 100.00% / 99.99%, 2쪽 100.00% / 100.00%, 전체 3쪽(PDF 3쪽), 전쪽 최저 99.98% / 99.98%
//!
//! 증거는 `mydocs/pr/assets/docs144/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const HU: f64 = 75.0;

/// 표본, 전체 쪽수, 표와 글상자가 달린 문단, 인쇄본 2쪽의 맨 오른쪽 로고 위끝(96 DPI px).
const DOCS: [(&str, u32, usize, f64); 4] = [
    ("samples/docs144/price_meeting_0418.hwpx", 2, 21, 624.1),
    ("samples/docs144/price_meeting_0515.hwpx", 2, 22, 767.8),
    ("samples/docs144/nuclear_safety_225.hwp", 2, 24, 616.4),
    ("samples/docs144/bio_aviation_fuel.hwpx", 3, 22, 220.2),
];

fn open(path: &str) -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 쪽의 노드 가운데 `pick`이 고른 상자.
fn boxes(
    core: &DocumentCore,
    page: u32,
    pick: impl Fn(&RenderNodeType) -> bool,
) -> Vec<BoundingBox> {
    fn walk(node: &RenderNode, pick: &dyn Fn(&RenderNodeType) -> bool, out: &mut Vec<BoundingBox>) {
        if pick(&node.node_type) {
            out.push(node.bbox.clone());
        }
        node.children
            .iter()
            .for_each(|child| walk(child, pick, out));
    }
    let mut out = Vec::new();
    walk(
        &core.build_page_render_tree(page).unwrap().root,
        &pick,
        &mut out,
    );
    out
}

fn text_boxes(core: &DocumentCore, page: u32, para: usize) -> Vec<BoundingBox> {
    boxes(core, page, |node| {
        matches!(node, RenderNodeType::Rectangle(shape)
            if shape.para_index == Some(para) && shape.control_index == Some(1))
    })
}

fn body_top(core: &DocumentCore) -> f64 {
    boxes(core, 1, |node| matches!(node, RenderNodeType::Column(_)))[0].y
}

/// 글상자의 문단 기준 세로 오프셋.
fn offset(core: &DocumentCore, para: usize) -> i32 {
    let Control::Shape(shape) = &core.document().sections[0].paragraphs[para].controls[1] else {
        panic!("두 번째 개체는 글상자다");
    };
    shape.common().vertical_offset as i32
}

#[test]
fn docs144_text_box_starts_where_its_own_line_would_be() {
    for (path, pages, para, logo_top) in DOCS {
        let core = open(path);
        assert_eq!(core.page_count(), pages, "{path}");
        let on_pages: Vec<_> = (0..pages)
            .map(|page| text_boxes(&core, page, para).len())
            .collect();
        assert_eq!(
            on_pages.iter().sum::<usize>(),
            1,
            "{path}: 글상자는 한 번 그린다 {on_pages:?}"
        );
        assert_eq!(on_pages[1], 1, "{path}: 표와 같은 2쪽에 있다 {on_pages:?}");
        let shape = text_boxes(&core, 1, para)[0].clone();

        let table = boxes(
            &core,
            1,
            |node| matches!(node, RenderNodeType::Table(table) if table.para_index == Some(para)),
        );
        assert_eq!(table.len(), 1, "{path}");
        assert!(
            table[0].y + table[0].height <= shape.y,
            "{path}: 연락처 표를 덮지 않는다 {table:?} {shape:?}"
        );

        // 원점은 저장된 첫 줄(표 줄)의 끝이고 오프셋은 거기서 잰다.
        let first = &core.document().sections[0].paragraphs[para].line_segs[0];
        let origin = first.vertical_pos + first.line_height + first.line_spacing;
        let expected = body_top(&core) + f64::from(origin + offset(&core, para)) / HU;
        assert!(
            (shape.y - expected).abs() < 0.1,
            "{path}: {} {expected}",
            shape.y
        );

        // 한글 2020 인쇄본 2쪽의 맨 오른쪽 로고.
        let images = boxes(&core, 1, |node| matches!(node, RenderNodeType::Image(_)));
        let logo = images
            .iter()
            .filter(|image| image.y >= shape.y && image.y < shape.y + shape.height)
            .max_by(|a, b| a.x.total_cmp(&b.x))
            .unwrap();
        assert!((logo.y - logo_top).abs() <= 2.0, "{path}: {}", logo.y);
    }
}

/// 앞쪽 문단을 다시 조판해 뒤 문단의 줄 위치를 새로 쌓아도 글상자가 밀어낸 간격은 남는다.
#[test]
fn docs144_restacked_lines_keep_the_gap_the_text_box_made() {
    let core = open("samples/docs144/bio_aviation_fuel.hwpx");
    let paragraphs = &core.document().sections[0].paragraphs;
    let rows = &paragraphs[22].line_segs;
    // 원본 저장값: 줄0 0, 줄1 12907(표 줄 끝 9171 + 글상자 3736), 다음 문단 14987.
    assert_eq!(rows[1].vertical_pos - rows[0].vertical_pos, 12907);
    assert_eq!(
        paragraphs[23].line_segs[0].vertical_pos - rows[0].vertical_pos,
        14987
    );
}

/// 반례: 같은 글상자가 표와 같은 첫 줄에 달리면 문단 첫 줄에서 잰다.
#[test]
fn docs144_text_box_on_the_table_line_keeps_the_paragraph_origin() {
    let (path, _, para, _) = DOCS[0];
    let mut core = open(path);
    let mut document = core.document().clone();
    document.sections[0].paragraphs[para].line_segs[1].text_start = 16;
    core.set_document(document);
    let shape = text_boxes(&core, 1, para)[0].clone();
    let first = core.document().sections[0].paragraphs[para].line_segs[0].vertical_pos;
    let expected = body_top(&core) + f64::from(first + offset(&core, para)) / HU;
    assert!((shape.y - expected).abs() < 0.1, "{} {expected}", shape.y);
}
