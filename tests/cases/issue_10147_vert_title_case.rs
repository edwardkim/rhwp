//! [관계형] 문서 수식의 이중 세로선 전진폭과 표시되는 명령·문자 구분.
//! 주석 갱신 2026-12-13 06:48:27 KST. 직전 파일 변경 3d3be6b3755aaf69172bb3c862d220e4f211affa (2026-12-13 05:31:39 +0900).
//! 2026-12-13 한컴 2020 Print 대비 96dpi, 색상 경계 보정 전 2px 내용 실루엣.
//! vert-pair-none-2020.hwp 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! vert-pair-none.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! repro_eq_case.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! mixed-four-none.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! case-control.hwpx 전체 1쪽, 1쪽 및 전쪽 최저 Native 100.00%·fresh WASM 100.00%.
//! 근거 mydocs/pr/assets/rionhwang0-20261213/maintainer.tsv 및 같은 폴더의 print-receipts.json.
//!
//! 2026-12-21 #10148 원본·독립 한컴 2024 재저장본 2쪽 Native/fresh WASM 모두 100.00%.
//! 근거 mydocs/pr/assets/issues-oldest-batch14-20261221/10148/final.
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

mod command_case {
    use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
    use rhwp::renderer::equation::symbols::{DecoKind, FontStyleKind};
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    const FIXTURE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/samples/issue10147");

    // 독립 인쇄본의 HYhwpEQ 문자와 공개 수학 글꼴의 같은 변수를 비교한다.
    // 1과 2는 이 대조본에 쓰인 두 숫자다. 명령의 유무는 별도로 배치 구조에서 검사한다.
    fn letter(ch: char) -> char {
        let (first, latin) = match ch {
            '\u{e000}'..='\u{e019}' => ('\u{e000}', 'A'),
            '\u{e0e5}'..='\u{e0fe}' => ('\u{e0e5}', 'a'),
            '𝐴'..='𝑍' => ('𝐴', 'A'),
            '𝑎'..='𝑧' => ('𝑎', 'a'),
            '\u{e034}' => return '1',
            '\u{e035}' => return '2',
            _ => return ch,
        };
        char::from_u32(u32::from(latin) + u32::from(ch) - u32::from(first)).unwrap()
    }

    fn signature(node: &LayoutBox, out: &mut String) {
        match &node.kind {
            LayoutKind::Row(items) => {
                for item in items {
                    signature(item, out);
                }
            }
            LayoutKind::HancomGlyphs(run) => out.extend(run.glyphs.chars().map(letter)),
            LayoutKind::Text(text)
            | LayoutKind::Number(text)
            | LayoutKind::FontGlyph { text, .. } => out.extend(text.chars().map(letter)),
            LayoutKind::FontStyle { style, body } => {
                // 같은 서식을 겹쳐 적용해도 인쇄한 글자는 한 번만 로만 또는 이탤릭으로 보인다.
                let mut leaf = body.as_ref();
                while let LayoutKind::FontStyle {
                    style: nested,
                    body: child,
                } = &leaf.kind
                {
                    if nested != style {
                        break;
                    }
                    leaf = child.as_ref();
                }
                out.push_str(match style {
                    FontStyleKind::Roman => "rm{",
                    FontStyleKind::Italic => "it{",
                    other => panic!("예상하지 않은 글꼴 전환 {other:?}"),
                });
                signature(leaf, out);
                out.push('}');
            }
            LayoutKind::Fraction {
                numer,
                denom,
                rule_start,
                rule_end,
                rule_thickness,
                ..
            } => {
                assert!(numer.y + numer.baseline < denom.y + denom.baseline);
                assert!(rule_start < rule_end && *rule_thickness > 0.0);
                out.push_str("over{");
                signature(numer, out);
                out.push_str("}{");
                signature(denom, out);
                out.push('}');
            }
            LayoutKind::Decoration {
                kind: DecoKind::Bar,
                body,
                ..
            } => {
                out.push_str("bar{");
                signature(body, out);
                out.push('}');
            }
            LayoutKind::Space(_) | LayoutKind::Empty => {}
            other => panic!("예상하지 않은 수식 배치 {other:?}"),
        }
    }

    fn collect<'a>(node: &'a RenderNode, out: &mut Vec<(&'a str, &'a LayoutBox)>) {
        if let RenderNodeType::Equation(eq) = &node.node_type {
            out.push((&eq.script, &eq.layout_box));
        }
        for child in &node.children {
            collect(child, out);
        }
    }

    fn check_document(name: &str, expected: &[(&str, &str)]) {
        let bytes = std::fs::read(std::path::Path::new(FIXTURE_DIR).join(name)).unwrap();
        let core = rhwp::DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(core.page_count(), 1, "{name}");
        let page = core.build_page_render_tree(0).unwrap();
        let mut equations = Vec::new();
        collect(&page.root, &mut equations);
        assert_eq!(equations.len(), expected.len(), "{name}");
        for ((script, layout), &(original, printed)) in equations.into_iter().zip(expected) {
            assert_eq!(script, original, "{name} 수식 원문과 순서");
            let mut actual = String::new();
            signature(layout, &mut actual);
            assert_eq!(actual, printed, "{name} {script:?}");
        }
    }

    #[test]
    fn original_mixed_commands_are_printed_as_variables() {
        check_document(
            "repro_eq_case.hwpx",
            &[
                ("rM A", "rMA"),
                ("a iT B", "aiTB"),
                ("1 oVer 2", "1oVer2"),
                ("bAr {x}", "bArx"),
                ("Vert", "∥"),
            ],
        );
    }

    #[test]
    fn lower_upper_and_initial_capital_forms_keep_their_command_roles() {
        // 두 글자 명령의 두 번째 대문자와 끝 대문자는 같은 입력으로 두 번 등장한다.
        check_document(
            "mixed-four-none.hwpx",
            &[
                ("rm A", "rm{A}"),
                ("RM A", "rm{A}"),
                ("Rm A", "rm{A}"),
                ("rM A", "rMA"),
                ("rM A", "rMA"),
                ("a it B", "ait{B}"),
                ("a IT B", "ait{B}"),
                ("a It B", "ait{B}"),
                ("a iT B", "aiTB"),
                ("a iT B", "aiTB"),
                ("1 over 2", "over{1}{2}"),
                ("1 OVER 2", "over{1}{2}"),
                ("1 Over 2", "over{1}{2}"),
                ("1 oVer 2", "1oVer2"),
                ("1 oveR 2", "1oveR2"),
                ("bar {x}", "bar{x}"),
                ("BAR {x}", "bar{x}"),
                ("Bar {x}", "bar{x}"),
                ("bAr {x}", "bArx"),
                ("baR {x}", "baRx"),
            ],
        );
    }
}

#[test]
fn issue_10148_inline_pipe_and_vert_share_the_source_glyph_and_advance() {
    use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    fn equations<'a>(node: &'a RenderNode, result: &mut Vec<(&'a str, &'a LayoutBox)>) {
        if let RenderNodeType::Equation(eq) = &node.node_type {
            result.push((&eq.script, &eq.layout_box));
        }
        for child in &node.children {
            equations(child, result);
        }
    }
    fn source_pipe(node: &LayoutBox) -> usize {
        match &node.kind {
            LayoutKind::HancomGlyphs(run) => {
                run.glyphs.chars().filter(|&ch| ch == '\u{e04d}').count()
            }
            LayoutKind::Row(children) => children.iter().map(source_pipe).sum(),
            LayoutKind::FontStyle { body, .. } | LayoutKind::Paren { body, .. } => {
                source_pipe(body)
            }
            _ => 0,
        }
    }
    let core = rhwp::DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10148/repro_inline_pipe_vert.hwpx"
    ))
    .unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let mut runs = Vec::new();
    equations(&page.root, &mut runs);
    assert_eq!(
        runs.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
        ["P ( A | B )", "P ( A vert B )", "vert", "|"]
    );
    assert!((runs[0].1.width - runs[1].1.width).abs() < 0.001);
    for (_, layout) in &runs {
        assert_eq!(source_pipe(layout), 1);
    }
    // 한컴 2024 Print의 1100 HU 독립 단독 수식은 3px(225 HU) 전진한다.
    for (_, layout) in &runs[2..] {
        assert!((layout.width - 3.0).abs() < 0.01, "width {}", layout.width);
    }
}
