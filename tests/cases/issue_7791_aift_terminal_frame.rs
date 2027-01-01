//! 관계형 — #7791 표 뒤 저장 빈 줄과 다음 제목의 위치 및 순서.
//! 주석 갱신 2026-12-31T23:44:31+09:00. 직전 파일 커밋 2026-12-31T23:27:55+09:00 (d1f82a7481b18c9c7b201eae4ea5469aa0d43001).
//! Native Skia·fresh WASM Print를 독립 한컴 PDF에 96 DPI·PDFium·2px raw 실루엣으로 대조했다.
//! 측정 코드 be48607ad9444d8232df4f699c73832d9a34885d.
//! aift · 기준 mydocs/pr/assets/issue7445/aift74/aift-hwp-2020.pdf · 전체 74쪽.
//! 전쪽 최저 Native 98.48% / fresh WASM 98.49%.
//! 45쪽 Native 100.00% / fresh WASM 100.00%.
//! 전쪽 TSV와 대표 PNG는 mydocs/pr/assets/issues7789_7812/aift/에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn visit<'a>(node: &'a RenderNode, results: &mut Vec<&'a RenderNode>) {
    results.push(node);
    for child in &node.children {
        visit(child, results);
    }
}

#[test]
fn aift_completed_table_ends_before_its_saved_blank_line_and_heading() {
    let bytes = std::fs::read("mydocs/pr/assets/issue7445/aift74/aift.hwp").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let [table_source, blank_source, heading_source] =
        &core.document().sections[2].paragraphs[584..=586]
    else {
        panic!("original table and its successors");
    };
    let [Control::Table(table)] = table_source.controls.as_slice() else {
        panic!("table at the recorded source address");
    };
    assert!(blank_source.text.is_empty());
    assert!(heading_source.text.contains("사회적 가치 창출 계획"));
    let tree = core.build_page_render_tree(44).unwrap();
    let mut nodes = Vec::new();
    visit(&tree.root, &mut nodes);
    let find_line = |index| {
        let matching = nodes
            .iter()
            .copied()
            .filter(|node| {
                matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.section_index == Some(2) && line.para_index == Some(index))
            })
            .collect::<Vec<_>>();
        let [line] = matching.as_slice() else {
            panic!(
                "expected a single body line for paragraph {index}, found {}",
                matching.len()
            );
        };
        line.bbox
    };
    let matching_tables = nodes
        .iter()
        .copied()
        .filter(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
            if table.section_index == Some(2)
                && table.para_index == Some(584)
                && table.control_index == Some(0)
                && table.cell_context.is_none())
        })
        .collect::<Vec<_>>();
    let [table_node] = matching_tables.as_slice() else {
        panic!("expected the whole table on the heading's page");
    };

    let blank = find_line(585);
    let heading = find_line(586);
    let dpi = rhwp::renderer::DEFAULT_DPI;
    let outer_margin = hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi);
    let blank_after_table = blank.y - (table_node.bbox.y + table_node.bbox.height);
    assert!(
        (0.0..=outer_margin).contains(&blank_after_table),
        "the saved blank line starts in the table's trailing margin once, gap={blank_after_table}, margin={outer_margin}"
    );
    let source_advance = hwpunit_to_px(
        heading_source.line_segs[0].vertical_pos - blank_source.line_segs[0].vertical_pos,
        dpi,
    );
    let rounding = hwpunit_to_px(2, dpi);
    assert!(blank.y + blank.height < heading.y);
    assert!(((heading.y - blank.y) - source_advance).abs() <= rounding);
}

#[test]
fn hwpx_row_keeps_a_blank_closing_frame_when_its_text_ends_on_the_first_page() {
    let bytes = std::fs::read("samples/hwpx/aift.hwpx").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let paragraphs = &core.document().sections[2].paragraphs;
    let dpi = rhwp::renderer::DEFAULT_DPI;
    let unit = hwpunit_to_px(1, dpi);
    for (page, index) in [(19, 236), (24, 353)] {
        let [Control::Table(table)] = paragraphs[index].controls.as_slice() else {
            panic!("expected one table at {index}");
        };
        let [cell] = table.cells.as_slice() else {
            panic!("expected a single cell at {index}");
        };
        let next = paragraphs[index + 1].line_segs[0].vertical_pos;
        let remaining =
            next - i32::from(table.outer_margin_top) - i32::from(table.outer_margin_bottom);
        assert!(remaining > 0);
        assert_eq!(cell.height - table.common.height, remaining as u32);
        let mut total = 0.0;
        for (side, height) in [(page - 1, table.common.height as i32), (page, remaining)] {
            let tree = core.build_page_render_tree(side).unwrap();
            let mut nodes = Vec::new();
            visit(&tree.root, &mut nodes);
            let mut frames = nodes.iter().filter(|node| {
                matches!(&node.node_type, RenderNodeType::Table(t)
                    if t.section_index == Some(2) && t.para_index == Some(index)
                    && t.control_index == Some(0) && t.cell_context.is_none())
            });
            let frame = frames.next().expect("missing table fragment");
            assert!(frames.next().is_none());
            // 표 노드는 외곽선 반 두께까지 포함하므로 저장 높이는 칸 상자로 확인한다.
            let mut cells = frame
                .children
                .iter()
                .filter(|node| matches!(node.node_type, RenderNodeType::TableCell(_)));
            let bounds = cells.next().expect("missing cell").bbox;
            assert!(cells.next().is_none());
            assert!((bounds.height - hwpunit_to_px(height, dpi)).abs() <= unit);
            total += bounds.height;
            // 양쪽 조각은 각 호스트 원점에서 표 바깥 위 여백만큼 떨어진다.
            let column = nodes
                .iter()
                .find(|node| matches!(node.node_type, RenderNodeType::Column(_)))
                .expect("missing body column");
            let origin_hu = if side == page {
                0
            } else {
                paragraphs[index].line_segs[0].vertical_pos
            };
            let inset = hwpunit_to_px(origin_hu + i32::from(table.outer_margin_top), dpi);
            let delta = bounds.y - column.bbox.y - inset;
            assert!(
                delta.abs() <= unit + 1e-9,
                "page {}: unexpected cell top by {delta}px",
                side + 1
            );
            if side == page {
                let mut contents = Vec::new();
                visit(frame, &mut contents);
                assert!(!contents.iter().any(|node| matches!(
                    &node.node_type, RenderNodeType::TextRun(run) if !run.text.trim().is_empty()
                )));
                let successor = nodes
                    .iter()
                    .find(|node| {
                        matches!(&node.node_type, RenderNodeType::TextLine(line)
                        if line.section_index == Some(2) && line.para_index == Some(index + 1))
                    })
                    .expect("missing successor line");
                let bottom = bounds.y + bounds.height;
                assert!(
                    (successor.bbox.y
                        - bottom
                        - hwpunit_to_px(i32::from(table.outer_margin_bottom), dpi))
                    .abs()
                        <= unit
                );
            }
        }
        assert!((total - hwpunit_to_px(cell.height as i32, dpi)).abs() <= 2.0 * unit);
    }
}
