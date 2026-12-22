//! #8832: 공개 음식물류 폐기물 서식의 공백·인라인 중첩 표·개행은 실제 한컴 PDF와 같은 세 쪽에 배치한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn tables(node: &RenderNode, result: &mut Vec<[f64; 4]>) {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        let b = &node.bbox;
        result.push([b.x, b.y, b.width, b.height]);
    }
    for child in &node.children {
        tables(child, result);
    }
}

fn second_page(bytes: &[u8]) -> Vec<[f64; 4]> {
    let core = DocumentCore::from_bytes(bytes).expect("open");
    assert_eq!(
        core.page_count(),
        3,
        "한컴 원본 및 변환본의 독립 출력은 3쪽"
    );
    let mut result = Vec::new();
    tables(&core.build_page_render_tree(1).unwrap().root, &mut result);
    assert_eq!(result.len(), 3, "2쪽의 바깥 표와 중첩 표 두 개");
    result
}

#[test]
fn public_food_form_keeps_nested_table_positions_after_conversion() {
    let hwp = include_bytes!("../../samples/issue8832/food.hwp");
    let hwpx = include_bytes!("../../samples/issue8832/food.hwpx");
    let original = second_page(hwp);
    let hancom = second_page(hwpx);
    let exported = DocumentCore::from_bytes(hwp)
        .unwrap()
        .export_hwpx_native()
        .unwrap();
    let reopened = second_page(&exported);
    for candidate in [original, reopened] {
        for (actual, expected) in candidate.iter().zip(&hancom) {
            for (a, e) in actual.iter().zip(expected) {
                assert!(
                    (a - e).abs() <= 2.5,
                    "표 위치/크기: {actual:?} / {expected:?}"
                );
            }
        }
    }
}
