//! 관계형 검사로 일자리행정통계의 그림이 차지하는 행 높이와 표의 바깥 여백을 확인한다.
//! 주석 갱신 2026-12-13 16:16 KST (신규 파일)
//!
//! `samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx`
//! 한컴 2020 직접 인쇄본 `pdf/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart-2020.pdf`
//! 대비 devel 4f21e105a5 Native Skia 96 DPI, 2px 실루엣 보정 전 일치율은
//! 14쪽 96.59%, 21쪽 95.09%다. 한컴은 두 표 모두 그림이 끝나는 행 경계를
//! 그대로 두고 다른 행의 원본 높이도 보존했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::{control::Control, table::Table};
use rhwp::renderer::{
    hwpunit_to_px,
    render_tree::{RenderNode, RenderNodeType as Kind},
};
use rhwp::DocumentCore;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx");
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn source_table(core: &DocumentCore, paragraph: usize) -> &Table {
    let [Control::Table(table)] = core.document().sections[0].paragraphs[paragraph]
        .controls
        .as_slice()
    else {
        panic!("문단 {paragraph}의 원본 표");
    };
    table
}

fn only_child(node: &RenderNode, predicate: impl Fn(&Kind) -> bool) -> &RenderNode {
    let mut nodes = node
        .children
        .iter()
        .filter(|node| predicate(&node.node_type));
    let child = nodes.next().expect("해당 쪽의 원본 개체 누락");
    assert!(nodes.next().is_none(), "같은 개체 중복");
    child
}

fn column(root: &RenderNode) -> &RenderNode {
    let body = only_child(root, |kind| matches!(kind, Kind::Body { .. }));
    only_child(body, |kind| matches!(kind, Kind::Column(_)))
}

fn table(column: &RenderNode, paragraph: usize) -> &RenderNode {
    only_child(
        column,
        |kind| matches!(kind, Kind::Table(t) if t.para_index == Some(paragraph) && t.control_index == Some(0)),
    )
}

fn cell(table: &RenderNode, row: u16, col: u16) -> &RenderNode {
    only_child(
        table,
        |kind| matches!(kind, Kind::TableCell(c) if (c.row, c.col) == (row, col)),
    )
}

fn bottom(node: &RenderNode) -> f64 {
    node.bbox.y + node.bbox.height
}

fn same(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 0.01, "{actual} != {expected}");
}

#[test]
fn a_picture_can_close_either_row_without_shrinking_the_other_one() {
    let core = core();
    // 14쪽 첫 행은 위 안 여백 566 + 오프셋 1670 + 그림 15151로 닫힌다.
    // 21쪽 끝 행은 앵커 줄 800 + 오프셋 2474 + 그림 9929로 닫힌다.
    for (page, pi, closing_row, following) in [(14, 74, 0, 76), (21, 153, 1, 156)] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let col = column(&tree.root);
        let frame = table(col, pi);
        let source = source_table(&core, pi);
        same(
            frame.bbox.height,
            hwpunit_to_px(source.common.height as i32, 96.0),
        );
        for row in 0..2 {
            let chart = cell(frame, row, 1);
            let text = cell(frame, row, 0);
            let picture = only_child(chart, |kind| matches!(kind, Kind::Image(_)));
            same(text.bbox.y, chart.bbox.y);
            same(bottom(text), bottom(chart));
            assert!(picture.bbox.y >= chart.bbox.y && bottom(picture) <= bottom(chart) + 0.01);
            if row == closing_row {
                same(bottom(picture), bottom(chart));
            } else {
                let declared = source.cell_at(row, 0).unwrap().height;
                same(text.bbox.height, hwpunit_to_px(declared as i32, 96.0));
            }
        }
        same(bottom(cell(frame, 0, 0)), cell(frame, 1, 0).bbox.y);
        assert!(bottom(frame) <= table(col, following).bbox.y);
    }

    // 대조군인 12쪽의 가운데 정렬 그림은 위아래 모두 여유를 둔다.
    let tree = core.build_page_render_tree(11).unwrap();
    let chart = cell(table(column(&tree.root), 58), 0, 1);
    let picture = only_child(chart, |kind| matches!(kind, Kind::Image(_)));
    let declared = source_table(&core, 58).cell_at(0, 1).unwrap().height;
    same(chart.bbox.height, hwpunit_to_px(declared as i32, 96.0));
    assert!(picture.bbox.y > chart.bbox.y && bottom(picture) < bottom(chart));
}
