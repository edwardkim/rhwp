//! 관계형·고정형: 공개 수식 삽입 및 렌더 트리의 논리 글리프 전진 계약.
//! 주석 갱신: 2026-12-21T21:31:00+09:00.
//! 독립 한컴 2024 Print 글리프 전진 실측 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10153/analysis.md.
//! 논리 전진을 검증하며 화면 절대 좌표는 고정하지 않는다. 12쪽 최저 Native 99.65%, fresh WASM 99.59%.
use rhwp::{
    renderer::{
        equation::layout::LayoutBox,
        render_tree::{RenderNode, RenderNodeType},
    },
    DocumentCore,
};

fn layout(script: &str, size: u32) -> LayoutBox {
    fn find(node: &RenderNode) -> Option<LayoutBox> {
        if let RenderNodeType::Equation(eq) = &node.node_type {
            return Some((*eq.layout_box).clone());
        }
        node.children.iter().find_map(find)
    }
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_equation_native(0, 0, 0, script, size, 0)
        .unwrap();
    find(&core.build_page_render_tree(0).unwrap().root).unwrap()
}

#[test]
fn italic_advances_follow_measured_logical_size_boundaries() {
    for (hu, expected) in [
        (300, 2.0),
        (375, 2.0),
        (376, 3.0),
        (450, 3.0),
        (525, 3.0),
        (526, 4.0),
        (2100, 15.0),
        (2250, 16.0),
    ] {
        let actual = layout("a", hu).width;
        assert!((actual - expected).abs() < 1e-6, "{hu} HU: {actual}");
    }
}

#[test]
fn roman_and_omega_advances_follow_print_metrics() {
    for (hu, expected, theta) in [
        (300, 2.0, 2.0),
        (450, 3.0, 3.0),
        (2100, 14.0, 13.0),
        (2250, 15.0, 14.0),
    ] {
        assert!(
            (layout("rm a", hu).width - expected).abs() < 1e-6,
            "{hu} HU roman"
        );
        assert!(
            (layout("theta", hu).width - theta).abs() < 1e-6,
            "{hu} HU theta"
        );
    }
    for (hu, expected) in [(1050, 10.0), (1200, 11.0), (1650, 14.0)] {
        assert!(
            (layout("omega", hu).width - expected).abs() < 1e-6,
            "{hu} HU omega"
        );
    }
}

#[test]
fn circle_operators_have_equal_full_slots() {
    for (hu, width) in [(600, 8.0), (1100, 14.0), (1200, 16.0)] {
        let first = layout("x ∘ y", hu);
        let second = layout("x ∙ y", hu);
        assert!((first.width - second.width).abs() < 1e-6, "{hu} HU");
        let gap = rhwp::renderer::hwpunit_to_px(hu as i32, 96.0) * 0.14;
        let expected = layout("x", hu).width + layout("y", hu).width + width + gap * 2.0;
        assert!(
            (first.width - expected).abs() < 1e-6,
            "{hu} HU: {} != {expected}",
            first.width
        );
    }
}
