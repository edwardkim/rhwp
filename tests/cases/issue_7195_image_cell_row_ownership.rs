//! 관계형 — #7195의 Task77 홍보 문서 그림 셀이 행 내부에서 잘리지 않는다.
//! 주석 갱신: 2026-12-18T10:51:04+09:00 (기존 제외 계약 재검증).
//! 기존 ignored 조건과 같은 원본, 행과 그림 소유 관계 및 cut을 검사한다.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn find_images(node: &RenderNode, ids: &mut Vec<u16>) {
    if let RenderNodeType::Image(image) = &node.node_type {
        ids.push(image.bin_data_id);
    }
    for child in &node.children {
        find_images(child, ids);
    }
}

#[test]
fn hongbo_image_cell_is_owned_by_one_complete_row() {
    let input = std::fs::read("samples/20250130-hongbo.hwp").expect("홍보 문서 원본");
    let doc = DocumentCore::from_bytes(&input).expect("원본 읽기");
    let pages = doc.dump_page_items_json(None);
    let mut fragments = Vec::new();
    for page in pages.as_array().expect("쪽 목록") {
        for column in page["columns"].as_array().expect("단 목록") {
            for item in column["items"].as_array().expect("조각 목록") {
                if item["paraIndex"] == 29 && item["kind"] == "partialTable" {
                    let start = item["startRow"].as_u64().expect("시작 행");
                    let end = item["endRow"].as_u64().expect("끝 행");
                    assert!(item["startCut"].as_array().expect("시작 컷").is_empty());
                    assert!(item["endCut"].as_array().expect("끝 컷").is_empty());
                    fragments.push((start, end));
                }
            }
        }
    }
    assert_eq!(fragments, [(0, 2), (2, 4)]);

    let mut image_pages = Vec::new();
    for page in 0..doc.page_count() {
        let tree = doc.build_page_render_tree(page).expect("페이지 트리");
        let mut images = Vec::new();
        find_images(&tree.root, &mut images);
        images.retain(|id| [1, 6].contains(id));
        if !images.is_empty() {
            image_pages.push(images);
        }
    }
    assert_eq!(image_pages.len(), 2);
    assert!(image_pages[0].contains(&6));
    assert!(image_pages[1].contains(&1));
}
