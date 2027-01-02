//! 폰트 메트릭 조회 facade.
//!
//! Task #4964 W6에서 historical generated data와 measured/manual overlay를 물리적으로 분리했다.
//! 이 파일은 공통 type, 별칭, lookup/index와 두 data 영역의 기존 순서 합성만 소유한다.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::renderer::font_rule_layout_metric_projection::find_font_rule_layout_metric;

#[path = "font_metrics_vertical.rs"]
mod vertical;
pub(crate) use vertical::{
    bottom_aligned_descent_em, font_line_box_em, top_aligned_ascent_em, win_descent_em,
};

#[path = "font_metric_gyeonggi.rs"]
mod gyeonggi;

#[path = "font_metric_han_santteut.rs"]
mod han_santteut;

#[path = "font_metric_legacy_faces.rs"]
mod legacy_faces;

#[path = "font_metric_hci_poppy.rs"]
mod hci_poppy;

#[path = "font_metric_hci_tulip.rs"]
mod hci_tulip;

#[path = "font_metric_human_moeum_t.rs"]
mod human_moeum_t;

#[path = "font_metric_math_alphabet.rs"]
mod math_alphabet;

#[path = "font_metric_math_symbols.rs"]
mod math_symbols;

#[path = "font_metric_cjk_punctuation.rs"]
mod cjk_punctuation;
#[path = "font_metric_supplementary_pictographs.rs"]
mod supplementary_pictographs;

#[path = "font_metric_contextual_scripts.rs"]
mod contextual_scripts;
pub(crate) use contextual_scripts::indic_number_print_notdef_em;
#[path = "font_metric_math_symbol_blocks.rs"]
mod math_symbol_blocks;

#[path = "font_metric_hangul_jamo.rs"]
mod hangul_jamo;

pub(crate) fn uses_hangul_jamo_overlay(metric: &FontMetric, character: char) -> bool {
    hangul_jamo::width(metric, character).is_some()
}
/// 실제 선택한 주 글꼴의 음절 폭을 일반 한글과 같은 단위로 반환한다.
pub(crate) fn old_hangul_syllable_advance_em(
    family: &str,
    bold: bool,
    italic: bool,
    glyph: char,
) -> Option<f64> {
    let found = find_metric(family, bold, italic)?;
    let width = hangul_jamo::compatibility_syllable_width(found.metric, glyph)?;
    Some(f64::from(width) / f64::from(found.metric.em_size))
}

/// 2020 Print의 첫가끝 조합. 호환 글리프가 없는 음절은 초성만 전진하고
/// 중성·종성은 같은 자리에 겹친다. 현대 음절과 고립 자모는 여기서 선택하지 않는다.
pub(crate) fn legacy_jamo_supplier(
    style: &super::TextStyle,
    cluster: &str,
) -> Option<(MetricLookupDecision<'static>, char, f64)> {
    if style.hangul2024_layout
        || style.source_font_is_hft
        || style.italic
        || style.glyph_fallback_advance_explicit
    {
        return None;
    }
    let mut chars = cluster.chars();
    let lead = chars.next()?;
    if !super::conjoining_jamo::is_hangul_choseong(lead)
        || !super::conjoining_jamo::is_hangul_jungseong(chars.next()?)
        || chars
            .next()
            .is_some_and(|c| !super::conjoining_jamo::is_hangul_jongseong(c))
        || chars.next().is_some()
    {
        return None;
    }
    let mapped = super::pua_glyph::candidate(cluster);
    if mapped.is_some_and(|glyph| {
        !super::pua_oldhangul::is_pua_old_hangul(glyph)
            || style
                .native_otf_metrics
                .as_ref()
                .is_some_and(|font| font.primary_has_glyph(glyph) == Some(true))
    }) {
        return None;
    }
    let primary = style
        .font_family
        .split(',')
        .next()?
        .trim()
        .trim_matches(['\'', '"']);
    let face = match primary {
        "Malgun Gothic" | "맑은 고딕" => "HCR Dotum",
        "NanumGothic" | "나눔고딕" if mapped.is_none() => "HCR Dotum",
        "Haansoft Batang" | "한컴바탕" | "NanumSquareRound Bold" | "나눔스퀘어라운드 Bold"
            if mapped.is_none() =>
        {
            "HCR Batang"
        }
        _ => return None,
    };
    let selected = find_metric_decision(face, style.bold, false)?;
    let width = match mapped {
        Some(glyph) => hangul_jamo::compatibility_syllable_width(selected.metric, glyph)?,
        None => hangul_jamo::width(selected.metric, lead)?,
    };
    Some((
        selected,
        mapped.unwrap_or(lead),
        f64::from(width) / f64::from(selected.metric.em_size),
    ))
}

/// 원본 주 프로그램의 cmap과 문서가 지정한 바로 다음 face의 hmtx로
/// 옛한글 한 음절의 공급자를 결정한다. 미등록 프로그램은 결측으로 간주하지 않는다.
pub(crate) fn declared_old_hangul_fallback(
    style: &super::TextStyle,
    glyph: char,
) -> Option<(MetricLookupDecision<'_>, f64)> {
    let cluster = super::pua_oldhangul::map_pua_old_hangul(glyph)?;
    let primary = style.native_otf_metrics.as_ref()?;
    if style.source_font_is_hft
        || primary.primary_has_glyph(glyph) != Some(false)
        || cluster
            .iter()
            .any(|&ch| primary.primary_has_glyph(ch) != Some(false))
    {
        return None;
    }
    let supplier = style
        .font_family
        .split(',')
        .nth(1)?
        .trim()
        .trim_matches(['\'', '"']);
    let selected = find_metric_decision(supplier, style.bold, style.italic)?;
    let width = hangul_jamo::compatibility_syllable_width(selected.metric, glyph)?;
    Some((
        selected,
        f64::from(width) / f64::from(selected.metric.em_size),
    ))
}

#[path = "font_metric_symbol_slot_chars.rs"]
mod symbol_slot_chars;

#[path = "font_metric_seoul_hangang_08.rs"]
mod seoul_hangang_08;

#[path = "font_metric_seoul_namsan_08.rs"]
mod seoul_namsan_08;

#[path = "font_metric_yoon_gothic_320.rs"]
mod yoon_gothic_320;

#[path = "font_metric_nimbus_roman.rs"]
mod nimbus_roman;

pub(crate) use legacy_faces::{
    centered_bar_advance_em as original_hft_centered_bar_advance_em,
    is_metric_face as is_legacy_hft_metric_face, metric_face_name as legacy_hft_metric_face,
};

/// 인쇄본에서 「글꼴에 어울리는 빈칸」의 폭을 확인한 HFT 프로그램의 공백(em)이다.
pub(crate) fn legacy_hft_space_advance_em(metric_face: &str) -> Option<f64> {
    legacy_faces::sinmyeong::space_advance_em(metric_face)
}

/// 독립 Print와 원본 HFT에서 확인한 전진 표인지 구분한다.
/// 표시용 글꼴 프로그램의 hmtx는 이 표의 원본 정밀도를 대신하지 않는다.
pub(crate) fn is_verified_original_hft_advance(metric: &FontMetric, character: char) -> bool {
    (metric.name == super::legacy_font_advances::HANYANG_HFT_METRIC_FACE
        && matches!(character, '×' | '⋅'))
        // 신명 HFT의 가운뎃점은 한컴 2020 Print의 Type3 폭을 보존한다.
        // #11175의 세 탐침과 #2809의 2~4쪽 모두 384/1000이다.
        // 표시용 변환 OTF의 200/1000을 쓰면 반복한 점의 폭이 반 가까이 줄어든다.
        || (character == '·'
            && legacy_faces::sinmyeong::METRICS
                .iter()
                .any(|source| std::ptr::eq(source, metric)))
        || hci_poppy::METRICS
            .iter()
            .any(|source| std::ptr::eq(source, metric))
}

#[derive(Debug)]
pub struct HangulMetric {
    pub cho_groups: u8,
    pub jung_groups: u8,
    pub jong_groups: u8,
    pub cho_map: &'static [u8],
    pub jung_map: &'static [u8],
    pub jong_map: &'static [u8],
    pub widths: &'static [u16],
}

#[derive(Debug)]
pub struct FontMetric {
    pub name: &'static str,
    pub bold: bool,
    pub italic: bool,
    pub em_size: u16,
    pub latin_ranges: &'static [LatinRange],
    pub hangul: Option<&'static HangulMetric>,
}

/// Source SFNT hhea descent for the Windows Korean UI families. Like the
/// generated advance tables this is program metadata, independent of an
/// installed rendering substitute. Gulim.ttc faces 0..=3 have upem=1024 and
/// descender=-145; provenance is recorded with the TAC baseline qualification.
/// Other programs retain the caller's existing compatibility fallback.
pub(crate) fn source_descent_em(name: &str, bold: bool, italic: bool) -> Option<f64> {
    let metric = find_metric(name, bold, italic)?.metric;
    match metric.name {
        "Gulim" | "GulimChe" | "Dotum" | "DotumChe" => Some(145.0 / 1024.0),
        _ => None,
    }
}

#[derive(Debug)]
pub struct LatinRange {
    pub start: u32,
    pub end: u32,
    pub widths: &'static [u16],
}

impl FontMetric {
    pub fn get_width(&self, ch: char) -> Option<u16> {
        let code = ch as u32;
        if let Some(width) = hangul_jamo::width(self, ch) {
            return Some(width);
        }
        if let Some(width) = equation_program_advance(self, ch) {
            return Some(width);
        }
        // 한글 음절 (U+AC00~U+D7A3)
        if code >= 0xAC00 && code <= 0xD7A3 {
            if let Some(h) = self.hangul {
                let idx = code - 0xAC00;
                let cho = (idx / (21 * 28)) as usize;
                let jung = ((idx % (21 * 28)) / 28) as usize;
                let jong = (idx % 28) as usize;
                let gi = h.cho_map[cho] as usize * h.jung_groups as usize * h.jong_groups as usize
                    + h.jung_map[jung] as usize * h.jong_groups as usize
                    + h.jong_map[jong] as usize;
                return h.widths.get(gi).copied();
            }
            return None;
        }
        // Latin 및 기타 범위
        for range in self.latin_ranges {
            if code < range.start || code > range.end {
                continue;
            }
            let idx = (code - range.start) as usize;
            let Some(&w) = range.widths.get(idx) else {
                continue;
            };
            return if w > 0 {
                Some(w)
            } else {
                supplementary_pictographs::width(self, ch)
                    .or_else(|| contextual_scripts::width(self, ch))
            };
        }
        // 기존 범위는 그대로 우선하며, 확인된 프로그램의 누락 구간만 보충한다.
        verified_technical_symbol_width(self, ch)
            .or_else(|| ygodic_print_advance(self, ch))
            .or_else(|| verified_ring_operator(self, ch).filter(|&width| width != 0))
            .or_else(|| math_symbols::width(self, ch))
            .or_else(|| math_alphabet::width(self, ch))
            .or_else(|| math_symbol_blocks::width(self, ch))
            .or_else(|| hcr_symbol_advance(self, ch))
            .or_else(|| supplementary_pictographs::width(self, ch))
            .or_else(|| contextual_scripts::width(self, ch))
            .or_else(|| {
                symbol_slot_chars::width(self, ch)
                    .filter(|_| !super::symbol_slot_supply::glyph_not_used(self.name, ch))
            })
    }
}

include!("font_metrics_technical_symbols.rs");

/// 본문 글꼴로 지정한 HYHWPEQ.TTF 1.13(a3a3cd99…7807, 1024em)의 ASCII 글자와 가운뎃점 hmtx.
/// 빈칸은 한컴 Print가 글자 슬롯의 반각으로 전진하므로 싣지 않는다.
fn equation_program_advance(metric: &FontMetric, ch: char) -> Option<u16> {
    #[rustfmt::skip]
    const ASCII: [u16; 94] = [
        426, 426, 853, 640, 938, 853, 256, 512, 512, 512, 853, 298, 853, 298, 341, 597,
        597, 597, 597, 597, 597, 597, 597, 597, 597, 341, 341, 853, 853, 853, 512, 1024,
        768, 682, 682, 725, 682, 640, 725, 768, 384, 469, 768, 640, 938, 768, 725, 640,
        725, 682, 640, 768, 768, 725, 981, 682, 682, 640, 512, 341, 512, 1024, 512, 597,
        512, 554, 512, 554, 554, 384, 554, 554, 298, 298, 554, 298, 853, 554, 554, 554,
        554, 426, 512, 384, 554, 554, 810, 597, 597, 469, 597, 597, 597, 810,
    ];
    if (metric.name, metric.em_size, metric.bold, metric.italic) != ("HyhwpEQ", 1024, false, false)
    {
        return None;
    }
    match ch {
        '!'..='~' => Some(ASCII[ch as usize - 0x21]),
        '·' => Some(341),
        _ => None,
    }
}

/// HYHWPEQ.TTF의 cmap에 없어 한컴 Print가 한컴바탕으로 그린 글자(문서 #653 111쪽).
fn equation_program_missing_glyph(ch: char) -> bool {
    matches!(ch, '가'..='힣' | '‘' | '’' | '“' | '”')
}

/// 인쇄본의 ToUnicode와 CIDFont /W에 함께 있는 한컴 윤고딕 글리프.
/// 다른 한자와 기호에 한글 음절의 폭을 확장하지 않는다.
fn ygodic_print_advance(metric: &FontMetric, ch: char) -> Option<u16> {
    match (metric.name, metric.em_size, metric.bold, metric.italic, ch) {
        ("Haan YGodic 230" | "한컴 윤고딕 230", 1000, false, false, '○' | '↓')
        | ("Haan YGodic 240" | "한컴 윤고딕 240", 1000, false, false, '◈') => Some(900),
        ("Haan YGodic 230" | "한컴 윤고딕 230", 1000, false, false, '大')
        | ("Haan YGodic 240" | "한컴 윤고딕 240", 1000, false, false, '全') => Some(920),
        _ => None,
    }
}

/// 원형 연산자를 공급한 실제 프로그램의 cmap과 hmtx.
/// 굴림(Gulim.ttf 6ff0f495, gulim.ttc 4b9ac63e 제0 face)에는 글리프가 없다.
/// 교육자료의 한컴 2020 Print는 HDOTUM, 2024 Print는 HANBatang을 공급했다.
/// 대체 글꼴마다 자연 전진이 달라 기존 대체 체인에서 선택한 프로그램의 값을 쓴다.
fn verified_ring_operator(metric: &FontMetric, ch: char) -> Option<u16> {
    match (metric.name, metric.em_size, metric.bold, metric.italic, ch) {
        ("Gulim", 1024, false, false, '\u{2218}') => Some(0),
        ("Haansoft Dotum", 1024, false, false, '\u{2218}') => Some(512), // HDOTUM.ttf 63738010
        // 같은 HDOTUM의 한점 리더. 문서 #875 33쪽 제목에서 휴먼모음T의 결측을 채운다.
        ("Haansoft Dotum", 1024, false, false, '\u{2024}') => Some(178),
        // 한글 2024 Print의 음각 고딕 원문자. HANBatang.ttf 0dbeb7b1과
        // HANBatangB.ttf 91da0dde의 cmap과 hmtx가 모두 970/1000이다.
        ("HCR Batang", 1000, _, false, '\u{278A}'..='\u{2793}') => Some(970),
        ("HCR Batang", 1000, false, false, '\u{2218}' | '\u{26AA}') => Some(970), // HANBatang.ttf c5d54476
        _ => None,
    }
}

/// 함초롬바탕·돋움 일반/굵은체의 cmap과 hmtx에서 공통으로 확인한
/// 화살표·원문자·괘선·도형·단위 기호. 서로 폭이 다른 ㊞ 등은 포함하지 않는다.
fn hcr_symbol_advance(metric: &FontMetric, ch: char) -> Option<u16> {
    if metric.em_size != 1000
        || metric.italic
        || !matches!(
            metric.name,
            "HCR Batang" | "HCR Dotum" | "함초롬바탕" | "함초롬돋움"
        )
    {
        return None;
    }
    match ch as u32 {
        0x2160..=0x2184
        | 0x2190..=0x21FF
        | 0x2460..=0x261B
        | 0x261F..=0x269C
        | 0x2701..=0x2704
        | 0x2706..=0x2709
        | 0x270C..=0x2727
        | 0x2729..=0x274B
        | 0x274D
        | 0x274F..=0x2752
        | 0x2756
        | 0x2758..=0x275E
        | 0x2761..=0x2794
        | 0x2798..=0x27AF
        | 0x27B1..=0x27BE
        | 0x3200..=0x321E
        | 0x3220..=0x3243
        | 0x3250..=0x3298
        | 0x32B1..=0x32FE
        | 0x3300..=0x3306
        | 0x3308..=0x33FF => Some(970),
        _ => None,
    }
}

/// 실제 프로그램에서 확인한 cmap. DB의 미수집 범위를 glyph 결측으로 취급하지 않는다.
pub(crate) fn verified_metric_has_glyph(metric: &FontMetric, ch: char) -> Option<bool> {
    if nimbus_roman_metric_source(metric).is_some() {
        // These ranges cover the actual program's complete Unicode cmap.
        return Some(metric.get_width(ch).is_some());
    }
    verified_program_has_glyph(metric, ch)
        .or_else(|| equation_program_advance(metric, ch).map(|_| true))
        .or_else(|| {
            (metric.name == "HyhwpEQ" && equation_program_missing_glyph(ch)).then_some(false)
        })
        .or_else(|| ygodic_print_advance(metric, ch).map(|_| true))
        .or_else(|| verified_ring_operator(metric, ch).map(|width| width != 0))
        .or_else(|| math_symbols::has_glyph(metric, ch))
        .or_else(|| math_alphabet::entry(metric, ch).map(|(present, _)| present))
        .or_else(|| cjk_punctuation::primary_has_glyph(metric.name, metric.bold, metric.italic, ch))
        .or_else(|| math_symbol_blocks::entry(metric, ch).map(|(present, _)| present))
        .or_else(|| hcr_symbol_advance(metric, ch).map(|_| true))
        .or_else(|| supplementary_pictographs::entry(metric, ch).map(|(present, _)| present))
        .or_else(|| contextual_scripts::entry(metric, ch).map(|(present, _)| present))
        .or_else(|| verified_symbol_slot_glyph(metric, ch))
}

/// DB 항목이 없어도 확인한 원 face의 cmap은 독립적으로 조회한다.
pub(crate) fn verified_named_program_has_glyph(
    family: &str,
    bold: bool,
    italic: bool,
    ch: char,
) -> Option<bool> {
    math_alphabet::primary_has_glyph(family, bold, italic, ch)
        .or_else(|| cjk_punctuation::primary_has_glyph(family, bold, italic, ch))
        .or_else(|| supplementary_pictographs::primary_has_glyph(family, bold, italic, ch))
        .or_else(|| contextual_scripts::primary_has_glyph(family, bold, italic, ch))
        .or_else(|| (is_moeum_t(family) && !bold && !italic && ch == '\u{2024}').then_some(false))
}

/// HMFMMUEX.TTC(be52401e…f7b7) 제0 face 휴먼모음T. cmap에 U+2024가 없고, 문서 #875
/// 33쪽 제목의 한컴 2020 Print는 이 글자만 Haansoft Dotum(178/1024em)으로 그린다.
fn is_moeum_t(face: &str) -> bool {
    // 측정은 선언한 글꼴 체인 전체를 넘긴다. 공급 근거는 첫 face에만 있다.
    let primary = super::style_resolver::primary_font_name(face);
    matches!(primary, "휴먼모음T" | "MoeumT R" | "MoeumTR-HM")
}

/// 확인한 원 프로그램의 결측 글리프 공급 체인. 기본 face의 폭 계약은 바꾸지 않는다.
pub(crate) fn verified_program_glyph_fallback_families(face: &str) -> &'static [&'static str] {
    // HMKMM.TTF의 cmap에는 U+2024가 없고 HBATANG.TTF에는 있다.
    // 독립 개인정보 Print의 같은 제목도 휴먼명조 사이에서 이 기호만
    // Haansoft Batang으로 출력한다. 이름 별칭은 기존 메트릭 선택기가 해소한다.
    if is_moeum_t(face) {
        return &["Haansoft Dotum"];
    }
    // HMFMMUEX.TTC 의 ExpoM-HM 도 U+2024 가 없다. 인쇄 환경은 프로그램 이름으로 부른다.
    if matches!(face, "휴먼엑스포" | "Expo M") {
        return &["Haansoft Batang"];
    }
    match find_metric(face, false, false).map(|found| found.metric.name) {
        Some(
            "HumanMyeongJo"
            | "DotumChe"
            | "HYSinMyeongJo-Medium"
            | "HYHeadLine-Medium"
            | "MBatang"
            | "BatangChe"
            | "HyhwpEQ",
        ) => &["Haansoft Batang"],
        // Gulim U+2024의 측정도 아래 verified_missing_glyph_supplier가
        // HDOTUM에 맡긴다. 같은 공급자를 실제 paint 후보에도 전달한다.
        // [#8619] Dotum 도 같은 gulim.ttc 의 U+2024 결측이며 독립 Print 는 HDOTUM 으로 그린다.
        // 문서 #268 7쪽의 새굴림도 이 글자만 HDOTUM 으로 그린다.
        Some("Gulim" | "New Gulim" | "Dotum") => &["Haansoft Dotum"],
        Some("Malgun Gothic") => &["HCR Dotum"],
        _ => &[],
    }
}

/// 수집한 프로그램의 cmap 에 기호 슬롯 글자가 있는지. 수집하지 않은 글꼴·글자는 `None` 이다.
pub(crate) fn symbol_slot_table_glyph(metric: &FontMetric, ch: char) -> Option<bool> {
    symbol_slot_chars::entry(metric, ch).map(|(present, _)| present)
}

/// 확인한 프로그램에 기호 슬롯 글자의 글리프가 있는지. 글리프가 있어도 한컴 Print 가 다른
/// 프로그램으로 그리는 글자는 공급 근거로 쓰지 않도록 `None` 이다.
pub(crate) fn verified_symbol_slot_glyph(metric: &FontMetric, ch: char) -> Option<bool> {
    let present = symbol_slot_table_glyph(metric, ch)?;
    (!present || !super::symbol_slot_supply::glyph_not_used(metric.name, ch)).then_some(present)
}

/// 한컴 2020·2024 Print 로 전진을 잰 기호 슬롯 글자인지.
pub(crate) fn is_measured_symbol_slot_char(ch: char) -> bool {
    symbol_slot_chars::contains(ch)
}

/// 원 프로그램의 결측과 독립 Print의 공급 face를 함께 확인한 기호만 해소한다.
/// 폭 표의 누락만으로 공급자를 추측하지 않으며, HFT 호환 폭과의 경계는 호출자가 지킨다.
pub(crate) fn verified_missing_glyph_supplier(
    metric: &FontMetric,
    ch: char,
    allow_ttf_source_fallback: bool,
    explicit_glyph_primary: Option<&str>,
    hangul2024: bool,
) -> Option<&'static str> {
    match (metric.name, metric.em_size, metric.bold, metric.italic, ch) {
        // Age-Tech 21쪽의 한컴 2024 Print. 원 프로그램의 결측 기호만 함초롬바탕에서
        // en dash 625/1000em, 한점 리더 289/1000em으로 공급한다.
        ("HYHeadLine-Medium", 1024, false, false, '\u{2013}')
        | ("Haan YGodic 240" | "한컴 윤고딕 240", 1000, false, false, '\u{2024}')
            if hangul2024 =>
        {
            Some("HCR Batang")
        }
        // 독립 한컴 2024 Print online-search-rfp의 5·6쪽은 MBatang에 없는
        // 영문·숫자·구두점을 한컴바탕으로 그린다. 원본 한글의 공급은 유지한다.
        ("MBatang", 1000, false, false, ch) if mbatang_print_missing_glyph(ch) => {
            Some("Haansoft Batang")
        }
        ("HyhwpEQ", 1024, false, false, ch) if equation_program_missing_glyph(ch) => {
            Some("Haansoft Batang")
        }
        // batang.TTC(84b0ba79…1d89)의 BatangChe face에는 두 점이 없다.
        // 농업직업교육 보고서 248쪽의 U+2024와 labor-survey-2022h1 15쪽의
        // U+2027은 독립 한컴 Print에서 모두 한컴바탕의 자연 전진을 사용한다.
        ("BatangChe", 1024, false, false, '\u{2024}' | '\u{2027}') => Some("Haansoft Batang"),
        // 같은 BatangChe face(51d9a8d4…c9d8)에는 U+2223도 없다. 기상 복사 관측 지침(docs#31)
        // 10쪽의 한컴 2020 Print는 바탕체 사이의 `∣`만 Haansoft Batang CID 글꼴로 그리고
        // 11pt에서 11.03pt(1024/1024em) 전진한다.
        ("BatangChe", 1024, false, false, '\u{2223}') => Some("Haansoft Batang"),
        // 나눔고딕 Regular에는 U+2027이 없다. 심결제도 연구보고서 107쪽
        // 한/글 2024 Print의 세 점은 HBATANG의 178/1024em으로 전진한다.
        ("NanumGothic", 1000, false, false, '\u{2027}') => Some("Haansoft Batang"),
        // 나눔고딕 Regular·Bold 에는 U+2024 도 없다. 문서 #812 36쪽 한컴 2020 Print 의 `민간․국책`은
        // 두 굵기 모두 이 글자만 HBATANG 글리프로 찍고 178/1024em 전진한다.
        ("NanumGothic", 1000, _, false, '\u{2024}') => Some("Haansoft Batang"),
        // 광주 재개발 서식 4·7쪽의 한컴 2020 Print: 나눔명조 Regular에 없는
        // U+2024만 HBATANG의 178/1024em으로 전진한다. 원본 cmap과 다음 글자 원점을 확인했다.
        ("NanumMyeongjo", 1024, false, false, '\u{2024}') => Some("Haansoft Batang"),
        // H2GPRM.TTF(HY그래픽)에도 U+2024가 없다. 한자교육 실태조사 보고서 59쪽의
        // 한컴 2020 Print는 `혼․병용`의 이 글자만 HBATANG으로 178/1024em 전진시킨다.
        ("HYGraphic-Medium", 1024, false, false, '\u{2024}') => Some("Haansoft Batang"),
        // 휴먼명조 HMKMM_MAC.TTF의 cmap에는 긴 줄표가 없다. tac-img-02의 한컴 2024
        // Print 24쪽과 29쪽에서는 HBATANG이 이 글리프를 881/1024em으로 공급한다.
        ("HumanMyeongJo", 1024, false, false, '\u{2014}') => Some("Haansoft Batang"),
        // 같은 cmap에는 U+2022도 없다. 문서 #636 144쪽의 한컴 2020 Print는 휴먼명조
        // 글머리 `•`만 HBATANG 글리프로 그리고 474/1024em 전진한 뒤 본문을 잇는다.
        ("HumanMyeongJo", 1024, false, false, '\u{2022}') => Some("Haansoft Batang"),
        // 휴먼명조 TrueType에 없는 한점 리더는 치유농업 26쪽의 한컴 2020 Print에서
        // 한컴바탕으로 178/1024em 전진한다. 표시 글꼴이 대체돼도 확인된 원본의
        // 공급 계약을 유지한다. 원본 face의 명시 글리프 공급 체인은 우선하고,
        // 표시 대체 face에 붙은 체인은 원본 전진폭을 바꾸지 않는다.
        ("HumanMyeongJo", 1024, false, false, '\u{2024}')
            if allow_ttf_source_fallback
                && explicit_glyph_primary.is_none_or(|name| {
                    find_metric(name, false, false)
                        .is_none_or(|display| display.metric.name != metric.name)
                }) =>
        {
            Some("Haansoft Batang")
        }
        // 성북구 재활용 계획 155·156쪽의 독립 한컴 2020 Print 는 휴먼명조에 없는 `ʹ` 를 한컴바탕으로
        // 그린다.
        ("HumanMyeongJo", 1024, false, false, '\u{02B9}') => Some("Haansoft Batang"),
        // arial.ttf b2374214…abfd의 cmap에는 두 점이 없다. 명시적 Arial
        // 대조군의 독립 한컴2020 Print는 두 문자 모두 HBATANG으로 출력한다.
        // Arial의 다른 문자나 다른 weight/style의 공급자는 변경하지 않는다.
        ("Arial", 2048, false, false, '\u{2024}' | '\u{2027}') => Some("Haansoft Batang"),
        // times.ttf(7.13)의 cmap에는 U+223C가 없다. docs#565 51쪽의 한컴 2020 Print는
        // 기호 슬롯이 Times New Roman인 `15∼24`의 이 글자만 HBATANG으로 1024/1024em
        // 전진시킨다. 같은 문서의 굵은·기울인 대조가 없어 보통 글꼴에만 적용한다.
        ("Times New Roman", 2048, false, false, '\u{223C}') => Some("Haansoft Batang"),
        // gulim.TTC의 DotumChe cmap에는 U+2024가 없다(SHA ed750275…776c).
        // 근린생활시설 표의 독립 Print는 HBATANG의 0.173em 글리프로 출력하며,
        // HBATANG.TTF의 hmtx 178/1024도 같은 자연 전진을 확인한다.
        // AIFT의 독립 한컴 Print 22쪽도 돋움체에 없는 U+22C5를 한컴바탕
        // glyph 6으로 출력한다. Print hmtx와 HBATANG.TTF 모두 1024/1024em이다.
        ("DotumChe", 1024, false, false, '\u{2024}' | '\u{22C5}') => Some("Haansoft Batang"),
        // 같은 gulim.TTC의 GulimChe도 이 글리프가 없다. 위임전결규정의
        // 독립2020 Print44·86쪽은 HBATANG178/1024em과 같은 윤곽으로 공급한다.
        // 폭 표에 없는 문자를 고정폭1em으로 추정하지 않는다. 다른 기호는 유지한다.
        ("GulimChe", 1024, false, false, '\u{2024}') => Some("Haansoft Batang"),
        // [#8419] batang.ttc(SHA 51d9a8d4…c9d8)의 Batang cmap에도 U+2024가 없다.
        // 10645 운영지침의 독립 한컴2022 Print는 바탕 사이의 `․`만 Haansoft Batang
        // CID 글꼴로 출력한다. U+2027도 화학 원본의 독립2020 Print에서 같은
        // 공급자와 178/1024em 전진을 확인했다. 다른 weight/style은 추정하지 않는다.
        ("Batang", 1024, false, false, '\u{2024}' | '\u{2027}') => Some("Haansoft Batang"),
        // 같은 batang.ttc 의 Gungsuh face 에도 U+2024 가 없다. 취임사(docs#219) 5~7쪽의
        // 독립 한컴 Print 는 궁서 사이의 `․`만 Haansoft Batang CID 글꼴로 그린다.
        ("Gungsuh", 1024, false, false, '\u{2024}') => Some("Haansoft Batang"),
        // 같은 Batang 프로그램에는 U+220E(증명 끝 네모)도 없다. HACCP 시설 컨설팅 보고서
        // 14쪽 한컴 2020 Print 는 바탕 사이의 `∎`만 Haansoft Batang CID 글꼴로 그리고
        // 11pt 에서 11.03pt(1024/1024em) 전진한다(뒤 공백 0.5em, 다음 낱말 원점 일치).
        ("Batang", 1024, false, false, '\u{220E}') => Some("Haansoft Batang"),
        // 글머리 U+2981 도 같은 Batang 프로그램에 없다. 문서 #635 3쪽 한컴 2020 Print 는
        // 바탕 기호 슬롯의 `⦁`만 Haansoft Batang 으로 그리고 13pt 에서 17.4px(1em) 전진한다.
        ("Batang", 1024, false, false, '\u{2981}') => Some("Haansoft Batang"),
        // H2GTRE.TTF(ca822120…5c234)에는 U+2027이 없다. 화학 원본의
        // 독립 한컴2020 Print는 견고딕 제목 사이의 이 문자만 HBATANG
        // glyph7(178/1024em)로 출력한다. HFT·다른 스타일은 별개다.
        ("HYGothic-Extra", 1024, false, false, '\u{2027}') => Some("Haansoft Batang"),
        // 법원 서식 Print의 Haansoft Dotum CID 3과 HDOTUM hmtx의 대응.
        ("Gulim", 1024, false, false, '\u{2024}' | '\u{2027}') => Some("Haansoft Dotum"),
        // 문서 #268 7쪽의 한컴 2020 Print: 새굴림 사이의 `․`만 Haansoft Dotum 으로 그리고
        // 13pt 의 97% 인쇄에서 2.72px(178/1024em) 전진한다.
        ("New Gulim", 1024, false, false, '\u{2024}') => Some("Haansoft Dotum"),
        // [#8619] gulim.ttc(SHA 05a38ff2…ee12)의 Dotum cmap에도 U+2024가 없다.
        // 평가결과서(docs#648)의 독립 한컴2022 Print는 돋움 사이의 `․`만 Haansoft
        // Dotum CID 글꼴의 0.173em으로 출력한다. U+2027과 다른 weight/style은 바꾸지 않는다.
        ("Dotum", 1024, false, false, '\u{2024}') => Some("Haansoft Dotum"),
        // 맑은 고딕 Regular에서 빠진 한점 리더는 국민임대 안내문 8쪽의
        // 한컴 Print에서 함초롬돋움의 288/1000em으로 전진한다. 이 공급은
        // 맑은 고딕에만 적용한다. KoPub돋움체 Light의 한컴 Print는 한컴바탕을 쓴다.
        ("Malgun Gothic", 2048, _, false, '\u{2024}') => Some("HCR Dotum"),
        // 맑은 고딕 Regular에는 U+21B3가 없다. 76076의 독립 한컴 2020·2024
        // Print는 모두 함초롬돋움의 화살표를 사용하고 970/1000em으로 전진한다.
        ("Malgun Gothic", 2048, false, false, '\u{21B3}') => Some("HCR Dotum"),
        // 자영업 생태계 보고서 69쪽 한컴 2020 Print에서 중점 15개가
        // 함초롬돋움으로 그려진다. 맑은 고딕 Regular의 cmap 결측도 확인했다.
        ("Malgun Gothic", 2048, false, false, '\u{30FB}') => Some("HCR Dotum"),
        // multi-table-001 2쪽의 예산 항목 7개: 맑은 고딕 원본에는
        // U+22C5가 없고 한컴 2020 Print는 함초롬돋움(970/1000em)을 사용한다.
        ("Malgun Gothic", 2048, false, false, '\u{22C5}') => Some("HCR Dotum"),
        // 치유농업 계획 33쪽과 보통·굵은 대조 인쇄에서 맑은 고딕의
        // U+2218은 함초롬돋움으로 출력된다. 일반 원·불릿의 폭은 유지한다.
        ("Malgun Gothic", 2048, _, false, '\u{2218}') => Some("HCR Dotum"),
        // 기호 슬롯을 HY신명조 TTF로 지정한 독립2020 Print의 두 점은
        // HBATANG이다. HFT 한양신명조의 전진은 해당 overlay가 보존한다.
        // 글머리 U+2981도 같은 프로그램의 결측이며 HBATANG이 공급한다(36300012 4쪽).
        ("HYSinMyeongJo-Medium", 1024, false, false, '\u{2024}' | '\u{2027}' | '\u{2981}') => {
            Some("Haansoft Batang")
        }
        // H2HDRM의 확인된 U+2024 결측과 독립 한컴2020 Print의 실제 공급자다.
        // 음영/양각의 세 replay 모두 HBATANG을 사용하며 자연 전진은 기존
        // 공급 프로그램의 hmtx를 소비한다. 다른 문자·weight는 추정하지 않는다.
        ("HYHeadLine-Medium", 1024, false, false, '\u{2024}') => Some("Haansoft Batang"),
        // 같은 프로그램과 HY울릉도의 글머리 U+2981 결측도 HBATANG 이 공급한다(문서 #783
        // 23·33쪽 독립 한컴 2020 Print, 1024/1024em).
        ("HYHeadLine-Medium" | "HYwulM" | "HYwulB", 1024, false, false, '\u{2981}') => {
            Some("Haansoft Batang")
        }
        // H2GTRM.TTF 의 cmap 에도 U+2024 가 없다. 39191(docs#378) 18쪽의 독립 한컴 Print 는
        // HY중고딕 본문 사이의 `․`만 Haansoft Batang 으로 그린다.
        ("HYGothic-Medium", 1024, false, false, '\u{2024}') => Some("Haansoft Batang"),
        // H2MJRE.TTF 의 cmap 에도 U+2024 가 없다. 알루미늄 가공산업 연구계획서(docs#761) 4쪽의
        // 독립 한컴 2020 Print 는 HY견명조 사이의 `․`만 Haansoft Batang 으로 그리고, 14pt 에서
        // 2.40pt·자간 −13% 30pt 에서 4.56pt(둘 다 178/1024em) 전진한다.
        ("HYMyeongJo-Extra", 1024, false, false, '\u{2024}') => Some("Haansoft Batang"),
        _ => None,
    }
}

/// find_metric의 반환값: 메트릭 + 폴백 정보
pub struct MetricMatch {
    pub metric: &'static FontMetric,
    /// Bold 요청했으나 Bold 메트릭이 없어 Regular로 폴백됨
    /// → Faux Bold 폭 보정이 필요한 경우 true
    pub bold_fallback: bool,
}

/// 내장 메트릭 색인이 선택한 기존 3단 폴백 사다리의 단계.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MetricMatchKind {
    Exact,
    BoldOnly,
    NameFirst,
}

impl MetricMatchKind {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::BoldOnly => "boldOnly",
            Self::NameFirst => "nameFirst",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct MetricSelection {
    metric: &'static FontMetric,
    bold_fallback: bool,
    match_kind: MetricMatchKind,
    entry_index: usize,
}

/// `find_metric`가 숨겨 온 별칭과 선택 단계. 기존 반환값의 관측용 확장이다.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MetricLookupDecision<'a> {
    pub(crate) requested_name: &'a str,
    lookup_name: &'a str,
    pub(crate) alias_resolved_name: &'a str,
    pub(crate) alias_rule_id: Option<&'static str>,
    pub(crate) metric: &'static FontMetric,
    pub(crate) bold_fallback: bool,
    pub(crate) match_kind: MetricMatchKind,
    pub(crate) entry_index: usize,
}

impl<'a> MetricLookupDecision<'a> {
    /// Only a generated projection has alias-rule provenance. Local family names
    /// can select the same font's metric table under its English name.
    pub(crate) fn projected_alias(&self) -> Option<(&'a str, &'a str, &'static str)> {
        let rule_id = self.alias_rule_id?;
        (self.lookup_name != self.alias_resolved_name).then_some((
            self.lookup_name,
            self.alias_resolved_name,
            rule_id,
        ))
    }
}

/// Canonical font rule projection에서 metric alias와 W2 ruleId를 함께 해소한다.
fn resolve_projected_metric_alias(name: &str) -> (&str, Option<&'static str>) {
    match find_font_rule_layout_metric(name) {
        Some(rule) => (rule.target_face_or_policy, Some(rule.rule_id)),
        None => (local_program_metric_name(name).unwrap_or(name), None),
    }
}

/// 독립 PDF에 포함된 글꼴 프로그램과 같은 글꼴의 지역화된 이름이다.
fn local_program_metric_name(name: &str) -> Option<&'static str> {
    match name {
        "양재난초체M" => Some("Yj NANCHO Medium"),
        "양재다운명조M" => Some("Yj DWMMOOGJO"),
        "문체부 바탕체" => Some("MBatang"),
        "나눔고딕 Light" => Some("NanumGothic Light"),
        _ => None,
    }
}

/// PostScript 이름의 굵기 접미사(`-Regular`/`-Medium`/`-Bold`)를 떼어 family 와 Bold 여부를 돌려준다.
fn strip_postscript_weight_suffix(name: &str) -> Option<(&str, bool)> {
    let (family, weight) = name.rsplit_once('-')?;
    match weight {
        "Regular" | "Medium" => Some((family, false)),
        "Bold" => Some((family, true)),
        _ => None,
    }
}

/// (bold, italic) → 색인 슬롯 번호. 조합이 4개뿐이라 이름당 배열로 선계산한다.
fn metric_slot_index(bold: bool, italic: bool) -> usize {
    ((bold as usize) << 1) | (italic as usize)
}

/// 이름별 선계산 색인 — 슬롯 값은 (metric, bold_fallback).
///
/// [#4149] 글자 측정마다 find_metric 이 호출되어 600 엔트리 선형 스캔
/// (문자열 비교 × 최대 3단 폴백)이 캐럿 rect 질의 지연의 주요 원인이었다.
/// 이름이 테이블에 있으면 3단(이름만 매칭)이 항상 성공하므로 슬롯에 Option 이
/// 필요 없고, 조회 실패 = 이름 부재 = 기존 None 과 동일하다.
///
/// 키를 (name, bold, italic) 튜플 대신 이름 단독으로 두는 이유: 튜플 키는
/// &'static str 수명 때문에 임의 사용자 폰트명(&str)으로 borrow 조회가 불가능하다.
static METRIC_INDEX: OnceLock<HashMap<&'static str, [MetricSelection; 4]>> = OnceLock::new();

fn metric_index() -> &'static HashMap<&'static str, [MetricSelection; 4]> {
    METRIC_INDEX.get_or_init(|| {
        // 선형 스캔의 "테이블 첫 매칭 우선" 계약 재현: 테이블 순서대로 순회하며
        // (name, bold, italic) 조합별 첫 엔트리와 이름 첫 등장 엔트리만 기록한다.
        struct FirstSeen {
            exact: [Option<(&'static FontMetric, usize)>; 4],
            first: (&'static FontMetric, usize),
        }
        let mut seen: HashMap<&'static str, FirstSeen> = HashMap::new();
        for (entry_index, m) in FONT_METRICS.iter().enumerate() {
            let entry = seen.entry(m.name).or_insert(FirstSeen {
                exact: [None; 4],
                first: (m, entry_index),
            });
            let idx = metric_slot_index(m.bold, m.italic);
            if entry.exact[idx].is_none() {
                entry.exact[idx] = Some((m, entry_index));
            }
        }
        // 슬롯 선주입 순서 = legacy 폴백 사다리와 동일:
        // 1단 정확 매칭 → 2단 bold 매칭(italic 무시) → 3단 이름만 첫 엔트리.
        seen.into_iter()
            .map(|(name, fs)| {
                let mut slots = [MetricSelection {
                    metric: fs.first.0,
                    bold_fallback: false,
                    match_kind: MetricMatchKind::NameFirst,
                    entry_index: fs.first.1,
                }; 4];
                for bold in [false, true] {
                    for italic in [false, true] {
                        slots[metric_slot_index(bold, italic)] =
                            if let Some((metric, entry_index)) =
                                fs.exact[metric_slot_index(bold, italic)]
                            {
                                MetricSelection {
                                    metric,
                                    bold_fallback: false,
                                    match_kind: MetricMatchKind::Exact,
                                    entry_index,
                                }
                            } else if let Some((metric, entry_index)) =
                                fs.exact[metric_slot_index(bold, false)]
                            {
                                MetricSelection {
                                    metric,
                                    bold_fallback: false,
                                    match_kind: MetricMatchKind::BoldOnly,
                                    entry_index,
                                }
                            } else {
                                // bold 요청이었으면 Faux Bold 보정 표시 (legacy 3단과 동일)
                                MetricSelection {
                                    metric: fs.first.0,
                                    bold_fallback: bold,
                                    match_kind: MetricMatchKind::NameFirst,
                                    entry_index: fs.first.1,
                                }
                            };
                    }
                }
                (name, slots)
            })
            .collect()
    })
}

/// Only real table names participate. An ambiguous spelling or an exact alias keeps its own rules.
fn unique_metric_family_spelling(name: &str) -> Option<&'static str> {
    static FAMILIES: OnceLock<HashMap<String, Option<&'static str>>> = OnceLock::new();
    let families = FAMILIES.get_or_init(|| {
        let mut families = HashMap::new();
        for &family in metric_index().keys() {
            families
                .entry(family.to_ascii_lowercase())
                .and_modify(|choice| *choice = None)
                .or_insert_with(|| {
                    static_metric_alias(family)
                        .is_none_or(|target| target == family)
                        .then_some(family)
                });
        }
        families
    });
    families.get(&name.to_ascii_lowercase()).copied().flatten()
}

pub fn find_metric(name: &str, bold: bool, italic: bool) -> Option<MetricMatch> {
    let decision = find_metric_decision(name, bold, italic)?;
    Some(MetricMatch {
        metric: decision.metric,
        bold_fallback: decision.bold_fallback,
    })
}

/// 이름 하나의 별칭·색인 해석. `bold`/`italic` 과 무관하다.
#[derive(Clone, Copy)]
struct MetricNameResolution {
    /// 별칭이 요청 이름과 다르면 그 정적 이름.
    alias: Option<&'static str>,
    alias_rule_id: Option<&'static str>,
    slots: Option<&'static [MetricSelection; 4]>,
    unique_spelling: Option<&'static str>,
}

/// 글자마다 불리므로 최근 이름 몇 개의 해석을 보관한다. 결과는 이름만으로 정해진다.
fn resolve_metric_name(name: &str) -> MetricNameResolution {
    const RECENT: usize = 8;
    thread_local! {
        static RECENT_NAMES: std::cell::RefCell<Vec<(Box<str>, MetricNameResolution)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    RECENT_NAMES.with(|recent| {
        let mut recent = recent.borrow_mut();
        if let Some((_, resolution)) = recent.iter().find(|(cached, _)| **cached == *name) {
            return *resolution;
        }
        let (alias_resolved_name, alias_rule_id) = resolve_projected_metric_alias(name);
        let alias = static_metric_alias(name);
        let slots = metric_index().get(alias_resolved_name);
        let resolution = MetricNameResolution {
            alias,
            alias_rule_id,
            slots,
            unique_spelling: if slots.is_none() && alias.is_none() {
                unique_metric_family_spelling(name)
            } else {
                None
            },
        };
        if recent.len() >= RECENT {
            recent.remove(0);
        }
        recent.push((name.into(), resolution));
        resolution
    })
}

/// `resolve_projected_metric_alias` 가 요청 이름 대신 돌려주는 정적 별칭.
fn static_metric_alias(name: &str) -> Option<&'static str> {
    match find_font_rule_layout_metric(name) {
        Some(rule) => Some(rule.target_face_or_policy),
        None => local_program_metric_name(name),
    }
}

pub(crate) fn find_metric_decision<'a>(
    name: &'a str,
    bold: bool,
    italic: bool,
) -> Option<MetricLookupDecision<'a>> {
    let mut resolution = resolve_metric_name(name);
    let mut lookup_name = name;
    let mut bold = bold;
    if resolution.slots.is_none() {
        let exact_base = strip_postscript_weight_suffix(name)
            .map(|(family, suffix_bold)| (family, suffix_bold, resolve_metric_name(family)))
            .filter(|(_, _, base)| base.slots.is_some());
        if let Some((family, suffix_bold, base)) = exact_base {
            lookup_name = family;
            resolution = base;
            bold |= suffix_bold;
        } else {
            lookup_name = resolution.unique_spelling?;
            resolution = resolve_metric_name(lookup_name);
        }
    }
    let alias_resolved_name = resolution.alias.unwrap_or(lookup_name);
    let alias_rule_id = resolution.alias_rule_id;
    let slots = resolution.slots?;
    let selected = slots[metric_slot_index(bold, italic)];
    Some(MetricLookupDecision {
        requested_name: name,
        lookup_name,
        alias_resolved_name,
        alias_rule_id,
        metric: selected.metric,
        bold_fallback: selected.bold_fallback,
        match_kind: selected.match_kind,
        entry_index: selected.entry_index,
    })
}

/// [#8079] 굵은 글자의 **조판 전진폭**을 줄 같은 family 의 보통(Regular) 표.
///
/// 한/글은 별도 Bold 면이 있는 TrueType 의 굵은 글자를 Bold 면으로 그리지만, 글자 원점은
/// 보통 면의 전진폭으로 잡는다. 한컴 PDF 는 임베드 Bold `/W` 를 그대로 둔 채 TJ 조정으로
/// 다음 글자를 당긴다 — 맑은 고딕 Bold 숫자 `/W` 579/1000 뒤 `29.000` = 보통 1128/2048(0.55em).
/// `pdf/` 한컴 정본 205개 전수(TJ 안 글자의 `/W − 조정`)에서 굵은 맑은 고딕은 보통 폭 쪽이
/// 26,893자, Bold 폭 쪽이 357자다. Arial Bold·Times New Roman Bold 도 Bold 폭 쪽은 0자다.
///
/// 같은 이름·같은 기울임의 보통 항목이 **정확히** 있을 때만 돌려준다. em 이 다르면 같은
/// 격자로 비교할 근거가 없어 None. 글리프 선택·결측 판정은 이 표가 아니라 Bold 항목이 맡는다.
pub(crate) fn regular_advance_metric(bold_metric: &FontMetric) -> Option<&'static FontMetric> {
    if !bold_metric.bold {
        return None;
    }
    let slots = metric_index().get(bold_metric.name)?;
    let regular = slots[metric_slot_index(false, bold_metric.italic)];
    (regular.match_kind == MetricMatchKind::Exact
        && !regular.metric.bold
        && regular.metric.italic == bold_metric.italic
        && regular.metric.em_size == bold_metric.em_size)
        .then_some(regular.metric)
}

/// 원본 프로그램에서 확인한 문자 폭은 표시 대체 글꼴의 완전한 표보다 우선한다.
/// 부분 표의 미측정 문자·확인하지 않은 정체는 기존 색인 선택을 그대로 쓴다.
pub(crate) fn find_metric_decision_for_character<'a>(
    name: &'a str,
    bold: bool,
    italic: bool,
    character: char,
) -> Option<MetricLookupDecision<'a>> {
    let mut decision = find_metric_decision(name, bold, italic)?;
    // 부분 HFT 표에 새로 확인한 일반 glyph를 굵게·기울임의 공급 근거로
    // 상속하지 않는다. 확인하지 않은 서식은 기존 표시 대체 조회가 폭을 소유한다.
    if legacy_faces::is_metric_face(decision.metric.name)
        && legacy_faces::rejects_regular_bar_style(decision.metric.name, bold, italic, character)
    {
        return None;
    }
    if character.is_whitespace() {
        return Some(decision);
    }
    let Some((source_slot, source)) = hci_poppy::METRICS.iter().enumerate().find(|(_, source)| {
        decision.alias_resolved_name == source.name
            && bold == source.bold
            // 기울임은 일반체를 기울여 그리며 전진은 일반체와 같다. 독립 한/글 2020 Print
            // (1490000-200800034 109쪽, 12pt 기울임): 낱말 시작 간격 `Development` 95.84px
            // = 일반체 표 96.00px, `private` 58.24px = 50.41px + 공백. 굵은 기울임은
            // 확인하지 않았으므로 옮기지 않는다.
            && (italic == source.italic || (italic && !bold))
            && source.get_width(character).is_some()
    }) else {
        return Some(decision);
    };
    static SOURCE_INDICES: OnceLock<Vec<Option<usize>>> = OnceLock::new();
    let indices = SOURCE_INDICES.get_or_init(|| {
        hci_poppy::METRICS
            .iter()
            .map(|source| {
                FONT_METRICS
                    .iter()
                    .position(|entry| std::ptr::eq(entry, source))
            })
            .collect()
    });
    if let Some(index) = indices[source_slot] {
        // 각 표가 가진 em을 함께 선택한다. em=1000의 폭을 em=2048 표에
        // 정수 반올림해 섞지 않으며 가운뎃점 등 기존 독립 측정도 보존한다.
        decision.metric = source;
        decision.entry_index = index;
        decision.match_kind = MetricMatchKind::Exact;
        decision.bold_fallback = false;
    }
    Some(decision)
}

/// [#4709] 이 스타일의 글자폭 배치에 실제로 쓰인 내장 메트릭 face 이름.
///
/// `measure_char_width_embedded`(text_measurement.rs)의 해석 순서를 따른다:
/// CSS 체인 첫 face → KoPub 전용 표 → 별칭 해석 → 메트릭 DB. DB 에 없는
/// face(폭이 휴리스틱 추정으로 결정되는 경우)는 None — 주석도 붙이지 않는다.
pub fn layout_metric_face_name(font_family: &str, bold: bool, italic: bool) -> Option<String> {
    let primary = font_family
        .split(',')
        .next()
        .unwrap_or(font_family)
        .trim()
        .trim_matches('\'');
    // KoPub 은 kopub_char_width 전용 표가 find_metric 보다 앞선다 — face 자체가 정체.
    // `measure_char_width_embedded` 의 `KoPubFamily::from_primary` 와 같은 이름 판정
    // (`KoPubWorld` 개정판도 구분하며 각 face의 전진폭은 해당 측정 표가 결정한다).
    let lower = primary.to_lowercase().replace(' ', "");
    if primary.contains("KoPub돋움체")
        || primary.contains("KoPubWorld돋움체")
        || lower.contains("kopubdotum")
        || lower.contains("kopubworlddotum")
        || primary.contains("KoPub바탕체")
        || primary.contains("KoPubWorld바탕체")
        || lower.contains("kopubbatang")
        || lower.contains("kopubworldbatang")
    {
        return Some(primary.to_string());
    }
    find_metric(primary, bold, italic).map(|m| m.metric.name.to_string())
}

/// 기존 선형 스캔 구현 — 색인 등가성 검증 전용으로 보존 (수정 금지).
#[cfg(test)]
fn legacy_find_metric(name: &str, bold: bool, italic: bool) -> Option<MetricMatch> {
    let (name, _) = resolve_projected_metric_alias(name);
    // 정확한 매칭 (name + bold + italic)
    if let Some(m) = FONT_METRICS
        .iter()
        .find(|m| m.name == name && m.bold == bold && m.italic == italic)
    {
        return Some(MetricMatch {
            metric: m,
            bold_fallback: false,
        });
    }
    // bold만 매칭 (italic 무시)
    if let Some(m) = FONT_METRICS
        .iter()
        .find(|m| m.name == name && m.bold == bold && !m.italic)
    {
        return Some(MetricMatch {
            metric: m,
            bold_fallback: false,
        });
    }
    // Regular 폴백 — bold 요청이었으면 bold_fallback 표시
    FONT_METRICS
        .iter()
        .find(|m| m.name == name)
        .map(|m| MetricMatch {
            metric: m,
            bold_fallback: bold,
        })
}

include!("font_metrics_generated.rs");
include!("font_metrics_overlays.rs");
include!("font_metrics_core14.rs");

/// Published AFMs are independent of the historical 600-entry evidence ledger.
pub(crate) fn core14_metric_source(metric: &FontMetric) -> Option<(&'static str, &'static str)> {
    if !CORE14_FONT_METRICS
        .iter()
        .any(|entry| std::ptr::eq(entry, metric))
    {
        return None;
    }
    Some(match (metric.bold, metric.italic) {
        (false, false) => (
            "data/font-metrics/adobe-core14/Helvetica.afm",
            "CORE14_0_RANGES",
        ),
        (true, false) => (
            "data/font-metrics/adobe-core14/Helvetica-Bold.afm",
            "CORE14_1_RANGES",
        ),
        (false, true) => (
            "data/font-metrics/adobe-core14/Helvetica-Oblique.afm",
            "CORE14_2_RANGES",
        ),
        (true, true) => (
            "data/font-metrics/adobe-core14/Helvetica-BoldOblique.afm",
            "CORE14_3_RANGES",
        ),
    })
}

/// Actual SFNT table measurements, separate from the historical rule ledger.
pub(crate) fn nimbus_roman_metric_source(metric: &FontMetric) -> Option<&'static str> {
    if !metric.name.starts_with("Nimbus") {
        return None;
    }
    nimbus_roman::METRICS
        .iter()
        .any(|entry| std::ptr::eq(entry, metric))
        .then_some("data/font-metrics/nimbus-roman/source.json")
}

/// 기존 600-entry 물리 순서를 보존하고 독립 AFM 메트릭을 뒤에 연결한다.
///
/// generated 595개와 measured overlay 5개를 정렬·dedupe하지 않는다.
struct FontMetrics;

static FONT_METRICS: FontMetrics = FontMetrics;

impl FontMetrics {
    fn iter(&self) -> impl Iterator<Item = &'static FontMetric> {
        GENERATED_FONT_METRICS
            .iter()
            .chain(MEASURED_FONT_METRIC_OVERLAYS.iter())
            .chain(CORE14_FONT_METRICS.iter())
            .chain(han_santteut::METRICS.iter())
            .chain(legacy_faces::METRICS.iter())
            .chain(legacy_faces::sinmyeong::METRICS.iter())
            .chain(hci_poppy::METRICS.iter())
            .chain(seoul_hangang_08::METRICS.iter())
            .chain(seoul_namsan_08::METRICS.iter())
            .chain(yoon_gothic_320::METRICS.iter())
            .chain(hci_tulip::METRICS.iter())
            .chain(nimbus_roman::METRICS.iter())
            .chain(gyeonggi::METRICS.iter())
            .chain(human_moeum_t::METRICS.iter())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    const NOTO_SANS_KR_REGULAR: &[u8] =
        include_bytes!("../../ttfs/opensource/NotoSansKR-Regular.ttf");

    #[test]
    fn issue_4442_noto_sans_kr_ascii_advances_match_tracked_font() {
        let digest = Sha256::digest(NOTO_SANS_KR_REGULAR);
        assert_eq!(
            &digest[..],
            &[
                0x6e, 0x06, 0xa7, 0xfe, 0x5d, 0x69, 0x6c, 0xa7, 0x19, 0x89, 0x4a, 0x23, 0xf3, 0x6b,
                0xb2, 0xb1, 0xbe, 0x8c, 0x81, 0x6a, 0x59, 0x37, 0xcd, 0x4a, 0xd0, 0xf2, 0x3c, 0xa6,
                0x77, 0x80, 0xdd, 0x74,
            ]
        );

        let face = ttf_parser::Face::parse(NOTO_SANS_KR_REGULAR, 0)
            .expect("tracked bundled font must parse");
        let metric = find_metric("Noto Sans KR", false, false).expect("shared regular metric");
        assert_eq!(metric.metric.em_size, face.units_per_em());
        for ch in ' '..='~' {
            let glyph = face.glyph_index(ch).expect("printable ASCII glyph");
            let advance = face
                .glyph_hor_advance(glyph)
                .expect("printable ASCII horizontal advance");
            assert_eq!(
                metric.metric.get_width(ch),
                Some(advance),
                "shared advance for {ch:?}"
            );
        }
    }

    #[test]
    fn hy_gothic_medium_maps_correctly() {
        let m = find_metric("HY중고딕", false, false);
        assert!(m.is_some(), "HY중고딕 매핑 실패");
        assert_eq!(m.unwrap().metric.name, "HYGothic-Medium");
    }

    #[test]
    fn hy_family_all_map() {
        for (korean, expected_english) in &[
            ("HY중고딕", "HYGothic-Medium"),
            ("HY견고딕", "HYGothic-Extra"),
            ("HY헤드라인M", "HYHeadLine-Medium"),
            ("HY견명조", "HYMyeongJo-Extra"),
            ("HY신명조", "HYSinMyeongJo-Medium"),
            ("HY그래픽", "HYGraphic-Medium"),
            ("HY궁서", "HYGungSo-Bold"),
            ("한컴 윤고딕 230", "Haan YGodic 230"),
        ] {
            let m = find_metric(korean, false, false);
            assert!(m.is_some(), "{} 매핑 실패", korean);
            assert_eq!(
                m.unwrap().metric.name,
                *expected_english,
                "{} 이 {} 에 매핑되지 않음",
                korean,
                expected_english
            );
        }
    }

    #[test]
    fn source_han_sans_family_maps_to_pretendard() {
        for name in &[
            "본한글",
            "본한글vf",
            "본한글 Medium",
            "본한글M",
            "본고딕",
            "본고딕vf",
            "Source Han Sans",
            "Source Han Sans K",
            "Source Han Sans KR",
            "SourceHanSans",
            "SourceHanSansKR",
            "SourceHanSansK",
            "Noto Sans CJK KR",
        ] {
            let m = find_metric(name, false, false);
            assert!(m.is_some(), "{} 매핑 실패 (Pretendard 기대)", name);
            assert_eq!(m.unwrap().metric.name, "Pretendard");
        }
    }

    #[test]
    fn source_han_serif_family_maps_to_noto_serif_kr() {
        for name in &[
            "본명조",
            "본명조vf",
            "본명조M",
            "Source Han Serif",
            "Source Han Serif K",
            "Source Han Serif KR",
            "SourceHanSerif",
            "SourceHanSerifKR",
            "SourceHanSerifK",
            "Noto Serif CJK KR",
        ] {
            let m = find_metric(name, false, false);
            assert!(m.is_some(), "{} 매핑 실패 (Noto Serif KR 기대)", name);
            assert_eq!(m.unwrap().metric.name, "Noto Serif KR");
        }
    }

    #[test]
    fn hy_family_bold_fallback() {
        // HY 계열은 DB 에 bold 변형이 없음 (Stage 1 실측 확인).
        // bold=true 요청 시 Regular 폴백 + bold_fallback=true 반환.
        let m = find_metric("HY중고딕", true, false);
        assert!(m.is_some(), "HY중고딕 bold 폴백 실패");
        let mm = m.unwrap();
        assert_eq!(mm.metric.name, "HYGothic-Medium");
        assert!(
            mm.bold_fallback,
            "HY중고딕 bold 요청 시 bold_fallback=true 여야 함"
        );
    }

    #[test]
    fn task885_hy_extra_aliases_resolve() {
        // Task #885 — 한국어 사용명 → DB 단축명 매핑 회귀 테스트.
        // 우변 메트릭이 FONT_METRICS 에 실재해야 하며 (feedback_font_metrics_alias_sync),
        // find_metric 이 Some 반환 + name 일치를 보장한다.
        for (korean, expected_english) in &[
            ("HY수평선B", "HYsupB"),
            ("HY수평선M", "HYsupM"),
            ("HY울릉도B", "HYwulB"),
            ("HY울릉도M", "HYwulM"),
            ("HY태백B", "HYtbrB"),
            ("HY동녘B", "HYdnkB"),
            ("HY동녘M", "HYdnkM"),
            ("HY각헤드라인M", "HYHeadLine-Medium"),
        ] {
            let m = find_metric(korean, false, false);
            assert!(m.is_some(), "{} 별칭 매핑 실패", korean);
            assert_eq!(
                m.unwrap().metric.name,
                *expected_english,
                "{} 이 {} 에 매핑되지 않음",
                korean,
                expected_english
            );
        }
    }

    #[test]
    fn non_korean_font_unchanged() {
        let m = find_metric("함초롬바탕", false, false);
        assert!(m.is_some(), "함초롬바탕 기존 매핑 회귀");
        assert_eq!(m.unwrap().metric.name, "HCR Batang");
    }

    #[test]
    fn index_matches_legacy_linear_scan_exhaustively() {
        // [#4149] O(1) 색인 도입 계약: legacy 선형 스캔(3단 폴백 사다리)과
        // 결과가 100% 동일해야 한다. FONT_METRICS 전체 name + 알려진 alias
        // 전체 + 테이블에 없는 임의 이름 × (bold, italic) 4조합 전수 비교.
        let mut names: Vec<&str> = FONT_METRICS.iter().map(|m| m.name).collect();
        // resolve_metric_alias 좌변 전체 (별칭 추가 시 여기도 갱신).
        names.extend([
            "함초롬돋움",
            "한컴돋움",
            "돋움",
            "함초롬바탕",
            "한컴바탕",
            "바탕",
            "맑은 고딕",
            "나눔고딕",
            "나눔명조",
            "바탕체",
            "굴림",
            "궁서",
            "굴림체",
            "돋움체",
            "궁서체",
            "D2Coding",
            "D2 Coding",
            "고운바탕",
            "Gowun Batang",
            "고운돋움",
            "Gowun Dodum",
            "Pretendard",
            "프리텐다드",
            "HY중고딕",
            "HY견고딕",
            "HY헤드라인M",
            "HY견명조",
            "HY신명조",
            "HY그래픽",
            "HY궁서",
            "한양신명조",
            "한양중고딕",
            "한양견명조",
            "한양견고딕",
            "휴먼명조",
            "신명조",
            "HY수평선B",
            "HY수평선M",
            "HY울릉도B",
            "HY울릉도M",
            "HY태백B",
            "HY동녘B",
            "HY동녘M",
            "HY각헤드라인M",
            "본한글",
            "본한글vf",
            "본한글 Medium",
            "본한글M",
            "본고딕",
            "본고딕vf",
            "Source Han Sans",
            "Source Han Sans K",
            "Source Han Sans KR",
            "SourceHanSans",
            "SourceHanSansKR",
            "SourceHanSansK",
            "Noto Sans CJK KR",
            "본명조",
            "본명조vf",
            "본명조M",
            "Source Han Serif",
            "Source Han Serif K",
            "Source Han Serif KR",
            "SourceHanSerif",
            "SourceHanSerifKR",
            "SourceHanSerifK",
            "Noto Serif CJK KR",
        ]);
        // 테이블에 없는 임의 사용자 폰트명 — 기존과 동일하게 None 이어야 한다.
        names.extend([
            "NoSuchFont-Regular",
            "가상의사용자폰트",
            "Comic Sans MS",
            "",
        ]);

        for name in names {
            for bold in [false, true] {
                for italic in [false, true] {
                    let new = find_metric(name, bold, italic);
                    let old = legacy_find_metric(name, bold, italic);
                    match (new, old) {
                        (None, None) => {}
                        (Some(n), Some(o)) => {
                            assert!(
                                std::ptr::eq(n.metric, o.metric),
                                "metric 불일치: {name:?} bold={bold} italic={italic} \
                                 (new={}/b{}/i{}, old={}/b{}/i{})",
                                n.metric.name,
                                n.metric.bold,
                                n.metric.italic,
                                o.metric.name,
                                o.metric.bold,
                                o.metric.italic,
                            );
                            assert_eq!(
                                n.bold_fallback, o.bold_fallback,
                                "bold_fallback 불일치: {name:?} bold={bold} italic={italic}"
                            );
                        }
                        (n, o) => panic!(
                            "Some/None 불일치: {name:?} bold={bold} italic={italic} \
                             new={} old={}",
                            n.is_some(),
                            o.is_some()
                        ),
                    }
                }
            }
        }
        for (name, table) in [
            ("양재난초체M", "Yj NANCHO Medium"),
            ("양재다운명조M", "Yj DWMMOOGJO"),
            ("문체부 바탕체", "MBatang"),
            ("나눔고딕 Light", "NanumGothic Light"),
        ] {
            let decision = find_metric_decision(name, false, false).unwrap();
            assert_eq!(decision.requested_name, name);
            assert_eq!(decision.alias_resolved_name, table);
            assert!(decision.projected_alias().is_none());
        }
        // Only an unambiguous table spelling can supply a case-insensitive match.
        for (name, expected) in [
            ("dejavu sans", Some("DejaVu Sans")),
            ("DEJAVU SANS", Some("DejaVu Sans")),
            ("pretendard", Some("Pretendard")),
            (
                "D2Codingligature Nerd Font",
                Some("D2Codingligature Nerd Font"),
            ),
            (
                "D2CodingLigature Nerd Font",
                Some("D2CodingLigature Nerd Font"),
            ),
            ("d2codingligature nerd font", None),
        ] {
            assert_eq!(
                find_metric(name, false, false).map(|m| m.metric.name),
                expected
            );
        }
    }
}
