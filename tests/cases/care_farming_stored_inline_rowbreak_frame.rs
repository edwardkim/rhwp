//! 농촌진흥청 치유농업 시행계획 28쪽의 닫힌 인라인 CELL 표.
//! 한컴 2020 Print의 아래쪽 요약 테두리 높이는 96 DPI에서 60.57 px이다.
//! 저장 개체 높이 4552 HU와 대응하며 초기 셀 높이 4252 HU보다 4 px 크다.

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
fn single_cell_rowbreak_still_has_two_saved_page_fragments() {
    // 한컴 Print hwpx_sample2-hwpx-2020.pdf의 19, 20쪽에도 같은 표가 나뉜다.
    let core = load("samples/hwpx_sample2.hwpx");
    assert_eq!(core.page_count(), 29);
    let source = source_table(&core.document().sections[0].paragraphs[182]);
    assert_eq!(source.page_break, TablePageBreak::RowBreak);
    for (page, present, absent) in [
        (18, "확인방법", "선착순의 방법"),
        (19, "선착순의 방법", "확인방법"),
    ] {
        let tree = core.build_page_render_tree(page).unwrap();
        let fragment = table(&tree.root, 182);
        let owns_text = |text| {
            find(fragment, &|node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(text))
            })
            .is_some()
        };
        assert!(owns_text(present));
        assert!(!owns_text(absent));
    }
}
