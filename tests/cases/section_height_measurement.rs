//! 관계형. 빈 구역과 문단 하나가 있는 구역의 측정 결과를 비교한다.
//! 주석 갱신 2026-12-22T09:06:24+09:00. 이관 전 height_measurer.rs의 마지막 변경 2026-12-22T00:48:31+09:00 (6f5b82fe25b418b6f209f0f3f3f75437250132e7).
//! 합성 문단에 저장한 글줄이 양의 높이를 만드는지 검사한다. 대응하는 인쇄 원본은 없다.

use rhwp::model::paragraph::{LineSeg, Paragraph};
use rhwp::renderer::composer::ComposedParagraph;
use rhwp::renderer::height_measurer::HeightMeasurer;
use rhwp::renderer::style_resolver::ResolvedStyleSet;

#[test]
fn test_measure_empty_section() {
    let measurer = HeightMeasurer::with_default_dpi();
    let paragraphs: Vec<Paragraph> = Vec::new();
    let composed: Vec<ComposedParagraph> = Vec::new();
    let styles = ResolvedStyleSet::default();

    let result = measurer.measure_section(&paragraphs, &composed, &styles, None);
    assert!(result.fallback_paragraphs.is_empty());
    assert!(result.tables.is_empty());
}

#[test]
fn test_measure_single_paragraph() {
    let measurer = HeightMeasurer::with_default_dpi();
    let paragraphs = vec![Paragraph {
        line_segs: vec![LineSeg {
            line_height: 400,
            ..Default::default()
        }],
        ..Default::default()
    }];
    let composed: Vec<ComposedParagraph> = Vec::new();
    let styles = ResolvedStyleSet::default();

    let result = measurer.measure_section(&paragraphs, &composed, &styles, None);
    assert_eq!(result.fallback_paragraphs.len(), 1);
    assert!(result.fallback_paragraphs[0].total_height > 0.0);
}
