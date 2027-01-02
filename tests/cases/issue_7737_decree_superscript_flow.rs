//! 검사 유형: 관계형 — 위첨자와 뒤 본문의 같은 줄 소속·원문 보존을 검사한다.
//! 주석 갱신: 2027-01-02 13:40 KST.
//! 시행령 13쪽 보정 전 Native 99.16669%, fresh WASM 99.12883%(c89572f72a).
//! 정상 글꼴 환경·PDFium 96 DPI·Print·2px raw. px 좌표를 고정하지 않는다.
//! 한컴 2020 Hancom PDF Print의 3글꼴×3크기 독립 대조와 원본 13쪽에서
//! 본문/첨자 크기 92/59 장치 단위, 상향 0.44em을 확인했다.
//! 18쪽의 일반 공백/글꼴 공백 구분은 한컴 2020·2024 Print 36조건으로 대조한다.
//! 원본 속성과 독립 Print가 요구하는 `신고`의 줄 소속은 최소 글꼴 환경에서도 동일하다.

use rhwp::{
    renderer::{
        font_environment::FontEnvironment,
        render_tree::{RenderNode, RenderNodeType},
        script_metrics::ScriptMetricsContract,
    },
    DocumentCore,
};

fn line_text(node: &RenderNode) -> String {
    match &node.node_type {
        RenderNodeType::TextRun(run) => run.text.clone(),
        _ => node.children.iter().map(line_text).collect(),
    }
}

fn collect_lines(node: &RenderNode, out: &mut Vec<String>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        out.push(line_text(node));
    } else {
        for child in &node.children {
            collect_lines(child, out);
        }
    }
}

#[test]
fn desktop_print_superscript_keeps_the_following_word_on_its_source_line() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue6776/78494-virtual-convergence-industry-decree.hwpx"
    ))
    .unwrap();
    core.set_hangul2024_compat(false);
    core.set_font_environment(Some(
        FontEnvironment::from_json(include_str!(
            "../../mydocs/pr/assets/issues7733_7738_20261117/decree-print-font-environment/font-environment.json"
        ))
        .unwrap(),
    ))
    .unwrap();
    assert_eq!(core.page_count(), 74, "독립 Print의 전체 쪽수");
    let tree = core.build_page_render_tree(12).unwrap();
    let mut lines = Vec::new();
    collect_lines(&tree.root, &mut lines);
    let start = lines
        .iter()
        .position(|line| line.starts_with("위원회가 고시로 정하는 기준"))
        .expect("독립 Print 13쪽의 이어지는 본문 줄");
    assert_eq!(
        lines[start].trim_end(),
        "위원회가 고시로 정하는 기준* 이하인 경우에는 신고",
        "첨자 크기를 본문보다 크게 측정하여 마지막 글자를 다음 줄로 밀지 않는다"
    );
    assert_eq!(lines[start + 1].trim(), "의무 면제");
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.contains("위원회가 고시로 정하는 기준"))
            .count(),
        1,
        "해당 본문은 같은 쪽에 한 번만 소속한다"
    );
}

fn annotation_line<'a>(node: &'a RenderNode, annotation: &str) -> Option<&'a RenderNode> {
    if matches!(node.node_type, RenderNodeType::TextLine(_))
        && node.children.iter().any(|child| {
            matches!(&child.node_type, RenderNodeType::TextRun(run) if run.text == annotation)
        })
    {
        Some(node)
    } else {
        node.children
            .iter()
            .find_map(|child| annotation_line(child, annotation))
    }
}

#[test]
fn care_farming_hft_superscript_uses_scaled_letter_spacing() {
    // 한컴 2020 Print의 치유농업 시행계획 6쪽(pdf/hwpx/korean-government/
    // rda-care-farming-plan-2023-hwpx-2020.pdf)에서 위첨자와 화살표의 상대 전진을
    // 잰다. 원점 차이를 96 DPI에서 비교하며 글줄의 절대 좌표는 고정하지 않는다.
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx"
    ))
    .unwrap();
    // Native Print 내보내기와 같은 HWPX 첨자 계약을 선택하고 표시 글꼴은 고정하지 않는다.
    core.set_font_environment(Some(
        FontEnvironment::from_json(
            r#"{"id":"care-farming-print","substitutions":{},"preserveSourceMetrics":true}"#,
        )
        .unwrap(),
    ))
    .unwrap();
    assert_eq!(core.page_count(), 37);
    let tree = core.build_page_render_tree(5).unwrap();
    for (owner, label, following, label_advance, arrow_advance, last_number, last_advance) in [
        (62, "(2.36", "1.64)", 19.68, 9.76, "0.49", 361.76),
        (63, "(3.93", "4.40)", 19.04, 9.44, "0.36", 356.16),
        (64, "(3.94", "4.25)", 19.04, 9.44, "1.77", 228.16),
        (66, "(3.13", "2.76)", 19.36, 9.60, "0.21", 397.76),
    ] {
        let line = annotation_line(&tree.root, label).expect("Print 6쪽의 위첨자 줄");
        let runs: Vec<_> = line
            .children
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) => Some((node, run)),
                _ => None,
            })
            .collect();
        let start = runs.iter().position(|(_, run)| run.text == label).unwrap();
        let [(label_node, label_run), (arrow_node, arrow_run), (last_node, last_run)] =
            &runs[start..start + 3]
        else {
            unreachable!("위첨자 구간에 글자, 화살표, 뒤 숫자가 있다");
        };
        assert_eq!(arrow_run.text, "→");
        assert_eq!(last_run.text.trim_end(), following);
        for run in [label_run, arrow_run, last_run] {
            assert_eq!(run.para_index, Some(owner));
            assert!(run.style.superscript && run.style.source_font_is_hft);
            assert_eq!(run.style.script_metrics, ScriptMetricsContract::Hangul2024);
        }
        for (actual, reference) in [
            (arrow_node.bbox.x - label_node.bbox.x, label_advance),
            (last_node.bbox.x - arrow_node.bbox.x, arrow_advance),
        ] {
            assert!(
                (actual - reference).abs() <= 0.11,
                "{label}: 독립 Print 상대 전진 {reference}px, 실제 {actual}px"
            );
        }
        let (body_node, body_run) = runs
            .iter()
            .find(|(_, run)| run.text == last_number)
            .expect("뒤 본문 숫자는 같은 줄에 남는다");
        assert_eq!(body_run.para_index, Some(owner));
        assert!(!body_run.style.superscript && body_run.style.source_font_is_hft);
        let actual = body_node.bbox.x - label_node.bbox.x;
        assert!(
            (actual - last_advance).abs() <= 0.24,
            "{last_number}: 독립 Print의 뒤 본문 상대 위치 {last_advance}px, 실제 {actual}px"
        );
    }
}

/// 첨자의 자간은 글꼴 형식과 위·아래에 상관없이 줄어든 글자 크기를 따른다. 문서 #694의 한글 2020·2024
/// 대조 인쇄(TTF·HFT 11종 × 보통·위첨자·아래첨자 × 자간 0·±20%)에서 확인했다. 종전 기대값은 TTF와
/// 아래첨자에 본문 크기의 자간을 두었으나 인쇄 근거가 없었다.
#[test]
fn desktop_script_spacing_follows_the_script_size_for_every_font() {
    use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
    use rhwp::renderer::TextStyle;
    use std::sync::Arc;

    let style = |family: &str, hft, superscript, subscript| TextStyle {
        font_family: family.into(),
        metric_font_family: Some(family.into()),
        original_glyph_metric_family: Some(Arc::new(family.into())),
        source_font_is_hft: hft,
        font_size: 52.0 / 3.0,
        ratio: 0.95,
        letter_spacing: -91.0 / 75.0,
        script_metrics: ScriptMetricsContract::Hangul2024,
        superscript,
        subscript,
        ..Default::default()
    };
    let advance = |text, style: &TextStyle| {
        (EmbeddedTextMeasurer.compute_char_positions(text, style)[1] * 75.0).round() as u32
    };
    for (case, digit, arrow) in [
        (style("한양중고딕", false, true, false), 364, 732),
        (style("한양중고딕", true, false, false), 572, 1144),
        (style("한양중고딕", true, false, true), 364, 732),
        (style("휴먼명조", true, true, false), 364, 732),
    ] {
        assert_eq!(advance("2", &case), digit, "{case:?}");
        assert_eq!(advance("→", &case), arrow, "{case:?}");
    }
    assert_eq!(advance(" ", &style("한양중고딕", true, true, false)), 572);
}

fn first_contract(node: &RenderNode) -> Option<ScriptMetricsContract> {
    match &node.node_type {
        RenderNodeType::TextRun(run) => Some(run.style.script_metrics),
        _ => node.children.iter().find_map(first_contract),
    }
}

#[test]
fn hwp3_layout_retains_its_distinct_legacy_script_contract() {
    let core = DocumentCore::from_bytes(include_bytes!("../../samples/hwp3-sample16.hwp")).unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    assert_eq!(
        first_contract(&tree.root),
        Some(ScriptMetricsContract::Legacy)
    );
}

#[test]
fn desktop_script_spaces_keep_body_half_space_and_explicit_glyph_space_separate() {
    use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
    use rhwp::renderer::TextStyle;
    let measure = |style: &TextStyle| EmbeddedTextMeasurer.compute_char_positions(" ", style)[1];
    for family in ["HYGothic-Medium", "Malgun Gothic", "Haansoft Batang"] {
        for size in [12.0, 44.0 / 3.0, 24.0] {
            for superscript in [true, false] {
                for layout_half_space in [false, true] {
                    let body = TextStyle {
                        font_family: family.into(),
                        font_size: size,
                        script_metrics: ScriptMetricsContract::Hangul2024,
                        layout_half_space,
                        ..Default::default()
                    };
                    let script = TextStyle {
                        superscript,
                        subscript: !superscript,
                        ..body.clone()
                    };
                    assert_eq!(
                        measure(&script),
                        measure(&body),
                        "일반 공백은 첨자에 속해도 본문 em을 유지한다: {family} {size}, reflow={layout_half_space}"
                    );
                    let inherited_space = TextStyle {
                        font_space_em: Some(0.5),
                        inherited_half_space_em: true,
                        ..script.clone()
                    };
                    let inherited_body = TextStyle {
                        superscript: false,
                        subscript: false,
                        ..inherited_space.clone()
                    };
                    assert_eq!(
                        measure(&inherited_space),
                        measure(&inherited_body),
                        "상속한 언어의 반각 em은 명시적 글꼴 공백으로 오인하지 않는다"
                    );
                    let glyph_space = TextStyle {
                        font_space_em: Some(1.0 / 3.0),
                        ..script.clone()
                    };
                    let stored_glyph_space = TextStyle {
                        layout_half_space: false,
                        ..glyph_space.clone()
                    };
                    assert_eq!(
                        measure(&glyph_space),
                        measure(&stored_glyph_space),
                        "글꼴 공백 사용은 저장/재조판 모두 첨자 크기로 잰다"
                    );
                    let body_glyph_space = TextStyle {
                        superscript: false,
                        subscript: false,
                        ..glyph_space
                    };
                    assert!(measure(&stored_glyph_space) < measure(&body_glyph_space));
                }
            }
        }
    }
}

/// 시행령 74쪽의 TTF 대체 선언은 실제 중고딕의 전진을 유지하며 구형 프로그램 폭을 쓰지 않는다.
#[test]
fn declared_truetype_substitution_keeps_its_actual_parentheses_and_wrap() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue6776/78494-virtual-convergence-industry-decree.hwpx"
    ))
    .unwrap();
    core.set_hangul2024_compat(false);
    core.set_font_environment(Some(
        FontEnvironment::from_json(include_str!(
            "../../mydocs/verification/protected-font-supply/environments/decree-native.json"
        ))
        .unwrap(),
    ))
    .unwrap();
    assert_eq!(core.page_count(), 74);
    let trace: serde_json::Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(73, r#"{"maxCharacters":4096}"#)
            .unwrap(),
    )
    .unwrap();
    let mut count = 0;
    for record in trace["records"].as_array().unwrap() {
        if record["source"]["paragraphIndex"] != 769
            || record["source"]["nestedPath"] != serde_json::json!([0, 0, 0])
            || !matches!(record["source"]["character"].as_str(), Some("(" | ")"))
        {
            continue;
        }
        assert_eq!(record["document"]["altType"], 1);
        assert_eq!(record["document"]["substFont"], "HY중고딕");
        assert_eq!(
            record["layoutMetric"]["aliasResolvedFace"],
            "HYGothic-Medium"
        );
        assert_eq!(record["layoutMetric"]["finalAdvanceHwpunit"], 456);
        count += 1;
    }
    assert_eq!(count, 2);
    fn source_table(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(769) && table.cell_context.is_none())
        {
            return Some(node);
        }
        node.children.iter().find_map(source_table)
    }
    let tree = core.build_page_render_tree(73).unwrap();
    let table = source_table(&tree.root).expect("문단 769 표");
    let cell = table
        .children
        .iter()
        .find(|node| {
            matches!(&node.node_type,
        RenderNodeType::TableCell(cell) if cell.row == 0 && cell.col == 0)
        })
        .expect("첫 행 첫 칸");
    let mut lines = Vec::new();
    collect_lines(cell, &mut lines);
    assert_eq!(lines, ["(정성)영향집단", "명"]);
}
