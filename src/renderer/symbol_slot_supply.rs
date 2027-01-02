//! 기호 슬롯 글자(#8136)를 한컴 Print 가 어느 프로그램의 폭으로 전진시키는가(#8315).
//!
//! 한컴 2020(11.0.0.9172)·2024 로 같은 합성 입력(기호 슬롯 글꼴만 바꾼 742~890자)을 인쇄해 재고,
//! 저장소의 기준 PDF(여러 시기·기기)에서 같은 글꼴·글자의 실제 글꼴과 전진을 대조해 일치한 것만 둔다.
//! TrueType 슬롯 글꼴은 글리프가 있으면 자기 hmtx, 없으면 아래 대체 글꼴의 hmtx 를 쓴다.
//! 내장 HFT 는 기호 묶음을 공유한다. 인쇄 기기에 같은 이름의 TrueType 이 설치되어 있으면 그 프로그램이
//! 대신 쓰이므로, 한 기기의 인쇄만으로 확인한 글꼴은 넣지 않았다. 한양신명조는 저장소 기준 PDF
//! 21개 문서·14개 인쇄 환경이 넓은 묶음(`– — ₩ ℓ №` 1em)이고, 2026-12-07 뒤의 원격 인쇄 서버만
//! 좁은 묶음 밖을 한컴바탕으로 그린다(`rda-administration-2026` 6·7쪽). 다수 환경을 따른다.

use super::font_metrics_data::{self, FontMetric};

/// 실제 인쇄로 한컴바탕 대체를 확인한 원본 프로그램. 표시용 글꼴 목록은
/// 대체 글꼴의 형식·내장 여부·쉼표를 포함한 원본 이름을 보존하지 않는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BatangSubstituteSource {
    #[default]
    Unverified,
    YoonMyeongjo320,
    KoPubBatangLight,
    KoPubDotumLight,
}

crate::storage::clone_copy!(BatangSubstituteSource);

impl BatangSubstituteSource {
    pub(crate) fn from_font(font: &crate::model::style::Font) -> Self {
        if font.alt_type != 1
            || font.is_embedded
            || !font.subst_font.as_ref().is_some_and(|sub| {
                sub.font_type == 1
                    && !sub.is_embedded
                    && matches!(sub.face.trim(), "한컴바탕" | "Haansoft Batang")
            })
        {
            return Self::Unverified;
        }
        let face = font.name.trim();
        if face == "-윤명조320" {
            return Self::YoonMyeongjo320;
        }
        let aliases = super::installed_font_program_aliases(face);
        if face == "KoPubBatangLight" || aliases.contains(&"KoPubBatangLight") {
            Self::KoPubBatangLight
        } else if face == "KoPubDotumLight" || aliases.contains(&"KoPubDotumLight") {
            Self::KoPubDotumLight
        } else {
            Self::Unverified
        }
    }

    /// #8480의 한점 리더와 #8153의 한자 숫자 영은 해당 글자만 대체하고
    /// 저장 줄의 경계를 유지한다. 다른 결측까지 묶어 허용하지 않는다.
    pub(crate) fn preserves_stored_rows(self, ch: char) -> bool {
        matches!(
            (self, ch),
            (Self::KoPubBatangLight, '․' | '〇') | (Self::KoPubDotumLight, '․')
        )
    }
}

/// 기호 슬롯에 선언한 내장 HFT 프로그램의 기호 글리프 묶음.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HftSymbolProgram {
    /// 확인하지 않은 글꼴. 기존 측정을 유지한다.
    #[default]
    Unverified,
    /// 현재 슬롯은 확인하지 않은 글꼴이지만 같은 글자모양의 한글 슬롯이 아래 HFT 프로그램이다.
    /// 현재 슬롯의 기호 폭은 바꾸지 않는다.
    HangulSlot,
    /// 휴먼명조·휴먼고딕: 좁은 기호 묶음과 그리스·키릴을 1em 으로 갖는다.
    Narrow,
    /// 한양신명조·한양중고딕·명조·고딕·`#` 계열: 넓은 기호 묶음. 그리스·키릴은 바탕이 그린다.
    Wide,
}

/// HFT 기호 묶음이 정한 전진.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HftSymbolAdvance {
    pub(crate) em: f64,
    /// 이 프로그램 자신의 글리프여서 HFT 굵기 전진(약 0.05em)을 함께 받는다. 넓은 묶음의 원
    /// 글리프만 굵게에서 넓어진다(loading-fail-01 6쪽 굵은 한양신명조 `–` 1.04em, 한양중고딕
    /// 합성 입력). 다른 프로그램이 그린 글자는 굵게에서도 폭이 같다(베트남 노동 2쪽 굵은 `｢`).
    pub(crate) own_bold_tracking: bool,
}

impl HftSymbolProgram {
    /// 언어 슬롯별 프로그램에서 `lang_index` 슬롯의 값을 고른다.
    pub(crate) fn for_slot(programs: &[Self], lang_index: usize) -> Self {
        match programs.get(lang_index).copied().unwrap_or_default() {
            Self::Unverified
                if programs
                    .first()
                    .is_some_and(|hangul| *hangul != Self::Unverified) =>
            {
                Self::HangulSlot
            }
            program => program,
        }
    }

    pub(crate) fn for_face(face: &str) -> Self {
        match face {
            "휴먼명조" | "휴먼고딕" => Self::Narrow,
            "한양신명조"
            | "한양중고딕"
            | "명조"
            | "고딕"
            | "신명 견명조"
            | "신명 견고딕"
            | "신명 태그래픽"
            | "#태고딕"
            | "#세명조"
            | "#신명조"
            | "#중고딕"
            | "#태명조"
            | "#중명조" => Self::Wide,
            _ => Self::Unverified,
        }
    }

    /// 이 프로그램이 `ch` 를 전진시키는 em 비율. 확인하지 않은 글자는 `None` 이다.
    pub(crate) fn advance(self, ch: char, hangul2024: bool) -> Option<HftSymbolAdvance> {
        // 넓은 묶음은 한점 리더도 제 전각 글리프로 그린다. 한/글 2020 Print 의 #신명조(docs#565)
        // 176자, 한양신명조(docs#267) 127자, 한양중고딕(docs#275·#683) 40자가 모두 이름 없는
        // Type3 의 1em 이다. TrueType 슬롯은 한컴바탕·한컴돋움의 좁은 폭을 쓴다.
        if self == Self::Wide && ch == '\u{2024}' {
            return Some(HftSymbolAdvance {
                em: 1.0,
                own_bold_tracking: true,
            });
        }
        if matches!(self, Self::Unverified | Self::HangulSlot)
            || !font_metrics_data::is_measured_symbol_slot_char(ch)
        {
            return None;
        }
        let wide = self == Self::Wide;
        let own = if wide {
            is_narrow_set(ch) || is_wide_extra(ch)
        } else {
            is_narrow_set(ch) || is_ks_greek_cyrillic(ch)
        };
        let supplied = |em| HftSymbolAdvance {
            em,
            own_bold_tracking: false,
        };
        if own {
            return Some(HftSymbolAdvance {
                em: 1.0,
                own_bold_tracking: wide,
            });
        }
        let supplier = if !wide {
            "Haansoft Batang"
        } else if matches!(ch, '\u{FF61}'..='\u{FF9F}') {
            return Some(supplied(0.5));
        } else if is_segoe_symbol(ch) {
            // 폭 표가 없는 글자는 `None` 이 되어 기존 측정을 유지한다.
            SEGOE
        } else if is_base_greek_cyrillic(ch)
            || matches!(
                ch,
                '\u{037E}' | '\u{0387}' | '\u{20A3}' | '\u{20A4}' | '\u{20A7}'
            )
        {
            "Batang"
        } else {
            "Haansoft Batang"
        };
        supplied_advance_em(supplier, ch, hangul2024).map(supplied)
    }
}

/// TrueType 기호 슬롯 글꼴에 글리프가 없을 때 한컴 2020·2024 Print 가 고른 대체 글꼴.
pub(crate) fn missing_supplier(
    metric: &FontMetric,
    ch: char,
    hangul2024: bool,
) -> Option<&'static str> {
    let unused = glyph_not_used(metric.name, ch);
    if font_metrics_data::symbol_slot_table_glyph(metric, ch)? && !unused {
        return None;
    }
    if unused
        || is_segoe_symbol(ch)
            && matches!(
                metric.name,
                "Gungsuh" | "Batang" | "Dotum" | "Gulim" | "New Gulim"
            )
    {
        // 폭 표가 있는 글자(U+2047–205E)만 Segoe UI Symbol 로 잰다. 나머지는 기존 측정을 유지한다.
        return segoe_has_width(ch).then_some(SEGOE);
    }
    let first = match metric.name {
        "Malgun Gothic" => "HCR Dotum",
        "Dotum" | "Gulim" | "New Gulim" => "Haansoft Dotum",
        _ => "Haansoft Batang",
    };
    Some(available_supplier(first, ch, hangul2024))
}

const SEGOE: &str = "Segoe UI Symbol";

fn segoe_has_width(ch: char) -> bool {
    font_metrics_data::find_metric(SEGOE, false, false)
        .is_some_and(|found| found.metric.get_width(ch).is_some())
}

fn supplied_advance_em(first: &'static str, ch: char, hangul2024: bool) -> Option<f64> {
    let face = available_supplier(first, ch, hangul2024);
    let metric = font_metrics_data::find_metric(face, false, false)?.metric;
    Some(f64::from(metric.get_width(ch)?) / f64::from(metric.em_size))
}

/// 1차 대체 글꼴이 그리지 않는 글자는 두 엔진 모두 함초롬바탕이 그린다.
fn available_supplier(first: &'static str, ch: char, hangul2024: bool) -> &'static str {
    let haansoft = first.starts_with("Haansoft");
    let absent = || {
        font_metrics_data::find_metric(first, false, false)
            .and_then(|found| font_metrics_data::symbol_slot_table_glyph(found.metric, ch))
            == Some(false)
    };
    if haansoft && (is_outside_haansoft(ch) || (hangul2024 && is_greek_cyrillic(ch))) || absent() {
        "HCR Batang"
    } else {
        first
    }
}

/// 한컴바탕·한컴돋움에는 이 글자들의 글리프가 있지만, 한컴 2020·2024 Print 는 그 글꼴을 기호
/// 슬롯에 두어도 Segoe UI Symbol 로 그린다. 대체 공급자로도 쓰이지 않는다.
pub(crate) fn glyph_not_used(face: &str, ch: char) -> bool {
    is_segoe_symbol(ch) && matches!(face, "Haansoft Batang" | "Haansoft Dotum")
}

/// 윈도우 기본 글꼴 묶음과 일부 HFT 에서는 Segoe UI Symbol 이, 나머지에서는 함초롬바탕이 그리는 글자.
/// Segoe UI Symbol 의 폭 표는 U+2047–205E 만 담는다. 그 밖은 기존 측정을 유지한다.
fn is_segoe_symbol(ch: char) -> bool {
    matches!(
        ch,
        '\u{2047}'
            | '\u{204E}'..='\u{204F}'
            | '\u{2053}'..='\u{205E}'
            | '\u{2090}'..='\u{2094}'
            | '\u{213B}'..='\u{214E}'
    )
}

/// 한컴바탕·한컴돋움에 글리프가 있어도 두 엔진이 함초롬바탕으로 보내는 글자.
fn is_outside_haansoft(ch: char) -> bool {
    is_segoe_symbol(ch)
        || matches!(
            ch,
            '\u{20B2}'..='\u{20B5}'
                | '\u{33DE}'..='\u{33DF}'
                | '\u{33FF}'
                | '\u{FE45}'..='\u{FE48}'
        )
}

fn is_greek_cyrillic(ch: char) -> bool {
    matches!(ch, '\u{0374}'..='\u{04FF}')
        && !matches!(ch, '\u{037E}' | '\u{0387}' | '\u{03F6}' | '\u{0482}')
}

/// KS X 1001 의 그리스·키릴 글자. 휴먼명조·휴먼고딕 HFT 는 이 글자만 제 글리프로 그린다.
fn is_ks_greek_cyrillic(ch: char) -> bool {
    matches!(
        ch,
        '\u{0391}'..='\u{03A1}'
            | '\u{03A3}'..='\u{03A9}'
            | '\u{03B1}'..='\u{03C1}'
            | '\u{03C3}'..='\u{03C9}'
            | '\u{0401}'
            | '\u{0410}'..='\u{044F}'
            | '\u{0451}'
    )
}

fn is_base_greek_cyrillic(ch: char) -> bool {
    matches!(ch, '\u{0391}'..='\u{03C9}' | '\u{0401}' | '\u{0410}'..='\u{044F}' | '\u{0451}')
}

fn is_narrow_set(ch: char) -> bool {
    matches!(
        ch,
        '\u{2074}'
            | '\u{207F}'
            | '\u{2081}'..='\u{2084}'
            | '\u{2103}'
            | '\u{2109}'
            | '\u{2113}'
            | '\u{2116}'
            | '\u{2121}'..='\u{2122}'
            | '\u{2126}'
            | '\u{212B}'
            | '\u{2153}'..='\u{2154}'
            | '\u{215B}'..='\u{215E}'
            | '\u{3200}'..='\u{321C}'
            | '\u{3260}'..='\u{327B}'
            | '\u{327F}'
            | '\u{3380}'..='\u{3384}'
            | '\u{3388}'..='\u{33CA}'
            | '\u{33CF}'..='\u{33D0}'
            | '\u{33D3}'
            | '\u{33D6}'
            | '\u{33D8}'
            | '\u{33DB}'..='\u{33DD}'
            | '\u{2020}'..='\u{2021}'
            | '\u{2030}'
            | '\u{2032}'..='\u{2033}'
    )
}

fn is_wide_extra(ch: char) -> bool {
    matches!(
        ch,
        '\u{2010}'..='\u{2014}'
            | '\u{2016}'..='\u{2017}'
            | '\u{2031}'
            | '\u{2034}'..='\u{203A}'
            | '\u{203C}'..='\u{2046}'
            | '\u{20A9}'
            | '\u{20AC}'
            | '\u{2100}'..='\u{2138}'
            | '\u{3280}'..='\u{3290}'
            | '\u{329E}'
            | '\u{FE33}'
            | '\u{FE36}'
            | '\u{FE3F}'..='\u{FE40}'
    )
}
