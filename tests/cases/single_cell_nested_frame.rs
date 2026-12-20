//! 바깥 셀의 테두리는 안 여백을 상속하거나 0으로 지정해도 남아야 한다.
//! 합성 문서 한 쪽에 같은 안쪽 표를 다섯 번 배치했다. 한컴 2020 인쇄본은
//! pdf/single-cell-frames/single-cell-frames-2020.pdf에서 확인할 수 있다.
use rhwp::document_core::DocumentCore;
use rhwp::paint::RenderProfile;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const HWP: &[u8] = include_bytes!("../fixtures/single-cell-frames/single-cell-frames.hwp");

fn cell_boxes(node: &RenderNode, boxes: &mut Vec<BoundingBox>) {
    if matches!(node.node_type, RenderNodeType::TableCell(_)) {
        boxes.push(node.bbox);
    }
    for child in &node.children {
        cell_boxes(child, boxes);
    }
}

// 표 여백 상속, 셀 여백 0, 셀 여백 지정, 선 없음, 오른쪽 선만 지정.
const OUTER: [[usize; 4]; 5] = [[1; 4], [1; 4], [1; 4], [0; 4], [0, 1, 0, 0]];

fn frame_edges(core: &DocumentCore, profile: RenderProfile) -> Vec<[usize; 4]> {
    assert_eq!(core.page_count(), 1);
    let mut boxes = Vec::new();
    cell_boxes(&core.build_page_render_tree(0).unwrap().root, &mut boxes);
    assert_eq!(boxes.len(), 10);
    let svg = core
        .render_page_svg_layer_with_profile_native(0, profile)
        .unwrap();
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let lines: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("line"))
        .map(|line| {
            ["x1", "y1", "x2", "y2"].map(|key| line.attribute(key).unwrap().parse::<f64>().unwrap())
        })
        .collect();
    // 여백이 없으면 두 상자가 원점을 공유한다. 각 변의 양 끝을 대조해
    // 안쪽 표의 짧은 선으로 바깥쪽 선 검사가 통과하지 않게 한다.
    // 인쇄 SVG는 용지 크기에 맞춰 좌표를 보정하므로 1px 미만의 차이를 허용한다.
    let strokes = |b: BoundingBox| {
        let (l, t, r, b) = (b.x, b.y, b.x + b.width, b.y + b.height);
        [[l, t, l, b], [r, t, r, b], [l, t, r, t], [l, b, r, b]].map(|edge| {
            lines
                .iter()
                .filter(|line| line.iter().zip(edge).all(|(a, b)| (a - b).abs() < 1.0))
                .count()
        })
    };

    boxes
        .chunks_exact(2)
        .map(|pair| {
            let (outer, inner) = (pair[0], pair[1]);
            assert!(outer.width > inner.width);
            assert_eq!(strokes(inner), [1; 4], "{profile:?} inner");
            strokes(outer)
        })
        .collect()
}

#[test]
fn single_cell_wrapper_paints_only_its_declared_edges() {
    let core = DocumentCore::from_bytes(HWP).unwrap();
    assert_eq!(frame_edges(&core, RenderProfile::Screen), OUTER);
    assert_eq!(frame_edges(&core, RenderProfile::Print), OUTER);
}

#[test]
fn nested_cell_edit_preserves_the_enclosing_frame() {
    let mut core = DocumentCore::from_bytes(HWP).unwrap();
    core.insert_text_in_cell_by_path(0, 2, &[(0, 0, 0), (0, 0, 0)], 5, "X")
        .unwrap();
    assert_eq!(frame_edges(&core, RenderProfile::Screen), OUTER);
    for bytes in [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        assert_eq!(
            frame_edges(
                &DocumentCore::from_bytes(&bytes).unwrap(),
                RenderProfile::Print
            ),
            OUTER
        );
    }
}

#[test]
fn absent_cell_border_does_not_select_the_first_style() {
    use rhwp::model::control::Control;

    let mut core = DocumentCore::from_bytes(HWP).unwrap();
    let doc = core.document_mut();
    let section = &mut doc.sections[0];
    // 여백을 직접 지정한 세 번째 표에서 셀의 테두리 참조만 지운다.
    let Control::Table(table) = &mut section.paragraphs[6].controls[0] else {
        panic!("expected the third enclosing table");
    };
    let cell = &mut table.cells[0];
    assert!(cell.apply_inner_margin);
    let index = usize::from(cell.border_fill_id - 1);
    doc.doc_info.border_fills[0] = doc.doc_info.border_fills[index].clone();
    cell.border_fill_id = 0;
    doc.doc_info.raw_stream = None;
    section.raw_stream = None;
    let bytes = rhwp::serializer::serialize_hwp(doc).unwrap();
    let reopened = DocumentCore::from_bytes(&bytes).unwrap();
    let mut expected = OUTER;
    expected[2] = [0; 4];
    assert_eq!(frame_edges(&reopened, RenderProfile::Screen), expected);
}
