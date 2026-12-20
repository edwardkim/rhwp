//! 관계형·고정형 검사. 부록 표지의 배경 순서와 반복 크기, 본문 탭·표 문단 배경, 명단 구분선과 전체 쪽수.
//! 주석 갱신 2026-12-20 23:54 KST (신규 파일).
//! 2026-12-20 KST, 094db08e06, 한컴 2024 Print 56쪽, 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율.
//! Native / fresh WASM 전쪽 최저 99.57 / 99.56%(8쪽), 1·50·56쪽 각각 100.00 / 100.00%,
//! 40쪽 99.90 / 99.89%, 54쪽 99.91 / 99.91%. 원본·PDF·TSV·확대 판독은 pdf/docs1095/1057198.md 참조.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};

fn document() -> DocumentCore {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs1095/1057198.hwp")).unwrap();
    doc.set_hangul2024_compat(true);
    let fonts =
        FontEnvironment::from_json(include_str!("../../pdf/docs1095/1057198-fonts.json")).unwrap();
    doc.set_font_environment(Some(fonts)).unwrap();
    assert_eq!(doc.page_count(), 56);
    doc
}

fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        collect(child, nodes);
    }
}

#[test]
fn cover_paints_the_undercoat_before_the_unscaled_tile() {
    let tree = document().build_page_render_tree(0).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let tables: Vec<_> = nodes
        .into_iter()
        .filter(|n| matches!(&n.node_type, Kind::Table(t) if t.cell_context.is_none()))
        .collect();
    let [back, front] = tables.as_slice() else {
        panic!("표지의 두 본문 표를 모두 유지해야 한다")
    };
    assert!(matches!(&back.children[0].node_type, Kind::Image(i) if i.original_size.is_none()));
    let Kind::Rectangle(bg) = &front.children[0].node_type else {
        panic!("앞 표의 단색 바탕 누락")
    };
    assert_eq!(bg.style.fill_color, Some(0x00F1_F7F9)); // 63번 BorderFill의 COLORREF
    let Kind::Image(tile) = &front.children[1].node_type else {
        panic!("바탕 위의 그림 누락")
    };
    let (w, h) = tile.original_size.expect("잘리기 전 EMF 크기");
    assert!(h > front.bbox.height && w >= front.bbox.width);
    assert!(front.children[0].bbox.height >= back.bbox.height);
}

#[test]
fn leading_tabs_keep_the_list_label_before_the_hanging_text() {
    let tree = document().build_page_render_tree(39).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let lines: Vec<_> = nodes
        .into_iter()
        .filter(|n| matches!(&n.node_type, Kind::TextLine(l) if l.para_index == Some(186)))
        .collect();
    let [first, next] = lines.as_slice() else {
        panic!("가 항목의 두 줄")
    };
    let Kind::TextRun(label) = &first.children[0].node_type else {
        panic!("첫 줄의 항목 기호")
    };
    assert!(label.text.starts_with("\t\t가."));
    let positions = label
        .layout_positions
        .as_ref()
        .expect("탭이 있는 줄의 실제 글자 위치");
    assert!(positions[0] < positions[1] && positions[1] < positions[2]);
    assert!(first.children[0].bbox.x + positions[2] < next.bbox.x);
}

#[test]
fn standalone_table_background_ends_before_the_following_paragraph() {
    let doc = document();
    for (page, owner) in [(50, 389), (54, 448)] {
        let tree = doc.build_page_render_tree(page - 1).unwrap();
        let mut nodes = Vec::new();
        collect(&tree.root, &mut nodes);
        let table = nodes
            .iter()
            .find(|n| matches!(&n.node_type, Kind::Table(t) if t.para_index == Some(owner)))
            .unwrap();
        let next = nodes
            .iter()
            .find(|n| matches!(&n.node_type, Kind::TextLine(l) if l.para_index == Some(owner + 1)))
            .unwrap();
        let band = nodes
            .iter()
            .filter(|n| {
                matches!(&n.node_type, Kind::Rectangle(_))
                    && n.bbox.y <= table.bbox.y
                    && n.bbox.width >= table.bbox.width
            })
            .max_by(|a, b| a.bbox.y.total_cmp(&b.bbox.y))
            .expect("표 문단 바탕");
        let end = band.bbox.y + band.bbox.height;
        assert!(
            table.bbox.y + table.bbox.height <= end && end < next.bbox.y,
            "{page}쪽 표 문단 바탕"
        );
    }
}

#[test]
fn separator_advances_by_one_name_character() {
    let tree = document().build_page_render_tree(55).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let line = nodes
        .iter()
        .find(|n| {
            matches!(&n.node_type, Kind::TextLine(_))
                && n.children
                    .iter()
                    .any(|c| matches!(&c.node_type, Kind::TextRun(r) if r.text == "│"))
        })
        .expect("첫 번째 명단 행");
    let [name, bar, affiliation, ..] = line.children.as_slice() else {
        panic!("이름·구분선·소속 순서")
    };
    let Kind::TextRun(run) = &name.node_type else {
        panic!("이름 누락")
    };
    assert!(matches!(&bar.node_type, Kind::TextRun(r) if r.text == "│"));
    assert!(matches!(&affiliation.node_type, Kind::TextRun(r) if !r.text.is_empty()));
    assert!(name.bbox.x < bar.bbox.x && bar.bbox.x < affiliation.bbox.x);
    assert!((name.bbox.width - bar.bbox.width * run.text.chars().count() as f64).abs() < 1e-6);
}
