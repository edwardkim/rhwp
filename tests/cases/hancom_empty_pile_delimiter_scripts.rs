//! 관계형. PILE의 행 수·신축 대괄호·첨자와 명시 공백 뒤의 관계 기호 간격을 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:26:02+09:00 (8647db444271a5576e211a7741da1c92f3f8dc4f).
//! 보정 전 진단용. WASM에 구형 차트 라이브러리가 혼입됐다. 두 수식 회귀 파일의 일곱 대조 입력에는 해당 OOXML 차트가 없다. 실측을 갱신하기 전에는 최종 증거로 사용하지 않는다.
//! 2027-01-01 b12004b3cbbeb83d65af6c0225e48e3c6b4c4131 96 DPI, PDFium, 2px 이웃 색 경계 보정 전 raw 실루엣, Native Skia / WASM Canvas2D 순서.
//! 한글 2024 인쇄본의 9·18pt PILE 대조식과 별개로 합성 수식의 관계 기호 여백을 비교한다.
//! pile-delimiter-controls-9pt 전 1쪽 최저 99.43%(1쪽) / 99.37%(1쪽). 1쪽 99.43% / 99.37%.
//! pile-delimiter-controls-18pt 전 1쪽 최저 98.18%(1쪽) / 98.28%(1쪽). 1쪽 98.18% / 98.28%.
//! 원본·PDF와 전쪽 수치 mydocs/pr/assets/open_20261231/measurements21.md, mydocs/pr/archives/pr_10962_review.md.
//!
//! 이전 검사와 측정 기록
//! 관계형 검사. PILE의 빈 행 수와 다중 행 구분자에 붙은 첨자의 기준선 간격을 대조한다.
//! 인쇄 대조에는 `tests/fixtures/issue7642/pile-delimiter-controls-{9,18}pt.hwpx`와 각 한컴 2024 Print PDF를 썼다.
//! 2026-12-28(KST) PDFium 96 DPI, 색 경계 보정 전 2px 실루엣 일치율(raw). 각 문서는 1쪽이며 1쪽 수치가 전쪽 최저값이다.
//! 신축 대괄호 보정 전 `2649a20412d`의 Native Skia / fresh WASM은 9pt 99.09615% / 99.04659%,
//! 18pt 89.15632% / 89.32470%였다. [초기 전쪽 TSV와 확대 그림](https://github.com/seo-rii/rhwp/tree/d6aad909f8b3d2e5935a69e856153594f9c4df43/mydocs/pr/assets/issue_536/review-20261228/render)
//! 대괄호를 보정한 `c090ab9841e`의 Native Skia는 9pt 99.14545%, 18pt 98.26414%다.
//! 최종 동일 코드의 WASM 수치와 전쪽 TSV·확대 그림은 [PR #10962](https://github.com/edwardkim/rhwp/pull/10962) 본문에서 확인한다.
//! 빈 문서 `saved/blank2010.hwp`에 9pt와 18pt 수식을 삽입해 em 단위의 간격과 공개 파서의 행 수를 검사한다.
//! 삽입·편집·HML 저장이 남기는 개체 높이와 미리보기 높이도 표시와 같은 행 수를 갖는지 대조한다.
//! 합성 수식의 배치 규칙을 비교하므로 실문서의 쪽별 실루엣 수치를 이 입력의 측정값으로 쓰지 않는다.
//! 끝이 빈 PILE을 포함한 실문서는 `tests/fixtures/verified_exam_source_pages.tsv`의 all-13이며
//! 해당 원본과 한컴 2024 Print의 해시는 `mydocs/working/archives/task_m100_7642_stage78.md`에 있다.

use rhwp::model::control::{Control, Equation};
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

fn inserted(script: &str, size_hwpunit: u32) -> DocumentCore {
    let mut document =
        DocumentCore::from_bytes(include_bytes!("../../saved/blank2010.hwp")).unwrap();
    document.set_hangul2024_compat(true);
    document
        .insert_equation_native(0, 0, 0, script, size_hwpunit, 0)
        .unwrap();
    document
}

fn equation_layout(script: &str, size_hwpunit: u32) -> LayoutBox {
    let document = inserted(script, size_hwpunit);
    let tree = document.build_page_render_tree(0).unwrap();
    find_equation(&tree.root).unwrap_or_else(|| panic!("수식 노드가 없다: {script}"))
}

/// 첫 문단에서 수식의 컨트롤 번호와 저장된 개체를 찾는다.
fn stored_equation(document: &DocumentCore) -> (usize, &Equation) {
    document.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .enumerate()
        .find_map(|(index, control)| match control {
            Control::Equation(equation) => Some((index, equation.as_ref())),
            _ => None,
        })
        .expect("첫 문단에 수식이 없다")
}

fn stored_height(script: &str, size_hwpunit: u32) -> u32 {
    stored_equation(&inserted(script, size_hwpunit))
        .1
        .common
        .height
}

/// 편집창 미리보기 SVG가 선언한 높이(px).
fn preview_height(script: &str, size_hwpunit: u32) -> f64 {
    let document = DocumentCore::from_bytes(include_bytes!("../../saved/blank2010.hwp")).unwrap();
    let svg = document
        .render_equation_preview_native(script, size_hwpunit, 0)
        .unwrap();
    let (_, view_box) = svg.split_once("viewBox=\"0 0 ").unwrap();
    let (view_box, _) = view_box.split_once('"').unwrap();
    view_box.split_whitespace().nth(1).unwrap().parse().unwrap()
}

/// 마지막 행이 빈 PILE, 같은 자리에 글자가 있는 PILE, 한 행뿐인 PILE.
const TRAILING_ROWS: [(&str, &str, &str); 3] = [
    ("PILE{A#}", "PILE{A#B}", "PILE{A}"),
    (
        "LEFT [ X PILE{#} RIGHT ]",
        "LEFT [ X PILE{A#B} RIGHT ]",
        "LEFT [ X PILE{} RIGHT ]",
    ),
    (
        "LEFT [ X PILE{A#B#} RIGHT ]",
        "LEFT [ X PILE{A#B#C} RIGHT ]",
        "LEFT [ X PILE{A#B} RIGHT ]",
    ),
];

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

/// 9·18pt PILE의 두 행은 확장 대괄호의 양쪽 획을 그대로 받는다.
/// 별도 정렬 표식이 없는 줄에서 명시 공백 뒤의 관계 기호만 자동 간격을 한 번 더 쓴다.
#[test]
fn explicit_indent_preserves_pile_brackets_and_relation_spacing() {
    for size in [900, 1800] {
        let pile = equation_layout("LEFT [ X PILE{#} RIGHT ]", size);
        let LayoutKind::Paren {
            body,
            left_outline: Some(left),
            right_outline: Some(right),
            ..
        } = &pile.kind
        else {
            panic!("{size}HU 두 행 PILE 대괄호의 신축 획이 없다");
        };
        assert!(!left.is_empty() && !right.is_empty());
        assert!((pile.width - body.width - pile.font_size).abs() < 0.01);

        let lines = equation_layout("=Y#``=Y#X+Y#``X+Y", size);
        let LayoutKind::EqAlign { rows } = &lines.kind else {
            panic!("정렬 표식이 없는 네 줄이 필요하다");
        };
        assert_eq!(rows.len(), 4);
        let end = |i: usize| rows[i].1.x + rows[i].1.width;
        let indent = end(3) - end(2);
        assert!((indent / lines.font_size - 0.25).abs() < 0.01);
        let gap_em = (end(1) - end(0) - indent) / lines.font_size;
        assert!((gap_em - 0.21).abs() < 0.01, "{size}HU: {gap_em}em");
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

#[test]
fn stored_frame_and_preview_reserve_the_row_that_the_page_paints() {
    // 한컴은 저장된 수식 상자를 그대로 연다. 표시만 빈 행을 그리면 줄을 넘어 이웃 줄과 겹친다.
    for size_hwpunit in [900, 1000] {
        for (trailing, filled, shorter) in TRAILING_ROWS {
            let stored = stored_height(trailing, size_hwpunit);
            assert_eq!(stored, stored_height(filled, size_hwpunit), "{trailing}");
            assert!(stored > stored_height(shorter, size_hwpunit), "{trailing}");

            let painted = equation_layout(trailing, size_hwpunit).height;
            let stored_px = rhwp::renderer::hwpunit_to_px(stored as i32, 96.0);
            assert!(
                stored_px + 0.02 >= painted,
                "{trailing}: 저장 {stored_px:.2}px, 표시 {painted:.2}px"
            );
            // 미리보기는 저장할 상자와 같은 추정 배치이며 소수 둘째 자리까지 적는다.
            let preview = preview_height(trailing, size_hwpunit);
            assert!(
                (preview - stored_px).abs() <= 0.02,
                "{trailing}: 미리보기 {preview:.2}px, 저장 {stored_px:.2}px"
            );
        }
    }
}

#[test]
fn editing_a_script_stores_the_same_frame_as_inserting_it() {
    for (trailing, _, shorter) in TRAILING_ROWS {
        let expected = inserted(trailing, 900);
        let expected = &stored_equation(&expected).1.common;
        let mut document = inserted(shorter, 900);
        let index = stored_equation(&document).0;
        let properties = serde_json::json!({ "script": trailing }).to_string();
        document
            .set_equation_properties_native(0, 0, index, None, None, &properties)
            .unwrap();
        let edited = &stored_equation(&document).1.common;
        assert_eq!(
            (edited.width, edited.height),
            (expected.width, expected.height),
            "{trailing}"
        );
    }
}

#[test]
fn hml_keeps_the_trailing_row_through_import_edit_and_save() {
    // HML에는 수식 상자 크기가 없어 저장 검사는 읽기·편집이 만든 크기를 다시 계산해 대조한다.
    let open = |script: &str| {
        let xml = format!(
            r#"<HWPML Version="2.91"><HEAD/><BODY><SECTION><P><TEXT><EQUATION BaseLine="85" BaseUnit="900" TextColor="0" Version="Equation Version 60" Font="HYhwpEQ"><SCRIPT>{script}</SCRIPT></EQUATION></TEXT></P></SECTION></BODY><TAIL/></HWPML>"#
        );
        DocumentCore::from_bytes(xml.as_bytes()).unwrap()
    };
    let height = |document: &DocumentCore| stored_equation(document).1.common.height;
    for (trailing, filled, shorter) in TRAILING_ROWS {
        let imported = open(trailing);
        assert_eq!(height(&imported), height(&open(filled)), "{trailing}");
        imported
            .export_hml_native()
            .unwrap_or_else(|error| panic!("{trailing}: {error:?}"));

        let mut edited = open(shorter);
        let index = stored_equation(&edited).0;
        let properties = serde_json::json!({ "script": trailing }).to_string();
        edited
            .set_equation_properties_native(0, 0, index, None, None, &properties)
            .unwrap();
        assert_eq!(height(&edited), height(&imported), "{trailing}");
        let bytes = edited
            .export_hml_native()
            .unwrap_or_else(|error| panic!("{trailing}: {error:?}"));
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(height(&reopened), height(&imported), "{trailing}");
    }
}
