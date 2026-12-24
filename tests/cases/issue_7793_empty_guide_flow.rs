//! 빈 누름틀의 안내문은 화면에서 뒤 글자를 밀고, 칸에서 접히면 행 높이를 소비한다.
use rhwp::document_core::DocumentCore;
use rhwp::paint::RenderProfile;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn collect<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        collect(child, out);
    }
}

fn find_text<'a>(nodes: &[&'a RenderNode], text: &str) -> &'a RenderNode {
    nodes
        .iter()
        .copied()
        .find(|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == text))
        .expect("visible text run")
}

// Node allocation differs when a field contributes editor-only runs. Compare
// the exact print geometry and clip ownership with stable IDs in definition order.
fn canonical_print(svg: &str) -> String {
    let prefix = "cell-clip-";
    let mut output = String::new();
    let mut ids = std::collections::BTreeMap::new();
    let mut remaining = svg;
    while let Some(index) = remaining.find(prefix) {
        let start = index + prefix.len();
        output.push_str(&remaining[..start]);
        let digits = remaining[start..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        let end = start + digits;
        let next = ids.len();
        let id = *ids.entry(&remaining[start..end]).or_insert(next);
        output.push_str(&id.to_string());
        remaining = &remaining[end..];
    }
    output.push_str(remaining);
    output
}

#[test]
fn middle_guide_shifts_following_text_after_save() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가나다라마바").unwrap();
    doc.insert_click_here_field_at(0, 0, 3, "안내문", "", "f", true)
        .unwrap();
    for _ in 0..2 {
        let tree = doc.build_page_render_tree(0).unwrap();
        let mut nodes = Vec::new();
        collect(&tree.root, &mut nodes);
        let prefix = find_text(&nodes, "가나다");
        let guide = find_text(&nodes, "안내문");
        let suffix = find_text(&nodes, "라마바");
        assert!(guide.bbox.x + 0.5 >= prefix.bbox.x + prefix.bbox.width);
        assert!(suffix.bbox.x + 0.5 >= guide.bbox.x + guide.bbox.width);
        assert!((prefix.bbox.y - suffix.bbox.y).abs() < 0.5);
        assert_eq!(doc.page_count(), 1);
        doc = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    }
}

#[test]
fn wrapped_cell_guide_reserves_screen_row_without_printing() {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    let created: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 0, 2, 7).unwrap()).unwrap();
    let para = created["paraIdx"].as_u64().unwrap() as usize;
    let control = created["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_text_in_cell_native(0, para, control, 0, 0, 0, "담당")
        .unwrap();
    let base_print = doc
        .render_page_svg_layer_with_profile_native(0, RenderProfile::Print)
        .unwrap();
    doc.insert_click_here_field_at_by_path(
        0,
        para,
        &[(control, 0, 0)],
        1,
        "길게 표시할 안내문입니다",
        "",
        "f",
        true,
    )
    .unwrap();
    doc.insert_click_here_field_at_by_path(
        0,
        para,
        &[(control, 1, 0)],
        0,
        "길게 표시할 안내문입니다",
        "",
        "g",
        true,
    )
    .unwrap();
    for _ in 0..2 {
        let tree = doc.build_page_render_tree(0).unwrap();
        let mut nodes = Vec::new();
        collect(&tree.root, &mut nodes);
        let cell = |row, col| {
            nodes.iter().copied().find(|node| {
            matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == row && cell.col == col)
        }).expect("table cell")
        };
        let first_cell = cell(0, 0);
        let second_row = cell(1, 0);
        for occupied in [first_cell, cell(0, 1)] {
            let mut children = Vec::new();
            collect(occupied, &mut children);
            let guides: Vec<_> = children.iter().copied().filter(|node| {
                node.editor_only && matches!(&node.node_type, RenderNodeType::TextRun(run)
                    if run.style.italic && run.style.color == 0x0000FF && !run.text.trim().is_empty())
            }).collect();
            assert!(guides.len() >= 2, "long guide wraps");
            for run in guides {
                assert!(run.bbox.x >= occupied.bbox.x - 0.5);
                assert!(run.bbox.x + run.bbox.width <= occupied.bbox.x + occupied.bbox.width + 0.5);
                assert!(
                    run.bbox.y + run.bbox.height <= occupied.bbox.y + occupied.bbox.height + 0.5,
                    "guide overflows cell"
                );
            }
        }
        assert!(second_row.bbox.y >= first_cell.bbox.y + first_cell.bbox.height - 0.5);
        let prefix = find_text(&nodes, "담");
        let suffix = find_text(&nodes, "당");
        assert!(
            suffix.bbox.y > prefix.bbox.y,
            "suffix follows wrapped guide"
        );
        assert_eq!(doc.page_count(), 1);
        let print = doc
            .render_page_svg_layer_with_profile_native(0, RenderProfile::Print)
            .unwrap();
        assert_eq!(
            canonical_print(&print),
            canonical_print(&base_print),
            "guide does not change print geometry"
        );
        doc = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    }
}

// #10764에서 추가한 원본의 첫 줄에는 짧은 안내문 두 개와 긴 본문이 연속한다.
// 안내문만 폭 안에 들어가고 뒤 본문은 용지 오른쪽을 넘던 경우를 확인한다.
#[test]
fn short_cell_guides_leave_room_for_the_following_sentence() {
    let source = std::fs::read("samples/docs1285/3066565.hwpx").unwrap();
    let mut doc = DocumentCore::from_bytes(&source).unwrap();
    for _ in 0..2 {
        let tree = doc.build_page_render_tree(0).unwrap();
        let mut nodes = Vec::new();
        collect(&tree.root, &mut nodes);
        let guide = find_text(&nodes, "죄명");
        let suffix = nodes
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run)
                if run.text.contains("피의사건에 관하여"))
            })
            .expect("안내문 뒤 본문");
        let line = nodes
            .iter()
            .find(|node| {
                matches!(node.node_type, RenderNodeType::TextLine(_))
                    && node.children.iter().any(|child| child.id == suffix.id)
            })
            .unwrap();
        assert!(guide.editor_only);
        assert!(suffix.bbox.y > guide.bbox.y);
        assert!(suffix.bbox.x >= line.bbox.x);
        assert!(suffix.bbox.x + suffix.bbox.width <= line.bbox.x + line.bbox.width + 0.5);
        let print = suffix.print_bbox.expect("인쇄용 원래 위치");
        assert_eq!(print.y, line.bbox.y);
        assert!(print.x + print.width <= line.bbox.x + line.bbox.width + 0.5);
        assert_eq!(doc.page_count(), 1);
        doc = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    }
}
