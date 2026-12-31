//! 해소한 구두점 언어 슬롯을 측정과 실제 표시가 함께 소비하는 run에 반영한다.

use super::{ComposedLine, ComposedTextRun, ResolvedStyleSet};
use crate::renderer::style_resolver::ResolvedCharStyle;

/// 반각 공백은 상속한 언어의 em·장평으로 전진하며 자간은 영문 슬롯을 쓴다.
/// 글꼴 자체의 공백 폭을 선언한 경로는 그 독립 계약을 유지한다.
fn space_origin(ch: char, inherited: usize, style: Option<&ResolvedCharStyle>) -> Option<usize> {
    let style = style?;
    (matches!(ch, ' ' | '\u{00a0}')
        && inherited != 1
        && style.font_space_em.is_none()
        && (style.font_size_for_lang(inherited) != style.font_size_for_lang(1)
            || style.ratio_for_lang(inherited) != style.ratio_for_lang(1)))
    .then_some(inherited)
}

pub(super) fn apply_space_origin(
    output: &mut super::TextStyle,
    styles: &ResolvedStyleSet,
    style_id: u32,
    origin: usize,
) {
    let Some(source) = styles.char_styles.get(style_id as usize) else {
        return;
    };
    let em = output.font_size * output.ratio;
    if output.font_space_em.is_none() && em > 0.0 {
        // font_space_em은 현재 표시 슬롯 em의 비율이다. 전진의 원래 em만
        // 환산하므로 영문 자간·글자 위치와 원본 글자모양을 바꾸지 않는다.
        output.font_space_em =
            Some(0.5 * source.font_size_for_lang(origin) * source.ratio_for_lang(origin) / em);
        output.inherited_half_space_em = true;
    }
}

pub(super) fn character_style(
    ch: char,
    inherited: usize,
    styles: &ResolvedStyleSet,
    id: u32,
) -> super::TextStyle {
    match try_character_style(
        ch,
        inherited,
        styles,
        id,
        &crate::renderer::style_resolver::storage::Unbounded,
    ) {
        Ok(style) => style,
        Err(never) => match never {},
    }
}

pub(super) fn try_character_style<S: crate::renderer::style_resolver::storage::Storage>(
    ch: char,
    inherited: usize,
    styles: &ResolvedStyleSet,
    style_id: u32,
    storage: &S,
) -> Result<super::TextStyle, S::Error> {
    let origin = space_origin(ch, inherited, styles.char_styles.get(style_id as usize));
    let lang = metric_slot(ch, inherited, styles, style_id);
    let mut output =
        crate::renderer::layout::try_resolved_to_text_style(styles, style_id, lang, storage)?;
    if let Some(origin) = origin {
        apply_space_origin(&mut output, styles, style_id, origin);
    }
    Ok(output)
}

fn slot(
    ch: char,
    inherited: usize,
    regenerated: bool,
    style: Option<&ResolvedCharStyle>,
    styles: &ResolvedStyleSet,
) -> usize {
    let Some(style) = style else {
        return inherited;
    };
    // 한양신명조 원본의 영문 슬롯을 굴림으로 공급한 독립 한컴 2020 Print는
    // 전각 물결표·작은 빈 원·대시에도 같은 굴림을 쓴다. 원본 슬롯 속성이
    // 같은 경우에만 영문 측정과 표시가 해당 기호를 함께 소유한다.
    // 기호 슬롯에 한컴바탕을 별도로 공급하면 작은 빈 원은 그 슬롯에 남는다.
    // 용역설계서 10·16~18쪽의 독립 2020 Print가 이 프로그램으로 빈 원을 찍는다.
    let hanyang_metric = Some(crate::renderer::legacy_font_advances::HANYANG_HFT_METRIC_FACE);
    let symbol_uses_batang = ch == '\u{25E6}'
        && style.glyph_fallback_advance_explicit_for_lang(5)
        && style
            .font_family_for_lang(5)
            .split(',')
            .nth(1)
            .map(str::trim)
            == Some("Haansoft Batang");
    if matches!(ch, '\u{FF5E}' | '\u{25E6}' | '\u{2013}')
        && !symbol_uses_batang
        && inherited == 5
        && style.ascii_punct_latin_slot
        && style.font_family_for_lang(1).split(',').next() == Some("Gulim")
        && style.metric_face_for_lang(1) == hanyang_metric
        && style.metric_face_for_lang(5) == hanyang_metric
        && style.font_size_for_lang(1) == style.font_size_for_lang(5)
        && style.ratio_for_lang(1) == style.ratio_for_lang(5)
        && style.letter_spacing_for_lang(1) == style.letter_spacing_for_lang(5)
        && style.font_position_for_lang(1) == style.font_position_for_lang(5)
    {
        return 1;
    }
    // 같은 face여도 중립 문자의 표시·자간에 쓰는 영문 속성은 한글과 다를 수 있다.
    // 공백 전진의 원래 em은 space_origin에서 보존한다.
    let explicit_metrics_differ = style.font_size_for_lang(inherited)
        != style.font_size_for_lang(1)
        || style.letter_spacing_for_lang(inherited) != style.letter_spacing_for_lang(1)
        || style.ratio_for_lang(inherited) != style.ratio_for_lang(1);
    // 상속된 한글 프로그램에 구두점이 없고 원문의 영문
    // 프로그램에 있으면, 그 글리프를 공급하는 슬롯이 측정과 paint를 함께 소유한다.
    // HWP3의 기존 계약과, 원본 HFT 슬롯에 실제 CFF가 공급된 계약을 함께 소비한다.
    // 이름만 있거나 TTF 대체 공급인 경우에는 기존 원본 폭 계약을 유지한다.
    let program_has_punctuation = |lang| {
        let font = styles.native_pua_fonts.get_otf(
            style.font_family_for_lang(lang),
            style.bold,
            style.italic,
        )?;
        if styles.source_hwp3_native {
            // 선택한 글꼴 프로그램과 동명의 다른 설치 face를 섞어 한글 슬롯의
            // 결측을 가리면 원문이 지정한 영문 슬롯을 잃는다.
            let identity = style.font_families_primary_program.get(lang)?.as_ref();
            return Some(font.has_original_punctuation(identity, ch));
        }
        style
            .source_hft_for_lang(lang)
            .then(|| font.primary_cff_has_glyph(ch))
            .flatten()
    };
    let supplied_latin_punctuation = inherited != 1
        && ch.is_ascii_punctuation()
        && program_has_punctuation(inherited) == Some(false)
        && program_has_punctuation(1) == Some(true);
    // HWP5 한자·일본어·기호 뒤 ASCII 구두점은 앞 글자의 프로그램을 상속하지 않는다.
    // 한자 뒤는 독립 Print의 궁서/굴림/바탕 등 같은 크기 대조에서, 일본어와 기호(㎒ □ → ① ※)
    // 뒤는 일곱 슬롯에 서로 다른 글꼴을 둔 합성 입력(`samples/lang_slot/gen_lang_slot_probe.py`)의
    // 한컴 2020·2024 Print에서 구두점 8자가 모두 영문 슬롯으로 그려지는 것을 확인했다.
    // 일반 한글 뒤 구두점의 기존 프로그램 계약과 HWP3 cmap 공급 규칙은 유지한다.
    // 일본어·기호와 영문의 글꼴 프로그램이 같으면 어느 슬롯이든 같은 출력이므로 글줄을 나누지 않는다.
    let foreign_latin_punctuation = !styles.source_hwp3_native
        && ch.is_ascii_punctuation()
        && (inherited == 2
            || matches!(inherited, 3 | 5) && !style.slots_share_program(inherited, 1));
    // HWP3는 글꼴 유형 표기가 없는 원본도 사용한다. 독립 2020 Print는
    // 같은 영문 원본의 구두점 폭을 쓰며, 확인한 글리프만 해당 슬롯에 둔다.
    let uses_hft_source = |slot| {
        style.source_hft_for_lang(slot)
            || (styles.source_hwp3_native && !style.source_ttf_for_lang(slot))
    };
    let measured_latin_punctuation = inherited == 0
        && ch.is_ascii_punctuation()
        && uses_hft_source(0)
        && uses_hft_source(1)
        && style
            .original_glyph_metric_face_for_lang(1)
            .is_some_and(|face| {
                use crate::renderer::font_metrics_data::{
                    declared_original_glyph_advance_em, find_metric,
                };
                find_metric(face, style.bold, style.italic)
                    .is_some_and(|metric| metric.metric.hangul.is_none())
                    && declared_original_glyph_advance_em(face, style.bold, style.italic, ch)
                        .is_some()
            });
    if supplied_latin_punctuation || foreign_latin_punctuation || measured_latin_punctuation {
        1
    } else if style.explicit_latin_slot && super::is_latin_slot_punct(ch) {
        1
    } else if explicit_metrics_differ
        && (matches!(ch, ' ' | '\u{00a0}') || ch.is_ascii_punctuation())
    {
        1
    } else if !style.ascii_punct_latin_slot {
        inherited
    } else if ch.is_ascii_punctuation() {
        1
    } else if regenerated {
        super::reflow_punctuation_slot(ch, inherited, true)
    } else {
        inherited
    }
}

/// 줄 채움과 실제 run 분할이 동일한 중립 문자 슬롯을 소비한다.
pub(super) fn metric_slot(
    ch: char,
    inherited: usize,
    styles: &ResolvedStyleSet,
    style_id: u32,
) -> usize {
    slot(
        ch,
        inherited,
        false,
        styles.char_styles.get(style_id as usize),
        styles,
    )
}

pub(super) fn try_resolve_run_slots<S: crate::storage::Storage>(
    lines: &mut [ComposedLine],
    text: &str,
    styles: &ResolvedStyleSet,
    regenerated: bool,
    storage: &S,
) -> Result<(), S::Error> {
    // 공백 양옆의 문자 소속은 스타일·줄 분할 전 원문에서 판정한다.
    let chars: Vec<char> = if styles.word_spacing.active() && text.contains(' ') {
        storage.collect(text.chars())?
    } else {
        Vec::new()
    };
    for line in lines {
        let mut offset = line.char_start;
        let mut resolved = storage.vec(0)?;
        for run in std::mem::take(&mut line.runs) {
            let style = styles.char_styles.get(run.char_style_id as usize);
            let start_index = offset;
            let has_word_space = !chars.is_empty() && run.text.contains(' ');
            if !chars.is_empty() {
                offset += run.source_scalar_count();
            }
            if run.char_overlap.is_some()
                || (!has_word_space
                    && !run.text.chars().any(|ch| {
                        slot(ch, run.lang_index, regenerated, style, styles) != run.lang_index
                    }))
            {
                storage.push(&mut resolved, run)?;
                continue;
            }
            // 원문 글자를 바꾸지 않고 같은 run의 언어 경계만 나눈다. 공백도
            // 명시한 영문 속성이 다르면 그 슬롯을 쓰되 뒤 글자의 상속 언어는 유지한다.
            // 겹침 문자·PUA 표시 변환은 이 구성 결과 뒤에서 한 번 수행된다.
            let mut start = 0;
            let mut model_start = 0;
            let mut lang = run.lang_index;
            let mut origin = run.neutral_space_origin;
            let mut metric = run.space_metric;
            for (scalar, (byte, ch)) in run.text.char_indices().enumerate() {
                let next = slot(ch, run.lang_index, regenerated, style, styles);
                let next_origin = space_origin(ch, run.lang_index, style);
                let next_metric = if has_word_space && ch == ' ' {
                    styles
                        .word_spacing
                        .metric_at(&chars, start_index + scalar)
                        .unwrap_or(run.space_metric)
                } else {
                    run.space_metric
                };
                if (next, next_origin, next_metric) != (lang, origin, metric) {
                    if byte > start {
                        storage.push(
                            &mut resolved,
                            ComposedTextRun {
                                text: storage.string(&run.text[start..byte])?,
                                display_text: run.try_display_for_model_range(
                                    model_start,
                                    scalar,
                                    storage,
                                )?,
                                lang_index: lang,
                                neutral_space_origin: origin,
                                space_metric: metric,
                                ..run.try_clone(storage)?
                            },
                        )?;
                    }
                    start = byte;
                    model_start = scalar;
                    lang = next;
                    origin = next_origin;
                    metric = next_metric;
                }
            }
            if start < run.text.len() {
                storage.push(
                    &mut resolved,
                    ComposedTextRun {
                        display_text: run.try_display_for_model_range(
                            model_start,
                            run.text.chars().count(),
                            storage,
                        )?,
                        text: storage.string(&run.text[start..])?,
                        lang_index: lang,
                        neutral_space_origin: origin,
                        space_metric: metric,
                        ..run
                    },
                )?;
            }
        }
        line.runs = resolved;
    }
    Ok(())
}
