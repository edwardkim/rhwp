//! 관계형 검사. 현대 한컴 수식의 점열 전진 폭과 피연산자 경계를 비교한다.
//! 주석 갱신 2026-12-22T10:26:49+09:00.
//! 합성 수식으로 명령·원문 기호의 글꼴과 전진 폭, 연산자 간격을 em 단위로 검사한다.
//! 실제 문서의 쪽이나 픽셀 좌표를 검사하지 않아 합성 입력에 다른 문서의 실루엣 수치를 적용하지 않는다.
//! 원본 글꼴 전진과 한컴 Print의 관측 근거는 `mydocs/pr/assets/issues-oldest-batch13-20261221/10077/analysis.md`에 있다.
//! 실문서 대조 입력은 `tests/fixtures/verified_exam_source_pages.tsv`의 all-13이다.

use rhwp::model::{control::Control, control::Equation, paragraph::Paragraph};
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn layout(script: &str, version_info: &str) -> LayoutBox {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut doc = core.document().clone();
    let mut equation = Equation {
        script: script.into(),
        version_info: version_info.into(),
        font_name: "HYhwpEQ".into(),
        font_size: 900,
        baseline: 66,
        ..Default::default()
    };
    equation.common.width = 15_629;
    equation.common.height = 2070;
    equation.common.treat_as_char = true;
    equation.common.attr = 1;
    let mut paragraph = Paragraph::new_empty();
    paragraph.text = "\u{fffc}".into();
    paragraph.char_count = 2;
    paragraph.char_offsets = vec![0];
    paragraph.controls = vec![Control::Equation(Box::new(equation))];
    doc.sections[0].paragraphs = vec![paragraph];
    core.set_document(doc);

    fn equation_layout(node: &RenderNode) -> Option<&LayoutBox> {
        if let RenderNodeType::Equation(equation) = &node.node_type {
            return Some(&equation.layout_box);
        }
        node.children.iter().find_map(equation_layout)
    }

    let tree = core.build_page_render_tree(0).unwrap();
    equation_layout(&tree.root).expect(script).clone()
}

fn glyphs<'a>(value: &'a LayoutBox, x: f64, out: &mut Vec<(&'a LayoutBox, f64)>) {
    let x = x + value.x;
    match &value.kind {
        LayoutKind::Row(items) => items.iter().for_each(|child| glyphs(child, x, out)),
        LayoutKind::Space(_) | LayoutKind::Empty => {}
        _ => out.push((value, x)),
    }
}

const MODERN: &str = "Equation Version 60";

#[test]
fn modern_cdots_keeps_its_source_advance_and_operand_spacing() {
    let value = layout("43 CDOTS 50", MODERN);
    let mut glyphs_in_row = Vec::new();
    glyphs(&value, 0.0, &mut glyphs_in_row);
    let [(before, before_x), (dots, dots_x), (_, after_x)] = glyphs_in_row.as_slice() else {
        panic!("expected two numbers and CDOTS: {glyphs_in_row:?}");
    };
    assert!(
        matches!(&dots.kind, LayoutKind::FontGlyph { text, font_family, .. }
        if text == "⋯" && font_family.starts_with("HYhwpEQ,"))
    );
    let em = dots.font_size;
    assert!((dots.width / em - 1.0).abs() < 0.02);
    for gap in [
        dots_x - before_x - before.width,
        after_x - dots_x - dots.width,
    ] {
        assert!((gap / em - 0.21).abs() < 0.02, "CDOTS gap {gap}");
    }
}

#[test]
fn neighboring_operators_share_cdots_edges_until_an_explicit_gap() {
    fn gaps(script: &str) -> [f64; 2] {
        let value = layout(script, MODERN);
        let mut ink = Vec::new();
        glyphs(&value, 0.0, &mut ink);
        let [_, (before, before_x), (dots, dots_x), (_, after_x), _] = ink.as_slice() else {
            panic!("expected two numbers, two operators and CDOTS: {ink:?}");
        };
        [
            (dots_x - before_x - before.width) / dots.font_size,
            (after_x - dots_x - dots.width) / dots.font_size,
        ]
    }

    let joined = gaps("43+CDOTS+50");
    let spaced = gaps("43+`CDOTS`+50");
    assert!(joined.into_iter().all(|gap| gap.abs() < 0.01), "{joined:?}");
    assert!(spaced.into_iter().all(|gap| gap > 0.3), "{spaced:?}");
}

#[test]
fn modern_ldots_uses_batang_advance_with_a_lowered_baseline() {
    // #10077 한컴 2020 Print의 LDOTS는 한컴바탕 850/1024em과 양쪽 0.21em을 쓴다.
    let value = layout("43 LDOTS 50", MODERN);
    let mut ink = Vec::new();
    glyphs(&value, 0.0, &mut ink);
    let [(before, before_x), (dots, dots_x), (_, after_x)] = ink.as_slice() else {
        panic!("expected two numbers and LDOTS: {ink:?}");
    };
    let LayoutKind::HancomGlyphs(run) = &dots.kind else {
        panic!("expected LDOTS in a glyph run: {:?}", dots.kind);
    };
    assert_eq!(run.font_family, "Haansoft Batang");
    assert_eq!(run.glyphs, "…");
    assert_eq!(run.positions.len(), 1);
    let em = dots.font_size;
    let origin = dots_x + run.positions[0];
    let advance = (850.0 / 1024.0 * em).round();
    assert!((run.baseline_shift / em - 0.35).abs() < 0.01);
    for gap in [origin - before_x - before.width, after_x - origin - advance] {
        assert!((gap / em - 0.21).abs() < 0.02, "LDOTS gap {gap}");
    }
}

#[test]
fn small_set_operators_consume_one_em_without_extra_spacing() {
    for (script, expected) in [("43 CAP 50", "∩"), ("43 CUP 50", "∪")] {
        let value = layout(script, MODERN);
        let mut ink = Vec::new();
        glyphs(&value, 0.0, &mut ink);
        let [(before, before_x), (op, op_x), (_, after_x)] = ink.as_slice() else {
            panic!("expected two numbers and a small set operator: {ink:?}");
        };
        assert!(
            matches!(&op.kind, LayoutKind::FontGlyph { text, font_family, .. }
            if text == expected && font_family.starts_with("HYhwpEQ,"))
        );
        assert!((op.width / op.font_size - 1.0).abs() < 0.02);
        assert!((op_x - before_x - before.width).abs() < 0.01);
        assert!((after_x - op_x - op.width).abs() < 0.01);
    }
}

#[test]
fn other_dot_commands_and_legacy_cdots_keep_their_existing_glyph_paths() {
    for (script, version, expected) in [("43 VDOTS 50", MODERN, "⋮"), ("43 CDOTS 50", "", "⋯")]
    {
        let value = layout(script, version);
        let mut ink = Vec::new();
        glyphs(&value, 0.0, &mut ink);
        assert!(
            ink.iter().any(|(leaf, _)| matches!(&leaf.kind,
            LayoutKind::MathSymbol(text) if text == expected)),
            "{script}: {ink:?}"
        );
    }
}
