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

#[test]
fn legacy_ole_contents_uses_dot_without_tab_delimiter() {
    use rhwp::document_core::DocumentCore;
    use rhwp::renderer::render_tree::RenderNodeType;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9858/실험6 Logic Gate.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let tree = core.build_page_render_tree(5).unwrap();
    let mut pending = vec![&tree.root];
    let mut found = 0;
    while let Some(node) = pending.pop() {
        if let RenderNodeType::Equation(eq) = &node.node_type {
            if eq.script.contains("\\CDOT") && !eq.script.contains("\\TAB") {
                let layout = serde_json::to_string(&*eq.layout_box).unwrap();
                assert!(layout.contains('⋅'), "{}: {layout}", eq.script);
                assert!(!layout.contains("CDOT"));
                found += 1;
            }
        }
        pending.extend(node.children.iter());
    }
    assert!(found > 0, "원본의 인자 없는 곱셈점 수식을 발견해야 한다");
    let legacy_svg = core.render_page_svg_legacy_native(5).unwrap();
    assert!(
        legacy_svg.contains("matrix("),
        "OLE 논리 프레임의 독립 X/Y 투영"
    );
}

#[test]
fn empty_ole_contents_keeps_selection_without_painting_placeholder() {
    use rhwp::document_core::DocumentCore;
    use rhwp::renderer::render_tree::RenderNodeType;
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9858/실험6 Logic Gate.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap();
    let tree = core.build_page_render_tree(5).unwrap();
    let mut pending = vec![&tree.root];
    let mut empty_oles = 0;
    while let Some(node) = pending.pop() {
        if let RenderNodeType::RawSvg(raw) = &node.node_type {
            if raw.svg == "<g/>" && raw.control_ref.is_some() {
                assert!(node.bbox.width > 0.0 && node.bbox.height > 0.0);
                empty_oles += 1;
            }
        }
        pending.extend(node.children.iter());
    }
    assert_eq!(empty_oles, 2, "빈 Contents를 가진 원본 OLE 두 개");
}

#[test]
fn placeable_wmf_ole_uses_its_declared_window() {
    use base64::Engine;
    use rhwp::document_core::DocumentCore;
    use rhwp::renderer::render_tree::RenderNodeType;
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9858/실험7 Digital 연산회로.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap();
    // BinData 3의 placeable WMF 창은 595×214이다.
    let tree = core.build_page_render_tree(6).unwrap();
    let mut pending = vec![&tree.root];
    let mut found = false;
    while let Some(node) = pending.pop() {
        if let RenderNodeType::RawSvg(raw) = &node.node_type {
            if let Some((_, encoded)) = raw.svg.split_once("data:image/svg+xml;base64,") {
                let encoded = encoded.split('"').next().unwrap();
                let svg = String::from_utf8(
                    base64::engine::general_purpose::STANDARD
                        .decode(encoded)
                        .unwrap(),
                )
                .unwrap();
                if svg.contains("viewBox=\"0 0 595 214\"") {
                    found = true;
                }
            }
        }
        pending.extend(node.children.iter());
    }
    assert!(found, "OLE의 저장 창을 그대로 유지해야 한다");
}
