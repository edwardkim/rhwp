//! 같은 문단에 있는 두 표와 다음 제목 표는 보도 일시의 행을 가리지 않아야 한다.
//! 한컴 인쇄본의 표 테두리와 실제 HWPX 개체의 상대 배치를 대조한다.
use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

fn bounds(node: &RenderNode, paragraph: usize, index: usize) -> Option<&BoundingBox> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(paragraph)
            && table.control_index == Some(index)
            && table.cell_context.is_none()
        {
            return Some(&node.bbox);
        }
    }
    node.children
        .iter()
        .find_map(|child| bounds(child, paragraph, index))
}

#[test]
fn release_schedule_clears_the_float_and_precedes_the_title() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/institution-rendering/moe-grading-standards-2026.hwpx"
    ))
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let header = bounds(&tree.root, 1, 0).unwrap();
    let schedule = bounds(&tree.root, 1, 1).unwrap();
    let title = bounds(&tree.root, 2, 0).unwrap();
    assert!(
        schedule.y >= header.y + header.height,
        "{schedule:?} overlaps {header:?}"
    );
    assert!(
        title.y >= schedule.y + schedule.height,
        "{title:?} overlaps {schedule:?}"
    );
}
