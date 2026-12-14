//! 결측 기호와 호환 조판이 다른 글꼴로 공급하는 기호는 측정에서 선택한 프로그램으로 그린다.
use super::TextStyle;

/// 원 글꼴의 hit, 명시적 대체 설정, HFT 전진 계약을 다시 추측하지 않는다.
/// 글줄 측정의 최종 결정이 공급자를 선택한 낱글자만 paint에 전달한다.
pub(crate) fn family(style: &TextStyle, text: &str) -> Option<&'static str> {
    let mut chars = text.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    // 한컴 2024의 낫표·괄호는 원 글꼴에도 글리프가 있지만 전진과 잉크가 다르다.
    // 최종 측정에서 실제로 공급자를 선택한 경우에만 그리는 글꼴도 바꾼다.
    if !matches!(
        ch,
        '\u{2022}' | '\u{2024}' | '\u{2027}' | '\u{21B3}' | '\u{257A}' | '\u{2981}'
    ) && !super::layout::hancom2024_resupplies_glyph(style, ch)
    {
        return None;
    }
    let decision = super::layout::char_width_decision(&[ch], &[1], 0, style, true);
    if !matches!(
        decision.width_source,
        "metricGlyphFallback" | "declaredGlyphFallbackMetric"
    ) {
        return None;
    }
    // 측정에 쓰인 호환 폭 이름이 실제 설치 프로그램을 보증하지는 않는다.
    // 명시적인 glyph 공급 체인이 있으면 paint는 그 체인에서 선택한다.
    let metric = decision.metric?.metric.name;
    if decision.width_source == "declaredGlyphFallbackMetric"
        && style.glyph_fallback_advance_explicit
    {
        let declared = style
            .font_family
            .split(',')
            .nth(1)
            .map(|name| name.trim().trim_matches(['\'', '"']));
        if !declared.is_some_and(|name| name.eq_ignore_ascii_case(metric)) {
            return None;
        }
    }
    Some(metric)
}

/// Canvas의 크기·장평·첨자·굵기 계약은 기존 공통 descriptor를 재사용한다.
pub(crate) fn canvas_descriptor(style: &TextStyle, text: &str) -> Option<String> {
    let family = family(style, text)?;
    let mut paint_style = style.clone();
    paint_style.font_family = family.to_owned();
    Some(
        super::canvas_text_font::CanvasTextFont::for_positioned_text(&paint_style, 0.0)
            .descriptor()
            .to_owned(),
    )
}
