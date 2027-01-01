//! 관계형 검사. 프라임 표기 두 가지의 전진 폭과 풀이의 어절 경계를 비교한다.
//! 주석 갱신 2026-12-22T10:26:34+09:00.
//! 같은 원본의 2026-12-22 선행 측정. 한컴 2024 Print와 PDFium 96 DPI, 반경 2px의 보정 전 실루엣을 비교했다.
//! 22쪽 Native 98.71243%, fresh WASM 98.77988%. 전 24쪽 최저는 각각 98.04287%, 98.03191%다.
//! 입력은 `tests/fixtures/verified_exam_source_pages.tsv`의 all-11이다.
//! 인쇄 기록은 `mydocs/pr/archives/pr_7600_review_impl.md`의 input-07에 있다.
//! 한컴 Print의 두 번째 풀이 줄에서 D′의 프라임과 다음 한글 원점 사이 간격은 3.48pt와 3.60pt다.
//! 직접 입력한 프라임과 prime 명령 모두 같은 전진 폭을 더하고 다음 어절은 다음 줄로 넘어간다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::equation::layout::LayoutBox;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn lines<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        out.push(node);
    }
    for child in &node.children {
        lines(child, out);
    }
}

fn text(line: &RenderNode) -> String {
    line.children
        .iter()
        .filter_map(|child| match &child.node_type {
            RenderNodeType::TextRun(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect::<String>()
        .split_whitespace()
        .collect()
}

fn equations(line: &RenderNode) -> Vec<(&str, f64)> {
    line.children
        .iter()
        .filter_map(|child| match &child.node_type {
            RenderNodeType::Equation(eq) => Some((eq.script.trim(), child.bbox.width)),
            _ => None,
        })
        .collect()
}

#[test]
fn literal_and_command_primes_keep_the_same_advance_before_the_word_wrap() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/3-09월_교육_통합_2024-미주사이20.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    let page = core.build_page_render_tree(21).unwrap();
    let mut rows = Vec::new();
    lines(&page.root, &mut rows);
    let target = rows
        .windows(3)
        .find(|window| {
            text(window[0]).starts_with("두점,에서두점,를포함하는밑면에")
                && text(window[1]).starts_with("각각,이라하고,두점")
        })
        .expect("첫 풀이의 연속 세 줄");
    let plain = equations(target[0]);
    let primed = equations(target[1]);
    assert_eq!(
        plain.iter().map(|v| v.0).collect::<Vec<_>>(),
        ["rmC", "rmD", "rmA", "rmB"]
    );
    assert_eq!(
        primed.iter().map(|v| v.0).collect::<Vec<_>>(),
        ["rmC prime", "rmD′", "rmC prime", "rmD′", "rmAB"]
    );
    let c_prime = primed[0].1 - plain[0].1;
    assert!(c_prime > 0.0);
    for pair in primed[..4].chunks_exact(2) {
        assert!((pair[0].1 - plain[0].1 - c_prime).abs() < 0.01);
        assert!((pair[1].1 - plain[1].1 - c_prime).abs() < 0.01);
    }
    // 앞 줄은 재측정할 수식의 소유 범위 밖이다. 두 번째 줄의 마지막
    // 어절은 다음 줄로 옮겨 가며 텍스트와 인라인 개체는 한 번만 남는다.
    assert!(text(target[0]).ends_with("내린수선의발을"));
    assert!(text(target[1]).ends_with("선분에내린"));
    assert_eq!(text(target[2]), "수선의발을각각,라하자.");
    assert_eq!(
        equations(target[2]).iter().map(|v| v.0).collect::<Vec<_>>(),
        ["rm E", "rmF"]
    );
}

/// 빈 문서에 수식 하나를 넣고 최종 렌더 트리의 수식 상자를 돌려준다.
/// `implicit`이면 글꼴·버전 문자열이 생략된 구형 HWP5 수식으로 바꾼다.
fn inserted(script: &str, size: u32, implicit: bool) -> LayoutBox {
    fn find(node: &RenderNode) -> Option<LayoutBox> {
        if let RenderNodeType::Equation(eq) = &node.node_type {
            return Some((*eq.layout_box).clone());
        }
        node.children.iter().find_map(find)
    }
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_equation_native(0, 0, 0, script, size, 0)
        .unwrap();
    if implicit {
        let mut document = core.document().clone();
        let equation = document.sections[0].paragraphs[0]
            .controls
            .iter_mut()
            .find_map(|control| match control {
                Control::Equation(equation) => Some(equation),
                _ => None,
            })
            .expect("삽입한 수식");
        equation.implicit_legacy_font = true;
        equation.font_name.clear();
        equation.version_info.clear();
        core.set_document(document);
    }
    find(&core.build_page_render_tree(0).unwrap().root).expect("삽입한 수식의 배치 상자")
}

/// 프라임이 겹치거나 비ASCII 글자·첨자에 붙어 한 토큰이 되어도 명령과 같은 상자를 쓴다.
#[test]
fn joined_literal_primes_use_the_command_advance() {
    for size in [900, 1000] {
        for (literal, command) in [
            ("f′′", "f prime prime"),
            ("rmD′′", "rm D prime prime"),
            ("α′", "alpha prime"),
            ("가′", "가 prime"),
            ("D^′", "D^prime"),
        ] {
            let literal_box = inserted(literal, size, false);
            let command_box = inserted(command, size, false);
            assert!(literal_box.width > 0.0);
            assert!(
                (literal_box.width - command_box.width).abs() < 0.01,
                "{size}HU {literal}: {} != {command}: {}",
                literal_box.width,
                command_box.width
            );
        }
    }
}

/// 프라임을 기호로 나누어도 앞뒤 첨자는 붙은 글자 전체를 소유한다.
#[test]
fn joined_literal_primes_keep_their_script_owner() {
    for (literal, grouped) in [
        ("x^α′", "x^{alpha prime}"),
        ("α′^2", "{alpha prime}^2"),
        ("α′_2", "{alpha prime}_2"),
    ] {
        let literal_box = inserted(literal, 1000, false);
        let grouped_box = inserted(grouped, 1000, false);
        for (actual, expected) in [
            (literal_box.width, grouped_box.width),
            (literal_box.height, grouped_box.height),
            (literal_box.baseline, grouped_box.baseline),
        ] {
            assert!(
                (actual - expected).abs() < 0.01,
                "{literal}: {actual} != {grouped}: {expected}"
            );
        }
    }
}

/// 구형 글꼴 수식은 프라임을 일반 글자로 읽어 원래의 구형 글줄 높이를 유지한다.
#[test]
fn implicit_legacy_primes_stay_on_the_legacy_line() {
    let line = inserted("x", 1000, true).height;
    assert!(line > inserted("x", 1000, false).font_size);
    for script in ["x′", "x′′", "가′"] {
        let height = inserted(script, 1000, true).height;
        assert!(
            height >= line - 0.01,
            "{script}: {height}px가 구형 글줄 {line}px보다 낮다"
        );
    }
}
