//! 관계형·고정형 회귀. 표 안의 목록 줄, 쪽을 넘는 낱말, 마지막 칸의 그림 소속과 두 쪽 구성을 검사한다.
//! 주석 갱신 2026-12-21 08:32 KST (새 파일).
//!
//! 2026-12-21 측정. samples/docs1188/43722.hwp와 한컴 2024 13.0.0.564 Print
//! pdf/docs1188/43722-2024.pdf를 96 DPI로 대조했다. 색상 경계 보정 전 2px 실루엣
//! 일치율은 총 2쪽 중 1쪽 Native 99.98%, fresh WASM 99.98%, 2쪽 양쪽 100.00%.
//! 전쪽 최저는 각각 99.98%다. 1쪽 목록과 1·2쪽의 낱말 경계는 인쇄본에서 판독했다.
//! 대체 프로그램을 선택하지 않으면 원본의 저장 줄 경계인 ‘교육기 / 관’을 유지한다.
//! 측정 소스 51b82ca5fa. 전쪽 TSV와 확대 비교 자료는 mydocs/pr/assets/issue_1188_urban/에 있다.

use rhwp::renderer::{
    font_environment::FontEnvironment,
    render_tree::{RenderNode, RenderNodeType},
};
use rhwp::DocumentCore;

fn open(replace: bool) -> DocumentCore {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs1188/43722.hwp")).unwrap();
    doc.set_hangul2024_compat(true);
    if replace {
        let fonts =
            FontEnvironment::from_json(include_str!("../../samples/docs1188/43722-fonts.json"))
                .unwrap();
        doc.set_font_environment(Some(fonts)).unwrap();
    }
    assert_eq!(doc.page_count(), 2);
    doc
}

fn text(node: &RenderNode) -> String {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        return run.text.clone();
    }
    node.children.iter().map(text).collect()
}

fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        collect(child, nodes);
    }
}

fn page_lines(doc: &DocumentCore, page: u32) -> Vec<String> {
    let tree = doc.build_page_render_tree(page).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    nodes
        .into_iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::TextLine(_)))
        .map(text)
        .filter(|s| !s.trim().is_empty())
        .collect()
}

#[test]
fn list_uses_the_stored_cell_origin_for_replacement_metrics() {
    let lines = page_lines(&open(true), 0);
    for (before, after) in [
        ("참여자 수는", "108만여 명이었으나"),
        ("참여자 수는", "196만 명으로 증가함"),
        ("가치의 총액을 약", "5조 2,367억"),
    ] {
        assert_eq!(
            lines
                .windows(2)
                .filter(|pair| {
                    pair[0].trim_end().ends_with(before) && pair[1].trim_start().starts_with(after)
                })
                .count(),
            1,
            "{before} / {after}"
        );
    }
}

#[test]
fn automatic_page_break_preserves_text_and_page_ownership() {
    for (replace, end, start) in [(false, "교육기", "관"), (true, "교", "육기관")] {
        let doc = open(replace);
        let first = page_lines(&doc, 0);
        let second = page_lines(&doc, 1);
        assert!(first.last().unwrap().ends_with(&format!("복지지관, {end}")));
        assert!(second[0].starts_with(&format!("{start}, 공설시장")));
        let all = first.concat() + &second.concat();
        assert_eq!(all.matches("복지지관, 교육기관, 공설시장").count(), 1);
        assert_eq!(all.matches("※ 자세한 내용은").count(), 1);
    }
}

#[test]
fn picture_without_a_stored_line_has_the_same_inset_as_the_address() {
    let doc = open(true);
    let first = doc.build_page_render_tree(0).unwrap();
    let second = doc.build_page_render_tree(1).unwrap();
    let mut nodes = Vec::new();
    collect(&first.root, &mut nodes);
    let logo = |node: &&RenderNode| matches!(&node.node_type, RenderNodeType::Image(pic) if pic.bin_data_id == 2);
    assert!(!nodes.iter().any(logo));
    nodes.clear();
    collect(&second.root, &mut nodes);
    assert_eq!(nodes.iter().copied().filter(logo).count(), 1);

    let cell = |col| {
        *nodes.iter().find(|node| matches!(&node.node_type, RenderNodeType::TableCell(c) if c.row == 9 && c.col == col)).unwrap()
    };
    let address = cell(0);
    let stamp = cell(6);
    let mut children = Vec::new();
    collect(address, &mut children);
    let line = children
        .iter()
        .find(|n| {
            matches!(n.node_type, RenderNodeType::TextLine(_)) && text(n).contains("의사당대로")
        })
        .unwrap();
    let inset = line.bbox.x - address.bbox.x;

    children.clear();
    collect(stamp, &mut children);
    let picture = &children.into_iter().find(logo).unwrap().bbox;
    assert!((picture.x - stamp.bbox.x - inset).abs() < 1e-6);
    assert!(
        picture.x >= stamp.bbox.x && picture.x + picture.width <= stamp.bbox.x + stamp.bbox.width
    );
    assert!(
        picture.y >= stamp.bbox.y && picture.y + picture.height <= stamp.bbox.y + stamp.bbox.height
    );
}
