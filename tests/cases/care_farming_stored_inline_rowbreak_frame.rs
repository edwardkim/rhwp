//! 관계형·고정형 조판 회귀. 보존된 쪽수와 원본 HU에서 계산한 요약 상자·후속 본문의 관계를 검사한다.
//! 주석 갱신 2026-12-11T08:45:49+09:00. 직전 파일 커밋 2026-12-11T04:54:59+09:00 (99cbb95f8aa).
//! 2026-12-11 측정 raw(PDFium, 96 DPI, 2 px). 1쪽 Native 98.38%, fresh WASM 96.65%.
//! 28쪽 Native 99.22%, fresh WASM 99.57%. 전37쪽 최저 Native 93.21%, fresh WASM 93.46%.
//! 근거는 `mydocs/pr/assets/care-farming-stored-rowbreak-box/README.md`에 있다.

use std::path::Path;

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::{Table, TablePageBreak};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::renderer::{hwpunit_to_px, DEFAULT_DPI};
use rhwp::DocumentCore;

fn load(sample: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).expect("원본 HWPX")).unwrap();
    core.set_hangul2024_compat(false);
    core
}

fn find<'a>(
    node: &'a RenderNode,
    predicate: &impl Fn(&RenderNode) -> bool,
) -> Option<&'a RenderNode> {
    if predicate(node) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find(child, predicate))
}

fn table(node: &RenderNode, host: usize) -> &RenderNode {
    find(node, &|node| {
        matches!(&node.node_type, RenderNodeType::Table(table)
            if table.para_index == Some(host) && table.control_index == Some(0)
            && table.cell_context.is_none())
    })
    .expect("원본 호스트가 소유한 표")
}

fn source_table(host: &Paragraph) -> &Table {
    let Control::Table(table) = &host.controls[0] else {
        panic!("호스트 문단의 표");
    };
    table
}

fn assert_hu(actual: f64, expected: i32, name: &str) {
    let expected_px = hwpunit_to_px(expected, DEFAULT_DPI);
    assert!(
        (expected_px - actual).abs() <= hwpunit_to_px(2, DEFAULT_DPI),
        "{name}: 실제 {actual:.4} px, 원본 {expected} HU ({expected_px:.4} px)"
    );
}

#[test]
fn closed_inline_cell_uses_the_saved_outer_height_for_its_bottom_rule() {
    let core = load("samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx");
    assert_eq!(core.page_count(), 37);
    let paragraphs = &core.document().sections[0].paragraphs;
    let page = core.build_page_render_tree(27).unwrap();
    for index in [483, 495] {
        let host = &paragraphs[index];
        let source = source_table(host);
        assert_eq!(source.page_break, TablePageBreak::RowBreak);
        assert!(source.common.treat_as_char);
        let [cell] = source.cells.as_slice() else {
            panic!("요약 상자는 한 칸 표");
        };
        assert!(cell.height < source.common.height);
        let last = cell.paragraphs.last().unwrap().line_segs.last().unwrap();
        let height = last.vertical_pos
            + last.line_height
            + cell.effective_vertical_padding_hu(&source.padding);
        assert_eq!(height as u32, source.common.height);

        let rendered = table(&page.root, index);
        assert_hu(rendered.bbox.height, height, "표 본체");
        let rendered_cell = rendered
            .children
            .iter()
            .find(|child| matches!(&child.node_type, RenderNodeType::TableCell(_)))
            .unwrap();
        assert_hu(rendered_cell.bbox.height, height, "요약 상자의 칸");
        let mut rules = rendered.children.iter().filter_map(|child| {
            if let RenderNodeType::Line(line) = &child.node_type {
                if line.x2 > line.x1 && line.y1 == line.y2 {
                    return Some(line.y1);
                }
            }
            None
        });
        let top = rules.next().expect("수평 테두리");
        let bottom = rules.next().expect("반대쪽 수평 테두리");
        assert_hu((bottom - top).abs(), height, "상·하단 괘선 사이");

        let next = &paragraphs[index + 1];
        let next_line = find(&page.root, &|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.para_index == Some(index + 1))
        })
        .expect("같은 쪽의 후속 본문 줄");
        let saved_distance = next.line_segs[0].vertical_pos
            - host.line_segs[0].vertical_pos
            - i32::from(source.outer_margin_top);
        assert_hu(
            next_line.bbox.y - rendered.bbox.y,
            saved_distance,
            "후속 본문 시작",
        );
    }

    // 1쪽 다행 CELL 표의 행은 개별 cellSz에 맞는다.
    let cover = core.build_page_render_tree(0).unwrap();
    let cover_table = table(&cover.root, 7);
    let source = source_table(&paragraphs[7]);
    assert_eq!(source.page_break, TablePageBreak::RowBreak);
    assert_eq!(source.row_count, 3);
    for cell in &source.cells {
        let rendered = cover_table
            .children
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::TableCell(rendered)
                if rendered.row == cell.row && rendered.col == cell.col)
            })
            .expect("표지의 개별 행");
        assert_hu(rendered.bbox.height, cell.height as i32, "표지 행");
    }
}

#[test]
fn inline_row_with_a_saved_line_restart_keeps_its_measured_padding_and_ink() {
    let mut core = load("samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx");
    let mut document = core.document().clone();
    let Control::Table(source) = &mut document.sections[0].paragraphs[495].controls[0] else {
        panic!("요약 상자를 만드는 원본 표");
    };
    let cell = &mut source.cells[0];
    let declared_height = source.common.height as i32;
    let first_line = cell.paragraphs[0].clone();
    assert_eq!(first_line.line_segs[0].vertical_pos, 0);
    cell.paragraphs.insert(1, first_line);

    // 마지막 줄과 여백은 여전히 절대 높이에 닫힌다. 그 앞의 다시 시작하는
    // 줄은 단일 저장 좌표계를 보증할 수 없으므로 내용으로 행 높이를 측정한다.
    let last = cell.paragraphs.last().unwrap().line_segs.last().unwrap();
    assert_eq!(
        last.vertical_pos + last.line_height + cell.effective_vertical_padding_hu(&source.padding),
        declared_height
    );
    core.set_document(document);
    let page = core.build_page_render_tree(27).unwrap();
    let rendered = table(&page.root, 495);
    assert!(rendered.bbox.height > hwpunit_to_px(declared_height, DEFAULT_DPI));
}
