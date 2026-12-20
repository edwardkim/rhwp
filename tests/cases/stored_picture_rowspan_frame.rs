//! 독립 한컴 2020 Print의 병합 그림 표 괘선과 그림 위치를 보호한다.

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn policy_summary_table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::Table(table)
        if table.section_index == Some(0)
            && table.para_index == Some(337)
            && table.control_index == Some(0)
            && table.cell_context.is_none())
    {
        return Some(node);
    }
    node.children.iter().find_map(policy_summary_table)
}

#[test]
fn inline_picture_table_keeps_the_printed_rowspan_boundaries() {
    let input = include_bytes!(
        "../../mydocs/pr/assets/government-plans/rda-2025-work-plan/rda-2025-work-plan.hwpx"
    );
    let core = DocumentCore::from_bytes(input).expect("농촌진흥청 공식 HWPX");
    assert_eq!(core.page_count(), 21, "독립 Print와 같은 쪽 수");
    let page = core.build_page_render_tree(20).expect("독립 Print 21쪽");
    let table = policy_summary_table(&page.root).expect("21쪽 병합 그림 표");

    for (row, expected_y) in [
        (2, 197.0),
        (3, 286.8),
        (5, 341.0),
        (7, 430.8),
        (9, 484.4),
        (11, 574.2),
        (13, 627.9),
        (14, 717.7),
        (16, 771.9),
        (17, 861.7),
        (19, 915.9),
        (20, 1005.7),
    ] {
        let cell = table
            .children
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::TableCell(cell)
                if cell.row == row && cell.col == 2)
            })
            .expect("그림 및 설명 행의 첫 칸");
        assert!(
            (cell.bbox.y - expected_y).abs() <= 2.0,
            "행 {row}의 독립 Print 경계: {:.2}px, 기대 {expected_y}px",
            cell.bbox.y
        );
    }
    assert!(
        (table.bbox.y + table.bbox.height - 1044.3).abs() <= 2.0,
        "표 높이와 아랫변을 유지"
    );

    let tractor_cell = table
        .children
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TableCell(cell)
                if cell.row == 13 && cell.col == 3)
        })
        .expect("숫자 8과 트랙터 그림이 있는 칸");
    let tractor_top = tractor_cell
        .children
        .iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::Image(_)))
        .expect("트랙터 그림")
        .bbox
        .y;
    let digit_baseline = tractor_cell
        .children
        .iter()
        .flat_map(|line| &line.children)
        .find_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) if run.text == "8" => Some(node.bbox.y + run.baseline),
            _ => None,
        })
        .expect("숫자 8의 기준선");
    // 원본 음수 오프셋과 0 오프셋을 독립 Print하면 그림 상단과 글자 기준선이 같다.
    assert!(
        (tractor_top - 652.247).abs() <= 2.0,
        "트랙터의 독립 Print 상단: {tractor_top:.2}px"
    );
    let gap = tractor_top - digit_baseline;
    assert!(
        (gap - 4.887).abs() <= 2.0,
        "숫자 8 기준선에서 트랙터 상단까지: {gap:.2}px"
    );
}
