//! 관계형: 쪽 높이에 가까운 개체 줄 뒤에서 저장 줄이 그 줄의 점유 하단보다 위로 되감긴 TAC 장 제목 표는 앞 쪽 바닥이 아니라 다음 쪽 맨 위에 놓이고, 뒤 문단과 같은 쪽에 머문다.
//! 주석 갱신: 측정 완료 뒤 채운다(작성 중).
//! 독립 기대값: 한/글 2020(11.0.0.9172) Print `pdf/issue10537/food_drug_crisis_training_rfp-2020.pdf` 12쪽 — 3·4·5쪽 첫 줄이 각각 장 제목 「Ⅰ 사업 개요」·「Ⅱ 사업 내용」·「Ⅲ 사업 절차」이고, 2쪽은 목차 상자로 끝난다.
//! 저장 근거: 구역 0 pi=20 목차 TAC 도형 줄 vpos 0·lh 65341(본문 70014HU 의 93%) 뒤 pi=21 제목 표 줄 vpos 500(= 문단 앞 간격) — 앞 줄 하단보다 위에서 시작하는 되감김. 3·4쪽 끝 제목 표(pi=37 vpos 0, pi=56 vpos 500)는 2쪽 표가 밀린 연쇄 증상이다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10537/food_drug_crisis_training_rfp.hwp";
/// 독립 한컴 Print PDF 전체 쪽수.
const PDF_PAGES: u32 = 12;
/// (제목 표 문단, 한컴 Print 에서 그 표가 맨 위에 놓이는 0 기반 쪽).
const TITLE_TABLES: [(usize, u32); 3] = [(21, 2), (37, 3), (56, 4)];

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10537 정식 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn find_body(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node);
    }
    node.children.iter().find_map(find_body)
}

/// 본문 영역과 그 단의 최상위 자식들.
fn page_body(core: &DocumentCore, page: u32) -> (BoundingBox, Vec<RenderNode>) {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let body = find_body(&tree.root).expect("Body 노드");
    let column = body
        .children
        .iter()
        .find(|c| matches!(c.node_type, RenderNodeType::Column(_)))
        .expect("Column 노드");
    (body.bbox, column.children.clone())
}

fn is_title_table(node: &RenderNode, para_index: usize) -> bool {
    matches!(&node.node_type, RenderNodeType::Table(t)
        if t.cell_context.is_none() && t.section_index == Some(0) && t.para_index == Some(para_index))
}

fn node_para(node: &RenderNode) -> Option<usize> {
    match &node.node_type {
        RenderNodeType::Table(t) if t.cell_context.is_none() => t.para_index,
        RenderNodeType::TextLine(line) => line.para_index,
        _ => None,
    }
}

/// 장 제목 표는 한컴 Print 와 같은 쪽의 맨 위에 있고, 그 쪽의 어떤 내용보다 위에 놓인다.
#[test]
fn title_tables_open_the_page_after_a_rewound_stored_line() {
    let core = load();
    assert_eq!(
        core.page_count(),
        PDF_PAGES,
        "독립 한컴 Print PDF 는 전 12쪽"
    );
    for (para_index, expected_page) in TITLE_TABLES {
        let found: Vec<u32> = (0..core.page_count())
            .filter(|page| {
                page_body(&core, *page)
                    .1
                    .iter()
                    .any(|node| is_title_table(node, para_index))
            })
            .collect();
        assert_eq!(
            found,
            vec![expected_page],
            "pi={para_index} 제목 표는 {}쪽 한 곳에만 있어야 한다",
            expected_page + 1
        );
        let (_, nodes) = page_body(&core, expected_page);
        let table = nodes
            .iter()
            .find(|node| is_title_table(node, para_index))
            .expect("제목 표");
        for other in nodes
            .iter()
            .filter(|node| !is_title_table(node, para_index))
        {
            assert!(
                other.bbox.y + 0.5 >= table.bbox.y + table.bbox.height,
                "{}쪽: pi={para_index} 제목 표 아래끝 {:.1} 위에 다른 내용(pi={:?}, y={:.1})이 있다",
                expected_page + 1,
                table.bbox.y + table.bbox.height,
                node_para(other),
                other.bbox.y
            );
        }
        // 제목 표 뒤 문단은 제목과 같은 쪽에서 이어진다.
        assert!(
            nodes
                .iter()
                .any(|node| node_para(node) == Some(para_index + 1)),
            "{}쪽: pi={} 가 제목 표 pi={para_index} 와 같은 쪽에 없다",
            expected_page + 1,
            para_index + 1
        );
    }
}

/// 제목 표가 떠난 앞 쪽은 본문 아래끝을 넘지 않고, 앞 쪽 끝 문단이 그대로 남는다.
#[test]
fn page_before_each_title_table_keeps_its_content_inside_the_body() {
    let core = load();
    for (para_index, page) in TITLE_TABLES {
        let (body, nodes) = page_body(&core, page - 1);
        assert!(
            !nodes.iter().any(|node| is_title_table(node, para_index)),
            "{}쪽에 pi={para_index} 제목 표가 남았다",
            page
        );
        assert!(
            nodes
                .iter()
                .any(|node| node_para(node) == Some(para_index - 1)),
            "{}쪽: 제목 표 앞 문단 pi={} 가 사라졌다",
            page,
            para_index - 1
        );
        let bottom = nodes
            .iter()
            .map(|node| node.bbox.y + node.bbox.height)
            .fold(f64::MIN, f64::max);
        assert!(
            bottom <= body.y + body.height + 0.5,
            "{}쪽 내용 아래끝 {bottom:.1} 이 본문 아래끝 {:.1} 을 넘는다",
            page,
            body.y + body.height
        );
    }
}

/// 9쪽 첫 제목 「❑ 작성 시 유의사항」(pi=113, 줄 안 글머리 도형)은 쪽 맨 위에서도 자기 앞 간격을
/// 저장 좌표에 담는다. 그 뒤 글 문단 사이의 세로 간격은 문단 안 줄 간격보다 작아질 수 없다
/// (문단 앞 간격 16px 가 더해진다). 수정 전에는 쪽 원점을 앞 간격만큼 잘못 잡아 pi=115 첫 줄이
/// pi=114 끝 줄 바로 아래(줄 간격보다 10px 가까이)로 당겨졌다.
#[test]
fn paragraphs_after_an_inline_mark_title_keep_their_stored_gap() {
    const PAGE_9: u32 = 8;
    let core = load();
    let (_, nodes) = page_body(&core, PAGE_9);
    let tops = |para: usize| -> Vec<f64> {
        let mut tops: Vec<f64> = nodes
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
            .filter(|node| node_para(node) == Some(para))
            .map(|node| node.bbox.y)
            .collect();
        tops.sort_by(|a, b| a.total_cmp(b));
        tops
    };
    assert!(!tops(113).is_empty(), "9쪽에 제목 pi=113 이 없다");
    let first = tops(114);
    assert_eq!(first.len(), 3, "pi=114 는 저장 줄 3개");
    let pitch = first[1] - first[0];
    for (para, next) in [(114, 115), (115, 116)] {
        let last = *tops(para).last().expect("앞 문단 줄");
        let next_top = *tops(next).first().expect("뒤 문단 줄");
        assert!(
            next_top - last >= pitch + 1.0,
            "9쪽 pi={para} 끝 줄 {last:.1} → pi={next} 첫 줄 {next_top:.1}: 문단 사이 {:.1}px 가 문단 안 줄 간격 {pitch:.1}px 보다 커야 한다",
            next_top - last
        );
    }
}
