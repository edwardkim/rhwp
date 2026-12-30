//! 실제 과거 분할 저장본과 독립 한컴2024 Print의130쪽 기호 슬롯 계약.
//! 원문 △/U+2024는 보존하고 그리는 글리프만 수식 기호로 투영한다.
//! 주석 갱신 2026-12-31 KST: 저장 폭 투영(#695)에 맞춰 전진 허용 오차를 독립 Print 원점 간격으로 바꿨다.
//! 두 Type3 기호의 독립 /Widths=1000/1000em; 페이지 절대 px 고정은 아니다.
use rhwp::renderer::{
    equation::{
        hancom_glyphs::GlyphRun,
        layout::{LayoutBox, LayoutKind},
    },
    layout::{EmbeddedTextMeasurer, TextMeasurer},
    render_tree::{EquationNode, RenderNode, RenderNodeType},
};
use rhwp::DocumentCore;
fn energy(node: &RenderNode) -> Option<&EquationNode> {
    if let RenderNodeType::Equation(e) = &node.node_type {
        if e.script.contains("0.5") && e.script.contains("V_imp") {
            return Some(e);
        }
    }
    node.children.iter().find_map(energy)
}

#[test]
fn body_multiplication_keeps_its_independent_proportional_slot() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue1949_giant_cell_nested_tables_perf.hwp"),
    )
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(true);
    let tree = core.build_page_render_tree(82).unwrap();
    fn target(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::TextRun(run)
            if run.display_or_text().contains("48cm × 66cm"))
        {
            return Some(node);
        }
        node.children.iter().find_map(target)
    }
    let node = target(&tree.root).expect("독립 Print83쪽의 본문 치수 표기 소속");
    let RenderNodeType::TextRun(run) = &node.node_type else {
        unreachable!()
    };
    let positions = run.layout_positions.clone().unwrap_or_else(|| {
        EmbeddedTextMeasurer.compute_char_positions(run.display_or_text(), &run.style)
    });
    let index = run
        .display_or_text()
        .chars()
        .position(|c| c == '×')
        .unwrap();
    // 같은 HFT 프로그램의 독립 원본83쪽/분할140쪽 /Widths=616/1000em.
    // 장치 전진 격자 오차만 허용하는 원본 글리프 비율이며 절대 px 핀이 아니다.
    let advance = positions[index + 1] - positions[index];
    assert!(
        (advance / run.style.font_size - 0.616).abs() < 0.004,
        "원본 곱셈 기호에 대체 TTF의 전각 폭을 적용하지 않는다: {advance}"
    );
    assert!(
        (positions.last().unwrap() - node.bbox.width).abs() < 1e-6,
        "실제 run 상자와 paint의 문자 전진은 같은 결과를 소비"
    );
    assert!(
        core.extract_page_text_native(82)
            .unwrap()
            .contains("48cm × 66cm"),
        "기호와 앞뒤 치수의 원문 소속·순서 보존"
    );
}
fn literal_run(b: &LayoutBox) -> Option<&GlyphRun> {
    match &b.kind {
        LayoutKind::HancomGlyphs(r) if r.glyphs.contains('△') => Some(r),
        LayoutKind::Row(children) => children.iter().find_map(literal_run),
        LayoutKind::FontStyle { body, .. } => literal_run(body),
        _ => None,
    }
}
#[test]
fn literal_symbols_use_independent_full_em_slots_in_final_paint() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/issue4138/tab-period-split.hwp"),
    )
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(true);
    let tree = core.build_page_render_tree(129).unwrap();
    let eq = energy(&tree.root).expect("독립 Print130쪽의 운동 에너지 수식 소속");
    assert!(eq.script.contains("△․"), "원본 기호 스크립트 보존");
    assert!(
        core.extract_page_text_native(129).unwrap().contains("△․"),
        "텍스트 추출은 그리기용 글리프로 대체하지 않음"
    );
    let glyphs = literal_run(&eq.layout_box).expect("실제 paint가 읽는 수식 글꼴의 기호 슬롯");
    assert_eq!(glyphs.glyphs, "△․");
    assert_eq!(glyphs.positions.len(), 2);
    // 식 전체를 저장 폭에 맞추므로 전진은 정확한 1em이 아니다. 독립 Print130쪽의 두 기호
    // 원점 239.07·251.06px 간격 11.99px(글자 12px)과 비교한다.
    let advance = (glyphs.positions[1] - glyphs.positions[0]) / eq.font_size;
    assert!(
        (advance - 11.99 / 12.0).abs() < 0.02,
        "독립 Type3의 첫 기호1em 전진폭: {advance}"
    );
    assert!(
        (glyphs.width / eq.font_size - 2.0).abs() < 0.04,
        "독립 Type3의 두 기호2em 슬롯"
    );
    let painted = eq
        .svg_content
        .lines()
        .filter(|l| l.contains('△') || l.contains('․'))
        .collect::<Vec<_>>();
    assert_eq!(painted.len(), 2);
    assert!(
        painted
            .iter()
            .all(|l| l.contains("font-family=\"RHWP Hancom Legacy Equation\"")),
        "SVG도 공통 글리프 선택을 소비"
    );
}
