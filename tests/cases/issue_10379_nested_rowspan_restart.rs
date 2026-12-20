//! #10379: 세로 병합이 시작되는 행의 옆 칸은 저장된 문단 경계에서 나뉜다.
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wasm_api::HwpDocument;

const INPUT: &[u8] = include_bytes!("../../samples/issue-10379/nested-rowspan-restart.hwp");

#[test]
fn nested_rowspan_preserves_sibling_paragraph_restart() {
    let pages = page_text(INPUT);
    assert_eq!(
        pages,
        [
            "A1 Slot 1 A2 Slot 2 A3 Slot 3 Group Red Blue Green Violet",
            "Grey Gold Silver Orange End Y End Z"
        ]
    );
}

fn first_table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        return Some(node);
    }
    node.children.iter().find_map(first_table)
}

fn nested_fragment(root: &RenderNode) -> (&RenderNode, &RenderNode) {
    let parent = first_table(root).unwrap();
    let host = parent
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::TableCell(_)))
        .unwrap();
    (host, first_table(host).unwrap())
}

#[test]
fn continuation_spans_the_three_right_cells_without_overlap() {
    // 칸과 글줄의 끝점을 각각 더할 때 생기는 부동소수점 오차만 허용한다.
    const EPS: f64 = 1e-6;
    let doc = HwpDocument::new(INPUT).unwrap();
    let tree = doc.build_page_render_tree(1).unwrap();
    let (host, child) = nested_fragment(&tree.root);
    let cell = |row, col| {
        child.children.iter().find(|n| {
            matches!(&n.node_type, RenderNodeType::TableCell(c) if (c.row, c.col) == (row, col))
        }).unwrap()
    };
    // 한글 2024 인쇄본 2쪽: 왼쪽 병합 칸은 Grey부터 End Z까지 이어진다.
    let merged = &cell(3, 0).bbox;
    assert!(host.bbox.contains(merged));
    let mut edge = merged.y;
    for (row, expected) in [(3, "Grey Gold Silver Orange"), (4, "End Y"), (5, "End Z")] {
        let right = cell(row, 1);
        let bounds = &right.bbox;
        assert!(host.bbox.contains(bounds));
        assert!((bounds.x - (merged.x + merged.width)).abs() < EPS);
        assert!(
            (bounds.y - edge).abs() < EPS,
            "row={row}, top={}, edge={edge}",
            bounds.y
        );
        let mut text = Vec::new();
        let mut bottom = bounds.y;
        for line in &right.children {
            if !matches!(line.node_type, RenderNodeType::TextLine(_)) {
                continue;
            }
            assert!(line.bbox.y >= bottom - EPS, "row={row}, overlap");
            bottom = line.bbox.y + line.bbox.height;
            for run in &line.children {
                if let RenderNodeType::TextRun(t) = &run.node_type {
                    let b = &run.bbox;
                    assert!(
                        b.y >= line.bbox.y - EPS
                            && b.y + b.height <= bottom + EPS
                            && b.x >= bounds.x - EPS
                            && b.x + b.width <= bounds.x + bounds.width + EPS,
                        "row={row}, text={}, run={b:?}",
                        t.text
                    );
                    text.push(t.text.as_str());
                }
            }
        }
        assert_eq!(text.join(" "), expected);
        edge = bounds.y + bounds.height;
        assert!(
            bottom <= edge + EPS,
            "row={row}, bottom={bottom}, edge={edge}"
        );
    }
    assert!((merged.y + merged.height - edge).abs() < EPS);
}

#[test]
fn opening_fragment_uses_the_parent_band_for_both_cells() {
    let doc = HwpDocument::new(INPUT).unwrap();
    let tree = doc.build_page_render_tree(0).unwrap();
    let (host, child) = nested_fragment(&tree.root);
    // 한글 2024 인쇄본: 첫 조각의 안쪽 표는 바깥 칸 하단의 한쪽 여백에서 닫힌다.
    // 이 예제는 아래 안여백과 바깥여백이 모두 0이며 쪽 조각 inset은 100 HWPUNIT이다.
    let end = host.bbox.y + host.bbox.height - 100.0 * 96.0 / 7200.0;
    let cells: Vec<_> = child
        .children
        .iter()
        .filter(|n| matches!(&n.node_type, RenderNodeType::TableCell(c) if c.row == 3))
        .collect();
    assert_eq!(cells.len(), 2);
    for cell in cells {
        let bottom = cell.bbox.y + cell.bbox.height;
        assert!((bottom - end).abs() < 0.5, "cell={bottom}, frame={end}");
        let lines: Vec<_> = cell
            .children
            .iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::TextLine(_)))
            .collect();
        let top_space = lines.first().unwrap().bbox.y - cell.bbox.y;
        let last = &lines.last().unwrap().bbox;
        let bottom_space = bottom - last.y - last.height;
        assert!(
            (top_space - bottom_space).abs() < 0.5,
            "top={top_space}, bottom={bottom_space}"
        );
    }
}

fn table_in(paragraphs: &mut [Paragraph]) -> &mut Table {
    paragraphs
        .iter_mut()
        .flat_map(|p| &mut p.controls)
        .find_map(|ctrl| match ctrl {
            Control::Table(t) => Some(t.as_mut()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn declared_frame_ends_before_span_start() {
    let mut doc = rhwp::parser::parse_document(INPUT).unwrap();
    let section = &mut doc.sections[0];
    section.raw_stream = None;
    let outer = table_in(&mut section.paragraphs);
    let inner = table_in(&mut outer.cells[0].paragraphs);
    // 첫 세 행이 저장된 개체 높이를 모두 채우면 넷째 행은 다음 쪽에서 시작한다.
    let height: u32 = (0..3)
        .map(|row| {
            inner
                .cells
                .iter()
                .filter(|c| c.row == row)
                .map(|c| c.height)
                .max()
                .unwrap()
        })
        .sum();
    let declared = height + 2 * inner.cell_spacing as u32;
    assert_ne!(inner.common.height, declared);
    inner.common.height = declared;
    inner.raw_ctrl_data[16..20].copy_from_slice(&declared.to_le_bytes());
    let bytes = rhwp::serializer::serialize_document(&doc).unwrap();
    let mut stored = rhwp::parser::parse_document(&bytes).unwrap();
    let outer = table_in(&mut stored.sections[0].paragraphs);
    assert_eq!(
        table_in(&mut outer.cells[0].paragraphs).common.height,
        declared
    );
    let pages = page_text(&bytes);
    assert_eq!(pages[0], "A1 Slot 1 A2 Slot 2 A3 Slot 3");
    assert!(pages[1].starts_with("Group Red"), "{pages:?}");
}

#[test]
fn later_paragraph_restart_does_not_authorize_an_earlier_line_cut() {
    let mut doc = rhwp::parser::parse_document(INPUT).unwrap();
    let section = &mut doc.sections[0];
    section.raw_stream = None;
    let outer = table_in(&mut section.paragraphs);
    let inner = table_in(&mut outer.cells[0].paragraphs);
    // 뒤쪽 Grey 문단의 재시작은 그대로 두고 Blue 문단 중간에도 재시작을 넣는다.
    let para = &mut inner.cell_at_mut(3, 1).unwrap().paragraphs[1];
    let mut second = para.line_segs[0].clone();
    second.text_start = 2;
    second.vertical_pos = 0;
    para.line_segs.push(second);
    let bytes = rhwp::serializer::serialize_document(&doc).unwrap();
    let mut stored = rhwp::parser::parse_document(&bytes).unwrap();
    let outer = table_in(&mut stored.sections[0].paragraphs);
    let inner = table_in(&mut outer.cells[0].paragraphs);
    assert_eq!(
        inner.cell_at(3, 1).unwrap().paragraphs[1].line_segs.len(),
        2
    );
    let pages = page_text(&bytes);
    assert_eq!(pages[0], "A1 Slot 1 A2 Slot 2 A3 Slot 3");
}

fn page_text(bytes: &[u8]) -> Vec<String> {
    let doc = HwpDocument::new(bytes).unwrap();
    let pages: Vec<_> = (0..doc.page_count())
        .map(|page| {
            let layout: serde_json::Value =
                serde_json::from_str(&doc.get_page_text_layout(page).unwrap()).unwrap();
            layout["runs"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|run| run["text"].as_str().unwrap().split_whitespace())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    pages
}
