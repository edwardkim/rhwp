//! #7484: use the original nine-case public HWPX reproduction. A one-character
//! edit must keep the physical picture band and all host text, both for the
//! ordinary text command and the editor's local replacement command.
//! The edited top-and-bottom case was independently printed by Hancom 2024.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const INPUT: &[u8] = include_bytes!("../../samples/issue7484/wrap-repro.hwpx");

fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    nodes.push(node);
    for child in &node.children {
        collect(child, nodes);
    }
}

fn page_geometry(doc: &DocumentCore, page: u32, host: usize) -> (BoundingBox, Vec<BoundingBox>) {
    let tree = doc.build_page_render_tree(page).expect("page tree");
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let pictures: Vec<_> = nodes
        .iter()
        .filter(|node| matches!(&node.node_type, RenderNodeType::Image(image) if image.para_index == Some(host)))
        .map(|node| node.bbox)
        .collect();
    assert_eq!(pictures.len(), 1, "one picture on its source page");
    // A TextRun may include the terminal whitespace beyond a line's
    // occupied segment. The physical line frame owns the wrap boundary.
    let lines = nodes
        .iter()
        .filter(|node| matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(host)))
        .map(|node| node.bbox)
        .collect();
    (pictures[0], lines)
}

fn assert_wrap(doc: &DocumentCore, page: u32, host: usize, phase: &str) {
    let (picture, lines) = page_geometry(doc, page, host);
    assert!(!lines.is_empty());
    match page {
        0 => assert!(lines
            .iter()
            .all(|run| run.y >= picture.y + picture.height - 2.0)),
        2 | 4 => assert!(lines
            .iter()
            .filter(|run| {
                run.y < picture.y + picture.height - 2.0 && run.y + run.height > picture.y + 2.0
            })
            .all(|run| run.x >= picture.x + picture.width - 2.0)),
        3 => assert!(
            lines
                .iter()
                .filter(|run| {
                    run.y < picture.y + picture.height - 2.0 && run.y + run.height > picture.y + 2.0
                })
                .all(|run| run.x + run.width <= picture.x + 2.0),
            "page {page} {phase}: picture {picture:?}, lines {lines:?}"
        ),
        _ => {}
    }
}

#[test]
fn local_text_edit_keeps_picture_wrap_and_retains_text_after_save() {
    for page in 0..9u32 {
        let host = 3 + 4 * page as usize;
        let mut ordinary = DocumentCore::from_bytes(INPUT).unwrap();
        ordinary.insert_text_native(0, host, 2, "가").unwrap();
        let mut local = DocumentCore::from_bytes(INPUT).unwrap();
        local
            .replace_body_text_local_native(0, host, 2, 0, "가")
            .unwrap();
        assert_eq!(local.page_count(), 9);
        assert_eq!(
            local.document().sections[0].paragraphs[host].text,
            ordinary.document().sections[0].paragraphs[host].text
        );
        assert_eq!(
            local.extract_page_text_native(page).unwrap(),
            ordinary.extract_page_text_native(page).unwrap()
        );
        assert_eq!(
            local.document().sections[0].paragraphs[host].line_segs,
            ordinary.document().sections[0].paragraphs[host].line_segs,
            "page {page}"
        );
        assert_wrap(&local, page, host, "local");
        let mut reopened = local;
        for iteration in 0..2 {
            reopened = DocumentCore::from_bytes(&reopened.export_hwpx_native().unwrap()).unwrap();
            assert_eq!(reopened.page_count(), 9);
            assert_eq!(
                reopened.extract_page_text_native(page).unwrap(),
                ordinary.extract_page_text_native(page).unwrap()
            );
            assert_wrap(&reopened, page, host, &format!("reopen {iteration}"));
        }
    }
}
