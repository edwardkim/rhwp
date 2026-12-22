//! 관계형 검사. PILE의 빈 행 수와 다중 행 구분자에 붙은 첨자의 기준선 간격을 대조한다.
//! 주석 갱신 2026-12-22T10:26:59+09:00.
//! 빈 문서 `saved/blank2010.hwp`에 9pt와 18pt 수식을 삽입해 em 단위의 간격과 공개 파서의 행 수를 검사한다.
//! 합성 수식의 배치 규칙을 비교하므로 실문서의 쪽별 실루엣 수치를 이 입력의 측정값으로 쓰지 않는다.
//! 끝이 빈 PILE을 포함한 실문서는 `tests/fixtures/verified_exam_source_pages.tsv`의 all-13이며
//! 해당 원본과 한컴 2024 Print의 해시는 `mydocs/working/task_m100_7642_stage78.md`에 있다.

use rhwp::renderer::equation::ast::EqNode;
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::equation::parser::parse;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn find_equation(node: &RenderNode) -> Option<LayoutBox> {
    if let RenderNodeType::Equation(equation) = &node.node_type {
        return Some(equation.layout_box.as_ref().clone());
    }
    node.children.iter().find_map(find_equation)
}

fn equation_layout(script: &str, size_hwpunit: u32) -> LayoutBox {
    let mut document =
        DocumentCore::from_bytes(include_bytes!("../../saved/blank2010.hwp")).unwrap();
    document.set_hangul2024_compat(true);
    document
        .insert_equation_native(0, 0, 0, script, size_hwpunit, 0)
        .unwrap();
    let tree = document.build_page_render_tree(0).unwrap();
    find_equation(&tree.root).unwrap_or_else(|| panic!("수식 노드가 없다: {script}"))
}

fn delimiter_height(layout: &LayoutBox) -> f64 {
    match &layout.kind {
        LayoutKind::Paren {
            delimiter_height, ..
        } => *delimiter_height,
        _ => panic!("원본 LEFT/RIGHT 구조가 없다: {:?}", layout.kind),
    }
}

#[test]
fn modern_document_pile_reserves_each_explicit_empty_row() {
    let plain = equation_layout("LEFT [ X RIGHT ]", 900);
    let empty = equation_layout("LEFT [ X PILE{} RIGHT ]", 900);
    let two = equation_layout("LEFT [ X PILE{#} RIGHT ]", 900);
    let three = equation_layout("LEFT [ X PILE{##} RIGHT ]", 900);
    let empty_height = delimiter_height(&empty);
    let two_height = delimiter_height(&two);
    let three_height = delimiter_height(&three);

    assert!(empty_height < empty.font_size * 1.2);
    assert!(delimiter_height(&plain) < plain.font_size * 1.2);
    assert!(two_height > two.font_size * 2.0);
    // 한컴 Print에서 세 번째 행은 이미 확장된 두 행의 구분자에 10.31pt를 더한다.
    let row_pitch_em = (three_height - two_height) / two.font_size;
    assert!(
        (row_pitch_em - 10.31244 / 9.0).abs() <= 0.01,
        "{row_pitch_em}"
    );
    for rows in ["A#", "#A", "A#B"] {
        let layout = equation_layout(&format!("LEFT [ X PILE{{{rows}}} RIGHT ]"), 900);
        assert!(
            (delimiter_height(&layout) - two_height).abs() < 0.03,
            "{rows}"
        );
    }
}

#[test]
fn limits_follow_the_height_of_the_enclosing_bracket() {
    // 한컴 2024 Print의 두 행과 세 행은 BaseUnit이 달라도 같은 em 격자를 쓴다.
    let cases = [
        ('[', ']', "#", 900, 16.54785 / 9.0),
        ('[', ']', "##", 900, 26.98021 / 9.0),
        ('[', ']', "#", 1800, 33.216 / 18.0),
        ('[', ']', "##", 1800, 53.840 / 18.0),
        ('(', ')', "#", 1800, 33.216 / 18.0),
    ];
    for (left, right, rows, size_hwpunit, expected_em) in cases {
        let script = format!("LEFT {left} X PILE{{{rows}}} RIGHT {right} _{{3}}^{{5}}");
        let layout = equation_layout(&script, size_hwpunit);
        let LayoutKind::SubSup { base, sub, sup } = &layout.kind else {
            panic!("구분자가 두 첨자를 소유해야 한다: {script}")
        };
        let upper = sup.y + sup.baseline;
        let lower = sub.y + sub.baseline;
        let body = base.y + base.baseline;
        assert!(upper < body && lower > body, "{script}");
        assert!(
            ((lower - upper) / layout.font_size - expected_em).abs() <= 0.05,
            "{script} at {size_hwpunit}HU: {upper:.2} → {lower:.2}"
        );
    }
}

#[test]
fn each_limit_keeps_its_offset_when_the_other_is_absent() {
    let group = "LEFT [ X PILE{#} RIGHT ]";
    let paired = equation_layout(&format!("{group} _{{3}}^{{5}}"), 900);
    let upper = equation_layout(&format!("{group} ^{{5}}"), 900);
    let lower = equation_layout(&format!("{group} _{{3}}"), 900);
    let LayoutKind::SubSup { base, sup, sub } = &paired.kind else {
        panic!("쌍 첨자가 없다")
    };
    let LayoutKind::Superscript { base: b1, sup: s1 } = &upper.kind else {
        panic!("위첨자가 없다")
    };
    let LayoutKind::Subscript { base: b2, sub: s2 } = &lower.kind else {
        panic!("아래첨자가 없다")
    };
    let baseline = |layout: &LayoutBox| layout.y + layout.baseline;
    assert!((baseline(sup) - baseline(base) - (baseline(s1) - baseline(b1))).abs() < 0.03);
    assert!((baseline(sub) - baseline(base) - (baseline(s2) - baseline(b2))).abs() < 0.03);
}

#[test]
fn other_delimited_bases_keep_their_script_positions() {
    // 같은 한컴 Print의 18pt 단일 줄과 분수에는 PILE의 행이 없다.
    let cases = [
        ("LEFT [ X RIGHT ] _{3}^{5}", 12.591 / 18.0),
        ("LEFT [ {X} over {Y} RIGHT ] _{3}^{5}", 35.854 / 18.0),
    ];
    for (script, expected_em) in cases {
        let layout = equation_layout(script, 1800);
        let kind = match &layout.kind {
            LayoutKind::Row(items) if items.len() == 1 => &items[0].kind,
            kind => kind,
        };
        let LayoutKind::SubSup { sub, sup, .. } = kind else {
            panic!("구분자에 달린 첨자가 없다: {script}")
        };
        let separation = (sub.y + sub.baseline) - (sup.y + sup.baseline);
        assert!(
            (separation / layout.font_size - expected_em).abs() <= 0.05,
            "{script}"
        );
    }
}

#[test]
fn public_equation_parser_keeps_its_pile_row_contract() {
    let EqNode::Pile { rows, .. } = parse("PILE{#}") else {
        panic!("공개 문법의 PILE 구조가 없다")
    };
    assert_eq!(rows.len(), 1);
}
