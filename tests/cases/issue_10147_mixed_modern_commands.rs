//! 관계형: 문서의 정상 수식 명령과 혼합 철자가 실제 공개 렌더 트리에서 다른 구조를 갖는지 확인.
//! 주석 갱신: 2026-12-21T21:31:00+09:00.
//! 독립 한컴 Print 측정 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10147/analysis.md.
//! 화면 절대 좌표를 고정하지 않는다. 한컴 2020·2024 Print 직접 비교 3쪽 최저 Native/fresh WASM 각각 99.63%.
use rhwp::{
    renderer::{
        equation::layout::{LayoutBox, LayoutKind},
        render_tree::{RenderNode, RenderNodeType},
    },
    DocumentCore,
};
fn layout(script: &str) -> LayoutBox {
    fn find(node: &RenderNode) -> Option<LayoutBox> {
        if let RenderNodeType::Equation(eq) = &node.node_type {
            return Some((*eq.layout_box).clone());
        }
        node.children.iter().find_map(find)
    }
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_equation_native(0, 0, 0, script, 1100, 0)
        .unwrap();
    find(&core.build_page_render_tree(0).unwrap().root).unwrap()
}
fn has_radical(box_: &LayoutBox) -> bool {
    match &box_.kind {
        LayoutKind::Sqrt { .. } => true,
        LayoutKind::Row(children) => children.iter().any(has_radical),
        _ => false,
    }
}
#[test]
fn mixed_commands_remain_literal_and_normal_roots_render() {
    for (normal, upper, mixed) in [
        ("bold {x}", "BOLD {x}", "bOld {x}"),
        ("a atop b", "a ATOP b", "a aTop b"),
        ("hat {x}", "HAT {x}", "hAt {x}"),
    ] {
        assert!((layout(normal).width - layout(upper).width).abs() < 1e-6);
        assert!(layout(mixed).width > layout(normal).width, "{mixed}");
    }
    for normal in [
        "sqrt {x}",
        "SQRT {x}",
        "Sqrt {x}",
        "root {3} of {x}",
        "ROOT {3} of {x}",
        "Root {3} of {x}",
    ] {
        assert!(has_radical(&layout(normal)), "{normal}");
    }
    for mixed in ["SqRt {x}", "RoOt {3} of {x}"] {
        assert!(!has_radical(&layout(mixed)), "{mixed}");
    }
}
