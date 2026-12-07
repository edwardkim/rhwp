//! 검사 유형: 관계형·고정형(독립 Print 쪽수).
//! 주석 갱신: 2026-12-03T03:09:25+09:00.
//! 직전 파일 변경: 2026-12-03T02:12:35+09:00 dcce5b6cf2befbd4dd4de35510b145ed51f7e5db.
//! 2026-12-01 측정 raw(96 DPI, PDFium, 색상 경계 보정 전 2px).
//! 쪽별 수치는 Native / fresh WASM 순서다.
//! split_tac_repro.hwpx (2쪽) 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! 근거: mydocs/pr/assets/issue7492/README.md.

//! mixed-picture.hwpx(2쪽), 2026-12-03, 같은 96 DPI raw 측정.
//! 1쪽 Native / fresh WASM 100.00% / 99.99%, 2쪽 100.00% / 100.00%.
//! 전쪽 최저 100.00% / 99.99%. 근거: mydocs/pr/assets/integration-9734-9736/README.md.

use rhwp::document_core::DocumentCore;
use rhwp::model::shape::TextWrap;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SOURCE: &[u8] = include_bytes!("../../samples/issue7492/split_tac_repro.hwpx");

fn descendants(node: &RenderNode) -> Vec<&RenderNode> {
    let mut nodes = vec![node];
    for child in &node.children {
        nodes.extend(descendants(child));
    }
    nodes
}

fn assert_contains(container: BoundingBox, inner: BoundingBox) {
    // Allow round-off when a box was computed through a different layout path.
    const EPSILON: f64 = 1e-6;
    assert!(inner.width > 0.0 && inner.height > 0.0);
    assert!(BoundingBox::new(
        container.x - EPSILON,
        container.y - EPSILON,
        container.width + 2.0 * EPSILON,
        container.height + 2.0 * EPSILON,
    )
    .contains(&inner));
}

#[test]
fn split_cell_paints_each_picture_only_in_its_continuation() {
    assert_split_pictures(SOURCE, false);
}

#[test]
fn split_cell_places_the_floating_picture_before_its_inline_anchor_line() {
    assert_split_pictures(
        include_bytes!("../../samples/issue7492/mixed-picture.hwpx"),
        true,
    );
}

fn assert_split_pictures(source: &[u8], mixed: bool) {
    let document = DocumentCore::from_bytes(source).unwrap();
    assert_eq!(document.page_count(), 2);
    assert_eq!(document.document().bin_data_content.len(), 2);
    let expected = [
        document.get_bin_data(0).unwrap(),
        document.get_bin_data(1).unwrap(),
    ];
    assert_ne!(expected[0], expected[1]);

    let mut first_table = None;
    for page_index in 0..2 {
        let page = document.build_page_render_tree(page_index).unwrap();
        let nodes = descendants(&page.root);
        let mut tables = nodes.iter().filter_map(|node| match &node.node_type {
            RenderNodeType::Table(table) => Some((*node, table)),
            _ => None,
        });
        let (table, model) = tables.next().expect("the split table is present");
        assert!(tables.next().is_none());
        let identity = (model.section_index, model.para_index, model.control_index);
        assert!(identity.1.is_some() && identity.2.is_some());
        assert_eq!(*first_table.get_or_insert(identity), identity);

        let table_nodes = descendants(table);
        let mut cells = table_nodes
            .into_iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::TableCell(_)));
        let cell = cells.next().expect("the table's only cell is present");
        assert!(cells.next().is_none());
        let cell_nodes = descendants(cell);
        let cell_text: String = cell_nodes
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) => Some(run.display_or_text()),
                _ => None,
            })
            .collect();
        assert_eq!(
            cell_text.matches("Question:").count(),
            usize::from(page_index == 0)
        );
        assert_eq!(
            cell_text.matches("Answer:").count(),
            usize::from(page_index == 1)
        );

        let mut pictures: Vec<_> = nodes
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::Image(image) => Some((*node, image)),
                _ => None,
            })
            .collect();
        if page_index == 0 {
            assert!(pictures.is_empty(), "page 1 has no pictures");
            continue;
        }
        assert_eq!(pictures.len(), if mixed { 3 } else { 2 });
        pictures.sort_by(|(a, _), (b, _)| a.bbox.y.total_cmp(&b.bbox.y));
        for pair in pictures.windows(2) {
            let (upper, _) = pair[0];
            let (lower, _) = pair[1];
            // The stored line origin is rounded to HWPUNIT. At 96 DPI one unit is
            // 96/7200 px; the two adjacent red pictures differ by 0.4 unit.
            let unit = rhwp::renderer::hwpunit_to_px(1, 96.0);
            assert!(upper.bbox.y + upper.bbox.height <= lower.bbox.y + unit);
        }
        if mixed {
            let (_, floating) = pictures[0];
            let (_, inline) = pictures[1];
            assert_eq!(floating.text_wrap, Some(TextWrap::TopAndBottom));
            assert_eq!(inline.text_wrap, None);
            assert_eq!(floating.data.as_deref(), inline.data.as_deref());
            assert_ne!(inline.data.as_deref(), pictures[2].1.data.as_deref());
        }
        let mut actual = Vec::new();
        for (node, image) in pictures {
            assert!(cell_nodes.iter().any(|child| std::ptr::eq(*child, node)));
            assert_contains(cell.bbox, node.bbox);
            let bytes = image
                .data
                .as_deref()
                .expect("the picture has embedded data");
            assert!(!bytes.is_empty());
            actual.push(bytes);
        }
        assert!(expected
            .iter()
            .all(|bytes| actual.contains(&bytes.as_slice())));
    }
}
