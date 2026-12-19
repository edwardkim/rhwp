//! 2단 시험지의 전체 폭 머리 표, 번호 문항과 보기 표는 서로 다른 세로 띠를 소유한다.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn collect<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        collect(child, out);
    }
}

#[test]
fn exam_header_question_and_example_table_keep_their_order() {
    let source =
        include_bytes!("../../samples/issue7826/개원중(2023-1-2-F-1) - B(42.7) - 상(16명).hwpx");
    let doc = DocumentCore::from_bytes(source).unwrap();
    assert_eq!(doc.page_count(), 9);
    let tree = doc.build_page_render_tree(0).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let table = |para| {
        nodes.iter().copied().find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para))
        }).expect("original table")
    };
    let header = table(0);
    let question = nodes
        .iter()
        .copied()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run)
            if run.para_index == Some(2) && run.text.contains("입체도형 중"))
        })
        .expect("question one");
    let example = table(3);
    assert!(header.bbox.width > 600.0);
    assert!(question.bbox.y >= header.bbox.y + header.bbox.height);
    assert!(example.bbox.y >= question.bbox.y + question.bbox.height);

    let blank = doc.build_page_render_tree(7).unwrap();
    let mut nodes = Vec::new();
    collect(&blank.root, &mut nodes);
    let separator = nodes
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Line(line)
            if (line.x1 - 396.6).abs() < 1.0 && (line.x2 - line.x1).abs() < 0.5)
        })
        .expect("blank page column separator");
    assert!(separator.bbox.height >= 900.0);
}
