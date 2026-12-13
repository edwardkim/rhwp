//! 관계형 검사로 일자리행정통계의 그림이 차지하는 행 높이와 표의 바깥 여백을 확인한다.
//! 주석 갱신 2026-12-13 18:12:33 KST (직전 변경 bf9d28be765 2026-12-13 16:18:06 +0900)
//! 한컴 2020 독립 Print와 96 DPI로 렌더링한 2px 실루엣 원값을 비교했다.
//! - 156793334 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 17:30 KST Native Skia 12쪽 98.98%, 14쪽 99.82%, 21쪽 99.80%,
//!   44쪽 99.95%, 45쪽 99.94%, 46쪽 99.93%, 47쪽 99.94%, 48쪽 99.94%,
//!   49쪽 99.93%, 50쪽 99.91%, 51쪽 99.93%, 전체 66쪽 최저 98.18%.
//!   `mydocs/pr/assets/wmf-zero-advance-replacement-char/head/native/334_silhouette.tsv`
//!   2026-12-13 17:53 KST fresh WASM Canvas2D 12쪽 99.03%, 14쪽 99.83%, 21쪽 99.79%,
//!   44쪽 99.94%, 45쪽 99.93%, 46쪽 99.93%, 47쪽 99.92%, 48쪽 99.93%,
//!   49쪽 99.92%, 50쪽 99.90%, 51쪽 99.92%, 전체 66쪽 최저 98.17%.
//!   `mydocs/pr/assets/wmf-zero-advance-replacement-char/head/wasm/334_silhouette.tsv`
//!
//! `samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx`
//! 한컴 2020 직접 인쇄본 `pdf/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart-2020.pdf`
//! 대비 devel 4f21e105a5 Native Skia 96 DPI, 2px 실루엣 보정 전 일치율은
//! 14쪽 96.59%, 21쪽 95.09%다. 한컴은 두 표 모두 그림이 끝나는 행 경계를
//! 그대로 두고 다른 행의 원본 높이도 보존했다.
//! 분할 표 첫 조각은 48쪽 96.14%, 이어받기는 49쪽 99.93%였다. 한컴의 첫 괘선은
//! 48쪽 96.2px, 수정 전 94.5px였다. 바깥 위 여백이 없는 44쪽은 99.95%였다.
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

#[test]
fn each_fragment_opens_one_margin_but_only_the_first_owns_the_offset() {
    let core = core();
    // 한컴 44~47쪽과 48~51쪽은 같은 세로 오프셋을 가진다.
    // 첫 표에는 바깥 위 여백이 없고 두 번째 표에는 141 HU가 있다.
    for (first_page, pi) in [(44, 337), (48, 340)] {
        let source = source_table(&core, pi);
        let margin = hwpunit_to_px(i32::from(source.outer_margin_top), 96.0);
        let offset = hwpunit_to_px(source.common.vertical_offset as i32, 96.0);
        let mut rows = Vec::new();
        for part in 0..4 {
            let tree = core.build_page_render_tree(first_page + part - 1).unwrap();
            let col = column(&tree.root);
            let frame = table(col, pi);
            let host =
                |kind: &Kind| matches!(kind, Kind::TextLine(line) if line.para_index == Some(pi));
            if part == 0 {
                let title = only_child(col, host);
                assert!(bottom(title) <= frame.bbox.y);
                same(frame.bbox.y - title.bbox.y, offset + margin);
            } else {
                assert!(!col.children.iter().any(|node| host(&node.node_type)));
                same(frame.bbox.y - col.bbox.y, margin);
            }
            assert!(bottom(frame) <= bottom(col));

            // 일자리 열은 첫 세 행을 합친 제목을 반복한다. 제목 아래의 각
            // 데이터 행은 원문 순서대로 네 조각 중 한 곳에만 있어야 한다.
            let mut cells = frame
                .children
                .iter()
                .filter_map(|node| match &node.node_type {
                    Kind::TableCell(c) if c.col == 2 => Some(c.row),
                    _ => None,
                });
            assert_eq!(cells.next(), Some(0));
            rows.extend(cells);
            if part == 0 {
                assert_eq!(rows.last(), Some(&52), "한컴과 같은 행에서 이어받기");
            }
            if part == 3 {
                let next = only_child(
                    col,
                    |kind| matches!(kind, Kind::TextLine(line) if line.para_index == Some(pi + 1)),
                );
                assert!(bottom(frame) <= next.bbox.y);
            }
        }
        assert_eq!(rows, (3..source.row_count).collect::<Vec<_>>());
    }
}
