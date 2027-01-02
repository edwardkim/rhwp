//! 결측 기호와 호환 조판이 다른 글꼴로 공급하는 기호는 측정에서 선택한 프로그램으로 그린다.
use super::TextStyle;

/// 원 글꼴의 hit, 명시적 대체 설정, HFT 전진 계약을 다시 추측하지 않는다.
/// 글줄 측정의 최종 결정이 공급자를 선택한 낱글자만 paint에 전달한다.
pub(crate) fn family(style: &TextStyle, text: &str) -> Option<&'static str> {
    let mut chars = text.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        if !super::contains_old_hangul_jamo(text) {
            return None;
        }
        let (metric, _, _) = super::font_metrics_data::legacy_jamo_supplier(style, text)?;
        return Some(metric.requested_name);
    }
    family_for_char(style, ch)
}

fn family_for_char(style: &TextStyle, ch: char) -> Option<&'static str> {
    // 원본 한양중고딕의 ∼은 한 글자 칸을 거의 채운다. 전각 물결을 가진 한컴돋움으로 그려야
    // 잉크 폭이 맞는다(문서 #1124 8쪽: 원본 0.16~0.86em, 한컴돋움 0.16~0.84em).
    if ch == '\u{223C}'
        && style.source_font_is_hft
        && !style.natural_program_metrics
        && !style.glyph_fallback_advance_explicit
        && style
            .original_glyph_metric_family
            .as_deref()
            .is_some_and(|face| face == "한양중고딕")
    {
        return Some("Haansoft Dotum");
    }
    // 한컴 2024의 낫표·괄호는 원 글꼴에도 글리프가 있지만 전진과 잉크가 다르다.
    // 최종 측정에서 실제로 공급자를 선택한 경우에만 그리는 글꼴도 바꾼다.
    if !matches!(
        ch,
        '`' | '\u{2013}'
            | '\u{2022}'
            | '\u{2024}'
            | '\u{2027}'
            | '\u{21B3}'
            | '\u{257A}'
            | '\u{26AA}'
            | '\u{2981}'
            | '\u{30FB}'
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

/// The layer replay uses the public supply names of the same font families.
/// Only scalars with a measured paint supplier are transmitted. The source
/// text, logical style and advances remain owned by the original run.
pub(crate) fn layer_families<'a>(
    style: &'a TextStyle,
    text: &'a str,
) -> impl Iterator<Item = (usize, &'static str)> + 'a {
    text.chars()
        .take(crate::paint::MAX_PORTABLE_GLYPHS_PER_RUN)
        .enumerate()
        .filter_map(move |(index, ch)| {
            let family = family_for_char(style, ch)?;
            let supply_name = match family {
                "HCR Batang" => "함초롬바탕",
                "HCR Dotum" => "함초롬돋움",
                "Haansoft Batang" => "한컴바탕",
                "Haansoft Dotum" => "한컴돋움",
                other => other,
            };
            Some((index, supply_name))
        })
}

/// CSS와 인쇄 윤곽이 같은 글꼴을 사용하도록 낱글자 그리기용 스타일을 공유한다.
/// 원본 스타일은 줄의 전진과 배치 계산에 그대로 사용한다.
pub(crate) fn canvas_paint(style: &TextStyle, text: &str) -> Option<(TextStyle, String)> {
    let family = family(style, text)?;
    let mut paint_style = style.clone();
    paint_style.font_family = family.to_owned();
    let font = super::canvas_text_font::CanvasTextFont::for_positioned_text(&paint_style, 0.0);
    Some((paint_style, font.descriptor().to_owned()))
}
