//! 관계형·고정형: 분할 문단의 인라인 수식은 실제 줄의 쪽에 각각 한 번 등록된다.

use rhwp::renderer::equation::{layout::EqLayout, parser};
use rhwp::renderer::render_tree::{EquationNode, RenderNode, RenderNodeType};
use std::path::Path;

fn leading_integral(node: &RenderNode) -> Option<&EquationNode> {
    match &node.node_type {
        RenderNodeType::Equation(equation) if equation.script.starts_with("int _{- inf}") => {
            Some(equation)
        }
        _ => node.children.iter().find_map(leading_integral),
    }
}

#[test]
fn equations_follow_their_inline_lines_across_page_boundary() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue10498/repro_split_eq.hwp");
    let document = rhwp::DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let pages = document.dump_page_items_json(None);
    let mut equation_pages = Vec::new();
    for page in pages.as_array().unwrap() {
        for column in page["columns"].as_array().unwrap() {
            for item in column["items"].as_array().unwrap() {
                if item["kind"] == "shape" && item["control"]["type"] == "equation" {
                    equation_pages.push((
                        page["pageIndex"].as_u64().unwrap(),
                        item["controlIndex"].as_u64().unwrap(),
                    ));
                }
            }
        }
    }
    equation_pages.sort_unstable();
    assert_eq!(document.page_count(), 3);
    assert_eq!(
        equation_pages,
        (0..9).map(|control| (1, control)).collect::<Vec<_>>()
    );

    // The unmeasured producer frame uses the generic integral's large-operator
    // baseline. The body paint is aligned to its axis, within the same outer box.
    let tree = document.build_page_render_tree(1).unwrap();
    let equation = leading_integral(&tree.root).expect("integral on page 2");
    let actual = &equation.layout_box;
    let producer = EqLayout::new(actual.font_size).layout(&parser::parse(&equation.script));
    let expected_body_baseline = producer.baseline - actual.font_size * 0.25;
    assert!(
        (actual.y + actual.baseline - expected_body_baseline).abs() < 1e-6,
        "integral's stored host baseline must not lower its body"
    );
}
