//! [관계형] #10147의 이중 세로선과 뒤따르는 글자의 전진폭.
//! 주석 갱신 2026-12-13 05:26:25 KST. 직전 파일 변경 d1d80e919f7ff4813c27ee573d778a00b93f5d22 (2026-12-12 21:32:12 +0900).
//! 2026-12-13 한컴 2020 Print 대비 96dpi, 색상 경계 보정 전 2px 내용 실루엣.
//! vert-pair-none HWP 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! vert-pair-none HWPX 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! 근거 mydocs/pr/assets/rionhwang0-20261213/maintainer.tsv 및 같은 폴더의 print-receipts.json.
//!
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
#[test]
fn mixed_spelling_and_explicit_delimiters_keep_their_roles() {
    assert_eq!(lookup_symbol("vErT"), None);
    assert_eq!(symbol("vErT"), None);
    assert!(matches!(
        parse("LEFT lVert x RIGHT rVert"),
        EqNode::Paren { left, right, .. } if left == "‖" && right == "‖"
    ));
}

#[test]
fn modern_double_bar_uses_the_print_face_and_advances_past_the_full_slot() {
    use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn collect<'a>(node: &'a RenderNode, out: &mut Vec<&'a LayoutBox>) {
        if let RenderNodeType::Equation(eq) = &node.node_type {
            assert_eq!(eq.script, "Vert x Vert");
            out.push(&eq.layout_box);
        }
        for child in &node.children {
            collect(child, out);
        }
    }

    fn glyphs(node: &LayoutBox, x: f64, y: f64, out: &mut Vec<(char, f64, f64)>) {
        let x = x + node.x;
        let y = y + node.y;
        match &node.kind {
            LayoutKind::Row(items) => {
                for item in items {
                    glyphs(item, x, y, out);
                }
            }
            LayoutKind::FontGlyph {
                text, font_family, ..
            } if text == "∥" => {
                assert!(font_family.starts_with("Haansoft Batang"));
                out.push(('∥', x, y + node.baseline));
            }
            LayoutKind::Text(t) | LayoutKind::FontGlyph { text: t, .. }
                if matches!(t.as_str(), "x" | "𝑥") =>
            {
                out.push(('x', x, y + node.baseline));
            }
            LayoutKind::HancomGlyphs(run) if run.glyphs == "\u{e0fc}" => {
                out.push(('x', x, y + node.baseline));
            }
            LayoutKind::Space(_) => {}
            other => panic!("예상 밖의 수식 요소 {other:?}"),
        }
    }

    let core = rhwp::DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10147/vert-pair-none.hwpx"
    ))
    .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let mut equations = Vec::new();
    collect(&page.root, &mut equations);
    assert_eq!(equations.len(), 1);
    let mut origins = Vec::new();
    glyphs(equations[0], 0.0, 0.0, &mut origins);
    // 한컴 2020 독립 Print의 기호·x·기호 원점을 첫 기호 기준으로 비교한다.
    assert_eq!(origins.iter().map(|v| v.0).collect::<String>(), "∥x∥");
    for (_, _, y) in &origins[1..] {
        assert!((y - origins[0].2).abs() < 1e-6, "공통 기준선 {origins:?}");
    }
    for (i, pt) in [(1, 10.434), (2, 16.431)] {
        let dx = origins[i].1 - origins[0].1;
        assert!(
            (dx - pt * 96.0 / 72.0).abs() <= 2.0,
            "인쇄 원점 {origins:?}"
        );
    }
}
