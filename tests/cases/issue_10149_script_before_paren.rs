//! [#10149] 첨자 뒤 여는 괄호 앞 간격.
//!
//! HYhwpEQ 수식은 피연산자 바로 뒤의 괄호 앞에 글자 크기의 0.07 만큼 띄운다(`x ( x )`).
//! 이슈의 한/글 2022 실측(`M12_SUP_PAREN`: `x ^ {2} ( x - 4 )`)에서 위첨자 `2` 와 `(` 사이는
//! 4.79pt 이고, rhwp 는 그 간격을 빼고 3.75pt 로 그렸다(`(` 와 뒤 식 전체가 1.04pt 왼쪽).
//! `operand_end` 가 위·아래·양첨자 노드를 피연산자 끝으로 보지 않아서였다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn layout_of(script: &str) -> LayoutBox {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_equation_native(0, 0, 0, script, 1100, 0)
        .unwrap();
    for control in &mut doc.document_mut().sections[0].paragraphs[0].controls {
        if let Control::Equation(equation) = control {
            equation.font_name = "HYhwpEQ".to_string();
        }
    }
    let tree = doc.build_page_render_tree(0).unwrap();
    fn find(node: &RenderNode) -> Option<LayoutBox> {
        if let RenderNodeType::Equation(equation) = &node.node_type {
            return Some(equation.layout_box.clone());
        }
        node.children.iter().find_map(find)
    }
    find(&tree.root).expect("수식 노드")
}

/// HYhwpEQ 에서 여는 괄호 `(` 는 사설 영역 글자 U+E044 로 그린다.
fn is_open_paren(node: &LayoutBox) -> bool {
    match &node.kind {
        LayoutKind::HancomGlyphs(run) => run.glyphs == "\u{e044}" || run.glyphs == "(",
        LayoutKind::Symbol(t) | LayoutKind::MathSymbol(t) => t == "(",
        _ => false,
    }
}

/// 첫 여는 괄호 앞 여백. 여백이 붙으면 괄호는 한 칸짜리 행에 싸이고 그 안에서 x 만큼 밀린다.
fn paren_left_pad(node: &LayoutBox) -> Option<f64> {
    let LayoutKind::Row(items) = &node.kind else {
        return None;
    };
    for item in items {
        if is_open_paren(item) {
            return Some(0.0);
        }
        if let LayoutKind::Row(inner) = &item.kind {
            if inner.len() == 1 && is_open_paren(&inner[0]) {
                return Some(inner[0].x);
            }
        }
        if let Some(found) = paren_left_pad(item) {
            return Some(found);
        }
    }
    None
}

#[test]
fn opening_paren_after_a_superscript_gets_the_operand_gap() {
    let plain = layout_of("y ( x - 4 )");
    let scripted = layout_of("x ^ {2} ( x - 4 )");
    let plain_pad = paren_left_pad(&plain).unwrap_or_else(|| panic!("{plain:#?}"));
    let scripted_pad = paren_left_pad(&scripted).unwrap_or_else(|| panic!("{scripted:#?}"));
    assert!(plain_pad > 0.0, "피연산자 뒤 괄호 앞 간격: {plain_pad}");
    assert!(
        (scripted_pad - plain_pad).abs() < 1e-6,
        "위첨자 뒤 괄호 앞 간격 {scripted_pad} ≠ 글자 뒤 {plain_pad}"
    );
}

#[test]
fn opening_paren_after_a_subscript_gets_the_operand_gap() {
    let plain = layout_of("y ( x )");
    for script in ["x _ {i} ( x )", "x _ {i} ^ {2} ( x )"] {
        let scripted = layout_of(script);
        let pad = paren_left_pad(&scripted).unwrap_or_else(|| panic!("{scripted:#?}"));
        let plain_pad = paren_left_pad(&plain).unwrap();
        assert!(
            (pad - plain_pad).abs() < 1e-6,
            "{script}: {pad} ≠ {plain_pad}"
        );
    }
}
