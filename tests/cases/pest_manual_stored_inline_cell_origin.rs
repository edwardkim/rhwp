//! 관계형·고정형. 농진청 예찰 매뉴얼 19쪽의 온전한 중첩 표와 바깥 칸.
//! 한컴 2020 인쇄본을 96 DPI로 환산한 중첩 표의 위·가운데·아래 선은 약
//! 207.45, 329.56, 530.46 px이다. 아래 검사는 같은 표의 원본 띠와 배치를 대조한다.

use std::path::Path;

use rhwp::model::control::Control;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const OUTER_PARAGRAPH: usize = 182;
const PAGE: u32 = 18;
const DPI: f64 = 96.0;

fn outer_table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::Table(table)
        if table.para_index == Some(OUTER_PARAGRAPH) && table.control_index == Some(0))
    {
        return Some(node);
    }
    node.children.iter().find_map(outer_table)
}

fn assert_hu(actual: f64, expected: i32, edge: &str) {
    assert!(
        (actual - hwpunit_to_px(expected, DPI)).abs() <= hwpunit_to_px(2, DPI),
        "{edge}: {actual:.6} px, 원본 {expected} HU"
    );
}

#[test]
fn complete_interior_cell_paints_the_stored_inline_host_lead() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/crop-protection/rda-pest-scouting-manual-2025.hwpx");
    let core = DocumentCore::from_bytes(&std::fs::read(source).unwrap()).unwrap();
    assert_eq!(core.page_count(), 38);

    let Control::Table(source_table) =
        &core.document().sections[0].paragraphs[OUTER_PARAGRAPH].controls[0]
    else {
        panic!("19쪽 가족과 숙주 범위를 담은 바깥 표");
    };
    let source_cell = source_table.cell_at(1, 1).expect("온전하게 수용된 중간 칸");
    let [host] = source_cell.paragraphs.as_slice() else {
        panic!("중첩 표의 유일한 호스트 문단");
    };
    let [line] = host.line_segs.as_slice() else {
        panic!("중첩 표를 소유한 저장 줄");
    };
    let [Control::Table(child)] = host.controls.as_slice() else {
        panic!("호스트가 소유한 글자처럼 취급 표");
    };
    let pad = source_cell.effective_padding(&source_table.padding);
    let child_height = i32::try_from(child.common.height).unwrap();
    assert!(child.common.treat_as_char && line.vertical_pos > 0);
    assert_eq!(
        line.line_height,
        child_height + i32::from(child.outer_margin_top) + i32::from(child.outer_margin_bottom)
    );

    let page = core.build_page_render_tree(PAGE).unwrap();
    let table = outer_table(&page.root).expect("19쪽의 바깥 표 조각");
    let cell = table
        .children
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TableCell(cell)
            if cell.row == 1 && cell.col == 1)
        })
        .expect("19쪽의 바깥 칸");
    let mut children = cell
        .children
        .iter()
        .filter(|node| matches!(&node.node_type, RenderNodeType::Table(_)));
    let nested = children.next().expect("19쪽의 중첩 표");
    assert!(children.next().is_none(), "중첩 표를 한 번만 배치한다");

    assert_hu(
        nested.bbox.y - cell.bbox.y,
        i32::from(pad.top) + line.vertical_pos + i32::from(child.outer_margin_top),
        "바깥 칸 위에서 중첩 표 위까지의 저장 앞 간격",
    );
    assert_hu(nested.bbox.height, child_height, "중첩 표의 저장 본체 높이");
    assert_hu(
        cell.bbox.height,
        i32::from(pad.top) + line.vertical_pos + line.line_height + i32::from(pad.bottom),
        "온전한 바깥 칸의 높이",
    );
    assert_hu(
        cell.bbox.y + cell.bbox.height - nested.bbox.y - nested.bbox.height,
        i32::from(pad.bottom) + i32::from(child.outer_margin_bottom),
        "중첩 표 아래에서 바깥 칸 아래까지의 여백",
    );
}
