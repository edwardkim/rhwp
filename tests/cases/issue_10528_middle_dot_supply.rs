//! [#10528] 자영업 생태계 보고서 69쪽의 맑은 고딕 U+30FB 공급자와 전진.
//! 관계형: 독립 한컴 2020 Print의 중점 15개는 함초롬돋움 0.970em을 사용한다.
//! 입력: samples/issue10528/self_employed_ecosystem_report.hwp.
//! 기준: pdf/issue10528/self_employed_ecosystem_report-2020.pdf, 130쪽.
//! 측정 근거: mydocs/pr/assets/integration_20261219_10534_10535/pr10535/middle-dot-print-observation.json.
//! 통합 보정 전 69쪽 Native 97.99%, WASM 97.66%(원 PR). 글꼴·전진 차이를 실제 원본에서 확인한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;

#[test]
fn missing_middle_dot_uses_hcr_dotum_for_advance_and_svg_paint() {
    let bytes = include_bytes!("../../samples/issue10528/self_employed_ecosystem_report.hwp");
    let core = DocumentCore::from_bytes(bytes).expect("원본 열기");
    assert_eq!(core.page_count(), 130);
    let trace: serde_json::Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(68, r#"{"maxCharacters":4096}"#)
            .expect("69쪽 글꼴 결정"),
    )
    .expect("결정 JSON");
    let dots: Vec<_> = trace["records"]
        .as_array()
        .expect("문자 기록")
        .iter()
        .filter(|r| r["source"]["character"] == "・")
        .collect();
    assert_eq!(dots.len(), 15);
    for dot in dots {
        assert_eq!(dot["document"]["face"], "맑은 고딕", "{dot}");
        let metric = &dot["layoutMetric"];
        assert_eq!(metric["aliasResolvedFace"], "HCR Dotum", "{metric}");
        assert_eq!(metric["widthSource"], "metricGlyphFallback", "{metric}");
        let advance = metric["baseAdvanceHwpunit"].as_f64().expect("자연 전진");
        assert!((advance - 950.0 * 0.970).abs() <= 3.0, "{advance} HU");
    }

    let svg = core.render_page_svg_native(68).expect("SVG 69쪽");
    let dots: Vec<_> = svg
        .split(">・</text>")
        .take(15)
        .filter_map(|prefix| prefix.rsplit_once("<text").map(|(_, tag)| tag))
        .collect();
    assert_eq!(dots.len(), 15);
    for tag in dots {
        assert!(
            tag.contains("font-family=\"&apos;HCR Dotum&apos;")
                || tag.contains("font-family=\"&apos;함초롬돋움&apos;"),
            "{tag}"
        );
    }
}
