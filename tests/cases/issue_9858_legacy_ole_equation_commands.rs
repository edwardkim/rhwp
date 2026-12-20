//! #9858 한컴 2024 Print와 대조한 레거시 수식 OLE의 적분·등호 줄 정렬.
use rhwp::renderer::equation::{ast::EqNode, parser::EqParser, tokenizer::tokenize};

#[test]
fn legacy_integral_owns_its_two_tab_terminated_bounds() {
    let tree = EqParser::new(tokenize(r"\INT 0 \TAB t \TAB V \SUB i \TAB dt \TAB")).parse();
    let EqNode::Row(items) = tree else {
        panic!("{tree:?}")
    };
    let EqNode::SubSup {
        base,
        sub: lower,
        sup: upper,
    } = &items[0]
    else {
        panic!("{:?}", items);
    };
    assert_eq!(base.as_ref(), &EqNode::MathSymbol("∫".into()));
    assert_eq!(lower.as_ref(), &EqNode::Number("0".into()));
    assert_eq!(upper.as_ref(), &EqNode::Text("t".into()));
}

#[test]
fn legacy_multiline_expression_shares_the_equals_alignment() {
    let tree = EqParser::new(tokenize(
        r"V \SUB o \TAB &=- \OVER 1 \TAB RC \TAB \RTN &=j \OVER 1 \TAB RC \CDOT 2 \pi f \TAB",
    ))
    .parse();
    let EqNode::EqAlign {
        rows,
        alignment_marks,
    } = tree
    else {
        panic!("{tree:?}")
    };
    assert_eq!(rows.len(), 2);
    assert_eq!(alignment_marks, [true, true]);
    assert!(matches!(rows[1].0, EqNode::Empty));
}
