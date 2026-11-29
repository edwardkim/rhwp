//! 관계형 검사. 한컴 Print에서 이동 전 도형·글상자는 자기 줄에 놓이고, 이동 후 다섯 개체가 한 줄에 놓인다.
//! 주석 작성 2026-11-29T10:46:42+09:00.
//! 2026-11-29, 96 DPI, Print 호환 모드 2022, 색상 경계 보정 전 2px 내용 실루엣.
//! before.hwpx 1쪽과 after.hwpx 1쪽 모두 Native·fresh WASM raw 100.00%. 각 입력 전 1쪽이며 양쪽 최저 100.00%.
//! 기준 PDF와 측정·비교 PNG는 mydocs/pr/assets/issue_8266/layout-regression/measurement.json과 같은 디렉터리에 있다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

const FIXTURES: &str = "tests/fixtures/inline-control-move";
const ROUNDING: f64 = 0.5;

fn find_nodes(root: &RenderNode, matches: impl Fn(&RenderNode) -> bool) -> Vec<&RenderNode> {
    let mut found = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if matches(node) {
            found.push(node);
        }
        pending.extend(node.children.iter().rev());
    }
    found
}

fn only_node<'a>(nodes: &[&'a RenderNode], description: &str) -> &'a RenderNode {
    assert_eq!(nodes.len(), 1, "{description} 노드가 정확히 하나여야 한다");
    nodes[0]
}

fn body_line(column: &RenderNode, paragraph: usize) -> &RenderNode {
    only_node(
        &column
            .children
            .iter()
            .filter(|node| {
                matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.para_index == Some(paragraph))
            })
            .collect::<Vec<_>>(),
        "본문 문단 글줄",
    )
}

fn text_run<'a>(line: &'a RenderNode, expected: &str) -> &'a RenderNode {
    only_node(
        &find_nodes(line, |node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run)
            if run.text == expected)
        }),
        expected,
    )
}

fn assert_inline_sequence(line: &RenderNode, nodes: &[&RenderNode]) {
    for node in nodes.iter().skip(1).take(nodes.len() - 2) {
        assert!(
            node.bbox.y >= line.bbox.y - ROUNDING
                && node.bbox.y + node.bbox.height <= line.bbox.y + line.bbox.height + ROUNDING,
            "인라인 상자가 자기 글줄에 포함되어야 한다. 글줄 {:?}, 상자 {:?}",
            line.bbox,
            node.bbox,
        );
    }
    for pair in nodes.windows(2) {
        let [first, second]: [BoundingBox; 2] = [pair[0].bbox, pair[1].bbox];
        assert!(
            first.x + first.width <= second.x + ROUNDING,
            "원본 순서에서 앞뒤 노드가 겹쳤다. {first:?}, {second:?}"
        );
    }
}

#[test]
fn inline_move_saved_shapes_keep_their_text_row_and_neighbor_order() {
    for filename in ["before.hwpx", "after.hwpx"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(FIXTURES)
            .join(filename);
        let doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(doc.page_count(), 1, "{filename}의 한컴 Print 쪽수");
        let tree = doc.build_page_render_tree(0).unwrap();
        let col = only_node(
            &find_nodes(&tree.root, |node| {
                matches!(node.node_type, RenderNodeType::Column(0))
            }),
            "본문 단",
        );
        let rectangles = find_nodes(
            &tree.root,
            |node| matches!(&node.node_type, RenderNodeType::Rectangle(rect) if !rect.picture_border),
        );
        assert_eq!(rectangles.len(), 2);
        let textbox = only_node(
            &rectangles
                .iter()
                .copied()
                .filter(|node| {
                    node.children
                        .iter()
                        .any(|child| matches!(child.node_type, RenderNodeType::TextBox))
                })
                .collect::<Vec<_>>(),
            "글상자 외곽",
        );
        let shape = *rectangles
            .iter()
            .find(|node| !std::ptr::eq(**node, textbox))
            .unwrap();
        text_run(textbox, "글상자 내용");

        if filename == "before.hwpx" {
            let shape_line = body_line(col, 4);
            let textbox_line = body_line(col, 5);
            let tail = body_line(col, 6);
            assert_inline_sequence(
                shape_line,
                &[
                    text_run(shape_line, "도형: 앞"),
                    shape,
                    text_run(shape_line, "뒤"),
                ],
            );
            assert_inline_sequence(
                textbox_line,
                &[
                    text_run(textbox_line, "글상자: 앞"),
                    textbox,
                    text_run(textbox_line, "뒤"),
                ],
            );
            assert!(shape_line.bbox.y + shape_line.bbox.height <= textbox_line.bbox.y);
            assert!(textbox_line.bbox.y + textbox_line.bbox.height <= tail.bbox.y);
            text_run(tail, "새 자리: 가나다");
        } else {
            let line = body_line(col, 6);
            let table = only_node(
                &find_nodes(col, |node| {
                    matches!(&node.node_type, RenderNodeType::Table(t)
                    if t.para_index == Some(6) && t.control_index == Some(0))
                }),
                "이동한 표",
            );
            let picture = only_node(
                &find_nodes(line, |node| {
                    matches!(node.node_type, RenderNodeType::Image(_))
                }),
                "이동한 그림",
            );
            let equation = only_node(
                &find_nodes(line, |node| {
                    matches!(node.node_type, RenderNodeType::Equation(_))
                }),
                "이동한 수식",
            );
            assert_inline_sequence(
                line,
                &[
                    text_run(line, "새 자리: 가"),
                    table,
                    picture,
                    equation,
                    shape,
                    textbox,
                    text_run(line, "나다"),
                ],
            );
            text_run(table, "표 내용");
        }
    }
}
