//! 한/글 2020 인쇄본에서 확인한 그림 캡션과 다음 쪽 자리차지 표의 배치.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn open(sample: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    DocumentCore::from_bytes(&std::fs::read(path).expect("재현 문서")).expect("문서 열기")
}

fn find<'a>(node: &'a RenderNode, pred: &dyn Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pred(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, pred))
}

fn text_y(root: &RenderNode, text: &str) -> f64 {
    find(
        root,
        &|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(text)),
    )
    .unwrap_or_else(|| panic!("글줄 누락: {text}"))
    .bbox
    .y
}

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= 0.5, "{actual} != {expected}");
}

#[test]
fn issue_9356_two_caption_paragraphs_reserve_their_interline_spacing() {
    let doc = open("samples/issue9356/issue-a-picture-caption.hwp");
    assert_eq!(doc.page_count(), 2);
    let root = doc.build_page_render_tree(0).unwrap().root;
    near(text_y(&root, "출처: 직접 만든 단색 이미지."), 623.9);
    near(text_y(&root, "본문"), 645.2);
}

#[test]
fn issue_9357_top_caption_reserves_height_after_page_break() {
    let doc = open("samples/issue9357/issue-b-after-page-top-table.hwp");
    assert_eq!(doc.page_count(), 2);
    let root = doc.build_page_render_tree(1).unwrap().root;
    near(text_y(&root, "두 표 사이 문단입니다."), 189.4);
    near(text_y(&root, "표 뒤 문단입니다."), 267.8);

    let doc = open("samples/issue9357/issue-b-page-end.hwp");
    assert_eq!(doc.page_count(), 3);
    let root = doc.build_page_render_tree(2).unwrap().root;
    near(text_y(&root, "표 뒤 문단입니다."), 189.4);
}

#[test]
fn issue_9387_defer_only_the_whole_table_and_keep_following_text() {
    for (stem, para) in [("repro30", 30), ("repro33", 33)] {
        for ext in ["hwp", "hwpx"] {
            let doc = open(&format!("samples/issue9387/{stem}.{ext}"));
            assert_eq!(doc.page_count(), 2);
            let first = doc.build_page_render_tree(0).unwrap().root;
            assert!(find(&first, &|node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains("AFTER-06"))
            }).is_some());
            let second = doc.build_page_render_tree(1).unwrap().root;
            assert!(find(&second, &|node| {
                matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para))
            }).is_some());
        }
    }
}
