//! [#10147] 수식 `Vert`(첫 글자만 대문자)는 `VERT` 와 같은 이중 세로선이다.
//!
//! 이슈의 한/글 2022 실측(`C14_VERT_TITLE`)에서 `Vert` 는 이중 세로선 한 글자로
//! 그려지고, `vert` 는 세로선 `|` 이다. 종전 `lookup_symbol` 은 원래 철자 조회에서
//! `Vert` 를 찾지 못하고, 대문자 변환 재시도가 `ARROWS`(막대 기호가 있는 표)를 보지
//! 않아 `Vert` 를 글자 넉 자로 남겼다.

use rhwp::renderer::equation::ast::EqNode;
use rhwp::renderer::equation::parser::parse;
use rhwp::renderer::equation::symbols::lookup_symbol;

fn symbol(script: &str) -> Option<String> {
    fn one(node: &EqNode) -> Option<String> {
        match node {
            EqNode::Symbol(s) | EqNode::MathSymbol(s) => Some(s.clone()),
            EqNode::Row(children) if children.len() == 1 => one(&children[0]),
            _ => None,
        }
    }
    one(&parse(script))
}

#[test]
fn title_case_vert_is_the_double_bar() {
    assert_eq!(lookup_symbol("VERT"), Some("‖"));
    assert_eq!(lookup_symbol("Vert"), lookup_symbol("VERT"));
    assert_eq!(symbol("Vert").as_deref(), Some("‖"), "{:?}", parse("Vert"));
}

#[test]
fn lower_case_vert_stays_the_single_bar() {
    assert_eq!(lookup_symbol("vert"), Some("|"));
    assert_eq!(symbol("vert").as_deref(), Some("|"), "{:?}", parse("vert"));
}
