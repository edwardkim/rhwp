//! 관계형 검사. 저장 최소 글줄 폭을 쓰는 좁은 칸의 숫자 소속과 쪽 안 배치를 확인한다.
//! 주석 갱신: 2026-12-03 14:49 KST.
//! 한컴 2020 Print 원본 31쪽의 Native 실루엣 85.93% → 100.00%를 근거로 삼는다.
//! 이 합성 표본에는 PDF 일치율이나 픽셀 고정값을 적용하지 않는다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::style::Alignment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn synthetic_cell() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 HWP 문서");
    core.create_table_native(0, 0, 0, 1, 1).expect("표 생성");
    let table_index = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|control| matches!(control, Control::Table(_)))
        .expect("표 주소");
    core.insert_text_in_cell_native(0, 0, table_index, 0, 0, 0, "700")
        .expect("칸 글 삽입");
    let mut document = core.document().clone();
    let Some(Control::Table(table)) = document.sections[0].paragraphs[0]
        .controls
        .iter_mut()
        .find(|control| matches!(control, Control::Table(_)))
    else {
        panic!("표가 생성되지 않았다");
    };
    table.raw_ctrl_data.clear();
    table.common.width = 2019;
    table.padding.left = 138;
    table.padding.right = 138;
    let cell = &mut table.cells[0];
    cell.width = 2019;
    cell.apply_inner_margin = false;
    let paragraph = &mut cell.paragraphs[0];
    let style = &mut document.doc_info.para_shapes[paragraph.para_shape_id as usize];
    style.raw_data = None;
    style.margin_left = 3000;
    style.alignment = Alignment::Center;
    let font = &mut document.doc_info.char_shapes[paragraph.char_shapes[0].char_shape_id as usize];
    font.raw_data = None;
    font.base_size = 700;
    let line = &mut paragraph.line_segs[0];
    line.column_start = 0;
    line.segment_width = 1440;
    line.line_height = 700;
    line.text_height = 700;
    line.baseline_distance = 595;
    line.tag = 0x0006_0000;
    let bytes = rhwp::serializer::serialize_hwp(&document).expect("HWP 저장");
    DocumentCore::from_bytes(&bytes).expect("저장된 HWP를 다시 연다")
}

fn find<'a>(node: &'a RenderNode, pred: &dyn Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pred(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, pred))
}

#[test]
fn saved_minimum_width_keeps_digits_together_inside_the_cell() {
    let core = synthetic_cell();
    let tree = core.build_page_render_tree(0).expect("첫 쪽 렌더 트리");
    let cell = find(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::TableCell(_))
    })
    .expect("표 칸");
    let digits = find(
        cell,
        &|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "700"),
    )
    .expect("숫자가 하나의 저장 줄을 소유한다");
    assert!(digits.bbox.x >= cell.bbox.x);
    assert!(digits.bbox.x + digits.bbox.width <= cell.bbox.x + cell.bbox.width);
}
