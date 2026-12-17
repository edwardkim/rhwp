//! 관계형·고정형 검사. 10607.hwp의 평가표·점수 그림·주석 소속과 순서, 가점 표 간격과 쪽수.
//! 주석 갱신 2026-12-17 04:26 KST (신규 파일).
//! 2026-12-17 KST f7f6ced6f0, 한컴 2020 Print, 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율.
//! 전체 40쪽 중 Native / fresh WASM 최저 98.74 / 98.75%, 32쪽 99.70 / 99.91%, 37쪽 99.85 / 99.85%.
//! 독립 PDF와 전쪽 측정표, 출력 PNG는 pdf/docs1095/README.md 참조.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn document() -> DocumentCore {
    let doc = DocumentCore::from_bytes(include_bytes!("../../samples/docs1095/10607.hwp")).unwrap();
    assert_eq!(doc.page_count(), 40);
    doc
}

fn visit<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        visit(child, nodes);
    }
}

fn table<'a>(nodes: &[&'a RenderNode], owner: usize) -> &'a RenderNode {
    let mut matches = nodes.iter().copied().filter(|node| {
        matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(owner) && t.cell_context.is_none())
    });
    let result = matches.next().expect("본문 표 누락");
    assert!(matches.next().is_none(), "문단 {owner}의 표 중복");
    result
}

#[test]
fn score_groups_belong_to_the_five_rows() {
    let doc = document();
    let tree = doc.build_page_render_tree(31).unwrap();
    let mut nodes = Vec::new();
    visit(&tree.root, &mut nodes);
    let score = table(&nodes, 309);
    let mut groups: Vec<_> = nodes
        .iter()
        .filter(|n| matches!(&n.node_type, RenderNodeType::Group(g) if g.cell_context.is_none()))
        .collect();
    groups.sort_by(|a, b| a.bbox.y.total_cmp(&b.bbox.y));
    assert_eq!(groups.len(), 5);
    for (row, group) in (2..=6).zip(groups) {
        let cell = score.children.iter().find(|c| {
            matches!(&c.node_type, RenderNodeType::TableCell(info) if info.row == row && info.col == 4)
        }).expect("업무난이도 셀");
        assert_eq!(group.children.len(), 3, "평가 요소 세 칸에 각 한 그림");
        assert!(
            group.bbox.y >= cell.bbox.y
                && group.bbox.y + group.bbox.height <= cell.bbox.y + cell.bbox.height,
            "점수 그림이 {row}행을 벗어남"
        );
    }
}

#[test]
fn notes_follow_the_score_table_in_order() {
    let doc = document();
    let tree = doc.build_page_render_tree(31).unwrap();
    let mut nodes = Vec::new();
    visit(&tree.root, &mut nodes);
    let score = table(&nodes, 309);
    let mut bottom = score.bbox.y + score.bbox.height;
    for needle in ["추가업무는", "각 평가요소별로", "합산점수"] {
        let mut notes = nodes.iter().filter(
            |n| matches!(&n.node_type, RenderNodeType::TextRun(t) if t.text.contains(needle)),
        );
        let note = notes.next().unwrap_or_else(|| panic!("주석 누락 {needle}"));
        assert!(notes.next().is_none(), "주석 중복 {needle}");
        assert!(note.bbox.y >= bottom, "표 또는 앞 주석과 겹침 {needle}");
        bottom = note.bbox.y + note.bbox.height;
    }
}

#[test]
fn bonus_table_follows_the_previous_outer_box_once() {
    let doc = document();
    let tree = doc.build_page_render_tree(36).unwrap();
    let mut nodes = Vec::new();
    visit(&tree.root, &mut nodes);
    let previous = table(&nodes, 356).bbox;
    let bonus = table(&nodes, 357).bbox;
    let next = table(&nodes, 358).bbox;
    // 원본의 아래 여백, 세로 오프셋, 문단 앞 간격, 위 여백(HU). 인쇄본의 두 괘선은 약 18px 차이다.
    let gap = (140.0 + 2465.0 - 1416.0 + 140.0) * 96.0 / 7200.0;
    let actual = bonus.y - (previous.y + previous.height);
    assert!((actual - gap).abs() <= 1.0, "가점 표 앞 간격 {actual}");
    assert!(bonus.y + bonus.height < next.y);
}
