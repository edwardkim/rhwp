//! 관계형 — #6907 그룹화된 바탕쪽 manifest의 명시 참조와 구역 소속 보존.
//! 주석 갱신: 2026-12-18T07:35:00+09:00 (새 파일).
//! 한컴 2024 Hancom PDF Print의 바탕쪽 출력 유무를 확인하는 구조 계약이다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::{parser::hwpx::parse_hwpx, serializer::hwpx::serialize_hwpx, wasm_api::HwpDocument};
use serde_json::Value;

fn check_ownership_and_output(input: &[u8], expected: [usize; 2]) {
    let mut bytes = input.to_vec();
    for _ in 0..3 {
        let document = parse_hwpx(&bytes).unwrap();
        assert_eq!(document.sections.len(), 2);
        for (section, count) in document.sections.iter().zip(expected) {
            assert_eq!(section.section_def.master_pages.len(), count);
        }

        let view = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(view.page_count(), 2);
        for (page, count) in expected.into_iter().enumerate() {
            let tree: Value =
                serde_json::from_str(&view.get_page_render_tree(page as u32).unwrap()).unwrap();
            let has_master = tree["children"]
                .as_array()
                .unwrap()
                .iter()
                .any(|node| node["type"] == "MasterPage");
            assert_eq!(has_master, count > 0, "page {}", page + 1);
        }

        bytes = serialize_hwpx(&document).unwrap();
    }
}

#[test]
fn explicit_later_section_reference_does_not_create_a_master_in_the_first_section() {
    check_ownership_and_output(
        include_bytes!("../../samples/issue6907/grouped-later-master.hwpx"),
        [0, 1],
    );
}

#[test]
fn unreferenced_grouped_master_does_not_gain_a_section_owner() {
    check_ownership_and_output(
        include_bytes!("../../samples/issue6907/grouped-without-refs.hwpx"),
        [0, 0],
    );
}
