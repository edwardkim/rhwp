//! 관계형 검사. 현대 수식의 미세 간격과 구형 수식의 선언 폭에 따른 피연산자 배치를 비교한다.
//! 주석 갱신 2026-12-28T15:43:20+09:00. 직전 변경 6c8dc1129c500ea5dd34d8b387a7df70804a2e28 (2026-12-28T15:15:53+09:00).
//! 2026-12-28, 7e1cd6988eb의 Native Skia와 CI WASM Canvas2D를 한컴 2020 Print와 비교했다.
//! 각 문서는 전체 1쪽이다. 96 DPI, 반경 2px의 색상 경계 보정 전 실루엣 최저값은 다음과 같다.
//! - legacy-hy-commands.hwpx 1쪽 Native 97.88588%, WASM 96.74408%.
//! - legacy-hy-slots.hwpx 1쪽 Native 96.22359%, WASM 94.80737%.
//! - 10077-equations.hwpx 1쪽 Native 97.80564%, WASM 98.51662%.
//! - legacy-group-operator-boundaries.hwpx 1쪽 Native 99.80173%, WASM 97.84946%.
//!
//! [원본·인쇄본·전쪽 TSV와 명령별 확대 판독](https://github.com/seo-rii/rhwp/tree/dd020ffd05695113e6a36ca6643767858f42bedd/mydocs/pr/assets/issue_536/review-20261228-followup/oldeq)
//! 구형 합성 입력은 첫 문서 C01~08의 수식과 선언 폭을 사용한다. 대체 글꼴과 인쇄본의 기호 획이
//! 다르므로 전진 폭과 피연산자 간격의 비율을 검사한다. 현대식 합성 입력은 em 단위의 간격을 검사한다.
//! 현대식 전진과 간격의 근거는 `mydocs/pr/assets/issues-oldest-batch13-20261221/10077/analysis.md`와
//! `tests/fixtures/verified_exam_source_pages.tsv`의 all-13을 참고한다.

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

#[test]
fn legacy_dot_and_set_commands_use_the_declared_char_frame() {
    for command in ["CDOTS", "LDOTS", "CAP", "CUP"] {
        for edge in [" ", "+"] {
            let script = format!("43{edge}{command}{edge}50");
            let row = layout(&script, "");
            let mut ink = Vec::new();
            glyphs(&row, 0.0, &mut ink);
            let mut origins = Vec::new();
            for (leaf, x) in ink {
                match &leaf.kind {
                    LayoutKind::HancomGlyphs(run) => {
                        origins.extend(run.positions.iter().map(|p| p + x));
                    }
                    LayoutKind::MathSymbol(_) => origins.push(x),
                    _ => panic!("unexpected glyph for {script}"),
                }
            }
            let mid = if edge == "+" { 3 } else { 2 };
            assert_eq!(origins.len(), 2 * mid + 1);
            // Type3의 전각 기호는 반각 숫자 두 자리만큼 전진한다.
            // 양옆 +가 있으면 각 경계에 첫 여백의 절반을 더 소비한다.
            let digit = origins[1] - origins[0];
            let before = origins[mid] - origins[mid - 1];
            let after = origins[mid + 1] - origins[mid];
            let gap = if edge == "+" { origins[0] / 2.0 } else { 0.0 };
            let target = if edge == "+" { after } else { digit };
            assert!((before / target - 1.0).abs() < 0.02, "{script}");
            assert!(((after - gap) / digit - 2.0).abs() < 0.02, "{script}");
            let right = origins.last().unwrap() + digit;
            assert!((right / (15_629.0 / 75.0) - 1.0).abs() < 0.01, "{script}");
        }
    }
}
