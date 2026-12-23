//! 한컴 2024 Hancom PDF Print의 가로 인라인 사각형과 후속 문단 좌표(96 DPI).
//! 원본 폭 2,005/1,440/1,441 HU의 여러 줄과 기존 한 줄 대조군을 함께 검사한다.
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn collect_boxes<'a>(node: &'a RenderNode, boxes: &mut Vec<(&'a RenderNode, &'a RenderNode)>) {
    for child in &node.children {
        if matches!(child.node_type, RenderNodeType::TextBox) {
            boxes.push((node, child));
        }
        collect_boxes(child, boxes);
    }
}

fn collect_next_paragraphs(node: &RenderNode, origins: &mut Vec<f64>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let text = node
            .children
            .iter()
            .filter_map(|child| {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    Some(run.text.as_str())
                } else {
                    None
                }
            })
            .collect::<String>();
        if text == "Next paragraph." {
            origins.push(node.bbox.y);
        }
    }
    for child in &node.children {
        collect_next_paragraphs(child, origins);
    }
}

#[test]
fn multiline_inline_box_grows_the_host_row_and_following_paragraph() {
    let source = include_bytes!("../../samples/issue10684/multiline-inline-box.hwpx");
    let mut core = DocumentCore::from_bytes(source).unwrap();
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 1);
    let tree = core.build_page_render_tree(0).unwrap();
    let mut boxes = Vec::new();
    collect_boxes(&tree.root, &mut boxes);
    let expected = [
        (" XX", 2, 26.71, 34.68, 132.18, 175.38),
        (" XYZ", 3, 19.19, 55.94, 196.11, 260.66),
        (" XYZ", 3, 19.19, 55.94, 281.29, 345.94),
        (" i", 1, 18.07, 18.06, 366.64, 393.46),
        (" y", 1, 18.07, 18.06, 413.95, 440.82),
    ];
    assert_eq!(boxes.len(), expected.len());
    let mut next = Vec::new();
    collect_next_paragraphs(&tree.root, &mut next);
    assert_eq!(next.len(), expected.len());
    for (((shape, textbox), (text, rows, width, height, top, following)), next_y) in
        boxes.iter().zip(expected).zip(next)
    {
        let lines: Vec<_> = textbox
            .children
            .iter()
            .filter(|child| matches!(child.node_type, RenderNodeType::TextLine(_)))
            .collect();
        assert_eq!(lines.len(), rows, "{text}");
        let actual = lines
            .iter()
            .flat_map(|line| &line.children)
            .filter_map(|child| {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    Some(run.text.as_str())
                } else {
                    None
                }
            })
            .collect::<String>();
        assert_eq!(actual, text);
        assert!((shape.bbox.width - width).abs() <= 1.0);
        assert!((shape.bbox.height - height).abs() <= 1.0);
        assert!((shape.bbox.y - top).abs() <= 1.0);
        assert!((next_y - following).abs() <= 1.0);
        assert!(next_y > shape.bbox.y + shape.bbox.height);
    }
    // 렌더 투영을 계산한 뒤에도 원본 HWPX의 선언 크기와 저장 줄 부재는 유지한다.
    for paragraph in &core.document().sections[0].paragraphs {
        for control in &paragraph.controls {
            if let Control::Shape(shape) = control {
                assert_eq!(shape.common().height, 1356);
                let text_box = shape.drawing().unwrap().text_box.as_ref().unwrap();
                assert!(text_box.paragraphs[0].line_segs.is_empty());
            }
        }
    }
}
